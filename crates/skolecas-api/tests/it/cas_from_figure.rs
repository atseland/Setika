//! CAS-rader som bruker navn fra figuren, sier det under svaret.

use crate::common::{answer, make, mark, row};
use skolecas_api::{CasMode, CasResult, CasRowDto, Session};

fn eval(s: &mut Session, line: usize, text: &str, mode: CasMode) -> CasRowDto {
    row(s.cas_eval(line, text, mode))
}

#[test]
fn local_definitions_and_rows_without_names_have_no_mark() {
    let mut s = Session::new();
    make(&mut s, "a = 2");
    let base = s.cas_rows().len();
    let local = eval(&mut s, base + 1, "b := 3", CasMode::Exact);
    assert_eq!(mark(&local), None);
    let uses_local = eval(&mut s, base + 2, "b + 1", CasMode::Exact);
    assert_eq!((answer(&uses_local).as_str(), mark(&uses_local)), ("4", None));
    assert_eq!(mark(&eval(&mut s, base + 3, "1 + 1", CasMode::Exact)), None);
    // Et lokalt navn skygger for figuren.
    let shadowed = eval(&mut s, base + 4, "a := 7", CasMode::Exact);
    assert_eq!(mark(&shadowed), None);
    assert_eq!(mark(&eval(&mut s, base + 5, "a + 1", CasMode::Exact)), None);
}

#[test]
fn objects_a_row_has_shown_itself_are_not_figure_names() {
    let mut s = Session::new();
    eval(&mut s, 1, "x^2", CasMode::Keep);
    assert!(matches!(s.cas_show(1, true), CasResult::Ok { .. }));
    let name = s.objects()[0].name.clone().unwrap();
    let uses = eval(&mut s, 2, &format!("{name}(3)"), CasMode::Exact);
    assert_eq!(answer(&uses), "9");
    assert_eq!(mark(&uses), None);
}

