//! Et tall utenfor definisjonsmengden gir en feil uansett hvordan det når uttrykket: skrevet rett
//! inn, gjennom et navn, en funksjon av én eller flere variabler, en liste, `Hvis`, en delt
//! forskrift, en rekke eller `Bytt` (#266, D345). Forenklingen tar bort kravet (`sqrt(a)^2` er `a`),
//! så et galt svar ser riktig ut.

use serde_json::to_value;
use setika_api::{CasMode, CasResult, Session};
use setika_expr::{EmptyEnv, eval_f64};

/// Svaret på den siste raden, eller `ERR kode` og stedet feilen nevner.
fn run(rows: &[&str]) -> String {
    let mut session = Session::new();
    let mut last = String::new();
    for (i, text) in rows.iter().enumerate() {
        let CasResult::Ok { row } = session.cas_eval(i + 1, text, CasMode::Exact) else {
            panic!("{text}: kunne ikke leses")
        };
        let row = to_value(row).unwrap();
        last = match row["error"]["code"].as_str() {
            Some(code) => {
                let of =
                    |name: &str| row["error"]["params"][name].as_str().unwrap_or("").to_owned();
                match code {
                    "cas.undefinedAt" => format!("ERR {} = {}", of("variable"), of("value")),
                    "cas.outsideDomain" => format!("ERR {}", of("expr")),
                    _ => format!("ERR {code}"),
                }
            }
            None => row["output"]["text"].as_str().unwrap_or("").to_owned(),
        };
    }
    last
}

fn each(cases: &[(&[&str], &str)]) {
    for (rows, want) in cases {
        assert_eq!(run(rows), *want, "{rows:?}");
    }
}

#[test]
fn a_named_number_outside_the_domain_is_an_error() {
    each(&[
        (&["a := -4", "b := -9", "sqrt(a)*sqrt(b)"], "ERR sqrt(−4)"),
        (&["a := -4", "sqrt(a)^2"], "ERR sqrt(−4)"),
        (&["a := -4", "e^(ln(a))"], "ERR ln(−4)"),
        (&["a := -4", "ln(a) - ln(a)"], "ERR ln(−4)"),
        (&["a := -4", "{sqrt(a)^2, 1}"], "ERR sqrt(−4)"),
        (&["a := -4", "A := (sqrt(a)^2, 2)"], "ERR sqrt(−4)"),
        (&["a := -4", "b := sqrt(a)^2"], "ERR sqrt(−4)"),
        (&["a := -4", "sqrt(a)^2 == -4"], "ERR sqrt(−4)"),
        (&["a := -4", "Forenkle(sqrt(a)^2)"], "ERR sqrt(−4)"),
        (&["a := -4", "Hvis(a < 5, sqrt(a)^2, 7)"], "ERR sqrt(−4)"),
        (&["a := -4", "Hvis(a > 5, sqrt(a)^2, 7)"], "7"),
        (&["a := -4", "f(x) := sqrt(x)^2", "f(a)"], "ERR x = −4"),
        (&["k := 3", "f(x) := sqrt(x)^2", "f(-k)"], "ERR x = −3"),
        (&["a := -4", "f(x) := sqrt(x)", "g(x) := x^2", "g(f(a))"], "ERR x = −4"),
        (&["f(x) := x + sqrt(a)^2", "a := -4", "f(2)"], "ERR sqrt(−4)"),
        (&["f(x) := sqrt(x - a)^2", "a := 3", "f(1)"], "ERR x = 1"),
        // Innenfor er svaret som før.
        (&["a := 4", "b := 9", "sqrt(a)*sqrt(b)"], "6"),
        (&["a := -4", "b := -9", "sqrt(a*b)"], "6"),
        // Løpevariabelen er ikke tallet med samme navn.
        (&["k := -3", "Sum(sqrt(k)^2; k, 1, 2)"], "3"),
        (&["n := -4", "Integral(sqrt(n); n, 0, 4)"], "16/3"),
        (&["a := -4", "sqrt(a)*sqrt(a)*i"], "-4*i"),
    ]);
}

