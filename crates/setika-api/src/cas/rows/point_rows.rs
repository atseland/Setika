//! Rader som er frie punkter eller punkter på et objekt: punktene følger raden (`follow_points`, `PointRow`) og tallformen
//! `a = 5` (`number_form`).

use super::object_rows::{object_row_input, value_of, written_row_input};
use super::row::Row;
use setika_expr::Expr;
use setika_expr::to_text;
use setika_geo::{Construction, Definition as Built, GeoObject, ObjectId};
use std::collections::BTreeMap;

/// Punktene eleven drar, med tallene de hadde før draingen. Tom når noe annet er endret (en glider,
/// en farge).
#[derive(Default)]
pub(crate) struct Dragged(BTreeMap<ObjectId, Vec<f64>>);

impl Dragged {
    /// Punktene som flyttes når `id` dras, slik de står nå.
    pub(crate) fn before(c: &Construction, id: ObjectId) -> Dragged {
        let numbers = |id: ObjectId| Some((id, numbers_of(c, c.get(id)?)?));
        Dragged(c.moved_with(id).into_iter().filter_map(numbers).collect())
    }
}

/// Radene som viser et fritt punkt, et punkt på et objekt eller en glider, får verdien objektet har nå, så radene etter
/// regnes med den. Gir den første raden (fra 1) som er endret. En rad uten navn (`(1, 2)`) følger
/// objektet etter id og beholder formen uten navn (M6). En rad som henter et tall fra en annen rad
/// (`(k, 2)` med `k := 2`), skrives bare om når eleven drar punktet selv, ellers følger den raden
/// (#276).
pub(crate) fn follow_points(
    c: &Construction,
    rows: &mut [Row],
    dragged: &Dragged,
) -> Option<usize> {
    let mut changed = None;
    for (index, row) in rows.iter_mut().enumerate() {
        let Some(point) = PointRow::of(c, row) else { continue };
        let before = dragged.0.get(&point.id);
        if point.holds(before) {
            continue;
        }
        if let Some(text) = point.text(c, before) {
            row.input = text;
            changed.get_or_insert(index + 1);
        }
    }
    changed
}

/// Tallene et fritt punkt, et punkt på et objekt eller en glider har nå.
fn numbers_of(c: &Construction, object: &GeoObject) -> Option<Vec<f64>> {
    Some(match object.definition {
        _ if let Some([x, y]) = object.definition.free_point() => vec![x, y],
        _ if c.is_free_point3(object.id) => match &object.value {
            setika_geo::GeoValue::Space(setika_geo::SpaceValue::Point(p)) => vec![p.x, p.y, p.z],
            _ => return None,
        },
        _ if object.slider.is_some() => vec![object.value.as_number()?],
        // Et punkt på et objekt (`PunktPå(c, t)`, `PunktPå(k, x, y)`, `PunktPå(y = x + 1, t)`)
        // skriver parameteren, ikke koordinatene (E111).
        // I radianer for en vinkel, uansett vinkelenhet (E114).
        // Retningen i `PunktIAvstand(P, r, v)` er punktets parameter (E117).
        Built::PointOnObject { .. } | Built::PointAtDistance { .. } | Built::Inline(_) => {
            vec![c.point_parameter(object.id)?]
        }
        Built::PointOnImplicit { x, y, .. } => vec![x, y],
        _ => return None,
    })
}

/// En rad som viser et fritt punkt eller en glider med verdien skrevet ut (`P = (1, 2)`, `(1, 2)`,
/// `a = 3`): raden [`follow_points`] skriver om når objektet får en ny verdi.
pub(crate) struct PointRow {
    id: ObjectId,
    /// Raden har navnet (`P = …`, `P := …`).
    named: bool,
    /// Navnet står med `=`, ikke `:=`; raden beholder tegnet eleven skrev (E115).
    equals: bool,
    /// Verdiene raden skriver (`None` for det som ikke er et tall).
    written: Vec<Option<f64>>,
    /// Koordinatene slik de står i raden, når den skriver dem. Tom for et punkt på et objekt.
    coordinates: Vec<Expr>,
    /// Verdiene objektet har nå.
    now: Vec<f64>,
}

