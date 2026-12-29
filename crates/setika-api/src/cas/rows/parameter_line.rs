//! Parameterframstillingen til en linje: skrivemåtene som gjøres om til `Linje(…)` før raden regnes
//! (E98, D402), og meldingene når de ikke gir en linje. Eier ikke svaret (`figure_answer`).

use super::locals::Locals;
use super::reading::known_name;
use super::references::{placeholder, rewrite};
use super::source::is_substitute;
use crate::CasMode;
use crate::cas::parts::split_top;
use setika_expr::BinaryOp::{Add, Div, Mul, Sub};
use setika_expr::commands::{self, Op, Owner, SpaceOp, VectorOp, norwegian};
use setika_expr::{Expr, Message, UnaryOp, msg};
use setika_geo::{Construction, Dimension, ObjectKind};

/// Koordinatene i den rekkefølgen de står i et punkt.
const COORDINATES: [&str; 3] = ["x", "y", "z"];

/// En rad skrevet som parameterframstillingen til en linje.
#[derive(Debug, Clone)]
pub(super) struct ParameterLine {
    /// Raden slik den regnes: `Linje(P, v)`, med navnet eleven ga.
    pub line: Expr,
    /// Parameteren eleven skrev.
    pub parameter: String,
    /// Likningen eller likningssettet eleven skrev, uten navnet; `None` for `P + t*v`. Radene
    /// under kan sette inn en verdi for parameteren i den ([`with_equations`]).
    pub equation: Option<Expr>,
}

/// Hva en rad på formen til en parameterframstilling er.
pub(super) enum Reading {
    Line(Box<ParameterLine>),
    /// Parameteren er definert fra før, så raden gir ett punkt.
    Point(Message),
    /// De to sidene har ulikt antall koordinater, så likningen sier ingenting.
    Refused(Message),
}

/// `l: (1, -2, 3) + t*[2, 0, 1]` i rommet (og `(1, 2) + t*[1, 1]` i planet) er linjen gjennom
/// punktet med retningen, så den lages som `Linje((1, -2, 3), [2, 0, 1])` og kan tegnes og brukes i
/// skjæring, avstand og vinkel. Det samme gjelder framstillingen skrevet som likning (D402):
/// `(x, y, z) = P + t*v`, `X = P + t*v` og `{x = 1 + 2t, y = -2, z = 3 + t}`.
/// Uten navn blir raden linjen alene, og linjen får et automatisk navn som alle andre rader uten
/// navn som viser noe (`cas/names.rs`).
/// Punktet og retningen kan også være navn på et punkt og en vektor. `None` for alt annet: en
/// funksjon `r(t) := …` av parameteren, to parametre (et plan), et uttrykk som ikke er lineært i
/// parameteren, en koordinat som mangler, et punkt pluss en vektor uten parameter, og en rad med
/// `==`, som spør om noe stemmer. `text` er raden slik eleven skrev den.
pub(super) fn read(
    expr: &Expr,
    text: &str,
    mode: CasMode,
    c: &Construction,
    locals: &Locals,
) -> Option<Reading> {
    if text.contains("==") {
        return None;
    }
    let (name, value) = match expr {
        Expr::Assign { name, params: None, pieces } => match pieces.as_slice() {
            [piece] if piece.condition.is_none() => (Some(name), &piece.value),
            _ => return None,
        },
        Expr::Assign { .. } => return None,
        other => (None, other),
    };
    let known = |n: &str| {
        known_name(n, c, locals)
            || locals.context().is_variable(n)
            || locals.context().is_function(n)
    };
    let form = Form::new(c);
    if let Expr::Equation { lhs, rhs } = value
        && let (Some(left), Some(right)) = (coordinate_names(lhs), form.count(rhs))
        && left != right
    {
        let (left, right) = (left.to_string(), right.to_string());
        return Some(Reading::Refused(msg!("row.coordinateCount", left = left, right = right)));
    }
    let equation = form.right_side(value, &known);
    // En likning eleven ber om å løse eller skrive om, er en likning (`Løs` på raden).
    if equation.is_some() && !matches!(mode, CasMode::Exact | CasMode::Numeric | CasMode::Keep) {
        return None;
    }
    let right = equation.as_ref().unwrap_or(value);
    let point = |parameter: &str| {
        Some(Reading::Point(msg!("row.parameterDefined", name = parameter.to_owned())))
    };
    let line = |parameter: &str, base: Expr, direction: Expr| {
        let line = form.line(base, direction);
        Some(Reading::Line(Box::new(ParameterLine {
            line: match name {
                Some(name) => Expr::assign(name.clone(), None, line),
                None => line,
            },
            parameter: parameter.to_owned(),
            equation: equation.is_some().then(|| value.clone()),
        })))
    };
    if let Some((base, parameter, direction)) = form.point_and_step(right) {
        if base.mentions(parameter) || direction.mentions(parameter) {
            return None;
        }
        // `P := A + t*v` med en glider `t` er et punkt eleven kan flytte. Med kolon (`l: A + t*v`)
        // er raden skrevet som en linje.
        return match known(parameter) {
            true if equation.is_some() || (name.is_some() && !text.contains(":=")) => {
                point(parameter)
            }
            true => None,
            false => line(parameter, base.clone(), direction.clone()),
        };
    }
    equation.as_ref()?;
    let free = right.free_symbols();
    let unknown: Vec<&String> = free.iter().filter(|n| !known(n)).collect();
    match unknown.as_slice() {
        [parameter] => {
            let (base, direction) = form.linear(right, parameter)?;
            line(parameter, base, direction)
        }
        [] => free.iter().find(|n| form.linear(right, n).is_some()).and_then(|n| point(n)),
        _ => None,
    }
}