#[test]
fn several_variables_lists_and_pieces_are_checked_too() {
    each(&[
        (&["f(x, y) := sqrt(x)*sqrt(y)", "f(-4, -9)"], "ERR x = −4"),
        (&["f(x, y) := sqrt(x)*sqrt(y)", "f(4, -9)"], "ERR y = −9"),
        (&["f(x, y) := sqrt(x + y)^2", "f(1, -9)"], "ERR x = 1, y = −9"),
        (&["f(x, y) := sqrt(x)*sqrt(y)", "f(4, 9)"], "6"),
        (&["f(x) := sqrt(x)^2", "f({-1, 2})"], "ERR x = −1"),
        (&["f(x) := sqrt(x)^2", "L := {-1, 2}", "sum(f(L))"], "ERR x = −1"),
        (&["sqrt({-1, 2})^2"], "ERR sqrt(−1)"),
        (&["f(x) := sqrt(x)^2, x < 5; 7, x >= 5", "f(-1)"], "ERR x = −1"),
        (&["f(x) := sqrt(x)^2, x < 5; 7, x >= 5", "g(x) := f(x)", "g(-1)"], "ERR x = −1"),
        (&["f(x) := Hvis(x < 5, x/x, 7)", "f(0)"], "ERR x = 0"),
        (&["f(x) := Hvis(x < 5, x/x, 7)", "f(6)"], "7"),
        (&["f(x) := Hvis(x < 5, x/x, 7), x < 9", "f(0)"], "ERR x = 0"),
        (&["f(x) := Hvis(x >= 0, x^2/x, 1)", "Løs(f(x) = 0)"], "{}"),
        (&["f(x) := Hvis(x < 5, sqrt(x)^2, 7)", "Løs(f(x) = x)"], "{0 <= x < 5, x = 7}"),
        // En ukjent ved siden av hindrer ikke kontrollen av tallet.
        (&["f(x, y) := sqrt(x)^2 + y", "f(-4, t)"], "ERR x = −4"),
        (&["f(x, y) := sqrt(x)^2 + y", "f(4, t)"], "t + 4"),
        (&["f(x) := sqrt(x)^2", "f({-4, t})"], "ERR x = −4"),
        (&["sqrt({-4, t})^2"], "ERR sqrt(−4)"),
        (&["{1, 2, 3}/{{1, 2}, {3, 4}}"], "ERR cas.listLength"),
        // Et brudd som stopper utregningen, gjelder bare i grenen som velges.
        (&["Hvis(1 > 0, 7, Bytt(y = x/x; x, 0))"], "7"),
        (&["Hvis(1 < 0, 7, Bytt(y = x/x; x, 0))"], "ERR x = 0"),
        (&["Hvis(t > 0, 7, Bytt(x/x; x, 0))"], "ERR x = 0"),
        (&["f(x) := ln(x)", "Hvis(1 > 0, 7, f'(-1))"], "7"),
        (&["f(x) := ln(x)", "Hvis(1 < 0, 7, f'(-1))"], "ERR x = −1"),
    ]);
}

