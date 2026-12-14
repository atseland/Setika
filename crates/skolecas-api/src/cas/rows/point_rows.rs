//! Rader som er frie punkter: punktene følger raden (`follow_points`, `PointRow`) og tallformen
//! `a = 5` (`number_form`).

use super::object_rows::{object_row_input, value_of};
use super::row::Row;
use skolecas_expr::Expr;
use skolecas_expr::to_text;
use skolecas_geo::{Construction, Definition as Built, ObjectId};

/// Radene som viser et fritt punkt eller en glider, får verdien objektet har nå, så radene etter
/// regnes med den. Gir den første raden (fra 1) som er endret. En rad uten navn (`(1, 2)`) følger
/// objektet etter id og beholder formen uten navn (M6).
pub(crate) fn follow_points(c: &Construction, rows: &mut [Row]) -> Option<usize> {
    let mut changed = None;
    for (index, row) in rows.iter_mut().enumerate() {
        let Some(point) = PointRow::of(c, row) else { continue };
        if point.holds() {
            continue;
        }
        if let Some(text) = point.text(c) {
            row.input = text;
            changed.get_or_insert(index + 1);
        }
    }
    changed
}

/// En rad som viser et fritt punkt eller en glider med verdien skrevet ut (`P = (1, 2)`, `(1, 2)`,
/// `a = 3`): raden [`follow_points`] skriver om når objektet får en ny verdi.
pub(crate) struct PointRow {
    id: ObjectId,
    /// Raden har navnet (`P = …`, `P := …`).
    named: bool,
    /// Verdiene raden skriver.
    written: Vec<Expr>,
    /// Verdiene objektet har nå.
    now: Vec<f64>,
}

impl PointRow {
    pub(crate) fn of(c: &Construction, row: &Row) -> Option<PointRow> {
        let object = row.object(c)?;
        let now = match object.definition {
            Built::FreePoint { x, y } => vec![x, y],
            _ if c.is_free_point3(object.id) => match &object.value {
                skolecas_geo::GeoValue::Space(skolecas_geo::SpaceValue::Point(p)) => {
                    vec![p.x, p.y, p.z]
                }
                _ => return None,
            },
            _ if object.slider.is_some() => vec![object.value.as_number()?],
            _ => return None,
        };
        let written = skolecas_expr::parse(&row.input).ok()?;
        let named = matches!(written, Expr::Assign { .. } | Expr::Equation { .. });
        let value = match value_of(&written, &object.name) {
            Some(value) => value,
            None if !named => &written,
            None => return None,
        };
        let written = match value {
            Expr::Tuple(items) => items.clone(),
            other => vec![other.clone()],
        };
        Some(PointRow { id: object.id, named, written, now })
    }

    /// Skriver raden verdien objektet har nå?
    fn holds(&self) -> bool {
        let at = |e: &Expr| skolecas_expr::eval_f64(e, &skolecas_expr::EmptyEnv).ok();
        let same =
            |e: &Expr, v: f64| at(e).is_some_and(|w| (w - v).abs() <= 1e-12 * v.abs().max(1.0));
        self.written.len() == self.now.len()
            && self.written.iter().zip(&self.now).all(|(e, &v)| same(e, v))
    }

    /// Raden med verdien objektet har nå, i samme form (med eller uten navn).
    pub(crate) fn text(&self, c: &Construction) -> Option<String> {
        let text = match self.named {
            true => object_row_input(c, self.id),
            false => {
                let name = &c.get(self.id)?.name;
                c.definition_expr(self.id)
                    .map(|expr| to_text(value_of(&expr, name).unwrap_or(&expr)))
            }
        };
        text.ok()
    }
}

/// Formen på raden til et fritt punkt eller en glider når verdien er tall (`P = (1, -2.5)`): alt
/// utenom tallene, og hvor mange det er. To rader med samme form er ulike bare i tallene.
/// `None` når verdien er noe annet enn tall (navn, regning, indekser, eksponenter).
pub(crate) fn number_form(text: &str, name: &str) -> Option<(Expr, usize)> {
    let expr = skolecas_expr::parse(text).ok()?;
    let number = |e: &Expr| match e {
        Expr::Number(_) => true,
        Expr::Unary { op: skolecas_expr::UnaryOp::Neg, expr } => matches!(**expr, Expr::Number(_)),
        _ => false,
    };
    let count = |value: &Expr| match value {
        Expr::Tuple(items) => items.iter().all(number).then_some(items.len()),
        other => number(other).then_some(1),
    };
    let hole = || Expr::Symbol(String::new());
    match expr {
        Expr::Assign { name: n, params: None, mut pieces } if n == name && pieces.len() == 1 => {
            let count = count(&pieces[0].value)?;
            pieces[0].value = hole();
            Some((Expr::Assign { name: n, params: None, pieces }, count))
        }
        Expr::Equation { lhs, rhs } if matches!(&*lhs, Expr::Symbol(n) if n == name) => {
            Some((Expr::Equation { lhs, rhs: Box::new(hole()) }, count(&rhs)?))
        }
        Expr::Assign { .. } | Expr::Equation { .. } => None,
        other => Some((hole(), count(&other)?)),
    }
}
