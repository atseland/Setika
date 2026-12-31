//! Regneark, statistikk og verditabell gjennom `Session`.

use crate::common::{eval, put, put_at, rpc};
use setika_api::{CellKind, Host, InputResult, Session};

fn rows(s: &Session, range: &str) -> String {
    s.sheet_copy(range, false).expect("gyldig område")
}

#[test]
fn formulas_fill_with_relative_references() {
    let mut s = Session::new();
    s.sheet_paste("A1", "1\t=A1*10\n2\n3\n").unwrap();
    s.sheet_fill("B1", true, 2).unwrap();
    assert_eq!(rows(&s, "B1:B3"), "10\n20\n30");
    assert_eq!(s.sheet_copy("B3", true).unwrap(), "=A3*10");
    assert!(s.dirty());
    assert!(s.undo());
    assert_eq!(rows(&s, "B1:B3"), "10\n\n");
}

#[test]
fn point_list_and_pairs_from_two_columns() {
    let mut s = Session::new();
    s.sheet_paste("A1", "x\ty\n1\t3\n2\t5\n3\t7").unwrap();
    let InputResult::Ok { object } = s.sheet_make_list("A1:B4", true) else { panic!("listen") };
    assert_eq!(object.text, "liste1 := {(A2, B2), (A3, B3), (A4, B4)}");

    // «Regresjon …» i statistikkdialogen sender tallparene; overskriftsraden hoppes over (D348).
    assert_eq!(s.stats_pairs("A1:B4").unwrap(), vec![[1.0, 3.0], [2.0, 5.0], [3.0, 7.0]]);
    assert_eq!(s.stats_pairs("A1:A4").unwrap_err().code, "sheetTwoColumns");
    // To kolonner uten et eneste tallpar.
    s.sheet_paste("D1", "Buss\t12\nBil\t7").unwrap();
    assert_eq!(s.stats_pairs("D1:E2").unwrap_err().code, "sheetTwoColumns");
}

#[test]
fn one_variable_statistics() {
    let mut s = Session::new();
    s.sheet_paste("A1", "2\n4\n4\n4\n5\n5\n7\n9").unwrap();
    let stats = s.stats_one("A1:A8").unwrap();
    let value = |key: &str| stats.rows.iter().find(|r| r.key == key).unwrap().value.clone();
    assert_eq!(value("mean"), "5");
    assert_eq!(value("median"), "4.5");
    assert_eq!(value("stdPopulation"), "2");
    assert_eq!(stats.bins.iter().map(|b| b.count).sum::<usize>(), 8);
    assert!(s.stats_one("C1:C3").is_err());
}

/// L4-G-01 og L4-G-03 i statistikkdialogen: største verdi telles, og en verdi på en indre
/// klassegrense havner i klassen som starter der. 0, 0.1, … 0.4 gir tre klasser: Sturges.
#[test]
fn dialog_histogram_counts_every_value_once() {
    let mut s = Session::new();
    s.sheet_paste("A1", "0.2\n0.9").unwrap();
    let counts = |s: &Session, range| -> Vec<usize> {
        s.stats_one(range).unwrap().bins.iter().map(|b| b.count).collect()
    };
    assert_eq!(counts(&s, "A1:A2"), vec![1, 1]);
    s.sheet_paste("B1", "0\n0.1\n0.2\n0.3\n0.4").unwrap();
    let bins = counts(&s, "B1:B5");
    assert_eq!(bins.iter().sum::<usize>(), 5, "{bins:?}");
    // Sturges gir 4 klasser, og 0.3 hører til [0.3, 0.4].
    assert_eq!(bins, vec![1, 1, 1, 2]);
}

