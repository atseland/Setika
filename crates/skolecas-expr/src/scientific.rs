//! E-notasjon i en inndata (B18): hvilke tall som er lest som `mantisse·10^eksponent`, så raden kan
//! si fra til eleven at `2e-1` ikke har Eulers tall i seg (E38 (14)).

use crate::lexer::{ParseContext, Tok, lex};

/// Tallene i `src` som er skrevet som e-notasjon, hver som `(slik det står, slik det er lest)`:
/// `("2e-1", "2*10^(-1)")`. Tom når teksten ikke lar seg lese eller ikke har noen.
pub fn scientific_readings(src: &str) -> Vec<(String, String)> {
    if !src.contains(['e', 'E']) {
        return Vec::new();
    }
    let Ok(tokens) = lex(src, &ParseContext::default()) else {
        return Vec::new();
    };
    tokens
        .iter()
        .filter(|t| matches!(t.tok, Tok::Scientific { .. }))
        .filter_map(|t| {
            let written = src.get(t.span.start..t.span.end)?;
            let at = written.find(['e', 'E'])?;
            let (mantissa, exponent) = (&written[..at], &written[at + 1..]);
            let exponent = exponent.replace('−', "-");
            let exponent = exponent.strip_prefix('+').unwrap_or(&exponent);
            let power = if exponent.starts_with('-') {
                format!("({exponent})")
            } else {
                exponent.to_owned()
            };
            Some((written.to_owned(), format!("{mantissa}*10^{power}")))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::scientific_readings;

    #[test]
    fn e_notation_is_reported_as_the_power_it_was_read_as() {
        let read = |s: &str| scientific_readings(s);
        assert_eq!(read("2e-1"), [("2e-1".to_owned(), "2*10^(-1)".to_owned())]);
        assert_eq!(read("1.5E10 + 3"), [("1.5E10".to_owned(), "1.5*10^10".to_owned())]);
        assert_eq!(read("4e+3"), [("4e+3".to_owned(), "4*10^3".to_owned())]);
        assert_eq!(read("2e-1 + 3e2").len(), 2);
    }

    #[test]
    fn what_is_not_e_notation_is_left_alone() {
        for text in ["2 e-1", "2*e-1", "e^2", "2e", "2e3x", "x + 1", "2e-3x"] {
            assert!(scientific_readings(text).is_empty(), "{text}");
        }
    }
}
