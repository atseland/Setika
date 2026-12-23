//! Eksakt geometri i rommet: avstander og vinkler mellom punkter, linjer, plan og kuler skrevet
//! rett ut (`Linje(A, B)`, `Plan(3x - 2y + 6z = 5)`, `Kule(M, 4)`), og sentrum og radius til en
//! kule. Alt regnes med uttrykk, så svaret er eksakt og kan ha ukjente i seg (`s` i
//! `Avstand(A, Linje((2, 3, s), (3, 2, s + 2)))`).
//!
//! Formene gjenkjennes av hvordan de er skrevet. Objekter og navn er satt inn av den som kaller.

use setika_expr::commands::{self, MeasureOp, Op, SpaceOp};
use setika_expr::{BinaryOp, EmptyEnv, Expr, RelOp, eval_f64, msg};

use crate::condition::WHEN;
use crate::error::{Result, invalid};
use crate::node::{self, Node};
use crate::vector::{bin, cross, difference, dot, norm};

const COORDINATES: [&str; 3] = ["x", "y", "z"];

/// Et romobjekt skrevet rett ut.
#[derive(Debug, Clone)]
pub enum Shape {
    Point(Vec<Expr>),
    Vector(Vec<Expr>),
    Line {
        point: Vec<Expr>,
        direction: Vec<Expr>,
    },
    /// `normal · X = offset`.
    Plane {
        normal: Vec<Expr>,
        offset: Expr,
    },
    Sphere {
        center: Vec<Expr>,
        radius_squared: Expr,
    },
    /// En sirkel i planet, skrevet som likning i `x` og `y`: sentrum har to koordinater.
    Circle {
        center: Vec<Expr>,
        radius_squared: Expr,
    },
}

fn exact(e: &Expr) -> Result<Expr> {
    crate::simplify(e)
}

fn is_zero(e: &Expr) -> bool {
    exact(e).is_ok_and(|e| e == Expr::int(0))
}

fn all_zero(v: &[Expr]) -> bool {
    v.iter().all(is_zero)
}

/// Om et uttrykk er bevist ulik null: et tall eller et uttrykk uten ukjente som regnes ut til noe
/// annet enn null. Med ukjente i seg kan vi ikke vite det (motoren har ikke «hvis»).
fn is_nonzero(e: &Expr) -> bool {
    let Ok(e) = exact(e) else { return false };
    e.free_symbols().is_empty() && eval_f64(&e, &EmptyEnv).is_ok_and(|v| v.abs() > 1e-12)
}

/// Om to retninger er parallelle (`Some(true)`), bevist ikke parallelle (`Some(false)`), eller om
/// det ikke kan avgjøres fordi kryssproduktet har ukjente i seg (`None`).
fn parallel(a: &[Expr], b: &[Expr]) -> Option<bool> {
    let across = cross(a, b);
    if all_zero(&across) {
        Some(true)
    } else if across.iter().any(is_nonzero) {
        Some(false)
    } else {
        None
    }
}

/// Om to vektorer står vinkelrett på hverandre, på samme måte som [`parallel`].
fn perpendicular(a: &[Expr], b: &[Expr]) -> Option<bool> {
    let product = dot(a, b);
    if is_zero(&product) {
        Some(true)
    } else if is_nonzero(&product) {
        Some(false)
    } else {
        None
    }
}

fn undecided<T>() -> Result<T> {
    invalid(msg!("cas.parallelUndecided"))
}

/// En linje uten retning og et plan uten normalvektor er ikke former en måling kan brukes på.
fn check_degenerate(shape: &Shape) -> Result<()> {
    match shape {
        Shape::Line { direction: v, .. } | Shape::Plane { normal: v, .. } if all_zero(v) => {
            invalid(msg!("cas.degenerateShape"))
        }
        _ => Ok(()),
    }
}

/// Retningen til `Linje(P, Q)` eller `Linje(P, v)` skrevet rett ut, i planet eller i rommet.
pub(crate) fn written_direction(from: &Expr, to: &Expr) -> Option<Vec<Expr>> {
    let Expr::Tuple(p) = from else { return None };
    match to {
        Expr::Tuple(q) if q.len() == p.len() => Some(difference(q, p)),
        other => other.vector_items().filter(|v| v.len() == p.len()).map(<[Expr]>::to_vec),
    }
}

