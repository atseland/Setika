//! Den rette linjen i en skjæring: likningen med tallene, punktene og linjene slik de er skrevet, og det
//! som gjelder når bare flyttallene i figuren er kjent.
//!
//! En berøring er en dobbeltrot, og den finnes bare med de eksakte tallene: med `1/9` avrundet går linjen
//! like utenfor eller inn i kurven (#277).

use super::answer::Answer;
use super::features::straight;
use super::intersect::{
    argument_id, exact_equation, exact_equation_within, given_point, replace_symbol, replace_y,
    short, square,
};
use crate::construction::{GeoObject, State};
use crate::geom::Point2;
use crate::search;
use crate::{Definition, GeoValue, ObjectId};
use setika_cas::Wanted;
use setika_expr::{BinaryOp, Expr, eval_f64};

fn sub(a: Expr, b: Expr) -> Expr {
    Expr::binary(BinaryOp::Sub, a, b)
}

fn add(a: Expr, b: Expr) -> Expr {
    Expr::binary(BinaryOp::Add, a, b)
}

fn mul(a: Expr, b: Expr) -> Expr {
    Expr::binary(BinaryOp::Mul, a, b)
}

/// Linjen som `y` uttrykt i `x`, og om tallene er de eksakte. Ellers er de `slope·x + at_zero`, som er
/// flyttallene i figuren. Alle søk der en linje møter en graf, leser den her.
pub(super) fn line_in_x(
    state: &State,
    line: &GeoObject,
    slope: f64,
    at_zero: f64,
) -> (Option<Expr>, bool) {
    let exact =
        written_line(state, line).or_else(|| solved(&exact_equation(state, line.id)?, "y", "x"));
    match exact {
        Some(exact) => (Some(exact), true),
        None => (straight(slope, at_zero), false),
    }
}

/// Høyresiden i linjen `y = a·x + b` slik den er skrevet, når den bare har tall og `x`.
pub(super) fn written_line(state: &State, line: &GeoObject) -> Option<Expr> {
    let lookup = crate::symbolic::StateLookup(state);
    let written = crate::symbolic::expand(line.effective_expr()?, &lookup).ok()?;
    crate::expression::explicit_graph(&written)
        .filter(|e| e.free_symbols().iter().all(|s| s == "x"))
        .cloned()
}

/// Hvor nær linjen en graf kan ha et vendepunkt i avstanden uten at flyttallene i linjen avgjør om de
/// berører hverandre.
const TOUCH: f64 = 1e-12;

/// Svaret der linjen bare er kjent i flyttall: et sted der differansen snur og er null så nær som
/// flyttallene kan si, er ett berøringspunkt med ≈, ikke to punkter eller ingen.
pub(super) fn touches_settled(
    state: &State,
    found: Answer,
    differences: Vec<Expr>,
    range: Option<(f64, f64)>,
    f: &dyn Fn(f64) -> f64,
) -> Answer {
    if found.everywhere || found.stretch.is_some() {
        return found;
    }
    let mut touches = Vec::new();
    for difference in differences {
        for wanted in [Wanted::Extrema, Wanted::Terraces] {
            let turns = search::points(state, wanted, difference.clone(), range);
            for turn in turns.into_iter().flat_map(|t| t.points) {
                let p = Point2::new(turn.x, f(turn.x));
                if p.is_finite() && turn.y.abs() <= TOUCH * (1.0 + p.norm()) {
                    touches.push(p);
                }
            }
        }
    }
    if touches.is_empty() {
        return found;
    }
    let near = |p: &Point2| touches.iter().any(|t| (t.x - p.x).abs() <= 1e-5 * (1.0 + t.x.abs()));
    let rest = found.filtered(|p| !near(p));
    let incomplete = rest.incomplete;
    let touching = Answer { approximate: true, ..Answer::of(touches.clone()) };
    Answer { incomplete, ..Answer::together([rest, touching]) }
}

