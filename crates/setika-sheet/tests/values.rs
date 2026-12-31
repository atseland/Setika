//! Udefinerte verdier, vilkår og celler sett utenfra.

use setika_expr::EmptyEnv;
use setika_sheet::{CellRef, Sheet, Value};

fn at(s: &str) -> CellRef {
    s.parse().unwrap()
}

fn sheet(cells: &[(&str, &str)]) -> Sheet {
    let mut s = Sheet::new();
    s.set_many(cells.iter().map(|(c, v)| (at(c), *v)), &EmptyEnv);
    s
}

fn shown(formula: &str, data: &[(&str, &str)]) -> String {
    let mut s = sheet(data);
    s.set(at("Z1"), formula, &EmptyEnv);
    s.display_text(at("Z1"))
}

// L4-G-02: en verdi på grensen telles bare i én av mindre, lik og større.
#[test]
fn a_boundary_value_is_counted_in_one_category_only() {
    let data = [("B1", "=0.1+0.2"), ("B2", "=1.2-1")];
    assert_eq!(shown("=AntallHvis(B1:B1; 0.3)", &data), "1");
    assert_eq!(shown("=AntallHvis(B1:B1; \">0.3\")", &data), "0");
    assert_eq!(shown("=AntallHvis(B1:B1; \"<=0.3\")", &data), "1");
    assert_eq!(shown("=AntallHvis(B1:B1; \"<0.3\")", &data), "0");
    assert_eq!(shown("=AntallHvis(B1:B1; \">=0.3\")", &data), "1");
    assert_eq!(shown("=AntallHvis(B2:B2; \"<0.2\")", &data), "0");
    assert_eq!(shown("=AntallHvis(B2:B2; \">0.2\")", &data), "0");
}

// Sammensatte vilkår bruker samme grensesammenlikning som enkle: 0.1+0.2 hører til ett intervall.
#[test]
fn compound_criteria_use_the_same_boundary_rule() {
    let data = [("B1", "=0.1+0.2")];
    let count = |c: &str| shown(&format!("=AntallHvis(B1:B1; {c})"), &data);
    assert_eq!(count("x<=0.3"), "1");
    assert_eq!(count("(x>0.3)&&(x<=0.6)"), "0");
    assert_eq!(count("(x>0.3)∨(x>5)"), "0");
    assert_eq!(count("(x>0)&&(x<=0.3)"), "1");
    assert_eq!(count("(x>=0.3)&&(x<0.6)"), "1");
    assert_eq!(count("(x<0.3)∨(x>0.3)"), "0");
}

// To heltall som er eksakt representert, er bare like når de er like.
#[test]
fn large_integers_compare_exactly() {
    let data = [("A1", "1000000000001")];
    assert_eq!(shown("=AntallHvis(A1:A1; \">1000000000000\")", &data), "1");
    assert_eq!(shown("=AntallHvis(A1:A1; 1000000000000)", &data), "0");
    assert_eq!(shown("=AntallHvis(A1:A1; \"<=1000000000000\")", &data), "0");
}

// En hel kolonne er fortsatt en hel kolonne etter at rader er satt inn eller slettet.
#[test]
fn a_whole_column_survives_row_edits() {
    let mut s = sheet(&[("C1", "1"), ("C2", "2"), ("D2", "=Sum(C:C)")]);
    s.insert_rows(0, 1, &EmptyEnv).unwrap();
    assert_eq!(s.input(at("D3")), "=Sum(C:C)");
    s.set(at("C1"), "10", &EmptyEnv);
    assert_eq!(s.display_text(at("D3")), "13");
    s.delete_rows(0, 1, &EmptyEnv).unwrap();
    assert_eq!(s.input(at("D2")), "=Sum(C:C)");
}

// E24: et område skrevet som `C1:C9999` flytter seg når rader settes inn, slik andre områder gjør.
#[test]
fn a_written_range_to_the_last_row_moves_with_inserted_rows() {
    let mut s = sheet(&[("C1", "1"), ("C2", "2"), ("D2", "=Sum(C1:C9999)")]);
    s.insert_rows(0, 1, &EmptyEnv).unwrap();
    assert_eq!(s.input(at("D3")), "=Sum(C2:C9999)");
    s.set(at("C1"), "10", &EmptyEnv);
    assert_eq!(s.display_text(at("D3")), "3");
}

// E37 (2): `c:c` og `C2:C` godtas, og formelteksten står som skrevet.
#[test]
fn lower_case_and_open_ended_columns_are_ranges() {
    let data = [("C1", "1"), ("C2", "2"), ("C3", "3.5"), ("D1", "10")];
    assert_eq!(shown("=Sum(c:c)", &data), "6.5");
    assert_eq!(shown("=Sum(c:d)", &data), "16.5");
    assert_eq!(shown("=Sum(C2:C)", &data), "5.5");
    assert_eq!(shown("=Sum(C2 : C)", &data), "5.5");
    assert_eq!(shown("=Sum(C2:$C)", &data), "5.5");
    let s = sheet(&[("C1", "1"), ("D1", "=Sum(c:c)"), ("D2", "=Sum(C2:C)")]);
    assert_eq!(s.input(at("D1")), "=Sum(c:c)");
    assert_eq!(s.input(at("D2")), "=Sum(C2:C)");
    // En funksjon med kolon etter er fortsatt ikke en kolonne.
    assert_eq!(shown("=Sum(C1:C3)", &data), "6.5");
}

