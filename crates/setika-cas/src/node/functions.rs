//! Funksjonskall i kanonisk form: eksakte verdier av trigonometri, logaritmer og kombinatorikk.

use super::*;

/// `k` når uttrykket er `k·π`.
pub(crate) fn pi_multiple(node: &Node) -> Option<BigRational> {
    if node.is_zero() {
        return Some(BigRational::zero());
    }
    let (c, rest) = split_coeff(node);
    (rest == pi()).then_some(c)
}

/// `sin(m·π/12)` for vinklene i tabellen.
pub(super) fn sin_table(m: i64) -> Option<Node> {
    let m = m.rem_euclid(24);
    if m >= 12 {
        return sin_table(m - 12).map(neg);
    }
    let m = if m > 6 { 12 - m } else { m };
    Some(match m {
        0 => n(0),
        // sin(15°) = (√6 − √2)/4 og sin(75°) = (√6 + √2)/4 (E64 (2)).
        1 => add(vec![mul(vec![ratio(1, 4), sqrt(n(6))]), mul(vec![ratio(-1, 4), sqrt(n(2))])]),
        2 => ratio(1, 2),
        3 => mul(vec![ratio(1, 2), sqrt(n(2))]),
        4 => mul(vec![ratio(1, 2), sqrt(n(3))]),
        5 => add(vec![mul(vec![ratio(1, 4), sqrt(n(6))]), mul(vec![ratio(1, 4), sqrt(n(2))])]),
        6 => n(1),
        _ => return None,
    })
}

pub(super) fn tan_table(m: i64) -> Option<Node> {
    let m = m.rem_euclid(12);
    if m > 6 {
        return tan_table(12 - m).map(neg);
    }
    Some(match m {
        0 => n(0),
        1 => sub(n(2), sqrt(n(3))),
        2 => mul(vec![ratio(1, 3), sqrt(n(3))]),
        3 => n(1),
        4 => sqrt(n(3)),
        5 => add(vec![n(2), sqrt(n(3))]),
        6 => Node::Undefined,
        _ => return None,
    })
}

pub(super) fn twelfths(arg: &Node) -> Option<i64> {
    let m = pi_multiple(arg)? * int(12);
    if !m.is_integer() {
        return None;
    }
    (m.numer().mod_floor(&BigInt::from(24))).to_i64()
}

pub(super) fn trig(name: &str, arg: &Node) -> Option<Node> {
    let m = twelfths(arg)?;
    match name {
        "sin" => sin_table(m),
        "cos" => sin_table(m + 6),
        "tan" => tan_table(m),
        "cot" => tan_table(6 - m),
        "sec" => sin_table(m + 6).map(|v| pow(v, n(-1))),
        "csc" => sin_table(m).map(|v| pow(v, n(-1))),
        _ => None,
    }
}

/// Vinkelen `k·π` i første kvadrant og om fortegnet skifter: `sin(8π/7) = −sin(π/7)`.
pub(super) fn first_quadrant(name: &str, k: &BigRational) -> Option<(bool, BigRational)> {
    let one = int(1);
    let half = frac(1, 2);
    // Fortegnet skifter for hver halve runde for sinus og cosinus, aldri for tangens.
    let turns = k.floor();
    let k = k - &turns;
    let odd = turns.numer().is_odd();
    let mirrored = k > half;
    let negative = match name {
        "sin" => odd,
        "cos" => odd != mirrored,
        "tan" => mirrored,
        _ => return None,
    };
    Some((negative, if mirrored { one - k } else { k }))
}

pub(super) fn inverse_trig(name: &str, arg: &Node) -> Option<Node> {
    // Vinkler i enheter av π/12.
    let candidates: &[i64] = match name {
        "asin" => &[-6, -4, -3, -2, 0, 2, 3, 4, 6],
        "acos" => &[0, 2, 3, 4, 6, 8, 9, 10, 12],
        "atan" => &[-4, -3, -2, 0, 2, 3, 4],
        _ => return None,
    };
    for &m in candidates {
        let value = match name {
            "asin" => sin_table(m),
            "acos" => sin_table(m + 6),
            _ => tan_table(m),
        };
        let value = value?;
        let matches = value == *arg
            // √3/3 skrives også 1/√3, som gir samme kanoniske form.
            || (value.is_zero() && arg.is_zero());
        if matches {
            return Some(mul(vec![ratio(m, 12), pi()]));
        }
    }
    None
}