/// Linjen, linjestykket eller strålen fra det den er laget av, når det er gitt eksakt: to punkter, en
/// linje og et punkt, eller en linje som er speilet eller forskjøvet.
pub(super) fn exact_line(state: &State, line: &GeoObject, depth: u32) -> Option<Expr> {
    use Definition as D;
    let mut scratch = state.draft();
    let (tool, ids) = match &line.definition {
        D::LineThrough { a, b } | D::Segment { a, b } | D::Ray { start: a, through: b } => {
            ("LineThrough", vec![*a, *b])
        }
        D::Parallel { line, point } => ("Parallel", vec![*line, *point]),
        D::Perpendicular { line, point } => ("Perpendicular", vec![*line, *point]),
        D::PerpendicularBisector { a, b } => ("PerpendicularBisector", vec![*a, *b]),
        D::SegmentBisector { segment } => ("SegmentBisector", vec![*segment]),
        D::Reflect { object, mirror } => ("Reflect", vec![*object, *mirror]),
        D::Translate { object, vector } => ("Translate", vec![*object, *vector]),
        D::Inline(d) => {
            let known = [
                "LineThrough",
                "Segment",
                "Ray",
                "Parallel",
                "Perpendicular",
                "PerpendicularBisector",
                "SegmentBisector",
                "Reflect",
                "Translate",
            ];
            let tool = known.into_iter().find(|tool| *tool == d.tool())?;
            let ids = d.arguments().iter().map(|e| argument_id(&mut scratch, e));
            (tool, ids.collect::<Option<_>>()?)
        }
        _ => return None,
    };
    built(&scratch, tool, &ids, depth.checked_sub(1)?)
}

/// Likningen (venstre side, lik null) til linjen verktøyet lager av objektene.
fn built(state: &State, tool: &str, ids: &[ObjectId], depth: u32) -> Option<Expr> {
    let point = |id| given_point(state, id);
    let line = |id| line_coefficients(state, id, depth);
    let [x, y] = ["x", "y"].map(Expr::symbol);
    let through = |a: Expr, b: Expr, [px, py]: [Expr; 2]| {
        add(mul(a, sub(x.clone(), px)), mul(b, sub(y.clone(), py)))
    };
    // Punktene like langt fra `p` og `q`: |P − q|² − |P − p|² = 0.
    let bisector = |[px, py]: [Expr; 2], [qx, qy]: [Expr; 2]| {
        let twice = |d| mul(Expr::int(2), d);
        let level = |x: &Expr, y: &Expr| add(square(x.clone()), square(y.clone()));
        let across = add(
            mul(twice(sub(qx.clone(), px.clone())), x.clone()),
            mul(twice(sub(qy.clone(), py.clone())), y.clone()),
        );
        sub(across, sub(level(&qx, &qy), level(&px, &py)))
    };
    Some(match (tool, ids) {
        ("LineThrough" | "Segment" | "Ray", &[a, b]) => {
            let ([x1, y1], [x2, y2]) = (point(a)?, point(b)?);
            through(sub(y1.clone(), y2), sub(x2, x1.clone()), [x1, y1])
        }
        ("Parallel", &[l, p]) => {
            let [a, b, _] = line(l)?;
            through(a, b, point(p)?)
        }
        ("Perpendicular", &[l, p]) => {
            let [a, b, _] = line(l)?;
            through(b, Expr::negate(a), point(p)?)
        }
        ("PerpendicularBisector", &[a, b]) => bisector(point(a)?, point(b)?),
        ("SegmentBisector", &[s]) => match &state.objects.get(&s)?.definition {
            Definition::Segment { a, b } => bisector(point(*a)?, point(*b)?),
            _ => return None,
        },
        ("Reflect", &[l, mirror]) => {
            // Et punkt er på bildet når speilbildet av det er på linjen.
            let [a, b, c] = line(l)?;
            let (ix, iy) = match &state.objects.get(&mirror)?.value {
                GeoValue::Point(_) => {
                    let [mx, my] = point(mirror)?;
                    let twice = |m, p| sub(mul(Expr::int(2), m), p);
                    (twice(mx, x.clone()), twice(my, y.clone()))
                }
                _ => {
                    let [p, q, r] = line(mirror)?;
                    let level = add(add(mul(p.clone(), x.clone()), mul(q.clone(), y.clone())), r);
                    let size = add(square(p.clone()), square(q.clone()));
                    let t = Expr::binary(BinaryOp::Div, mul(Expr::int(2), level), size);
                    (sub(x.clone(), mul(t.clone(), p)), sub(y.clone(), mul(t, q)))
                }
            };
            add(add(mul(a, ix), mul(b, iy)), c)
        }
        ("Translate", &[l, vector]) => {
            let ([a, b, c], [vx, vy]) = (line(l)?, exact_vector(state, vector)?);
            add(add(mul(a, sub(x.clone(), vx)), mul(b, sub(y.clone(), vy))), c)
        }
        _ => return None,
    })
}

