//! Veien eleven gikk, skal ikke synes i svarene: tilfeldige rader som skrives om noen ganger, gir
//! det samme som de samme radene skrevet i et nytt dokument (D366). `edited_as_fresh` prøver valgte
//! saker på alle veier; denne finner sakene ingen har tenkt på.
//!
//! Alle figurer har navn: navnene motoren velger, følger rekkefølgen de ble laget i (E104).
//! Frøene er faste. En feil skriver radene og endringene, så den kan legges inn i
//! `edited_as_fresh`.

use setika_api::{
    CasMode, SurfaceKind,
    SurfaceKind::{Plane, Space},
};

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

/// Figurer med navn i planet, med og uten et tall, en glider eller et annet objekt i seg.
const FIGURES: &[&str] = &[
    "k := 2",
    "k := Integral(x; x, 0, 2)",
    "k := Linjestykke((0, 0), (3, 4))",
    "k := (1, 2)",
    "s := Linjestykke(A, B)",
    "s := Snitt(2, 4)",
    "A := (1, 2)",
    "A := (k, 1)",
    "A := (q, 1)",
    "A := 3",
    "B := (4, 0)",
    "B := Midtpunkt(s)",
    "B := Midtpunkt(c)",
    "c := Sirkel(A, k)",
    "c := Sirkel(A, B)",
    "c := Sirkel((0, 0), s)",
    "c := Mangekant(A, B, (0, 5))",
    "c := Mangekant((0, 0), (1, 0), q)",
    "h(x) := x^2 - 4",
    "h(x) := k*x + 1",
    "h(x) := A(x) + 1",
    "l := Linje(A, B)",
    "l: y = k*x",
    "l: y = 2x + 1",
    "l := 4",
    "N := Nullpunkt(h)",
    "S := Skjæring(h, l)",
    "D := Roter(B, A, 90°)",
];

const FIGURE_USES: &[&str] = &[
    "Areal(c)",
    "Omkrets(c)",
    "Lengde(s)",
    "Midtpunkt(s)",
    "k + 1",
    "s + k",
    "2*A",
    "x(A)",
    "l",
    "Avstand(A, l)",
    "Avstand(A, B)",
    "Vinkel(A, B, (0, 5))",
    "Linje(A, B)",
    "Sirkel(A, k)",
    "Skjæring(h, l)",
    "Nullpunkt(h)",
    "Skjæring(c, l)",
    "Tangent(1, h)",
    "h(2)",
    "k == 2",
    "(k, 3)",
    "y = k*x",
    "$1",
    "$2",
];

/// Figurer med navn i rommet.
const SPACE: &[&str] = &[
    "k := 2",
    "k := Integral(x; x, 0, 2)",
    "k := (1, 2, 2)",
    "A := (1, 2, 2)",
    "A := (k, 1, 0)",
    "A := (q, 1, 0)",
    "A := 3",
    "B := (4, 0, 1)",
    "B := Midtpunkt(s)",
    "s := Linjestykke(A, B)",
    "s := 3",
    "K := Kule(A, k)",
    "K := Kule(A, B)",
    "K := Kule((0, 0, 0), s)",
    "K := Kule(q, 2)",
    "p: x + y + z = 1",
    "p: z = k",
    "p := Plan(A, B, (0, 0, 1))",
    "p := 2",
    "l := Linje(A, B)",
    "l := Skjæring(p, z = 0)",
    "l := (0, 0, 3)",
    "C := Sylinder(A, B, 1)",
    "C := Kjegle(A, B, k)",
    "v := [1, k, 2]",
    "v := Vektor(A, B)",
];