#[test]
fn table_of_values_and_manual_points() {
    let mut s = Session::new();
    eval(&mut s, "f(x) = x^2");
    let id = s.table_functions()[0].id;
    let table = s.table_values(&[id], -1.0, 1.0, 0.5).unwrap();
    let flat: Vec<_> = table.rows.iter().map(|r| format!("{} {}", r.x, r.values[0])).collect();
    assert_eq!(flat, ["-1 1", "-0.5 0.25", "0 0", "0.5 0.25", "1 1"]);
    assert!(s.table_values(&[id], 0.0, 1.0, -1.0).is_err());
    assert!(s.table_values(&[id], 0.0, 1e9, 1.0).unwrap().truncated);

    for (start, end, step) in [(0.0, 1.0, 1e-300), (0.0, 1e20, 1.0), (0.0, 1e300, 1e-5)] {
        let table = s.table_values(&[], start, end, step).unwrap();
        assert!(table.truncated, "{start} {end} {step}");
        assert!(!table.rows.is_empty(), "{start} {end} {step}");
    }
    let row = |x: &str, y: &str| [x.to_owned(), y.to_owned()];
    let list = s.table_manual_set(None, &[row("1", "2.5"), row("", "")]).unwrap();
    assert_eq!(s.table_manual()[0].rows, [row("1", "2.5")]);
    let again = s.table_manual_set(list, &[row("1", "2"), row("-3", "4")]).unwrap();
    assert_eq!(again, list);
    assert_eq!(s.table_manual()[0].rows, [row("1", "2"), row("-3", "4")]);
    assert!(s.table_manual_set(list, &[row("1", "")]).is_err());
    assert_eq!(s.table_manual_set(list, &[]).unwrap(), None);
    assert!(s.table_manual().is_empty());
}

/// A3 og A4: x har ikke avrundingsrest, så rader på en grense er riktige, og `?` står der
/// funksjonen ikke er definert, også når bare en mellomregning er uendelig.
#[test]
fn table_values_at_boundaries_and_undefined_points() {
    let column = |formula: &str, start: f64, end: f64, step: f64| {
        let mut s = Session::new();
        eval(&mut s, formula);
        let id = s.table_functions()[0].id;
        let rows = s.table_values(&[id], start, end, step).unwrap().rows;
        rows.into_iter().map(|r| format!("{} {}", r.x, r.values[0])).collect::<Vec<_>>()
    };
    let last = |formula: &str, end: f64, step: f64| column(formula, 0.0, end, step).pop().unwrap();
    assert_eq!(last("f(x) := x^2, 0<=x<=0.6", 0.6, 0.1), "0.6 0.36");
    assert_eq!(last("f(x) := Hvis(x<=0.3, 1, 2)", 0.3, 0.1), "0.3 1");
    assert_eq!(last("f(x) := sqrt(0.6-x)", 0.6, 0.1), "0.6 0");
    assert_eq!(last("f(x) := 1/(x-0.6)", 0.6, 0.1), "0.6 ?");
    assert_eq!(last("f(x) := x^2-0.01", 0.1, 0.1), "0.1 0");
    assert_eq!(column("f(x) := x-0.1-0.2", -0.3, 0.3, 0.3), ["-0.3 -0.6", "0 -0.3", "0.3 0"]);
    // Steg uten et kort desimaltall, og steg som er små i seg selv.
    let quarter = std::f64::consts::FRAC_PI_2;
    let sines = column("f(x) := sin(x)", 0.0, 4.0 * quarter, quarter);
    let values: Vec<_> = sines.iter().map(|r| r.split(' ').next_back().unwrap()).collect();
    assert_eq!(values, ["0", "1", "0", "-1", "0"]);
    assert_eq!(last("f(x) := x", 1.0, 1.0 / 3.0), "1 1");
    assert_eq!(column("f(x) := x*10^20", 1e-20, 3e-20, 1e-20).len(), 3);
    assert!(column("f(x) := x*10^20", 1e-20, 3e-20, 1e-20)[2].ends_with(" 3"));

    for formula in ["1/x", "ln(x)", "e^(-1/x)", "1/(1/x)", "1/ln(x)", "atan(1/x)"] {
        assert_eq!(column(&format!("f(x) := {formula}"), 0.0, 0.0, 1.0), ["0 ?"], "{formula}");
    }
    assert_eq!(column("f(x) := e^x", 710.0, 710.0, 1.0), ["710 ?"]);
}

