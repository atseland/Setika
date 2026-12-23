//! #95: `(a − b)²` og `(b − a)²` er like ledd, så kvadratene under rottegnet i en lengde slås
//! sammen: `√((π − 2)² + (2 − π)²)` blir `√2·(π − 2)` (på formen motoren skriver).

use setika_cas::{Mode, eval_command};
use setika_expr::{Expr, parse, to_text};

fn shown(input: &str) -> String {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    to_text(&eval_command(&name, &args, Mode::Exact).unwrap())
}

#[test]
fn opposite_bases_under_an_even_power_are_like_terms() {
    assert_eq!(shown("Forenkle(sqrt((π-2)^2 + (2-π)^2))"), shown("Forenkle(sqrt(2(π-2)^2))"));
    assert_eq!(shown("Forenkle(sqrt((x-1)^2 + (1-x)^2))"), shown("Forenkle(sqrt(2(x-1)^2))"));
    assert_eq!(shown("Forenkle((x-1)^4 - (1-x)^4)"), "0");
    // Odde potenser er ikke like: `(1 − x)³ = −(x − 1)³`.
    assert_eq!(shown("Forenkle((x-1)^3 + (1-x)^3)"), "0");
}
