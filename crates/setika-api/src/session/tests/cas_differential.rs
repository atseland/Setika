//! Differensialtest for radene etter en endring ([`crate::cas::rows::Memo`]): tilfeldige dokumenter og
//! endringer, og etter hvert steg er radene fra gjenbruken de samme som en full utregning med en
//! egen motor uten hukommelse. Gjenbruken gjør bare noe galt i release (debug-bygg sammenligner
//! selv), så kjør den også der: `cargo nextest run --release -p setika-api cas_differential`.
//!
//! Frøene er faste, så en feil kan kjøres igjen. Testen skriver frøet og stegene til stderr.

use super::*;
use crate::test_support::eval;

/// Små, faste tilfeldige tall (splitmix64), så testen ikke trenger en avhengighet.
pub(crate) struct Dice(pub(crate) u64);

impl Dice {
    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub(crate) fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    pub(crate) fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }

    /// Et lite utvalg verdier, så svar ofte skifter mellom feil (deling med null) og tall.
    pub(crate) fn small(&mut self) -> f64 {
        // Med et negativt tall, så fortegnet i radteksten skifter.
        [-1.0, 1.0, 2.0, 3.0][self.below(4)]
    }
}

/// Radene en CAS-rad kan få. `$@` og `#@` får et radnummer over raden.
const TEMPLATES: &[&str] = &[
    "a",
    "b",
    "a + b",
    "a := 1 / (k - 2)",
    "a := 1 / (x(P) - 2)",
    "a := 3",
    "b := a + 1",
    "b := A1 - 2",
    "f(x) := a x",
    "f(1)",
    "f(2) + b",
    "g(1)",
    "Normal(0, 1, g(1), false)",
    "1 / (A1 - 2)",
    "1 / (k - 2)",
    "k + x(P)",
    "Q := (2, 2)",
    "1 / (x(Q) - 2)",
    "Avstand(P, (0, 0))",
    "Løs(x^2 = a, x)",
    "x(P) + y(P)",
    "1 / 0",
    "$@ + 1",
    "$@",
    "#@ + 1",
    "h(x) := k x^2",
    "h(1)",
    "Q := (%, 2)",
    "R := P + (1, 0)",
    "1 / (x(R) - 3)",
    "l := {1, k, 3}",
    "Sum(l)",
    "1 / (Sum(l) - 6)",
    "b)",
    "a == 1",
    "a = 3",
    "c := f(k)",
    "c + a",
    "Løs(x^2 = k, x)",
    "Ekstremalpunkt(h)",
    "Linje(P, Q)",
    "m := Linje(P, (0, 0))",
    "Stigning(m)",
    "A1 + k",
    "u(1) := 2",
    "u(n) := u(n - 1) + a",
    "u(5)",
    "y = k x + 1",
    "(1, 2)",
    "x^2 + a",
    "n(x) = a x^2",
    "r(t) := (t, t^2)",
    "Punkt(r)",
    "h(2) + b",
    "2ab + g(1)",
    // Et tall som bestemmer om navnet under holder et uttrykk (`d(2)`), og et punkt uten navn i
    // teksten som en regnerad leser: sletting av raden over må nå radene under (E10).
    "c := 7",
    "d := c + 1",
    "d(2)",
    "x(A) + 1",
    // Rader som hører hjemme i 3D: de tilbyr flytting til rommet (`RowOfferDto::MoveToSpace`).
    "z = %",
    "(%, 1, 2)",
];

fn template(dice: &mut Dice, line: usize) -> String {
    let text = dice.pick(TEMPLATES).replace('%', &dice.small().to_string());
    match (text.contains('@'), line) {
        (false, _) => text,
        (true, 1) => "a".to_owned(),
        (true, _) => text.replace('@', &(1 + dice.below(line - 1)).to_string()),
    }
}

/// Exact oftest, noen ganger numerisk.
fn mode(dice: &mut Dice) -> CasMode {
    match dice.below(6) {
        0 => CasMode::Numeric,
        _ => CasMode::Exact,
    }
}

/// Radene fra gjenbruken og fra en full utregning med en ny motor.
pub(super) fn compare(s: &Session, log: &[String]) {
    let remembered = s.cas_rows();
    let _format = s.format_scope();
    let c = &s.surface.construction;
    let rows = document::rows(c);
    let cas = SymbolicCas::default();
    let form = s.frame.settings.answer_form;
    let (mut fresh, mut names) = crate::cas::rows::evaluate_fresh(&rows, c, &cas, form);
    // Det `Session::cas_rows` legger på, uten noe husket.
    rows::shown_rows(&mut fresh, &rows, c, &cas, form, &mut names, None);
    let fresh: Vec<_> = fresh.into_iter().map(std::sync::Arc::unwrap_or_clone).collect();
    // Merknaden om cellene (`Memo::tell_cells`) settes utenfor hukommelsen, hver gang.
    let mut remembered = remembered;
    for row in &mut remembered {
        row.note.take_if(|note| matches!(&*note.code, "cas.cellName" | "cas.cellLinked"));
    }
    if remembered != fresh {
        for (a, b) in remembered.iter().zip(&fresh) {
            if a != b {
                panic!(
                    "rad {} spilt av feil etter {:?}:\n  gjenbruk: {:?} {:?}\n  full:     {:?} {:?}",
                    a.row,
                    log,
                    a.output.as_ref().map(|o| &o.text),
                    a.error.as_ref().map(|e| &e.code),
                    b.output.as_ref().map(|o| &o.text),
                    b.error.as_ref().map(|e| &e.code),
                );
            }
        }
        panic!("ulikt antall rader etter {log:?}");
    }
}