/// A4: også en funksjon fra CAS brukt i en celle, og den nullen en differanse etterlater.
#[test]
fn functions_in_cells_follow_the_same_rules() {
    let mut s = Session::new();
    eval(&mut s, "f(x) := 2/(1/x)");
    eval(&mut s, "g(x) := x-0.1-0.2");
    for (cell, input) in [("A1", "=f(0)"), ("A2", "=g(0.3)"), ("A3", "=f(4)")] {
        s.sheet_set(cell, input).unwrap();
    }
    assert_eq!(rows(&s, "A1:A3"), "#TALL\n0\n8");
}

#[test]
fn csv_uses_a_period_and_says_when_a_comma_is_kept_as_text() {
    let mut s = Session::new();
    s.sheet_import_csv("A1", "\u{feff}a;b\r\n1.5;=A2*2\r\n").unwrap();
    assert_eq!(rows(&s, "A1:B2"), "a\tb\n1.5\t3");
    assert_eq!(s.sheet_csv(), "a,b\r\n1.5,3\r\n");
    // En enkelt kolonne har ikke noe skilletegn, og kommaet gjør ikke feltene til tall.
    let notice = s.sheet_import_csv("D1", "tall\n1,5\n2,25\n").unwrap_err();
    assert_eq!(
        (notice.code.as_str(), notice.text_param("count")),
        ("sheet.numbersAsText", Some("2"))
    );
    assert_eq!(rows(&s, "D2:E3"), "1,5\t\n2,25\t");
    s.sheet_use_points("D1:D3").unwrap();
    assert_eq!(s.sheet_cell("D2").unwrap().kind, CellKind::Number);
    assert_eq!(rows(&s, "D2:E3"), "1.5\t\n2.25\t");
}

/// A2: tall fra et annet program med mellomrom mellom tusenene er tall. Det som ikke er et entydig
/// tall her, telles i meldingen, og knappen gjør alt sammen om til tall. Likt for innliming, CSV
/// og det som skrives rett inn.
#[test]
fn numbers_from_other_programs_are_numbers_or_counted() {
    let mut s = Session::new();
    s.sheet_paste("A1", "Beløp\n1\u{a0}234\n2\u{202f}500\n980\n–14").unwrap();
    s.sheet_set("B1", "=Sum(A2:A5)").unwrap();
    assert_eq!(rows(&s, "B1"), "4700");
    assert_eq!(s.stats_one("A1:A5").unwrap().rows[0].value, "4");

    let fields = ["1 234,50", "1.234,50", "5 000 kr", "7"];
    let mut from_paste = Session::new();
    let mut from_csv = Session::new();
    let pasted = from_paste.sheet_paste("A1", &fields.join("\n")).unwrap_err();
    let read = from_csv.sheet_import_csv("A1", &format!("{};\n", fields.join(";\n"))).unwrap_err();
    for (mut s, notice) in [(from_paste, pasted), (from_csv, read)] {
        assert_eq!(notice.code, "sheet.numbersAsText");
        assert_eq!(notice.text_param("count"), Some("3"));
        assert_eq!(rows(&s, "A1:A4"), fields.join("\n"), "teksten står som den var");
        s.sheet_use_points("A1:A4").unwrap();
        s.sheet_set("B1", "=Sum(A1:A4)").unwrap();
        assert_eq!(rows(&s, "B1"), "7476");
        assert!(s.undo() && s.undo());
        assert_eq!(rows(&s, "A1"), "1 234,50");
    }

    let mut s = Session::new();
    s.sheet_set("A1", "1 234").unwrap();
    assert_eq!(s.sheet_cell("A1").unwrap().input, "1234");
    let comma = s.sheet_set("A1", "1 234,50").unwrap_err();
    assert_eq!((comma.code.as_str(), comma.text_param("name")), ("decimalComma", Some("1234.50")));
    assert_eq!(rows(&s, "A1"), "1234", "cellen står");
    assert_eq!(s.sheet_set("A2", "500 kr").unwrap_err().code, "sheet.numbersAsText");
    assert_eq!(rows(&s, "A2"), "500 kr");
    s.sheet_set("A3", "12 stk").unwrap();
}

