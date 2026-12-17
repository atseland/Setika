//! Rader som er frie punkter eller punkter på et objekt: punktene følger raden (`follow_points`, `PointRow`) og tallformen
//! `a = 5` (`number_form`).

use super::object_rows::{object_row_input, value_of};
use super::row::Row;
use setika_expr::Expr;
use setika_expr::to_text;
use setika_geo::{Construction, Definition as Built, ObjectId};

/// Radene som viser et fritt punkt, et punkt på et objekt eller en glider, får verdien objektet har nå, så radene etter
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
                setika_geo::GeoValue::Space(setika_geo::SpaceValue::Point(p)) => {
                    vec![p.x, p.y, p.z]
                }
                _ => return None,
            },
            _ if object.slider.is_some() => vec![object.value.as_number()?],
            // Et punkt på et objekt (`PunktPå(c, t)`, `PunktPå(k, x, y)`, `PunktPå(y = x + 1, t)`)
            // skriver parameteren, ikke koordinatene (E111).
            Built::PointOnObject { param, .. } => vec![param],
            Built::PointOnImplicit { x, y, .. } => vec![x, y],
            Built::Inline(ref def) => vec![def.point_parameter()?],
            _ => return None,
        };
        let written = setika_expr::parse(&row.input).ok()?;
        let named = matches!(written, Expr::Assign { .. } | Expr::Equation { .. });
        let value = match value_of(&written, &object.name) {
            Some(value) => value,
            None if !named => &written,
            None => return None,
        };
        let written = match (&object.definition, value) {
            (
                Built::PointOnObject { .. } | Built::PointOnImplicit { .. } | Built::Inline(_),
                Expr::Call { args, .. },
            ) => {
                // Bare tall følger punktet: en parameter fra en glider (`PunktPå(c, a)`) eller en
                // rad uten parameter står som eleven skrev den.
                let parameters = args.get(1..)?.to_vec();
                let number = |e: &Expr| setika_expr::eval_f64(e, &setika_expr::EmptyEnv).is_ok();
                if parameters.len() != now.len() || !parameters.iter().all(number) {
                    return None;
                }
                parameters
            }
            (Built::PointOnObject { .. } | Built::PointOnImplicit { .. } | Built::Inline(_), _) => {
                return None;
            }
            (_, Expr::Tuple(items)) => items.clone(),
            (_, other) => vec![other.clone()],
        };
        Some(PointRow { id: object.id, named, written, now })
    }

    /// Skriver raden verdien objektet har nå?
    fn holds(&self) -> bool {
        let at = |e: &Expr| setika_expr::eval_f64(e, &setika_expr::EmptyEnv).ok();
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

#[cfg(test)]
mod tests {
    use crate::Session;
    use crate::test_support::eval;

    fn inputs(s: &Session) -> Vec<String> {
        s.cas_rows().into_iter().map(|r| r.input).collect()
    }

    fn drag(s: &mut Session, name: &str, x: f64, y: f64) {
        let id = s.construction().find(name).unwrap().0;
        assert!(s.move_point(id, x, y, 0.01, None), "{name}");
    }

    /// Et punkt fra `PunktPå` som dras, skriver den nye parameteren i raden, avrundet så punktet
    /// står innenfor en halv piksel; angre gir den gamle teksten (E111).
    #[test]
    fn a_dragged_point_on_an_object_writes_its_parameter() {
        let mut s = Session::new();
        for text in [
            "c: x^2 + y^2 = 4",
            "A := PunktPå(c, 0.5)",
            "l: y = x + 1",
            "B := PunktPå(l, 2)",
            "f(x) := x^2",
            "C := PunktPå(f, 1)",
            "k: x^3 + y^3 = 9",
            "D := PunktPå(k, 2, 1)",
            "P = (0, 0)",
            "Q = (4, 0)",
            "s = Linjestykke(P, Q)",
            "E := PunktPå(s, 0.5)",
            "F := PunktPå(y = x + 1, 2)",
            "R = (5, 5)",
            "x(A) + y(D) + x(F)",
            "$15 * 2",
        ] {
            eval(&mut s, text);
        }
        let before = inputs(&s);
        // Et punkt som ikke er et `PunktPå`-punkt, rører ikke radene til punktene på objekter.
        drag(&mut s, "R", 6.0, 6.0);
        assert_eq!(inputs(&s)[..13], before[..13]);
        drag(&mut s, "A", 0.0, 2.0);
        assert_eq!(inputs(&s)[1], "A := PunktPå(c, 1.57)");
        drag(&mut s, "C", 2.0, 4.0);
        assert_eq!(inputs(&s)[5], "C := PunktPå(f, 2)");
        drag(&mut s, "D", 0.0, 3.0);
        // Ankeret på den implisitte kurven får også korte tall.
        let dragged = inputs(&s);
        let anchor = dragged[7].strip_prefix("D := PunktPå(k, ").unwrap().trim_end_matches(')');
        assert_ne!(dragged[7], before[7]);
        for number in anchor.split(", ") {
            assert!(number.split('.').nth(1).is_none_or(|d| d.len() <= 2), "{}", dragged[7]);
        }
        drag(&mut s, "B", -1.0, 0.0);
        assert_eq!(inputs(&s)[3], "B := PunktPå(l, -1)");
        drag(&mut s, "E", 1.0, 0.3);
        assert_eq!(inputs(&s)[11], "E := PunktPå(s, 0.25)");
        drag(&mut s, "F", 0.5, 1.5);
        assert_eq!(inputs(&s)[12], "F := PunktPå(y = x + 1, 0.5)");
        // Svarene etter draingen er de samme som en ny økt med de samme radene gir.
        let answers = |s: &Session| -> Vec<_> {
            s.cas_rows().into_iter().map(|r| r.output.map(|o| o.text)).collect()
        };
        let mut fresh = Session::new();
        for text in inputs(&s) {
            eval(&mut fresh, &text);
        }
        assert_eq!(answers(&fresh), answers(&s));
        // Raden står for det punktet viser: å kjøre den på nytt flytter det ikke.
        let at = s.construction().get(s.construction().find("A").unwrap()).unwrap().value.clone();
        let row = inputs(&s)[1].clone();
        eval_at(&mut s, 2, &row);
        let again =
            s.construction().get(s.construction().find("A").unwrap()).unwrap().value.clone();
        assert_eq!(at, again);
        for _ in 0..7 {
            s.undo();
        }
        assert_eq!(inputs(&s), before);
    }

    fn eval_at(s: &mut Session, row: usize, text: &str) {
        let _ = s.cas_eval(row, text, crate::CasMode::Exact);
    }
}
