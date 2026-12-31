//! Den deriverte er bare definert der funksjonen er det: `f(x) := x^2 - 8ln(x)` har `x > 0`, så
//! `f'(x) = 0` har bare løsningen 2. Svaret vises uten kravet (D345), men utregningene og grafen
//! holder seg innenfor.

use setika_api::{DrawItem, Session, Viewport};

use crate::common::{answer, code, put, put_at, run_rows, ten_digits};

const F: &str = "f(x) := x^2 - 8ln(x)";
const UNDEFINED: &str = "ERR cas.undefinedAt";

fn check(cases: &[(&[&str], &str)]) {
    for (rows, expected) in cases {
        assert_eq!(run_rows(rows), *expected, "{rows:?}");
    }
}

#[test]
fn equations_and_inequalities_stay_where_the_function_is_defined() {
    check(&[
        (&[F, "Løs(f'(x) = 0)"], "x = 2"),
        (&[F, "Løs(f' = 0)"], "x = 2"),
        (&[F, "Løs(f'(x) > 0)"], "x > 2"),
        (&[F, "Løs(f'(x + 1) = 0)"], "x = 1"),
        (&[F, "Løs(2f'(x) + 1 = 1)"], "x = 2"),
        (&[F, "NLøs(f'(x) = 0)"], "x = 2"),
        (&[F, "Nullpunkt(f')"], "x = 2"),
        (&["Løs(Deriver(x^2 - 8ln(x)) = 0)"], "x = 2"),
        // En rad med `f'(x)` gir grafen `f'`, og den holder seg innenfor den også.
        (&[F, "f'(x)", "Løs(f'(x) = 0)"], "x = 2"),
    ]);
}

#[test]
fn a_value_outside_is_undefined() {
    check(&[
        (&[F, "f'(-1)"], UNDEFINED),
        (&[F, "f'(x)", "f'(-1)"], UNDEFINED),
        (&[F, "f''(-1)"], UNDEFINED),
        (&[F, "f'({-1, 2})"], UNDEFINED),
        (&[F, "f'(-1) + 1"], UNDEFINED),
        (&[F, "f'(4)"], "6"),
        // Hullet i `f` er et hull i `f'` også.
        (&["f(x) := (x^2 - 1)/(x - 1)", "f'(1)"], UNDEFINED),
        (&["f(x) := (x^2 - 1)/(x - 1)", "f'(2)"], "1"),
        // Bare biten som gjelder i punktet, stiller krav.
        (&["f(x) := ln(x), x < 1; x^2, x >= 1", "f'(-1)"], UNDEFINED),
        (&["f(x) := ln(x), x < 1; x^2, x >= 1", "f'(3)"], "6"),
    ]);
}

#[test]
fn an_integral_outside_is_undefined() {
    let f = "f(x) := ln(x)";
    check(&[
        (&[f, "Integral(f'; -2, -1)"], "ERR cas.undefined"),
        (&[f, "Integral(f'(x); x, -2, -1)"], "ERR cas.undefined"),
        (&[f, "Integral(f'(x); x, 1, e)"], "1"),
    ]);
}

#[test]
fn a_vector_function_has_the_domain_of_its_coordinates() {
    let v = "v(t) := [t, ln(t)]";
    check(&[
        (&[v, "v'(-1)"], UNDEFINED),
        (&[v, "v'(2)"], "[1, 1/2]"),
        (&[v, "Løs(v'(t) = [1, -1])"], "{}"),
        (&[v, "Løs(v'(t) = [1, 1/3])"], "t = 3"),
    ]);
}