/// Vilkåret om at en retning med ukjente ikke er nullvektoren: `a ≠ 0` for `[0, a]`, og
/// `a² + b² ≠ 0` når flere koordinater kan bli null. Uten vilkåret ville `(1, 2) + t·[0, a]` vært
/// linjen `x = 1` også for `a = 0`, der den ikke finnes (rettingsrunde R3). `None` når en
/// koordinat er bevist ulik null, eller alle er null (da er formen ingen linje).
pub(crate) fn direction_condition(v: &[Expr]) -> Result<Option<Expr>> {
    if v.iter().any(is_nonzero) || all_zero(v) {
        return Ok(None);
    }
    let open: Vec<&Expr> = v.iter().filter(|c| !is_zero(c)).collect();
    let size = match open.as_slice() {
        [one] => exact(one)?,
        many => {
            let squares = many.iter().map(|c| bin(BinaryOp::Pow, c, &Expr::int(2)));
            exact(&squares.reduce(|a, b| bin(BinaryOp::Add, &a, &b)).unwrap_or(Expr::int(0)))?
        }
    };
    Ok(Some(Expr::relation(RelOp::Ne, size, Expr::int(0))))
}

/// `Når(verdi, vilkår …)` med vilkårene lagt til, uten dem som står der fra før.
fn with_conditions(value: Expr, conditions: Vec<Expr>) -> Expr {
    let mut unique: Vec<Expr> = Vec::with_capacity(conditions.len());
    for c in conditions {
        if !unique.contains(&c) {
            unique.push(c);
        }
    }
    if unique.is_empty() {
        return value;
    }
    let mut args = vec![value];
    args.extend(unique);
    Expr::call(WHEN, args)
}

fn three(items: &[Expr]) -> Option<Vec<Expr>> {
    (items.len() == 3).then(|| items.to_vec())
}

fn is_op(name: &str, op: Op) -> bool {
    commands::named(name).any(|c| c.op == op)
}

/// En tuppel med tre koordinater: punktet, eller `Vektor((a, b, c))`.
fn components(e: &Expr) -> Option<Vec<Expr>> {
    match e {
        Expr::Tuple(v) => three(v),
        other => other.vector_items().and_then(three),
    }
}

fn point(e: &Expr) -> Option<Vec<Expr>> {
    match e {
        Expr::Tuple(v) => three(v),
        _ => None,
    }
}

fn is_scalar(e: &Expr) -> bool {
    !matches!(e, Expr::Tuple(_) | Expr::List(_) | Expr::Matrix(_) | Expr::Equation { .. })
        && e.vector_items().is_none()
        && !matches!(e, Expr::Call { name, .. } if is_op(name, Op::Space(SpaceOp::Line)))
}

/// Likningen `lhs = rhs` som tallene som står foran x, y og z og leddet uten dem, for et plan
/// eller en kule: polynomet `lhs - rhs`.
struct Quadric {
    /// Koeffisienten til hvert andregradsledd `x²`, `y²`, `z²`.
    squares: [Expr; 3],
    /// Koeffisientene til x, y og z.
    linear: [Expr; 3],
    constant: Expr,
    /// Står det blandede ledd (`xy`) eller høyere grad i likningen?
    other_terms: bool,
}

fn quadric(lhs: &Expr, rhs: &Expr) -> Result<Option<Quadric>> {
    let difference = crate::expand(&bin(BinaryOp::Sub, lhs, rhs))?;
    let free = difference.free_symbols();
    if !COORDINATES.iter().any(|c| free.contains(*c)) {
        return Ok(None);
    }
    let origin: Vec<(String, Expr)> =
        COORDINATES.iter().map(|c| ((*c).to_owned(), Expr::int(0))).collect();
    let at_origin = |e: &Expr| -> Result<Expr> { exact(&crate::substitute_all(e, &origin)?) };
    let mut linear = Vec::new();
    let mut squares = Vec::new();
    let mut other_terms = false;
    for (i, v) in COORDINATES.iter().enumerate() {
        let first = crate::derivative(&difference, v, 1)?;
        linear.push(at_origin(&first)?);
        let second = crate::derivative(&first, v, 1)?;
        let second = exact(&second)?;
        // Andregradsleddet er konstant, og tredjegrad finnes ikke.
        let free = second.free_symbols();
        other_terms |= COORDINATES.iter().any(|c| free.contains(*c));
        squares.push(exact(&bin(BinaryOp::Div, &second, &Expr::int(2)))?);
        for w in COORDINATES.iter().skip(i + 1) {
            let mixed = exact(&crate::derivative(&first, w, 1)?)?;
            other_terms |= mixed != Expr::int(0);
        }
    }
    let constant = at_origin(&difference)?;
    let triple = |v: Vec<Expr>| <[Expr; 3]>::try_from(v).ok();
    let (Some(squares), Some(linear)) = (triple(squares), triple(linear)) else { return Ok(None) };
    Ok(Some(Quadric { squares, linear, constant, other_terms }))
}

