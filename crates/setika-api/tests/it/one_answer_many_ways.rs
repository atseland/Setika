//! Samme regning gir samme svar uansett hvordan eleven skriver den: rett inn, med et navn, en
//! funksjon, `Bytt`, `$n` eller en liste. Tallet, tegnet (`=` eller `≈`) og formen (desimaltall
//! eller eksakt, D45) skal være likt, og tallet er sjekket mot en utregning med flyttall.
//!
//! Uttrykkene er tilfeldige med faste frø. En funksjon uten noe tall igjen (`f(x) := 1.0x`) har
//! ikke noe som viser at den kom fra et desimaltall, så `1.0` er ikke med.

use serde_json::to_value;
use setika_api::{CasMode, CasResult, Session};
use setika_doc::AngleUnit;
use setika_expr::{EmptyEnv, eval_f64, parse};

struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n
    }

    fn one_of<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
}

/// Uttrykket med `x` skrevet `{}`, og verdien for et tall. `None`: ikke definert.
struct Tree {
    text: String,
    value: Box<dyn Fn(f64) -> Option<f64>>,
    uses_x: bool,
}

type Real = fn(f64) -> Option<f64>;

const NUMBERS: &[(&str, f64)] = &[
    ("1", 1.0),
    ("2", 2.0),
    ("3", 3.0),
    ("5", 5.0),
    ("0.5", 0.5),
    ("2.0", 2.0),
    ("0.1", 0.1),
    ("pi", std::f64::consts::PI),
    ("sqrt(2)", std::f64::consts::SQRT_2),
    ("1/3", 1.0 / 3.0),
];

const INSERTED: &[(&str, f64)] = &[
    ("0.5", 0.5),
    ("1.5", 1.5),
    ("2.0", 2.0),
    ("0.1", 0.1),
    ("sqrt(2)", std::f64::consts::SQRT_2),
    ("pi", std::f64::consts::PI),
    ("1/3", 1.0 / 3.0),
    ("-4", -4.0),
    ("2", 2.0),
    ("0", 0.0),
    ("45", 45.0),
    ("7/3", 7.0 / 3.0),
    ("-0.5", -0.5),
];

fn tree(random: &mut Random, depth: usize, degrees: bool) -> Tree {
    if depth == 0 {
        if random.below(100) < 55 {
            return Tree { text: "{}".into(), value: Box::new(Some), uses_x: true };
        }
        let (text, value) = random.one_of(NUMBERS);
        return Tree {
            text: format!("({text})"),
            value: Box::new(move |_| Some(value)),
            uses_x: false,
        };
    }
    let a = tree(random, depth - 1, degrees);
    let radians = move |v: f64| if degrees { v.to_radians() } else { v };
    let one: Option<(&str, &str, Real)> = match random.below(100) {
        0..12 => Some(("sqrt(", ")", |v| (v >= 0.0).then(|| v.sqrt()))),
        12..18 => Some(("ln(", ")", |v| (v > 0.0).then(|| v.ln()))),
        18..28 => Some(("(", ")^2", |v| Some(v * v))),
        28..32 => Some(("sin(", ")", |v| Some(v.sin()))),
        32..36 => Some(("cos(", ")", |v| Some(v.cos()))),
        36..40 => Some(("abs(", ")", |v| Some(v.abs()))),
        _ => None,
    };
    if let Some((before, after, f)) = one {
        let angle = matches!(before, "sin(" | "cos(");
        let inner = a.value;
        return Tree {
            text: format!("{before}{}{after}", a.text),
            value: Box::new(move |x| {
                let v = inner(x)?;
                f(if angle { radians(v) } else { v })
            }),
            uses_x: a.uses_x,
        };
    }
    let b = tree(random, depth - 1, degrees);
    let op = random.one_of(&['+', '-', '*', '*', '/', '/']);
    let (left, right) = (a.value, b.value);
    Tree {
        text: format!("({}){op}({})", a.text, b.text),
        value: Box::new(move |x| {
            let (a, b) = (left(x)?, right(x)?);
            Some(match op {
                '+' => a + b,
                '-' => a - b,
                '*' => a * b,
                _ if b == 0.0 => return None,
                _ => a / b,
            })
        }),
        uses_x: a.uses_x || b.uses_x,
    }
}