const SPACE_USES: &[&str] = &[
    "Volum(K)",
    "Overflate(K)",
    "Radius(K)",
    "Lengde(s)",
    "Midtpunkt(s)",
    "Avstand(A, p)",
    "Avstand(A, B)",
    "Avstand(A, l)",
    "Vinkel(l, p)",
    "Vinkel(p, z = 0)",
    "Skjæring(l, p)",
    "Skjæring(K, l)",
    "Volum(C)",
    "l",
    "k + 1",
    "2*A",
    "abs(v)",
    "Kule(A, k)",
    "Linje(A, B)",
    "$1",
    "$2",
];

/// Figurer uten navn, og navn som støter mot dem motoren gir. Ingen rad bruker et navn motoren har
/// gitt, for da står det.
const UNNAMED: &[&str] = &[
    "3",
    "(0, 0)",
    "(1, 2)",
    "(3, 1)",
    "y = 2x",
    "y = x + 1",
    "x^2 - 1",
    "2x - 1",
    "sin(x)",
    "Linje((0, 0), (1, 3))",
    "Stråle((0, 0), (1, 3))",
    "Linjestykke((0, 0), (3, 4))",
    "Sirkel((0, 0), 2)",
    "x^2 + y^2 = 4",
    "[1, 2]",
    "Vektor((0, 0), (1, 1))",
    "Mangekant((0, 0), (1, 0), (0, 1))",
    "Mangekant((0, 0), (1, 0), (1, 1), (0, 1))",
    "RegulærMangekant((0, 0), (1, 0), 5)",
    "Skjæring(x^2, x + 2)",
    "Nullpunkt(x^2 - 1)",
    "Speil((1, 2), y = 0)",
    "Speil((1, 2), (0, 0))",
    "x > 2",
];

const WRITTEN: &[&str] = &[
    "A := (2, 2)",
    "B := (5, 5)",
    "C := 4",
    "f(x) := x^3",
    "g(x) := 2",
    "l := 4",
    "m: y = 3x",
    "c := 2",
    "a := 3",
    "u := [3, 3]",
    "trekant1 := 2",
];

const UNNAMED_SPACE: &[&str] = &[
    "3",
    "(0, 0, 0)",
    "(1, 2, 3)",
    "Linje((0, 0, 0), (1, 3, 1))",
    "Linjestykke((0, 0, 0), (3, 4, 0))",
    "Kule((0, 0, 0), 2)",
    "x + y + z = 1",
    "z = 2",
    "[1, 2, 2]",
    "Vektor((0, 0, 0), (1, 1, 1))",
    "Sylinder((0, 0, 0), (0, 0, 2), 1)",
    "Vinkel(x + y = 1, z = 0)",
    "Skjæring(x + y = 1, z = 0)",
];

const WRITTEN_SPACE: &[&str] =
    &["A := (2, 2, 2)", "B := 4", "l := 4", "a := 3", "u := [3, 3, 3]", "plan1 := 2", "α := 30°"];

struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n
    }

    fn row(&mut self, (definitions, uses): Pools) -> &'static str {
        let from = if self.below(100) < 55 { definitions } else { uses };
        from[self.below(from.len())]
    }
}

type Pools = (&'static [&'static str], &'static [&'static str]);

/// Får et objekt et annet navn når en rad lenger ned skrives?
fn gives_way(surface: SurfaceKind, rows: &[String]) -> bool {
    let mut s = fresh(surface, &[]);
    let names = |s: &setika_api::Session| -> Vec<_> {
        s.objects().into_iter().map(|o| (o.id, o.name)).collect()
    };
    rows.iter().enumerate().any(|(i, row)| {
        let before = names(&s);
        let _ = s.cas_eval(i + 1, row, CasMode::Exact);
        let after = names(&s);
        before.iter().any(|b| !after.contains(b))
    })
}

