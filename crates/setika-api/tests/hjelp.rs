//! Brukerhjelpen (`docs/hjelp.md`): hvert svar i hjelpen er det motoren gir, og
//! `ui/src/generated/hjelp.json` er laget av registeret og `hjelp/*.md` slik de står nå.
//!
//! Svarene kjøres som CAS-rader, slik appen og `examples/rad_runner.rs` gjør: én ny økt per
//! eksempel i registeret og per `cas`-blokk i en side.
//!
//! Kommandofilene i `hjelp/kommandoer/` (svaret, begrensningene og «Se også» per oppføring),
//! sperrelista `hjelp/sperreliste.txt` (det som ennå mangler, og som bare kan krympe), navnene i
//! fet skrift og stilen sjekkes også her.
//!
//! UPDATE_HJELP=1 cargo test -p setika-api --test hjelp

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use setika_api::commands_help::{Reference, reference};
use setika_api::{CasMode, CasResult, Session, SurfaceKind};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Sidetypene i `docs/hjelp-stil.md` som skrives i markdown (kommandooppslaget lages av registeret).
const KINDS: [&str; 5] = ["verktøy", "veiledning", "kom-i-gang", "begrep", "feilsøking"];

/// Tegnene foran en resultatlinje, som `ResultSign` i `dto.rs`.
const SIGNS: [(&str, &str); 4] = [("equals", "="), ("approx", "≈"), ("gives", "→"), ("check", "≟")];

/// Det eleven skal se i én rad, slik siden skriver det.
#[derive(Debug, Default)]
struct Expected {
    input: String,
    /// Resultatlinjene, hver med tegnet foran: `→ x = 2 ∨ x = 3`.
    answer: Vec<String>,
    note: Option<String>,
    error: Option<String>,
    /// Svaret etter ett klikk på svarformknappen (`⇄` i blokken).
    flipped: Option<Vec<String>>,
}

#[derive(Debug)]
struct Page {
    file: String,
    meta: Vec<(String, String)>,
    blocks: Vec<Vec<Expected>>,
    /// Blokkene merket ```` ```cas nytt ````: de begynner i et tomt dokument, som når teksten ber eleven
    /// starte på nytt. Ellers fortsetter en blokk i økten til blokken før, slik eleven følger siden.
    fresh: Vec<bool>,
}

impl Page {
    fn get(&self, key: &str) -> Option<&str> {
        self.meta.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    /// `flate: 3d` i forsiden: blokkene kjøres med 3D-flaten valgt, slik eleven gjør i rommet.
    fn space(&self) -> bool {
        self.get("flate") == Some("3d")
    }

    fn list(&self, key: &str) -> Vec<String> {
        self.get(key)
            .map(|v| v.split(',').map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()).collect())
            .unwrap_or_default()
    }
}

fn pages() -> Vec<Page> {
    let dir = root().join("hjelp");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("hjelp/")
        .map(|e| e.expect("fil").path())
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    files.sort();
    files.iter().map(|p| parse(p)).collect()
}

/// Leser forsiden (`key: value` mellom to `---`) og `cas`-blokkene.
fn parse(path: &Path) -> Page {
    let file = path.file_name().expect("navn").to_string_lossy().into_owned();
    parse_text(file, &std::fs::read_to_string(path).expect("lese"))
}

/// Et kodegjerde (```` ``` ```` eller `~~~`, også med innrykk som i en liste): tegnet, lengden og
/// resten av linja (markøren).
fn fence(line: &str) -> Option<(char, usize, &str)> {
    let line = line.trim_start();
    let mark = line.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let len = line.chars().take_while(|c| *c == mark).count();
    (len >= 3).then(|| (mark, len, line[len..].trim()))
}

/// Som [`parse`], for teksten i en fil. Hver kodeblokk med markøren `cas` leses, også med innrykk.
/// En blokk med en annen markør eller uten markør gir feil i stedet for å bli hoppet over: svar i
/// hjelpen står bare i `cas`-blokker, som testen kjører.
fn parse_text(file: String, text: &str) -> Page {
    let text = text.replace("\r\n", "\n");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("---"), "{file}: begynner ikke med ---");
    let mut meta = Vec::new();
    for line in lines.by_ref() {
        if line == "---" {
            break;
        }
        let (key, value) = line.split_once(':').unwrap_or_else(|| panic!("{file}: {line}"));
        meta.push((key.trim().to_owned(), value.trim().to_owned()));
    }
    let mut blocks = Vec::new();
    let mut fresh = Vec::new();
    // Den åpne blokken: gjerdet og radene.
    let mut open: Option<((char, usize), Vec<Expected>)> = None;
    for line in lines {
        match (&mut open, fence(line)) {
            (None, Some((mark, len, info))) => {
                assert!(
                    info == "cas" || info == "cas nytt",
                    "{file}: ukjent markør «{info}» på en kodeblokk; eksempler skrives i ```cas"
                );
                fresh.push(info == "cas nytt");
                open = Some(((mark, len), Vec::new()));
            }
            (Some(((mark, len), _)), Some((m, l, ""))) if m == *mark && l >= *len => {
                blocks.extend(open.take().map(|(_, rows)| rows));
            }
            (Some((_, rows)), _) => read_line(&file, rows, line.trim()),
            (None, None) => {}
        }
    }
    assert!(open.is_none(), "{file}: en kodeblokk er ikke lukket");
    Page { file, meta, blocks, fresh }
}