/// Er raden `l: X = …`? Den blir en linje når navnene i den er et punkt, en vektor og en ledig
/// parameter, så til da venter den på dem som en rad med `(x, y) = …`.
pub(super) fn waits(expr: &Expr) -> bool {
    matches!(expr, Expr::Assign { params: None, .. })
        && matches!(expr.assigned_value(), Some(Expr::Equation { lhs, .. })
            if matches!(&**lhs, Expr::Symbol(n) if !COORDINATES.contains(&n.as_str())))
}

/// Et punkt eller en vektor regnet ut koordinat for koordinat.
struct Coordinates {
    point: bool,
    items: Vec<Expr>,
}

/// Det som skiller en linje i planet fra en i rommet.
struct Form<'a> {
    c: &'a Construction,
    size: usize,
    point: ObjectKind,
    vector: ObjectKind,
}

impl<'a> Form<'a> {
    fn new(c: &'a Construction) -> Form<'a> {
        let (size, point, vector) = match c.dimension() {
            Dimension::Space => (3, ObjectKind::Point3, ObjectKind::Vector3),
            _ => (2, ObjectKind::Point, ObjectKind::Vector),
        };
        Form { c, size, point, vector }
    }

    fn is_object(&self, e: &Expr, kind: ObjectKind) -> bool {
        matches!(e, Expr::Symbol(s)
            if self.c.find(s).and_then(|id| self.c.get(id)).is_some_and(|o| o.kind == kind))
    }

    fn is_point(&self, e: &Expr) -> bool {
        matches!(e, Expr::Tuple(v) if v.len() == self.size) || self.is_object(e, self.point)
    }

    fn is_vector(&self, e: &Expr) -> bool {
        e.vector_items().is_some_and(|i| i.len() == self.size) || self.is_object(e, self.vector)
    }

    /// Høyresiden når `value` er en likning for punktene på linjen: `(x, y, z) = …`,
    /// `[x, y, z] = …`, `X = …` med et navn som ikke er definert, eller likningssettet med
    /// hver koordinat én gang (`{x = …, y = …, z = …}`, også i en annen rekkefølge).
    fn right_side(&self, value: &Expr, known: &dyn Fn(&str) -> bool) -> Option<Expr> {
        let coordinates = &COORDINATES[..self.size];
        let no_coordinate = |e: &Expr| COORDINATES.iter().all(|n| !e.mentions(n));
        match value {
            Expr::Equation { lhs, rhs } => {
                let points = match &**lhs {
                    Expr::Symbol(n) => {
                        !COORDINATES.contains(&n.as_str()) && !known(n) && !rhs.mentions(n)
                    }
                    other => coordinate_names(other) == Some(self.size),
                };
                (points && no_coordinate(rhs)).then(|| (**rhs).clone())
            }
            Expr::List(items) if items.len() == self.size => {
                let of = |name: &str| {
                    items.iter().find_map(|e| match e {
                        Expr::Equation { lhs, rhs } => {
                            matches!(&**lhs, Expr::Symbol(s) if s == name).then(|| (**rhs).clone())
                        }
                        _ => None,
                    })
                };
                let sides = coordinates.iter().map(|n| of(n)).collect::<Option<Vec<_>>>()?;
                sides.iter().all(no_coordinate).then_some(Expr::Tuple(sides))
            }
            _ => None,
        }
    }

    /// Antallet koordinater i et uttrykk av punkter og vektorer, når alle leddene har like mange.
    fn count(&self, value: &Expr) -> Option<usize> {
        if let Expr::Tuple(items) = value {
            return Some(items.len());
        }
        if let Some(items) = value.vector_items() {
            return Some(items.len());
        }
        if self.is_point(value) || self.is_vector(value) {
            return Some(self.size);
        }
        match value {
            Expr::Unary { op: UnaryOp::Neg, expr } => self.count(expr),
            Expr::Binary { op: Add | Sub, lhs, rhs } => {
                self.count(lhs).filter(|n| self.count(rhs) == Some(*n))
            }
            Expr::Binary { op: Mul, lhs, rhs } => self.count(lhs).xor(self.count(rhs)),
            Expr::Binary { op: Div, lhs, .. } => self.count(lhs),
            _ => None,
        }
    }

    /// Punktet, parameteren og retningen i `P + t*v`, `P + v*t` og `t*v + P`.
    fn point_and_step<'e>(&self, value: &'e Expr) -> Option<(&'e Expr, &'e String, &'e Expr)> {
        let Expr::Binary { op: Add, lhs, rhs } = value else { return None };
        let (base, step) = if self.is_point(lhs) { (&**lhs, &**rhs) } else { (&**rhs, &**lhs) };
        let Expr::Binary { op: Mul, lhs: a, rhs: b } = step else { return None };
        match (&**a, &**b) {
            (Expr::Symbol(t), v) | (v, Expr::Symbol(t))
                if self.is_point(base) && self.is_vector(v) =>
            {
                Some((base, t, v))
            }
            _ => None,
        }
    }