fn from_equation(lhs: &Expr, rhs: &Expr) -> Result<Option<Shape>> {
    let Some(q) = quadric(lhs, rhs)? else { return Ok(None) };
    if q.other_terms {
        return Ok(None);
    }
    let coordinate_free = |e: &Expr| {
        let free = e.free_symbols();
        !COORDINATES.iter().any(|c| free.contains(*c))
    };
    if !q.linear.iter().chain(&q.squares).all(coordinate_free) {
        return Ok(None);
    }
    if let Some(circle) = plane_circle(&q)? {
        return Ok(Some(circle));
    }
    if q.squares.iter().all(is_zero) {
        // Et plan: a x + b y + c z + d = 0.
        if all_zero(&q.linear) {
            return Ok(None);
        }
        let offset = exact(&Expr::negate(q.constant))?;
        return Ok(Some(Shape::Plane { normal: q.linear.to_vec(), offset }));
    }
    // En kule: k (x² + y² + z²) + p x + q y + r z + s = 0 med samme k foran alle tre.
    let k = &q.squares[0];
    if is_zero(k) || !q.squares.iter().all(|s| is_zero(&bin(BinaryOp::Sub, s, k))) {
        return Ok(None);
    }
    let over_k = |e: &Expr| exact(&bin(BinaryOp::Div, e, k));
    let half = |e: Expr| exact(&bin(BinaryOp::Div, &Expr::negate(e), &Expr::int(2)));
    let p: Vec<Expr> = q.linear.iter().map(&over_k).collect::<Result<_>>()?;
    let center: Vec<Expr> = p.iter().cloned().map(half).collect::<Result<_>>()?;
    // r² = (p² + q² + r²)/4 - s.
    let radius_squared = exact(&bin(
        BinaryOp::Sub,
        &bin(BinaryOp::Div, &dot(&p, &p), &Expr::int(4)),
        &over_k(&q.constant)?,
    ))?;
    if eval_f64(&radius_squared, &EmptyEnv).is_ok_and(|r2| r2 <= 0.0) {
        return Ok(None);
    }
    Ok(Some(Shape::Sphere { center, radius_squared }))
}

/// En sirkel i planet: `k (x² + y²) + p x + q y + s = 0` uten `z` og uten `xy`-ledd.
fn plane_circle(q: &Quadric) -> Result<Option<Shape>> {
    let [kx, ky, kz] = &q.squares;
    if !is_zero(kz)
        || !is_zero(&q.linear[2])
        || is_zero(kx)
        || !is_zero(&bin(BinaryOp::Sub, kx, ky))
    {
        return Ok(None);
    }
    let over_k = |e: &Expr| exact(&bin(BinaryOp::Div, e, kx));
    let (p, r) = (over_k(&q.linear[0])?, over_k(&q.linear[1])?);
    let half = |e: &Expr| exact(&bin(BinaryOp::Div, &Expr::negate(e.clone()), &Expr::int(2)));
    let center = vec![half(&p)?, half(&r)?];
    let squares = bin(
        BinaryOp::Add,
        &bin(BinaryOp::Pow, &p, &Expr::int(2)),
        &bin(BinaryOp::Pow, &r, &Expr::int(2)),
    );
    let radius_squared = exact(&bin(
        BinaryOp::Sub,
        &bin(BinaryOp::Div, &squares, &Expr::int(4)),
        &over_k(&q.constant)?,
    ))?;
    if eval_f64(&radius_squared, &EmptyEnv).is_ok_and(|r2| r2 <= 0.0) {
        return Ok(None);
    }
    Ok(Some(Shape::Circle { center, radius_squared }))
}

