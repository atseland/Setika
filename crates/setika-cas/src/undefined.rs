//! Tall uten reell verdi: delen av et uttrykk som er regnet ut for et tall utenfor
//! definisjonsmengden, lest slik uttrykket er skrevet, før forenklingen kan fjerne den.
//! `sqrt(-4)^2` er ikke -4, og `1/(1/0)` er ikke 0.

use setika_expr::{BinaryOp, Constant, EmptyEnv, Expr, UnaryOp, eval_f64};

use crate::constraint;

/// Den innerste delen av `expr` uten ukjente som ikke har en reell verdi: `sqrt(-4)`, `ln(-1)`,
/// `asin(2)`, `(-4)^(1/2)`, `5/0`. Kommandoer har ingen tallverdi og tas ikke med, heller ikke
/// uttrykk der et ledd alt er uendelig (`∞ - ∞` er en grense, ikke et kall). I `Hvis` leses bare
/// det som regnes ut ([`computed_parts`]).
pub fn undefined_part(expr: &Expr) -> Option<Expr> {
    computed_parts(expr).into_iter().find_map(undefined_part).or_else(|| undefined_here(expr))
}

/// Som [`undefined_part`], men bare for det ytterste i `expr`: delene er alt kontrollert.
pub fn undefined_here(expr: &Expr) -> Option<Expr> {
    let applies = match expr {
        Expr::Call { name, .. } => !is_if(name),
        Expr::Binary { op: BinaryOp::Pow | BinaryOp::Div, .. } => true,
        _ => false,
    };
    if !applies {
        return None;
    }
    // `sqrt({-1, t})` regnes ledd for ledd, så `t` hindrer ikke kontrollen av `-1`.
    if expr.children().into_iter().any(contains_list) {
        return match spread(expr) {
            Expr::List(items) => items.iter().find_map(undefined_part),
            _ => None,
        };
    }
    if !expr.free_symbols().is_empty() {
        return None;
    }
    (constraint::breaks_own_condition(expr) || no_number(expr)).then(|| expr.clone())
}

/// Gjelder et brudd på kravene i `expr` med `values` satt inn? Et uttrykk med `i` regnes med
/// komplekse tall, og der har `sqrt(-4)` en verdi, men `5/0` har ingen.
pub(crate) fn applies(expr: &Expr, values: &[(String, Expr)]) -> bool {
    fn has_i(e: &Expr) -> bool {
        matches!(e, Expr::Constant(Constant::I)) || e.children().into_iter().any(has_i)
    }
    fn put_in(e: &Expr, values: &[(String, Expr)]) -> Expr {
        match e {
            Expr::Symbol(s) => {
                values.iter().find(|(name, _)| name == s).map_or(e, |(_, value)| value).clone()
            }
            _ => e.map_children(|c| put_in(c, values)),
        }
    }
    let complex = has_i(expr) || values.iter().any(|(_, v)| has_i(v));
    !complex || undefined_in_complex(&put_in(expr, values))
}

/// Er en del av `expr` udefinert også med komplekse tall: `5/0`, `ln(0)` og `0^(-1)`, men ikke
/// `sqrt(-4)`?
fn undefined_in_complex(expr: &Expr) -> bool {
    let zero = |e: &Expr| {
        crate::simplify(e)
            .is_ok_and(|e| matches!(&e, Expr::Number(_)) && eval_f64(&e, &EmptyEnv) == Ok(0.0))
    };
    let at_zero = match expr {
        Expr::Binary { op: BinaryOp::Div, .. } => true,
        Expr::Binary { op: BinaryOp::Pow, .. } | Expr::Call { .. } => {
            expr.children().into_iter().any(zero)
        }
        _ => false,
    };
    at_zero && constraint::breaks_own_condition(expr)
        || computed_parts(expr).into_iter().any(undefined_in_complex)
}

/// Delene av `expr` som regnes ut. I `Hvis` bare vilkårene som avgjøres og grenen som velges; er
/// et vilkår ukjent, leses ingen gren (`Hvis(1 > 0, 2, sqrt(-1))` er 2).
pub fn computed_parts(expr: &Expr) -> Vec<&Expr> {
    match expr {
        Expr::Call { name, args } if is_if(name) => {
            chosen_arguments(args).into_iter().map(|i| &args[i]).collect()
        }
        _ => expr.children(),
    }
}

/// Plassene til argumentene i `Hvis` som regnes ut.
pub fn chosen_arguments(args: &[Expr]) -> Vec<usize> {
    let mut out = Vec::new();
    let tests = args.len() / 2;
    for i in 0..tests {
        out.push(2 * i);
        // Avgjort eksakt, som motoren gjør (`sin(π) > 0` er usann).
        match crate::decide(&args[2 * i]) {
            Some(true) => {
                out.push(2 * i + 1);
                return out;
            }
            Some(false) => {}
            None => return out,
        }
    }
    out.extend(2 * tests..args.len());
    out
}

fn is_if(name: &str) -> bool {
    name == "If"
}