#[test]
fn a_definition_from_a_derivative_keeps_the_domain() {
    let f = "f(x) := ln(x)";
    for g in ["g(x) := f'(x)", "g(x) := Deriver(f)", "g(x) := Deriver(ln(x); x)", "g := Deriver(f)"]
    {
        check(&[
            (&[f, g, "g(-1)"], UNDEFINED),
            (&[f, g, "g(2)"], "1/2"),
            (&[f, g, "Løs(g = -1)"], "{}"),
        ]);
    }
    check(&[
        (&[f, "h(x) := f'(x + 2)", "h(-1)"], "1"),
        (&[f, "h(x) := f'(x + 2)", "h(-3)"], UNDEFINED),
        (&[f, "g(x) := f'(x)", "h(x) := g(x) + 1", "h(-1)"], UNDEFINED),
        // Bitene i `g` står som skrevet, men vises regnet ut.
        (&["f(x) := ln(x) + x, x < 5", "g(x) := f'(x)", "g(x)"], "g(x) = (x + 1)/x, x < 5"),
    ]);
}

#[test]
fn the_answer_is_shown_without_the_requirement() {
    check(&[
        (&["f(x) := ln(x)", "f'(x)"], "f'(x) = 1/x"),
        (&["f(x) := ln(x)", "g(x) := f'(x)"], "g(x) = 1/x"),
        (&["f(x) := ln(x)", "g(x) := f'(x)", "g(x)"], "1/x"),
    ]);
}

#[test]
fn a_derivative_defined_everywhere_is_unchanged() {
    check(&[
        (&["f(x) := x^2", "f'(-1)"], "-2"),
        (&["f(x) := x^2", "g := Deriver(f)", "g(-1)"], "-2"),
        (&["f(x) := ln(abs(x))", "f'(-1)"], "-1"),
        (&["f(x) := ln(abs(x))", "Løs(f'(x) = -1)"], "x = -1"),
        (&["f(x) := x*ln(x)", "Løs(f'(x) = 0)"], "x = 1/e"),
    ]);
}

/// Den minste og største x-verdien grafene i figuren er tegnet for.
fn drawn(s: &Session) -> (f64, f64) {
    let viewport = Viewport {
        xmin: -4.0,
        xmax: 4.0,
        ymin: -4.0,
        ymax: 4.0,
        width_px: 800.0,
        height_px: 800.0,
    };
    let items = s.draw_list("graphics", &viewport).items;
    let xs = items.iter().flat_map(|i| match i {
        DrawItem::Polyline { points, object: Some(_), .. } => {
            points.iter().map(|p| p[0]).collect::<Vec<_>>()
        }
        _ => Vec::new(),
    });
    xs.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(x), b.max(x)))
}

#[test]
fn the_graph_and_the_answers_follow_when_the_function_is_edited_or_deleted() {
    let mut s = ten_digits();
    put(&mut s, "f(x) := ln(x)");
    put(&mut s, "f'(x)");
    put(&mut s, "f'(-1)");
    put(&mut s, "g(x) := f'(x)");
    put(&mut s, "g(-1)");
    let (left, right) = drawn(&s);
    assert!(left >= 0.0 && right > 3.9, "{left} {right}");

    put_at(&mut s, 1, "f(x) := x^2");
    assert_eq!(answer(&s.cas_rows()[1]), "f'(x) = 2*x");
    assert_eq!(answer(&s.cas_rows()[2]), "-2");
    assert_eq!(answer(&s.cas_rows()[4]), "-2");
    assert!(drawn(&s).0 < -1.9);

    put_at(&mut s, 1, "f(x) := ln(x)");
    assert_eq!(code(&s.cas_rows()[2]), Some("cas.undefinedAt"));
    assert_eq!(code(&s.cas_rows()[4]), Some("cas.undefinedAt"));
    assert!(drawn(&s).0 >= 0.0);

    // Uten `f` er det ingen derivert å regne med, og ingen rad beholder det gamle svaret.
    s.cas_delete(1);
    for row in s.cas_rows() {
        let left = row.output.as_ref().map(|o| o.text.clone()).unwrap_or_default();
        assert!(row.error.is_some() || left.contains("f'("), "{}: {left}", row.input);
    }
}