/// Formen uttrykket står for, hvis det er et punkt, en vektor, en linje, et plan eller en kule
/// skrevet rett ut.
pub fn shape(e: &Expr) -> Result<Option<Shape>> {
    if let Some(p) = point(e) {
        return Ok(Some(Shape::Point(p)));
    }
    if let Some(v) = e.vector_items().and_then(three) {
        return Ok(Some(Shape::Vector(v)));
    }
    match e {
        Expr::Equation { lhs, rhs } => from_equation(lhs, rhs),
        Expr::Call { name, args } if is_op(name, Op::Space(SpaceOp::Line)) => {
            Ok(match args.as_slice() {
                [a, b] => match (point(a), components(b)) {
                    (Some(p), Some(q)) if point(b).is_some() => {
                        Some(Shape::Line { direction: difference(&q, &p), point: p })
                    }
                    (Some(p), Some(v)) => Some(Shape::Line { point: p, direction: v }),
                    _ => None,
                },
                _ => None,
            })
        }
        Expr::Call { name, args } if is_op(name, Op::Space(SpaceOp::Plane)) => {
            Ok(match args.as_slice() {
                // `Plan(…)` med en likning er bare et plan når likningen er av første grad (E61).
                [Expr::Equation { lhs, rhs }] => match from_equation(lhs, rhs)? {
                    Some(plane @ Shape::Plane { .. }) => Some(plane),
                    _ => None,
                },
                [p, v] => match (point(p), v.vector_items().and_then(three)) {
                    (Some(p), Some(n)) => {
                        let offset = dot(&n, &p);
                        Some(Shape::Plane { normal: n, offset })
                    }
                    _ => None,
                },
                [a, b, c] => match (point(a), point(b), point(c)) {
                    (Some(a), Some(b), Some(c)) => {
                        let normal = cross(&difference(&b, &a), &difference(&c, &a));
                        let offset = dot(&normal, &a);
                        Some(Shape::Plane { normal, offset })
                    }
                    _ => None,
                },
                _ => None,
            })
        }
        Expr::Call { name, args } if is_op(name, Op::Space(SpaceOp::Sphere)) => {
            Ok(match args.as_slice() {
                [m, r] => match (point(m), point(r)) {
                    (Some(m), Some(on)) => {
                        let d = difference(&on, &m);
                        let radius_squared = dot(&d, &d);
                        // Punktet på kulen kan ikke være sentrum.
                        if is_zero(&radius_squared) {
                            return invalid(msg!("cas.sphereRadius"));
                        }
                        Some(Shape::Sphere { radius_squared, center: m })
                    }
                    (Some(m), None) if is_scalar(r) => {
                        // Radien skal være positiv, ikke bare r² (`Kule(M, -3)`).
                        if eval_f64(r, &EmptyEnv).is_ok_and(|v| v <= 0.0) {
                            return invalid(msg!("cas.sphereRadius"));
                        }
                        Some(Shape::Sphere {
                            radius_squared: bin(BinaryOp::Pow, r, &Expr::int(2)),
                            center: m,
                        })
                    }
                    _ => None,
                },
                _ => None,
            })
        }
        _ => Ok(None),
    }
}

fn magnitude(v: &[Expr]) -> Expr {
    norm(v)
}

fn point_line(p: &[Expr], line: (&[Expr], &[Expr])) -> Expr {
    let (a, d) = line;
    bin(BinaryOp::Div, &magnitude(&cross(&difference(p, a), d)), &magnitude(d))
}

fn point_plane(p: &[Expr], normal: &[Expr], offset: &Expr) -> Expr {
    let signed = bin(BinaryOp::Sub, &dot(normal, p), offset);
    bin(BinaryOp::Div, &Expr::call("abs", vec![signed]), &magnitude(normal))
}

