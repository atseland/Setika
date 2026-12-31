//! Visning av tall: avrunding til gjeldende siffer, desimaluttrykk, standardform og
//! `decimalize`. Regner ikke selv; verdi og pålitelighet kommer fra [`crate::numeric`].

use num_rational::BigRational;
use num_traits::Zero;
use setika_expr::msg;
use setika_expr::{BinaryOp, EmptyEnv, Expr, Number, eval_f64};

use crate::angle;
use crate::convert;
use crate::error::{CasError, Result, unsupported};
use crate::node::{Cn, Node};
use crate::numeric::{Value, lost_period, more_precise, reliable, trusted_digits};
use crate::precise;

/// Avrund til `digits` gjeldende siffer.
pub(crate) fn round_significant(v: f64, digits: u8) -> f64 {
    if v == 0.0 {
        return v;
    }
    setika_expr::format::round_significant(v, digits.clamp(1, 17))
}

/// Desimaltall som uttrykk. Heltallige verdier skrives uten desimaler. Tall der avrundingen har
/// gjort om sifre foran desimalpunktet, og tall fra 10^15, skrives på standardform
/// (`1.152921505*10^18`), så nullene ikke ser ut som eksakte sifre (L2-C-2).
pub(crate) fn decimal_expr(v: f64, digits: u8) -> Result<Expr> {
    let unrounded = v;
    let v = round_significant(v, digits) + 0.0;
    if v.is_nan() {
        return Err(CasError::Undefined);
    }
    if v.is_infinite() {
        let inf = Expr::Constant(setika_expr::Constant::Infinity);
        return Ok(if v > 0.0 { inf } else { Expr::negate(inf) });
    }
    let magnitude = v.abs();
    let rounded_away =
        v.to_bits() != unrounded.to_bits() && magnitude >= 10f64.powi(i32::from(digits));
    if magnitude >= 1e15 || rounded_away {
        return standard_form(magnitude, v < 0.0, digits);
    }
    let number = if v.fract() == 0.0 {
        Expr::int(magnitude as i64)
    } else {
        Expr::Number(Number::decimal(magnitude).ok_or(CasError::Undefined)?)
    };
    Ok(if v < 0.0 { Expr::negate(number) } else { number })
}

/// `±mantisse * 10^eksponent` med `digits` gjeldende siffer; `magnitude` er positiv.
pub(crate) fn standard_form(magnitude: f64, negative: bool, digits: u8) -> Result<Expr> {
    let (mantissa, exponent) = setika_expr::format::scientific_parts(magnitude, digits);
    let mantissa = if mantissa.fract() == 0.0 {
        Expr::int(mantissa as i64)
    } else {
        Expr::Number(Number::decimal(mantissa).ok_or(CasError::Undefined)?)
    };
    let mantissa = if negative { Expr::negate(mantissa) } else { mantissa };
    let power = Expr::binary(BinaryOp::Pow, Expr::int(10), Expr::int(i64::from(exponent)));
    Ok(Expr::binary(BinaryOp::Mul, mantissa, power))
}