/// #265: grensen og en innsatt verdi leser uttrykket slik det er skrevet, også når det er en derivert.
#[test]
fn limits_and_substitution_stay_where_the_function_is_defined() {
    let f = "f(x) := ln(x)";
    let nowhere = "ERR cas.limitNoDomain";
    check(&[
        (&[f, "Grense(f'(x); x, -1)"], nowhere),
        (&[f, "Grense(f'(x); x, 0, -)"], nowhere),
        (&["Grense(sqrt(x)^2; x, -1)"], nowhere),
        (&["Grense(sqrt(x); x, 0, -)"], nowhere),
        // Fra den ene siden funksjonen er definert på.
        (&[f, "Grense(f'(x); x, 0, +)"], "∞"),
        (&[f, "Grense(f'(x); x, 0)"], "∞"),
        (&["Grense(sqrt(x); x, 0)"], "0"),
        (&[f, "Grense(f'(x); x, 2)"], "1/2"),
        // Et hull har en grense, men ingen verdi.
        (&["f(x) := (x^2 - 1)/(x - 1)", "Grense(f'(x); x, 1)"], "1"),
        (&["f(x) := (x^2 - 1)/(x - 1)", "Bytt(f'(x); x, 1)"], UNDEFINED),
        (&["Grense(1/x; x, 0)"], "ERR cas.noLimit"),
        (&[f, "Bytt(f'(x); x, -1)"], UNDEFINED),
        (&["Bytt(sqrt(x)^2; x, -1)"], UNDEFINED),
        (&["Bytt(x/x; x, 0)"], UNDEFINED),
        (&[f, "Bytt(f'(x); x, 2)"], "1/2"),
        (&[f, "Bytt(f'(x); x, a)"], "1/a"),
    ]);
}

/// To biter med samme deriverte får ikke hverandres krav.
#[test]
fn pieces_with_the_same_derivative_keep_their_own_requirements() {
    let f = "f(x) := ln(x), x > 0; ln(-x), x < 0";
    check(&[
        (&[f, "f'(2)"], "1/2"),
        (&[f, "f'(-2)"], "-1/2"),
        (&[f, "f''(-2)"], "-1/4"),
        (&[f, "f'(0)"], UNDEFINED),
        (&[f, "Løs(f'(x) = -1)"], "x = -1"),
        (&[f, "Grense(f'(x); x, -2)"], "-1/2"),
        (&[f, "Bytt(f'(x); x, -2)"], "-1/2"),
        (&["f(x) := ln(x), x < 1; x^2, x >= 1", "Bytt(f'(x); x, -1)"], UNDEFINED),
    ]);
}

#[test]
fn several_values_are_checked_together() {
    let f = "f(x) := ln(x)";
    check(&[
        (&[f, "g(x, a) := f'(x) + a", "g(-1, 2)"], UNDEFINED),
        (&[f, "g(x, a) := f'(x) + a", "g(2, 2)"], "5/2"),
        (&[f, "g(x, a) := f'(x + a)", "g(-1, 0)"], UNDEFINED),
        (&[f, "g(x, a) := f'(x + a)", "g(-1, 3)"], "1/2"),
        (&["Bytt(sqrt(x + y)^2; x = -1, y = 0)"], UNDEFINED),
        (&["Bytt(sqrt(x + y)^2; x = -1, y = 2)"], "1"),
        (&[f, "Bytt(f'(x + y); x = -1, y = 0)"], UNDEFINED),
    ]);
}

#[test]
fn a_pole_in_the_requirement_and_a_variable_exponent_are_read_in_the_point() {
    let f = "f(x) := ln(1/x)";
    check(&[
        (&[f, "Grense(f'(x); x, 0, -)"], "ERR cas.limitNoDomain"),
        (&[f, "Grense(f'(x); x, 0)"], "-∞"),
        // `x^x` har en verdi i -2, men ingen derivert der.
        (&["Bytt(x^x; x, -2)"], "1/4"),
        (&["f(x) := x^x", "f'(-2)"], UNDEFINED),
    ]);
}