fn read_line(file: &str, rows: &mut Vec<Expected>, line: &str) {
    if line.trim().is_empty() {
        return;
    }
    let sign = SIGNS.iter().any(|(_, s)| line.starts_with(&format!("{s} ")));
    let Some(row) = rows.last_mut().filter(|_| {
        sign || line == "⇄" || line.starts_with("Merknad: ") || line.starts_with("Feil: ")
    }) else {
        rows.push(Expected { input: line.to_owned(), ..Default::default() });
        return;
    };
    if sign {
        match &mut row.flipped {
            Some(flipped) => flipped.push(line.to_owned()),
            None => row.answer.push(line.to_owned()),
        }
    } else if line == "⇄" {
        row.flipped = Some(Vec::new());
    } else if let Some(note) = line.strip_prefix("Merknad: ") {
        row.note = Some(note.to_owned());
    } else if let Some(error) = line.strip_prefix("Feil: ") {
        row.error = Some(error.to_owned());
    } else {
        panic!("{file}: {line}");
    }
}

/// En tekst fra grensesnittet på bokmål (`ui/src/i18n/nb.json`).
fn ui_text(key: &str) -> String {
    let nb: Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("ui/src/i18n/nb.json")).expect("nb.json"),
    )
    .expect("json");
    nb[key].as_str().expect(key).to_owned()
}

/// Ordene foran et vilkår i svaret, slik appen skriver dem (`cas.condition`).
fn condition_lead() -> String {
    ui_text("cas.condition")
}

/// En rad slik motoren ga den: resultatlinjene med LaTeX, merknaden og feilen.
struct Ran {
    row: Value,
}

impl Ran {
    fn lines(&self) -> Vec<String> {
        self.result().iter().map(|(sign, text, _)| format!("{sign} {text}")).collect()
    }

    fn result(&self) -> Vec<(&'static str, String, String)> {
        // En avgjort sammenligning står som sann eller usann, som i appen (`rowLines` i
        // `ui/src/cas/lists.ts`), ikke som motorens `true` (E150).
        if let Some(truth) = self.row["boolean"].as_bool() {
            let text = ui_text(if truth { "lists.true" } else { "lists.false" });
            let latex = format!("\\text{{{text}}}");
            return vec![("→", text, latex)];
        }
        let lines = self.row["result"].as_array().cloned().unwrap_or_default();
        lines
            .iter()
            .map(|line| {
                let sign =
                    SIGNS.iter().find(|(name, _)| line["sign"] == *name).map_or("?", |(_, s)| *s);
                let mut text = line["value"]["text"].as_str().unwrap_or_default().to_owned();
                let mut latex = line["value"]["latex"].as_str().unwrap_or_default().to_owned();
                // Vilkåret står bak svaret, som i appen (`ResultLines.tsx`, `cas.condition` i nb.json):
                // «-1/(r - 1) gjelder når |r| < 1».
                if let Some(condition) = line["condition"]["text"].as_str() {
                    let lead = condition_lead();
                    let condition = condition.strip_prefix("når ").unwrap_or(condition);
                    text = format!("{text} {lead} {condition}");
                    let condition = line["condition"]["latex"].as_str().unwrap_or_default();
                    latex = format!("{latex} \\text{{ {lead} }} {condition}");
                }
                (sign, text, latex)
            })
            .collect()
    }

    fn message(&self, key: &str) -> Option<String> {
        self.row[key]["message"].as_str().map(str::to_owned)
    }

    fn code(&self) -> Option<String> {
        self.row["error"]["code"].as_str().map(str::to_owned)
    }

    /// Til `hjelp.json`: det appen og nettsiden viser.
    fn shown(&self) -> Value {
        let answer: Vec<Value> = self
            .result()
            .into_iter()
            .map(|(sign, text, latex)| json!({ "sign": sign, "text": text, "latex": latex }))
            .collect();
        json!({ "answer": answer, "note": self.message("note"), "error": self.message("error") })
    }
}

/// Kjører radene i én ny økt.
fn run(inputs: &[(&str, bool)]) -> Vec<(Ran, Option<Ran>)> {
    run_in(&mut new_session(false), inputs)
}

/// En ny økt, med 3D-flaten valgt når `space` er sann (`flate: 3d`, som `space` i `rad_runner`).
fn new_session(space: bool) -> Session {
    let mut session = Session::new();
    if space {
        session.set_surface(SurfaceKind::Space);
    }
    session
}

/// Kjører radene som nye rader nederst i CAS, etter radene som alt står i økten. En rad med feil
/// som motoren ikke tar inn i dokumentet (`RegLin(A1:B4)` uten regneark), får ikke noe nummer, så
/// neste rad får nummeret etter den siste som står. `flip` er radene som får ett klikk på
/// svarformknappen etterpå; de gis tilbake to ganger, før og etter klikket.
fn run_in(session: &mut Session, inputs: &[(&str, bool)]) -> Vec<(Ran, Option<Ran>)> {
    inputs
        .iter()
        .map(|(input, flip)| {
            let n = session.cas_rows().len() + 1;
            let row = match session.cas_eval(n, input, CasMode::Exact) {
                CasResult::Ok { row } => serde_json::to_value(row).expect("rad"),
                CasResult::Error { error, .. } => json!({ "error": error }),
            };
            let flipped = flip.then(|| {
                session.cas_flip(n);
                Ran {
                    row: serde_json::to_value(session.cas_rows().swap_remove(n - 1)).expect("rad"),
                }
            });
            (Ran { row }, flipped)
        })
        .collect()
}

