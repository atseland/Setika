//! `$n` og navnene raden selv binder (#276): referansen beholder verdien uansett hva parametere,
//! løpende variabler og ukjente heter, i svaret og i grafen.

use crate::common::{answer, inputs, put, put_at, session_on, ten_digits};
use setika_api::{CasRowDto, ResultSign, Session, Sliders, SurfaceKind};

/// Objektteksten til `name`, eller `-` når raden ikke er tegnet.
fn drawn(s: &Session, name: &str) -> String {
    s.objects()
        .into_iter()
        .find(|o| o.name.as_deref() == Some(name))
        .map_or_else(|| "-".to_owned(), |o| o.text)
}

#[test]
fn a_reference_to_a_segment_is_never_a_parameter_or_an_unknown() {
    for (text, expected) in [
        ("$1*2", "10"),
        ("Sum($1*a; a, 1, 3)", "30"),
        ("Integral($1*a; a, 0, 1)", "5/2"),
        ("Integral($1)", "5*x"),
        ("Derivert($1*a; a)", "5"),
        ("Derivert($1^2)", "0"),
        ("Løs($1*a = 10; a)", "a = 2"),
        ("Løs($1*a = 10)", "a = 2"),
        ("Løs($1 = 10)", "{}"),
        ("Løs($1*a > 10)", "a > 2"),
        ("Bytt($1*a; a, 2)", "10"),
        ("Grense($1*a; a, 2)", "10"),
        ("Nullpunkt($1*a - 5)", "a = 1"),
        ("Følge($1*a, a, 1, 3)", "{5, 10, 15}"),
        ("Sum($1; k, 1, 3)", "15"),
        ("f(a) := $1*a", "f(a) = 5*a"),
        ("h(x, a) := $1*x + a", "h(x, a) = 5*x + a"),
        ("f(a) := Sum($1*b; b, 1, a)", "f(a) = 5*a*(a + 1)/2"),
        // Kommandoen får fortsatt figuren.
        ("Midtpunkt($1)", "A = (3/2, 2)"),
        ("Sirkel((0, 0), $1)", "c: x^2 + y^2 = 25"),
    ] {
        for named in [false, true] {
            // Linjestykket får navnet a av seg selv, eller av eleven.
            let mut s = ten_digits();
            put(
                &mut s,
                if named { "a := Linjestykke((0,0),(3,4))" } else { "Linjestykke((0,0),(3,4))" },
            );
            assert_eq!(answer(&put(&mut s, text)), expected, "{text} {named}");
        }
    }
}

#[test]
fn an_approximate_length_and_an_equation_keep_what_they_are() {
    let mut s = ten_digits();
    put(&mut s, "Linjestykke((0,0),(1.1,1.3))");
    put(&mut s, "f(a) := $1*a");
    let row = put(&mut s, "f(2)");
    let approximate = |r: &CasRowDto| r.result.iter().all(|l| l.sign == ResultSign::Approx);
    assert!(approximate(&row), "{row:?}");
    assert!(approximate(&put(&mut s, "$1 == 1.703")));
    let mut s = ten_digits();
    put(&mut s, "Linje((0,0),(1,2))");
    assert_eq!(answer(&put(&mut s, "Løs($1; x)")), "x = y/2");
    assert_eq!(answer(&put(&mut s, "Bytt($1; l, 2)")), "y = 2*x");
}

#[test]
fn the_graph_follows_the_length_when_the_row_uses_its_name() {
    for (text, name, expected) in [
        ("f(a) := $1*a", "f", "f(x) = a*x"),
        ("f(a) := $1*a, 0 < a < $1", "f", "f(x) = a*x, 0 < x < a"),
        ("r(a) := [$1*a, a]", "r", "r(t) = [a*t, t]"),
        ("h(x) := Sum($1*a*x; a, 1, 3)", "h", "h(x) = Sum(a*n*x; n, 1, 3)"),
        ("v(x) := Integral($1*a*x; a, 0, 1)", "v", "v(x) = Integral(a*n*x; n, 0, 1)"),
        ("Kurve($1*a, a, a, 0, $1)", "kurve1", "kurve1 := Kurve(a*n, n, n, 0, a)"),
        ("g(x) := $1*x", "g", "g(x) = a*x"),
    ] {
        let mut s = ten_digits();
        put(&mut s, "Linjestykke((0,0),(3,4))");
        put(&mut s, text);
        assert_eq!(drawn(&s, name), expected, "{text}");
        assert_eq!(inputs(&s)[1], text);
    }
}

