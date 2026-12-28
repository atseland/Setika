//! Verdien til et uttrykksobjekt, tolket etter typen objektet har.

use setika_expr::{Expr, eval_f64};

use super::radians;
use crate::conic;
use crate::engines::engines;
use crate::expression::{self, GeoEnv};
use crate::geom::Point2;
use crate::polynomial;
use crate::vectors;
use crate::{AngleValue, GeoValue, Line, ObjectKind};

/// Linjen `lhs = rhs`, eller `None` når den degenererer (`0x = 1`).
fn equation_line(lhs: &Expr, rhs: &Expr, env: &GeoEnv<'_>) -> Option<Line> {
    let mut k = polynomial::line(lhs, rhs, env, |whole| {
        let lookup = crate::symbolic::StateLookup(env.state());
        setika_cas::quadratic_coefficients(&crate::symbolic::expand(whole, &lookup).ok()?)
    })?;
    // Retningen peker mot høyre, og oppover for loddrette linjer.
    if k[1] < 0.0 || (k[1] == 0.0 && k[0] > 0.0) {
        k = k.map(|v| -v);
    }
    let [a, b, c] = k;
    if !k.iter().all(|v| v.is_finite()) || (a == 0.0 && b == 0.0) {
        return None;
    }
    let origin = if b != 0.0 { Point2::new(0.0, -c / b) } else { Point2::new(-c / a, 0.0) };
    Line::new(origin, Point2::new(b, -a))
}

pub(super) fn value(kind: ObjectKind, expr: &Expr, env: &GeoEnv<'_>) -> Option<GeoValue> {
    // Lister og vektorregning.
    if let Some(value) = engines().find_map(|engine| engine.value(kind, env.state(), expr)) {
        return value;
    }
    let eval = |e: &Expr| eval_f64(&vectors::scalar(env.state(), e), env).ok();
    let pair = |items: &[Expr]| Some(Point2::new(eval(items.first()?)?, eval(items.get(1)?)?));
    Some(match (kind, expr) {
        (ObjectKind::Function, _) => GeoValue::Function,
        (ObjectKind::Vector, Expr::Tuple(items)) if items.len() == 2 => {
            GeoValue::Vector { start: Point2::new(0., 0.), end: pair(items)? }
        }
        (ObjectKind::Point, Expr::Tuple(items)) => GeoValue::Point(pair(items)?),
        (ObjectKind::Text, Expr::Text(text)) => GeoValue::Text(text.clone()),
        (ObjectKind::Text, _) => GeoValue::Text(expression::text_parts(expr)?.text.to_owned()),
        (ObjectKind::Line, Expr::Equation { lhs, rhs }) => {
            GeoValue::Line(equation_line(lhs, rhs, env)?)
        }
        (ObjectKind::Equation | ObjectKind::Inequality, _) => GeoValue::Implicit,
        (ObjectKind::Conic, _) => {
            GeoValue::Conic(crate::Conic::from_equation(conic::coefficients(expr, env)?)?)
        }
        (ObjectKind::Matrix, Expr::Matrix(rows)) => GeoValue::Matrix(
            rows.iter()
                .map(|r| r.iter().map(eval).collect::<Option<Vec<_>>>())
                .collect::<Option<_>>()?,
        ),
        (ObjectKind::Matrix, _) => return None,
        (ObjectKind::Curve, e) if crate::ode::is_call(e) => {
            let (from, to) = crate::ode::range(env, e)?;
            GeoValue::Curve { from, to }
        }
        (ObjectKind::Curve, _) => {
            let (from, to) = match expression::plane_curve(expr)?.range {
                Some([from, to]) => (eval(&from)?, eval(&to)?),
                // Samme standardområde som kurver i rommet.
                None => setika_space::Quality::default().curve_range,
            };
            (from < to).then_some(GeoValue::Curve { from, to })?
        }
        (ObjectKind::Angle, _) => {
            let arc = expression::lines_arc(env.state(), expr);
            GeoValue::Angle(AngleValue { radians: radians(env.state(), eval(expr)?), arc })
        }
        _ => GeoValue::Number(eval(expr)?),
    })
}