/// Erstatt alle konstante deluttrykk med desimaltilnærminger.
pub(crate) fn approximate(expr: &Expr, digits: u8) -> Result<Expr> {
    let constant = expr.free_symbols().is_empty();
    if constant
        && matches!(
            expr,
            Expr::Number(_)
                | Expr::Constant(_)
                | Expr::Unary { .. }
                | Expr::Binary { .. }
                | Expr::Call { .. }
        )
        && let Ok(v) = eval_f64(expr, &EmptyEnv)
    {
        // Et desimaltall på standardform med flere sifre foran komma enn `digits`
        // (`3.435973837*10^10`) er alt avrundet: skrevet ut ville nullene se eksakte ut. Det
        // står på standardform, med mantissen avrundet (runde 2: L2-C-3).
        if large_standard_form(expr, digits) && v.is_finite() && v != 0.0 {
            return standard_form(v.abs(), v < 0.0, digits);
        }
        let Ok(node) = convert::from_expr(expr) else { return decimal_expr(v, digits) };
        if node.is_zero() || node.any(&|x| *x == Node::Const(Cn::Inf)) {
            return decimal_expr(v, digits);
        }
        if lost_period(&node) {
            return unsupported(msg!("cas.trigTooLarge"));
        }
        // Utenfor flyttallene (`0.5^2000`, `2^2000`), og under det minste normale av dem, der det
        // nesten ikke er sifre igjen (`e^(-745)`), skrives verdien på standardform når den kan
        // regnes med høy presisjon.
        let beyond = || match precise::evaluate(&node).filter(|r| !r.is_zero()) {
            Some(r) => Ok(crate::scientific::rounded(&r, digits)),
            None => unsupported(msg!("cas.decimalOutOfRange")),
        };
        return match reliable(&node) {
            Value::Good(w) if w != 0.0 && w.abs() < f64::MIN_POSITIVE => beyond(),
            Value::Good(w) if w.is_finite() && w != 0.0 => match more_precise(&node, digits) {
                Some(better) => decimal_expr(better, digits),
                None => decimal_expr(w, trusted_digits(&node, digits)?),
            },
            Value::Good(w) if w.is_nan() => decimal_expr(w, digits),
            Value::Good(w) if w == 0.0 && precise::evaluate(&node).is_some() => {
                decimal_expr(w, digits)
            }
            // 0 i flyttall som ikke kan vises å være 0 (`acos(cos(10^-8))`): sifrene er borte,
            // tallet er ikke for stort (runde 2: L2-C-9).
            Value::Cancelled(_) | Value::Good(0.0) => unsupported(msg!("cas.unreliableDecimal")),
            _ => beyond(),
        };
    }
    if let Some(sum) = joined_constants(expr, digits, |_| true) {
        return approximate(&sum, digits);
    }
    if let Some(sum) = joined_like_terms(expr, digits) {
        return approximate(&sum, digits);
    }
    let go = |e: &Expr| approximate(e, digits);
    if let Some(solution) = angle::periodic_decimal(expr, &go) {
        return solution;
    }
    Ok(match expr {
        // Heltallseksponenter beholdes eksakte: x^2, ikke x^2.0.
        Expr::Binary { op: op @ BinaryOp::Pow, lhs, rhs } if keeps_exponent(rhs) => {
            Expr::binary(*op, go(lhs)?, (**rhs).clone())
        }
        // `e^(x/3)` er `e^(0.333x)`, ikke `2.718^(0.333x)`, som i [`decimalize`].
        Expr::Binary { op: op @ BinaryOp::Pow, lhs, rhs }
            if matches!(**lhs, Expr::Constant(setika_expr::Constant::E)) =>
        {
            Expr::binary(*op, (**lhs).clone(), go(rhs)?)
        }
        // En ukjent alene på venstresiden blir stående.
        Expr::Equation { lhs, rhs } if matches!(**lhs, Expr::Symbol(_)) => {
            Expr::equation((**lhs).clone(), go(rhs)?)
        }
        other => other.try_map_children(go)?,
    })
}

/// Er `expr` et desimaltall ganger en tierpotens med eksponent minst `digits`
/// (`-3.435973837*10^10`)?
pub(crate) fn large_standard_form(expr: &Expr, digits: u8) -> bool {
    let unsigned = |e: &Expr| match e {
        Expr::Unary { op: setika_expr::UnaryOp::Neg, expr } => (**expr).clone(),
        other => other.clone(),
    };
    let Expr::Binary { op: BinaryOp::Mul, lhs, rhs } = unsigned(expr) else { return false };
    let Expr::Binary { op: BinaryOp::Pow, lhs: ten, rhs: exponent } = *rhs else { return false };
    // Bare en desimalmantisse viser at tallet er avrundet: `3*10^12` er et eksakt heltall
    // (rettingsrunde 1).
    matches!(unsigned(&lhs), Expr::Number(Number::Decimal { .. }))
        && matches!(&*ten, Expr::Number(Number::Integer(t)) if t == "10")
        && matches!(&*exponent, Expr::Number(Number::Integer(k))
            if k.parse::<i64>().is_ok_and(|k| k >= i64::from(digits)))
}