/// Kjører blokkene i en side etter hverandre i én økt, i rekkefølgen de står, slik eleven følger
/// trinnene i samme dokument. En blokk merket `cas nytt` begynner i en ny økt.
fn run_page(page: &Page) -> Vec<Vec<(Ran, Option<Ran>)>> {
    let mut session = new_session(page.space());
    page.blocks
        .iter()
        .zip(&page.fresh)
        .map(|(block, fresh)| {
            if *fresh {
                session = new_session(page.space());
            }
            let inputs: Vec<_> =
                block.iter().map(|r| (r.input.as_str(), r.flipped.is_some())).collect();
            run_in(&mut session, &inputs)
        })
        .collect()
}

/// Avvikene mellom det siden skriver og det motoren gir, for én rad.
fn compare(place: &str, expected: &Expected, ran: &Ran, flipped: Option<&Ran>) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut differ = |what: &str, wanted: String, found: String| {
        if wanted != found {
            wrong.push(format!(
                "{place}: {}: {what}\n  skrevet: {wanted}\n  motoren: {found}",
                expected.input
            ));
        }
    };
    differ("svar", expected.answer.join(" | "), ran.lines().join(" | "));
    differ("merknad", format!("{:?}", expected.note), format!("{:?}", ran.message("note")));
    differ("feil", format!("{:?}", expected.error), format!("{:?}", ran.message("error")));
    if let (Some(wanted), Some(found)) = (&expected.flipped, flipped) {
        differ("svar etter ⇄", wanted.join(" | "), found.lines().join(" | "));
    }
    if expected.answer.is_empty() && expected.error.is_none() {
        wrong.push(format!("{place}: {}: raden har verken svar eller feil", expected.input));
    }
    wrong
}

/// Svarene i registeret: `(oppføring, eksempel, kjørt)` for hvert eksempel med lagret svar.
fn registry_answers(entries: &[Reference]) -> Vec<(usize, usize, Ran)> {
    let mut ran = Vec::new();
    for (e, entry) in entries.iter().enumerate() {
        for (x, example) in entry.examples.iter().enumerate() {
            if example.answer.is_none() {
                continue;
            }
            let setup = example.example.setup.iter().map(|s| (s.as_str(), false));
            let rows: Vec<_> = setup.chain([(example.example.line.as_str(), false)]).collect();
            let (last, _) = run(&rows).pop().expect("rad");
            ran.push((e, x, last));
        }
    }
    ran
}