    /// Punktet for `parameter = 0` og retningen når hver koordinat i `value` er lineær i
    /// parameteren og minst én av dem endrer seg.
    fn linear(&self, value: &Expr, parameter: &str) -> Option<(Expr, Expr)> {
        let found = self.coordinates(value)?;
        let mut base = Vec::new();
        let mut direction = Vec::new();
        for item in &found.items {
            let (constant, slope) = linear_parts(item, parameter)?;
            base.push(constant.map_or_else(|| Expr::int(0), simple));
            direction.push(slope.map_or_else(|| Expr::int(0), simple));
        }
        let still = direction.iter().all(|e| *e == Expr::int(0));
        let vector =
            Expr::call(norwegian(Op::Vector(VectorOp::Position)), vec![Expr::Tuple(direction)]);
        (!still).then_some((Expr::Tuple(base), vector))
    }

    /// Koordinatene til et uttrykk satt sammen av punkter, vektorer og tall. `None` når det er
    /// noe annet, også to punkter lagt sammen og en vektor med feil antall koordinater.
    fn coordinates(&self, value: &Expr) -> Option<Coordinates> {
        let each = |v: Coordinates, f: &dyn Fn(Expr) -> Expr| Coordinates {
            point: v.point,
            items: v.items.into_iter().map(f).collect(),
        };
        let pairs = |a: Coordinates, b: Coordinates, op| {
            let items = a.items.into_iter().zip(b.items);
            items.map(|(a, b)| Expr::binary(op, a, b)).collect()
        };
        if let Expr::Tuple(items) = value {
            return (items.len() == self.size)
                .then(|| Coordinates { point: true, items: items.clone() });
        }
        if let Some(items) = value.vector_items() {
            return (items.len() == self.size)
                .then(|| Coordinates { point: false, items: items.to_vec() });
        }
        let point = self.is_object(value, self.point);
        if point || self.is_object(value, self.vector) {
            let of = |n: &&str| Expr::call(*n, vec![value.clone()]);
            return Some(Coordinates {
                point,
                items: COORDINATES[..self.size].iter().map(of).collect(),
            });
        }
        match value {
            // `Vektor(A, B)`: fra `A` til `B`.
            Expr::Call { name, args } if between_points(name) => {
                let [from, to] = args.as_slice() else { return None };
                let (from, to) = (self.coordinates(from)?, self.coordinates(to)?);
                (from.point && to.point)
                    .then(|| Coordinates { point: false, items: pairs(to, from, Sub) })
            }
            Expr::Unary { op: UnaryOp::Neg, expr } => {
                let v = self.coordinates(expr).filter(|v| !v.point)?;
                Some(each(v, &Expr::negate))
            }
            Expr::Binary { op: op @ (Add | Sub), lhs, rhs } => {
                let (a, b) = (self.coordinates(lhs)?, self.coordinates(rhs)?);
                if b.point && (a.point || *op == Sub) {
                    return None;
                }
                Some(Coordinates { point: a.point || b.point, items: pairs(a, b, *op) })
            }
            Expr::Binary { op: op @ (Mul | Div), lhs, rhs } => {
                let (v, number) = match (self.coordinates(lhs), op) {
                    (Some(v), _) => (v, rhs),
                    (None, Mul) => (self.coordinates(rhs)?, lhs),
                    _ => return None,
                };
                if v.point || self.coordinates(number).is_some() {
                    return None;
                }
                Some(each(v, &|e| Expr::binary(*op, e, (**number).clone())))
            }
            _ => None,
        }
    }

