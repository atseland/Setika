//! S56 F1: loddrette asymptoter der nevneren først blir null etter forenkling (`1/2 + √5/2`), og der
//! nullpunktet bare er funnet numerisk (`x³ − x − 1`). Begge falt ut av svaret uten beskjed.

use setika_cas::{Mode, eval_command};
use setika_expr::{EmptyEnv, Expr, eval_f64, parse, to_text};

fn run(input: &str) -> Result<Expr, String> {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    eval_command(&name, &args, Mode::Exact).map_err(|e| e.message().code.to_string())
}

fn answer(input: &str) -> String {
    run(input).map_or_else(|code| code, |e| to_text(&e))
}

/// De loddrette asymptotene som tall.
fn vertical(f: &str) -> Vec<f64> {
    let found = run(&format!("Asymptote({f})")).unwrap_or_else(|code| panic!("{f}: {code}"));
    let Expr::List(items) = found else { panic!("{f}: ikke en liste") };
    items
        .iter()
        .filter_map(|e| match e {
            Expr::Equation { lhs, rhs } if **lhs == Expr::symbol("x") => {
                Some(eval_f64(rhs, &EmptyEnv).unwrap())
            }
            _ => None,
        })
        .collect()
}

fn check(cases: &[(&str, &[f64])]) {
    for (f, want) in cases {
        let found = vertical(f);
        assert!(
            found.len() == want.len() && found.iter().zip(*want).all(|(a, b)| (a - b).abs() < 1e-9),
            "{f}: {found:?}, ventet {want:?}"
        );
    }
}

/// Den reelle roten av `x³ − x − 1`.
const P: f64 = 1.324_717_957_244_746;

#[test]
fn a_pole_that_is_zero_only_after_simplifying_is_exact() {
    for (input, want) in [
        ("Asymptote(1/(x^2 - x - 1))", "{x = 1/2 - sqrt(5)/2, x = 1/2 + sqrt(5)/2, y = 0}"),
        ("Asymptote((x^2 + 1)/(x^2 - 2x - 2))", "{x = 1 - sqrt(3), x = 1 + sqrt(3), y = 1}"),
        ("Asymptote(ln(x^2 - x - 1))", "{x = 1/2 - sqrt(5)/2, x = 1/2 + sqrt(5)/2}"),
        ("Asymptote(1/(x^2 - x - 1)^2)", "{x = 1/2 - sqrt(5)/2, x = 1/2 + sqrt(5)/2, y = 0}"),
        // Hull er ikke asymptoter.
        ("Asymptote((x^2 - x - 1)/(x^2 - x - 1))", "{y = 1}"),
        ("Asymptote((x^2 - 3x + 2)/(x - 1))", "{y = x - 2}"),
        ("Grense(1/(x^2 - x - 1); x, 1/2 + sqrt(5)/2)", "cas.noLimit"),
        ("Grense(1/(x^2 - x - 1)^2; x, 1/2 + sqrt(5)/2)", "∞"),
        ("Grense((x^2 - x - 1)/(x - 1/2 - sqrt(5)/2); x, 1/2 + sqrt(5)/2)", "sqrt(5)"),
    ] {
        assert_eq!(answer(input), want, "{input}");
    }
}

#[test]
fn one_sided_limits_at_such_a_pole() {
    let f = parse("1/(x^2 - x - 1)").unwrap();
    let at = parse("1/2 + sqrt(5)/2").unwrap();
    let side = |above| to_text(&setika_cas::limit_side(&f, "x", &at, Some(above)).unwrap());
    assert_eq!((side(true), side(false)), ("∞".to_owned(), "-∞".to_owned()));
}

#[test]
fn a_pole_found_numerically_is_an_asymptote() {
    check(&[
        ("1/(x^3 - x - 1)", &[P]),
        ("1/(x^3 - x - 1)^2", &[P]),
        ("(x^4 + 1)/(x^3 - 3x + 1)", &[-1.879_385_241_572, 0.347_296_355_334, 1.532_088_886_238]),
        ("1/(x^3 - x - 1) + 1/(x - 1)", &[1.0, P]),
        ("ln(x^3 - x - 1)", &[P]),
        ("1/sqrt(x^3 - x - 1)", &[P]),
        ("1/(e^x - x - 2)", &[-1.841_405_660_437, 1.146_193_220_621]),
        // Store og små koeffisienter: null måles mot størrelsen på leddene.
        ("1/(x^3 - 3x + 2.00000001)", &[-2.000_000_001_111]),
    ]);
}

#[test]
fn a_removable_numeric_point_is_not_an_asymptote() {
    check(&[
        ("(x^3 - x - 1)/(x^3 - x - 1)", &[]),
        ("(x^3 - x - 1)^2/(x^3 - x - 1)", &[]),
        ("(x^3 - x - 1)(x - 2)/((x^3 - x - 1)(x - 3))", &[3.0]),
        ("sin(x^3 - x - 1)/(x^3 - x - 1)", &[]),
        ("sin(2x^3 - 2x - 2)/(x^3 - x - 1)", &[]),
        ("(e^x - x - 2)/(e^x - x - 2)", &[]),
        ("abs(x^3 - x - 1)/(x^3 - x - 1)", &[]),
    ]);
}

/// Kan punktet ikke avgjøres, sier svaret det.
#[test]
fn an_undecided_point_is_an_error() {
    for (input, want) in [
        ("Asymptote(sin(1/(x^3 - x - 1)))", "cas.asymptoteUndecided"),
        ("Asymptote((x - 1.32471795724)/(x^3 - x - 1))", "cas.asymptoteUndecided"),
        // Telleren er null like ved roten, ikke i den: et hull ville vært galt.
        ("Asymptote((x - 1.324717957)/(x^3 - x - 1))", "cas.asymptoteUndecided"),
        ("Asymptote((x - 1.3247179572)/(x^3 - x - 1))", "cas.asymptoteUndecided"),
        ("Asymptote((2x + a)/(x^3 - x - 1))", "cas.asymptoteParameters"),
    ] {
        assert_eq!(answer(input), want, "{input}");
    }
}

/// En asymptote som avhenger av et ukjent tall, falt ut av svaret uten beskjed (`x = a`), eller sto
/// som `y = {Når(-∞, a > 0), …}`.
#[test]
fn an_asymptote_with_an_unknown_number_is_never_left_out() {
    for f in [
        "1/(x - a)",
        "(a x + 1)/(x - b)",
        "1/(x^2 - a)",
        "1/(a x - 1)",
        "1/(x^2 + a^2)",
        "a x + 1/x",
        "ln(x - a)",
    ] {
        assert_eq!(answer(&format!("Asymptote({f})")), "cas.asymptoteParameters", "{f}");
    }
    assert_eq!(answer("Asymptote(a + 1/(x^2 + 1))"), "{y = a}");
}