#[test]
fn every_stored_answer_in_the_registry_is_what_the_engine_gives() {
    let entries = reference();
    let ran = registry_answers(&entries);
    assert!(!ran.is_empty(), "ingen eksempler med lagret svar");
    let mut wrong = Vec::new();
    for (e, x, got) in &ran {
        let entry = &entries[*e];
        let example = &entry.examples[*x];
        let wanted: Vec<&str> = example.answer.as_deref().unwrap_or_default().lines().collect();
        if wanted != got.lines() || got.message("error").is_some() {
            wrong.push(format!(
                "{}: {}\n  lagret: {wanted:?}\n  motoren: {:?} {:?}",
                entry.id,
                example.example.line,
                got.lines(),
                got.message("error")
            ));
        }
    }
    assert!(wrong.is_empty(), "{} avvik:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn every_answer_in_the_pages_is_what_the_engine_gives() {
    let pages = pages();
    assert!(!pages.is_empty(), "ingen sider i hjelp/");
    let errors: Map<String, Value> = serde_json::from_str(
        &std::fs::read_to_string(root().join("ui/src/i18n/errors/nb.json")).expect("nb.json"),
    )
    .expect("json");
    let entries = reference();
    let mut wrong = Vec::new();
    let mut ids = BTreeSet::new();
    for page in &pages {
        let file = &page.file;
        let id = page.get("id").unwrap_or_default();
        if format!("{id}.md") != *file {
            wrong.push(format!("{file}: id «{id}» er ikke filnavnet"));
        }
        ids.insert(id.to_owned());
        if !page.get("type").is_some_and(|k| KINDS.contains(&k)) {
            wrong.push(format!("{file}: type må være en av {KINDS:?}"));
        }
        for key in ["title", "summary"] {
            if page.get(key).is_none_or(str::is_empty) {
                wrong.push(format!("{file}: mangler {key}"));
            }
        }
        for name in page.list("commands") {
            if !entries.iter().any(|e| e.id == name) {
                wrong.push(format!("{file}: kommandoen {name} finnes ikke i registeret"));
            }
        }
        let codes = page.list("errors");
        for code in &codes {
            if !errors.contains_key(&format!("error.{code}")) {
                wrong.push(format!("{file}: feilkoden {code} finnes ikke i errors/nb.json"));
            }
        }
        if page.get("flate").is_some_and(|f| f != "3d") {
            wrong.push(format!("{file}: flate kan bare være 3d"));
        }
        if page.get("type") == Some("feilsøking") && codes.is_empty() {
            wrong.push(format!("{file}: en feilsøkingsside oppgir feilkodene den gjelder"));
        }
        let text = std::fs::read_to_string(root().join("hjelp").join(file)).expect("siden");
        wrong.extend(broken_links(file, &text, &entries));
        // En side uten svar å vise (filer, eksamen, paneler uten CAS) trenger ingen blokk.
        if page.blocks.iter().any(Vec::is_empty) {
            wrong.push(format!("{file}: en cas-blokk er tom"));
        }
        wrong.extend(block_errors(page, &codes));
    }
    assert_eq!(ids.len(), pages.len(), "to sider har samme id");
    assert!(wrong.is_empty(), "{} avvik:\n{}", wrong.len(), wrong.join("\n"));
}

/// Kjører `cas`-blokkene i en side og gir avvikene fra det siden skriver.
fn block_errors(page: &Page, codes: &[String]) -> Vec<String> {
    let mut wrong = Vec::new();
    for (b, (block, ran)) in page.blocks.iter().zip(run_page(page)).enumerate() {
        for (expected, (ran, flipped)) in block.iter().zip(ran) {
            let place = format!("{}, blokk {}", page.file, b + 1);
            wrong.extend(compare(&place, expected, &ran, flipped.as_ref()));
            if let Some(code) = ran.code().filter(|c| !codes.contains(c)) {
                wrong.push(format!("{place}: feilkoden {code} står ikke i errors:"));
            }
        }
    }
    wrong
}

/// Negativ prøve: en `cas`-blokk med innrykk (i en liste) leses og sjekkes, så et galt svar der
/// gir avvik i stedet for å bli hoppet over.
#[test]
fn an_indented_block_with_a_wrong_answer_is_caught() {
    let text =
        "---\nid: prove\n---\n\n1. Skriv:\n\n   ```cas\n   Løs(x^2 = 4)\n   → x = 3\n   ```\n";
    let page = parse_text("prove.md".into(), text);
    assert_eq!(page.blocks.len(), 1, "blokken med innrykk ble ikke lest");
    let wrong = block_errors(&page, &[]);
    assert!(wrong.iter().any(|w| w.contains("x = 3")), "{wrong:?}");
}

/// Negativ prøve: blokkene på en side kjøres i samme økt, så en blokk som definerer et navn på nytt
/// gir avvik. Med `cas nytt` begynner blokken i et tomt dokument og får svaret.
#[test]
fn the_blocks_on_a_page_share_one_session() {
    let block = "```cas\nf(x) := x^2\n→ f(x) = x^2\n```\n";
    let text = format!("---\nid: prove\n---\n\n{block}\n{block}");
    let wrong = block_errors(&parse_text("prove.md".into(), &text), &[]);
    assert!(wrong.iter().any(|w| w.contains("blokk 2")), "{wrong:?}");
    let fresh = text.replacen("```cas\nf", "```cas nytt\nf", 2);
    assert_eq!(block_errors(&parse_text("prove.md".into(), &fresh), &[]), Vec::<String>::new());
}

/// Negativ prøve: en kodeblokk med en annen markør enn `cas`, eller uten markør, gir feil.
#[test]
#[should_panic(expected = "ukjent markør")]
fn a_block_with_an_unknown_marker_fails() {
    parse_text("prove.md".into(), "---\nid: prove\n---\n\n```CAS\nLøs(x = 1)\n→ x = 3\n```\n");
}

#[test]
#[should_panic(expected = "ukjent markør")]
fn a_block_without_a_marker_fails() {
    parse_text("prove.md".into(), "---\nid: prove\n---\n\n```\nLøs(x = 1)\n→ x = 3\n```\n");
}

#[test]
#[should_panic(expected = "ukjent markør")]
fn a_cas_block_with_extra_words_fails() {
    parse_text("prove.md".into(), "---\nid: prove\n---\n\n~~~cas numerisk\nLøs(x = 1)\n~~~\n");
}

/// `hjelp.json`: registeret på bokmål med svarene fra motoren og stien til kommandofila
/// (`file`, eller `null`), og sidene i `hjelp/` med forsiden og radene i hver `cas`-blokk.
/// Markdown-teksten leses av `ui/scripts/hjelp.mjs`.
fn export() -> String {
    let entries = reference();
    let mut ran = registry_answers(&entries).into_iter();
    let mut commands = serde_json::to_value(&entries).expect("registeret");
    let mut next = ran.next();
    let slugs = slugs(&entries);
    for (e, entry) in commands.as_array_mut().expect("liste").iter_mut().enumerate() {
        let file = format!("kommandoer/{}.md", slugs[e]);
        entry["slug"] = json!(slugs[e]);
        entry["file"] = json!(root().join("hjelp").join(&file).is_file().then_some(file));
        for (x, example) in
            entry["examples"].as_array_mut().expect("eksempler").iter_mut().enumerate()
        {
            if let Some((_, _, got)) = next.take_if(|(a, b, _)| (*a, *b) == (e, x)) {
                example["shown"] = got.shown();
                next = ran.next();
            }
        }
    }
    let pages: Vec<Value> = pages()
        .iter()
        .map(|page| {
            let blocks: Vec<Value> = page
                .blocks
                .iter()
                .zip(run_page(page))
                .map(|(block, ran)| {
                    let rows: Vec<Value> = block
                        .iter()
                        .zip(ran)
                        .map(|(expected, (ran, flipped))| {
                            json!({
                                "input": expected.input,
                                "shown": ran.shown(),
                                "flipped": flipped.map(|f| f.shown()),
                            })
                        })
                        .collect();
                    Value::Array(rows)
                })
                .collect();
            json!({
                "id": page.get("id"),
                "file": page.file,
                "type": page.get("type"),
                "title": page.get("title"),
                "summary": page.get("summary"),
                "commands": page.list("commands"),
                "errors": page.list("errors"),
                "blocks": blocks,
            })
        })
        .collect();
    let all = json!({
        "_": "GENERERT av crates/setika-api/tests/hjelp.rs. Ikke rediger. Oppdater med: UPDATE_HJELP=1 cargo test -p setika-api --test hjelp",
        "commands": commands,
        "pages": pages,
    });
    serde_json::to_string_pretty(&all).expect("json") + "\n"
}

#[test]
fn generated_help_is_current() {
    let path = root().join("ui/src/generated/hjelp.json");
    let wanted = export();
    if std::env::var_os("UPDATE_HJELP").is_some() {
        std::fs::write(&path, wanted).expect("skrive");
        return;
    }
    let found = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
    assert!(
        found == wanted,
        "ui/src/generated/hjelp.json stemmer ikke med registeret og hjelp/. Kjør: UPDATE_HJELP=1 \
         cargo test -p setika-api --test hjelp"
    );
}

// ---------------------------------------------------------------------------------------------
// Lenker og kommandofiler

/// Lenkene i en side eller kommandofil: `kommando:Navn` må finnes i registeret, og `side.md`
/// må være en side i `hjelp/`. Andre lenker avvises (også av `ui/scripts/hjelp.mjs`).
fn broken_links(file: &str, text: &str, entries: &[Reference]) -> Vec<String> {
    let mut wrong = Vec::new();
    for (n, line) in text.lines().enumerate() {
        for target in line.split("](").skip(1).filter_map(|rest| rest.split_once(')')).map(|t| t.0)
        {
            let at = format!("{file}:{}", n + 1);
            if let Some(name) = target.strip_prefix("kommando:") {
                if !entries.iter().any(|e| e.id == name) {
                    wrong.push(format!("{at}: kommando:{name} finnes ikke i registeret"));
                }
            } else if let Some(id) = target.strip_suffix(".md") {
                let page =
                    id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
                if !page || !root().join("hjelp").join(target).is_file() {
                    wrong.push(format!("{at}: lenken til {target} peker ikke på en side i hjelp/"));
                }
            } else {
                wrong.push(format!("{at}: lenken {target} går ut av hjelpen"));
            }
        }
    }
    wrong
}

/// Filnavnet (uten `.md`) for hver oppføring: navnet med små bokstaver, æ ø å som ae o a, og
/// andre tegn som `-`. Gir to navn samme filnavn (bare `Min` og `min`), får navnet med liten
/// forbokstav `-funksjon` til slutt. Samme verdi er adressen på nettet (`slug` i hjelp.json).
fn slugs(entries: &[Reference]) -> Vec<String> {
    let base = |name: &str| {
        let mut out = String::new();
        for c in name.to_lowercase().chars() {
            match c {
                'æ' => out.push_str("ae"),
                'ø' => out.push('o'),
                'å' => out.push('a'),
                c if c.is_ascii_alphanumeric() => out.push(c),
                _ if out.ends_with('-') || out.is_empty() => {}
                _ => out.push('-'),
            }
        }
        out.trim_end_matches('-').to_owned()
    };
    entries
        .iter()
        .map(|e| {
            let slug = base(&e.id);
            let shared = entries.iter().filter(|o| base(&o.id) == slug).count() > 1;
            if shared && e.id.starts_with(char::is_lowercase) {
                format!("{slug}-funksjon")
            } else {
                slug
            }
        })
        .collect()
}

/// Overskriftene i en kommandofil, i denne rekkefølgen; `Svaret` er påkrevd (type A i
/// `docs/hjelp-stil.md`; beskrivelse, skrivemåter og eksempler kommer fra registeret).
const SECTIONS: [&str; 3] = ["Svaret", "Begrensninger", "Se også"];

/// Filene i `hjelp/kommandoer/`, uten malen (`_mal.md`).
fn command_files() -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(root().join("hjelp/kommandoer"))
        .expect("hjelp/kommandoer/")
        .map(|e| e.expect("fil").path())
        .filter(|p| !p.file_name().expect("navn").to_string_lossy().starts_with('_'))
        .collect();
    files.sort();
    files
}

