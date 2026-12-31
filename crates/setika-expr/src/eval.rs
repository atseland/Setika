//! Felles numerisk evaluator (`Expr → f64`).
//!
//! Dette er den ENESTE flyttallsevaluatoren i workspacet. cas, num, geo og api bruker den via
//! [`Env`] for å slå opp variabler og brukerdefinerte funksjoner. Utvid her, ikke dupliser.

use crate::{
    BinaryOp, Constant, Expr, Message, Number, RelOp, UnaryOp, builtins, combinatorics, msg,
};

/// Oppslag av navn under evaluering.
pub trait Env {
    /// Verdien til en variabel/objekt, eller `None` hvis ukjent.
    fn var(&self, name: &str) -> Option<f64>;
    /// Kall av en brukerdefinert funksjon (`f(2)`), eller `None` hvis ukjent.
    /// Innebygde funksjoner håndteres av evaluatoren og når aldri hit.
    fn call(&self, _name: &str, _args: &[f64]) -> Option<f64> {
        None
    }
    /// Kall med UEVALUERTE argumenter, spurt FØR argumentene regnes ut og før innebygde
    /// funksjoner. Brukes for objektfunksjoner som `x(A)`, `Distance(A, B)`, `Area(poly1)`.
    /// Returner `None` for å la evaluatoren fortsette som vanlig.
    fn call_expr(&self, _name: &str, _args: &[Expr]) -> Option<Result<f64, EvalError>> {
        None
    }
    /// Gradmodus: trigonometriske funksjoner tar og gir vinkler i grader, og `30°` er tallet 30.
    /// Miljøer som pakker inn et annet, må sende valget videre.
    fn degrees(&self) -> bool {
        false
    }
    /// Regn slik en celle eller en verditabell viser tallene. Hver mellomregning må ha et endelig
    /// svar: `1/0`, `ln(0)` og `e^1000` er udefinert (NaN), så `2/(1/0)` ikke blir 0. Det som bare
    /// er avrundingsrest, er 0: `0.5 - 0.4 - 0.1` og `sin(pi)`. Grafene regner uten, for der viser
    /// `±∞` og fortegnet på resten hvor asymptoter og nullpunkter ligger.
    fn strict(&self) -> bool {
        false
    }
    /// Verdien til et konstant uttrykk regnet med så mange siffer at den er riktig også der
    /// flyttallene mister sifrene (`(10^15 + sqrt(2)) - 10^15`), med definisjonene av navnene.
    /// `None` når miljøet ikke kan det, eller det ikke er avgjort om verdien er 0.
    fn precise(&self, _expr: &Expr) -> Option<f64> {
        None
    }
}

/// Et svar som er så mye mindre enn tallene det er regnet av, er avrundingsrest. To ulike tall med
/// 15 sifre ligger lenger fra hverandre, så en ekte liten differanse står.
const REMAINDER: f64 = 3.0 * f64::EPSILON;

/// Er `value` bare avrundingsrest etter en sum der det største leddet er `largest`? Grensen er
/// under 1, for en differanse av hele tall har ingen rest.
pub fn is_remainder(value: f64, largest: f64) -> bool {
    value.abs() <= (REMAINDER * largest.abs()).min(0.49)
}

/// Tomt miljø: kun konstanter og innebygde funksjoner.
pub struct EmptyEnv;
impl Env for EmptyEnv {
    fn var(&self, _name: &str) -> Option<f64> {
        None
    }
}

/// Én variabel bundet til en verdi, med fallback til et annet miljø (brukes ved plotting: `x`).
pub struct BindVar<'a> {
    pub name: &'a str,
    pub value: f64,
    pub parent: &'a dyn Env,
}
impl Env for BindVar<'_> {
    fn var(&self, name: &str) -> Option<f64> {
        if name == self.name { Some(self.value) } else { self.parent.var(name) }
    }
    fn call(&self, name: &str, args: &[f64]) -> Option<f64> {
        self.parent.call(name, args)
    }
    fn call_expr(&self, name: &str, args: &[Expr]) -> Option<Result<f64, EvalError>> {
        // Argumenter som nevner den bundne variabelen må regnes ut her (med bindingen).
        if args.iter().any(|a| a.mentions(self.name)) {
            return None;
        }
        self.parent.call_expr(name, args)
    }
    fn degrees(&self) -> bool {
        self.parent.degrees()
    }
    fn strict(&self) -> bool {
        self.parent.strict()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum EvalError {
    UnknownSymbol(String),
    UnknownFunction(String),
    Arity(String),
    NotNumeric,
    /// `×` er vektorproduktet og har ingen tallverdi.
    Cross,
}

impl EvalError {
    pub fn message(&self) -> Message {
        match self {
            EvalError::UnknownSymbol(n) => msg!("unknownName", name = n),
            EvalError::UnknownFunction(n) => msg!("unknownFunction", name = n),
            EvalError::Arity(n) => msg!("arity", name = n),
            EvalError::NotNumeric => msg!("notNumeric"),
            EvalError::Cross => msg!("crossProduct"),
        }
    }
}

impl std::fmt::Display for EvalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}

