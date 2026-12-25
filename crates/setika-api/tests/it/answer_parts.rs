//! Klikk på svar (D342): delene motoren sender for hver svartype. Delene satt sammen er hele
//! LaTeX-en, hver flate er tekst motoren leser igjen til samme verdi, og betingelser er aldri
//! flater.

use crate::common::{after, put, ten_digits};
use setika_api::{CasMode, CasResult, PickKind, ResultLine, Session};

/// (tekst som settes inn, det som leses, slag) for flatene på linjen.
fn picks(line: &ResultLine) -> Vec<(String, String, PickKind)> {
    line.parts
        .iter()
        .filter_map(|p| p.pick.as_ref().map(|k| (k.text.clone(), k.said.clone(), k.kind)))
        .collect()
}

fn pick(text: &str, said: &str, kind: PickKind) -> (String, String, PickKind) {
    (text.into(), said.into(), kind)
}

/// Linjene til siste rad etter `rows`, med invariantene sjekket.
fn lines(rows: &[&str]) -> Vec<ResultLine> {
    let (last, before) = rows.split_last().unwrap();
    let row = after(before, last);
    for line in &row.result {
        invariants(line);
    }
    row.result
}

/// Delene satt sammen er LaTeX-en; ingen tekst har `−`; hver flate leses av motoren igjen til
/// samme verdi som den står for.
fn invariants(line: &ResultLine) {
    if !line.parts.is_empty() {
        let joined: String = line.parts.iter().map(|p| p.latex.as_str()).collect();
        assert_eq!(joined, line.value.latex);
    }
    for (text, _, _) in picks(line) {
        assert!(!text.contains('−'), "{text}");
        same_value(&text);
    }
    // Den lineære visningen finner flaten i teksten: `at` er der teksten står (UTF-16).
    let units: Vec<u16> = line.value.text.encode_utf16().collect();
    for pick in line.parts.iter().filter_map(|p| p.pick.as_ref()) {
        let text: Vec<u16> = pick.text.encode_utf16().collect();
        let at = pick.at as usize;
        assert_eq!(units.get(at..at + text.len()), Some(&text[..]), "{}", pick.text);
    }
    // Hele svaret er det som vises; et avrundet svar settes inn med `=` (motoren leser ikke `≈`).
    if let Some(whole) = &line.insert {
        assert_eq!(whole, &line.value.text.replace(" ≈ ", " = "));
        assert!(!whole.contains('−'));
    }
}

/// Teksten satt inn i en ny rad gir samme verdi som den står for: `teksten - (teksten)` er 0
/// når den leses av motoren, og raden gir ingen feil.
fn same_value(text: &str) {
    let mut s = ten_digits();
    let row = put(&mut s, text);
    assert!(row.error.is_none(), "{text}: {:?}", row.error);
    if !text.contains('=') && !text.starts_with('(') && !text.starts_with('{') {
        let row = put(&mut s, &format!("Forenkle(({text}) - ({}))", row.output.unwrap().text));
        assert_eq!(row.output.map(|o| o.text).as_deref(), Some("0"), "{text}");
    }
}

#[test]
fn solutions_are_picked_one_by_one() {
    let lines = lines(&["Løs(x^2 + x = 0)"]);
    assert_eq!(
        picks(&lines[0]),
        [pick("-1", "x = -1", PickKind::Solution), pick("0", "x = 0", PickKind::Solution)]
    );
    // Flaten rundt `x = −1` er bare verdien, med klammene motoren setter rundt et fortegn.
    let parts: Vec<_> = lines[0].parts.iter().map(|p| p.latex.as_str()).collect();
    assert_eq!(parts, ["x = ", "{-1}", r" \lor x = ", "0"]);
    assert_eq!(lines[0].insert.as_deref(), Some("x = -1 ∨ x = 0"));
}

#[test]
fn roots_stay_exact() {
    let lines = lines(&["Løs(x^2 = 2)"]);
    assert_eq!(
        picks(&lines[0]),
        [
            pick("-sqrt(2)", "x = -sqrt(2)", PickKind::Solution),
            pick("sqrt(2)", "x = sqrt(2)", PickKind::Solution)
        ]
    );
}

#[test]
fn approximate_solutions_insert_what_is_shown() {
    // Numerisk (Ctrl+Enter) og eksakt svar snudd til desimalform: det avrundede tallet settes inn.
    let mut s = ten_digits();
    s.cas_eval(1, "Løs(x^2 = 7)", CasMode::Numeric);
    s.cas_eval(2, "Løs(x^2 = 7)", CasMode::Exact);
    s.cas_flip(2);
    let rows = s.cas_rows();
    // Begge er avrundet og har `≈` i svaret (D374); innsettingen har `=`.
    for row in [&rows[0], &rows[1]] {
        let sign = "≈";
        let line = &row.result[0];
        invariants(line);
        assert_eq!(line.value.text, format!("x {sign} -2.645751311 ∨ x {sign} 2.645751311"));
        assert_eq!(
            picks(line),
            [
                pick("-2.645751311", &format!("x {sign} -2.645751311"), PickKind::Solution),
                pick("2.645751311", &format!("x {sign} 2.645751311"), PickKind::Solution)
            ]
        );
        // Hele svaret settes også inn, med tallene slik de vises.
        assert_eq!(line.insert.as_deref(), Some("x = -2.645751311 ∨ x = 2.645751311"));
        same_value("x = -2.645751311 ∨ x = 2.645751311");
    }
}

