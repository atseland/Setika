//! Eldre dokumenter: panelets lagrede tilstand slik den ble skrevet før desimaltegnet ble punktum,
//! og gjennomgangen av tallfeltene i den.

use serde_json::Value;
use skolecas_expr::find_decimal_comma;

/// Feltene i panelet slik et dokument har lagret dem, med desimalkomma skrevet om til punktum.
/// Eldre dokumenter godtok komma som desimaltegn, og de skal gi de samme tallene.
pub(crate) fn with_points(mut state: Value) -> Value {
    let bracketed = |text: &str| text.contains(['(', '[', '{']);
    let single = |value: &mut Value| {
        if let Value::String(text) = value
            && !bracketed(text)
        {
            *text = text.replace(',', ".");
        }
    };
    // I en liste skiller komma også leddene; bare et ledd med ett komma mellom sifre var et tall.
    let list = |value: &mut Value| {
        let Value::String(text) = value else { return };
        *text = text
            .split_inclusive(|c: char| c.is_whitespace() || c == ';')
            .map(|word| {
                let end = word.trim_end_matches(|c: char| c.is_whitespace() || c == ';').len();
                let (token, separator) = word.split_at(end);
                let core = token.trim_end_matches(',');
                let decimal = !bracketed(core)
                    && core.matches(',').count() == 1
                    && find_decimal_comma(core).is_some();
                match decimal {
                    true => {
                        format!("{}{}{separator}", core.replace(',', "."), &token[core.len()..])
                    }
                    false => word.to_owned(),
                }
            })
            .collect();
    };
    fields(&mut state, single, list);
    state
}

/// Gå gjennom tallfeltene i panelets lagrede tilstand: `single` får felt med ett tall eller
/// uttrykk (grensene, parametrene, signifikansnivået og testfeltene), `list` felt med en liste
/// (dataene, frekvensene og krysstabellen, se `hypothesis`).
pub(crate) fn fields(
    state: &mut Value,
    mut single: impl FnMut(&mut Value),
    mut list: impl FnMut(&mut Value),
) {
    for key in ["a", "b"] {
        state.get_mut(key).map(&mut single);
    }
    if let Some(families) = state.get_mut("params").and_then(Value::as_object_mut) {
        for values in families.values_mut().filter_map(Value::as_object_mut) {
            values.values_mut().for_each(&mut single);
        }
    }
    if let Some(test) = state.get_mut("test") {
        test.get_mut("alpha").map(&mut single);
        if let Some(fields) = test.get_mut("fields").and_then(Value::as_object_mut) {
            for (key, value) in fields {
                let listed = key.starts_with("data")
                    || ["observed", "expected", "table"].contains(&key.as_str());
                if listed { list(value) } else { single(value) }
            }
        }
    }
}