/// #279: navnene raden binder i stedet for `a` og `b`, er ulike hverandre og alt som er i bruk, også
/// når summene er nestet, i grensene og til venstre i `Bytt`. Fasiten er raden skrevet med tall.
#[test]
fn every_name_the_graph_binds_is_its_own() {
    const NAMES: &[&str] = &["n := 7", "m := 2", "k := 3", "g(x) := n*x"];
    for (text, value) in [
        ("Sum(Sum($1*$2*a*b*x; b, 1, 2); a, 1, 3)", "180"),
        ("Sum(Sum($1*$2*a*b*x; a, 1, 2); b, 1, 3)", "180"),
        ("Sum(Integral($1*$2*a*b*x; b, 0, 1); a, 1, 3)", "30"),
        ("Sum(Produkt($1*b + $2*a + x; b, 1, 2); a, 1, 2)", "254"),
        ("Sum($1*a*x; a, 1, Sum($1*a; a, 1, 2))", "600"),
        ("Sum(Sum($1*a*x; a, 1, 2)*a; a, 1, 3)", "90"),
        ("Sum($1*a*x; a, 1, 2) + Sum($2*b*x; b, 1, 3)", "27"),
        ("Bytt($1*a*x + $2*b; a = 2, b = 3)", "16"),
        ("Bytt(Sum($1*a*b*x; a, 1, b); b = 3)", "90"),
    ] {
        for names in [&[][..], NAMES] {
            let mut s = ten_digits();
            put(&mut s, "Linjestykke((0,0),(3,4))");
            put(&mut s, "Linjestykke((0,0),(0,2))");
            names.iter().for_each(|n| drop(put(&mut s, n)));
            put(&mut s, &format!("f(x) := {text}"));
            let what = format!("{text} {names:?}: {}", drawn(&s, "f"));
            assert_eq!(answer(&put(&mut s, "f(1)")), value, "{what}");
            assert_eq!(
                answer(&put(&mut s, "Skjæring(f, x = 1)")),
                format!("A = (1, {value})"),
                "{what}"
            );
            // Grafen følger fortsatt lengdene.
            put_at(&mut s, 1, "Linjestykke((0,0),(0,0))");
            let zero = answer(&s.cas_rows()[names.len() + 3]);
            let seen = answer(&s.cas_rows()[names.len() + 4]);
            assert_eq!(seen, format!("A = (1, {zero})"), "{what}");
        }
    }
}

#[test]
fn the_value_follows_edits_undo_and_a_length_of_zero() {
    let mut s = ten_digits();
    for text in
        ["A := (3,4)", "Linjestykke((0,0),A)", "f(a) := $2*a", "f(2)", "Skjæring(f, y = 10)"]
    {
        put(&mut s, text);
    }
    let seen = |s: &Session| {
        let rows = s.cas_rows();
        (answer(&rows[3]), answer(&rows[4]))
    };
    let first = ("10".to_owned(), "B = (2, 10)".to_owned());
    assert_eq!(seen(&s), first);
    let a = crate::common::id(&s, "A");
    assert!(s.move_point(a, 6.0, 8.0, 0.01, Some(1)));
    assert_eq!(seen(&s), ("20".to_owned(), "B = (1, 10)".to_owned()));
    s.undo();
    assert_eq!(seen(&s), first);
    s.redo();
    put_at(&mut s, 1, "A := (0,0)");
    assert_eq!(answer(&s.cas_rows()[3]), "0");
    s.undo();
    s.undo();
    let mut opened = Session::new();
    opened.load_document(&s.to_document().unwrap()).unwrap();
    assert_eq!(seen(&opened), first);
}

#[test]
fn a_length_in_space_and_one_with_a_slider_are_not_captured() {
    let mut s = session_on(SurfaceKind::Space);
    put(&mut s, "Linjestykke((0,0,0),(1,2,2))");
    put(&mut s, "f(a) := $1*a");
    assert_eq!(answer(&put(&mut s, "f(2)")), "6");
    let mut s = ten_digits();
    put(&mut s, "Linjestykke((0,0),(k,4))");
    s.cas_show_with(1, true, Sliders::Create);
    put(&mut s, "f(k) := $1*k");
    assert_eq!(answer(&put(&mut s, "f(2)")), "2*sqrt(17)");
    assert_eq!(answer(&put(&mut s, "k*$1")), "sqrt(17)*k");
}

/// Det samme gjelder et tall i raden over (`b := 5`): grafen satte 5 inn for løpevariabelen, og
/// raden ble ikke tegnet eller fikk en feil.
#[test]
fn a_number_above_is_not_the_running_variable_of_the_graph() {
    for (text, name, expected) in [
        ("h(x) := Sum(b*x; b, 1, 3)", "h", "h(x) = Sum(b*x; b, 1, 3)"),
        ("h(x) := Sum(b*x; b, 1, b)", "h", "h(x) = Sum(b*x; b, 1, 5)"),
        ("v(x) := Integral(b*x; b, 0, 1)", "v", "v(x) = Integral(b*x; b, 0, 1)"),
        ("q(x) := Derivert(b*x^2; b)", "q", "q(x) = Derivert(b*x^2; b)"),
        ("Kurve(2b, b^2, b, 0, b)", "kurve1", "kurve1 := Kurve(2*b, b^2, b, 0, 5)"),
        ("h(x) := b*x", "h", "h(x) = 5*x"),
    ] {
        let mut s = ten_digits();
        put(&mut s, "b := 5");
        let row = put(&mut s, text);
        assert!(row.error.is_none(), "{text}: {:?}", row.error);
        assert_eq!(drawn(&s, name), expected, "{text}");
    }
    let mut s = ten_digits();
    put(&mut s, "b := 5");
    assert_eq!(
        answer(&put(&mut s, "Kurve(2b, b^2, b, 0, 1)")),
        "kurve1 = Kurve(2*b, b^2, b, 0, 1)"
    );
}