/// L4-C-8 (R2-STAT): uten overskrift kan `5,5` være to tall eller ett tall med desimalkomma.
/// Filen leses som to kolonner, som før og som regnearket selv skriver CSV, men det sies fra.
#[test]
fn csv_with_one_comma_on_every_line_says_it_was_split() {
    let mut s = Session::new();
    let notice = s.sheet_import_csv("A1", "5,5\n6,25\n").unwrap_err();
    assert_eq!(notice.code, "sheet.csvCommaColumns");
    assert_eq!(rows(&s, "A1:B2"), "5\t5\n6\t25");
    // Regnearkets egen CSV med to kolonner leses tilbake som to kolonner, uten å si at de er delt
    // (E38 punkt 15): feltene står i anførselstegn, så filen kan ikke være én kolonne med komma.
    let mut t = Session::new();
    assert_eq!(s.sheet_csv(), "\"5\",\"5\"\r\n\"6\",\"25\"\r\n");
    t.sheet_import_csv("A1", &s.sheet_csv()).unwrap();
    assert_eq!(rows(&t, "A1:B2"), "5\t5\n6\t25");
    assert_eq!(t.sheet_cell("A1").unwrap().kind, CellKind::Number);
    // Med flere kolonner, eller en linje uten komma, er det ingenting å si fra om.
    let mut u = Session::new();
    u.sheet_import_csv("A1", "1,2,3\n4,5,6\n").unwrap();
    u.sheet_import_csv("A5", "x,y\n1,2\n").unwrap();
}

#[test]
fn the_sheet_is_saved_with_the_document() {
    let mut s = Session::new();
    eval(&mut s, "a = 2");
    s.sheet_set("A1", "=a*21").unwrap();
    s.sheet_set("B1", "tekst").unwrap();
    s.sheet_bold("B1", true).unwrap();
    s.sheet_column_width(0, Some(120)).unwrap();
    eval(&mut s, "P = (A1, 1)");
    let document = s.to_document().unwrap();
    let mut loaded = Session::new();
    loaded.load_document(&document).unwrap();
    assert_eq!(rows(&loaded, "A1:B1"), "42\ttekst");
    assert!(loaded.sheet_cell("B1").unwrap().bold);
    assert_eq!(loaded.sheet_view(0, 10, 0, 5).widths, [(0, 120)]);
    assert_eq!(loaded.objects().len(), 2);
    assert!(!loaded.dirty());
}

/// Grovt tak, så en omregning ved draing ikke blir kvadratisk i antall celler.
#[test]
fn dragging_a_slider_stays_fast_with_many_formulas() {
    let mut s = Session::new();
    eval(&mut s, "a = 1");
    s.sheet_set("A1", "=a").unwrap();
    s.sheet_set("A2", "=A1+a").unwrap();
    s.sheet_fill("A2", true, 1998).unwrap();
    eval(&mut s, "b = A2000");
    let a = s.objects()[0].id;
    let started = std::time::Instant::now();
    for step in 0..10 {
        assert!(s.set_slider(a, f64::from(step) / 10.0, Some(1)));
    }
    assert!(started.elapsed().as_secs() < 5, "{:?}", started.elapsed());
    assert_eq!(s.sheet_copy("A2000", false).unwrap(), "1800");
}

#[test]
fn long_object_names_work_in_formulas_after_reopening() {
    let mut s = Session::new();
    assert!(matches!(eval(&mut s, "fart := 3"), InputResult::Ok { .. }));
    s.sheet_set("A1", "=fart*2").unwrap();
    assert_eq!(rows(&s, "A1"), "6");
    let mut loaded = Session::new();
    loaded.load_document(&s.to_document().unwrap()).unwrap();
    assert_eq!(rows(&loaded, "A1"), "6");
}

