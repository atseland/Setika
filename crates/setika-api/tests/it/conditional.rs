//! Betingede løsninger og de nye CAS-kommandoene gjennom [`Session`].

use setika_api::{CasMode, CasResult, Session};

fn row(s: &mut Session, number: usize, input: &str) -> Result<(String, String), String> {
    match s.cas_eval(number, input, CasMode::Exact) {
        CasResult::Ok { row } => match (row.output, row.error) {
            (Some(o), _) => Ok((o.text, o.latex)),
            (None, error) => Err(error.map(|e| e.message).unwrap_or_default()),
        },
        CasResult::Error { error, .. } => Err(error.message),
    }
}

#[test]
fn rows_show_conditions_and_new_commands() {
    let mut s = Session::new();
    let (text, latex) = row(&mut s, 1, "Løs(v = sqrt(2 g*h); h)").unwrap();
    assert_eq!(text, "{h = v^2/(2*g) når v ≥ 0 og g ≠ 0}");
    assert_eq!(
        latex,
        r"\left\{h = \frac{v^{2}}{2 g} \text{ når } v \geq 0 \text{ og } g \neq 0\right\}"
    );
    // En senere rad får med betingelsene.
    assert_eq!(row(&mut s, 2, "$1").unwrap().0, text);
    let cases = [
        ("Løs(v = sqrt(2 g*h), v > 0; h)", "{h = v^2/(2*g) når g ≠ 0}"),
        ("Sum(k^2; k, 1, n)", "n*(2*n + 1)*(n + 1)/6"),
        ("Sum(k; k, 1, 5000)", "12502500"),
        ("Summer(k; k, 1, 10)", "55"),
        ("Produkt(k; k, 1, 5)", "120"),
        ("factorial(5)", "120"),
        ("Delbrøk(1/(x^2 - 1))", "-1/(2*(x + 1)) + 1/(2*(x - 1))"),
    ];
    for (i, (input, want)) in cases.iter().enumerate() {
        assert_eq!(row(&mut s, 3 + i, input).unwrap().0, *want, "{input}");
    }
    let message = row(&mut s, 3 + cases.len(), "NLøs(e^x = 2x, 0 <= x <= 5; x)").unwrap_err();
    assert!(message.starts_with("Fant ingen løsning i intervallet [0, 5]"), "{message}");
}

/// Et integral med en bokstav som grense gjelder bare fram til polen, også når det brukes videre.
#[test]
fn an_integral_with_a_letter_as_a_limit_stops_at_the_pole() {
    let mut s = Session::new();
    assert_eq!(row(&mut s, 1, "Løs(Integral(1/x; 1, a) = 2)").unwrap().0, "a = e^2");
    assert_eq!(row(&mut s, 2, "Løs(Integral(1/x^2; 1, a) = 2; a)").unwrap().0, "{}");
    let shown = row(&mut s, 3, "F(x) := Integral(1/t^2; t, 1, x)").unwrap().0;
    assert_eq!(shown, "F(x) = (x - 1)/x, x > 0");
    assert_eq!(row(&mut s, 4, "F(2)").unwrap().0, "1/2");
    row(&mut s, 5, "F(-1)").unwrap_err();
}

/// En ulikhet med et integral i kjenner området svaret gjelder på, som likningen gjør.
#[test]
fn an_inequality_with_an_integral_stays_where_the_integral_exists() {
    let mut s = Session::new();
    let cases = [
        ("Løs(Integral(1/x; 1, a) < 2)", "0 < a < e^2"),
        ("Løs(Integral(1/x; -1, a) < 2)", "-e^2 < a < 0"),
        ("Løs(Integral(sqrt(x); 0, a) <= 18)", "0 <= a <= 9"),
        ("Løs(Integral(ln(x); 0, a) <= 0)", "0 <= a <= e"),
    ];
    for (i, (input, want)) in cases.iter().enumerate() {
        assert_eq!(row(&mut s, 1 + i, input).unwrap().0, *want, "{input}");
    }
}
