//! Kjører CAS-rader slik appen gjør, for å gjenskape feil (`AGENTS.md`, «Rette en feil»).
//!
//! Inn (stdin, én JSON per linje): `{"id": "...", "rows": [{"input": "...", "mode": "exact"}]}`. Uten flere
//! felt gjelder appens standardvalg. `degrees: true` eller `false` velger grader eller radianer. `space: true` kjører saken med 3D-flaten valgt, slik eleven gjør i rommet.
//! `mode` er valgfri (standard `exact`). `decimal: true` gir desimalsvar som standard i dokumentet,
//! og `flip: true` på en rad bytter svarformen i raden etter at den er regnet. Avrundingen er appens
//! standard; `sigfig: 10` gir i stedet så mange gjeldende siffer, og `decimals: 0` så mange desimaler. Ut (stdout, én JSON per linje): sakens id, hver rad slik
//! `cas_eval` ga den, tid og eventuelt `timeout` eller `panic`. Hver sak får en ny økt.
//!
//! `cargo run -p setika-api --example rad_runner < saker.jsonl > svar.jsonl`

use std::io::{BufRead, Write};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{Value, json};
use setika_api::{CasMode, CasResult, Session, SurfaceKind};
use setika_doc::{AngleUnit, AnswerForm, Rounding, RoundingMode};

#[derive(Deserialize)]
struct Case {
    id: String,
    rows: Vec<Row>,
    degrees: Option<bool>,
    #[serde(default)]
    space: bool,
    #[serde(default)]
    decimal: bool,
    sigfig: Option<u8>,
    decimals: Option<u8>,
}

#[derive(Deserialize)]
struct Row {
    input: String,
    #[serde(default = "exact")]
    mode: CasMode,
    #[serde(default)]
    flip: bool,
}

fn exact() -> CasMode {
    CasMode::Exact
}

const LIMIT: Duration = Duration::from_secs(10);

fn run(case: &Case) -> Vec<Value> {
    let mut session = Session::new();
    let mut settings = session.settings();
    if let Some(degrees) = case.degrees {
        settings.angle_unit = if degrees { AngleUnit::Degrees } else { AngleUnit::Radians };
    }
    if let Some(digits) = case.sigfig {
        settings.rounding = Rounding { mode: RoundingMode::SignificantFigures, digits };
    }
    if let Some(digits) = case.decimals {
        settings.rounding = Rounding { mode: RoundingMode::Decimals, digits };
    }
    if case.decimal {
        settings.answer_form = AnswerForm::Decimal;
    }
    session.set_settings(settings);
    if case.space {
        session.set_surface(SurfaceKind::Space);
    }
    case.rows
        .iter()
        .enumerate()
        .map(|(i, row)| match session.cas_eval(i + 1, &row.input, row.mode) {
            CasResult::Ok { .. } if row.flip => {
                session.cas_flip(i + 1);
                serde_json::to_value(session.cas_rows().swap_remove(i)).unwrap_or(Value::Null)
            }
            CasResult::Ok { row } => serde_json::to_value(row).unwrap_or(Value::Null),
            other => json!({ "parseError": serde_json::to_value(other).unwrap_or(Value::Null) }),
        })
        .collect()
}

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let case: Case = match serde_json::from_str(&line) {
            Ok(c) => c,
            Err(e) => {
                let _ = writeln!(out, "{}", json!({ "badInput": e.to_string(), "line": line }));
                continue;
            }
        };
        let id = case.id.clone();
        let started = Instant::now();
        let (tx, rx) = mpsc::channel();
        // Like stor stakk som motortråden i appen; en vanlig tråd ville krasjet på dype trær appen tåler.
        let thread = std::thread::Builder::new().stack_size(64 << 20).spawn(move || {
            let result = std::panic::catch_unwind(|| run(&case));
            let _ = tx.send(result);
        });
        if let Err(e) = thread {
            eprintln!("fikk ikke startet en tråd: {e}");
            std::process::exit(1);
        }
        let ms = || started.elapsed().as_millis();
        let record = match rx.recv_timeout(LIMIT) {
            Ok(Ok(rows)) => json!({ "id": id, "rows": rows, "ms": ms() }),
            Ok(Err(_)) => json!({ "id": id, "panic": true, "ms": ms() }),
            Err(_) => json!({ "id": id, "timeout": true, "ms": ms() }),
        };
        let _ = writeln!(out, "{record}");
        let _ = out.flush();
    }
    // Tråder som gikk over tiden, får ikke holde prosessen i live.
    std::process::exit(0);
}