/// #74: de norske og engelske Excel-navnene med punktum leses som funksjonene appen har (D46),
/// og et ukjent funksjonsnavn i store bokstaver foreslår en hjelpekolonne (D13), også med
/// arkets egne navneregler (gangetegn kreves, D357).
#[test]
fn excel_names_with_a_period_and_unknown_functions_in_capitals() {
    let mut s = Session::new();
    s.sheet_paste("A1", "1\n2\n1\n4").unwrap();
    let text = |s: &mut Session, f: &str| {
        s.sheet_set("B1", f).unwrap();
        s.sheet_cell("B1").unwrap()
    };
    for (f, want) in [
        ("=ANTALL.HVIS(A1:A4;1)", "2"),
        ("=antall.hvis(A1:A4; 1)", "2"),
        ("=COUNTIF(A1:A4;1)", "2"),
        ("=STDAV.S(A1:A4)", "1.414"),
        ("=STDEV.S(A1:A4)", "1.414"),
        ("=STDAV.P(A1:A4)", "1.225"),
        ("=STDEV.P(A1:A4)", "1.225"),
        ("=VARIANS(A1:A4)", "2"),
        ("=VARIANS.S(A1:A4)", "2"),
        ("=VAR.S(A1:A4)", "2"),
        ("=VARIANS.P(A1:A4)", "1.5"),
        ("=VAR.P(A1:A4)", "1.5"),
    ] {
        let cell = text(&mut s, f);
        assert_eq!(cell.text, want, "{f}: {cell:?}");
    }
    for (f, name) in [
        ("=ANTALL.TOM(A1:A4)", "ANTALL.TOM"),
        ("=SUMIF(A1:A4;1)", "SUMIF"),
        ("=VLOOKUP(1;A1:A4;1)", "VLOOKUP"),
        ("=foo(2)", "foo"),
        ("=Foo(2)", "Foo"),
    ] {
        let cell = text(&mut s, f);
        let error = cell.error.as_ref().unwrap_or_else(|| panic!("{f}: {cell:?}"));
        assert_eq!(error.code, "cell.unknownFunction", "{f}: {cell:?}");
        assert_eq!(error.params["name"], name.into(), "{f}: {cell:?}");
    }
    // Navnet står som eleven skrev det når formelen fylles nedover og kopieres.
    s.sheet_set("C1", "=ANTALL.HVIS(A$1:A1;1)").unwrap();
    s.sheet_fill("C1", true, 3).unwrap();
    assert_eq!(s.sheet_copy("C4", true).unwrap(), "=ANTALL.HVIS(A$1:A4;1)");
    assert_eq!(rows(&s, "C1:C4"), "1\n1\n2\n2");
}

/// #74: forslaget om en hjelpekolonne gjelder bare navn appen ikke kjenner. Et definert navn foran
/// `(` leses som før (her som et produkt; se rapporten for #74 om D357 i regnearket).
#[test]
fn a_known_name_before_a_parenthesis_is_not_an_unknown_function() {
    let mut s = Session::new();
    eval(&mut s, "pris := 5");
    s.sheet_set("A1", "2").unwrap();
    s.sheet_set("B1", "=pris(A1+1)").unwrap();
    let cell = s.sheet_cell("B1").unwrap();
    assert!(cell.error.as_ref().is_none_or(|e| e.code != "cell.unknownFunction"), "{cell:?}");
}

fn input_of(s: &Session, cell: &str) -> String {
    s.sheet_cell(cell).unwrap().input
}

fn note_of(s: &Session, row: usize) -> Option<(String, String)> {
    let note = s.cas_rows()[row - 1].note.clone()?;
    Some((note.code, note.params.get("name").map(ToString::to_string).unwrap_or_default()))
}