/// En sum med ukjente der de konstante leddene er regnet sammen til ett desimaltall, på plassen til
/// det første av dem: `-asin(0.3) + π + 2πk` blir `2.837 + 2πk`. `None` når det er færre enn to
/// konstante ledd, når ingen av dem er `computed`, eller når desimaltallet ikke er sikkert.
fn joined_constants(expr: &Expr, digits: u8, computed: impl Fn(&Expr) -> bool) -> Option<Expr> {
    if !matches!(expr, Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub, .. }) {
        return None;
    }
    let mut terms = angle::signed_terms(expr);
    let constant = |t: &(bool, Expr)| t.1.free_symbols().is_empty();
    if terms.iter().filter(|t| constant(t)).count() < 2
        || !terms.iter().any(|t| constant(t) && computed(&t.1))
        || terms.iter().all(constant)
    {
        return None;
    }
    let first = terms.iter().position(constant)?;
    let value =
        approximate(&angle::signed_sum(terms.iter().filter(|t| constant(t)))?, digits).ok()?;
    // `1 + i` er ikke ett tall: ble leddene stående, er summen like lang, og kalleren kom tilbake
    // hit uten stopp (`x + 1 + i`).
    if matches!(value, Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub, .. }) {
        return None;
    }
    let value = match without_minus(&value) {
        Some(positive) => (true, positive),
        None => (false, value),
    };
    let mut index = 0;
    terms.retain(|t| {
        index += 1;
        index - 1 <= first || !constant(t)
    });
    terms[first] = value;
    angle::signed_sum(&terms)
}

/// En sum der leddene av samme slag er regnet sammen til ett ledd med desimaltall, på plassen til det
/// første av dem: `e^0.7*x + x` blir `3.014*x` og ikke `2.014*x + x`. `None` når ingen ledd er av
/// samme slag, når ingen av tallfaktorene må regnes ut (`0.5*x + π*x` står), når leddene opphever
/// hverandre så langt sifrene rekker, eller når desimaltallet ikke er sikkert.
fn joined_like_terms(expr: &Expr, digits: u8) -> Option<Expr> {
    fn factors(e: &Expr, numbers: &mut Vec<Expr>, rest: &mut Vec<Expr>) {
        match e {
            _ if e.free_symbols().is_empty() => numbers.push(e.clone()),
            Expr::Binary { op: BinaryOp::Mul, lhs, rhs } => {
                factors(lhs, numbers, rest);
                factors(rhs, numbers, rest);
            }
            Expr::Binary { op: BinaryOp::Div, lhs, rhs } if rhs.free_symbols().is_empty() => {
                factors(lhs, numbers, rest);
                numbers.push(Expr::binary(BinaryOp::Div, Expr::int(1), (**rhs).clone()));
            }
            Expr::Unary { op: setika_expr::UnaryOp::Neg, expr } => {
                numbers.push(Expr::int(-1));
                factors(expr, numbers, rest);
            }
            other => rest.push(other.clone()),
        }
    }
    let product =
        |factors: Vec<Expr>| factors.into_iter().reduce(|a, b| Expr::binary(BinaryOp::Mul, a, b));
    if !matches!(expr, Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub, .. }) {
        return None;
    }
    // Leddene med tallet og resten hver for seg; det siste sier om tallet må regnes ut.
    let mut terms: Vec<(bool, Expr, Vec<Expr>, bool)> = Vec::new();
    for (negative, term) in angle::signed_terms(expr) {
        let (mut numbers, mut rest) = (Vec::new(), Vec::new());
        factors(&term, &mut numbers, &mut rest);
        let computed =
            numbers.iter().any(|e| !matches!(e, Expr::Constant(_)) && !is_literal_ratio(e));
        terms.push((negative, product(numbers).unwrap_or(Expr::int(1)), rest, computed));
    }
    let mut out: Vec<(bool, Expr)> = Vec::new();
    let mut joined = false;
    while !terms.is_empty() {
        let rest = terms[0].2.clone();
        let (like, others): (Vec<_>, Vec<_>) = terms.into_iter().partition(|t| t.2 == rest);
        terms = others;
        let numbers: Vec<(bool, Expr)> = like.iter().map(|t| (t.0, t.1.clone())).collect();
        let size = numbers.iter().filter_map(|t| eval_f64(&t.1, &EmptyEnv).ok());
        let size = size.fold(0.0, |most: f64, v| most.max(v.abs()));
        let sum = (!rest.is_empty() && like.len() > 1 && like.iter().any(|t| t.3))
            .then(|| approximate(&angle::signed_sum(&numbers)?, digits).ok())
            .flatten()
            .filter(|v| eval_f64(v, &EmptyEnv).is_ok_and(|v| v.abs() > 1e-9 * size));
        match sum {
            Some(value) => {
                joined = true;
                // Først i summen hører minus til tallet: `-0.914*x + 1`.
                let (negative, value) = match without_minus(&value) {
                    Some(positive) if !out.is_empty() => (true, positive),
                    _ => (false, value),
                };
                let mut all = rest;
                if value != Expr::int(1) {
                    all.insert(0, value);
                }
                out.push((negative, product(all)?));
            }
            None => out.extend(like.into_iter().map(|(negative, number, mut rest, _)| {
                if number != Expr::int(1) || rest.is_empty() {
                    rest.insert(0, number.clone());
                }
                (negative, product(rest).unwrap_or(number))
            })),
        }
    }
    joined.then(|| angle::signed_sum(&out))?
}