    /// `Linje(P, v)` i rommet. Planets linjeobjekt går gjennom to punkter, så der blir retningen
    /// punktet `P + v`.
    fn line(&self, base: Expr, direction: Expr) -> Expr {
        let through = match self.size {
            3 => direction,
            _ => match (&base, direction.vector_items()) {
                (Expr::Tuple(p), Some(v)) => {
                    let sum = |(a, b): (&Expr, &Expr)| {
                        let s = Expr::binary(Add, a.clone(), b.clone());
                        setika_cas::simplify(&s).unwrap_or(s)
                    };
                    Expr::Tuple(p.iter().zip(v).map(sum).collect())
                }
                _ => Expr::binary(Add, base.clone(), direction),
            },
        };
        Expr::call(norwegian(Op::Space(SpaceOp::Line)), vec![base, through])
    }
}

/// Antallet koordinater når `e` er `(x, y)`, `(x, y, z)` eller det samme som vektor.
fn coordinate_names(e: &Expr) -> Option<usize> {
    let items = match e {
        Expr::Tuple(items) => items,
        other => other.vector_items()?,
    };
    (matches!(items.len(), 2 | 3)
        && items.iter().zip(COORDINATES).all(|(e, n)| matches!(e, Expr::Symbol(s) if s == n)))
    .then_some(items.len())
}

/// Uttrykket forenklet. Et desimaltall eleven skrev, står, så linjen vises med desimaltall (D45).
fn simple(e: Expr) -> Expr {
    match setika_cas::has_decimal(&e) {
        true => e,
        false => setika_cas::simplify(&e).unwrap_or(e),
    }
}

