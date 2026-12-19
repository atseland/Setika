//! Felles for ytelsesmålingene i `examples/bench_*.rs`. Måler gjennom `rpc::call`, altså samme vei
//! som appen (kommandotolk, serialisering til JSON), så filene virker uendret før og etter
//! optimaliseringer.

#![allow(
    dead_code,
    reason = "delt mellom flere eksempler, og hvert bruker bare en del av hjelperne"
)]

use std::time::{Duration, Instant};

use serde_json::{Value, json};
use setika_api::rpc;
use setika_api::{CasMode, CasResult, Host, Sliders};

/// Utsnittet målingene bruker: 1200×800 piksler.
pub fn viewport() -> Value {
    json!({ "xmin": -12.0, "xmax": 12.0, "ymin": -8.0, "ymax": 8.0,
            "widthPx": 1200.0, "heightPx": 800.0 })
}

pub fn host() -> Host {
    Host::new(None)
}

/// Skriv linjen som ny rad nederst i CAS-loggen og vis den; navn som ikke er definert, blir
/// glidere. Gir id-en til objektet raden laget, eller hvorfor ikke. Vises raden alt etter Enter,
/// trykkes ikke «Lag glidere»: appen viser knappen bare når raden har navn uten verdi, og på en
/// vist rad med flere løsninger (`N = Nullpunkt(f)`) gir den feil.
pub fn try_input(host: &mut Host, text: &str) -> Result<u64, String> {
    let at = host.session.cas_rows().len() + 1;
    for step in 0..2 {
        let result = if step == 0 {
            host.session.cas_eval(at, text, CasMode::Exact)
        } else {
            host.session.cas_show_with(at, true, Sliders::Create)
        };
        match result {
            CasResult::Ok { row } => {
                if let Some(error) = row.error {
                    return Err(format!("{error:?}"));
                }
                if step == 1 || (row.shown && row.object.is_some()) {
                    return row
                        .object
                        .ok_or_else(|| format!("raden laget ikke noe objekt: {row:?}"));
                }
            }
            CasResult::Error { error, .. } => return Err(format!("{error:?}")),
        }
    }
    Err("uten svar".to_owned())
}

/// Som [`try_input`] og krev at det lyktes; en feilvei ville målt som «rask». Gir id-en.
pub fn input(host: &mut Host, text: &str) -> u64 {
    try_input(host, text).unwrap_or_else(|e| panic!("«{text}» feilet: {e}"))
}

pub fn id_of(host: &Host, name: &str) -> u64 {
    host.session
        .construction()
        .find(name)
        .unwrap_or_else(|| panic!("objektet «{name}» finnes ikke"))
        .0
}

/// Ett kall slik skallet gjør det: tolk, utfør, serialiser til tekst og oppdater tittelen.
/// Gir tid og antall byte i svaret.
pub fn call(host: &mut Host, command: &str, args: Value) -> (Duration, usize, Value) {
    let start = Instant::now();
    let reply = rpc::call(host, command, args).unwrap_or_else(|e| panic!("{command}: {e}"));
    let text = serde_json::to_string(&reply).expect("JSON");
    // Tauri-skallet henter tittelen etter hver kommando.
    std::hint::black_box(host.title());
    (start.elapsed(), text.len(), reply)
}

#[derive(Default)]
pub struct Samples(Vec<f64>);

impl Samples {
    pub fn add(&mut self, d: Duration) {
        self.0.push(d.as_secs_f64() * 1e3);
    }

    pub fn at(&self, q: f64) -> f64 {
        let mut v = self.0.clone();
        v.sort_by(f64::total_cmp);
        if v.is_empty() {
            return f64::NAN;
        }
        v[((v.len() - 1) as f64 * q).round() as usize]
    }

    pub fn report(&self) -> String {
        format!("{:>9.2} {:>9.2} {:>9.2}", self.at(0.5), self.at(0.95), self.at(1.0))
    }
}

/// Målingene for ett drasteg, delt opp.
#[derive(Default)]
pub struct Step {
    /// Selve endringen.
    pub change: Samples,
    /// Tegnelisten (eller scenen / regnearkutsnittet).
    pub draw: Samples,
    /// `change` + `draw`: motorsteget i bildebudsjettet.
    pub engine: Samples,
    /// `ui_snapshot` alene, når målingen skiller den ut.
    pub snapshot: Samples,
    /// Alt grensesnittet henter etter en endring: endring, objekter, CAS-rader,
    /// dokumenttilstand og tegning.
    pub round: Samples,
    /// Etter at bevegelsen slippes (utsatte utregninger, hvis motoren har noen).
    pub release: Samples,
    pub draw_bytes: usize,
    pub snapshot_bytes: usize,
}

impl Step {
    pub fn print(&self, title: &str) {
        println!("\n## {title}");
        println!("{:<28} {:>9} {:>9} {:>9}", "ms", "median", "p95", "maks");
        for (name, s) in [
            ("endring", &self.change),
            ("tegning", &self.draw),
            ("motorsteg (endring+tegn)", &self.engine),
            ("ui_snapshot", &self.snapshot),
            ("hele UI-runden", &self.round),
            ("slipp", &self.release),
        ] {
            if !s.0.is_empty() {
                println!("{name:<28} {}", s.report());
            }
        }
        println!("byte: tegning {}, ui_snapshot {}", self.draw_bytes, self.snapshot_bytes);
    }
}

/// Utfør ett steg: `change`, så det grensesnittet henter, med tegningen `draw`.
pub fn step(host: &mut Host, out: &mut Step, change: (&str, Value), draw: (&str, Value)) -> Value {
    let (changed, _, reply) = call(host, change.0, change.1);
    assert_ne!(reply, Value::Bool(false), "{} ble avvist", change.0);
    let (snapshot, snapshot_bytes, _) = call(host, "ui_snapshot", json!({}));
    let (drawn, draw_bytes, picture) = call(host, draw.0, draw.1);
    out.change.add(changed);
    out.draw.add(drawn);
    out.engine.add(changed + drawn);
    out.round.add(changed + snapshot + drawn);
    out.draw_bytes = draw_bytes;
    out.snapshot_bytes = snapshot_bytes;
    picture
}

/// Avslutt bevegelsen slik grensesnittet gjør det, hvis motoren har kommandoen.
pub fn release(host: &mut Host, out: &mut Step, draw: (&str, Value)) {
    let start = Instant::now();
    if rpc::call(host, "end_gesture", json!({})).is_ok() {
        std::hint::black_box(rpc::call(host, "ui_snapshot", json!({})).ok());
        std::hint::black_box(rpc::call(host, draw.0, draw.1).ok());
        out.release.add(start.elapsed());
    }
}