impl std::error::Error for EvalError {}

/// Tallet et uttrykk eleven har skrevet, står for (en radius, en koordinat, et felt): som [`eval_f64`],
/// men der flyttallene mister sifrene i en differanse (`10^16 + 1 - 10^16`), er det
/// [`Env::precise`] som gir tallet. Grafene regner uten.
pub fn eval_number(expr: &Expr, env: &dyn Env) -> Result<f64, EvalError> {
    fn loses_digits(e: &Expr, env: &dyn Env) -> bool {
        let thin = match e {
            Expr::Binary { op: op @ (BinaryOp::Add | BinaryOp::Sub), lhs, rhs } => {
                match (eval_f64(lhs, env), eval_f64(rhs, env)) {
                    (Ok(a), Ok(b)) => {
                        let sum = if *op == BinaryOp::Add { a + b } else { a - b };
                        sum.abs() <= crate::polynomial::THIN * (a.abs() + b.abs()) && a != 0.0
                    }
                    _ => false,
                }
            }
            _ => false,
        };
        thin || e.children().into_iter().any(|child| loses_digits(child, env))
    }
    let value = eval_f64(expr, env)?;
    if !loses_digits(expr, env) {
        return Ok(value);
    }
    Ok(env.precise(expr).filter(|v| v.is_finite()).unwrap_or(value))
}

/// Regner ut et uttrykk som et reelt tall. Udefinerte verdier (f.eks. `sqrt(-1)`, `1/0`) gir
/// `Ok(NaN)`/`Ok(±inf)` – bare strukturelle feil gir `Err`. Sannhetsverdier er 1.0/0.0, og NaN
/// når det ikke kan avgjøres. Likheter regnes bare ut som vilkår (i `If` og logiske uttrykk).
pub fn eval_f64(expr: &Expr, env: &dyn Env) -> Result<f64, EvalError> {
    let ev = |e: &Expr| eval_f64(e, env);
    Ok(match expr {
        Expr::Number(n) => n.to_f64(),
        Expr::Constant(c) => match c {
            Constant::Pi => std::f64::consts::PI,
            Constant::E => std::f64::consts::E,
            Constant::Infinity => f64::INFINITY,
            Constant::I => return Err(EvalError::NotNumeric),
        },
        Expr::Symbol(s) => env.var(s).ok_or_else(|| EvalError::UnknownSymbol(s.clone()))?,
        Expr::Unary { op: UnaryOp::Not, expr } => not(condition(expr, env)?),
        Expr::Binary { op: BinaryOp::And, lhs, rhs } => {
            and(condition(lhs, env)?, condition(rhs, env)?)
        }
        Expr::Binary { op: BinaryOp::Or, lhs, rhs } => {
            not(and(not(condition(lhs, env)?), not(condition(rhs, env)?)))
        }
        Expr::Unary { op, expr } => {
            let v = ev(expr)?;
            match op {
                UnaryOp::Neg => -v,
                UnaryOp::Not => not(v),
                UnaryOp::Factorial => finite_step(gamma(v + 1.0), &[v], env),
                UnaryOp::Percent => v / 100.0,
                UnaryOp::Degree if env.degrees() => v,
                UnaryOp::Degree => v.to_radians(),
            }
        }
        Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub, .. } if env.strict() => {
            strict_sum(expr, env)?.0
        }
        Expr::Binary { op, lhs, rhs } => {
            let (a, b) = (ev(lhs)?, ev(rhs)?);
            let value = match op {
                BinaryOp::Add => a + b,
                BinaryOp::Sub => a - b,
                BinaryOp::Mul => a * b,
                BinaryOp::Cross => return Err(EvalError::Cross),
                // Eksakte brøker med hundrevis av siffer: hver side flyter over for seg. Heltall over
                // 2^53 er heller ikke nøyaktige hver for seg: `9999999999999999/10^16` ble 1 (#207).
                BinaryOp::Div if a.abs().max(b.abs()) > 9_007_199_254_740_992.0 => {
                    integer_quotient(lhs, rhs).unwrap_or(a / b)
                }
                BinaryOp::Div => a / b,
                // `NaN^0` og `1^NaN` er 1 for flyttall.
                BinaryOp::Pow if (a.is_nan() || b.is_nan()) && env.strict() => f64::NAN,
                BinaryOp::Pow => pow(a, b),
                BinaryOp::And => and(a, b),
                BinaryOp::Or => not(and(not(a), not(b))),
            };
            finite_step(value, &[a, b], env)
        }
        Expr::Relation { op, lhs, rhs } => {
            let (a, b) = (ev(lhs)?, ev(rhs)?);
            if a.is_nan() || b.is_nan() {
                return Ok(f64::NAN);
            }
            if (a - b).abs() <= 8.0 * f64::EPSILON * a.abs().max(b.abs()).max(1.0)
                && !matches!(op, RelOp::Ne)
                && let Some(x) = literal(lhs, 6)
                && let Some(y) = literal(rhs, 6)
            {
                return Ok(bool_f(match op {
                    RelOp::Lt => x < y,
                    RelOp::Le => x <= y,
                    RelOp::Gt => x > y,
                    RelOp::Ge => x >= y,
                    RelOp::Ne => unreachable!(),
                }));
            }
            bool_f(match op {
                RelOp::Lt => a < b,
                RelOp::Le => a <= b,
                RelOp::Gt => a > b,
                RelOp::Ge => a >= b,
                RelOp::Ne => !approximately(a, b),
            })
        }
        Expr::Call { name, args } => return call(name, args, env),
        _ => return Err(EvalError::NotNumeric),
    })
}

