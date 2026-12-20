//! KR12, G4: en bokstav `Løs` løser for, foran en parentes er ingen funksjon. Den krever `*`
//! (brukerens valg 2026-12-20), som alle andre bokstaver. Egne uttrykk, ikke oppgavenes.

use setika_expr::{ParseContext, parse_with, to_text};

/// Som i appen: mellomrom er ikke gangetegn, bortsett fra unntakene (Q14, Q16).
fn app() -> ParseContext {
    let mut ctx = ParseContext::new();
    ctx.require_product_signs();
    ctx
}

fn text(input: &str, ctx: &ParseContext) -> String {
    to_text(&parse_with(input, ctx).unwrap_or_else(|e| panic!("{input}: {e:?}")))
}

#[test]
fn a_variable_solve_solves_for_is_never_a_function() {
    let ctx = app();
    for input in [
        "Løs({n q = 6, n q (1 - q) = 4}; n, q)",
        "Løs({n q = 6, n q(1 - q) = 4}; n, q)",
        "Løs(p (p - 2) = 3; p)",
        "Løs({a b = 6, a b (1 - b) = 4}; a, b)",
    ] {
        let error = parse_with(input, &ctx).expect_err(input);
        assert_eq!(error.message.code, "parse.notAFunction", "{input}");
    }
    let got = text("Løs({n q = 6, n q*(1 - q) = 4}; n, q)", &ctx);
    assert!(got.contains("q*(1 - q)"), "{got}");
    // Q16 står: én bokstav ganger variabelen trenger ikke gangetegn.
    assert!(text("Løs(a t^2 = 8; t)", &ctx).contains("a*t^2"));
}

#[test]
fn a_function_outside_the_solved_variables_stays_a_call() {
    let mut ctx = app();
    ctx.define_function("q");
    // Eleven har definert q som funksjon: kallet står, også når q ikke er variabelen.
    assert!(text("Løs(q(t) = 4; t)", &ctx).contains("q(t)"));
}
