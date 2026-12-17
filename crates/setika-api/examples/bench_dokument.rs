//! Oppstart, åpning av en stor fil, redigering i den og minnet angreloggen bruker:
//! `cargo run --release -p setika-api --example bench_dokument`. Se docs/ytelse.md.
//! Med `-- --skriv <mappe>` skrives bare testfilene til ytelsesmålingen i grensesnittet.

mod bench_felles;

use std::alloc::{GlobalAlloc, Layout, System};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use bench_felles::{Step, call, host, id_of, input, step, viewport};
use serde_json::{Value, json};
use setika_api::Host;
use setika_doc::{Document, ObjectRecord};

/// Teller levende byte på haugen.
struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn grew(by: usize) {
    let now = LIVE.fetch_add(by, Ordering::Relaxed) + by;
    PEAK.fetch_max(now, Ordering::Relaxed);
}

// Måleverktøy: teller bare, og sender alt videre til systemets allokator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        grew(layout.size());
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        grew(new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn mib(bytes: usize) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

fn live() -> usize {
    LIVE.load(Ordering::Relaxed)
}

fn timed<T>(label: &str, f: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let out = f();
    println!("{label:<48} {:>10.2} ms", start.elapsed().as_secs_f64() * 1e3);
    out
}

/// Et dokument med 5000 objekter og 10 000 celler, bygget fra postene i filformatet.
fn large_document() -> Document {
    document_with(1000, false)
}

/// Som [`large_document`] med `groups` grupper à fem objekter. Med `points_only` er linjestykket,
/// sirkelen og midtpunktet frie punkter i stedet (ingen objekter som bygger på andre).
fn document_with(groups: u32, points_only: bool) -> Document {
    // Én prøve av hvert slag gir posten slik appen selv skriver den.
    let mut h = host();
    for text in [
        "A = (1, 2)",
        "B = (3, 1)",
        "s = Linjestykke(A, B)",
        "M = Midtpunkt(A, B)",
        "n = 2.5",
        "c = Sirkel(A, B)",
    ] {
        input(&mut h, text);
    }
    let sample = h.session.to_document().expect("dokument");
    let template = |name: &str| -> ObjectRecord {
        sample.tasks[0].plane.objects.iter().find(|o| o.name == name).expect("prøve").clone()
    };
    let [a, s, m, n, c] = ["A", "s", "M", "n", "c"].map(template);
    // Malen `n = 2.5` er en glider. Appen gir bare et skrevet tall glider (`dress`), så `n_g = g +
    // 0.5` får ingen; ellers tar første omskriving over raden gliderne fra alle tallene under.
    let mut number = n.clone();
    if let Some(tool) = number.tool_definition.as_mut().and_then(Value::as_object_mut) {
        tool.remove("slider");
    }
    let mut objects: Vec<ObjectRecord> = Vec::with_capacity(5 * groups as usize);
    let mut push =
        |mut record: ObjectRecord, name: String, definition: String, args: Vec<String>| {
            let order = objects.len() as u64 + 1;
            record.name = name;
            record.definition = definition;
            let tool = record.tool_definition.as_mut().expect("verktøy");
            tool["order"] = json!(order);
            if !args.is_empty() {
                tool["args"] = json!(args);
            }
            objects.push(record);
        };
    for g in 0..groups {
        // 1000 grupper fyller 40 × 25 som før; færre ligger i et kvadrat rundt origo.
        let (x, y) = if groups >= 1000 {
            (f64::from(g % 40) * 0.5 - 10.0, f64::from(g / 40) * 0.5 - 6.0)
        } else {
            let side = f64::from(groups).sqrt().ceil() as u32;
            let half = f64::from(side) * 0.25;
            (f64::from(g % side) * 0.5 - half, f64::from(g / side) * 0.5 - half)
        };
        if points_only {
            for (name, dx) in [("P", 0.0), ("Q", 0.3), ("R", 0.1), ("S", 0.2)] {
                let (name, x) = (format!("{name}_{g}"), x + dx);
                let definition = format!("{name} = ({x}, {y})");
                push(a.clone(), name, definition, vec![x.to_string(), y.to_string()]);
            }
            push(n.clone(), format!("n_{g}"), format!("n_{g} = {g} + 0.5"), Vec::new());
            continue;
        }
        let (p, q) = (format!("P_{g}"), format!("Q_{g}"));
        for (name, x, y) in [(&p, x, y), (&q, x + 0.3, y + 0.2)] {
            push(
                a.clone(),
                name.clone(),
                format!("{name} = ({x}, {y})"),
                vec![x.to_string(), y.to_string()],
            );
        }
        let pair = vec![p, q];
        match g % 2 {
            0 => push(s.clone(), format!("s_{g}"), String::new(), pair.clone()),
            _ => push(c.clone(), format!("c_{g}"), String::new(), pair.clone()),
        }
        push(m.clone(), format!("M_{g}"), String::new(), pair);
        push(number.clone(), format!("n_{g}"), format!("n_{g} = {g} + 0.5"), Vec::new());
    }
    let mut document = sample.clone();
    document.tasks[0].plane.objects = objects;
    for r in 1..=1000 {
        document.tasks[0].spreadsheet.insert(format!("A{r}"), r.to_string());
        for (col, left) in ["B", "C", "D", "E", "F", "G", "H", "I", "J"]
            .iter()
            .zip(["A", "B", "C", "D", "E", "F", "G", "H", "I"])
        {
            document.tasks[0].spreadsheet.insert(format!("{col}{r}"), format!("={left}{r}+1"));
        }
    }
    document
}

fn draw() -> Value {
    json!({ "view": "graphics", "viewport": viewport() })
}

fn first_screen(h: &mut Host) {
    call(h, "ui_snapshot", json!({}));
    call(h, "draw_list", draw());
}

/// Skriv filene ytelsesmålingen i grensesnittet åpner (`ui/e2e/ytelse-ui.mjs`) til `dir`:
/// - `middels.setika`: 100 objekter (20 grupper) rundt origo og de 10 000 cellene;
/// - `ark.setika`: de 10 000 cellene, glideren `a` i grafikkfeltet og `=A·a` i B1:B1000, så et
///   glidertrekk endrer 9000 celler, og ingen andre objekter;
/// - `stor.setika`: den store fila ([`large_document`]: 5000 objekter og 10 000 celler).
///
/// Filene er de samme som før rettingen av `cas_rows` (11. desember 2026), så målingene i
/// grensesnittet kan sammenlignes før og etter. Glideren settes inn som post, slik den ble da å
/// lagre den store fila etter en innskriving tok over 10 minutter.
fn write_fixtures(dir: &std::path::Path) {
    std::fs::create_dir_all(dir).expect("mappe");
    setika_doc::save(&document_with(20, false), dir.join("middels.setika")).expect("lagring");
    let mut document = document_with(0, false);
    let mut h = host();
    let a = input(&mut h, "a = 1");
    let patch = json!({ "sliderStep": 0.0001, "sliderShown": true, "sliderAt": [-2.0, 1.0] });
    call(&mut h, "update_object", json!({ "ids": [a], "patch": patch }));
    let sample = h.session.to_document().expect("dokument");
    let slider =
        sample.tasks[0].plane.objects.iter().find(|o| o.name == "a").expect("glider").clone();
    document.tasks[0].plane.objects = vec![slider];
    for r in 1..=1000 {
        document.tasks[0].spreadsheet.insert(format!("B{r}"), format!("=A{r}*a"));
    }
    setika_doc::save(&document, dir.join("ark.setika")).expect("lagring");
    setika_doc::save(&large_document(), dir.join("stor.setika")).expect("lagring");
}

/// Hvordan åpning og første skjerm vokser med antall objekter: `-- --skala [grupper ...]`
/// (fem objekter per gruppe). «punkter» er de samme mengdene med bare frie punkter og tall;
/// `--skala punkter …` eller `--skala blandet …` måler bare den ene.
fn scale(groups: &[u32], kinds: &[bool]) {
    let dir = std::env::temp_dir().join(format!("setika-skala-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("mappe");
    println!(
        "{:<22} {:>10} {:>10} {:>10} {:>10} {:>9}",
        "objekter", "åpne", "cas_rows", "ui_snapsh", "draw_list", "kB snap"
    );
    for &points_only in kinds {
        for &g in groups {
            let path = dir.join(format!("{g}-{points_only}.setika"));
            setika_doc::save(&document_with(g, points_only), &path).expect("lagring");
            let mut h = host();
            let start = Instant::now();
            h.open(path).expect("åpning");
            let open = start.elapsed().as_secs_f64() * 1e3;
            let ms = |d: std::time::Duration| d.as_secs_f64() * 1e3;
            let (rows, _, _) = call(&mut h, "cas_rows", json!({}));
            let (snap, bytes, _) = call(&mut h, "ui_snapshot", json!({}));
            let (drawn, _, _) = call(&mut h, "draw_list", draw());
            let kind = if points_only { "punkter" } else { "blandet" };
            println!(
                "{:<22} {open:>10.1} {:>10.1} {:>10.1} {:>10.1} {:>9}",
                format!("{} {kind}", g * 5),
                ms(rows),
                ms(snap),
                ms(drawn),
                bytes / 1024
            );
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Et dokument med `n` tall i en avhengighetskjede (`a_0 = 1`, `a_1 = a_0 + 1` …), eller `n`
/// uavhengige tall når `chain` er usann.
fn chain_document(n: u32, kind: Chain) -> Document {
    let first = match kind {
        Chain::Points => "A_0 = (0, 1)",
        _ => "a_0 = 1",
    };
    let mut h = host();
    input(&mut h, first);
    let mut document = h.session.to_document().expect("dokument");
    let first_name = first;
    let first = document.tasks[0].plane.objects[0].clone();
    document.tasks[0].plane.objects = (0..n)
        .map(|k| {
            let mut record = first.clone();
            record.name = format!("{}_{k}", &first_name[..1]);
            record.definition = match (kind, k) {
                (_, 0) => first_name.to_owned(),
                (Chain::Numbers, _) => format!("a_{k} = a_{} + 1", k - 1),
                (Chain::Points, _) => format!("A_{k} = (x(A_{0}) + 1, y(A_{0}))", k - 1),
                (Chain::Independent, _) => format!("a_{k} = {k} + 1"),
            };
            let tool = record.tool_definition.as_mut().expect("verktøy");
            tool["order"] = json!(k + 1);
            // Appen gir bare et skrevet tall en glider, ikke `a_1 = a_0 + 1` eller `a_1 = 1 + 1`.
            if k > 0
                && let Some(tool) = tool.as_object_mut()
            {
                tool.remove("slider");
            }
            record
        })
        .collect();
    document
}

#[derive(Debug, Clone, Copy)]
enum Chain {
    Numbers,
    Points,
    Independent,
}

/// Åpning og første skjerm av en lang kjede: `-- --kjede [antall ...]`, med tall og med punkter.
/// Uten kjede til sammenligning på samme antall.
fn chains(sizes: &[u32]) {
    let dir = std::env::temp_dir().join(format!("setika-kjede-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("mappe");
    println!(
        "{:<20} {:>10} {:>10} {:>10} {:>10} {:>10}",
        "objekter", "åpne", "ui_snapsh", "draw_list", "igjen", "ny rad"
    );
    let ms = |d: std::time::Duration| d.as_secs_f64() * 1e3;
    for kind in [Chain::Numbers, Chain::Points, Chain::Independent] {
        for &n in sizes {
            let path = dir.join(format!("{n}-{kind:?}.setika"));
            setika_doc::save(&chain_document(n, kind), &path).expect("lagring");
            let mut h = host();
            let start = Instant::now();
            h.open(path).expect("åpning");
            let open = ms(start.elapsed());
            assert_eq!(h.session.construction().len(), n as usize);
            let (snap, ..) = call(&mut h, "ui_snapshot", json!({}));
            let (drawn, ..) = call(&mut h, "draw_list", draw());
            let (again, ..) = call(&mut h, "ui_snapshot", json!({}));
            let row = h.session.cas_rows().len() + 1;
            let args = json!({ "row": row, "text": "z = 5", "mode": "exact" });
            let (added, ..) = call(&mut h, "cas_eval", args);
            let kind = match kind {
                Chain::Numbers => "i tallkjede",
                Chain::Points => "i punktkjede",
                Chain::Independent => "uten kjede",
            };
            println!(
                "{:<20} {open:>10.1} {:>10.1} {:>10.1} {:>10.1} {:>10.1}",
                format!("{n} {kind}"),
                ms(snap),
                ms(drawn),
                ms(again),
                ms(added)
            );
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Legg byte i `value` (serialisert) til `path` og stiene under, med listeindekser slått sammen
/// til `[]` og tegneelementene skilt etter `type`.
fn tally(value: &Value, path: &str, out: &mut std::collections::BTreeMap<String, (usize, usize)>) {
    let size = serde_json::to_string(value).expect("JSON").len();
    let entry = out.entry(path.to_string()).or_default();
    entry.0 += size;
    entry.1 += 1;
    match value {
        Value::Array(items) => items.iter().for_each(|v| tally(v, &format!("{path}[]"), out)),
        Value::Object(map) => {
            let kind = map.get("type").and_then(Value::as_str).map(|t| format!("<{t}>"));
            let base = format!("{path}{}", kind.unwrap_or_default());
            for (key, v) in map {
                tally(v, &format!("{base}.{key}"), out);
            }
        }
        _ => {}
    }
}

/// Hva svarene grensesnittet henter består av: `-- --bytes <fil.setika> [dybde]`.
fn bytes(path: &str, depth: usize) {
    let mut path = std::path::PathBuf::from(path);
    if path.as_os_str() == "stor" {
        path = std::env::temp_dir().join(format!("setika-bytes-{}.setika", std::process::id()));
        setika_doc::save(&large_document(), &path).expect("lagring");
    }
    let mut h = host();
    h.open(path).expect("åpning");
    let mut before = Value::Null;
    for (command, args) in [("ui_snapshot", json!({})), ("draw_list", draw())] {
        let (_, total, reply) = call(&mut h, command, args);
        if command == "ui_snapshot" {
            before = reply.clone();
        }
        let mut out = std::collections::BTreeMap::new();
        tally(&reply, "", &mut out);
        println!("\n# {command}: {} kB", total / 1024);
        for (key, (size, count)) in out {
            if key.matches('.').count() <= depth && size * 200 >= total {
                println!(
                    "{:>9.1} kB {:>5.1} % {count:>7}  {key}",
                    size as f64 / 1024.0,
                    size as f64 * 100.0 / total as f64
                );
            }
        }
        if command == "draw_list" {
            polylines(&reply);
        }
    }
    // Hvor mye av øyeblikksbildet som er nytt etter at ett fritt punkt er flyttet, slik
    // grensesnittet henter det under draing (med merket på CAS-radene det har).
    let Some(point) = h.session.construction().find("P_0").map(|id| id.0) else { return };
    let args = json!({ "id": point, "x": 0.5, "y": 0.5, "unitsPerPx": 0.02, "gesture": 1 });
    call(&mut h, "move_point", args);
    let known = json!({ "known": { "casRows": before["casStamp"] } });
    let (took, total, after) = call(&mut h, "ui_snapshot", known.clone());
    println!(
        "\n# ui_snapshot etter at P_0 er flyttet: {} kB, {:.1} ms",
        total / 1024,
        took.as_secs_f64() * 1e3
    );
    // Det samme kallet uten endring imellom, og bare objektene, for å skille utregning og
    // serialisering.
    let (again, ..) = call(&mut h, "ui_snapshot", known);
    let ms = |d: std::time::Duration| d.as_secs_f64() * 1e3;
    print!("samme ui_snapshot igjen {:.1} ms; rett etter en ny flytting:", ms(again));
    for (i, command) in ["ui_snapshot"].into_iter().enumerate() {
        let x = 0.6 + 0.1 * i as f64;
        let args = json!({ "id": point, "x": x, "y": 0.5, "unitsPerPx": 0.02, "gesture": 1 });
        call(&mut h, "move_point", args);
        let (took, ..) = call(&mut h, command, json!({}));
        print!(" {command} {:.1} ms", ms(took));
    }
    println!();
    for list in ["objects", "casRows", "subtasks"] {
        let size = |v: &Value| serde_json::to_string(v).expect("JSON").len();
        let (old, new) = (&before[list], &after[list]);
        let changed = match (old.as_array(), new.as_array()) {
            (Some(old), Some(new)) => {
                let differ: Vec<&Value> = new
                    .iter()
                    .enumerate()
                    .filter(|(i, v)| old.get(*i) != Some(*v))
                    .map(|(_, v)| v)
                    .collect();
                format!(
                    "{} av {} endret ({} kB)",
                    differ.len(),
                    new.len(),
                    differ.iter().map(|v| size(v)).sum::<usize>() / 1024
                )
            }
            _ if old == new => "uendret".to_owned(),
            _ if new.is_null() => "ikke sendt".to_owned(),
            _ => "endret".to_owned(),
        };
        println!("{list}: {} kB, {changed}", size(new) / 1024);
    }
}

/// Flytte ett punkt som grensesnittet gjør det: endringen, `ui_snapshot` med merkene fra forrige
/// svar, og tegnelisten. Merkene som ikke finnes i en eldre utgave, ignoreres der, så målingen
/// kan kjøres før og etter en endring i kontrakten.
fn snapshot_rounds(h: &mut Host, point: u64) {
    let stamps = |reply: &Value| {
        let stamp = |key: &str| reply.get(key).cloned().unwrap_or_else(|| json!(""));
        json!({ "known": {
            "objects": stamp("objectsStamp"),
            "casRows": stamp("casStamp"),
            "subtasks": stamp("subtasksStamp"),
            "tools": stamp("toolsStamp"),
        } })
    };
    let (_, _, first) = call(h, "ui_snapshot", json!({}));
    let mut known = stamps(&first);
    let (mut snapshot, mut round) =
        (bench_felles::Samples::default(), bench_felles::Samples::default());
    let mut sizes = Vec::new();
    for i in 0..40u32 {
        let args = json!({ "id": point, "x": -7.0 + f64::from(i) * 0.01, "y": 2.5,
                           "unitsPerPx": 0.01, "gesture": 2000 });
        let (changed, ..) = call(h, "move_point", args);
        let (took, bytes, reply) = call(h, "ui_snapshot", known);
        known = stamps(&reply);
        let (drawn, ..) = call(h, "draw_list", draw());
        snapshot.add(took);
        round.add(changed + took + drawn);
        sizes.push(bytes);
    }
    sizes.sort_unstable();
    println!("\n## flytte ett punkt med ui_snapshot (merkene fra forrige svar)");
    println!("{:<28} {:>9} {:>9} {:>9}", "ms", "median", "p95", "maks");
    println!("{:<28} {}", "ui_snapshot", snapshot.report());
    println!("{:<28} {}", "hel UI-runde (ui_snapshot)", round.report());
    println!("ui_snapshot: median {} kB", sizes[sizes.len() / 2] / 1024);
}

/// Punktene i kurvene: hvor mange det er, hvor mange som ligger i utsnittet (`draw`), og
/// avstanden mellom nabopunkter der.
fn polylines(reply: &Value) {
    let (kx, ky) = (1200.0 / 24.0, 800.0 / 16.0);
    let inside = |p: &[f64; 2]| p[0].abs() <= 12.0 && p[1].abs() <= 8.0;
    let (mut total, mut shown) = (0, 0);
    let mut gaps = Vec::new();
    for item in reply["items"].as_array().into_iter().flatten() {
        let Some(points) = item["points"].as_array() else { continue };
        let points: Vec<[f64; 2]> = points
            .iter()
            .map(|p| [p[0].as_f64().unwrap_or(f64::NAN), p[1].as_f64().unwrap_or(f64::NAN)])
            .collect();
        total += points.len();
        shown += points.iter().filter(|p| inside(p)).count();
        for pair in points.windows(2).filter(|pair| pair.iter().all(inside)) {
            gaps.push(((pair[1][0] - pair[0][0]) * kx).hypot((pair[1][1] - pair[0][1]) * ky));
        }
    }
    gaps.sort_by(f64::total_cmp);
    let at = |q: f64| gaps.get(((gaps.len().max(1) - 1) as f64 * q) as usize).copied();
    println!(
        "kurvepunkter: {total}, i utsnittet {shown}; avstand der i px: 10 % {:.1?}, median {:.1?}, \
         90 % {:.1?}",
        at(0.1),
        at(0.5),
        at(0.9)
    );
}

/// Feltene som bare sier hvilken økt svaret kom fra, skrelles vekk før svarene sammenlignes.
fn without_stamps(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.retain(|key, _| !key.ends_with("Stamp") && key != "stamp");
            map.values_mut().for_each(without_stamps);
        }
        Value::Array(items) => items.iter_mut().for_each(without_stamps),
        _ => {}
    }
}

/// Motorens svar etter en fast rekke endringer, til sammenligning av to utgaver av motoren:
/// `-- --svar <mappe>` skriver ett JSON-dokument per trinn for den store fila og kjeder med 2000
/// objekter. Kjør før og etter en endring og sammenlign mappene (`diff -r`).
fn answers(dir: &std::path::Path) {
    std::fs::create_dir_all(dir).expect("mappe");
    // Dokumentene ligger i en egen, ny mappe: det er den eneste benken sletter.
    let files = std::env::temp_dir().join(format!("setika-svar-{}", std::process::id()));
    std::fs::create_dir(&files).expect("ny arbeidsmappe");
    let large = files.join("stor.setika");
    setika_doc::save(&large_document(), &large).expect("lagring");
    let mut documents = vec![("stor", large, "P_0", "n_999")];
    for (name, kind, moved, last) in [
        ("tallkjede", Chain::Numbers, "a_0", "a_1999"),
        ("punktkjede", Chain::Points, "A_0", "A_1999"),
        ("uavhengige", Chain::Independent, "a_0", "a_1999"),
    ] {
        let path = files.join(format!("{name}.setika"));
        setika_doc::save(&chain_document(2000, kind), &path).expect("lagring");
        documents.push((name, path, moved, last));
    }
    for (name, path, moved, last) in documents {
        let mut h = host();
        h.open(path).expect("åpning");
        let write = |step: &str, h: &mut Host| {
            let (rows, ..) = call(h, "cas_rows", json!({}));
            let _ = rows;
            let (_, _, mut rows) = call(h, "cas_rows", json!({}));
            let (_, _, mut snapshot) = call(h, "ui_snapshot", json!({}));
            let (_, _, mut draw_list) = call(h, "draw_list", draw());
            for value in [&mut rows, &mut snapshot, &mut draw_list] {
                without_stamps(value);
            }
            let text = serde_json::to_string_pretty(&json!({
                "rows": rows, "snapshot": snapshot, "draw": draw_list,
            }))
            .expect("JSON");
            std::fs::write(dir.join(format!("{name}-{step}.json")), text).expect("skriving");
        };
        let eval = |h: &mut Host, row: usize, text: &str| {
            let args = json!({ "row": row, "text": text, "mode": "exact" });
            let (_, _, mut reply) = call(h, "cas_eval", args);
            without_stamps(&mut reply);
            reply.to_string()
        };
        write("00-apnet", &mut h);
        let n = h.session.cas_rows().len();
        // Omskriving midt i, der radene under skrives om i takt (`sync`).
        for (i, row) in [n / 2, n / 2 + 1].into_iter().enumerate() {
            let text = format!("{} + 1", h.session.cas_rows()[row - 1].input);
            let reply = eval(&mut h, row, &text);
            std::fs::write(dir.join(format!("{name}-midt-{i}.txt")), reply).expect("skriving");
            write(&format!("00-midt-{i}"), &mut h);
        }
        let added = [
            "z = 5".to_owned(),
            format!("f(x) = x^2 + {last}"),
            "B = (1, 3)".to_owned(),
            "g(x) := z x".to_owned(),
            "g(2) + z".to_owned(),
            format!("${} + 1", n + 1),
            "r(t) := (t, t^2)".to_owned(),
            "Punkt(r(a))".to_owned(),
        ];
        let replies: Vec<String> =
            added.iter().enumerate().map(|(i, text)| eval(&mut h, n + i + 1, text)).collect();
        std::fs::write(dir.join(format!("{name}-svar.txt")), replies.join("\n")).expect("skriving");
        write("01-lagt-til", &mut h);
        let reply = eval(&mut h, n + 1, "z = 7");
        std::fs::write(dir.join(format!("{name}-endret.txt")), reply).expect("skriving");
        write("02-endret", &mut h);
        assert!(h.session.cas_delete(n + 3));
        write("03-slettet", &mut h);
        assert!(h.session.undo());
        write("04-angret", &mut h);
        assert!(h.session.redo());
        write("05-gjort-om", &mut h);
        if let Some(id) = h.session.construction().find(moved) {
            h.session.move_point(id.0, -3.5, 2.25, 0.01, None);
            write("06-flyttet", &mut h);
        }
        let next = h.session.cas_rows().len() + 1;
        let reply = eval(&mut h, next, "y = 2x + 1");
        std::fs::write(dir.join(format!("{name}-graf.txt")), reply).expect("skriving");
        write("07-graf", &mut h);
        // Omskrivinger midt i som gir radene under et annet navn eller slag, en rad med et navn
        // uten verdi, flytting av en rad til rommet, og angre og gjøre om etter dem.
        let first = |h: &Host, row: usize| {
            let input = h.session.cas_rows()[row - 1].input.clone();
            input.split(' ').next().unwrap_or_default().to_owned()
        };
        let mid = n / 2;
        let mut more: Vec<String> = Vec::new();
        more.push(eval(&mut h, mid, "w_1 := 4"));
        write("08-nytt-navn", &mut h);
        let renamed = first(&h, mid + 2);
        more.push(eval(&mut h, mid + 2, &format!("{renamed} := (1, 2)")));
        write("09-nytt-slag", &mut h);
        let next = h.session.cas_rows().len() + 1;
        more.push(eval(&mut h, next, "q(x) := w x^2"));
        write("10-uten-verdi", &mut h);
        let moved_row = h.session.cas_move_to_space(n / 3).map_err(|e| format!("{e:?}"));
        more.push(format!("{moved_row:?}"));
        write("11-til-rommet", &mut h);
        assert!(h.session.undo());
        write("12-angret", &mut h);
        assert!(h.session.undo());
        write("13-angret-to", &mut h);
        assert!(h.session.redo());
        write("14-gjort-om", &mut h);
        assert!(h.session.cas_delete(mid + 1));
        write("15-slettet-midt", &mut h);
        // Rader under en gjetning som rettes (`w` holder et tall, ikke et uttrykk), og en rad som
        // leser et tall uten objekt.
        for text in [
            "w := Sum(j; j, 1, 10)",
            "w + 1",
            "w(2)",
            "v := w + 1",
            "v(2)",
            "k := 4",
            "g_9(x) := k x^2",
            "g_9(3) + w",
        ] {
            let next = h.session.cas_rows().len() + 1;
            more.push(eval(&mut h, next, text));
        }
        write("16-rettet", &mut h);
        // Sletting av en rad høyt oppe og av en rad andre leser (`w`), og angring av dem.
        assert!(h.session.cas_delete(4));
        write("17-slettet-oppe", &mut h);
        assert!(h.session.undo());
        write("18-angret-slettingen", &mut h);
        let sum = h.session.cas_rows().iter().position(|r| r.input.starts_with("w :=")).expect("w");
        assert!(h.session.cas_delete(sum + 1));
        write("19-slettet-summen", &mut h);
        assert!(h.session.undo());
        write("20-angret-summen", &mut h);
        std::fs::write(dir.join(format!("{name}-mer.txt")), more.join("\n")).expect("skriving");
    }
    let _ = std::fs::remove_dir_all(files);
}

/// Draing i den store fila slik grensesnittet gjør det, `-- --draing [runder]`: endringen,
/// `ui_snapshot` med merkene fra forrige svar, og tegnelisten (utsnittet i regnearket for
/// glideren). Først punktene `P_0`, `P_500` og `P_999`, så et punkt på en sirkel (`PunktPå`, ny
/// radtekst hvert steg) og glideren `a` som 1000 celler bygger på.
fn dragging(rounds: u32) {
    let dir = std::env::temp_dir().join(format!("setika-draing-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("mappe");
    let path = dir.join("stor.setika");
    setika_doc::save(&large_document(), &path).expect("lagring");
    let mut h = host();
    h.open(path).expect("åpning");
    // Første punkt, et midt i fila og et nær slutten: en snarvei som bare gjelder øverst eller
    // nederst, og et arbeid som vokser med plassen i fila, skal synes.
    for (name, gesture) in [("P_0", 1000), ("P_500", 1001), ("P_999", 1002)] {
        let point = id_of(&h, name);
        let mut known = json!({});
        let mut drag = Step::default();
        for i in 0..rounds {
            let args = json!({ "id": point, "x": -8.0 + f64::from(i % 400) * 0.01, "y": 2.0,
                               "unitsPerPx": 0.01, "gesture": gesture });
            known = ui_step(&mut h, &mut drag, known, ("move_point", args), ("draw_list", draw()));
        }
        drag.print(&format!("draing av {name} i den store filen (med merkene, som grensesnittet)"));
    }
    // Et punkt på en sirkel midt i fila: draingen skriver ny parameter i raden (E111), så raden
    // regnes ut på nytt med ny tekst.
    let on = input(&mut h, "K = PunktPå(c_501, 0.3)");
    let mut known = json!({});
    let mut drag = Step::default();
    for i in 0..rounds {
        let angle = f64::from(i % 400) * 0.05;
        let args = json!({ "id": on, "x": 0.5 + angle.cos(), "y": angle.sin(),
                           "unitsPerPx": 0.01, "gesture": 1003 });
        known = ui_step(&mut h, &mut drag, known, ("move_point", args), ("draw_list", draw()));
    }
    drag.print("draing av K = PunktPå(c_501, …) i den store filen (ny radtekst hvert steg)");

    let a = input(&mut h, "a = 1");
    call(&mut h, "update_object", json!({ "ids": [a], "patch": { "sliderStep": 0.0001 } }));
    let formulas: Vec<String> = (1..=1000).map(|r| format!("=A{r}*a")).collect();
    h.session.sheet_paste("B1", &formulas.join("\n")).expect("innliming");
    let mut slides = Step::default();
    let mut known = json!({});
    for i in 0..rounds {
        let args =
            json!({ "id": a, "value": 1.0 + f64::from(i % 400 + 1) * 0.004, "gesture": 5000 });
        let sheet = ("sheet_view", json!({ "row": 0, "rows": 40, "col": 0, "cols": 12 }));
        known = ui_step(&mut h, &mut slides, known, ("set_slider", args), sheet);
    }
    slides.print("glidertrekk i den store filen (med merkene, som grensesnittet)");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Som `bench_felles::step`, men med merkene fra forrige `ui_snapshot` slik grensesnittet sender
/// dem (`ui/src/state/snapshot.ts`). Gir merkene til neste steg.
fn ui_step(
    h: &mut Host,
    out: &mut Step,
    known: Value,
    change: (&str, Value),
    draw: (&str, Value),
) -> Value {
    let (changed, _, reply) = call(h, change.0, change.1);
    assert_ne!(reply, Value::Bool(false), "{} ble avvist", change.0);
    let (snapshot, snapshot_bytes, reply) = call(h, "ui_snapshot", known);
    let (drawn, draw_bytes, _) = call(h, draw.0, draw.1);
    out.change.add(changed);
    out.draw.add(drawn);
    out.engine.add(changed + drawn);
    out.snapshot.add(snapshot);
    out.round.add(changed + snapshot + drawn);
    out.draw_bytes = draw_bytes;
    out.snapshot_bytes = snapshot_bytes;
    let stamp = |key: &str| reply.get(key).cloned().unwrap_or_else(|| json!(""));
    json!({ "known": {
        "objects": stamp("objectsStamp"),
        "casRows": stamp("casStamp"),
        "subtasks": stamp("subtasksStamp"),
        "tools": stamp("toolsStamp"),
    } })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(at) = args.iter().position(|a| a == "--svar") {
        answers(std::path::Path::new(args.get(at + 1).expect("--svar <mappe>")));
        return;
    }
    if let Some(at) = args.iter().position(|a| a == "--bytes") {
        let depth = args.get(at + 2).and_then(|d| d.parse().ok()).unwrap_or(4);
        bytes(args.get(at + 1).expect("--bytes <fil>"), depth);
        return;
    }
    if let Some(at) = args.iter().position(|a| a == "--kjede") {
        let sizes: Vec<u32> = args[at + 1..].iter().filter_map(|a| a.parse().ok()).collect();
        chains(if sizes.is_empty() { &[1500, 3000, 6000] } else { &sizes });
        return;
    }
    if let Some(at) = args.iter().position(|a| a == "--skala") {
        let groups: Vec<u32> = args[at + 1..].iter().filter_map(|a| a.parse().ok()).collect();
        let kinds: &[bool] = match args.get(at + 1).map(String::as_str) {
            Some("punkter") => &[true],
            Some("blandet") => &[false],
            _ => &[false, true],
        };
        scale(if groups.is_empty() { &[50, 100, 200, 400] } else { &groups }, kinds);
        return;
    }
    if let Some(at) = args.iter().position(|a| a == "--skriv") {
        let dir = args.get(at + 1).expect("--skriv <mappe>");
        write_fixtures(std::path::Path::new(dir));
        return;
    }
    if let Some(at) = args.iter().position(|a| a == "--draing") {
        let rounds = args.get(at + 1).and_then(|n| n.parse().ok()).unwrap_or(200);
        dragging(rounds);
        return;
    }
    let dir = std::env::temp_dir().join(format!("setika-bench-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("mappe");

    println!("# Oppstart");
    let mut empty = timed("Host::new (tom datamappe)", || Host::new(Some(dir.clone())));
    timed("første skjerm av et tomt dokument", || first_screen(&mut empty));

    println!("\n# Stor fil: 5000 objekter og 10 000 celler");
    let path = dir.join("stor.setika");
    setika_doc::save(&large_document(), &path).expect("lagring");
    println!("filstørrelse: {} KiB", std::fs::metadata(&path).expect("fil").len() / 1024);
    let before = live();
    let mut h = host();
    timed("lese og pakke ut filen", || setika_doc::load(&path).expect("lesing"));
    timed("åpne (lese, tolke, bygge, regne)", || h.open(path.clone()).expect("åpning"));
    assert_eq!(h.session.construction().len(), 5_000);
    assert_eq!(h.session.construction().export_sheet().len(), 10_000);
    timed("første skjerm", || first_screen(&mut h));
    println!(
        "minne etter åpning: {:.1} MiB (topp {:.1} MiB)",
        mib(live() - before),
        mib(PEAK.load(Ordering::Relaxed))
    );
    timed("lagre", || h.save_to(dir.join("ut.setika")).expect("lagring"));
    timed("skrive én CAS-rad (z = 5)", || {
        let rows = h.session.cas_rows().len();
        call(&mut h, "cas_eval", json!({ "row": rows + 1, "text": "z = 5", "mode": "exact" }));
    });
    timed("lagre etter innskrivingen", || h.save_to(dir.join("ut2.setika")).expect("lagring"));
    if args.iter().any(|a| a == "--cas") {
        // `z = 5` er en feilrad i 2D. Her måles også en rad uten feil, en som leser radene over,
        // og to omskrivinger midt i.
        let at = |h: &Host, name: &str| {
            let rows = h.session.cas_rows();
            let found = rows.iter().position(|r| r.input.split(' ').next() == Some(name));
            Some(found.unwrap_or_else(|| panic!("ingen rad for {name}")) + 1)
        };
        let (number, point) = (at(&h, "n_500"), at(&h, "P_500"));
        let repeat: usize = args
            .iter()
            .position(|a| a == "--gjenta")
            .and_then(|at| args.get(at + 1)?.parse().ok())
            .unwrap_or(0);
        let only = args.iter().position(|a| a == "--steg").and_then(|at| args.get(at + 1));
        for (label, row, text) in [
            ("ny funksjonsrad (p(x) = x^2)", None, "p(x) = x^2"),
            ("ny rad som leser radene over", None, "x(M_3) + n_3"),
            ("ny rad med et navn uten verdi (q(x) := a x^2)", None, "q(x) := a x^2"),
            ("skrive om et tall midt i (n_500 := 7)", number, "n_500 := 7"),
            ("skrive om et punkt midt i (P_500 := (1, 2))", point, "P_500 := (1, 2)"),
        ] {
            // `--steg <tekst>`: bare stegene med teksten i navnet.
            if only.is_some_and(|only| !label.contains(only.as_str())) {
                continue;
            }
            let fresh = row.is_none();
            let row = row.unwrap_or_else(|| h.session.cas_rows().len() + 1);
            // `--gjenta n`: en ny rad n ganger før den målte, med nytt navn hver gang (`p_1(x)`),
            // så en stikkprøve (`sample`) rekker å se steget. Angre imellom ville gitt en annen vei
            // (hukommelsen husker ikke stedet før angre).
            for i in 0..if fresh { repeat } else { 0 } {
                let text = text.replacen("p(", &format!("p_{i}("), 1).replacen(
                    "q(",
                    &format!("q_{i}("),
                    1,
                );
                let at = h.session.cas_rows().len() + 1;
                timed(label, || {
                    call(&mut h, "cas_eval", json!({ "row": at, "text": text, "mode": "exact" }))
                });
            }
            // En omskriving gjentas fram og tilbake mellom den gamle og den nye teksten.
            if !fresh {
                let old = h.session.cas_rows()[row - 1].input.clone();
                for i in 0..repeat {
                    let text = if i % 2 == 0 { text } else { old.as_str() };
                    timed(label, || {
                        call(
                            &mut h,
                            "cas_eval",
                            json!({ "row": row, "text": text, "mode": "exact" }),
                        )
                    });
                }
                if repeat % 2 == 1 {
                    call(&mut h, "cas_eval", json!({ "row": row, "text": old, "mode": "exact" }));
                }
            }
            let row = if fresh { h.session.cas_rows().len() + 1 } else { row };
            timed(label, || {
                call(&mut h, "cas_eval", json!({ "row": row, "text": text, "mode": "exact" }))
            });
            let shown = &h.session.cas_rows()[row - 1];
            println!("    {shown:.200?}");
        }
        // Rader som leser et navn uten objekt i figuren: `k := 4` og en sum vises ikke, så raden
        // under får det de gir fra radene over.
        for (label, setup, text) in [
            ("ny rad som leser et tall uten objekt (h(x) := k x^2)", "k := 4", "h(x) := k x^2"),
            ("ny rad som leser en sum (w + 1)", "w := Sum(j; j, 1, 10)", "w + 1"),
        ] {
            if only.is_some_and(|only| !label.contains(only.as_str())) {
                continue;
            }
            let at = h.session.cas_rows().len() + 1;
            call(&mut h, "cas_eval", json!({ "row": at, "text": setup, "mode": "exact" }));
            // Gjentakelsene definerer et nytt navn hver gang (`h_0(x)`), som det målte steget.
            for i in 0..repeat {
                let text = format!("{text} + {i}").replacen("h(", &format!("h_{i}("), 1);
                let at = h.session.cas_rows().len() + 1;
                timed(label, || {
                    call(&mut h, "cas_eval", json!({ "row": at, "text": text, "mode": "exact" }))
                });
            }
            let at = h.session.cas_rows().len() + 1;
            timed(label, || {
                call(&mut h, "cas_eval", json!({ "row": at, "text": text, "mode": "exact" }))
            });
            let shown = &h.session.cas_rows()[at - 1];
            println!("    {shown:.200?}");
        }
        // Sletting midt i, slik grensesnittet gjør det: slette, så hente radene.
        if only.is_none_or(|only| "slette en rad midt i".contains(only.as_str())) {
            for i in 0..repeat {
                let row = at(&h, &format!("P_{}", 100 + i)).expect("rad");
                timed("slette en rad midt i (P_250)", || {
                    call(&mut h, "cas_delete", json!({ "row": row }));
                    call(&mut h, "cas_rows", json!({}))
                });
            }
            let row = at(&h, "P_250").expect("rad");
            timed("slette en rad midt i (P_250)", || {
                call(&mut h, "cas_delete", json!({ "row": row }));
                call(&mut h, "cas_rows", json!({}))
            });
            timed("angre slettingen", || {
                call(&mut h, "undo", json!({}));
                call(&mut h, "cas_rows", json!({}))
            });
        }
        // Flytte `z = 5` (en feilrad i 2D, et plan i rommet) til rommet, slik grensesnittet gjør
        // det: flytte, så hente radene. Radene etter den flyttes én opp.
        if only.is_none_or(|only| "flytte en rad til rommet".contains(only.as_str())) {
            let row = at(&h, "z").expect("rad");
            timed("flytte en rad til rommet", || {
                h.session.cas_move_to_space(row).expect("flytt til rommet");
                call(&mut h, "cas_rows", json!({}))
            });
            println!("    rad {row}");
        }
        let _ = std::fs::remove_dir_all(&dir);
        return;
    }
    timed("skrive i inntastingsfeltet (w = 7)", || input(&mut h, "w = 7"));
    timed("lagre etter innskrivingen", || h.save_to(dir.join("ut3.setika")).expect("lagring"));

    println!("\n# Angreloggen: 200 steg (annenhver punktflytting og celleendring)");
    let opened = live();
    let point = id_of(&h, "P_0");
    let mut moves = Step::default();
    let mut cells = Step::default();
    for i in 0..100u32 {
        let args = json!({ "id": point, "x": -9.0 + f64::from(i) * 0.01, "y": 1.0,
                           "unitsPerPx": 0.01, "gesture": i + 1 });
        step(&mut h, &mut moves, ("move_point", args), ("draw_list", draw()));
        let mut text = String::new();
        let _ = write!(text, "{}", i + 5);
        let args = json!({ "cell": format!("A{}", i + 1), "text": text });
        step(
            &mut h,
            &mut cells,
            ("sheet_set", args),
            ("sheet_view", json!({ "row": 0, "rows": 40, "col": 0, "cols": 12 })),
        );
    }
    println!("angreloggen bruker {:.1} MiB", mib(live().saturating_sub(opened)));
    moves.print("flytte ett punkt (eget angresteg)");
    cells.print("skrive én celle (eget angresteg)");

    let mut drag = Step::default();
    for i in 0..60u32 {
        let args = json!({ "id": point, "x": -8.0 + f64::from(i) * 0.01, "y": 2.0,
                           "unitsPerPx": 0.01, "gesture": 1000 });
        step(&mut h, &mut drag, ("move_point", args), ("draw_list", draw()));
    }
    drag.print("draing av ett punkt i den store filen");
    snapshot_rounds(&mut h, point);

    println!();
    timed("angre 200 steg", || {
        for _ in 0..200 {
            assert!(h.session.undo());
        }
    });
    timed("gjøre om 200 steg", || {
        for _ in 0..200 {
            assert!(h.session.redo());
        }
    });

    println!("\n# Angreloggen, verste fall: 100 glidertrekk der 9000 celler endrer verdi");
    h.open(path).expect("åpning");
    let a = input(&mut h, "a = 1");
    call(&mut h, "update_object", json!({ "ids": [a], "patch": { "sliderStep": 0.0001 } }));
    let formulas: Vec<String> = (1..=1000).map(|r| format!("=A{r}*a")).collect();
    h.session.sheet_paste("B1", &formulas.join("\n")).expect("innliming");
    let pasted = live();
    let mut slides = Step::default();
    for i in 0..100u32 {
        let args = json!({ "id": a, "value": 1.0 + f64::from(i + 1) * 0.04, "gesture": 5000 + i });
        step(
            &mut h,
            &mut slides,
            ("set_slider", args),
            ("sheet_view", json!({ "row": 0, "rows": 40, "col": 0, "cols": 12 })),
        );
    }
    println!("angreloggen bruker {:.1} MiB", mib(live().saturating_sub(pasted)));
    slides.print("glidertrekk i den store filen (eget angresteg hver gang)");

    println!();
    timed("angre 100 steg", || {
        for _ in 0..100 {
            assert!(h.session.undo());
        }
    });
    timed("gjøre om 100 steg", || {
        for _ in 0..100 {
            assert!(h.session.redo());
        }
    });
    let _ = std::fs::remove_dir_all(&dir);
}