// Rettingsrunde R1: en åpen slutt (`C2:C`) blir åpen når rader slettes eller settes inn, så en
// verdi i siste rad er med; en skrevet sluttcelle flytter seg som før.
#[test]
fn an_open_end_stays_open_when_rows_are_deleted_or_inserted() {
    let mut s = sheet(&[("C2", "2"), ("C9999", "5"), ("D1", "=Sum(C2:C)"), ("E1", "=Sum(C:C)")]);
    s.delete_rows(2, 1, &EmptyEnv).unwrap();
    assert_eq!(s.input(at("D1")), "=Sum(C2:C)");
    assert_eq!(s.input(at("E1")), "=Sum(C:C)");
    // 5 står nå i C9998; en ny verdi i siste rad er med.
    s.set(at("C9999"), "7", &EmptyEnv);
    assert_eq!(s.display_text(at("D1")), "14");
    // Innsetting flytter 5 til siste rad (siste rad må være tom).
    s.set(at("C9999"), "", &EmptyEnv);
    s.insert_rows(0, 1, &EmptyEnv).unwrap();
    assert_eq!(s.input(at("D2")), "=Sum(C3:C)");
    assert_eq!(s.display_text(at("D2")), "7");
    // Med en skrevet sluttcelle krymper området.
    let mut s = sheet(&[("C2", "2"), ("D1", "=Sum(C2:C9999)")]);
    s.delete_rows(2, 1, &EmptyEnv).unwrap();
    assert_eq!(s.input(at("D1")), "=Sum(C2:C9998)");
}

// L4-C-6: en hel kolonne regnes som området fra første til siste rad.
#[test]
fn a_whole_column_is_a_range() {
    let data = [("C1", "1"), ("C2", "2"), ("C3", "3.5"), ("D1", "10")];
    assert_eq!(shown("=Sum(C:C)", &data), "6.5");
    assert_eq!(shown("=Sum(C:D)", &data), "16.5");
    assert_eq!(shown("=AntallHvis(C:C; \">1\")", &data), "2");
    assert_eq!(shown("=Sum(C1:C2)", &data), "3");
    // L4-C-7: `$` foran kolonnen, slik Excel-brukere skriver det.
    assert_eq!(shown("=Sum($C:$C)", &data), "6.5");
    assert_eq!(shown("=Sum($C:D)", &data), "16.5");
}

// KJ-8.
#[test]
fn undefined_conditions_are_not_counted_as_true() {
    let data = [("A1", "-4"), ("A2", "4"), ("A3", "9")];
    assert_eq!(shown("=AntallHvis(A1:A3; sqrt(x) > 1)", &data), "2");
    assert_eq!(shown("=AntallHvis(A1:A3; sqrt(x) = 2)", &data), "1");
    assert_eq!(shown("=AntallHvis(A1:A3; sqrt(x) <> 2)", &data), "1");
    assert_eq!(shown("=Hvis(sqrt(A1) = 2; 1; 0)", &data), "#TALL");
}

// KJ-5 og KJ-9.
#[test]
fn conditions_with_several_branches_and_both_ways_of_unequal() {
    let data = [("A1", "2")];
    assert_eq!(shown("=Hvis(A1<1; \"a\"; A1<3; \"b\"; \"c\")", &data), "b");
    assert_eq!(shown("=Hvis(A1==2; 1; 0)", &data), "1");
    assert_eq!(shown("=Hvis(A1<>2; 1; 0)", &data), "0");
    // KJ-6: i en formel betyr `!=` ulik, også uten mellomrom.
    assert_eq!(shown("=Hvis(A1!=3; 1; 0)", &data), "1");
}

// KJ-16: cellene sett fra resten av appen har én betydning.
#[test]
fn a_cell_as_a_number_outside_the_sheet() {
    let s = sheet(&[("A1", "2"), ("A2", "tekst"), ("A3", "=1/0")]);
    assert_eq!(s.reference_value(at("A1")), Some(2.0));
    assert_eq!(s.reference_value(at("A2")), None);
    assert!(s.reference_value(at("A3")).unwrap().is_nan());
    assert!(s.reference_value(at("B7")).unwrap().is_nan());
    assert!(matches!(s.value(at("A3")), Value::Error(_)));
}

/// Et vilkår uten tegn er hele teksten, som i Excel: et mellomrom er ikke den tomme teksten.
#[test]
fn spaces_in_a_criterion_are_part_of_the_text() {
    let data = [("A1", "x"), ("A3", "= \" \""), ("A4", "=\"\"")];
    let count = |c: &str| shown(&format!("=AntallHvis(A1:A4; {c})"), &data);
    assert_eq!(count("\" \""), "1");
    assert_eq!(count("\"\""), "2", "den tomme cellen og den tomme teksten");
    assert_eq!(count("\" x\""), "0");
    assert_eq!(count("\"x\""), "1");
    assert_eq!(count("\"≠ x\""), "3");
}

/// En tom celle er lik en celle med den tomme teksten, ikke bare teksten skrevet i formelen.
#[test]
fn an_empty_cell_equals_a_cell_with_the_empty_text() {
    let data = [("A1", "=\"\""), ("A3", "0")];
    assert_eq!(shown("=Hvis(A1=A2; 1; 0)", &data), "1");
    assert_eq!(shown("=Hvis(A2=A1; 1; 0)", &data), "1");
    assert_eq!(shown("=Hvis(A2=A3; 1; 0)", &data), "1");
    assert_eq!(shown("=Hvis(A1=A3; 1; 0)", &data), "0");
}