/// `e^x` er den deriverte av alle: kravene leses én gang per funksjon, ikke i alle rekkefølger.
#[test]
fn many_functions_with_the_same_derivative_are_read_once() {
    let names = ["f", "g", "h", "p", "q", "r", "s", "t", "u"];
    let mut rows: Vec<String> =
        names.iter().enumerate().map(|(i, n)| format!("{n}(x) := e^x + {}", i + 1)).collect();
    let sum: Vec<String> = names.iter().map(|n| format!("{n}'(x)")).collect();
    rows.push(format!("Løs({} = 9)", sum.join(" + ")));
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let start = std::time::Instant::now();
    assert_eq!(run_rows(&rows), "x = 0");
    assert!(start.elapsed().as_secs() < 10, "{:?}", start.elapsed());
}

/// #281: en derivert i en rad uten navn holder seg innenfor den også, gjennom `$n`, et nytt navn og
/// en omskriving. Raden viser det samme som før.
#[test]
fn an_unnamed_derivative_keeps_the_domain() {
    let row = "Deriver(x^2 - 8ln(x))";
    let none = "{}";
    check(&[
        (&[row], "(2*x^2 - 8)/x"),
        (&[row, "Løs($1 = 0)"], "x = 2"),
        (&[row, "Løs($1 > 0)"], "x > 2"),
        (&[row, "NLøs($1 = 0)"], "x = 2"),
        (&[row, "Nullpunkt($1)"], "x = 2"),
        (&[row, "Bytt($1; x = -2)"], UNDEFINED),
        (&[row, "Bytt($1; x = 2)"], "0"),
        (&[row, "$1/2", "Løs($2 = 0)"], "x = 2"),
        (&[row, "Forenkle($1)", "Løs($2 = 0)"], "x = 2"),
        (&[row, "Faktoriser($1)", "Løs($2 = 0)"], "x = 2"),
        (&[row, "Utvid($1)", "Løs($2 = 0)"], "x = 2"),
        (&[row, "h(x) := $1", "h(-2)"], UNDEFINED),
        (&[row, "h(x) := $1", "h(4)"], "6"),
        (&["g(x) := Forenkle(Deriver(ln(x)))", "g(-1)"], UNDEFINED),
        (&["Forenkle(Deriver(ln(x)))", "Løs($1 = -1)"], none),
        (&["Deriver(ln(x)) = -1", "Løs($1)"], none),
        (&["u := ln(x)", "Deriver(u)", "Løs($2 = -1)"], none),
        (&["Deriver(log(x))", "Løs($1 = -1)"], none),
        (&["Deriver(ln(x^2 - 1))", "Løs($1 = 0)"], none),
        (&["Deriver(sqrt(x)^2)", "Bytt($1; x = -1)"], UNDEFINED),
        // Uten et tapt krav er svaret det samme som før.
        (&["Deriver(x^3 - 3x)", "Løs($1 = 0)"], "x = -1 ∨ x = 1"),
        (&["Deriver(ln(abs(x)))", "Løs($1 = -1)"], "x = -1"),
        (&["Deriver(x^2)", "Løs($1 = 0)"], "x = 0"),
        (&["Deriver(5)", "$1 + 1"], "1"),
    ]);
}