/// `value` regnet av `from`. Når utregningen er streng ([`Env::strict`]), er et svar som ikke er
/// endelig, udefinert. Uendelig skrevet av eleven (`1/∞`) er ikke en mellomregning.
fn finite_step(value: f64, from: &[f64], env: &dyn Env) -> f64 {
    if value.is_infinite() && from.iter().all(|v| v.is_finite()) && env.strict() {
        f64::NAN
    } else {
        value
    }
}

/// En sum eller differanse i en streng utregning ([`Env::strict`]), og det største leddet i den.
/// Leddene følges gjennom hele rekken: i `5.3 - 5.1 - 0.2` kommer resten av avrundingen i 5.3.
fn strict_sum(expr: &Expr, env: &dyn Env) -> Result<(f64, f64), EvalError> {
    let Expr::Binary { op: op @ (BinaryOp::Add | BinaryOp::Sub), lhs, rhs } = expr else {
        let value = eval_f64(expr, env)?;
        return Ok((value, value.abs()));
    };
    let ((a, largest_a), (b, largest_b)) = (strict_sum(lhs, env)?, strict_sum(rhs, env)?);
    let value = finite_step(if *op == BinaryOp::Add { a + b } else { a - b }, &[a, b], env);
    let largest = largest_a.max(largest_b);
    Ok(if value.is_finite() && is_remainder(value, largest) {
        (0.0, 0.0)
    } else {
        (value, largest)
    })
}

/// Kvotienten av to skrevne heltall, regnet eksakt. `None` for andre uttrykk.
fn integer_quotient(lhs: &Expr, rhs: &Expr) -> Option<f64> {
    fn integer(e: &Expr) -> Option<(bool, &str)> {
        match e {
            Expr::Number(Number::Integer(s)) => Some(match s.strip_prefix('-') {
                Some(digits) => (true, digits),
                None => (false, s),
            }),
            Expr::Unary { op: UnaryOp::Neg, expr } => integer(expr).map(|(n, s)| (!n, s)),
            _ => None,
        }
    }
    let ((minus_a, a), (minus_b, b)) = (integer(lhs)?, integer(rhs)?);
    let sign = if minus_a != minus_b { "-" } else { "" };
    let fraction = Number::Rational { num: format!("{sign}{a}"), den: b.to_owned() };
    Some(fraction.to_f64()).filter(|v| !v.is_nan())
}

fn bool_f(b: bool) -> f64 {
    if b { 1.0 } else { 0.0 }
}