pub(super) fn natural_log(a: Node) -> Node {
    let opaque = |a: Node| Node::Func("ln".into(), vec![a]);
    match a {
        Node::Num(r) => {
            if r.is_one() {
                n(0)
            } else if r.is_zero() {
                Node::Undefined
            } else if r.is_negative() {
                opaque(num(r))
            } else if let Some((base, k)) = arith::perfect_power(&r) {
                mul(vec![n(k), natural_log(num(base))])
            } else if r.numer().is_one() {
                neg(natural_log(num(r.recip())))
            } else {
                opaque(num(r))
            }
        }
        Node::Const(Cn::E) => n(1),
        Node::Const(Cn::Inf) => inf(),
        Node::Pow(b, x) => {
            if *b == e() {
                *x
            } else if is_positive(&b) {
                mul(vec![*x, natural_log(*b)])
            } else {
                opaque(Node::Pow(b, x))
            }
        }
        Node::Mul(f) if f.contains(&e()) || f.iter().any(is_exp_e) => {
            if f.iter().all(is_positive) {
                add(f.into_iter().map(natural_log).collect())
            } else {
                opaque(Node::Mul(f))
            }
        }
        other => opaque(other),
    }
}

pub(super) fn is_exp_e(node: &Node) -> bool {
    matches!(node, Node::Pow(b, _) if **b == e())
}

pub(super) fn logarithm(base: Node, x: Node) -> Node {
    if base == e() {
        return natural_log(x);
    }
    // Grunntallet må være positivt og ulikt 1, ellers finnes ingen logaritme: `log(1, 1)` er ikke
    // 0, og `log(−2, x) = 2` har ingen løsning (L2-C-12).
    if base.is_one() || constant_sign(&base).is_some_and(|s| s <= 0) {
        return Node::Undefined;
    }
    if let (Some(b), Some(v)) = (base.as_num(), x.as_num()) {
        if let Some(r) = arith::exact_log(b, v) {
            return num(r);
        }
        if v.is_zero() {
            return Node::Undefined;
        }
    }
    if x.is_one() {
        return n(0);
    }
    if x == base {
        return n(1);
    }
    if let Node::Pow(b, k) = &x
        && **b == base
    {
        return (**k).clone();
    }
    if base == n(10) {
        Node::Func("lg".into(), vec![x])
    } else {
        Node::Func("log".into(), vec![base, x])
    }
}

pub(super) fn integers(args: &[Node]) -> Option<Vec<BigInt>> {
    args.iter().map(|a| a.as_num().filter(|r| r.is_integer()).map(|r| r.numer().clone())).collect()
}

pub(super) fn combinatorics(name: &str, args: &[Node]) -> Option<Node> {
    let v = integers(args)?;
    // `(−1)!` finnes ikke.
    if name == "factorial" && v.iter().any(Signed::is_negative) {
        return Some(Node::Undefined);
    }
    setika_expr::combinatorics::integer(name, &v).map(|r| num(BigRational::from_integer(r)))
}

/// `atan2(y, x)`, retningsvinkelen til `(x, y)` i `⟨−π, π]`, når fortegnene til begge er kjent.
/// I origo og med uendelige argumenter står kallet.
fn direction(y: &Node, x: &Node) -> Option<Node> {
    let (sy, sx) = (constant_sign(y)?, constant_sign(x)?);
    let slope = || func1("atan", div(y.clone(), x.clone()));
    Some(match (sx, sy) {
        (1, _) => slope(),
        (-1, -1) => sub(slope(), pi()),
        (-1, _) => add(vec![slope(), pi()]),
        (0, 0) => return None,
        _ => mul(vec![ratio(i64::from(sy), 2), pi()]),
    })
}

