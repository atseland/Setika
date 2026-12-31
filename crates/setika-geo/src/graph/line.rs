//! Den rette linjen i en skjæring: likningen med tallene, punktene og linjene slik de er skrevet, og det
//! som gjelder når bare flyttallene i figuren er kjent.
//!
//! En berøring er en dobbeltrot, og den finnes bare med de eksakte tallene: med `1/9` avrundet går linjen
//! like utenfor eller inn i kurven (#277).

use super::answer::Answer;
use super::features::straight;
use super::intersect::{
    LINE_DEPTH, argument_id, exact_equation, exact_equation_within, given_point, replace_symbol,
    replace_y, short, square, zero_side,
};
use super::moved;
use crate::construction::{GeoObject, State};
use crate::geom::Point2;
use crate::search;
use crate::space::exact::{worked_out, written};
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
/// berører hverandre: noen få avrundinger i siste siffer. En avstand flyttallene kan se, er ingen
/// berøring (#278).
const TOUCH: f64 = 8.0 * f64::EPSILON;

/// Svaret der linjen bare er kjent i flyttall: et sted der differansen snur og er null så nær som
/// flyttallene kan si, er ett punkt med ≈ og merknaden om at det kan være flere, ikke to punkter
/// eller ingen.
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
    let touching = Answer { approximate: true, ..Answer::of(touches.clone()) };
    Answer { incomplete: true, ..Answer::together([rest, touching]) }
}