/// `5`, `-5` og `1/5`: tallfaktorer som står som de er når ingen andre må regnes ut.
fn is_literal_ratio(e: &Expr) -> bool {
    is_literal_number(e)
        || matches!(e, Expr::Binary { op: BinaryOp::Div, lhs, rhs }
            if is_literal_number(lhs) && is_literal_number(rhs))
}

/// Har uttrykket et desimaltall skrevet som desimaltall?
pub fn has_decimal(expr: &Expr) -> bool {
    matches!(expr, Expr::Number(Number::Decimal { .. }))
        || expr.children().into_iter().any(has_decimal)
}

/// Svaret til en rad med desimaltall (brukerens valg 2026-12-07): alle eksakte tall som ikke er
/// heltall, og konstante deluttrykk som `ln(3)/60`, blir desimaltall. Heltall, heltallseksponenter
/// og røtter (`x^(1/2)`) står som de er, det samme gjør desimaltall som allerede finnes. En
/// brøk `a/n` med konstant nevner blir `0.2*a`, så ingen brøker står igjen mellom desimaltallene.
pub fn decimalize(expr: &Expr, digits: u8) -> Result<Expr> {
    decimalized(expr, digits, true)
}

/// `alone`: uttrykket er hele svaret eller en hel verdi i en liste, et punkt eller en likning.
/// Da regnes også `π` og `e` ut; inni et uttrykk med ukjente (`e^(-0.4t)`) står de som de er.
fn decimalized(expr: &Expr, digits: u8, alone: bool) -> Result<Expr> {
    let go = |e: &Expr| decimalized(e, digits, false);
    let each = |e: &Expr| decimalized(e, digits, alone);
    let constant = expr.free_symbols().is_empty();
    // `π` og `e` alene i en sum med ukjente står som de er (`a + π`); er et annet ledd regnet ut,
    // regnes de sammen med det.
    let kept = |e: &Expr| matches!(e, Expr::Constant(_)) || is_literal_number(e);
    if let Some(solution) = angle::periodic_decimal(expr, &|e| decimalized(e, digits, true)) {
        return solution;
    }
    if let Some(sum) = joined_constants(expr, digits, |e| !kept(e)) {
        return decimalized(&sum, digits, alone);
    }
    if let Some(sum) = joined_like_terms(expr, digits) {
        return decimalized(&sum, digits, alone);
    }
    // `5π/(6a)` er `2.618/a`: tallet under brøkstreken regnes sammen med telleren.
    if !constant
        && let Expr::Binary { op: BinaryOp::Div, lhs, rhs } = expr
        && lhs.free_symbols().is_empty()
        && !is_literal_number(lhs)
        && let Expr::Binary { op: BinaryOp::Mul, lhs: number, rhs: rest } = &**rhs
        && is_literal_number(number)
    {
        let above = Expr::binary(BinaryOp::Div, (**lhs).clone(), (**number).clone());
        return Ok(Expr::binary(BinaryOp::Div, approximate(&above, digits)?, go(rest)?));
    }
    Ok(match expr {
        Expr::Number(Number::Rational { .. }) => approximate(expr, digits)?,
        Expr::Number(_) | Expr::Symbol(_) | Expr::Text(_) => expr.clone(),
        Expr::Constant(_) if !alone => expr.clone(),
        Expr::Constant(_) | Expr::Unary { .. } | Expr::Binary { .. } | Expr::Call { .. }
            if constant && !is_literal_number(expr) =>
        {
            approximate(expr, digits)?
        }
        Expr::Binary { op: BinaryOp::Div, lhs, rhs } if rhs.free_symbols().is_empty() => {
            let inverse = Expr::binary(BinaryOp::Div, Expr::int(1), (**rhs).clone());
            let product = Expr::binary(BinaryOp::Mul, go(lhs)?, approximate(&inverse, digits)?);
            fold_numbers(product, digits)?
        }
        Expr::Binary { op: BinaryOp::Mul, .. } => fold_numbers(expr.try_map_children(go)?, digits)?,
        // Et ledd som ble negativt da tallet ble regnet ut, gir fortegnet til summen:
        // `1 - (-1.022*0.6^x)` blir `1 + 1.022*0.6^x` (#92).
        Expr::Binary { op: op @ (BinaryOp::Add | BinaryOp::Sub), lhs, rhs } => {
            let (lhs, rhs) = (go(lhs)?, go(rhs)?);
            match without_minus(&rhs) {
                Some(positive) => {
                    let flipped = if *op == BinaryOp::Add { BinaryOp::Sub } else { BinaryOp::Add };
                    Expr::binary(flipped, lhs, positive)
                }
                None => Expr::binary(*op, lhs, rhs),
            }
        }
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs } if keeps_exponent(rhs) => {
            Expr::binary(BinaryOp::Pow, go(lhs)?, (**rhs).clone())
        }
        Expr::List(_) | Expr::Tuple(_) | Expr::Equation { .. } | Expr::Relation { .. } => {
            expr.try_map_children(each)?
        }
        other => other.try_map_children(go)?,
    })
}