#[test]
fn series_substitution_and_graph_points_are_checked_too() {
    each(&[
        (&["Sum(sqrt(k)^2; k, -3, -1)"], "ERR k = −3"),
        (&["Produkt(sqrt(k)^2; k, -3, -1)"], "ERR k = −3"),
        (&["Følge(sqrt(n)^2, n, -3, -1)"], "ERR n = −3"),
        (&["f(x) := sqrt(x)^2", "Sum(f(k); k, -3, -1)"], "ERR k = −3"),
        (&["Bytt(y = x^2/x; x, 0)"], "ERR x = 0"),
        (&["Bytt({x^2/x, x + 1}; x, 0)"], "ERR x = 0"),
        (&["Bytt(y < sqrt(x)^2; x, -4)"], "ERR x = −4"),
        (&["Bytt(y = a*sqrt(x)^2; x, 4)"], "y = 4*a"),
        // Med `i` i uttrykket har `sqrt(-4)` en verdi, men ikke `x/x` i 0.
        (&["Bytt(y = sqrt(x)^2 + i; x, -4)"], "y = i - 4"),
        (&["Bytt(sqrt(x)^2 + i; x, -4)"], "i - 4"),
        (&["Bytt(y = x/x + i; x, 0)"], "ERR x = 0"),
        (&["Bytt(sqrt(x)^2/(x + 4) + i; x, -4)"], "ERR x = −4"),
        (&["maks(1/(1/0), 9)"], "ERR 1/0"),
        (&["f(x) := 1/(1/x)", "Skjæring(f, x = 0)"], "ERR row.noCrossing"),
        (&["f(x) := 1/ln(x)", "Skjæring(f, x = 0)"], "ERR row.noCrossing"),
        (&["f(x) := 1/(1/x)", "Skjæring(f, x = 2)"], "A = (2, 2)"),
    ]);
}

/// Uttrykk trukket med fast frø.
struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % n
    }

    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len() as u64) as usize]
    }

    fn tree(&mut self, depth: u32) -> Tree {
        if depth == 0 {
            return match self.below(6) {
                n @ 1..=3 => Tree::N(n as u32),
                _ => Tree::X,
            };
        }
        let kind = self.below(100);
        let mut sub = || Box::new(self.tree(depth - 1));
        match kind {
            0..28 => Tree::One("sqrt", sub()),
            28..42 => Tree::One("ln", sub()),
            42..55 => Tree::One("square", sub()),
            55..67 => Tree::Two('/', sub(), sub()),
            67..80 => Tree::Two('*', sub(), sub()),
            80..90 => Tree::Two('-', sub(), sub()),
            _ => Tree::Two('+', sub(), sub()),
        }
    }
}

enum Tree {
    X,
    N(u32),
    One(&'static str, Box<Tree>),
    Two(char, Box<Tree>, Box<Tree>),
}

/// Hvorfor et tre ikke har en verdi.
enum NoValue {
    Undefined,
    /// Så nær en grense at flyttall ikke avgjør.
    Unsure,
}

impl Tree {
    fn text(&self, x: &str) -> String {
        match self {
            Tree::X => x.to_owned(),
            Tree::N(n) => n.to_string(),
            Tree::One("square", a) => format!("({})^2", a.text(x)),
            Tree::One(name, a) => format!("{name}({})", a.text(x)),
            Tree::Two(op, a, b) => format!("({}){op}({})", a.text(x), b.text(x)),
        }
    }

    fn has_x(&self) -> bool {
        match self {
            Tree::X => true,
            Tree::N(_) => false,
            Tree::One(_, a) => a.has_x(),
            Tree::Two(_, a, b) => a.has_x() || b.has_x(),
        }
    }

