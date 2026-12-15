//! Kommandonavn som objektnavn (GEO-1): de avvises.

use skolecas_geo::spreadsheet::CellRef;
use skolecas_geo::{Construction, GeoError};

fn input(c: &mut Construction, text: &str) -> Result<(), GeoError> {
    let expr = c.parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    c.input(expr).map(|_| ())
}

fn typed(lines: &[&str]) -> Construction {
    let mut c = Construction::new();
    for line in lines {
        input(&mut c, line).unwrap_or_else(|e| panic!("{line}: {e}"));
    }
    c
}

fn number(c: &Construction, name: &str) -> f64 {
    let id = c.find(name).unwrap_or_else(|| panic!("{name} mangler"));
    c.value(id)
        .and_then(skolecas_geo::GeoValue::as_number)
        .unwrap_or_else(|| panic!("{name} er ikke et tall"))
}

fn reloaded(c: &Construction) -> Construction {
    let records = c.export().expect("kan lagres");
    Construction::import(&records, c.rows().to_vec()).expect("kan åpnes")
}

#[test]
fn command_names_cannot_name_objects() {
    for line in [
        "Snitt = 3",
        "Element = 2",
        "Sorter = 2",
        "Binomisk = 3",
        "Rang = 3",
        "Median = 3",
        "RegLin = 3",
        "Løs = 3",
        "Snitt(x) = 2x",
        "Sum(x) := 2x",
    ] {
        let mut c = typed(&["l = {1, 5, 9}"]);
        let name = line.split([' ', '(']).next().unwrap();
        let result = c.parse(line).map(|e| c.input(e));
        assert!(
            matches!(&result, Ok(Err(GeoError::ReservedName(n))) if n == name),
            "{line}: {result:?}"
        );
        assert_eq!(c.find(name), None, "{line}");
    }
}

#[test]
fn objects_cannot_be_renamed_to_command_names() {
    let mut c = typed(&["k = 3"]);
    let k = c.find("k").unwrap();
    for name in ["Snitt", "Element", "Sorter", "Binomisk", "Rang"] {
        assert_eq!(c.rename(k, name), Err(GeoError::ReservedName(name.to_owned())));
    }
    c.rename(k, "snitt").expect("små bokstaver er brukerens egne navn");
}

#[test]
fn own_lower_case_names_win_over_commands() {
    let mut c = typed(&["radius := 3", "areal(x) := x^2", "q = areal(radius)"]);
    assert_eq!(number(&c, "q"), 9.0);
    input(&mut c, "s = radius (1 + 1)").unwrap();
    assert_eq!(number(&c, "s"), 6.0);
}

/// Et kall skrevet med små bokstaver lagres med den registrerte skrivemåten, så et senere objekt
/// med samme navn med små bokstaver ikke endrer tolkningen ved lasting.
#[test]
fn stored_calls_survive_an_object_with_the_same_lower_case_name() {
    let mut c = typed(&["l = {1, 5, 9}", "m = median(l)", "r = rang([[1, 2], [3, 4]])"]);
    input(&mut c, "median := 3").unwrap();
    input(&mut c, "rang := 7").unwrap();
    let c = reloaded(&c);
    assert_eq!(number(&c, "m"), 5.0);
    assert_eq!(number(&c, "r"), 2.0);
}

#[test]
fn r2_cannot_name_objects() {
    for line in ["R2 = 3", "R2 := 3", "R2(x) := 2x"] {
        let mut c = typed(&["k = 3"]);
        let result = c.parse(line).map(|e| c.input(e));
        assert!(
            matches!(&result, Ok(Err(GeoError::ReservedName(n))) if n == "R2"),
            "{line}: {result:?}"
        );
        assert_eq!(c.find("R2"), None, "{line}");
    }
    let mut c = typed(&["k = 3"]);
    let k = c.find("k").unwrap();
    assert_eq!(c.rename(k, "R2"), Err(GeoError::ReservedName("R2".to_owned())));
    assert!(skolecas_geo::is_reserved_command_name("R2"));
    // Små bokstaver er brukerens egne navn, og `r2(…)` er et produkt med dem.
    c.rename(k, "r2").expect("r2 er brukerens");
    input(&mut c, "p = r2(1 + 1)").unwrap();
    assert_eq!(number(&c, "p"), 6.0);
}

/// `R2(f)` er forklaringsgraden også når samme tekst bruker cellen R2.
#[test]
fn r2_is_a_call_next_to_the_cell_r2() {
    let mut c = typed(&["l = {(0, 0), (1, 1), (2, 3)}", "f(x) = RegLin(l)", "g = R2(f)"]);
    let expected = number(&c, "g");
    c.edit_sheet(|sheet, env| {
        sheet.set(CellRef::from_symbol("R2").expect("cellenavn"), "5", env);
        Ok(())
    })
    .unwrap();
    for (line, name, value) in [
        ("q = R2(f) + R2", "q", expected + 5.0),
        ("s = 2 R2 + R2 (f)", "s", 10.0 + expected),
        ("t = R2*R2(f)", "t", 5.0 * expected),
    ] {
        input(&mut c, line).unwrap_or_else(|e| panic!("{line}: {e}"));
        assert!((number(&c, name) - value).abs() < 1e-9, "{line}: {}", number(&c, name));
    }
    let records = c.export().expect("kan lagres");
    Construction::check_records(&records).expect("kan leses");
}

/// Hvert kommandonavn avvises som objektnavn, eller kan brukes uten at dokumentet blir uleselig.
#[test]
fn no_object_name_makes_a_document_unreadable() {
    let names = skolecas_geo::engine_command_names()
        .chain(skolecas_cas::command_names())
        .chain(skolecas_num::distribution_command_names());
    for name in names {
        for written in [name.to_owned(), name.to_lowercase()] {
            let mut c = typed(&[
                "l = {1, 5, 9}",
                "m = Median(l)",
                "s = Sorter(l)",
                "p = {(0, 0), (1, 1), (2, 3)}",
                "f(x) = RegLin(p)",
                "g = R2(f)",
                "k = 3",
            ]);
            let k = c.find("k").unwrap();
            if c.rename(k, &written).is_ok() {
                assert!(!skolecas_geo::is_reserved_command_name(&written), "{written}");
                let back = reloaded(&c);
                assert_eq!(number(&back, "m"), 5.0, "{written}");
            }
        }
    }
}

#[test]
fn built_in_names_give_the_reserved_name_error() {
    // `e` og `ln` ga «en likning må inneholde x eller y» (E22, L3-C-5).
    let mut c = Construction::new();
    for line in ["ln = 2", "e = 3", "sqrt = 4", "pi = 3"] {
        let err = c.parse(line).expect_err(line);
        assert_eq!(err.message.code, "parse.reservedName", "{line}");
    }
}
