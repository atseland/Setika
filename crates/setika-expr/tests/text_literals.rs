//! Tekst i anførselstegn (E153) og intervallet i en definisjonsmengde skrevet med `∈` (E143).

use setika_expr::{Expr, parse, to_text};

/// Bare `\"` og `\\` er unntakstegn; LaTeX i en tekst beholder skråstrekene.
#[test]
fn a_backslash_in_text_is_kept() {
    let text = |input: &str| match parse(input) {
        Ok(Expr::Call { args, .. }) => match &args[0] {
            Expr::Text(t) => t.clone(),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    };
    assert_eq!(text(r#"LaTeX("\frac{1}{2}", (0, 0))"#), r"\frac{1}{2}");
    assert_eq!(text(r#"LaTeX("\\frac{1}{2}", (0, 0))"#), r"\frac{1}{2}");
    assert_eq!(text(r#"Tekst("a\"b", (0, 0))"#), r#"a"b"#);
    assert_eq!(text(r#"Tekst("a\\", (0, 0))"#), r"a\");
    for input in [
        r#"LaTeX("\frac{1}{2}", (0, 0))"#,
        r#"Tekst("a\"b\\c\\", (0, 0))"#,
        r#"Tekst("\\\"", (0, 0))"#,
    ] {
        let parsed = parse(input).unwrap();
        assert_eq!(parse(&to_text(&parsed)).unwrap(), parsed, "{input}");
    }
    assert_eq!(
        to_text(&parse(r#"LaTeX("\frac{1}{2}", (0, 0))"#).unwrap()),
        r#"LaTeX("\frac{1}{2}", (0, 0))"#
    );
}

/// Meldingen for `x ∈ [0, 3]` bruker elevens tall og bokstav, ikke faste tall.
#[test]
fn an_interval_with_elem_is_written_as_an_inequality() {
    for (input, example) in [
        ("f(x) := x^2, x ∈ [0, 3]", "0 <= x <= 3"),
        ("f(t) := t^2, t ∈ ⟨-1, 2*pi]", "-1 < t <= 2*pi"),
        ("f(x) := x^2, x ∈ ]0, 3[", "0 < x < 3"),
        ("f(x) := x^2, x ∈ [0, 3⟩", "0 <= x < 3"),
    ] {
        let error = parse(input).expect_err(input);
        assert_eq!(error.message.code, "parse.inequalityExample", "{input}");
        assert_eq!(error.message.text_param("example"), Some(example), "{input}");
    }
    assert_eq!(parse("f(x) := x^2, x ∈ R").expect_err("R").message.code, "parse.inequality");
}