/// #256: `A1` skrevet etter at utklippet er limt inn, viser til den tomme cellen, og en ny
/// innliming av det samme utklippet skriver den ikke om. Etter «angre» følger formlene med igjen.
#[test]
fn a_second_paste_of_a_cut_does_not_rewrite_new_formulas() {
    let mut s = Session::new();
    s.sheet_set("A1", "3").unwrap();
    s.sheet_set("E1", "=A1").unwrap();
    let text = s.sheet_clip("A1", true).unwrap();
    s.sheet_clear("A1").unwrap();
    s.sheet_paste_clip("B1", &text).unwrap();
    assert_eq!(input_of(&s, "E1"), "=B1");
    s.sheet_set("D1", "=A1").unwrap();
    s.sheet_paste_clip("C1", &text).unwrap();
    assert_eq!(input_of(&s, "D1"), "=A1");
    assert_eq!(input_of(&s, "E1"), "=B1");
    assert_eq!(input_of(&s, "C1"), "3");
    // Tilbake til før den første innlimingen, og lim inn et annet sted.
    for _ in 0..3 {
        assert!(s.undo());
    }
    assert_eq!(input_of(&s, "E1"), "=A1");
    s.sheet_paste_clip("C5", &text).unwrap();
    assert_eq!(input_of(&s, "E1"), "=C5");
    assert!(s.undo());
    assert!(s.redo());
    s.sheet_set("D1", "=A1").unwrap();
    s.sheet_paste_clip("C6", &text).unwrap();
    assert_eq!(input_of(&s, "D1"), "=A1");
    // Et nytt utklipp av den samme cellen er en ny flytting.
    s.sheet_set("A1", "4").unwrap();
    let text = s.sheet_clip("A1", true).unwrap();
    s.sheet_clear("A1").unwrap();
    s.sheet_paste_clip("A9", &text).unwrap();
    assert_eq!(input_of(&s, "D1"), "=A9");
}

/// Utklippet er brukt også når det bare ble limt inn, fordi det sto noe nytt i cellen: en ny `=A1`
/// skrives ikke om når det limes inn en gang til.
#[test]
fn a_cut_pasted_over_new_content_is_used() {
    let mut s = Session::new();
    s.sheet_set("A1", "3").unwrap();
    let text = s.sheet_clip("A1", true).unwrap();
    s.sheet_clear("A1").unwrap();
    s.sheet_set("A1", "7").unwrap();
    s.sheet_paste_clip("B1", &text).unwrap();
    s.sheet_clear("A1").unwrap();
    s.sheet_set("D1", "=A1").unwrap();
    s.sheet_paste_clip("C1", &text).unwrap();
    assert_eq!(input_of(&s, "D1"), "=A1");
    assert_eq!((input_of(&s, "B1"), input_of(&s, "C1")), ("3".into(), "3".into()));
    // Angret er utklippet ubrukt igjen, som ved en flytting.
    for _ in 0..5 {
        assert!(s.undo());
    }
    assert_eq!(input_of(&s, "A1"), "");
    s.sheet_set("D1", "=A1").unwrap();
    s.sheet_paste_clip("C1", &text).unwrap();
    assert_eq!(input_of(&s, "D1"), "=C1");
}

/// Funksjonene bare arket har, regnes ut i arket også uten en celle i argumentet.
#[test]
fn sheet_functions_of_numbers_are_calculated_inside_other_functions() {
    let mut s = Session::new();
    for (formula, shown) in [
        ("=Maks(ROUND(0.25; 1))", "0.3"),
        ("=Min(0=0.5; 2)", "0"),
        ("=Sum(2<>1)", "1"),
        ("=Maks(1; 2)", "2"),
    ] {
        s.sheet_set("A1", formula).unwrap();
        assert_eq!(s.sheet_cell("A1").unwrap().text, shown, "{formula}");
    }
}