impl PointRow {
    pub(crate) fn of(c: &Construction, row: &Row) -> Option<PointRow> {
        let object = row.object(c)?;
        let now = numbers_of(c, object)?;
        let written = setika_expr::parse(&row.input).ok()?;
        let named = matches!(written, Expr::Assign { .. } | Expr::Equation { .. });
        // `P = …` og `P := …` tolkes likt; bare teksten viser tegnet.
        let equals = named && row.input.find('=').is_some_and(|at| !row.input[..at].ends_with(':'));
        let value = match value_of(&written, &object.name) {
            Some(value) => value,
            None if !named => &written,
            None => return None,
        };
        let at = |e: &Expr| setika_expr::eval_f64(e, &setika_expr::EmptyEnv).ok();
        let coordinates = match (&object.definition, value) {
            (Built::FreePoint { .. } | Built::Expression(_), Expr::Tuple(items)) => items.clone(),
            _ => Vec::new(),
        };
        let written = match (&object.definition, value) {
            (
                Built::PointOnObject { .. }
                | Built::PointOnImplicit { .. }
                | Built::PointAtDistance { .. }
                | Built::Inline(_),
                Expr::Call { args, .. },
            ) => {
                // En rad uten parameter står som eleven skrev den.
                // Den skrevne parameteren leses slik tolkningen leser den: `30` er 30° i
                // gradmodus på en sirkel (E114).
                let read = |e: &Expr| match object.definition {
                    Built::PointOnImplicit { .. } => at(e),
                    _ => c.read_point_parameter(object.id, e),
                };
                // `PunktIAvstand(P, r, v)` har parameteren sist; lengden står som eleven skrev den.
                let from = match object.definition {
                    Built::PointAtDistance { .. } => 2,
                    _ => 1,
                };
                let parameters = args.get(from..)?.iter().map(read).collect::<Vec<_>>();
                match (&object.definition, parameters.as_slice()) {
                    // `PunktPå(k, 2)` på en implisitt kurve: raden står for ankeret `x = 2` gir.
                    // Er punktet dratt, skrives ankeret med begge koordinatene (S1).
                    (Built::PointOnImplicit { object: curve, .. }, &[Some(x)]) => {
                        let anchor = c.implicit_anchor_at_x(*curve, x)?;
                        vec![Some(anchor.x), Some(anchor.y)]
                    }
                    (Built::PointOnImplicit { .. }, &[None]) => vec![None, None],
                    _ if parameters.len() == now.len() => parameters,
                    _ => return None,
                }
            }
            (
                Built::PointOnObject { .. }
                | Built::PointOnImplicit { .. }
                | Built::PointAtDistance { .. }
                | Built::Inline(_),
                _,
            ) => return None,
            (_, Expr::Tuple(items)) => items.iter().map(at).collect(),
            (_, other) => vec![at(other)],
        };
        Some(PointRow { id: object.id, named, equals, written, coordinates, now })
    }

    /// Står raden for verdien objektet har nå? Et tall fra en annen rad gjør det til eleven drar
    /// punktet fra tallene det hadde (`before`).
    fn holds(&self, before: Option<&Vec<f64>>) -> bool {
        let same = |w: f64, v: f64| (w - v).abs() <= 1e-12 * v.abs().max(1.0);
        if self.written.len() == self.now.len() && self.written.iter().any(Option::is_none) {
            return before.is_none_or(|before| *before == self.now);
        }
        self.written.len() == self.now.len()
            && self.written.iter().zip(&self.now).all(|(w, &v)| w.is_some_and(|w| same(w, v)))
    }

    /// `P := …` skrevet med `=` når raden var skrevet slik (E115).
    fn with_sign(&self, c: &Construction, text: String) -> String {
        let Some(object) = c.get(self.id) else { return text };
        let name = to_text(&Expr::symbol(object.name.clone()));
        match text.strip_prefix(&format!("{name} := ")) {
            Some(rest) if self.equals => format!("{name} = {rest}"),
            _ => text,
        }
    }