/// Funksjonskall i kanonisk form.
pub(crate) fn func(name: &str, mut args: Vec<Node>) -> Node {
    if args.contains(&Node::Undefined) {
        return Node::Undefined;
    }
    match (name, args.len()) {
        ("sqrt", 1) => return sqrt(args.remove(0)),
        ("cbrt", 1) => return pow(args.remove(0), ratio(1, 3)),
        ("nroot", 2) => {
            let k = args.remove(1);
            return pow(args.remove(0), pow(k, n(-1)));
        }
        ("exp", 1) => return pow(e(), args.remove(0)),
        ("ln", 1) => return natural_log(args.remove(0)),
        ("lg" | "log10", 1) | ("log", 1) => return logarithm(n(10), args.remove(0)),
        ("log2", 1) => return logarithm(n(2), args.remove(0)),
        ("log", 2) => {
            let x = args.remove(1);
            return logarithm(args.remove(0), x);
        }
        _ => {}
    }
    if let Some(v) = combinatorics(name, &args) {
        return v;
    }
    if name == "atan2"
        && let [y, x] = args.as_slice()
        && let Some(v) = direction(y, x)
    {
        return v;
    }
    if args.len() == 1 {
        let a = &args[0];
        let (c, rest) = split_coeff(a);
        let negative = c.is_negative();
        match name {
            "sin" | "cos" | "tan" | "cot" | "sec" | "csc" => {
                if let Some(v) = trig(name, a) {
                    return v;
                }
                let inverse = match name {
                    "sin" => "asin",
                    "cos" => "acos",
                    "tan" => "atan",
                    _ => "",
                };
                // `sin(asin(1.2))` er ikke 1.2: arcus-kallet fjernes ikke for et tall utenfor
                // definisjonsmengden.
                if let Node::Func(inner, v) = a
                    && inner == inverse
                    && v.len() == 1
                    && (v[0].has_symbols() || arcus_defined(a))
                {
                    return v[0].clone();
                }
                if let Some(v) = mixed_inverse(name, a).or_else(|| quarter_turn(name, a)) {
                    return v;
                }
                if negative {
                    let flipped = func1(name, make_term(-c, rest));
                    return if matches!(name, "cos" | "sec") { flipped } else { neg(flipped) };
                }
            }
            "asin" | "acos" | "atan" => {
                if let Some(v) = inverse_trig(name, a) {
                    return v;
                }
                if let Some(v) = inverse_of_own(name, a) {
                    return v;
                }
                if negative && name != "acos" {
                    return neg(func1(name, make_term(-c, rest)));
                }
            }
            // `acot(x)` er `atan(1/x)`.
            "acot" if !a.has_symbols() && !a.is_zero() => {
                if let Some(v) = inverse_trig("atan", &pow(a.clone(), n(-1))) {
                    return v;
                }
            }
            // `atanh` er definert mellom −1 og 1, uten endene.
            "atanh" if matches!(a, Node::Num(r) if r.abs().is_one()) => return Node::Undefined,
            "sinh" | "tanh" | "asinh" | "atanh" | "erf" => {
                if a.is_zero() {
                    return n(0);
                }
                if negative {
                    return neg(func1(name, make_term(-c, rest)));
                }
            }
            "acosh" if a.is_one() => return n(0),
            "cosh" => {
                if a.is_zero() {
                    return n(1);
                }
                if negative {
                    return func1(name, make_term(-c, rest));
                }
            }
            "abs" => {
                // `sqrt(i)` er ikke et ikke-negativt tall, selv om roten ellers er det.
                if is_nonneg(a) && !a.any(&|x| matches!(x, Node::Const(Cn::I))) {
                    return a.clone();
                }
                if let Node::Num(r) = a {
                    return num(r.abs());
                }
                if !a.has_symbols()
                    && !a.any(&|x| matches!(x, Node::Const(Cn::I | Cn::Inf)))
                    && let Some(v) = crate::numeric::value(a)
                    && v.abs() > 1e-9
                {
                    return if v > 0.0 { a.clone() } else { neg(a.clone()) };
                }
                if *a == Node::Const(Cn::I) {
                    return n(1);
                }
                // `abs(3 + 4i) = 5`: et tall a + bi uten bokstaver har lengden sqrt(a² + b²) (L2-C-7).
                if !a.has_symbols()
                    && a.any(&|x| matches!(x, Node::Const(Cn::I)))
                    && !a.any(&|x| matches!(x, Node::Const(Cn::Inf) | Node::Undefined))
                    && let Ok((x, y)) = crate::parts::split(a)
                    && !x.any(&|v| matches!(v, Node::Const(Cn::I)))
                    && !y.any(&|v| matches!(v, Node::Const(Cn::I)))
                {
                    return pow(add(vec![pow(x, n(2)), pow(y, n(2))]), ratio(1, 2));
                }
                if negative {
                    return func1(name, make_term(-c, rest));
                }
                if !c.is_one() {
                    return mul(vec![num(c), func1(name, rest)]);
                }
            }
            "floor" | "ceil" | "round" | "sign" => {
                if let Node::Num(r) = a {
                    return match name {
                        "floor" => num(r.floor()),
                        "ceil" => num(r.ceil()),
                        "round" => num(r.round()),
                        _ if r.is_zero() => n(0),
                        _ => num(r.signum()),
                    };
                }
                if let Some(v) = step_of_constant(name, a) {
                    return n(v);
                }
            }
            _ => {}
        }
    }
    if matches!(name, "min" | "max") && args.iter().all(|a| a.as_num().is_some()) {
        let it = args.iter().filter_map(|a| a.as_num().cloned());
        // Ingen argumenter gir `None`, og da går vi videre som før.
        if let Some(v) = if name == "min" { it.min() } else { it.max() } {
            return num(v);
        }
    }
    if name == "mod"
        && let [Node::Num(a), Node::Num(b)] = args.as_slice()
    {
        if b.is_zero() {
            return Node::Undefined;
        }
        let m = b.abs();
        return num(a - &m * (a / &m).floor());
    }
    Node::Func(name.to_owned(), args)
}