/// Tegnet og teksten i svaret på den siste raden, eller `None` når den er en feil.
fn answer(rows: &[String], degrees: bool) -> Option<(String, String)> {
    let mut session = Session::new();
    let mut settings = session.settings();
    settings.angle_unit = if degrees { AngleUnit::Degrees } else { AngleUnit::Radians };
    session.set_settings(settings);
    let mut last = None;
    for (i, text) in rows.iter().enumerate() {
        let CasResult::Ok { row } = session.cas_eval(i + 1, text, CasMode::Exact) else {
            panic!("{text}: kunne ikke leses")
        };
        let row = to_value(row).unwrap();
        last = row["error"].is_null().then(|| {
            let sign = row["result"][0]["sign"].as_str().unwrap_or("").to_owned();
            (sign, row["output"]["text"].as_str().unwrap_or("").to_owned())
        });
    }
    // `b` alene når `b := …` er en feil, er en ukjent.
    last.filter(|(_, text)| text != "b")
}

fn ways(text: &str, x: &str) -> Vec<(&'static str, Vec<String>)> {
    let with = |x: &str| text.replace("{}", x);
    let own = |x: &str| x.to_owned();
    let direct = with(&format!("({x})"));
    vec![
        ("rett inn", vec![direct.clone()]),
        ("navn", vec![format!("a := {x}"), with("a")]),
        ("funksjon", vec![format!("f(x) := {}", with("x")), format!("f({x})")]),
        (
            "funksjon av et navn",
            vec![format!("a := {x}"), format!("f(x) := {}", with("x")), own("f(a)")],
        ),
        ("Bytt", vec![format!("Bytt({}; x, {x})", with("x"))]),
        ("$n", vec![own(x), with("$1")]),
        ("svaret som navn", vec![format!("b := {direct}"), own("b")]),
        ("svaret regnet videre", vec![format!("b := {direct}"), own("b+0")]),
        ("svaret som $n", vec![direct.clone(), own("$1")]),
        ("i en liste", vec![format!("sum({{{direct}, 0}})")]),
    ]
}

/// Har svaret et desimaltall?
fn decimal(text: &str) -> bool {
    text.as_bytes()
        .windows(3)
        .any(|w| w[0].is_ascii_digit() && w[1] == b'.' && w[2].is_ascii_digit())
}

fn check(seed: u64, count: usize, degrees: bool) {
    let mut random = Random(seed);
    let mut found = Vec::new();
    let mut tried = 0;
    while tried < count {
        let depth = random.one_of(&[2, 2, 3]);
        let tree = tree(&mut random, depth, degrees);
        let (x, at) = random.one_of(INSERTED);
        if !tree.uses_x {
            continue;
        }
        // Så nær null at flyttallene ikke kan avgjøre det, eller for stort til å vises med tre
        // desimaler.
        let value = (tree.value)(at);
        if value.is_some_and(|v| !v.is_finite() || v.abs() > 1e6 || v.abs() < 1e-2) {
            continue;
        }
        tried += 1;
        let ways = ways(&tree.text, x);
        let answers: Vec<_> = ways.iter().map(|(_, rows)| answer(rows, degrees)).collect();
        for ((way, rows), got) in ways.iter().zip(&answers) {
            let wrong = match (got, value) {
                (None, None) => false,
                (Some((sign, text)), Some(value)) => {
                    let number = parse(text).ok().and_then(|e| {
                        let e = if degrees { setika_geo::angles::radian_form(&e) } else { e };
                        eval_f64(&e, &EmptyEnv).ok()
                    });
                    let near = if sign == "equals" { 1e-9 * value.abs().max(1.0) } else { 5.1e-4 };
                    number.is_none_or(|n| (n - value).abs() > near)
                }
                _ => true,
            };
            if wrong {
                found.push(format!("{way}: {rows:?} ga {got:?}, riktig er {value:?}"));
            }
            let form = |a: &Option<(String, String)>| {
                a.as_ref().map(|(sign, text)| (sign == "equals", decimal(text)))
            };
            if form(got) != form(&answers[0]) {
                found.push(format!("{way}: {rows:?} ga {got:?}, rett inn {:?}", answers[0]));
            }
        }
    }
    assert!(found.is_empty(), "{} avvik:\n{}", found.len(), found.join("\n"));
}

#[test]
fn every_way_of_writing_gives_the_same_answer_1() {
    check(0x0a11_5a4e_0001, 90, false);
}

#[test]
fn every_way_of_writing_gives_the_same_answer_2() {
    check(0x0a11_5a4e_0002_0000, 90, false);
}

#[test]
fn every_way_of_writing_gives_the_same_answer_in_degrees_1() {
    check(0x0a11_5a4e_0003, 90, true);
}

#[test]
fn every_way_of_writing_gives_the_same_answer_in_degrees_2() {
    check(0x0a11_5a4e_0004_0000, 90, true);
}