    /// Raden med verdien objektet har nå, i samme form (med eller uten navn). En koordinat eleven
    /// ikke har flyttet fra `before`, står som den er skrevet (`k` i `(k, 2)` flyttet loddrett).
    fn text(&self, c: &Construction, before: Option<&Vec<f64>>) -> Option<String> {
        let name = &c.get(self.id)?.name;
        let mut now = c.definition_expr(self.id).ok()?;
        now = value_of(&now, name).cloned().unwrap_or(now);
        let mut kept = false;
        if let (Expr::Tuple(items), Some(before)) = (&mut now, before) {
            for (at, item) in items.iter_mut().enumerate() {
                if let (Some(None), Some(written)) =
                    (self.written.get(at), self.coordinates.get(at))
                    && before.get(at) == self.now.get(at)
                {
                    item.clone_from(written);
                    kept = true;
                }
            }
        }
        match (self.named, kept) {
            (true, true) => written_row_input(c, self.id, &now).ok(),
            (true, false) => object_row_input(c, self.id).ok(),
            (false, _) => return Some(to_text(&now)),
        }
        .map(|text| self.with_sign(c, text))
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
        assert_eq!(inputs(&s)[1], "A := PunktPå(c, 90°)");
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

    fn position(s: &Session, name: &str) -> setika_geo::Point2 {
        let id = s.construction().find(name).unwrap();
        s.construction().get(id).unwrap().value.as_point().unwrap()
    }

    /// `PunktPå(k, 2)` på en implisitt kurve er et anker med to koordinater. Dras punktet, skrives
    /// ankeret med begge, avrundet; ellers står raden, og angre gir den tilbake (S1).
    #[test]
    fn a_dragged_point_on_an_implicit_curve_by_x_writes_its_anchor() {
        let mut s = Session::new();
        for text in ["k: x^3 + y^3 = 9", "A := PunktPå(k, 2)", "R = (5, 5)", "x(A) + y(A)"] {
            eval(&mut s, text);
        }
        let before = inputs(&s);
        drag(&mut s, "R", 6.0, 6.0);
        assert_eq!(inputs(&s)[1], "A := PunktPå(k, 2)");
        drag(&mut s, "A", 0.0, 3.0);
        let row = inputs(&s)[1].clone();
        let anchor = row.strip_prefix("A := PunktPå(k, ").unwrap().trim_end_matches(')');
        let numbers: Vec<&str> = anchor.split(", ").collect();
        assert_eq!(numbers.len(), 2, "{row}");
        for number in numbers {
            assert!(number.split('.').nth(1).is_none_or(|d| d.len() <= 2), "{row}");
        }
        // Raden står for det punktet viser: en ny økt med radene gir samme punkt og svar.
        let mut fresh = Session::new();
        for text in inputs(&s) {
            eval(&mut fresh, &text);
        }
        let (a, b) = (position(&s, "A"), position(&fresh, "A"));
        assert!((a.x - b.x).hypot(a.y - b.y) < 1e-9, "{a:?} {b:?}");
        s.undo();
        s.undo();
        assert_eq!(inputs(&s), before);
    }

    /// Et punkt på et objekt projiseres fra stedet pekeren slapp, ikke fra et avrundet sted, så
    /// det står innenfor en halv piksel av slippstedet (S2).
    #[test]
    fn a_point_on_an_object_lands_within_half_a_pixel_of_the_drop() {
        let mut s = Session::new();
        for text in
            ["P = (0, 0)", "Q = (1.012, 0)", "s = Linjestykke(P, Q)", "A := PunktPå(s, 0.2)"]
        {
            eval(&mut s, text);
        }
        drag(&mut s, "A", 0.5149, 0.0);
        let at = position(&s, "A");
        assert!((at.x - 0.5149).abs() < 0.005, "{at:?}");
    }

    /// Et punkt fra `PunktIAvstand(P, r, v)` som dras, skriver den nye vinkelen i raden, så raden
    /// står for punktet; lengden og punktet det står fra, blir stående (E117).
    #[test]
    fn a_dragged_point_at_distance_writes_its_angle() {
        for degrees in [false, true] {
            let mut s = Session::new();
            let mut settings = s.settings();
            settings.angle_unit = if degrees {
                setika_doc::AngleUnit::Degrees
            } else {
                setika_doc::AngleUnit::Radians
            };
            s.set_settings(settings);
            for text in
                ["P = (1, 1)", "A := PunktIAvstand(P, 2, 30°)", "x(A)", "PunktIAvstand(P, 1, 0°)"]
            {
                eval(&mut s, text);
            }
            let before = inputs(&s);
            drag(&mut s, "A", 1.0, 3.0);
            assert_eq!(inputs(&s)[1], "A := PunktIAvstand(P, 2, 90°)", "grader: {degrees}");
            // En rad uten navn følger punktet og står fortsatt uten navn.
            let unnamed = s.cas_rows()[3].object.unwrap();
            assert!(s.move_point(unnamed, 0.0, 1.0, 0.01, None));
            assert_eq!(inputs(&s)[3], "PunktIAvstand(P, 1, 180°)", "grader: {degrees}");
            s.undo();
            let mut fresh = Session::new();
            fresh.set_settings(s.settings());
            for text in inputs(&s) {
                eval(&mut fresh, &text);
            }
            let (a, b) = (position(&s, "A"), position(&fresh, "A"));
            assert!((a.x - b.x).hypot(a.y - b.y) < 1e-9, "{a:?} {b:?}");
            // En vinkel som ikke er rund, får korte tall og står innenfor en halv piksel.
            drag(&mut s, "A", 1.0 + 2.0 * 1f64.cos(), 1.0 + 2.0 * 1f64.sin());
            let row = inputs(&s)[1].clone();
            let angle =
                row.strip_prefix("A := PunktIAvstand(P, 2, ").unwrap().trim_end_matches("°)");
            assert!(angle.split('.').nth(1).is_none_or(|d| d.len() <= 3), "{row}");
            let at = position(&s, "A");
            assert!((at.x - 1.0 - 2.0 * 1f64.cos()).hypot(at.y - 1.0 - 2.0 * 1f64.sin()) < 0.005);
            s.undo();
            s.undo();
            assert_eq!(inputs(&s), before);
        }
    }

    fn eval_at(s: &mut Session, row: usize, text: &str) {
        let _ = s.cas_eval(row, text, crate::CasMode::Exact);
    }
}