/// `floor(π) = 3`: et tall uten ferdig brøk som ligger klart unna stedet der funksjonen hopper.
/// `None` når verdien ikke er sikker, eller er for nær et hopp til at flyttall kan avgjøre det.
fn step_of_constant(name: &str, a: &Node) -> Option<i64> {
    if a.has_symbols() {
        return None;
    }
    let crate::numeric::Value::Good(v) = crate::numeric::reliable(a) else { return None };
    let clear = |distance: f64| distance.abs() > 1e-6;
    let whole = v.abs() < 1e6 && clear(v - v.round());
    let step = match name {
        "floor" if whole => v.floor(),
        "ceil" if whole => v.ceil(),
        "round" if v.abs() < 1e6 && clear(v - v.floor() - 0.5) => v.round(),
        "sign" if clear(v) => v.signum(),
        _ => return None,
    };
    Some(step as i64)
}

/// `sin`, `cos` og `tan` av en annen arcus-funksjon av en brøk, som
/// `cos(asin(a)) = sqrt(1 − a²)` og `sin(atan(a)) = a/sqrt(1 + a²)` (KR12). Gjelder bare
/// når arcus-funksjonen er definert for tallet (`|a| ≤ 1` for `asin` og `acos`).
fn mixed_inverse(name: &str, a: &Node) -> Option<Node> {
    let Node::Func(inner, v) = a else { return None };
    let [x] = v.as_slice() else { return None };
    // En brøk eleven skriver (`3/5`), ikke et prøvetall løseren har laget med lange sifre: røtter
    // av slike tall vokser uten å bli enklere.
    let small = |r: &BigRational| r.numer().bits() <= 32 && r.denom().bits() <= 32;
    if !matches!(name, "sin" | "cos" | "tan") || !x.as_num().is_some_and(small) {
        return None;
    }
    let value = crate::numeric::value(x).filter(|y| y.is_finite())?;
    let one_minus = || sqrt(sub(n(1), pow(x.clone(), n(2))));
    let one_plus = || sqrt(add(vec![n(1), pow(x.clone(), n(2))]));
    let ratio_of = |a: Node, b: Node| mul(vec![a, pow(b, n(-1))]);
    Some(match (name, inner.as_str()) {
        ("sin", "acos") | ("cos", "asin") if value.abs() <= 1.0 => one_minus(),
        ("tan", "asin") if value.abs() < 1.0 => ratio_of(x.clone(), one_minus()),
        ("tan", "acos") if value.abs() <= 1.0 && value != 0.0 => ratio_of(one_minus(), x.clone()),
        ("sin", "atan") => ratio_of(x.clone(), one_plus()),
        ("cos", "atan") => ratio_of(n(1), one_plus()),
        _ => return None,
    })
}