#[test]
fn approximate_line_under_exact_answer() {
    let lines = lines(&["123456789/987654"]);
    assert_eq!(lines.len(), 2);
    // Et tall alene er ingen del av seg selv: hele linjen settes inn.
    assert!(lines.iter().all(|l| l.parts.is_empty()));
    assert_eq!(lines[1].insert.as_deref(), Some("125.0000395"));
}

#[test]
fn function_gives_its_right_side() {
    let lines = lines(&["f(x) := x^2 - 2x + 1"]);
    assert_eq!(picks(&lines[0]), [pick("x^2 - 2*x + 1", "x^2 - 2*x + 1", PickKind::Value)]);
    assert_eq!(lines[0].parts[0].latex, "f(x) = ");
}

#[test]
fn line_gives_its_right_side() {
    let lines = lines(&["Linje((1, 2), (3, 5))"]);
    assert_eq!(picks(&lines[0]), [pick("3*x/2 + 1/2", "3*x/2 + 1/2", PickKind::Value)]);
}

#[test]
fn equation_of_a_named_object_gives_its_right_side() {
    // Objektet er en linje eller et kjeglesnitt: høyresiden er flaten, uansett venstreside.
    for (row, right) in [("x + y = 3", "3"), ("g: 2x - y = 4", "4"), ("c: x^2 + y^2 = 4", "4")] {
        let lines = lines(&[row]);
        assert_eq!(picks(&lines[0]), [pick(right, right, PickKind::Value)], "{row}");
    }
}

#[test]
fn name_gives_its_value() {
    let lines = lines(&["a := 3/7"]);
    assert_eq!(picks(&lines[0]), [pick("3/7", "3/7", PickKind::Value)]);
}

#[test]
fn list_elements_are_picked_one_by_one() {
    let lines = lines(&["{1, -2, 3/4}"]);
    assert_eq!(
        picks(&lines[0]),
        [
            pick("1", "1", PickKind::Element),
            pick("-2", "-2", PickKind::Element),
            pick("3/4", "3/4", PickKind::Element)
        ]
    );
}

#[test]
fn points_are_whole() {
    let lines = lines(&["f(x) := x^2 - 4", "Nullpunkt(f)"]);
    let points: Vec<_> = lines.iter().skip(1).map(picks).collect();
    assert_eq!(
        points,
        [
            vec![pick("(-2, 0)", "(-2, 0)", PickKind::Value)],
            vec![pick("(2, 0)", "(2, 0)", PickKind::Value)]
        ]
    );
    // En liste av punkter har ett punkt per flate.
    let lines = self::lines(&["{(1, 2), (3, 4)}"]);
    assert_eq!(
        picks(&lines[0]),
        [pick("(1, 2)", "(1, 2)", PickKind::Element), pick("(3, 4)", "(3, 4)", PickKind::Element)]
    );
}

#[test]
fn matrix_is_whole() {
    let lines = lines(&["{{1, 2}, {3, 4}} * 2"]);
    assert!(lines[0].parts.is_empty(), "{:?}", lines[0].parts);
    assert_eq!(lines[0].insert.as_deref(), Some("{{2, 4}, {6, 8}}"));
}

#[test]
fn system_values_are_picked_one_by_one() {
    let lines = lines(&["Løs(x + y = 3, x - y = 1; x, y)"]);
    assert_eq!(
        picks(&lines[0]),
        [pick("2", "x = 2", PickKind::Value), pick("1", "y = 1", PickKind::Value)]
    );
}

#[test]
fn condition_is_never_a_pick() {
    let lines = lines(&["Løs(x^2 = a; x)"]);
    let line = &lines[0];
    assert!(line.condition.is_some());
    assert_eq!(
        picks(line),
        [
            pick("-sqrt(a)", "x = -sqrt(a)", PickKind::Solution),
            pick("sqrt(a)", "x = sqrt(a)", PickKind::Solution)
        ]
    );
    // Hele svaret er verdien, uten betingelsen.
    assert_eq!(line.insert.as_deref(), Some(line.value.text.as_str()));
    assert!(!line.value.text.contains("når"));
}

#[test]
fn periodic_solutions_leave_k_out() {
    let lines = lines(&["Løs(sin(x) = 1/2)"]);
    for (text, _, _) in picks(&lines[0]) {
        assert!(!text.contains('ℤ'), "{text}");
    }
    assert!(lines[0].parts.last().is_some_and(|p| p.pick.is_none() && p.latex.contains("mathbb")));
}

#[test]
fn cases_keep_conditions_out() {
    // Løsningen i hvert tilfelle er en flate; betingelsene og den tomme mengden er tekst.
    let lines = lines(&["Løs(a*x = 1; x)"]);
    assert_eq!(picks(&lines[0]), [pick("1/a", "x = 1/a", PickKind::Solution)]);
    let text: String =
        lines[0].parts.iter().filter(|p| p.pick.is_none()).map(|p| p.latex.as_str()).collect();
    assert!(text.contains("når") && text.contains(r"\neq 0"), "{text}");
    // Hele svaret har betingelser i seg og settes ikke inn.
    assert_eq!(lines[0].insert, None);
}

#[test]
fn every_part_reads_back_in_a_session() {
    // Delene fra en økt settes inn i samme økt, slik eleven gjør.
    let mut s = Session::new();
    let CasResult::Ok { row } = s.cas_eval(1, "Løs(x^2 - 5x + 6 = 0)", CasMode::Exact) else {
        panic!()
    };
    let texts: Vec<_> = picks(&row.result[0]).into_iter().map(|p| p.0).collect();
    assert_eq!(texts, ["2", "3"]);
}