/// `e` uten minustegnet foran, når det har ett: `-x` og et produkt som begynner med et negativt
/// tall (`-1.022*0.6^x`).
fn without_minus(e: &Expr) -> Option<Expr> {
    match e {
        Expr::Unary { op: setika_expr::UnaryOp::Neg, expr } => Some((**expr).clone()),
        Expr::Binary { op: BinaryOp::Mul, lhs, rhs } => {
            Some(Expr::binary(BinaryOp::Mul, without_minus(lhs)?, (**rhs).clone()))
        }
        _ => None,
    }
}

/// Tallfaktorene i et produkt slås sammen til ett desimaltall foran de andre faktorene: `-2*t*0.2`
/// blir `-0.4*t`, og `x*0.6^x*-0.511` blir `-0.511*x*0.6^x` (#92).
fn fold_numbers(product: Expr, digits: u8) -> Result<Expr> {
    fn factors(e: &Expr, out: &mut Vec<Expr>, minus: &mut bool) {
        match e {
            Expr::Binary { op: BinaryOp::Mul, lhs, rhs } => {
                factors(lhs, out, minus);
                factors(rhs, out, minus);
            }
            // Minustegnet foran en faktor hører til tallet: `-x*0.2` blir `-0.2*x`.
            Expr::Unary { op: setika_expr::UnaryOp::Neg, expr } if !is_literal_number(expr) => {
                *minus = !*minus;
                factors(expr, out, minus);
            }
            other => out.push(other.clone()),
        }
    }
    let mut all = Vec::new();
    let mut minus = false;
    factors(&product, &mut all, &mut minus);
    // Et tall på standardform er to faktorer. Er det flere tall i produktet, regnes tierpotensen med:
    // perioden `2π/0.368982736451` ble `1.7*10^-11*10^12`.
    let powers = all.iter().filter(|e| is_power_of_ten(e)).count();
    let plain = all.iter().filter(|e| is_literal_number(e)).count();
    let whole = powers > 0 && powers + plain > 2 || powers > 1;
    let (mut numbers, rest): (Vec<Expr>, Vec<Expr>) =
        all.into_iter().partition(|e| is_literal_number(e) || whole && is_power_of_ten(e));
    // Uten et tall å flytte minus inn i står produktet som det er: `-k*x`, ikke `-1*k*x`.
    if numbers.is_empty() || rest.is_empty() {
        return Ok(product);
    }
    if minus {
        numbers.insert(0, Expr::int(-1));
    }
    let value = match <[Expr; 1]>::try_from(numbers) {
        Ok([one]) => one,
        Err(numbers) => numbers
            .into_iter()
            .reduce(|a, b| Expr::binary(BinaryOp::Mul, a, b))
            .map_or(Ok(Expr::int(1)), |p| approximate(&p, digits))?,
    };
    // Et tall som ble rundet til 1, står ikke (#267). `1*10^5` er standardform.
    let one = Expr::int(1);
    let negative = value == Expr::negate(one.clone());
    let unit = (negative || value == one) && !rest.iter().any(is_power_of_ten);
    let mut out = if unit { Vec::new() } else { vec![value] };
    out.extend(rest);
    if negative && unit {
        out[0] = Expr::negate(out[0].clone());
    }
    Ok(out.into_iter().reduce(|a, b| Expr::binary(BinaryOp::Mul, a, b)).unwrap_or(product))
}