/// `count` dokumenter med tre til sju rader og to til fem endringer.
fn check(surface: SurfaceKind, pools: Pools, seed: u64, count: usize) {
    let count = std::env::var("N").map_or(count, |n| n.parse().unwrap());
    let mut random = Random(seed);
    let mut found = Vec::new();
    let mut compared = 0;
    for _ in 0..count {
        let rows: Vec<_> = (0..3 + random.below(5)).map(|_| random.row(pools)).collect();
        let mut edited = fresh(surface, &rows);
        let mut edits = Vec::new();
        for _ in 0..2 + random.below(4) {
            let row = 1 + random.below(edited.cas_rows().len().max(1));
            // I figurene skjules og slettes rader også.
            // Et navn som blir ledig når en rad slettes eller skjules, flytter ikke de andre.
            let only_rewrites = [DEFINITIONS, WRITTEN, WRITTEN_SPACE].contains(&pools.0);
            let what = if only_rewrites { 9 } else { random.below(10) };
            let text = match what {
                0 | 1 => {
                    let _ = edited.cas_show(row, false);
                    "(skjult)"
                }
                2 => {
                    edited.cas_delete(row);
                    "(slettet)"
                }
                _ => random.row(pools),
            };
            if what > 2 {
                let _ = edited.cas_eval(row, text, CasMode::Exact);
            }
            edits.push((row, text));
        }
        let after = edited.cas_rows();
        let texts: Vec<String> = after.iter().map(|r| r.input.clone()).collect();
        let mut new = fresh(surface, &texts.iter().map(String::as_str).collect::<Vec<_>>());
        // Et navn eleven skriver lenger ned, tar det fra et objekt uten navn (D363), og det nye navnet
        // følger da rekkefølgen radene ble skrevet i, også i et nytt dokument.
        if [WRITTEN, WRITTEN_SPACE].contains(&pools.0) && gives_way(surface, &texts) {
            continue;
        }
        // `f(2)` uten `f` nektes i et nytt dokument, men står med feilen når `f` er skrevet om.
        if new.cas_rows().len() != texts.len() {
            continue;
        }
        // Radene eleven har skjult, skjules i det nye dokumentet også.
        for row in after.iter().filter(|r| !r.shown) {
            if new.cas_rows()[row.row - 1].shown {
                let _ = new.cas_show(row.row, false);
            }
        }
        compared += 1;
        let different = differences("skrevet om", &edited, &new);
        if !different.is_empty() {
            found.push(format!("{rows:?} {edits:?}\n  {}", different.join("\n  ")));
        }
    }
    assert!(compared > count / 3, "bare {compared} av {count} dokumenter er sammenlignet");
    assert!(found.is_empty(), "{} dokumenter:\n{}", found.len(), found.join("\n"));
}

#[test]
fn random_rewrites_are_as_in_a_new_document_1() {
    check(Plane, (DEFINITIONS, USES), 0x5e71_ca01, 60);
}

#[test]
fn random_rewrites_are_as_in_a_new_document_2() {
    check(Plane, (DEFINITIONS, USES), 0x5e71_ca02_0000, 60);
}

#[test]
fn random_rewrites_are_as_in_a_new_document_3() {
    check(Plane, (DEFINITIONS, USES), 0x5e71_ca03_1234_0000, 60);
}

#[test]
fn random_rewrites_are_as_in_a_new_document_4() {
    check(Plane, (DEFINITIONS, USES), 0x5e71_0004_4321, 60);
}

#[test]
fn random_rewrites_of_figures_are_as_in_a_new_document() {
    check(Plane, (FIGURES, FIGURE_USES), 0x5e71_0574_0001, 60);
}

#[test]
fn random_rewrites_in_space_are_as_in_a_new_document() {
    check(Space, (SPACE, SPACE_USES), 0x5e71_0574_0002, 60);
}

#[test]
fn random_rewrites_of_figures_without_names_are_as_in_a_new_document() {
    check(Plane, (WRITTEN, UNNAMED), 0x5e71_0574_0003, 60);
}

#[test]
fn random_rewrites_of_figures_without_names_in_space_are_as_in_a_new_document() {
    check(Space, (WRITTEN_SPACE, UNNAMED_SPACE), 0x5e71_0574_0004, 60);
}