/// Avvikene i én kommandofil: forsiden, overskriftene, lenkene og at den hører til oppføringen.
fn command_file_errors(path: &Path, entries: &[Reference], slugs: &[String]) -> Vec<String> {
    let name = path.file_name().expect("navn").to_string_lossy().into_owned();
    let file = format!("kommandoer/{name}");
    let mut wrong = Vec::new();
    let Some(stem) = name.strip_suffix(".md") else {
        return vec![format!("{file}: bare .md-filer hører hjemme i hjelp/kommandoer/")];
    };
    let text = std::fs::read_to_string(path).expect("lese").replace("\r\n", "\n");
    let lines: Vec<&str> = text.lines().collect();
    let command = match lines.as_slice() {
        ["---", front, "---", ..] => front.strip_prefix("kommando:").map(str::trim),
        _ => None,
    };
    let Some(command) = command else {
        return vec![format!("{file}: begynner ikke med forsiden ---, kommando: Navn, ---")];
    };
    match entries.iter().position(|e| e.id == command) {
        None => wrong.push(format!("{file}: {command} er ikke en oppføring i registeret")),
        Some(i) if slugs[i] != stem => {
            wrong.push(format!("{file}: filen for {command} skal hete kommandoer/{}.md", slugs[i]));
        }
        Some(_) => {}
    }
    let mut seen: Vec<&str> = Vec::new();
    let mut section = "";
    for (n, line) in lines.iter().enumerate().skip(3) {
        let at = format!("{file}:{}", n + 1);
        if fence(line).is_some() {
            wrong.push(format!(
                "{at}: kodeblokker hører ikke hjemme her; eksemplene står i registeret med .gives(…)"
            ));
        } else if let Some(heading) = line.strip_prefix("## ") {
            let place = SECTIONS.iter().position(|s| *s == heading);
            let last = seen.last().and_then(|l| SECTIONS.iter().position(|s| s == l));
            match place {
                Some(p) if last.is_none_or(|l| p > l) => seen.push(SECTIONS[p]),
                Some(_) => {
                    wrong.push(format!("{at}: overskriftene står i rekkefølgen {SECTIONS:?}"));
                }
                None => wrong.push(format!("{at}: overskriften må være en av {SECTIONS:?}")),
            }
            section = heading;
        } else if line.starts_with('#') {
            wrong.push(format!("{at}: bare overskriftene {SECTIONS:?} (med ##) er lov"));
        } else if section == "Se også" && !line.trim().is_empty() {
            let ok = line.starts_with("- [") && line.contains("](kommando:");
            let own = line.contains(&format!("](kommando:{command})"));
            if !ok || own {
                wrong.push(format!(
                    "{at}: hvert punkt under Se også er `- [Navn](kommando:Navn): hva som skiller dem`, til en annen oppføring"
                ));
            }
        } else if section.is_empty() && !line.trim().is_empty() {
            wrong.push(format!("{at}: tekst før første overskrift"));
        }
    }
    if seen.first() != Some(&"Svaret") {
        wrong.push(format!("{file}: mangler ## Svaret"));
    }
    wrong.extend(broken_links(&file, &text, entries));
    wrong
}