/// Vektoren mellom to punkter som er gitt eksakt, eller slik den er skrevet.
fn exact_vector(state: &State, id: ObjectId) -> Option<[Expr; 2]> {
    let object = state.objects.get(&id)?;
    let (from, to) = match &object.definition {
        Definition::Vector { from, to } => (given_point(state, *from)?, given_point(state, *to)?),
        Definition::Expression(e) => {
            let written = crate::symbolic::expand(e, &crate::symbolic::StateLookup(state)).ok()?;
            let [x, y] = <[Expr; 2]>::try_from(written.vector_items()?.to_vec()).ok()?;
            let known = x.free_symbols().is_empty() && y.free_symbols().is_empty();
            return known.then_some([x, y]);
        }
        _ => return None,
    };
    let ([ax, ay], [bx, by]) = (from, to);
    Some([sub(bx, ax), sub(by, ay)])
}

/// `name` som et uttrykk i `other`, fra den lineære likningen `line = 0`.
pub(super) fn solved(line: &Expr, name: &str, other: &str) -> Option<Expr> {
    let at = |v: i64| crate::symbolic::substitute(line, &[(name.into(), Expr::int(v))]);
    let sub = |a, b| Expr::binary(BinaryOp::Sub, a, b);
    let slope = crate::symbolic::substitute(&sub(at(1), at(0)), &[(other.into(), Expr::int(0))]);
    let steep = eval_f64(&slope, &setika_expr::EmptyEnv).ok()?;
    (steep.is_finite() && steep != 0.0)
        .then(|| Expr::negate(Expr::binary(BinaryOp::Div, at(0), slope)))
}

/// `[a, b, c]` i `a·x + b·y + c = 0` for linjen `id`: fra likningen slik den er skrevet, og ellers
/// fra tallene i figuren når de kan være skrevet av eleven ([`short`]).
pub(super) fn line_coefficients(state: &State, id: ObjectId, depth: u32) -> Option<[Expr; 3]> {
    let line = state.objects.get(&id)?.value.as_linear()?;
    if let Some(e) = exact_equation_within(state, id, depth) {
        let at = |x, y| {
            setika_cas::simplify(&replace_y(&replace_symbol(&e, "x", &Expr::int(x)), &Expr::int(y)))
        };
        if let (Ok(c), Ok(a), Ok(b)) = (at(0, 0), at(1, 0), at(0, 1)) {
            return Some([sub(a, c.clone()), sub(b, c.clone()), c]);
        }
    }
    let (o, u) = (line.origin, line.dir);
    if ![o.x, o.y, u.x, u.y].into_iter().all(short) {
        return None;
    }
    let num = |n| crate::construction::literal(n).ok();
    let (a, b) = (num(u.y)?, Expr::negate(num(u.x)?));
    let c = sub(mul(num(u.x)?, num(o.y)?), mul(num(u.y)?, num(o.x)?));
    Some([a, b, c])
}