/// Formen følger verdien også der svaret er en løsning, et punkt, en vektor eller en liste.
#[test]
fn a_decimal_number_gives_decimal_answers_through_a_name() {
    let text = |rows: &[&str]| {
        let rows: Vec<String> = rows.iter().map(|r| (*r).to_owned()).collect();
        answer(&rows, false).unwrap_or_else(|| panic!("{rows:?} er en feil")).1
    };
    for (direct, through) in [
        (&["2.0/3"][..], &["4.0/2", "$1/3"][..]),
        (&["2.0*pi"], &["f(x) := 2.0*x", "f(pi)"]),
        (&["Løs(2.0x = 1/3)"], &["f(x) := 2.0x", "Løs(f(x) = 1/3)"]),
        (&["Løs(x^2 - 2.0 = 0)"], &["a := 2.0", "Løs(x^2 - a = 0)"]),
        (&["Avstand((2.0, 1), (0, 0))"], &["A := (2.0, 1)", "Avstand(A, (0, 0))"]),
        (&["{2.0, 1}/3"], &["L := {2.0, 1}", "L/3"]),
        (&["1.2*5/7"], &["1.2", "$1*5", "$2/7"]),
        (&["1.2*5/7"], &["a := 1.2", "b := a*5", "b/7"]),
        (&["(0.5/2)/25"], &["f(x) := (0.5/x)/25", "f(2)"]),
        (&["Faktoriser(0.5*24)"], &["n := 0.5*24", "Faktoriser(n)"]),
    ] {
        assert_eq!(text(through), text(direct), "{through:?}");
    }
    assert_eq!(text(&["f(x) := x^2 - 2.0", "Nullpunkt(f)"]), "A ≈ (-1.414, 0)");
    // Faktorene er svaret, ikke tallet.
    assert_eq!(text(&["Faktoriser(0.5*24)"]), "2^2*3");
}

/// En definisjon som vises slik den er skrevet, er ikke avrundet (D374), og et merket tall
/// (`1*π`) vises aldri.
#[test]
fn a_definition_shown_as_written_has_no_approximation_sign() {
    for (rows, want) in [
        (&["f(x) := 2.5x + 1/3"][..], "f(x) = 2.5*x + 1/3"),
        (&["a := 2.0", "f(x) := a*x + 1/3"], "f(x) = 2*x + 1/3"),
        (&["f(x) := 2.0x^2", "g(x) := f(x)/3"], "g(x) = 2*x^2/3"),
        (&["a := 1.0*pi", "f(x) := a*x"], "f(x) = π*x"),
        (&["1.0*pi", "f(x) := $1*x"], "f(x) = π*x"),
    ] {
        let rows: Vec<String> = rows.iter().map(|r| (*r).to_owned()).collect();
        let (sign, text) = answer(&rows, false).unwrap();
        assert_eq!((sign.as_str(), text.as_str()), ("gives", want), "{rows:?}");
    }
    let rows = ["f(x) := 1.23456x^2", "g(x) := f(x)/3"].map(str::to_owned);
    assert_eq!(answer(&rows, false).unwrap().0, "approx");
}

/// Grensen i en definisjonsmengde går videre som den er skrevet, også når forskriften har et
/// desimaltall: `1/3` er ikke med i `x > 1/3`, men er større enn 0.333333333333333.
#[test]
fn a_domain_beside_a_decimal_number_keeps_its_exact_bound() {
    for rows in [
        &["f(x) := 2.0*x, x > 1/3", "f(1/3)"][..],
        &["f(x) := 2.5*x, x > 1/3", "f(1/3)"],
        &["a := 4.0/2", "f(x) := a*x, x > 1/3", "f(1/3)"],
    ] {
        let rows: Vec<String> = rows.iter().map(|r| (*r).to_owned()).collect();
        assert_eq!(answer(&rows, false), None, "{rows:?}");
    }
    let rows = ["f(x) := Hvis(x > sqrt(2), 2.5*x, 0)", "f(sqrt(2))"].map(str::to_owned);
    assert_eq!(answer(&rows, false).unwrap().1, "0");
}

/// Merket på et tall fra desimaltall (`1*π`) vises heller ikke i Behold.
#[test]
fn a_kept_reference_shows_no_mark() {
    let mut session = Session::new();
    session.cas_eval(1, "Løs(x = 1.0*pi)", CasMode::Exact);
    let CasResult::Ok { row } = session.cas_eval(2, "$1", CasMode::Keep) else { panic!() };
    let row = to_value(row).unwrap();
    assert_eq!(row["output"]["text"], "x = π", "{row}");
}