/// Linjen, linjestykket eller strålen fra det den er laget av, når det er gitt eksakt: to punkter, en
/// linje og et punkt, eller en linje som er speilet eller forskjøvet.
pub(super) fn exact_line(state: &State, line: &GeoObject, depth: u32) -> Option<Expr> {
    use Definition as D;
    if let Some((scratch, of, moved)) = moved::origin(state, line, depth) {
        // Et punkt er på bildet når det tilsvarende punktet er på originalen.
        let [a, b, c] = line_coefficients(&scratch, of, depth.checked_sub(1)?)?;
        let [x, y] = moved.back().image(&["x", "y"].map(Expr::symbol));
        return Some(add(add(mul(a, x), mul(b, y)), c));
    }
    let mut scratch = state.draft();
    let (tool, ids) = match &line.definition {
        D::LineThrough { a, b } | D::Segment { a, b } | D::Ray { start: a, through: b } => {
            ("LineThrough", vec![*a, *b])
        }
        D::Parallel { line, point } => ("Parallel", vec![*line, *point]),
        D::Perpendicular { line, point } => ("Perpendicular", vec![*line, *point]),
        D::PerpendicularBisector { a, b } => ("PerpendicularBisector", vec![*a, *b]),
        D::SegmentBisector { segment } => ("SegmentBisector", vec![*segment]),
        D::Inline(d) => {
            let known = [
                "LineThrough",
                "Segment",
                "Ray",
                "Parallel",
                "Perpendicular",
                "PerpendicularBisector",
                "SegmentBisector",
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
        _ => return None,
    })
}

/// Vektoren mellom to punkter som er gitt eksakt, slik den er skrevet, eller som bilde av en annen.
/// Bildet kan bygge på `depth` andre bilder.
pub(super) fn exact_vector(state: &State, id: ObjectId, depth: u32) -> Option<[Expr; 2]> {
    let object = state.objects.get(&id)?;
    if let Some((scratch, of, moved)) = moved::origin(state, object, depth) {
        // En vektor er en retning og en lengde, så bare forskjellen mellom endepunktene flyttes.
        let vector = exact_vector(&scratch, of, depth.checked_sub(1)?)?;
        let ([x, y], [ox, oy]) = (moved.image(&vector), moved.image(&[0, 0].map(Expr::int)));
        return Some([worked_out(&sub(x, ox))?, worked_out(&sub(y, oy))?]);
    }
    let (from, to) = match &object.definition {
        Definition::Vector { from, to } => (given_point(state, *from)?, given_point(state, *to)?),
        // `Vektor((0, 0), (2, 1))`
        Definition::Inline(d) if d.tool() == "Vector" => {
            let [from, to] = d.arguments() else { return None };
            let mut scratch = state.draft();
            let mut id = |e: &Expr| argument_id(&mut scratch, e);
            let (from, to) = (id(from)?, id(to)?);
            (given_point(&scratch, from)?, given_point(&scratch, to)?)
        }
        Definition::Expression(e) => {
            let written = written(state, e)?;
            // `2u + v` er et regnestykke med vektorer.
            let items = crate::vectors::computed(state, &written)?;
            let [x, y] = <[Expr; 2]>::try_from(items).ok()?;
            let known = x.free_symbols().is_empty() && y.free_symbols().is_empty();
            return known.then_some([x, y]);
        }
        _ => return None,
    };
    let ([ax, ay], [bx, by]) = (from, to);
    Some([sub(bx, ax), sub(by, ay)])
}

/// Punktene i vinkelen `line` halverer.
fn angle_corners(line: &GeoObject) -> Option<(ObjectId, ObjectId, ObjectId)> {
    match line.definition {
        Definition::AngleBisector { a, vertex, c } => Some((a, vertex, c)),
        _ => None,
    }
}

/// Retningen til linjen, linjestykket, strålen eller vektoren `id`, eller stedsvektoren til punktet, når
/// den er gitt eksakt: ingen av tallene er rundet av underveis.
pub(crate) fn exact_direction(state: &State, id: ObjectId) -> Option<[Expr; 2]> {
    let object = state.objects.get(&id)?;
    let [x, y] = match &object.value {
        GeoValue::Point(_) => given_point(state, id),
        GeoValue::Vector { .. } => exact_vector(state, id, LINE_DEPTH),
        _ if angle_corners(object).is_some() => {
            let (a, vertex, c) = angle_corners(object)?;
            // Summen av enhetsvektorene langs vinkelbeina.
            let [p, q, r] = [a, vertex, c].map(|id| given_point(state, id));
            let ([ax, ay], [vx, vy], [cx, cy]) = (p?, q?, r?);
            let unit = |x: Expr, y: Expr| {
                let length = add(square(x.clone()), square(y.clone()));
                let length = Expr::call("sqrt", vec![length]);
                [x, y].map(|v| Expr::binary(BinaryOp::Div, v, length.clone()))
            };
            let [ux, uy] = unit(sub(ax, vx.clone()), sub(ay, vy.clone()));
            let [wx, wy] = unit(sub(cx, vx), sub(cy, vy));
            Some([add(ux, wx), add(uy, wy)])
        }
        _ => {
            let typed =
                object.effective_expr().and_then(|e| written(state, e)).and_then(|e| zero_side(&e));
            let equation = typed.or_else(|| exact_equation(state, id))?;
            let [a, b, _] = coefficients_in(&equation, worked_out)?;
            Some([b, Expr::negate(a)])
        }
    }?;
    Some([worked_out(&x)?, worked_out(&y)?])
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

/// `[a, b, c]` når `e` er `a·x + b·y + c`.
fn coefficients_in(e: &Expr, simplify: impl Fn(&Expr) -> Option<Expr>) -> Option<[Expr; 3]> {
    let at = |x, y| {
        let e = replace_y(&replace_symbol(e, "x", &Expr::int(x)), &Expr::int(y));
        simplify(&e)
    };
    let (c, a, b) = (at(0, 0)?, at(1, 0)?, at(0, 1)?);
    Some([sub(a, c.clone()), sub(b, c.clone()), c])
}

/// `[a, b, c]` i `a·x + b·y + c = 0` for linjen `id`: fra likningen slik den er skrevet, og ellers
/// fra tallene i figuren når de kan være skrevet av eleven ([`short`]).
pub(super) fn line_coefficients(state: &State, id: ObjectId, depth: u32) -> Option<[Expr; 3]> {
    let line = state.objects.get(&id)?.value.as_linear()?;
    let simplify = |e: &Expr| setika_cas::simplify(e).ok();
    if let Some(found) =
        exact_equation_within(state, id, depth).and_then(|e| coefficients_in(&e, simplify))
    {
        return Some(found);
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