/// #281: et integral og en grense er bare definert der uttrykket i dem er det.
#[test]
fn an_integral_and_a_limit_keep_the_domain() {
    let integral = "Integral(sqrt(x)^2)";
    let limit = "Grense((ln(x + h) - ln(x))/h; h, 0)";
    let none = "{}";
    check(&[
        (&[integral], "x^2/2"),
        (&["Løs(Integral(sqrt(x)^2) = 1/2)"], "x = 1"),
        (&[integral, "Løs($1 = 1/2)"], "x = 1"),
        (&["F(x) := Integral(sqrt(x)^2)", "F(-1)"], UNDEFINED),
        (&["F(x) := Integral(sqrt(x)^2)", "F(0)"], "0"),
        (&["F(x) := Integral(sqrt(x)^2)", "Løs(F(x) = 1/2)"], "x = 1"),
        (&["Integral(sqrt(x)^2; x, 0, a)", "Løs($1 = 2)"], "a = 2"),
        (&["Integral(x*sqrt(a)^2; x, 0, 2)", "Løs($1 = -2)"], none),
        (&[limit], "1/x"),
        (&[limit, "Løs($1 = -1)"], none),
        (&[limit, "Løs($1 = 2)"], "x = 1/2"),
        (&["Løs(Grense((ln(x + h) - ln(x))/h; h, 0) = -1)"], none),
        (&["g(a) := Grense(sqrt(a)^2*x; x, 1)", "g(-1)"], UNDEFINED),
        // Randen og en pol gir ikke et krav som integralet ikke har.
        (&["Løs(Integral(1/sqrt(x)) = 0)"], "x = 0"),
        (&["Løs(Integral(ln(x); x, 1, a) = 1)"], "a = 0 ∨ a = e"),
        (&["Integral(1/x)", "Løs($1 = 0)"], "x = -1 ∨ x = 1"),
        (&["Integral(x; x, 0, a)", "Løs($1 = 2)"], "a = -2 ∨ a = 2"),
        // Uttrykket er ikke definert i grensepunktet, men grensen er det.
        (&["Grense((x^2 - a^2)/(x - a); x, a)", "Løs($1 = 0)"], "a = 0"),
    ]);
}

#[test]
fn rows_under_an_unnamed_derivative_follow_when_it_is_edited_or_deleted() {
    let mut s = ten_digits();
    put(&mut s, "Deriver(ln(x))");
    put(&mut s, "Løs($1 = -1)");
    put(&mut s, "Bytt($1; x = -1)");
    let second = |s: &Session| answer(&s.cas_rows()[1]);
    assert_eq!(second(&s), "{}");
    for (row, solved) in
        [("Deriver(x^2)", "x = -1/2"), ("Integral(sqrt(x)^2)", "{}"), ("Deriver(0)", "{}")]
    {
        put_at(&mut s, 1, row);
        assert_eq!(second(&s), solved, "{row}");
    }
    put_at(&mut s, 1, "Deriver(ln(x))");
    assert_eq!(code(&s.cas_rows()[2]), Some("cas.undefinedAt"));
    s.cas_delete(1);
    assert!(s.cas_rows().iter().all(|row| row.error.is_some()));
}