#[test]
fn every_command_file_belongs_to_an_entry_and_has_the_sections() {
    let entries = reference();
    let slugs = slugs(&entries);
    let mut unique = BTreeSet::new();
    for slug in &slugs {
        assert!(unique.insert(slug.to_lowercase()), "to oppføringer får filnavnet {slug}.md");
    }
    let files = command_files();
    assert!(!files.is_empty(), "ingen filer i hjelp/kommandoer/");
    let wrong: Vec<String> =
        files.iter().flat_map(|path| command_file_errors(path, &entries, &slugs)).collect();
    assert!(wrong.is_empty(), "{} avvik:\n{}", wrong.len(), wrong.join("\n"));
}

// ---------------------------------------------------------------------------------------------
// T2: dekning med sperreliste

/// Det som mangler nå: oppføringer uten kommandofil, og eksempler (`Navn | linje`) uten lagret
/// svar som CAS gir et svar på. Et eksempel uten CAS i feltene, eller som gir en feil eller ingen
/// svarlinje i CAS (3D-objekter, figurer), kan ikke ha et svar; det kommer i den tredje lista, med
/// det motoren ga, og må stå i `hjelp/uten-svar.txt`.
fn missing(entries: &[Reference]) -> (Vec<String>, Vec<String>, Vec<(String, String)>) {
    let slugs = slugs(entries);
    let files: Vec<String> = entries
        .iter()
        .zip(&slugs)
        .filter(|(_, slug)| !root().join(format!("hjelp/kommandoer/{slug}.md")).is_file())
        .map(|(e, _)| e.id.clone())
        .collect();
    let (mut answers, mut without) = (Vec::new(), Vec::new());
    for entry in entries {
        for example in &entry.examples {
            let in_cas = example.example.fields.contains(&setika_api::commands_help::Field::Cas);
            if example.answer.is_some() {
                continue;
            }
            let key = format!("{} | {}", entry.id, example.example.line);
            if !in_cas {
                without.push((key, "ikke CAS".to_owned()));
                continue;
            }
            if entry.interface {
                without.push((key, "grensesnittet utfører den".to_owned()));
                continue;
            }
            let setup = example.example.setup.iter().map(|s| (s.as_str(), false));
            let rows: Vec<_> = setup.chain([(example.example.line.as_str(), false)]).collect();
            let (last, _) = run(&rows).pop().expect("rad");
            match (last.code(), last.lines().is_empty()) {
                (None, false) => answers.push(key),
                (Some(code), _) => without.push((key, format!("feil {code}"))),
                (None, true) => without.push((key, "ingen svarlinje".to_owned())),
            }
        }
    }
    (files, answers, without)
}

/// `hjelp/uten-svar.txt`: eksemplene som ikke kan ha lagret svar, `Navn | linje | grunn`.
fn without_answer() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(root().join("hjelp/uten-svar.txt")).expect("uten-svar");
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|line| {
            let mut parts = line.splitn(3, " | ");
            let (name, example) =
                (parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
            (format!("{name} | {example}"), parts.next().unwrap_or_default().trim().to_owned())
        })
        .collect()
}

/// Sperrelista: linjene under `[kommandofil]` og `[lagret svar]`; `#` er kommentarer.
fn blocklist() -> (Vec<String>, Vec<String>) {
    let text = std::fs::read_to_string(root().join("hjelp/sperreliste.txt")).expect("sperreliste");
    let (mut files, mut answers) = (Vec::new(), Vec::new());
    let mut list: Option<&mut Vec<String>> = None;
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        match line {
            "[kommandofil]" => list = Some(&mut files),
            "[lagret svar]" => list = Some(&mut answers),
            _ => list.as_mut().expect("en linje før [kommandofil]").push(line.to_owned()),
        }
    }
    (files, answers)
}