/// Har kallet eller potensen ingen verdi med flyttall, selv om argumentene er endelige tall?
fn no_number(expr: &Expr) -> bool {
    if matches!(expr, Expr::Binary { op: BinaryOp::Div, .. }) {
        return false;
    }
    let finite =
        expr.children().into_iter().all(|c| eval_f64(c, &EmptyEnv).is_ok_and(f64::is_finite));
    let nan = |e: &Expr| eval_f64(e, &EmptyEnv).is_ok_and(f64::is_nan);
    // Heltallsfunksjonene har ingen verdi med flyttall over 2^53, men motoren regner dem eksakt
    // (`gcd(10^18, 6)`).
    let counted = || {
        matches!(expr, Expr::Call { name, .. } if setika_expr::combinatorics::is_whole(name))
            && crate::simplify(expr).is_ok_and(|e| rational(&e))
    };
    finite && nan(expr) && nan(&exact_arguments(expr)) && !counted()
}

/// Uttrykket med argumentene regnet eksakt, så en avrundingsrest ikke gir et brudd: `-sin(π)` er
/// `-1.2·10⁻¹⁶` med flyttall, men eksakt 0. Et argument motoren ikke gjør til et rasjonalt tall,
/// settes lik grensen det ligger en avrundingsrest fra. Grensene er `0` (`sqrt`, `ln`, potenser)
/// og `±1` (`asin`, `acos`).
fn exact_arguments(expr: &Expr) -> Expr {
    expr.map_children(|c| match crate::simplify(c) {
        Ok(exact) if rational(&exact) => exact,
        _ => match eval_f64(c, &EmptyEnv) {
            Ok(v) if v.round().abs() <= 1.0 && (v - v.round()).abs() <= 1e-12 => {
                Expr::int(v.round() as i64)
            }
            _ => c.clone(),
        },
    })
}

/// Et tall regnet med de fire regneartene, uten røtter, konstanter og funksjoner.
fn rational(expr: &Expr) -> bool {
    match expr {
        Expr::Number(_) => true,
        Expr::Unary { op: UnaryOp::Neg, expr } => rational(expr),
        Expr::Binary {
            op: BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div,
            lhs,
            rhs,
        } => rational(lhs) && rational(rhs),
        _ => false,
    }
}

fn contains_list(expr: &Expr) -> bool {
    matches!(expr, Expr::List(_)) || expr.children().into_iter().any(contains_list)
}

/// Regning med en liste som lista av regnestykkene: `{1, 2}/3` blir `{1/3, 2/3}`. En matrise (en
/// liste av lister), og funksjoner som leser hele lista, står.
fn spread(expr: &Expr) -> Expr {
    let elementwise = match expr {
        Expr::Unary { .. } => true,
        Expr::Binary {
            op: BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Pow,
            ..
        } => true,
        Expr::Call { name, args } => {
            args.len() == 1
                && !matches!(name.as_str(), "min" | "max")
                && setika_expr::is_builtin_function(name)
        }
        _ => false,
    };
    if !elementwise {
        return expr.clone();
    }
    let put = expr.map_children(spread);
    let lists: Vec<&[Expr]> = put
        .children()
        .into_iter()
        .filter_map(|c| match c {
            Expr::List(items) => Some(items.as_slice()),
            _ => None,
        })
        .collect();
    let Some(length) = lists.first().map(|l| l.len()) else { return put };
    if lists.iter().any(|l| l.len() != length || l.iter().any(contains_list)) {
        return put;
    }
    let item = |i: usize| {
        put.map_children(|c| match c {
            Expr::List(items) => items[i].clone(),
            other => other.clone(),
        })
    };
    Expr::List((0..length).map(item).collect())
}

#[cfg(test)]
mod tests {
    use super::undefined_part;

    fn part(text: &str) -> Option<String> {
        undefined_part(&setika_expr::parse(text).unwrap()).map(|e| setika_expr::to_text(&e))
    }

    #[test]
    fn the_innermost_number_without_a_value_is_found() {
        for (text, want) in [
            ("sqrt(-4)^2", "sqrt(-4)"),
            ("e^(ln(-1))", "ln(-1)"),
            ("1/(1/0)", "1/0"),
            ("0^(-1)*0", "0^-1"),
            ("{1, sqrt(2 - 3)^2}", "sqrt(2 - 3)"),
            ("sqrt({4, -1})^2", "sqrt(-1)"),
            ("1/({1, 2} - 2)", "1/(2 - 2)"),
            ("sqrt({-4, t})^2 + t", "sqrt(-4)"),
        ] {
            assert_eq!(part(text).as_deref(), Some(want), "{text}");
        }
    }

    #[test]
    fn a_number_with_a_value_is_not_undefined() {
        for text in [
            "sqrt(-sin(pi))",
            "sqrt(0.3 - 0.1 - 0.2)",
            "asin(sqrt(2)/2*sqrt(2))",
            "sqrt((sqrt(2) + sqrt(3))^2 - 5 - 2*sqrt(6))",
            "(-8)^(1/3)",
            "0^0",
            "sqrt(x)^2 + x/x",
            "{{0, 1}, {1, 0}}^(-1)",
            "gcd(10^18, 6)",
            "{1, 2, 3}/{{1, 2}, {3, 4}}",
            "{1, 2, 3}/{1, 2}",
        ] {
            assert_eq!(part(text), None, "{text}");
        }
    }
}