/// Er `name` kommandoen som gir vektoren mellom to punkter?
fn between_points(name: &str) -> bool {
    commands::named(name).any(|r| r.op == Op::Space(SpaceOp::Vector))
}

/// `e = a + b·t` som `(a, b)`, der et ledd som er null, er `None`. Bare når uttrykket er skrevet
/// lineært i `t`: et uttrykk som blir lineært først når det regnes ut (`t^2/t`), er ikke definert
/// for alle verdier av `t`.
fn linear_parts(e: &Expr, t: &str) -> Option<(Option<Expr>, Option<Expr>)> {
    let sum = |op, a: Option<Expr>, b: Option<Expr>| match (a, b) {
        (a, None) => a,
        (None, Some(b)) if op == Sub => Some(Expr::negate(b)),
        (None, b) => b,
        (Some(a), Some(b)) => Some(Expr::binary(op, a, b)),
    };
    if !e.mentions(t) {
        return Some((Some(e.clone()), None));
    }
    match e {
        Expr::Symbol(_) => Some((None, Some(Expr::int(1)))),
        Expr::Unary { op: UnaryOp::Neg, expr } => {
            let (a, b) = linear_parts(expr, t)?;
            Some((a.map(Expr::negate), b.map(Expr::negate)))
        }
        Expr::Binary { op: op @ (Add | Sub), lhs, rhs } => {
            let ((a, b), (p, q)) = (linear_parts(lhs, t)?, linear_parts(rhs, t)?);
            Some((sum(*op, a, p), sum(*op, b, q)))
        }
        Expr::Binary { op: op @ (Mul | Div), lhs, rhs } => {
            let (inner, number) = match (lhs.mentions(t), op) {
                (true, _) if !rhs.mentions(t) => (lhs, rhs),
                (false, Mul) => (rhs, lhs),
                _ => return None,
            };
            let (a, b) = linear_parts(inner, t)?;
            let scaled = |e| Expr::binary(*op, e, (**number).clone());
            Some((a.map(scaled), b.map(scaled)))
        }
        _ => None,
    }
}

/// Er `value` skrevet på formen til en parameterframstilling (`P + t*v`, `(x, y) = …`, `X = …`,
/// `{x = …, y = …}`)? Spør bare om en rad som har gitt en linje; `y = 2x + 1` er ikke en.
pub(crate) fn is_form(value: &Expr) -> bool {
    match value {
        Expr::Binary { op: Add, .. } | Expr::List(_) => true,
        Expr::Equation { lhs, .. } => match &**lhs {
            Expr::Symbol(n) => !COORDINATES.contains(&n.as_str()),
            other => coordinate_names(other).is_some(),
        },
        _ => false,
    }
}

/// Navnene i høyresiden av en parameterframstilling: koordinatene og `X` på venstre side er ikke
/// parameteren.
pub(crate) fn symbols_right(value: &Expr) -> std::collections::BTreeSet<String> {
    match value {
        Expr::Equation { rhs, .. } => rhs.free_symbols(),
        Expr::List(items) => items.iter().flat_map(symbols_right).collect(),
        other => other.free_symbols(),
    }
}