/// Rett opp avrunding ved et skille i If, ceil eller floor for korte
/// talluttrykk. Et reelt avvik på ett flyttallssteg skal fortsatt telle.
fn literal(e: &Expr, depth: u8) -> Option<num_rational::BigRational> {
    use num_traits::Zero;
    let next = depth.checked_sub(1)?;
    match e {
        Expr::Number(n) => n.to_rational(),
        Expr::Unary { op: UnaryOp::Neg, expr } => Some(-literal(expr, next)?),
        Expr::Binary { op, lhs, rhs } => {
            let (a, b) = (literal(lhs, next)?, literal(rhs, next)?);
            match op {
                BinaryOp::Add => Some(a + b),
                BinaryOp::Sub => Some(a - b),
                BinaryOp::Mul => Some(a * b),
                BinaryOp::Div if !b.is_zero() => Some(a / b),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Likhet med slingringsmonn for avrunding (`0.1 + 0.2 == 0.3`).
#[expect(clippy::float_cmp, reason = "nøyaktig likhet først, så toleranse")]
fn approximately(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() <= 1e-12 * a.abs().max(b.abs())
}

/// Verdien av et vilkår: som [`eval_f64`], men en likhet er her sann eller usann.
fn condition(expr: &Expr, env: &dyn Env) -> Result<f64, EvalError> {
    let Expr::Equation { lhs, rhs } = expr else { return eval_f64(expr, env) };
    let (a, b) = (eval_f64(lhs, env)?, eval_f64(rhs, env)?);
    Ok(if a.is_nan() || b.is_nan() { f64::NAN } else { bool_f(approximately(a, b)) })
}

/// Treverdig logikk, der NaN er «vet ikke».
fn not(v: f64) -> f64 {
    if v.is_nan() { v } else { bool_f(v == 0.0) }
}

/// «Og» er usant så snart én side er usann, selv om den andre er ukjent.
fn and(a: f64, b: f64) -> f64 {
    if a == 0.0 || b == 0.0 {
        0.0
    } else if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        1.0
    }
}

/// `If(b1, v1, b2, v2, …, ellers)`. Bare grenen som velges, regnes ut. Er et vilkår ukjent, er
/// også svaret det.
fn conditional(args: &[Expr], env: &dyn Env) -> Result<f64, EvalError> {
    if args.len() < 2 {
        return Err(EvalError::Arity("If".into()));
    }
    let (pairs, rest) = args.as_chunks::<2>();
    for [test, value] in pairs {
        let truth = condition(test, env)?;
        if truth.is_nan() {
            return Ok(f64::NAN);
        }
        if truth != 0.0 {
            return eval_f64(value, env);
        }
    }
    match rest {
        [otherwise] => eval_f64(otherwise, env),
        _ => Ok(f64::NAN),
    }
}

/// Flest ledd en sum eller et produkt regner ut; lengre gir NaN.
const MAX_TERMS: f64 = 100_000.0;

/// `sum(ledd; k, fra, til)` og `product(…)`, eller summen/produktet av en liste.
fn series(name: &str, args: &[Expr], env: &dyn Env) -> Result<f64, EvalError> {
    let product = name == "product";
    let start = if product { 1.0 } else { 0.0 };
    let combine = |total: f64, term: f64| if product { total * term } else { total + term };
    // `sum(k^2; k, 1, 10)`: valgene etter semikolonet er variabelen og grensene.
    let flat: Vec<Expr>;
    let args = match args {
        [term, options] if options.as_options().is_some_and(|o| o.len() == 3) => {
            let options = options.as_options().unwrap_or_default();
            flat = std::iter::once(term).chain(options).cloned().collect();
            flat.as_slice()
        }
        _ => args,
    };
    let (term, variable, from, to) = match args {
        [Expr::List(items)] => {
            return items.iter().try_fold(start, |t, e| Ok(combine(t, eval_f64(e, env)?)));
        }
        [term, variable, from, to] => (term, variable, from, to),
        _ => return Err(EvalError::Arity(name.into())),
    };
    // `e` og `i` leses som konstanter av parseren, men er her vanlige navn.
    let (variable, term) = match variable {
        Expr::Symbol(s) => (s.as_str(), std::borrow::Cow::Borrowed(term)),
        Expr::Constant(c @ (Constant::E | Constant::I)) => {
            let letter = if *c == Constant::E { "e" } else { "i" };
            (letter, std::borrow::Cow::Owned(replace_constant(term, *c, letter)))
        }
        _ => return Err(EvalError::NotNumeric),
    };
    let (from, to) = (eval_f64(from, env)?, eval_f64(to, env)?);
    let count = to - from + 1.0;
    if !(from.fract() == 0.0 && to.fract() == 0.0 && count <= MAX_TERMS) {
        return Ok(f64::NAN);
    }
    (0..count.max(0.0) as usize).try_fold(start, |total, k| {
        let bound = BindVar { name: variable, value: from + k as f64, parent: env };
        Ok(combine(total, eval_f64(&term, &bound)?))
    })
}

fn replace_constant(expr: &Expr, constant: Constant, name: &str) -> Expr {
    match expr {
        Expr::Constant(c) if *c == constant => Expr::symbol(name),
        other => other.map_children(|e| replace_constant(e, constant, name)),
    }
}

/// Reell potens: negative grunntall med odde rasjonal-nevner (f.eks. `(-8)^(1/3)`) gir reelt svar.
/// Nevnere til og med 99 kjennes igjen; `nroot(x, n)` gjelder alle odde `n`.
#[expect(clippy::float_cmp, reason = "rem_euclid(2.0) er nøyaktig 1 for odde heltall")]
fn pow(a: f64, b: f64) -> f64 {
    if a < 0.0 && b.fract() != 0.0 {
        for den in (3..=99).step_by(2) {
            let den = f64::from(den);
            let num = b * den;
            // Store nevnere treffer tilfeldige tall med et romslig slingringsmonn.
            let slack = if den < 10.0 { 1e-9 } else { 1e-12 * num.abs().max(1.0) };
            if (num - num.round()).abs() < slack {
                let r = (-a).powf(1.0 / den);
                let n = num.round();
                let s = if n.rem_euclid(2.0) == 1.0 { -1.0 } else { 1.0 };
                return s * r.powf(n);
            }
        }
    }
    a.powf(b)
}

fn call(name: &str, args: &[Expr], env: &dyn Env) -> Result<f64, EvalError> {
    if let Some(r) = env.call_expr(name, args) {
        return r;
    }
    match name {
        "If" => return conditional(args, env),
        "sum" | "product" => return series(name, args, env),
        _ => {}
    }
    // Korte argumentlister legges på stakken; grafer regner ut tusenvis av kall.
    let mut few = [0.0; 4];
    let many: Vec<f64>;
    let v: &[f64] = if args.len() <= few.len() {
        for (slot, arg) in few.iter_mut().zip(args) {
            *slot = eval_f64(arg, env)?;
        }
        &few[..args.len()]
    } else {
        many = args.iter().map(|a| eval_f64(a, env)).collect::<Result<_, _>>()?;
        &many
    };
    if matches!(name, "ceil" | "floor")
        && let [x] = v
        && (*x - x.round()).abs() <= 8.0 * f64::EPSILON * x.abs().max(1.0)
        && let Some(n) = literal(&args[0], 6)
    {
        use num_traits::ToPrimitive;
        let rounded = if name == "ceil" { n.ceil() } else { n.floor() };
        if let Some(result) = rounded.to_f64() {
            return Ok(result);
        }
    }
    let value = in_unit(name, v, env)?;
    // Den billige sjekken først: grafer regner ut tusenvis av kall.
    Ok(match v {
        [x] if (is_remainder(value, *x) || is_remainder(1.0 / value, *x)) && env.strict() => {
            near_a_turn(name, value, *x, env)
        }
        _ => finite_step(value, v, env),
    })
}

/// En funksjon av `x` i en streng utregning ([`Env::strict`]), der svaret er forsvinnende lite
/// eller stort. `x` er avrundet, så for en vinkel i radianer er svaret nær et nullpunkt bare
/// avrundingsrest (`sin(pi)`), og nær en asymptote udefinert (`tan(pi/2)`). En vinkel på mange
/// tusen omdreininger er et tall eleven har skrevet, ikke et avrundet multiplum av `pi`.
fn near_a_turn(name: &str, value: f64, x: f64, env: &dyn Env) -> f64 {
    if !builtins::takes_angle(name) || env.degrees() || x.abs() > 1e6 {
        finite_step(value, &[x], env)
    } else if is_remainder(value, x) {
        0.0
    } else {
        f64::NAN
    }
}

/// En funksjon brukt på utregnede argumenter, i vinkelenheten til `env`.
fn in_unit(name: &str, v: &[f64], env: &dyn Env) -> Result<f64, EvalError> {
    if !env.degrees() {
        return in_radians(name, v, env);
    }
    // Vinkelenheten gjelder bare funksjonene som tar eller gir en vinkel.
    if builtins::gives_angle(name) {
        return in_radians(name, v, env).map(f64::to_degrees);
    }
    match v {
        [x] if builtins::takes_angle(name) => match of_degrees(name, *x) {
            Some(result) => Ok(result),
            None => in_radians(name, v, env),
        },
        _ => in_radians(name, v, env),
    }
}

/// En funksjon brukt på utregnede argumenter, med vinkler i radianer.
#[expect(clippy::float_cmp, reason = "rem_euclid(2.0) er nøyaktig 1 for odde heltall")]
fn in_radians(name: &str, v: &[f64], env: &dyn Env) -> Result<f64, EvalError> {
    let one = |f: fn(f64) -> f64| match v {
        [x] => Ok(f(*x)),
        _ => Err(EvalError::Arity(name.into())),
    };
    let two = |f: fn(f64, f64) -> f64| match v {
        [x, y] => Ok(f(*x, *y)),
        _ => Err(EvalError::Arity(name.into())),
    };
    match name {
        "sin" => one(f64::sin),
        "cos" => one(f64::cos),
        "tan" => one(f64::tan),
        "cot" => one(|x| 1.0 / x.tan()),
        "sec" => one(|x| 1.0 / x.cos()),
        "csc" => one(|x| 1.0 / x.sin()),
        "asin" => one(f64::asin),
        "acos" => one(f64::acos),
        "atan" => one(f64::atan),
        "acot" => one(|x| (1.0 / x).atan()),
        "sinh" => one(f64::sinh),
        "cosh" => one(f64::cosh),
        "tanh" => one(f64::tanh),
        "asinh" => one(f64::asinh),
        "acosh" => one(f64::acosh),
        "atanh" => one(f64::atanh),
        "sqrt" => one(f64::sqrt),
        "cbrt" => one(f64::cbrt),
        "exp" => one(f64::exp),
        "ln" => one(f64::ln),
        "lg" | "log10" => one(f64::log10),
        "log2" => one(f64::log2),
        "log" => match v {
            [x] => Ok(x.log10()),
            [b, x] => Ok(x.ln() / b.ln()),
            _ => Err(EvalError::Arity(name.into())),
        },
        "abs" => one(f64::abs),
        "factorial" => one(|x| gamma(x + 1.0)),
        "erf" => one(erf),
        "floor" => one(f64::floor),
        "ceil" => one(f64::ceil),
        "round" => one(f64::round),
        "sign" => one(|x| if x == 0.0 { 0.0 } else { x.signum() }),
        // `atan2(0, 0)` er retningen til nullvektoren, som ikke finnes (E141).
        "atan2" => two(|y, x| if y == 0.0 && x == 0.0 { f64::NAN } else { y.atan2(x) }),
        "nroot" => two(|x, n| {
            if x < 0.0 && n.rem_euclid(2.0) == 1.0 { -(-x).powf(1.0 / n) } else { pow(x, 1.0 / n) }
        }),
        "mod" => two(f64::rem_euclid),
        "nCr" | "binom" => two(|n, k| combinatorics::float("nCr", &[n, k])),
        "nPr" => two(|n, k| combinatorics::float("nPr", &[n, k])),
        "gcd" | "lcm" if !v.is_empty() => Ok(combinatorics::float(name, v)),
        "min" | "max" if !v.is_empty() && v.iter().any(|x| x.is_nan()) => Ok(f64::NAN),
        "min" if !v.is_empty() => Ok(v.iter().copied().fold(f64::INFINITY, f64::min)),
        "max" if !v.is_empty() => Ok(v.iter().copied().fold(f64::NEG_INFINITY, f64::max)),
        "gcd" | "lcm" | "min" | "max" => Err(EvalError::Arity(name.into())),
        _ => env.call(name, v).ok_or_else(|| EvalError::UnknownFunction(name.into())),
    }
}

/// En funksjon som tar en vinkel, brukt på en vinkel i grader. `None` for funksjoner uten en egen
/// utregning her.
fn of_degrees(name: &str, x: f64) -> Option<f64> {
    Some(match name {
        "sin" => sin_degrees(x),
        "cos" => sin_degrees(x + 90.0),
        "tan" => sin_degrees(x) / sin_degrees(x + 90.0),
        "cot" => sin_degrees(x + 90.0) / sin_degrees(x),
        "sec" => 1.0 / sin_degrees(x + 90.0),
        "csc" => 1.0 / sin_degrees(x),
        _ => return None,
    })
}

/// Sinus av en vinkel i grader, eksakt for hele rette vinkler (`sin(180°)` er 0).
#[expect(clippy::float_cmp, reason = "eksakte vinkler gir eksakte verdier")]
fn sin_degrees(x: f64) -> f64 {
    let turn = x.rem_euclid(360.0);
    if turn == 0.0 || turn == 180.0 {
        0.0
    } else if turn == 90.0 {
        1.0
    } else if turn == 270.0 {
        -1.0
    } else {
        turn.to_radians().sin()
    }
}

/// Feilfunksjonen `erf(x) = 2/√π ∫₀ˣ e^(−t²) dt`, med full flyttallsnøyaktighet. Under 3 en
/// rekke med bare positive ledd (ingen kansellering), ellers `1 − erfc(x)`, der `erfc(x)` er
/// under 2.3·10⁻⁵, så differansen mister ingen siffer. Den eneste implementasjonen; `setika-num`
/// kaller `erfc` (D53).
pub fn erf(x: f64) -> f64 {
    if x.is_nan() {
        return x;
    }
    if x < 0.0 {
        return -erf(-x);
    }
    if x < 3.0 {
        // erf(x) = 2/√π · e^(−x²) · Σ (2x²)ⁿ x / (1·3·…·(2n+1)).
        let two_x2 = 2.0 * x * x;
        let (mut term, mut sum) = (x, x);
        for n in 1..200 {
            term *= two_x2 / f64::from(2 * n + 1);
            sum += term;
            if term <= sum * 1e-17 {
                break;
            }
        }
        return 2.0 / std::f64::consts::PI.sqrt() * (-x * x).exp() * sum;
    }
    1.0 - erfc(x)
}

/// Den komplementære feilfunksjonen `erfc(x) = 1 − erf(x)`, med full relativ nøyaktighet i halen.
/// For `x² ≥ 3/2` kjedebrøken for den ufullstendige gammafunksjonen `Q(1/2, x²)` etter Lentz'
/// metode; der er `1 − erf(x)` for unøyaktig. Ellers er `erfc(x) > 0.08`, og `1 − erf(x)` holder.
pub fn erfc(x: f64) -> f64 {
    if x.is_nan() {
        return x;
    }
    let y = x * x;
    if x < 0.0 || y < 1.5 {
        return 1.0 - erf(x);
    }
    // Også en stor endelig x der x² flyter over (1e200): e^(−x²) er 0, og kjedebrøken gir NaN.
    if y == f64::INFINITY {
        return 0.0;
    }
    const TINY: f64 = 1e-300;
    let guard = |v: f64| if v.abs() < TINY { TINY } else { v };
    let b0 = y + 0.5;
    let (mut c, mut d) = (1.0 / TINY, 1.0 / guard(b0));
    let mut h = d;
    for i in 1..10_000 {
        let i = f64::from(i);
        let (a, b) = (-i * (i - 0.5), b0 + 2.0 * i);
        d = 1.0 / guard(b + a * d);
        c = guard(b + a / c);
        let step = c * d;
        h *= step;
        if (step - 1.0).abs() <= 2.0 * f64::EPSILON {
            break;
        }
    }
    (x * (-y).exp() / std::f64::consts::PI.sqrt() * h).min(1.0)
}

/// Gammafunksjonen (Lanczos), eksakt for små heltall. Udefinert (NaN) i polene (0, −1, −2, …),
/// uendelig når svaret er for stort for et flyttall.
pub fn gamma(x: f64) -> f64 {
    // Polene i 0, -1, -2, …: refleksjonsformelen ville gitt store, meningsløse tall der.
    if x.fract() == 0.0 && x <= 0.0 {
        return f64::NAN;
    }
    if x > 171.624_376_956_302_7 {
        return f64::INFINITY;
    }
    if x.fract() == 0.0 && x <= 171.0 {
        return (1..x as u64).fold(1.0, |acc, k| acc * k as f64);
    }
    if x < 0.5 {
        return std::f64::consts::PI / ((std::f64::consts::PI * x).sin() * gamma(1.0 - x));
    }
    const G: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    let x = x - 1.0;
    let t = x + 7.5;
    let s = G.iter().enumerate().skip(1).fold(G[0], |acc, (i, g)| acc + g / (x + i as f64));
    // Potensen deles i to; hel flyter den over lenge før svaret gjør det.
    let half = t.powf(f64::midpoint(x, 0.5));
    (2.0 * std::f64::consts::PI).sqrt() * half * (half * (-t).exp()) * s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    fn e(s: &str) -> f64 {
        eval_f64(&parse(s).unwrap(), &EmptyEnv).unwrap()
    }

    #[test]
    fn basics() {
        assert_eq!(e("2+3*4"), 14.0);
        assert_eq!(e("-2^2"), -4.0);
        assert_eq!(e("5!"), 120.0);
        assert!((e("sin(30°)") - 0.5).abs() < 1e-12);
        assert!((e("(-8)^(1/3)") + 2.0).abs() < 1e-12);
        assert_eq!(e("nCr(5,2)"), 10.0);
        assert!((e("log(2, 8)") - 3.0).abs() < 1e-12);
        assert!(e("sqrt(-1)").is_nan());
        assert_eq!(e("If(2 > 1, 7, 8)"), 7.0);
        assert!((gamma(0.5) - std::f64::consts::PI.sqrt()).abs() < 1e-12);
    }

    /// Kjente verdier av feilfunksjonen, på begge sider av skjøten i 3 (#20).
    #[test]
    fn error_function() {
        assert_eq!(erf(0.0), 0.0);
        for (x, want) in [
            (0.1, 0.112_462_916_018_284_9),
            (0.5, 0.520_499_877_813_046_5),
            (1.0, 0.842_700_792_949_714_9),
            (2.0, 0.995_322_265_018_952_7),
            (3.0, 0.999_977_909_503_001_4),
            (4.0, 0.999_999_984_582_742_1),
        ] {
            assert!((erf(x) - want).abs() <= 5e-16 * want, "erf({x}) = {}", erf(x));
            assert_eq!(erf(-x), -erf(x));
        }
        assert!((erf(3.0 - 1e-12) - erf(3.0 + 1e-12)).abs() < 1e-15);
        assert_eq!(erf(10.0), 1.0);
        assert!(erf(f64::NAN).is_nan());
        assert!((e("erf(1)") - 0.842_700_792_949_714_9).abs() < 1e-15);
        // Halen med full relativ nøyaktighet, og på begge sider av skjøten i x² = 3/2.
        let rel = |a: f64, b: f64, tol: f64| assert!((a - b).abs() <= tol * b, "{a} != {b}");
        rel(erfc(3.0), 2.209_049_699_858_544e-5, 1e-13);
        rel(erfc(5.0), 1.537_459_794_428_035e-12, 1e-13);
        rel(erfc(10.0), 2.088_487_583_762_545e-45, 1e-12);
        rel(erfc(-1.0), 1.842_700_792_949_715, 1e-15);
        let seam = 1.5f64.sqrt();
        rel(erfc(seam - 1e-12), erfc(seam + 1e-12), 1e-11);
        assert_eq!((erfc(f64::INFINITY), erfc(f64::NEG_INFINITY)), (0.0, 2.0));
        // Store endelige x, der x² flyter over: halen er 0, ikke NaN (før: erf(1e200) = 0).
        for x in [28.0, 1e154, 1.4e154, 1e200, f64::MAX] {
            assert_eq!((erf(x), erf(-x)), (1.0, -1.0), "erf(±{x})");
            assert_eq!((erfc(x), erfc(-x)), (0.0, 2.0), "erfc(±{x})");
        }
        assert!(erfc(f64::NAN).is_nan());
    }

    #[test]
    fn degree_mode() {
        struct Degrees;
        impl Env for Degrees {
            fn var(&self, _: &str) -> Option<f64> {
                None
            }
            fn degrees(&self) -> bool {
                true
            }
        }
        let d = |s: &str| {
            let bound = BindVar { name: "x", value: 90.0, parent: &Degrees };
            eval_f64(&parse(s).unwrap(), &bound).unwrap()
        };
        let cases = [
            ("sin(30)", 0.5),
            ("sin(30°)", 0.5),
            ("cos(60)", 0.5),
            ("tan(45)", 1.0),
            ("asin(0.5)", 30.0),
            ("acos(0)", 90.0),
            ("atan(1)", 45.0),
            ("atan2(1, 1)", 45.0),
            ("sin(180)", 0.0),
            ("cos(90)", 0.0),
            // Gjennom en bundet variabel, slik grafer regnes ut.
            ("sin(x)", 1.0),
            // Hyperbolske funksjoner har ingen vinkel.
            ("sinh(0)", 0.0),
        ];
        for (text, expected) in cases {
            assert!((d(text) - expected).abs() < 1e-12, "{text}: {}", d(text));
        }
        assert!(!d("tan(90)").is_finite());
        assert!((e("sin(30)") - 30f64.sin()).abs() < 1e-15);
    }

    /// Hver funksjon med en vinkel regnes annerledes i gradmodus, og ingen andre.
    #[test]
    #[expect(clippy::float_cmp, reason = "nøyaktig likhet først, så toleranse")]
    fn the_angle_unit_reaches_every_angle_function() {
        struct Degrees;
        impl Env for Degrees {
            fn var(&self, _: &str) -> Option<f64> {
                None
            }
            fn degrees(&self) -> bool {
                true
            }
        }
        let mut checked = 0;
        for name in crate::builtin_function_names() {
            let arguments = if name == "atan2" { "(0.5, 0.25)" } else { "(0.5)" };
            let required = crate::takes_angle(name) || crate::gives_angle(name);
            let Ok(call) = parse(&format!("{name}{arguments}")) else {
                assert!(!required, "{name} kunne ikke leses");
                continue;
            };
            let Ok(radians) = eval_f64(&call, &EmptyEnv) else {
                assert!(!required, "{name} kunne ikke regnes ut");
                continue;
            };
            let degrees = eval_f64(&call, &Degrees).unwrap();
            let Expr::Call { name, .. } = &call else {
                assert!(!required, "{name} ble ikke tolket som kall");
                continue;
            };
            let expected = if crate::gives_angle(name) {
                radians.to_degrees()
            } else if crate::takes_angle(name) {
                let converted = parse(&format!("{name}({})", 0.5_f64.to_radians())).unwrap();
                eval_f64(&converted, &EmptyEnv).unwrap()
            } else {
                radians
            };
            assert!(
                degrees == expected
                    || degrees.is_nan() && expected.is_nan()
                    || (degrees - expected).abs() < 1e-12 * expected.abs(),
                "{name}: {degrees} mot {expected}"
            );
            checked += 1;
        }
        // Funksjoner som ikke tar ett tall, hoppes over; en løkke som sjekker (nesten) ingenting,
        // skal ikke bestå.
        assert!(checked >= 35, "bare {checked} funksjoner sjekket");
        // Feil antall argumenter meldes likt i begge enhetene.
        for text in ["sin(1, 2)", "asin(1, 2)", "atan2(1)"] {
            let call = parse(text).unwrap_or_else(|_| Expr::call("atan2", vec![Expr::int(1)]));
            assert_eq!(eval_f64(&call, &Degrees), eval_f64(&call, &EmptyEnv), "{text}");
        }
    }

    #[test]
    fn env_binding() {
        let x = parse("x^2 + a").unwrap();
        struct A;
        impl Env for A {
            fn var(&self, n: &str) -> Option<f64> {
                (n == "a").then_some(1.0)
            }
        }
        let env = BindVar { name: "x", value: 3.0, parent: &A };
        assert_eq!(eval_f64(&x, &env).unwrap(), 10.0);
        assert!(matches!(eval_f64(&x, &A), Err(EvalError::UnknownSymbol(_))));
    }

    #[test]
    fn object_calls_and_coordinate_parsing() {
        use crate::{ParseContext, parse_with, to_text};
        struct P;
        impl Env for P {
            fn var(&self, _: &str) -> Option<f64> {
                None
            }
            fn call_expr(&self, name: &str, args: &[Expr]) -> Option<Result<f64, EvalError>> {
                match (name, args) {
                    ("x", [Expr::Symbol(p)]) if p == "A" => Some(Ok(2.0)),
                    ("y", [Expr::Symbol(p)]) if p == "A" => Some(Ok(5.0)),
                    _ => None,
                }
            }
        }
        let mut ctx = ParseContext::new();
        ctx.define_point("A");
        ctx.define_variable("a");
        let p = |s: &str| parse_with(s, &ctx).unwrap();
        assert_eq!(eval_f64(&p("x(A) + y(A)"), &P).unwrap(), 7.0);
        let f = p("f(x) = x(A)*x");
        let value = f.assigned_value().unwrap_or_else(|| panic!("{f:?}"));
        assert_eq!(eval_f64(value, &BindVar { name: "x", value: 3.0, parent: &P }).unwrap(), 6.0);
        assert_eq!(to_text(&p("y(A) - 1")), "y(A) - 1");
        // Uten et punkt er `x(…)` et kall bare i lagret tekst, der produkter har `*` (G4).
        assert_eq!(to_text(&p("x(x + 1)")), "x(x + 1)");
        ctx.require_product_signs();
        for src in ["f(x) = x(x + 1)", "x(x + 1)", "x(a)"] {
            let error = parse_with(src, &ctx).expect_err(src);
            assert_eq!(error.message.code, "parse.notAFunction", "{src}");
        }
    }
}