/// Formlene følger når et objekt får nytt navn, som radene og definisjonene gjør.
#[test]
fn formulas_follow_when_an_object_is_renamed() {
    fn rename(s: &mut Session, old: &str, new: &str) {
        let id = crate::common::id(s, old);
        let patch = serde_json::from_value(serde_json::json!({ "name": new })).unwrap();
        s.update_objects(&[id], &patch);
        assert_eq!(crate::common::id(s, new), id);
    }
    let mut s = Session::new();
    for text in ["f(x) = x^2", "f'(x)", "P = (1, 2)", "s = 2", "k = 3", "α = 4"] {
        eval(&mut s, text);
    }
    let cells = [
        ("A1", "3"),
        ("B1", "=2A1 + 2f(2) + f(A1)"),
        ("B2", "=x(P)*s"),
        ("B3", "=2k*s + s^2"),
        ("B4", "=Hvis(A1 > s; \"s og f(2)\"; s)"),
        ("B5", "=f'(2)"),
        ("B6", "=2α + α*s"),
        ("B7", "=SUM(A1; s)"),
        ("B8", "=A1*2"),
        ("B9", "s"),
    ];
    for (cell, text) in cells {
        s.sheet_set(cell, text).unwrap();
    }
    let shown = |s: &Session| cells.map(|(c, _)| s.sheet_cell(c).unwrap().text);
    let before = shown(&s);
    assert!(before.iter().all(|t| !t.starts_with('#')), "{before:?}");
    let written = |s: &Session| cells.map(|(c, _)| input_of(s, c));
    let first = written(&s);
    for (old, new) in [("f", "q"), ("P", "R"), ("s", "rente"), ("α", "v")] {
        rename(&mut s, old, new);
        assert_eq!(shown(&s), before, "{new}");
    }
    assert_eq!(
        written(&s),
        [
            "3",
            "=2A1 + 2q(2) + q(A1)",
            "=x(R)*rente",
            "=2k*rente + rente^2",
            "=Hvis(A1 > rente; \"s og f(2)\"; rente)",
            "=q'(2)",
            "=2v + v*rente",
            "=SUM(A1; rente)",
            "=A1*2",
            "s",
        ]
    );
    // Verdien følger fortsatt objektet, og «angre» tar navnet og formlene i ett steg.
    let last = written(&s);
    assert!(s.undo());
    assert_eq!(input_of(&s, "B6"), "=2α + α*rente");
    for _ in 0..3 {
        assert!(s.undo());
    }
    assert_eq!((written(&s), shown(&s)), (first, before.clone()));
    for _ in 0..4 {
        assert!(s.redo());
    }
    assert_eq!((written(&s), shown(&s)), (last, before));
}

/// #256 (D116): CAS leser ikke cellene, og raden sier det når navnet er en celle med innhold.
#[test]
fn a_row_with_the_name_of_a_filled_cell_says_that_it_is_a_letter() {
    let mut s = Session::new();
    for (cell, text) in [("B2", "3"), ("B3", "4")] {
        s.sheet_set(cell, text).unwrap();
    }
    put(&mut s, "liste1 := {B2, B3}");
    put(&mut s, "p := B3");
    put(&mut s, "2C7 + 1");
    put(&mut s, "Løs(B3 + 1 = 3, B3)");
    put(&mut s, "Snitt(liste1)");
    let told = |cell: &str| Some(("cas.cellName".to_owned(), cell.to_owned()));
    assert_eq!(note_of(&s, 1), told("B2"));
    assert_eq!(note_of(&s, 2), told("B3"));
    assert_eq!(note_of(&s, 3), None, "tom celle");
    assert_eq!(note_of(&s, 4), None, "den ukjente i likningen");
    assert_eq!(note_of(&s, 5), told("B2"));
    // Cellene endres uten at radene regnes ut på nytt.
    s.sheet_set("C7", "1").unwrap();
    assert_eq!(note_of(&s, 3), told("C7"));
    s.sheet_clear("B2:B3").unwrap();
    assert_eq!(note_of(&s, 1), None);
    assert!(s.undo());
    assert_eq!(note_of(&s, 1), told("B2"));
    // Navnet er definert i CAS.
    let mut s = Session::new();
    s.sheet_set("B3", "4").unwrap();
    put(&mut s, "B3 := 7");
    put(&mut s, "B3 + 1");
    assert_eq!((note_of(&s, 1), note_of(&s, 2)), (None, None));
    // Objektet leser cellen, og radene under regner med verdien. Raden viser bokstaven, så
    // merknaden sier hvor verdien i grafikken kommer fra (N2).
    put(&mut s, "f(x) := A1*x");
    assert_eq!(note_of(&s, 3), None, "tom celle");
    s.sheet_set("A1", "4").unwrap();
    let linked = Some(("cas.cellLinked".to_owned(), "A1".to_owned()));
    assert_eq!(note_of(&s, 3), linked);
    assert_eq!(crate::common::answer(&put(&mut s, "f(2)")), "8");
    put(&mut s, "Q := (2A1, f(1))");
    assert_eq!(note_of(&s, 5), linked);
    put(&mut s, "Linje((0, 0), (1, A1))");
    assert_eq!(note_of(&s, 6), linked);
    s.sheet_clear("A1").unwrap();
    assert_eq!((note_of(&s, 3), note_of(&s, 5)), (None, None));
    assert!(s.undo());
    assert_eq!((note_of(&s, 3), note_of(&s, 5)), (linked.clone(), linked));
    let mut host = Host::new(None);
    host.session.sheet_set("A1", "4").unwrap();
    rpc(&mut host, "sheet_make_list", serde_json::json!({ "range": "A1:A1", "points": false }));
    assert_eq!(host.session.cas_rows()[0].input, "liste1 := {A1}");
    assert_eq!(note_of(&host.session, 1), None);
}