/// Avstanden mellom to former, når den er definert.
fn distance(a: &Shape, b: &Shape) -> Result<Option<Expr>> {
    use Shape::{Line, Plane, Point, Sphere};
    Ok(Some(match (a, b) {
        (Point(p), Line { point: a, direction: d })
        | (Line { point: a, direction: d }, Point(p)) => point_line(p, (a, d)),
        (Point(p), Plane { normal, offset }) | (Plane { normal, offset }, Point(p)) => {
            point_plane(p, normal, offset)
        }
        (Point(p), Sphere { center, radius_squared })
        | (Sphere { center, radius_squared }, Point(p)) => Expr::call(
            "abs",
            vec![bin(
                BinaryOp::Sub,
                &magnitude(&difference(p, center)),
                &Expr::call("sqrt", vec![radius_squared.clone()]),
            )],
        ),
        (Line { point: a, direction: d1 }, Line { point: b, direction: d2 }) => {
            match parallel(d1, d2) {
                None => return undecided(),
                Some(true) => point_line(b, (a, d1)),
                Some(false) => {
                    let across = cross(d1, d2);
                    let between = dot(&difference(b, a), &across);
                    bin(BinaryOp::Div, &Expr::call("abs", vec![between]), &magnitude(&across))
                }
            }
        }
        (Line { point: a, direction: d }, Plane { normal, offset })
        | (Plane { normal, offset }, Line { point: a, direction: d }) => {
            match perpendicular(normal, d) {
                None => return undecided(),
                Some(true) => point_plane(a, normal, offset),
                Some(false) => Expr::int(0),
            }
        }
        (Plane { normal: n1, offset: o1 }, Plane { normal: n2, offset: o2 }) => {
            match parallel(n1, n2) {
                None => return undecided(),
                Some(true) => {
                    // Et punkt på det første planet: n₁·o₁/|n₁|².
                    let scale = bin(BinaryOp::Div, o1, &dot(n1, n1));
                    let on: Vec<Expr> = n1.iter().map(|c| bin(BinaryOp::Mul, &scale, c)).collect();
                    point_plane(&on, n2, o2)
                }
                Some(false) => Expr::int(0),
            }
        }
        _ => return Ok(None),
    }))
}

/// Retningen en vektor eller linje har, og normalen til et plan.
fn direction(s: &Shape) -> Option<&[Expr]> {
    match s {
        Shape::Vector(v) => Some(v),
        Shape::Line { direction, .. } => Some(direction),
        _ => None,
    }
}

fn cosine(a: &[Expr], b: &[Expr]) -> Expr {
    let product = Expr::call("abs", vec![dot(a, b)]);
    bin(BinaryOp::Div, &product, &bin(BinaryOp::Mul, &magnitude(a), &magnitude(b)))
}

/// Vinkelen mellom to former i radianer. Mellom linjer og plan er den den spisse (`0` til `π/2`);
/// mellom to vektorer regnes den av tuppelregningen.
fn angle(a: &Shape, b: &Shape) -> Option<Expr> {
    use Shape::{Plane, Vector};
    if let (Vector(_), Vector(_)) = (a, b) {
        return None;
    }
    if let (Some(d1), Some(d2)) = (direction(a), direction(b)) {
        return Some(Expr::call("acos", vec![cosine(d1, d2)]));
    }
    match (a, b) {
        (Plane { normal: n1, .. }, Plane { normal: n2, .. }) => {
            Some(Expr::call("acos", vec![cosine(n1, n2)]))
        }
        (other, Plane { normal, .. }) | (Plane { normal, .. }, other) => {
            Some(Expr::call("asin", vec![cosine(direction(other)?, normal)]))
        }
        _ => None,
    }
}

fn tuple(v: &[Expr]) -> Expr {
    Expr::Tuple(v.to_vec())
}

