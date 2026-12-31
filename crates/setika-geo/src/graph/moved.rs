//! Speiling, forskyvning, rotasjon og forstørring med tallene slik de er skrevet, så et bilde av en
//! linje, et kjeglesnitt eller et punkt har en eksakt likning når originalen har det (#278).

use super::intersect::{argument_id, given_point, square};
use super::line::{exact_vector, line_coefficients};
use crate::construction::{GeoObject, State};
use crate::{Definition, GeoValue, ObjectId, angles};
use setika_expr::{BinaryOp, Expr, UnaryOp};

fn op(op: BinaryOp, a: &Expr, b: &Expr) -> Expr {
    Expr::binary(op, a.clone(), b.clone())
}

/// Avbildningen, med eksakte tall.
pub(super) enum Move {
    Point([Expr; 2]),
    /// Speilet i `a·x + b·y + c = 0`.
    Line([Expr; 3]),
    Shift([Expr; 2]),
    /// Dreid om `center` med vinkelen som har denne cosinus og sinus.
    Turn {
        center: [Expr; 2],
        cos: Expr,
        sin: Expr,
    },
    Scale {
        center: [Expr; 2],
        factor: Expr,
    },
}

impl Move {
    /// Bildet av punktet.
    pub(super) fn image(&self, p: &[Expr; 2]) -> [Expr; 2] {
        use BinaryOp::{Add, Div, Mul, Sub};
        let [x, y] = p;
        match self {
            Move::Point([mx, my]) => {
                let twice = |m: &Expr, v: &Expr| op(Sub, &op(Mul, &Expr::int(2), m), v);
                [twice(mx, x), twice(my, y)]
            }
            Move::Line([a, b, c]) => {
                // P − 2·(a·x + b·y + c)/(a² + b²)·(a, b)
                let level = op(Add, &op(Add, &op(Mul, a, x), &op(Mul, b, y)), c);
                let norm = op(Add, &square(a.clone()), &square(b.clone()));
                let t = op(Div, &op(Mul, &Expr::int(2), &level), &norm);
                [op(Sub, x, &op(Mul, &t, a)), op(Sub, y, &op(Mul, &t, b))]
            }
            Move::Shift([vx, vy]) => [op(Add, x, vx), op(Add, y, vy)],
            Move::Turn { center: [cx, cy], cos, sin } => {
                let (dx, dy) = (op(Sub, x, cx), op(Sub, y, cy));
                [
                    op(Add, cx, &op(Sub, &op(Mul, cos, &dx), &op(Mul, sin, &dy))),
                    op(Add, cy, &op(Add, &op(Mul, sin, &dx), &op(Mul, cos, &dy))),
                ]
            }
            Move::Scale { center: [cx, cy], factor } => {
                let along = |v: &Expr, c: &Expr| op(Add, c, &op(Mul, factor, &op(Sub, v, c)));
                [along(x, cx), along(y, cy)]
            }
        }
    }

    /// Avbildningen tilbake: et punkt er på bildet når dette bildet av det er på originalen.
    pub(super) fn back(self) -> Move {
        match self {
            Move::Shift([x, y]) => Move::Shift([Expr::negate(x), Expr::negate(y)]),
            Move::Turn { center, cos, sin } => Move::Turn { center, cos, sin: Expr::negate(sin) },
            Move::Scale { center, factor } => {
                Move::Scale { center, factor: op(BinaryOp::Div, &Expr::int(1), &factor) }
            }
            mirror => mirror,
        }
    }
}

/// Originalen `object` er et bilde av, i kladden den finnes i, og avbildningen. `None` når den ikke
/// er et bilde, eller avbildningen ikke er gitt eksakt.
pub(super) fn origin(
    state: &State,
    object: &GeoObject,
    depth: u32,
) -> Option<(State, ObjectId, Move)> {
    use Definition as D;
    let mut scratch = state.draft();
    let (tool, of, by, size) = match &object.definition {
        D::Reflect { object, mirror } => ("Reflect", *object, *mirror, None),
        D::Translate { object, vector } => ("Translate", *object, *vector, None),
        D::Rotate { object, center, angle } => ("Rotate", *object, *center, Some(angle)),
        D::Dilate { object, center, factor } => ("Dilate", *object, *center, Some(factor)),
        D::Inline(d) => {
            let tool = ["Reflect", "Translate", "Rotate", "Dilate"]
                .into_iter()
                .find(|tool| *tool == d.tool())?;
            let [of, by, rest @ ..] = d.arguments() else { return None };
            let of = argument_id(&mut scratch, of)?;
            (tool, of, argument_id(&mut scratch, by)?, rest.first())
        }
        _ => return None,
    };
    // Vinkelen og faktoren slik de er skrevet, i radianregning.
    let number = |e: &Expr| {
        let e = if state.degrees { angles::radian_form(e) } else { e.clone() };
        let e = crate::symbolic::expand(&e, &crate::symbolic::StateLookup(state)).ok()?;
        e.free_symbols().is_empty().then_some(e)
    };
    // Likningen leses både i grader og i radianer, så tallene i den kan ikke ha vinkler i seg.
    let settled = |e: Expr| setika_cas::simplify(&e).ok().filter(without_angles);
    let moved = match (tool, size) {
        ("Reflect", None) => match &scratch.objects.get(&by)?.value {
            GeoValue::Point(_) => Move::Point(given_point(&scratch, by)?),
            _ => Move::Line(line_coefficients(&scratch, by, depth.checked_sub(1)?)?),
        },
        ("Translate", None) => Move::Shift(exact_vector(&scratch, by, depth.checked_sub(1)?)?),
        ("Rotate", Some(angle)) => {
            let angle = number(angle)?;
            let angle = match state.degrees {
                true => Expr::unary(UnaryOp::Degree, angle),
                false => angle,
            };
            let of = |f: &str| settled(Expr::call(f, vec![angle.clone()]));
            Move::Turn { center: given_point(&scratch, by)?, cos: of("cos")?, sin: of("sin")? }
        }
        ("Dilate", Some(factor)) => {
            Move::Scale { center: given_point(&scratch, by)?, factor: settled(number(factor)?)? }
        }
        _ => return None,
    };
    Some((scratch, of, moved))
}

fn without_angles(e: &Expr) -> bool {
    !matches!(e, Expr::Call { name, .. } if !matches!(name.as_str(), "sqrt" | "cbrt" | "root"))
        && !matches!(e, Expr::Unary { op: UnaryOp::Degree, .. })
        && e.children().into_iter().all(without_angles)
}

/// Punktene `points` gir på originalen, flyttet dit bildet `object` har dem, uten avrunding.
pub(crate) fn exact_image(
    state: &State,
    object: &GeoObject,
    points: impl FnOnce(&State, ObjectId) -> Option<Vec<Option<[Expr; 2]>>>,
) -> Option<Vec<Option<[Expr; 2]>>> {
    let (scratch, of, moved) = origin(state, object, super::intersect::LINE_DEPTH)?;
    let points = points(&scratch, of)?;
    Some(points.into_iter().map(|p| p.map(|p| moved.image(&p))).collect())
}
