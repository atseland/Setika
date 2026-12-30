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