/// Svaret på en romkommando på former skrevet rett ut, eller `None` når kallet ikke er en slik
/// kommando eller argumentene ikke er former vi kjenner.
pub fn command(name: &str, args: &[Expr]) -> Result<Option<Expr>> {
    let is = |op: Op| is_op(name, op);
    let measure = |op: MeasureOp| is(Op::Measure(op));
    let center =
        commands::named(name).any(|c| matches!(c.op, Op::Construction { tag: "Center", .. }));
    if measure(MeasureOp::Slope) {
        return match args {
            [arg] => slope(arg),
            _ => Ok(None),
        };
    }
    if !(measure(MeasureOp::Distance)
        || measure(MeasureOp::Angle)
        || measure(MeasureOp::Radius)
        || center)
    {
        return Ok(None);
    }
    // En linje med vilkår (`l: x = 1 når a ≠ 0`) måles uten dem, og svaret får dem med.
    let mut conditions = Vec::new();
    let bare: Vec<Expr> = args
        .iter()
        .map(|a| match a {
            Expr::Call { name, args: inner } if name == WHEN && !inner.is_empty() => {
                conditions.extend(inner[1..].iter().cloned());
                inner[0].clone()
            }
            other => other.clone(),
        })
        .collect();
    let lifted = if measure(MeasureOp::Distance) { lift_plane(&bare) } else { None };
    let args = lifted.as_deref().unwrap_or(&bare);
    let mut shapes = Vec::with_capacity(args.len());
    for a in args {
        match shape(a)? {
            Some(s) => shapes.push(s),
            None => return Ok(None),
        }
    }
    for s in &shapes {
        check_degenerate(s)?;
        if let Shape::Line { direction, .. } = s
            && let Some(c) = direction_condition(direction)?
        {
            conditions.push(c);
        }
    }
    let value = match shapes.as_slice() {
        [a, b] if measure(MeasureOp::Distance) => distance(a, b)?,
        [a, b] if measure(MeasureOp::Angle) => angle(a, b),
        [Shape::Sphere { radius_squared, .. } | Shape::Circle { radius_squared, .. }]
            if measure(MeasureOp::Radius) =>
        {
            Some(Expr::call("sqrt", vec![radius_squared.clone()]))
        }
        [Shape::Sphere { center, .. } | Shape::Circle { center, .. }] if center_command(name) => {
            Some(tuple(center))
        }
        _ => None,
    };
    let Some(value) = value else { return Ok(None) };
    // Avstanden forenkles her og ikke først av den som viser svaret, så også en definisjon
    // (`d(t) := Avstand((t, 3), m)`) får den korte formen (#83). En vinkel står urørt: i
    // gradmodus gjøres den om av kalleren.
    let value = if measure(MeasureOp::Distance) {
        exact(&value).and_then(|v| common_factor_out_of_abs(&v)).unwrap_or(value)
    } else {
        value
    };
    Ok(Some(with_conditions(value, conditions)))
}

/// Fellesfaktoren til leddene i en absoluttverdi satt foran den, så tallene inni blir hele uten
/// felles faktor: `|−2t − 6|` blir `2|t + 3|`, `|t/3 + 1|` blir `|t + 3|/3`. Bare i svarene her;
/// i kanonisk form ellers står `ln|2x + 4|` som skrevet.
fn common_factor_out_of_abs(e: &Expr) -> Result<Expr> {
    use num_integer::Integer;
    use num_rational::BigRational;
    use num_traits::{One, Signed, Zero};
    fn tidy(n: &Node) -> Node {
        let n = n.map(&mut tidy);
        let Node::Func(name, args) = &n else { return n };
        let (true, [Node::Add(terms)]) = (name == "abs", args.as_slice()) else { return n };
        let coefficients: Vec<BigRational> = terms.iter().map(|t| node::split_coeff(t).0).collect();
        let top = coefficients.iter().fold(num_bigint::BigInt::zero(), |g, c| g.gcd(c.numer()));
        let bottom = coefficients.iter().fold(num_bigint::BigInt::one(), |l, c| l.lcm(c.denom()));
        let mut factor = BigRational::new(top, bottom);
        if coefficients.iter().all(Signed::is_negative) {
            factor = -factor;
        }
        if factor.is_one() || factor.is_zero() {
            return n;
        }
        let inner = node::add(
            terms.iter().map(|t| node::mul(vec![node::num(factor.recip()), t.clone()])).collect(),
        );
        node::mul(vec![node::num(factor.abs()), node::func1("abs", inner)])
    }
    let node = crate::convert::from_expr(e)?;
    let tidied = tidy(&node);
    if tidied == node {
        return Ok(e.clone());
    }
    crate::convert::to_expr(&tidied)
}

