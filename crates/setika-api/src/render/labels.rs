//! Etikettene i grafikkfeltet: navn, verdi, begge deler eller bildetekst.

use setika_expr::to_text;
use setika_geo::{Construction, Definition, GeoObject, GeoValue, LabelContent};

use crate::format::{decimal_text, tidy_coordinates};
use crate::object;

/// Verdien slik etiketten viser den, eller `None` når objektet ikke har noen å vise.
pub(crate) fn value_text(c: &Construction, o: &GeoObject) -> Option<String> {
    if let Some(exact) = crate::render::space::exact_circle_text(c, o) {
        return Some(exact.text);
    }
    Some(match &o.value {
        GeoValue::Point(p) => {
            let [x, y] = tidy_coordinates([p.x, p.y]);
            format!("({}, {})", decimal_text(x), decimal_text(y))
        }
        GeoValue::Number(v) => decimal_text(*v),
        GeoValue::Space(_) if object::decimal_value(o).is_some() => object::decimal_value(o)?.text,
        GeoValue::Segment { start, end } => decimal_text(start.distance(*end)),
        // En bue er lengden sin og en sektor arealet, rundet som linjestykket (#8).
        GeoValue::Arc(a) => decimal_text(if a.sector { a.area() } else { a.length() }),
        GeoValue::Vector { start, end } => {
            let [x, y] = tidy_coordinates([end.x - start.x, end.y - start.y]);
            format!("({}, {})", decimal_text(x), decimal_text(y))
        }
        _ if o.kind.is_sampled() || matches!(o.definition, Definition::Expression(_)) => {
            let text = to_text(&c.definition_expr(o.id).ok()?);
            // Verdien av `k: x^2 + y^2 = 4` er likningen uten navnet.
            if let Some(body) = text.strip_prefix(&format!("{}: ", o.name)) {
                return Some(body.to_owned());
            }
            // `histogram1 := Histogram(…)`: verdien er kallet, ikke definisjonen med navn.
            if let Some(body) = text.strip_prefix(&format!("{} := ", o.name)) {
                return Some(body.to_owned());
            }
            match text.split_once(" = ") {
                Some((head, body))
                    if head == o.name || head.starts_with(&format!("{}(", o.name)) =>
                {
                    body.to_owned()
                }
                _ => text,
            }
        }
        _ => object::decimal_value(o)?.text,
    })
}

/// Etiketten til objektet etter valget i egenskapene.
pub(crate) fn text(c: &Construction, o: &GeoObject) -> String {
    let name = o.name.clone();
    match o.style.look.label_content {
        LabelContent::Name => name,
        LabelContent::Caption if o.style.look.caption.is_empty() => name,
        LabelContent::Caption => o.style.look.caption.clone(),
        LabelContent::Value => value_text(c, o).unwrap_or(name),
        LabelContent::NameAndValue => with_value(c, o),
    }
}

/// `navn = verdi`, eller definisjonen når den allerede har den formen.
pub(crate) fn with_value(c: &Construction, o: &GeoObject) -> String {
    if o.kind.is_sampled() {
        return c.definition_expr(o.id).map_or_else(|_| o.name.clone(), |e| to_text(&e));
    }
    match value_text(c, o) {
        Some(value)
            if c.definition_expr(o.id)
                .is_ok_and(|e| to_text(&e) == format!("{}: {value}", o.name)) =>
        {
            format!("{}: {value}", o.name)
        }
        Some(value) => format!("{} = {value}", o.name),
        None => o.name.clone(),
    }
}
