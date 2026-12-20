//! E121 og E145: en linje i et CAS-svar som bare finnes med desimaltall, står med svarrundingen
//! og ≈, som andre desimalsvar. Egenskaper viser fortsatt ti gjeldende siffer.

use crate::common::put;
use setika_api::{ResultSign, Session};

/// Svarlinjene på den siste raden: tegnet og teksten.
fn lines(rows: &[&str]) -> Vec<(ResultSign, String)> {
    let mut s = Session::new();
    let mut last = None;
    for text in rows {
        last = Some(put(&mut s, text));
    }
    last.unwrap().result.into_iter().map(|l| (l.sign, l.value.text)).collect()
}

#[test]
fn a_tangent_to_an_ellipse_is_rounded_as_other_decimal_answers() {
    let got = lines(&["k: x^2/9 + y^2/4 = 1", "Tangent((4, 3), k)"]);
    let decimal: Vec<_> = got.iter().filter(|(s, _)| *s == ResultSign::Approx).collect();
    assert_eq!(
        decimal,
        [
            &(ResultSign::Approx, "f: y = 0.223x + 2.109".to_owned()),
            &(ResultSign::Approx, "g: y = 3.206x - 9.823".to_owned())
        ],
        "{got:?}"
    );
}

#[test]
fn a_line_without_an_exact_form_is_rounded_with_approx() {
    let w = "w: y = sqrt(2) x";
    assert_eq!(
        lines(&[w, "B = (1.5, 2)", "Vinkelrett(w, B)"]),
        [(ResultSign::Approx, "f: y = -0.707x + 3.061".to_owned())]
    );
    // Et desimaltall som vises helt, står med «gir».
    assert_eq!(
        lines(&["u: y = 0.5x", "Parallell(u, (1, 1))"]),
        [(ResultSign::Gives, "f: y = 0.5x + 0.5".to_owned())]
    );
}