/// Avstanden i planet mellom punkter og linjer skrevet med to koordinater regnes i rommet med
/// `z = 0`: punktene får `z = 0`, og en linje i planet (`Linje((1, 2), (3, 4))`, `y = 2x + 1`) er
/// en linje eller et plan der. `None` når ikke alle er slike former eller ingen av dem er en linje
/// (to punkter regnes av tuppelregningen).
fn lift_plane(args: &[Expr]) -> Option<Vec<Expr>> {
    let lift = |e: &Expr| match e {
        Expr::Tuple(v) if v.len() == 2 => {
            Some(Expr::Tuple(vec![v[0].clone(), v[1].clone(), Expr::int(0)]))
        }
        _ => None,
    };
    let mut any_line = false;
    let out = args
        .iter()
        .map(|a| match a {
            Expr::Tuple(_) => lift(a),
            Expr::Equation { .. } if !a.free_symbols().contains("z") => {
                any_line = true;
                Some(a.clone())
            }
            Expr::Call { name, args } if is_op(name, Op::Space(SpaceOp::Line)) => {
                any_line = true;
                let [from, to] = args.as_slice() else { return None };
                let to = match to {
                    Expr::Tuple(_) => lift(to)?,
                    other => match other.vector_items()? {
                        [x, y] => Expr::vector(vec![x.clone(), y.clone(), Expr::int(0)]),
                        _ => return None,
                    },
                };
                Some(Expr::call(name.clone(), vec![lift(from)?, to]))
            }
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    any_line.then_some(out)
}

/// Likningen til linjen gjennom to punkter i planet: `y = a x + b`, eller `x = k` når linjen er
/// loddrett. `None` når punktene faller sammen eller ikke har to koordinater.
pub fn plane_line(from: &Expr, to: &Expr) -> Result<Option<Expr>> {
    let (Expr::Tuple(p), Expr::Tuple(q)) = (from, to) else { return Ok(None) };
    if p.len() != 2 || q.len() != 2 {
        return Ok(None);
    }
    let run = exact(&bin(BinaryOp::Sub, &q[0], &p[0]))?;
    let rise = exact(&bin(BinaryOp::Sub, &q[1], &p[1]))?;
    // Med ukjente i `Δx` kan linjen være loddrett (`Linje((0, 0), (b, a))` med b = 0): da står
    // den på formen `Δx·(y − y₀) = Δy·(x − x₀)`, som gjelder for alle verdier (E61 (10)).
    if !run.free_symbols().is_empty() {
        let side = |d: &Expr, v: &str, at: &Expr| {
            exact(&bin(BinaryOp::Mul, d, &bin(BinaryOp::Sub, &Expr::symbol(v), at)))
        };
        return Ok(Some(Expr::equation(side(&run, "y", &p[1])?, side(&rise, "x", &p[0])?)));
    }
    if is_zero(&run) {
        if is_zero(&rise) {
            return Ok(None);
        }
        return Ok(Some(Expr::equation(Expr::symbol("x"), exact(&p[0])?)));
    }
    let slope = exact(&bin(BinaryOp::Div, &rise, &run))?;
    let x = Expr::symbol("x");
    let intercept = exact(&bin(BinaryOp::Sub, &p[1], &bin(BinaryOp::Mul, &slope, &p[0])))?;
    let right = exact(&bin(BinaryOp::Add, &bin(BinaryOp::Mul, &slope, &x), &intercept))?;
    Ok(Some(Expr::equation(Expr::symbol("y"), right)))
}

/// Likningen til linjen gjennom punktet `point` som er parallell med (eller står vinkelrett på,
/// `perpendicular`) linjen `line`: `Linje(A, B)` med to tallpar eller en lineær likning i `x` og
/// `y`. `None` når linjen ikke har en retning motoren kan lese eksakt (E121).
pub fn plane_line_beside(line: &Expr, point: &Expr, perpendicular: bool) -> Result<Option<Expr>> {
    let Expr::Tuple(p) = point else { return Ok(None) };
    if p.len() != 2 {
        return Ok(None);
    }
    // Retningen langs linjen, som (dx, dy).
    let along = match line {
        Expr::Call { name, args } if is_op(name, Op::Space(SpaceOp::Line)) => match args.as_slice()
        {
            [Expr::Tuple(a), Expr::Tuple(b)] if a.len() == 2 && b.len() == 2 => {
                (bin(BinaryOp::Sub, &b[0], &a[0]), bin(BinaryOp::Sub, &b[1], &a[1]))
            }
            _ => return Ok(None),
        },
        Expr::Equation { lhs, rhs } => {
            let free = line.free_symbols();
            if free.iter().any(|n| n != "x" && n != "y") {
                return Ok(None);
            }
            let difference = crate::expand(&bin(BinaryOp::Sub, lhs, rhs))?;
            let fx = exact(&crate::derivative(&difference, "x", 1)?)?;
            let fy = exact(&crate::derivative(&difference, "y", 1)?)?;
            if !(fx.free_symbols().is_empty() && fy.free_symbols().is_empty()) {
                return Ok(None);
            }
            (Expr::negate(fy), fx)
        }
        _ => return Ok(None),
    };
    let (dx, dy) = if perpendicular { (Expr::negate(along.1), along.0) } else { along };
    let to = Expr::Tuple(vec![bin(BinaryOp::Add, &p[0], &dx), bin(BinaryOp::Add, &p[1], &dy)]);
    plane_line(point, &to)
}

/// Stigningstallet til en linje i planet skrevet rett ut: `Linje((1, 2), (3, 8))`,
/// `Linje((1, 2), [2, 6])` eller en likning i `x` og `y` (`y = 3x - 1`, `2x + 4y = 8`).
fn slope(arg: &Expr) -> Result<Option<Expr>> {
    let pair = |e: &Expr| -> Option<Vec<Expr>> {
        match e {
            Expr::Tuple(v) if v.len() == 2 => Some(v.clone()),
            other => other.vector_items().filter(|v| v.len() == 2).map(<[Expr]>::to_vec),
        }
    };
    // En loddrett linje har ingen stigning (E61 (3)): si det i stedet for å la kallet stå.
    let vertical = || invalid(msg!("cas.slopeVertical"));
    let ratio = |rise: &Expr, run: &Expr| -> Result<Option<Expr>> {
        if is_zero(run) {
            return if is_zero(rise) { Ok(None) } else { vertical() };
        }
        Ok(Some(exact(&bin(BinaryOp::Div, rise, run))?))
    };
    let in_space = |e: &Expr| match e {
        Expr::Tuple(v) => v.len() == 3,
        other => other.vector_items().is_some_and(|v| v.len() == 3),
    };
    match arg {
        Expr::Call { name, args } if is_op(name, Op::Space(SpaceOp::Line)) => match args.as_slice()
        {
            [a, b] if in_space(a) || in_space(b) => invalid(msg!("cas.slopeSpace")),
            [a, b] => {
                let (Some(p), Some(q)) = (pair(a), pair(b)) else { return Ok(None) };
                if matches!(b, Expr::Tuple(_)) {
                    ratio(&bin(BinaryOp::Sub, &q[1], &p[1]), &bin(BinaryOp::Sub, &q[0], &p[0]))
                } else {
                    ratio(&q[1], &q[0])
                }
            }
            _ => Ok(None),
        },
        Expr::Equation { lhs, rhs } => {
            let free = arg.free_symbols();
            if free.contains("z") {
                return invalid(msg!("cas.slopeSpace"));
            }
            if !free.contains("y") {
                // `x = 1`: en loddrett linje, når likningen er lineær i x.
                let difference = crate::expand(&bin(BinaryOp::Sub, lhs, rhs))?;
                let fx = exact(&crate::derivative(&difference, "x", 1)?)?;
                let linear = free.contains("x") && fx.free_symbols().is_empty() && !is_zero(&fx);
                return if linear { vertical() } else { Ok(None) };
            }
            let difference = crate::expand(&bin(BinaryOp::Sub, lhs, rhs))?;
            let fx = exact(&crate::derivative(&difference, "x", 1)?)?;
            let fy = exact(&crate::derivative(&difference, "y", 1)?)?;
            let constant = |e: &Expr| {
                let free = e.free_symbols();
                !free.contains("x") && !free.contains("y")
            };
            if !constant(&fx) || !constant(&fy) {
                return Ok(None);
            }
            ratio(&Expr::negate(fx), &fy)
        }
        _ => Ok(None),
    }
}

fn center_command(name: &str) -> bool {
    commands::named(name).any(|c| matches!(c.op, Op::Construction { tag: "Center", .. }))
}

#[cfg(test)]
mod beside_tests {
    use super::*;

    fn line(text: &str, point: &str, perpendicular: bool) -> String {
        let (l, p) = (setika_expr::parse(text).unwrap(), setika_expr::parse(point).unwrap());
        setika_expr::to_text(&plane_line_beside(&l, &p, perpendicular).unwrap().unwrap())
    }

    /// E121: parallell og normal gjennom et punkt, fra en likning eller to punkter.
    #[test]
    fn a_line_beside_another_is_exact() {
        assert_eq!(line("y = 2/3*x + 1", "(1, 1)", false), "y = 2*x/3 + 1/3");
        assert_eq!(line("y = 2/3*x + 1", "(1, 1)", true), "y = 5/2 - 3*x/2");
        assert_eq!(line("Linje((0, 2), (3, 0))", "(0, 0)", false), "y = -2*x/3");
        assert_eq!(line("x = 2", "(1, 1)", false), "x = 1");
        assert_eq!(line("x = 2", "(1, 1)", true), "y = 1");
        assert_eq!(line("2x + 4y = 8", "(0, 0)", true), "y = 2*x");
    }
}