/// `5`, `-5` og `1/2` er tall som står som de er; resten av konstante uttrykk regnes ut.
fn is_literal_number(expr: &Expr) -> bool {
    match expr {
        Expr::Number(_) => true,
        Expr::Unary { op: setika_expr::UnaryOp::Neg, expr } => is_literal_number(expr),
        _ => false,
    }
}

fn is_power_of_ten(expr: &Expr) -> bool {
    let Expr::Binary { op: BinaryOp::Pow, lhs, rhs } = expr else { return false };
    matches!(&**lhs, Expr::Number(Number::Integer(ten)) if ten == "10")
        && is_literal_number(rhs)
        && keeps_exponent(rhs)
}

/// Heltall og røtter (`1/n`) som eksponent skrives ikke som desimaltall, heller ikke en brøk uten
/// endelig desimalform (`x^(4/3)`, forslag): `x^1.333` er en annen funksjon. Andre brøker
/// (`x^(3/2)`) blir desimaltall.
fn keeps_exponent(rhs: &Expr) -> bool {
    match rhs {
        Expr::Number(Number::Integer(_)) => true,
        Expr::Unary { expr, .. } => keeps_exponent(expr),
        Expr::Binary { op: BinaryOp::Div, lhs, rhs } => match (&**lhs, &**rhs) {
            (Expr::Number(p @ Number::Integer(one)), Expr::Number(q @ Number::Integer(_))) => {
                let endless = |(p, q): (BigRational, BigRational)| {
                    !q.is_zero() && crate::scientific::places(&(p / q)).is_none()
                };
                one == "1" || p.to_rational().zip(q.to_rational()).is_some_and(endless)
            }
            _ => false,
        },
        _ => false,
    }
}