/// #282: kravene er de samme når kommandoen står rett inn, bak `$n`, bak et navn og i en kjede.
#[test]
fn every_command_carries_the_domain_the_same_way() {
    // (kommandoen, variabelen, nivået, det `Løs` gir der, en verdi utenfor)
    let commands = [
        ("Deriver(ln(x))", "x", "-1", "{}", "-1"),
        ("Integral(sqrt(x)^2)", "x", "1/2", "x = 1", "-1"),
        ("Integral(sqrt(x)^2; x, 0, a)", "a", "2", "a = 2", "-2"),
        ("Integral(sqrt(x)^2; x, 0, x)", "x", "2", "x = 2", "-2"),
        ("Grense(sqrt(a)^2*x; x, 1)", "a", "-1", "{}", "-1"),
        ("Sum(sqrt(a)^2*k; k, 1, 3)", "a", "-6", "{}", "-1"),
        ("Sum(a^2/a*k; k, 1, 3)", "a", "0", "{}", "0"),
        ("Produkt(sqrt(a)^2*k; k, 1, 2)", "a", "2", "a = 1", "-1"),
        ("Bytt(sqrt(x)^4; x = -x)", "x", "4", "x = -2", "1"),
        ("Bytt(sqrt(x)^2; x = a)", "a", "-1", "{}", "-1"),
        ("Forenkle(x^2/x)", "x", "0", "{}", "0"),
        ("Faktoriser(sqrt(x)^2)", "x", "-1", "{}", "-1"),
        ("Utvid(sqrt(x)^2)", "x", "-1", "{}", "-1"),
        ("Venstreside(x^2/x = 3)", "x", "0", "{}", "0"),
    ];
    let mut wrong = Vec::new();
    // En rad med en ulikhet etter svaret sier selv at den ikke gjelder der.
    let refused = [UNDEFINED, "ERR cas.formulaNotValid"];
    for (command, var, level, solved, outside) in commands {
        let name = format!("g({var}) := {command}");
        let at = format!("g({outside})");
        let direct = format!("Løs({command} = {level}; {var})");
        let below = format!("Løs($1 = {level}; {var})");
        let named = format!("Løs(g({var}) = {level}; {var})");
        let put_in = format!("Bytt($1; {var} = {outside})");
        for (rows, expected) in [
            (vec![direct.as_str()], solved),
            (vec![command, below.as_str()], solved),
            (vec![command, "Forenkle($1)", &below.replace("$1", "$2")], solved),
            (vec![name.as_str(), named.as_str()], solved),
            (vec![command, put_in.as_str()], UNDEFINED),
            (vec![name.as_str(), at.as_str()], UNDEFINED),
        ] {
            let got = run_rows(&rows);
            let right =
                if expected == UNDEFINED { refused.contains(&&*got) } else { got == expected };
            if !right {
                wrong.push(format!("{rows:?}: ventet {expected}, fikk {got}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_chain_of_commands_keeps_the_domain() {
    let whole = "Integral(sqrt(x)^2; x, 0, a)";
    let conditioned = "Integral(3*e^(ln(x + 2)); x, 0, x)";
    check(&[
        // To grenser på hver sin side.
        (
            &[
                "Produkt((ln(3-x)-ln(3-x)+sqrt(2x+1)^2)*k; k, 1, 2)",
                "Integral($1; x, 1, x)",
                "Løs($2 = 0; x)",
            ],
            "x = 1",
        ),
        (&[whole, "Deriver($1; a)"], "a"),
        (&[whole, "Deriver($1; a)", "Løs($2 = -2)"], "{}"),
        (&[whole, "Deriver($1; a)", "Løs($2 = 2)"], "a = 2"),
        (&["Integral(sqrt(x)^2; x, 0, x)", "Deriver($1)", "Løs($2 = -2)"], "{}"),
        (&[conditioned, "Deriver($1)"], "3*x + 6"),
        (&[conditioned, "Deriver($1)", "Løs($2 = -3)"], "{}"),
        (&["Sum(sqrt(a)^2*k; k, 1, 3)", "Deriver($1^2; a)", "Løs($2 = -72)"], "{}"),
        // Svaret er det samme før og etter byttet, men kravet er flyttet.
        (&["Integral(2*sqrt(2*x)^2; x, 1, x)", "Bytt($1; x = -x)", "Løs($2 = 0; x)"], "x = -1"),
        (&["Bytt(Bytt(Forenkle(sqrt(x)^4); x = -x); x = -x)", "Løs($1 = 4)"], "x = 2"),
        (&["Løs(Forenkle(x^2/x) + x = 0)"], "{}"),
        // Det en rekke ikke bruker, stiller ingen krav.
        (&["Sum(a^2*k; k, 1, 3)", "Løs($1 = 0)"], "a = 0"),
        (&["Sum(k/(k + 1); k, 1, 2)", "$1 + 1"], "13/6"),
    ]);
}

#[test]
fn rows_under_a_sum_follow_when_it_is_edited_or_deleted() {
    let mut s = ten_digits();
    put(&mut s, "Sum(sqrt(a)^2*k; k, 1, 3)");
    put(&mut s, "Løs($1 = -6)");
    let second = |s: &Session| answer(&s.cas_rows()[1]);
    assert_eq!(second(&s), "{}");
    put_at(&mut s, 1, "Sum(a*k; k, 1, 3)");
    assert_eq!(second(&s), "a = -1");
    put_at(&mut s, 1, "Sum(sqrt(a)^2*k; k, 1, 0)");
    assert_eq!(second(&s), "{}");
    put_at(&mut s, 1, "Sum(sqrt(a)^2*k; k, 1, 3)");
    assert_eq!(second(&s), "{}");
    s.cas_delete(1);
    assert!(s.cas_rows()[0].error.is_some());
}
