//! E20a og E20b: motoren merker svar den ikke kan vise er hele svaret. Røtter og punkter fra
//! søket på et rutenett kan mangle (en rot uten fortegnsskifte, en smal topp), og `Faktoriser`
//! kan gi opp før den har vist at faktorene som står, ikke kan deles videre.

use setika_cas::{Caveat, Mode, caveat, clear_approximation, eval_command};
use setika_expr::{Expr, parse};

/// Forbeholdene ved svaret på `input`, eller koden når kommandoen gir en feil.
fn caveat_of(input: &str) -> Result<Caveat, String> {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    clear_approximation();
    match eval_command(&name, &args, Mode::Exact) {
        Ok(_) => Ok(caveat()),
        Err(e) => Err(e.message().code.to_string()),
    }
}

fn searched(input: &str) -> bool {
    caveat_of(input).unwrap_or_else(|e| panic!("{input}: {e}")).searched
}

fn factor_unproven(input: &str) -> bool {
    caveat_of(input).unwrap_or_else(|e| panic!("{input}: {e}")).factor_unproven
}

#[test]
fn answers_found_by_the_search_are_marked() {
    for input in [
        "Løs(sin(x) = x/10)",
        "Løs(e^x = 3x, 0 <= x <= 5; x)",
        "Nullpunkt(sin(x) - x/10)",
        "Toppunkt(sin(x) + x^2/50)",
        "Ekstremalpunkt(e^x - x^3)",
        "Vendepunkt(e^x - x^4)",
        "Løs(e^x > x^2 + 1)",
        // Et system løst med Newton fra mange startpunkter.
        "Løs({y = sin(x), x^2 + y^2 = 1})",
        // Roten uten fortegnsskifte finnes, men et søk kan aldri vise at det ikke er flere.
        "Løs(e^x - 1 - x = 0)",
        // Søket finner en brøk som vises eksakt; lista er fortsatt fra søket.
        "Løs(acos(x) - 2 asin(x) = π)",
    ] {
        assert!(searched(input), "{input} skal merkes som funnet ved søk");
    }
}

#[test]
fn complete_lists_are_not_marked() {
    for input in [
        // Røttene til et polynom telles (Sturm), også når de er numeriske.
        "Løs(x^5 - x + 1 = 0)",
        "Nullpunkt(x^5 - x + 1)",
        "Løs(x^5 - x + 1 = 0, -5 <= x <= 5; x)",
        "Løs(x^2 = 2)",
        "Nullpunkt(x^3 - 3x)",
        "Ekstremalpunkt(x^3 - 3x)",
        "Ekstremalpunkt(x e^(-x))",
        "Løs(sin(x) = 1/2)",
        "Integral(abs(e^x - 3x); 0, 5)",
        // Logaritmer med skrevet grunntall slås sammen som `ln` og `lg`, så svaret er eksakt.
        "Løs(log(2, x) + log(2, x - 2) = 3)",
        "Løs(log(3, x) + log(3, x + 6) = 3)",
        "Løs(2 log(2, x) = log(2, x + 2))",
    ] {
        assert!(!searched(input), "{input} skal ikke merkes");
    }
}

#[test]
fn a_factorisation_that_gives_up_is_marked() {
    for input in [
        // = (xy + 1)(x²y² − xy + 1), som metodene for flere variabler ikke finner.
        "Faktoriser(x^3 y^3 + 1)",
        "Faktoriser(x^3 + y^3 + z^3 - 3*x*y*z)",
        // Faktoren av grad 18 kan ha faktorer av grad 9, som søket ikke prøver.
        "Faktoriser(x^20 + x + 1)",
        // Potenser over grensen skrives ikke ut, så faktorene i dem prøves ikke (R4).
        "Faktoriser(x^300 - 1)",
        "Faktoriser(x^257 + 1)",
    ] {
        assert!(factor_unproven(input), "{input} skal merkes");
    }
    for input in [
        "Faktoriser(x^4 + 1)",
        "Faktoriser(x^2 + y^2)",
        "Faktoriser(x^6 - 1)",
        "Faktoriser(x^2 - 5x + 6)",
        "Faktoriser(x^10 + x^5 + 1)",
        "Faktoriser(x^3 - y^3)",
        "Faktoriser(x^5 + x + 3)",
        "CFaktoriser(x^4 + 1)",
    ] {
        assert!(!factor_unproven(input), "{input} er vist irredusibel og skal ikke merkes");
    }
}

/// Faktoriseringen andre kommandoer bruker til å vise et svar, merker ikke svaret.
#[test]
fn only_factor_marks_a_factorisation() {
    assert!(!factor_unproven("Forenkle(x^20 + x + 1)"));
    assert!(!factor_unproven("Løs(x^20 + x + 1 = 0)"));
}