/// #256 (D400): et tall som bare finnes i CAS, og cellen sier at regnearket ikke leser det.
#[test]
fn a_cell_with_a_name_from_cas_says_that_the_sheet_does_not_read_it() {
    let mut s = Session::new();
    put(&mut s, "k := 100");
    put(&mut s, "rente := 5");
    for (cell, text) in [("A1", "=k*2"), ("A2", "=rente*2"), ("A3", "=q*2"), ("A4", "=Sum(k)")] {
        s.sheet_set(cell, text).unwrap();
    }
    let code = |s: &Session, cell: &str| s.sheet_cell(cell).unwrap().error.map(|e| e.code);
    assert_eq!(code(&s, "A1").as_deref(), Some("cell.casName"));
    assert_eq!(code(&s, "A2").as_deref(), Some("cell.casName"));
    assert_eq!(code(&s, "A3").as_deref(), Some("unknownName"));
    assert_eq!(s.sheet_view(0, 1, 0, 1).cells[0].error.as_ref().unwrap().code, "cell.casName");
    assert!(s.cas_delete(1));
    assert_eq!(code(&s, "A1").as_deref(), Some("unknownName"));
}

/// #256: `2A1` er 2 ganger cellen, også når cellen flyttes eller et navn byttes.
#[test]
fn a_number_before_a_name_is_kept_when_the_name_changes() {
    let mut s = Session::new();
    s.sheet_set("A1", "3").unwrap();
    s.sheet_make_list("A1:A1", false);
    put_at(&mut s, 1, "liste1 := {2A1, A1}");
    let text = s.sheet_clip("A1", true).unwrap();
    s.sheet_clear("A1").unwrap();
    s.sheet_paste_clip("B7", &text).unwrap();
    assert_eq!(s.cas_rows()[0].input, "liste1 := {2B7, B7}");
    let mut s = Session::new();
    put(&mut s, "P := (1, 2)");
    put(&mut s, "g(x) := x^2");
    put(&mut s, "h(x) := 2g(x) + 3x");
    let id = crate::common::id(&s, "g");
    let patch = serde_json::from_value(serde_json::json!({ "name": "q" })).unwrap();
    s.update_objects(&[id], &patch);
    assert_eq!(s.cas_rows()[2].input, "h(x) := 2q(x) + 3x");
}

/// #256: lista står i en rad som feiler, så navnet har ingen verdi. Ingen kommando regner da som
/// om navnet var et tall eller en funksjon.
#[test]
fn a_list_from_a_failed_row_is_not_a_number_or_a_function() {
    let mut s = Session::new();
    put(&mut s, "liste1 := {1, 2, 3}");
    let commands = ["Snitt", "Sum", "Produkt", "Antall", "Maks", "Min", "Median"];
    for name in commands {
        put(&mut s, &format!("{name}(liste1)"));
    }
    assert!(s.cas_rows().iter().all(|r| r.error.is_none()));
    put_at(&mut s, 1, "liste1 := {1, 2, 1/0}");
    for (row, name) in s.cas_rows()[1..].iter().zip(commands) {
        assert_eq!(row.error.as_ref().map(|e| &*e.code), Some("list.notAList"), "{name}");
    }
    put_at(&mut s, 1, "liste1 := {1, 2, 6}");
    assert_eq!(s.cas_rows()[1].result[0].value.text, "3");
}