/// Forskjellen mellom det som mangler og lista, i begge retninger. Lista er en multimengde, for
/// to eksempler i samme oppføring kan ha samme linje med ulike setup-rader.
fn ratchet(what: &str, mut missing: Vec<String>, mut listed: Vec<String>) -> Vec<String> {
    missing.sort();
    listed.sort();
    let mut wrong = Vec::new();
    let (mut m, mut l) = (missing.iter().peekable(), listed.iter().peekable());
    loop {
        match (m.peek(), l.peek()) {
            (Some(a), Some(b)) if a == b => {
                m.next();
                l.next();
            }
            (Some(a), b) if b.is_none_or(|b| a < b) => {
                wrong.push(format!("[{what}] mangler og står ikke på lista (lag den): {a}"));
                m.next();
            }
            (_, Some(b)) => {
                wrong.push(format!("[{what}] er ferdig eller finnes ikke (fjern linja): {b}"));
                l.next();
            }
            (None, None) => break,
            (Some(_), None) => unreachable!(),
        }
    }
    wrong
}

#[test]
fn the_blocklist_lists_exactly_what_is_missing() {
    let entries = reference();
    let (files, answers, without) = missing(&entries);
    let (listed_files, listed_answers) = blocklist();
    let mut wrong = ratchet("kommandofil", files, listed_files);
    wrong.extend(ratchet("lagret svar", answers, listed_answers));
    assert!(
        wrong.is_empty(),
        "hjelp/sperreliste.txt stemmer ikke (docs/hjelp.md, «Sperrelista»):\n{}",
        wrong.join("\n")
    );
    let listed = without_answer();
    let mut wrong: Vec<String> = listed
        .iter()
        .filter(|(_, reason)| reason.is_empty())
        .map(|(key, _)| format!("mangler grunn: {key}"))
        .collect();
    let found = without.iter().map(|(key, _)| key.clone()).collect();
    for line in ratchet("uten svar", found, listed.into_iter().map(|(key, _)| key).collect()) {
        let key = line.rsplit_once(": ").map_or("", |(_, k)| k);
        let ran = without.iter().find(|(k, _)| k == key).map_or("", |(_, r)| r.as_str());
        wrong.push(format!("{line} (motoren: {ran})"));
    }
    assert!(
        wrong.is_empty(),
        "hjelp/uten-svar.txt stemmer ikke (docs/hjelp.md, «Lagret svar»):\n{}",
        wrong.join("\n")
    );
}

// ---------------------------------------------------------------------------------------------
// T3 og T4: navn i fet skrift og stil

/// Alle markdown-filer i hjelpen: sidene, kommandofilene og malen.
fn markdown_files() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for dir in ["", "kommandoer/"] {
        let mut files: Vec<PathBuf> = std::fs::read_dir(root().join("hjelp").join(dir))
            .expect("hjelp/")
            .map(|e| e.expect("fil").path())
            .filter(|p| p.extension().is_some_and(|x| x == "md"))
            .collect();
        files.sort();
        for path in files {
            let name = format!("{dir}{}", path.file_name().expect("navn").to_string_lossy());
            out.push((name, std::fs::read_to_string(&path).expect("lese").replace("\r\n", "\n")));
        }
    }
    out
}

/// Teksten leseren ser som løpende tekst, linje for linje: kodeblokker, `kode`, `$…$` og
/// `$$…$$` er byttet med mellomrom, forsiden er tom bortsett fra verdiene i `title:` og
/// `summary:`. Linjenumrene er de samme som i fila.
fn prose(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut front = text.starts_with("---\n");
    let mut fence = false;
    let mut display = false;
    for (n, line) in text.lines().enumerate() {
        if front {
            if n > 0 && line == "---" {
                front = false;
                out.push(String::new());
            } else {
                let value = ["title:", "summary:"].iter().find_map(|k| line.strip_prefix(k));
                out.push(value.map_or(String::new(), |v| format!("      {v}")));
            }
            continue;
        }
        if line.trim_start().starts_with("```") {
            fence = !fence;
            out.push(String::new());
            continue;
        }
        if fence {
            out.push(String::new());
            continue;
        }
        let mut masked = String::new();
        let mut chars = line.chars().peekable();
        let mut code = false;
        let mut math = false;
        while let Some(c) = chars.next() {
            if !code && c == '$' && chars.peek() == Some(&'$') {
                chars.next();
                display = !display;
                masked.push_str("  ");
            } else if !display && !math && c == '`' {
                code = !code;
                masked.push(' ');
            } else if !display && !code && c == '$' {
                math = !math;
                masked.push(' ');
            } else if display || code || math {
                masked.push(' ');
            } else {
                masked.push(c);
            }
        }
        out.push(masked);
    }
    out
}

/// Teksten i fet skrift (`**…**`) i løpende tekst, med linjenummer.
fn bold(lines: &[String]) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (n, line) in lines.iter().enumerate() {
        let parts: Vec<&str> = line.split("**").collect();
        // Delene med oddetall er inni `**…**`, når det finnes en lukkende `**` etter dem.
        for (i, inside) in parts.iter().enumerate().skip(1).step_by(2) {
            if i + 1 < parts.len() {
                out.push((n + 1, (*inside).to_owned()));
            }
        }
    }
    out
}