/// Telling av hvor mye testen faktisk prøver gjenbruken.
#[derive(Default, Debug)]
struct Tally {
    steps: usize,
    /// Steg der bare noen av radene ble regnet ut på nytt.
    partial: usize,
    rows: usize,
    answered: usize,
    /// Steg der teksten i en rad ble skrevet om eller en rad kom til, og bare noen av radene ble
    /// regnet ut på nytt.
    edited: usize,
    /// Steg der en rad ble tatt bort eller satt inn midt i (slette, angre, gjør om), og bare noen
    /// av radene ble regnet ut på nytt ([`crate::cas::rows`] `Last::realigned`).
    moved: usize,
    /// Rader som ble flyttet til rommet.
    to_space: usize,
}

/// Lagre dokumentet og last det inn igjen: objektene uten rad får rader, som i en åpnet fil.
fn reload(s: &mut Session) {
    let document = s.to_document().expect("dokument");
    let mut fresh = Session::new();
    fresh.load_document(&document).expect("lasting");
    *s = fresh;
}

fn run(seed: u64, steps: usize, tally: &mut Tally) {
    let mut dice = Dice(seed);
    let mut s = Session::new();
    let mut log = vec![format!("frø {seed}")];
    for input in ["P = (1, 2)", "k = 2", "g(x) = A1*x"] {
        if input.starts_with('g') {
            s.sheet_set("A1", "2").unwrap();
        }
        log.push(input.to_owned());
        assert!(matches!(eval(&mut s, input), InputResult::Ok { .. }), "{input}");
    }
    let lines = 5 + dice.below(5);
    for line in 1..=lines {
        let text = template(&mut dice, line);
        let mode = mode(&mut dice);
        log.push(format!("rad {line}: {text} ({mode:?})"));
        s.cas_eval(line, &text, mode);
    }
    // Halvparten av løpene er en åpnet fil, der objektene har rader.
    if dice.below(2) == 0 {
        reload(&mut s);
        log.push("last inn igjen".to_owned());
    }
    compare(&s, &log);
    // Antall gjennomganger så langt.
    let passes = |s: &Session| s.surface.row_memo.borrow().computed;
    let id = |s: &Session, name: &str| s.construction().find(name).map(|id| id.0);
    let inputs = |s: &Session| -> Vec<String> {
        document::rows(&s.surface.construction).into_iter().map(|r| r.input).collect()
    };
    for _ in 0..steps {
        let rows = document::rows(&s.surface.construction).len();
        let before = (inputs(&s), passes(&s));
        let roll = dice.below(100);
        let step = match roll {
            0..22 => {
                let name = if dice.below(4) == 0 { "Q" } else { "P" };
                let (x, y) = (dice.small(), dice.small());
                match id(&s, name) {
                    Some(point) => {
                        s.move_point(point, x, y, 0.01, None);
                        format!("flytt {name} til ({x}, {y})")
                    }
                    None => continue,
                }
            }
            // Flytting til rommet regner ikke ut radene i 2D på nytt (E10), så den prøves her mot
            // en full utregning: 2D mister raden slik en sletting gjør, og angre gir den tilbake.
            22..25 => {
                let movable: Vec<usize> = s
                    .cas_rows()
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.offer == Some(crate::RowOfferDto::MoveToSpace))
                    .map(|(i, _)| i + 1)
                    .collect();
                // Ingen rad å flytte: en ny rad for rommet kommer sist først.
                let (line, made) = if movable.is_empty() {
                    let text = format!("z = {}", dice.small());
                    s.cas_eval(rows + 1, &text, CasMode::Exact);
                    (rows + 1, format!("ny rad {}: {text}, ", rows + 1))
                } else {
                    (movable[dice.below(movable.len())], String::new())
                };
                let moved = s.cas_move_to_space(line);
                s.set_surface(SurfaceKind::Plane);
                tally.to_space += usize::from(moved.is_ok());
                format!("{made}flytt rad {line} til rommet: {moved:?}")
            }
            25..40 => {
                let v = dice.small();
                let Some(k) = id(&s, "k") else { continue };
                s.set_slider(k, v, None);
                format!("k = {v}")
            }
            40..50 => {
                let v = dice.small();
                s.sheet_set("A1", &v.to_string()).unwrap();
                format!("A1 = {v}")
            }
            50..56 if rows > 0 => {
                let line = 1 + dice.below(rows);
                let text = template(&mut dice, line);
                let mode = mode(&mut dice);
                s.cas_eval(line, &text, mode);
                format!("skriv rad {line}: {text} ({mode:?})")
            }
            // Bare et tall i teksten byttes: ordene og numrene er de samme.
            56..66 if rows > 0 => {
                let line = 1 + dice.below(rows);
                let text = inputs(&s)[line - 1].clone();
                let digit = text
                    .char_indices()
                    .rfind(|(i, ch)| ch.is_ascii_digit() && !text[..*i].ends_with(['$', '#']));
                let Some((at, _)) = digit else { continue };
                let new = 1 + dice.below(5);
                let text = format!("{}{new}{}", &text[..at], &text[at + 1..]);
                s.cas_eval(line, &text, CasMode::Exact);
                format!("tall i rad {line}: {text}")
            }
            66..76 => {
                let line = rows + 1;
                let text = template(&mut dice, line);
                let mode = mode(&mut dice);
                s.cas_eval(line, &text, mode);
                format!("ny rad {line}: {text} ({mode:?})")
            }
            76..80 if rows > 1 => {
                let line = 1 + dice.below(rows);
                s.cas_delete(line);
                format!("slett rad {line}")
            }
            80..83 if rows > 0 => {
                let line = 1 + dice.below(rows);
                let shown = dice.below(2) == 0;
                s.cas_show(line, shown);
                format!("vis rad {line}: {shown}")
            }
            83..86 if rows > 0 => {
                let line = 1 + dice.below(rows);
                s.cas_show_with(line, true, Sliders::Create);
                format!("lag glidere i rad {line}")
            }
            86..88 if rows > 0 => {
                let line = 1 + dice.below(rows);
                s.cas_flip(line);
                format!("snu rad {line}")
            }
            88..91 => {
                let input = dice
                    .pick(&["P = (%, 1)", "k = %", "g(x) = A1*x + k", "g(x) = A1*x", "Q = (%, 3)"])
                    .replace('%', &dice.small().to_string());
                eval(&mut s, &input);
                format!("rad som lager objekt: {input}")
            }
            91..96 => {
                s.undo();
                "angre".to_owned()
            }
            _ => {
                s.redo();
                "gjør om".to_owned()
            }
        };
        log.push(step);
        // Gjenbruket etter en tekstendring telles mens gjennomgangen etter den er den siste:
        // neste steg overskriver den.
        let written = inputs(&s);
        if written != before.0 && passes(&s) > before.1 {
            let partial = s.surface.row_memo.borrow().redone < written.len();
            tally.edited += usize::from(partial);
            let middle = written.len() != before.0.len()
                && written.first() == before.0.first()
                && written.len().min(before.0.len()) > 1;
            tally.moved += usize::from(partial && middle);
        }
        // En tredjedel av gangene hentes ikke radene, så neste gjennomgang ser to endringer.
        if dice.below(3) == 0 {
            continue;
        }
        compare(&s, &log);
        let rows = s.cas_rows();
        let memo = s.surface.row_memo.borrow();
        let partial = memo.redone < rows.len();
        tally.steps += 1;
        tally.partial += usize::from(partial);
        tally.rows += rows.len();
        tally.answered += rows.iter().filter(|r| r.error.is_none()).count();
        drop(memo);
    }
}

/// Mange korte løp med faste frø. Flere frø: `CAS_DIFF_SEEDS=2000` (fra `CAS_DIFF_FROM`).
#[test]
fn reused_rows_match_a_full_evaluation() {
    let number = |name: &str, default: u64| {
        std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
    };
    let from = number("CAS_DIFF_FROM", 0);
    let mut tally = Tally::default();
    for seed in from..from + number("CAS_DIFF_SEEDS", 40) {
        run(seed, 25, &mut tally);
    }
    eprintln!("{tally:?}");
    // Testen må faktisk prøve gjenbruken, også etter endret tekst, med rader som har svar.
    assert!(tally.partial * 3 > tally.steps, "{tally:?}");
    assert!(tally.edited * 10 > tally.steps, "{tally:?}");
    assert!(tally.moved > 0, "{tally:?}");
    assert!(tally.to_space > 0, "{tally:?}");
    assert!(tally.answered * 2 > tally.rows, "{tally:?}");
}

/// Frø som har funnet feil i gjenbruken. 1232: en sletting gjør at ingen rad viser `k` lenger,
/// og radene som leser `k`, får det fra figuren (E10).
#[test]
fn seeds_that_found_errors_still_match() {
    run(1232, 25, &mut Tally::default());
}
