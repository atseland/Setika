//! Veien eleven gikk, skal ikke synes i svarene: tilfeldige rader som skrives om noen ganger, gir
//! det samme som de samme radene skrevet i et nytt dokument (D366). `edited_as_fresh` prøver valgte
//! saker på alle veier; denne finner sakene ingen har tenkt på.
//!
//! Alle figurer har navn: navnene motoren velger, følger rekkefølgen de ble laget i (E104).
//! Frøene er faste. En feil skriver radene og endringene, så den kan legges inn i
//! `edited_as_fresh`.

use setika_api::{CasMode, SurfaceKind::Plane};

use crate::edited_as_fresh::{differences, fresh};

const DEFINITIONS: &[&str] = &[
    "a := 3",
    "a := 0.5",
    "a := -4",
    "a := sqrt(2)",
    "a := 1/3",
    "b := a + 1",
    "b := sqrt(a)",
    "b := 2",
    "f(x) := x^2 - a",
    "f(x) := a*x + 1",
    "f(x) := sqrt(x)",
    "f(x) := (x-1)/(x^2-1)",
    "f(x) := x^3 - 4x",
    "g(x) := f(x) + b",
    "g(x) := f'(x)",
    "g(x) := x + 1",
    "A := (1, 2)",
    "A := (a, 2)",
    "A := (1, f(1))",
    "B := (3, 1)",
    "B := (3, b)",
    "B := 2A",
    "l := Linje(A, B)",
    "l: y = a*x + 1",
    "l: y = 2x",
    "c := Sirkel(A, 2)",
    "c: x^2 + y^2 = 4",
    "c := Sirkel((0, 0), a)",
    "P := Midtpunkt(A, B)",
    "v := [1, a]",
    "v := Vektor(A, B)",
];

const USES: &[&str] = &[
    "b + a",
    "f(2)",
    "f(a)",
    "g(a) + b",
    "Løs(f(x) = 0)",
    "Avstand(A, B)",
    "Stigning(l)",
    "Areal(c)",
    "abs(v)",
    "x(A) + a",
    "P",
    "Avstand(A, l)",
    "$1",
    "2*$1",
    "sqrt(a)^2",
    "a == 3",
    "Deriver(f)",
    "Integral(f; x, 1, 2)",
    "x(P) + 1",
    "Bytt(f(x); x, a)",
];

struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n
    }

    fn row(&mut self) -> &'static str {
        let from = if self.below(100) < 55 { DEFINITIONS } else { USES };
        from[self.below(from.len())]
    }
}

/// `count` dokumenter med tre til sju rader og to til fem endringer.
fn check(seed: u64, count: usize) {
    let mut random = Random(seed);
    let mut found = Vec::new();
    for _ in 0..count {
        let rows: Vec<_> = (0..3 + random.below(5)).map(|_| random.row()).collect();
        let mut edited = fresh(Plane, &rows);
        let mut edits = Vec::new();
        for _ in 0..2 + random.below(4) {
            let (row, text) = (1 + random.below(edited.cas_rows().len().max(1)), random.row());
            let _ = edited.cas_eval(row, text, CasMode::Exact);
            edits.push((row, text));
        }
        let texts: Vec<String> = edited.cas_rows().into_iter().map(|r| r.input).collect();
        let new = fresh(Plane, &texts.iter().map(String::as_str).collect::<Vec<_>>());
        // `f(2)` uten `f` nektes i et nytt dokument, men står med feilen når `f` er skrevet om.
        if new.cas_rows().len() != texts.len() {
            continue;
        }
        let different = differences("skrevet om", &edited, &new);
        if !different.is_empty() {
            found.push(format!("{rows:?} {edits:?}\n  {}", different.join("\n  ")));
        }
    }
    assert!(found.is_empty(), "{} dokumenter:\n{}", found.len(), found.join("\n"));
}

#[test]
fn random_rewrites_are_as_in_a_new_document_1() {
    check(0x5e71_ca01, 60);
}

#[test]
fn random_rewrites_are_as_in_a_new_document_2() {
    check(0x5e71_ca02_0000, 60);
}

#[test]
fn random_rewrites_are_as_in_a_new_document_3() {
    check(0x5e71_ca03_1234_0000, 60);
}

#[test]
fn random_rewrites_are_as_in_a_new_document_4() {
    check(0x5e71_0004_4321, 60);
}