/// Navnene en fet tekst kan være: verdiene i `nb.json`, navnene i registeret og tegnene på
/// svarformknappen (`FORM_SIGN` i `CasRow.tsx`).
fn interface_names(entries: &[Reference]) -> BTreeSet<String> {
    fn strings(value: &Value, out: &mut BTreeSet<String>) {
        match value {
            Value::String(s) => {
                out.insert(s.clone());
            }
            Value::Object(map) => map.values().for_each(|v| strings(v, out)),
            Value::Array(list) => list.iter().for_each(|v| strings(v, out)),
            _ => {}
        }
    }
    let mut names = BTreeSet::new();
    let nb: Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("ui/src/i18n/nb.json")).expect("nb.json"),
    )
    .expect("json");
    strings(&nb, &mut names);
    for e in entries {
        names.insert(e.id.clone());
        names.extend(e.aliases.iter().cloned());
    }
    let row =
        std::fs::read_to_string(root().join("ui/src/components/cas/CasRow.tsx")).expect("CasRow");
    let signs =
        row.lines().find(|l| l.starts_with("const FORM_SIGN")).expect("FORM_SIGN i CasRow.tsx");
    names.extend(signs.split('"').skip(1).step_by(2).map(str::to_owned));
    names
}

/// Unntakene for fet skrift: `tekst | grunn` per linje i `hjelp/fet-unntak.txt`.
fn bold_exceptions() -> Vec<(String, String)> {
    std::fs::read_to_string(root().join("hjelp/fet-unntak.txt"))
        .expect("fet-unntak.txt")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (text, why) = l.split_once(" | ").unwrap_or_else(|| panic!("uten grunn: {l}"));
            (text.trim().to_owned(), why.trim().to_owned())
        })
        .collect()
}

#[test]
fn bold_text_is_a_name_in_the_app() {
    let entries = reference();
    let names = interface_names(&entries);
    let exceptions = bold_exceptions();
    let mut used = BTreeSet::new();
    let mut wrong = Vec::new();
    for (file, text) in markdown_files() {
        for (n, inside) in bold(&prose(&text)) {
            if names.contains(&inside) {
                continue;
            }
            if exceptions.iter().any(|(e, _)| *e == inside) {
                used.insert(inside);
                continue;
            }
            wrong.push(format!(
                "hjelp/{file}:{n}: **{inside}** finnes ikke i nb.json, registeret eller på svarformknappen"
            ));
        }
    }
    for (text, why) in &exceptions {
        assert!(!why.is_empty(), "fet-unntak.txt: {text} mangler grunn");
        if !used.contains(text) {
            wrong.push(format!("hjelp/fet-unntak.txt: {text} brukes ikke lenger (fjern linja)"));
        }
    }
    assert!(wrong.is_empty(), "{} avvik:\n{}", wrong.len(), wrong.join("\n"));
}

/// Ord og vendinger stilguiden forbyr (`docs/hjelp-stil.md` 3). `*` til slutt tar også bøyde
/// former; uten `*` er det bare ordet selv («enkelte» er lov, «enkelt» ikke).
const FORBIDDEN: [&str; 6] =
    ["enkelt", "kraftig*", "intuitiv*", "sømløs*", "selvsagt", "det er bare å"];

/// Om et forbudt ord står som eget ord i linja (som allerede har små bokstaver).
fn forbidden_at(line: &str, word: &str) -> bool {
    let (word, inflected) = word.strip_suffix('*').map_or((word, false), |w| (w, true));
    line.match_indices(word).any(|(i, _)| {
        let before = line[..i].chars().next_back();
        let after = line[i + word.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric)
            && (inflected || !after.is_some_and(char::is_alphanumeric))
    })
}

/// Emojier og bildetegn. `✓` (U+2713) er tegnet på svarformknappen og er lov; `⇄` og
/// matematiske tegn ligger utenfor områdene.
fn emoji(c: char) -> bool {
    c != '✓'
        && matches!(
            c as u32,
            0x1F000..=0x1FAFF
                | 0x2600..=0x27BF
                | 0x2B50
                | 0x2B55
                | 0x231A..=0x231B
                | 0x23E9..=0x23FA
                | 0xFE0F
                | 0x200D
        )
}

/// Desimalkomma: siffer, komma, siffer.
fn decimal_comma(line: &str) -> bool {
    let chars: Vec<char> = line.chars().collect();
    chars.windows(3).any(|w| w[0].is_ascii_digit() && w[1] == ',' && w[2].is_ascii_digit())
}

/// Stilfeilene i én fil, med linjenummer.
fn style_errors(file: &str, text: &str) -> Vec<String> {
    let mut wrong = Vec::new();
    for (n, line) in prose(text).iter().enumerate() {
        let at = format!("hjelp/{file}:{}", n + 1);
        let lower = line.to_lowercase();
        for word in FORBIDDEN {
            if forbidden_at(&lower, word) {
                wrong
                    .push(format!("{at}: «{}» (docs/hjelp-stil.md 3)", word.trim_end_matches('*')));
            }
        }
        if line.contains('—') {
            wrong.push(format!("{at}: tankestrek (—)"));
        }
        if line.contains('!') {
            wrong.push(format!("{at}: utropstegn"));
        }
        if let Some(c) = line.chars().find(|c| emoji(*c)) {
            wrong.push(format!("{at}: emoji {c:?}"));
        }
        if decimal_comma(line) {
            wrong.push(format!("{at}: desimalkomma; desimaltegnet er punktum"));
        }
    }
    wrong
}

#[test]
fn the_help_follows_the_style_guide() {
    let wrong: Vec<String> =
        markdown_files().iter().flat_map(|(file, text)| style_errors(file, text)).collect();
    assert!(wrong.is_empty(), "{} avvik:\n{}", wrong.len(), wrong.join("\n"));
}