/// Er `f` et kall av `asin`, `acos` eller `atan` av et reelt tall der funksjonen er definert
/// (`|x| ≤ 1` for `asin` og `acos`)? Et uttrykk med bokstaver eller uten kjent verdi gir `false`.
fn arcus_defined(f: &Node) -> bool {
    let Node::Func(name, v) = f else { return false };
    let [x] = v.as_slice() else { return false };
    if x.has_symbols() {
        return false;
    }
    let Some(value) = crate::numeric::value(x).filter(|y| y.is_finite()) else { return false };
    match name.as_str() {
        "asin" | "acos" => value.abs() <= 1.0,
        "atan" => true,
        _ => false,
    }
}

/// `sin`, `cos` og `tan` av `u + j·π/2` der `u` er en arcus-verdi av et tall: `sin(π/2 − u) =
/// cos(u)` og så videre, så verdien kan regnes videre fra `u` (KR12). Med bokstaver blir argumentet
/// stående, så elevens skrivemåte beholdes.
fn quarter_turn(name: &str, a: &Node) -> Option<Node> {
    let Node::Add(terms) = a else { return None };
    let (turn, rest): (Vec<&Node>, Vec<&Node>) =
        terms.iter().partition(|t| pi_multiple(t).is_some());
    let [turn] = turn.as_slice() else { return None };
    let halves = pi_multiple(turn)? * int(2);
    if !halves.is_integer() || rest.is_empty() {
        return None;
    }
    let rest = add(rest.into_iter().cloned().collect());
    // Bare en arcus-verdi (`π/2 − asin(a)`), som da kan regnes videre. Et lite tall ved siden av
    // π (`sin(π + 10^-16)`) skal fortsatt regnes med presisjonsvakten.
    let arcus = matches!(&split_coeff(&rest).1, Node::Func(f, v)
        if matches!(f.as_str(), "asin" | "acos" | "atan") && v.len() == 1);
    if !arcus || rest.has_symbols() || !arcus_defined(&split_coeff(&rest).1) {
        return None;
    }
    let j = halves.numer().mod_floor(&BigInt::from(4)).to_i64()?;
    Some(match (name, j) {
        ("sin", 0) | ("cos", 3) => func1("sin", rest),
        ("sin", 1) | ("cos", 0) => func1("cos", rest),
        ("sin", 2) | ("cos", 1) => neg(func1("sin", rest)),
        ("sin", 3) | ("cos", 2) => neg(func1("cos", rest)),
        ("tan", 0 | 2) => func1("tan", rest),
        ("tan", _) => neg(pow(func1("tan", rest), n(-1))),
        _ => return None,
    })
}

/// `asin(sin(u))`, `acos(cos(u))` og `atan(tan(u))` for et reelt tall `u` uten bokstaver: vinkelen
/// i hovedgrenen med samme sinus, cosinus eller tangens (`asin(sin(40°)) = 40°`, E33). `None` når
/// `u` har bokstaver eller ikke er et endelig reelt tall.
fn inverse_of_own(name: &str, a: &Node) -> Option<Node> {
    let Node::Func(inner, v) = a else { return None };
    let ([u], true) = (
        v.as_slice(),
        matches!((name, inner.as_str()), ("asin", "sin") | ("acos", "cos") | ("atan", "tan")),
    ) else {
        return None;
    };
    if u.has_symbols() || u.any(&|x| matches!(x, Node::Const(Cn::I | Cn::Inf) | Node::Undefined)) {
        return None;
    }
    let value = crate::numeric::value(u).filter(|x| x.is_finite())?;
    let turns = value / std::f64::consts::PI;
    if turns.abs() > 1e6 {
        return None;
    }
    let shifted = |k: f64| sub(u.clone(), mul(vec![n(k as i64), pi()]));
    Some(match name {
        "asin" => {
            let k = turns.round();
            let r = shifted(k);
            if k as i64 % 2 == 0 { r } else { neg(r) }
        }
        "acos" => {
            let k = 2.0 * (turns / 2.0).round();
            let r = shifted(k);
            if value - k * std::f64::consts::PI < 0.0 { neg(r) } else { r }
        }
        _ => {
            // Ved `π/2 + kπ` finnes ikke tangens.
            if (turns - turns.floor() - 0.5).abs() < 1e-9 {
                return None;
            }
            shifted(turns.round())
        }
    })
}