/// Hva eleven skal skrive når komma i en parameterframstilling gir en syntaksfeil: likningene uten
/// klammer (`x = 1 + t, y = 2, z = 3 - t`), eller en definisjonsmengde etter linjen
/// (`l: (x, y) = (1, 2) + t*[1, 3], 0 <= t <= 2`). Det siste er en vektorfunksjon, som tegnes og kan
/// brukes videre med definisjonsmengden. Meldingen har hele raden rettet i `suggestion`. `None` når
/// teksten er noe annet.
pub(super) fn with_commas(text: &str, c: &Construction, locals: &Locals) -> Option<Message> {
    let parse = |t: &str| setika_expr::parse_with(t, locals.context()).ok();
    // `l:` eller `l :=` foran.
    let (name, body) = match text.split_once(':') {
        Some((name, body)) => (Some(name.trim()), body.strip_prefix('=').unwrap_or(body)),
        None => (None, text),
    };
    if name.is_some_and(|n| !matches!(parse(n), Some(Expr::Symbol(_)))) {
        return None;
    }
    let mut parts: Vec<&str> = split_top(body, ",").into_iter().map(str::trim).collect();
    let domain = parts.last().copied().filter(|p| {
        parse(p).is_some_and(|e| commands::is_condition(&e) && e.free_symbols().len() == 1)
    });
    if domain.is_some() {
        parts.pop();
    }
    let size = Form::new(c).size;
    let braced = match parts.as_slice() {
        [one] if domain.is_some() => (*one).to_owned(),
        many if many.len() == size => format!("{{{}}}", many.join(", ")),
        _ => return None,
    };
    let value = parse(&braced)?;
    let Some(domain) = domain else {
        let line = read(&value, &braced, CasMode::Exact, c, locals)?;
        let suggestion = match name {
            Some(name) => format!("{name}: {braced}"),
            None => braced,
        };
        return matches!(line, Reading::Line(_) | Reading::Point(_))
            .then(|| msg!("row.parameterBraces", suggestion = suggestion));
    };
    let parameter = parse(domain)?.free_symbols().into_iter().next()?;
    let known = |n: &str| known_name(n, c, locals) || locals.context().is_variable(n);
    let form = Form::new(c);
    let right = form.right_side(&value, &|n| known(n));
    form.linear(right.as_ref().unwrap_or(&value), &parameter)?;
    let written = match &value {
        Expr::Equation { .. } => braced.split_once('=')?.1.trim().to_owned(),
        Expr::List(_) => {
            let sides = split_top(braced.trim().strip_prefix('{')?.strip_suffix('}')?, ",");
            let side = |n: &&str| {
                sides.iter().find_map(|s| {
                    let (left, right) = s.split_once('=')?;
                    (left.trim() == *n).then(|| right.trim())
                })
            };
            let ordered = COORDINATES[..size].iter().map(side).collect::<Option<Vec<_>>>()?;
            format!("({})", ordered.join(", "))
        }
        _ => braced,
    };
    let name = match name {
        Some(name) => name,
        None => ["r", "s", "p", "q"].into_iter().find(|n| *n != parameter && !known(n))?,
    };
    let suggestion = format!("{name}({parameter}) := {written}, {domain}");
    Some(msg!("row.parameterDomain", suggestion = suggestion))
}

/// `expr` med likningen eleven skrev, i stedet for linjen `l` (eller `$n`), der en figur ikke kan
/// stå. `Bytt(l; t = 2)` gir punktet for `t = 2`, og `Løs($1)` får likningene; et mål og en
/// konstruksjon (`Skjæring(l, z = 5)`) får linjen. Navnet på en linje i planet er likningen i x og y
/// (D376), så der gjelder det bare `Bytt`. `equation` slår opp navnet.
pub(super) fn with_equations(
    expr: &Expr,
    space: bool,
    equation: &dyn Fn(&str) -> Option<Expr>,
) -> Expr {
    let insert = |e: &Expr| match e {
        Expr::Symbol(name) => equation(name),
        _ => None,
    };
    let figure = |name: &str| {
        commands::named(name).any(|r| {
            matches!(
                r.owner(),
                Owner::Construction | Owner::Space | Owner::Measure | Owner::Vector | Owner::Action
            )
        })
    };
    rewrite(expr, &|e| match e {
        Expr::Call { name, args } if is_substitute(name) => {
            let [first, rest @ ..] = args.as_slice() else { return None };
            let first = insert(first)?;
            Some(Expr::call(name, std::iter::once(first).chain(rest.iter().cloned()).collect()))
        }
        Expr::Call { name, .. } if figure(name) => Some(e.clone()),
        Expr::Symbol(name) if space || placeholder(name).is_some() => insert(e),
        _ => None,
    })
}
