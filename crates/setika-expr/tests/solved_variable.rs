//! KR12: en bokstav `Løs` løser for, foran en parentes ble et kall til en funksjon som ikke finnes
//! når bokstaven ikke er en av faktorbokstavene (`q (1 - q)`), mens `b (1 - b)` var et produkt.
//! Egne uttrykk, ikke oppgavenes.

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
    for (input, wanted) in [
        ("Løs({n q = 6, n q (1 - q) = 4}; n, q)", "q*(1 - q)"),
        ("Løs({n q = 6, n q(1 - q) = 4}; n, q)", "q*(1 - q)"),
        ("Løs(p (p - 2) = 3; p)", "p*(p - 2)"),
        // Som før: en faktorbokstav.
        ("Løs({a b = 6, a b (1 - b) = 4}; a, b)", "b*(1 - b)"),
    ] {
        let got = text(input, &ctx);
        assert!(got.contains(wanted), "{input}\n    ventet del: {wanted}\n    fikk:      {got}");
    }
}

#[test]
fn a_function_outside_the_solved_variables_stays_a_call() {
    let mut ctx = app();
    ctx.define_function("q");
    // Eleven har definert q som funksjon: kallet står, også når q ikke er variabelen.
    assert!(text("Løs(q(t) = 4; t)", &ctx).contains("q(t)"));
    // Utenfor kallet gjelder ikke unntaket.
    assert!(text("{Løs(p = 3; p), r(2)}", &app()).contains("r(2)"));
}