    /// Verdien i `x` med de reelle reglene, uavhengig av motoren: hvert ledd må ha en verdi.
    fn value(&self, x: f64) -> Result<f64, NoValue> {
        let sure = |v: f64| match v != 0.0 && v.abs() < 1e-9 {
            true => Err(NoValue::Unsure),
            false => Ok(v),
        };
        match self {
            Tree::X => Ok(x),
            Tree::N(n) => Ok(f64::from(*n)),
            Tree::One(name, a) => {
                let a = a.value(x)?;
                match *name {
                    "square" => Ok(a * a),
                    "sqrt" if a >= 0.0 => Ok(a.sqrt()),
                    "ln" if a > 0.0 => Ok(a.ln()),
                    _ => Err(NoValue::Undefined),
                }
            }
            Tree::Two(op, a, b) => {
                let (a, b) = (a.value(x)?, b.value(x)?);
                match op {
                    '/' if b == 0.0 => Err(NoValue::Undefined),
                    '/' => Ok(a / b),
                    '*' => Ok(a * b),
                    '-' => sure(a - b),
                    _ => sure(a + b),
                }
            }
        }
    }
}

/// Tilfeldige uttrykk regnet ut på alle måtene et tall kan nå dem: ingen gir et svar der uttrykket
/// ikke er definert, og ingen gir feil eller et annet tall der det er det.
#[test]
fn random_expressions_have_a_value_exactly_where_they_are_defined() {
    type Way = (&'static str, fn(&Tree, &str) -> Vec<String>);
    let ways: [Way; 9] = [
        ("tallet", |e, p| vec![e.text(&format!("({p})"))]),
        ("et navn", |e, p| vec![format!("a := {p}"), e.text("a")]),
        ("en funksjon", |e, p| vec![format!("f(x) := {}", e.text("x")), format!("f({p})")]),
        ("en funksjon av et navn", |e, p| {
            vec![format!("a := {p}"), format!("f(x) := {}", e.text("x")), "f(a)".into()]
        }),
        ("to variabler", |e, p| {
            vec![format!("f(x, b) := {} + b", e.text("x")), format!("f({p}, 0)")]
        }),
        ("en liste", |e, p| vec![format!("f(x) := {}", e.text("x")), format!("sum(f({{{p}}}))")]),
        ("Hvis", |e, p| {
            vec![format!("f(x) := Hvis(x < 50, {}, 7)", e.text("x")), format!("f({p})")]
        }),
        ("en delt forskrift", |e, p| {
            vec![format!("f(x) := {}, x < 50; 7, x >= 50", e.text("x")), format!("f({p})")]
        }),
        ("en rekke", |e, p| vec![format!("Sum({}; k, {p}, {p})", e.text("k"))]),
    ];
    let mut random = Random(0x5e71_ca00_0266);
    let mut cases = Vec::new();
    while cases.len() < 120 {
        let tree = random.tree(3);
        let point = random.pick(&["-4", "-2", "-1", "0", "1", "4"]);
        if !tree.has_x() {
            continue;
        }
        match tree.value(point.parse().unwrap()) {
            Ok(value) => cases.push((tree, point, Some(value))),
            Err(NoValue::Undefined) => cases.push((tree, point, None)),
            Err(NoValue::Unsure) => {}
        }
    }
    let check = |(way, rows): &Way, (tree, point, want): &(Tree, &str, Option<f64>)| {
        let rows = rows(tree, point);
        let got = run(&rows.iter().map(String::as_str).collect::<Vec<_>>());
        // En funksjon som ikke er definert noe sted, blir ikke til, og kallet står uregnet.
        let value = setika_expr::parse(&got.replace('−', "-"))
            .ok()
            .filter(|_| !got.starts_with("ERR"))
            .and_then(|e| eval_f64(&e, &EmptyEnv).ok());
        let right = match (want, value) {
            (None, value) => value.is_none(),
            (Some(want), Some(got)) => (want - got).abs() <= 1e-6 * want.abs().max(1.0),
            (Some(_), None) => false,
        };
        (!right).then(|| format!("{way}: {rows:?} ga {got}, riktig {want:?}"))
    };
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let parts: Vec<_> = cases
            .chunks(30)
            .map(|part| {
                let all = || part.iter().flat_map(|c| ways.iter().filter_map(|w| check(w, c)));
                scope.spawn(move || all().collect::<Vec<_>>())
            })
            .collect();
        parts.into_iter().flat_map(|p| p.join().unwrap()).collect()
    });
    let defined = cases.iter().filter(|(.., want)| want.is_some()).count();
    let undefined = cases.len() - defined;
    assert!(defined > 30 && undefined > 30, "{defined} definerte og {undefined} udefinerte");
    assert!(wrong.is_empty(), "{} feil:\n{}", wrong.len(), wrong.join("\n"));
}
