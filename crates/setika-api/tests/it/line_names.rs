//! D362: en linje uten navn får navn fra `l`, ikke funksjonsbokstaven `f`, så en senere
//! `f(x) := …` virker. Gjelder i planet og i rommet.

use setika_api::SurfaceKind;

use crate::common::{code, names, put, ten_digits, ten_digits_on};

#[test]
fn a_line_without_a_name_leaves_f_free() {
    for line in ["Tangent(2, x^2)", "Linje((0, 0), (1, 2))", "y = 2x + 3"] {
        let mut s = ten_digits();
        put(&mut s, line);
        assert_eq!(names(&s), ["l"], "{line}");
        let r = put(&mut s, "f(x) := x^3");
        assert!(code(&r).is_none(), "{line}: {:?}", r.error);
        assert!(names(&s).contains(&"f".to_owned()), "{line}");
    }
}

#[test]
fn the_next_lines_are_m_and_n() {
    let mut s = ten_digits();
    for line in ["y = x", "y = 2x", "y = 3x"] {
        put(&mut s, line);
    }
    assert_eq!(names(&s), ["l", "m", "n"]);
}

#[test]
fn a_line_in_space_without_a_name_is_l() {
    let mut s = ten_digits_on(SurfaceKind::Space);
    put(&mut s, "(1, -2, 3) + t*[2, 0, 1]");
    assert_eq!(names(&s), ["l"]);
    let r = put(&mut s, "f(x) := x^3");
    assert!(code(&r).is_none(), "{:?}", r.error);
}
