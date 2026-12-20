//! Brukerhjelpen (`docs/hjelp.md`): hvert svar i hjelpen er det motoren gir, og
//! `ui/src/generated/hjelp.json` er laget av registeret og `hjelp/*.md` slik de står nå.
//!
//! Svarene kjøres som CAS-rader, slik appen og `examples/rad_runner.rs` gjør: én ny økt per
//! eksempel i registeret og per `cas`-blokk i en side.
//!
//! UPDATE_HJELP=1 cargo test -p setika-api --test hjelp

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use setika_api::commands_help::{Reference, reference};
use setika_api::{CasMode, CasResult, Session};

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
}

impl Page {
    fn get(&self, key: &str) -> Option<&str> {
        self.meta.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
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
    let text = std::fs::read_to_string(path).expect("lese").replace("\r\n", "\n");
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
    let mut block: Option<Vec<Expected>> = None;
    for line in lines {
        match (&mut block, line.trim_end()) {
            (None, "```cas") => block = Some(Vec::new()),
            (Some(_), "```") => blocks.push(block.take().expect("blokk")),
            (Some(rows), line) => read_line(&file, rows, line),
            (None, _) => {}
        }
    }
    assert!(block.is_none(), "{file}: en cas-blokk er ikke lukket");
    Page { file, meta, blocks }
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

/// En rad slik motoren ga den: resultatlinjene med LaTeX, merknaden og feilen.
struct Ran {
    row: Value,
}

impl Ran {
    fn lines(&self) -> Vec<String> {
        self.result().iter().map(|(sign, text, _)| format!("{sign} {text}")).collect()
    }

    fn result(&self) -> Vec<(&'static str, String, String)> {
        let lines = self.row["result"].as_array().cloned().unwrap_or_default();
        lines
            .iter()
            .map(|line| {
                let sign =
                    SIGNS.iter().find(|(name, _)| line["sign"] == *name).map_or("?", |(_, s)| *s);
                let text = line["value"]["text"].as_str().unwrap_or_default().to_owned();
                let latex = line["value"]["latex"].as_str().unwrap_or_default().to_owned();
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

/// Kjører radene i én ny økt. `flip` er radene som får ett klikk på svarformknappen etterpå; de
/// gis tilbake to ganger, før og etter klikket.
fn run(inputs: &[(&str, bool)]) -> Vec<(Ran, Option<Ran>)> {
    let mut session = Session::new();
    inputs
        .iter()
        .enumerate()
        .map(|(i, (input, flip))| {
            let row = match session.cas_eval(i + 1, input, CasMode::Exact) {
                CasResult::Ok { row } => serde_json::to_value(row).expect("rad"),
                CasResult::Error { error, .. } => json!({ "error": error }),
            };
            let flipped = flip.then(|| {
                session.cas_flip(i + 1);
                Ran { row: serde_json::to_value(session.cas_rows().swap_remove(i)).expect("rad") }
            });
            (Ran { row }, flipped)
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
fn see_also_names_entries_in_the_registry() {
    let entries = reference();
    let ids: BTreeSet<&str> = entries.iter().map(|e| e.id.as_str()).collect();
    let missing: Vec<_> = entries
        .iter()
        .filter_map(|e| e.facts.as_ref().map(|f| (e, f)))
        .flat_map(|(e, f)| f.see_also.iter().map(move |s| (e.id.as_str(), s.id.as_str())))
        .filter(|(from, to)| !ids.contains(to) || from == to)
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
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
        if page.get("type") == Some("feilsøking") && codes.is_empty() {
            wrong.push(format!("{file}: en feilsøkingsside oppgir feilkodene den gjelder"));
        }
        // Lenkene i teksten: `kommando:Navn` må ha fakta, for bare de har en side på nettet
        // (portal/setika stopper ellers bygget), og `side.md` må finnes.
        let text = std::fs::read_to_string(root().join("hjelp").join(file)).expect("siden");
        for target in text.split("](").skip(1).filter_map(|rest| rest.split_once(')')).map(|t| t.0)
        {
            if let Some(name) = target.strip_prefix("kommando:") {
                if !entries.iter().any(|e| e.id == name && e.facts.is_some()) {
                    wrong.push(format!("{file}: kommando:{name} har ikke fakta i registeret"));
                }
            } else if target.ends_with(".md") && !root().join("hjelp").join(target).is_file() {
                wrong.push(format!("{file}: lenken til {target} peker ikke på en side"));
            }
        }
        if page.blocks.is_empty() || page.blocks.iter().any(Vec::is_empty) {
            wrong.push(format!("{file}: hver side har minst én cas-blokk, og ingen er tom"));
        }
        for (b, block) in page.blocks.iter().enumerate() {
            let inputs: Vec<_> =
                block.iter().map(|r| (r.input.as_str(), r.flipped.is_some())).collect();
            for (expected, (ran, flipped)) in block.iter().zip(run(&inputs)) {
                let place = format!("{file}, blokk {}", b + 1);
                wrong.extend(compare(&place, expected, &ran, flipped.as_ref()));
                if let Some(code) = ran.code().filter(|c| !codes.contains(c)) {
                    wrong.push(format!("{place}: feilkoden {code} står ikke i errors:"));
                }
            }
        }
    }
    assert_eq!(ids.len(), pages.len(), "to sider har samme id");
    assert!(wrong.is_empty(), "{} avvik:\n{}", wrong.len(), wrong.join("\n"));
}

/// `hjelp.json`: registeret på bokmål med svarene fra motoren, og sidene i `hjelp/` med
/// forsiden og radene i hver `cas`-blokk. Markdown-teksten leses av `ui/scripts/hjelp.mjs`.
fn export() -> String {
    let entries = reference();
    let mut ran = registry_answers(&entries).into_iter();
    let mut commands = serde_json::to_value(&entries).expect("registeret");
    let mut next = ran.next();
    for (e, entry) in commands.as_array_mut().expect("liste").iter_mut().enumerate() {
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
                .map(|block| {
                    let inputs: Vec<_> =
                        block.iter().map(|r| (r.input.as_str(), r.flipped.is_some())).collect();
                    let rows: Vec<Value> = block
                        .iter()
                        .zip(run(&inputs))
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
