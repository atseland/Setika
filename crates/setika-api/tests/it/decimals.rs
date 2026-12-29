//! Desimaler i svar (brukerens valg 2026-12-15, E38 (16) og (26)): standard er tre desimaler. Kan
//! svaret ikke vises slik (det rundes til 0 selv om tallet ikke er 0), eller er det fra 100 000,
//! står det på standardform med like mange gjeldende siffer som desimalene. Eksakte svar og heltall
//! avrundes ikke. Panelet og posten fra sannsynlighetspanelet viser det samme.

use crate::common::{answer, code};
use serde_json::json;
use setika_api::probability::Settings;
use setika_api::{CasMode, CasResult, CasRowDto, ResultSign, Session};
use setika_doc::{Rounding, RoundingMode};

fn row(s: &mut Session, text: &str, mode: CasMode) -> CasRowDto {
    let n = s.cas_rows().len() + 1;
    let CasResult::Ok { row } = s.cas_eval(n, text, mode) else {
        panic!("{text}: kunne ikke leses")
    };
    assert_eq!(code(&row), None, "{text}");
    *row
}

fn shown(s: &mut Session, text: &str, mode: CasMode) -> String {
    answer(&row(s, text, mode))
}

fn with_decimals(digits: u8) -> Session {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.rounding = Rounding { mode: RoundingMode::Decimals, digits };
    s.set_settings(settings);
    s
}

#[test]
fn three_decimals_is_the_default() {
    let mut s = Session::new();
    assert_eq!(s.settings().rounding, Rounding { mode: RoundingMode::Standard, digits: 3 });
    assert_eq!(shown(&mut s, "1/3", CasMode::Numeric), "0.333");
    assert_eq!(shown(&mut s, "sqrt(2)", CasMode::Numeric), "1.414");
    assert_eq!(shown(&mut s, "2/3 + 0.5", CasMode::Exact), "1.167");
    let r = row(&mut s, "2/3 + 0.5", CasMode::Exact);
    assert_eq!(r.result[0].sign, ResultSign::Approx);
    // `Løs` i numerisk modus følger den samme regelen (E38 (16)).
    assert_eq!(shown(&mut s, "Løs(x^2 = 2)", CasMode::Numeric), "x ≈ -1.414 ∨ x ≈ 1.414");
}

#[test]
fn small_answers_go_to_standard_form_with_three_digits() {
    let mut s = Session::new();
    assert_eq!(shown(&mut s, "1/3000", CasMode::Numeric), "3.33*10^-4");
    // 0.0005 runder til 0.001, så det er ikke 0.
    assert_eq!(shown(&mut s, "0.0005*1", CasMode::Exact), "0.001");
    assert_eq!(shown(&mut s, "0.00049*1", CasMode::Exact), "4.9*10^-4");
    assert_eq!(shown(&mut s, "-1/3000", CasMode::Numeric), "-3.33*10^-4");
}

#[test]
fn answers_from_100000_go_to_standard_form() {
    let mut s = Session::new();
    assert_eq!(shown(&mut s, "299999/3", CasMode::Numeric), "99999.667");
    assert_eq!(shown(&mut s, "1000001/3", CasMode::Numeric), "3.33*10^5");
    assert_eq!(shown(&mut s, "-1000001/3", CasMode::Numeric), "-3.33*10^5");
}

#[test]
fn exact_answers_are_not_rounded() {
    let mut s = Session::new();
    assert_eq!(shown(&mut s, "2^20", CasMode::Exact), "1048576");
    assert_eq!(shown(&mut s, "1/3", CasMode::Exact), "1/3");
    assert_eq!(shown(&mut s, "sqrt(2)", CasMode::Exact), "sqrt(2)");
    // Den eksakte verdien følger videre i regningen.
    assert_eq!(shown(&mut s, "2^20", CasMode::Exact), "1048576");
    assert_eq!(shown(&mut s, "$4 + 1", CasMode::Exact), "1048577");
}

#[test]
fn the_chosen_number_of_decimals_switches_only_for_numbers_that_round_to_0() {
    let mut s = with_decimals(5);
    assert_eq!(shown(&mut s, "1/3", CasMode::Numeric), "0.33333");
    assert_eq!(shown(&mut s, "1/3000000", CasMode::Numeric), "3.3333*10^-7");
    // Fra 100 000 gjelder valget også (#91).
    assert_eq!(shown(&mut s, "1000001/3", CasMode::Numeric), "333333.66667");
    let mut s = with_decimals(0);
    assert_eq!(shown(&mut s, "7/3", CasMode::Numeric), "2");
    assert_eq!(shown(&mut s, "2/5", CasMode::Numeric), "4*10^-1");
}

/// Codex P1 (S18): i gradmodus ble et stort numerisk svar rundet to ganger, først til ti
/// gjeldende siffer (`123456789.5`) og så til valget (`123456790`). Visningen rundes én gang, fra
/// tallet selv, som i radianer.
#[test]
fn a_large_answer_in_degrees_is_rounded_once() {
    for degrees in [true, false] {
        let mut s = with_decimals(0);
        let mut settings = s.settings();
        settings.angle_unit =
            if degrees { setika_doc::AngleUnit::Degrees } else { setika_doc::AngleUnit::Radians };
        s.set_settings(settings);
        assert_eq!(shown(&mut s, "12345678949/100", CasMode::Numeric), "123456789", "{degrees}");
        assert_eq!(shown(&mut s, "-12345678949/100", CasMode::Numeric), "-123456789", "{degrees}");
    }
}

#[test]
fn ten_significant_figures_can_still_be_chosen() {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.rounding = Rounding { mode: RoundingMode::SignificantFigures, digits: 10 };
    s.set_settings(settings);
    assert_eq!(shown(&mut s, "1/3", CasMode::Numeric), "0.3333333333");
}

#[test]
fn digits_asked_for_in_the_row_stand() {
    let mut s = Session::new();
    assert_eq!(shown(&mut s, "Numerisk(1/3; 15)", CasMode::Exact), "0.333333333333333");
}

fn panel(mode: &str, a: &str, b: &str) -> Settings {
    serde_json::from_value(json!({
        "distribution": "binomial",
        "params": { "binomial": { "n": "20", "p": "0.3" } },
        "mode": mode, "a": a, "b": b,
    }))
    .unwrap()
}

#[test]
fn the_probability_panel_follows_the_rounding() {
    let s = Session::new();
    assert_eq!(
        s.probability(&panel("right", "8", ""), None).result.unwrap().probability_text,
        "0.228"
    );
    // Valgt avrunding gjelder også panelet.
    let s = with_decimals(6);
    assert_eq!(
        s.probability(&panel("right", "8", ""), None).result.unwrap().probability_text,
        "0.227728"
    );
}

/// E38 (14): `2e-1` er `2*10^(-1)`, og eleven får beskjed på raden og i kalkulatoren.
#[test]
fn e_notation_gets_a_note_with_the_students_number() {
    fn readings(note: &setika_api::ErrorDto) -> serde_json::Value {
        assert_eq!(note.code, "cas.scientificReading");
        serde_json::to_value(&note.params["readings"]).unwrap()
    }
    let mut s = Session::new();
    let r = row(&mut s, "2e-1 + 1", CasMode::Exact);
    let note = r.scientific_note.expect("raden forklarer e-notasjonen");
    assert_eq!(readings(&note), json!("2e-1 = 2*10^(-1)"));
    let r = row(&mut s, "1.5E3 + 2e+2", CasMode::Exact);
    assert_eq!(readings(&r.scientific_note.unwrap()), json!("1.5E3 = 1.5*10^3, 2e+2 = 2*10^2"));
    // Eulers tall og vanlige tall får ingen merknad.
    for text in ["2*e-1", "e^2", "2 + 3", "2e3x"] {
        assert!(row(&mut s, text, CasMode::Exact).scientific_note.is_none(), "{text}");
    }
    let setika_api::CalcResult::Ok { answer } = s.calculate("2e-1", &[]) else { panic!() };
    assert_eq!(readings(&answer.scientific_note.unwrap()), json!("2e-1 = 2*10^(-1)"));
    let setika_api::CalcResult::Ok { answer } = s.calculate("2*e-1", &[]) else { panic!() };
    assert!(answer.scientific_note.is_none());
}

/// Rettingsrunden: mantissen rundes fra tallets siffer, ikke etter en deling som kan gi 1.1349999…
#[test]
fn standard_form_rounds_halves_up_from_the_digits() {
    let mut s = Session::new();
    assert_eq!(shown(&mut s, "0.0001135*1", CasMode::Exact), "1.14*10^-4");
    assert_eq!(shown(&mut s, "0.0001125*1", CasMode::Exact), "1.13*10^-4");
    assert_eq!(shown(&mut s, "0.0001135*1", CasMode::Numeric), "1.14*10^-4");
}

/// Rettingsrunden: en sannsynlighet som vises avrundet (9.09·10^-13) står med ≈, ikke =.
#[test]
fn a_tiny_probability_is_not_shown_as_exact() {
    let s = Session::new();
    let settings: Settings = serde_json::from_value(json!({
        "distribution": "binomial",
        "params": { "binomial": { "n": "40", "p": "0.5" } },
        "mode": "left", "a": "", "b": "0",
    }))
    .unwrap();
    let outcome = s.probability(&settings, None).result.unwrap();
    assert_eq!(outcome.probability_text, "9.09·10^-13");
    assert!(!outcome.probability_exact);
    // Verdier som står uavkortet, er fortsatt `=`.
    let settings: Settings = serde_json::from_value(json!({
        "distribution": "binomial",
        "params": { "binomial": { "n": "1", "p": "0.5" } },
        "mode": "left", "a": "", "b": "0",
    }))
    .unwrap();
    assert!(s.probability(&settings, None).result.unwrap().probability_exact);
}

/// D331: regnearkceller uten eget format viser tre desimaler som standard, som resten av appen,
/// med de samme overgangene til standardform. Heltall står som de er. Cellens eget format
/// (desimalknappene) gjelder foran.
#[test]
fn sheet_cells_without_a_format_follow_the_documents_rounding() {
    use crate::common::rpc;
    let mut h = setika_api::Host::new(None);
    rpc(&mut h, "sheet_set", json!({ "cell": "A1", "text": "125000.5" }));
    rpc(&mut h, "sheet_set", json!({ "cell": "A2", "text": "0.0001234" }));
    rpc(&mut h, "sheet_set", json!({ "cell": "A3", "text": "125000" }));
    rpc(&mut h, "sheet_set", json!({ "cell": "A4", "text": "=1/3" }));
    rpc(&mut h, "sheet_set", json!({ "cell": "A5", "text": "2.5" }));
    rpc(&mut h, "sheet_set", json!({ "cell": "A6", "text": "0" }));
    let text = |h: &mut setika_api::Host, at: &str| {
        rpc(h, "sheet_cell", json!({ "cell": at }))["text"].as_str().unwrap().to_owned()
    };
    assert_eq!(text(&mut h, "A1"), "1.25·10^5");
    assert_eq!(text(&mut h, "A2"), "1.23·10^-4");
    assert_eq!(text(&mut h, "A3"), "125000");
    assert_eq!(text(&mut h, "A4"), "0.333");
    assert_eq!(text(&mut h, "A5"), "2.5");
    assert_eq!(text(&mut h, "A6"), "0");
    // Cellens eget format står foran dokumentets avrunding.
    rpc(&mut h, "sheet_style", json!({ "range": "A4", "property": "decimals", "value": "5" }));
    assert_eq!(text(&mut h, "A4"), "0.33333");
}

/// En fil uten `rounding` får standarden, tre desimaler, ikke en annen standard i filformatet.
#[test]
fn a_document_without_rounding_gets_three_decimals() {
    assert_eq!(Rounding::default(), Rounding::DEFAULT);
    assert_eq!(Rounding::DEFAULT.digits, 3);
    let settings: setika_doc::Settings = serde_json::from_str("{}").unwrap();
    assert_eq!(settings.rounding.digits, 3);
}

/// Verdien et objekt viser (`decimal_value`), med standardavrundingen.
fn object_value(s: &mut Session, name: &str) -> setika_api::ValueDto {
    s.objects()
        .into_iter()
        .find(|o| o.name.as_deref() == Some(name))
        .and_then(|o| o.decimal_value)
        .unwrap_or_else(|| panic!("{name} har ingen verdi"))
}

#[test]
fn a_small_circle_equation_has_no_power_in_it() {
    let mut s = Session::new();
    crate::common::make(&mut s, "c := Sirkel((0, 0), 0.01)");
    let value = object_value(&mut s, "c");
    assert_eq!(value.text, "x^2 + y^2 = 0.0001");
    assert!(!value.latex.contains("10^"), "{}", value.latex);
    assert!(value.latex.ends_with("= 0.0001"), "{}", value.latex);
}

#[test]
fn a_line_equation_keeps_its_ten_digits() {
    let mut s = Session::new();
    crate::common::make(&mut s, "A := (0, 0)");
    crate::common::make(&mut s, "B := (16, 1)");
    crate::common::make(&mut s, "l := Linje(A, B)");
    assert_eq!(object_value(&mut s, "l").text, "y = 0.0625x");
}

/// E38 (28): en mantisse som alt står på standardform i svaret (`3.435973837*10^10`) rundes til
/// like mange gjeldende siffer som desimalene (tre), ikke til n desimaler (fire gjeldende siffer).
#[test]
fn a_mantissa_on_standard_form_gets_n_significant_digits() {
    let mut s = Session::new();
    assert_eq!(shown(&mut s, "2^35", CasMode::Numeric), "3.44*10^10");
    assert_eq!(shown(&mut s, "-2^35", CasMode::Numeric), "-3.44*10^10");
    assert_eq!(shown(&mut s, "1.5^70", CasMode::Exact), "2.12*10^12");
    assert_eq!(shown(&mut s, "2^100", CasMode::Numeric), "1.27*10^30");
    // Samme regel som en liten verdi: fra standardformen til tre gjeldende siffer.
    assert_eq!(shown(&mut s, "1/30000000", CasMode::Numeric), "3.33*10^-8");
    // Eksakte svar rundes ikke.
    assert_eq!(shown(&mut s, "2^40", CasMode::Exact), "1099511627776");
    // Rett under og rett over en grense: 9.994 gir 9.99, 9.995 gir 1 med eksponenten én opp.
    assert_eq!(shown(&mut s, "Numerisk(99940000000000000000000.0)", CasMode::Exact), "9.99*10^22");
    assert_eq!(shown(&mut s, "Numerisk(99950000000000000000000.0)", CasMode::Exact), "1*10^23");
    assert_eq!(shown(&mut s, "Numerisk(-99950000000000000000000.0)", CasMode::Exact), "-1*10^23");
    // Rader som ber om siffer selv, beholder dem.
    assert_eq!(shown(&mut s, "Numerisk(2^35; 10)", CasMode::Exact), "3.435973837*10^10");
    assert_eq!(shown(&mut s, "Standardform(2^35; 5)", CasMode::Exact), "3.436*10^10");
}

#[test]
fn a_chosen_number_of_decimals_gives_that_many_digits_in_the_mantissa() {
    let mut s = with_decimals(6);
    assert_eq!(shown(&mut s, "2^35", CasMode::Numeric), "3.43597*10^10");
    // Færre desimaler gir minst tre gjeldende siffer i et stort tall (PLs valg 2026-12-24, S18).
    let mut s = with_decimals(1);
    assert_eq!(shown(&mut s, "2^35", CasMode::Numeric), "3.44*10^10");
    let mut s = with_decimals(0);
    assert_eq!(shown(&mut s, "2^35", CasMode::Numeric), "3.44*10^10");
    // Et lite tall har så mange gjeldende siffer som desimaler, minst ett.
    assert_eq!(shown(&mut s, "1/30000000", CasMode::Numeric), "3*10^-8");
    // Ti gjeldende siffer, valgt eksplisitt, gir hele mantissen.
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.rounding = Rounding { mode: RoundingMode::SignificantFigures, digits: 10 };
    s.set_settings(settings);
    assert_eq!(shown(&mut s, "2^35", CasMode::Numeric), "3.435973837*10^10");
}

/// W26 rettingsrunde F1: `Standardform(x)` er eksakt og beholder alle sifrene, med samme tegn som
/// før; bare numeriske desimalsvar rundes til n gjeldende siffer.
#[test]
fn exact_standard_form_keeps_every_digit_and_its_sign() {
    let mut s = Session::new();
    let r = row(&mut s, "Standardform(1234)", CasMode::Exact);
    assert_eq!(answer(&r), "1.234*10^3");
    assert_eq!(r.result[0].sign, ResultSign::Equals);
    let r = row(&mut s, "Standardform(-1234)", CasMode::Exact);
    assert_eq!(answer(&r), "-1.234*10^3");
    assert_eq!(r.result[0].sign, ResultSign::Equals);
    // Også med flere sifre enn visningen av desimaltall har.
    let r = row(&mut s, "Standardform(123456)", CasMode::Exact);
    assert_eq!(answer(&r), "1.23456*10^5");
    assert_eq!(r.result[0].sign, ResultSign::Equals);
    // Det numeriske svaret på samme tall rundes, og har `≈`.
    let r = row(&mut s, "2^35", CasMode::Numeric);
    assert_eq!(answer(&r), "3.44*10^10");
    assert_eq!(r.result[0].sign, ResultSign::Approx);
}

/// W26 rettingsrunde F2: mantissen rundes fra tallet selv, ikke fra de ti sifrene motoren alt
/// har rundet til (`99949999999` er `9.99*10^10`, ikke `9.995*10^10` og så `1*10^11`).
#[test]
fn chosen_digits_round_the_mantissa() {
    // Sifrene eleven velger i `Numerisk`, gjelder også mantissen på standardform (kontroll W26).
    let mut s = Session::new();
    assert_eq!(shown(&mut s, "Numerisk(1.23456*10^12; 3)", CasMode::Exact), "1.23*10^12");
    assert_eq!(shown(&mut s, "Numerisk(1.23456*10^12; 3)", CasMode::Numeric), "1.23*10^12");
    // Tallet ti sifre viser, skrives som før.
    let mut ten = Session::new();
    let mut settings = ten.settings();
    settings.rounding = Rounding { mode: RoundingMode::SignificantFigures, digits: 10 };
    ten.set_settings(settings);
    assert_eq!(shown(&mut ten, "99949999999", CasMode::Numeric), "9.995*10^10");
    assert_eq!(shown(&mut with_decimals(4), "99949999999", CasMode::Numeric), "9.995*10^10");
}

fn with_significant(digits: u8) -> Session {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.rounding = Rounding { mode: RoundingMode::SignificantFigures, digits };
    s.set_settings(settings);
    s
}

/// E38 (29): visningen rundes én gang, fra tallet selv, ikke fra de ti sifrene motoren alt har
/// rundet til; og en mantisse som rundes opp til 10, flytter eksponenten.
#[test]
fn shown_digits_are_rounded_once() {
    for mut s in [with_decimals(3), with_significant(3)] {
        assert_eq!(shown(&mut s, "99949999999", CasMode::Numeric), "9.99*10^10");
        assert_eq!(shown(&mut s, "-99949999999", CasMode::Numeric), "-9.99*10^10");
        assert_eq!(shown(&mut s, "Numerisk(99949999999)", CasMode::Exact), "9.99*10^10");
        assert_eq!(shown(&mut s, "99960000001", CasMode::Numeric), "1*10^11");
        // Sifrene eleven ber om, står (kontroll W26).
        assert_eq!(shown(&mut s, "Numerisk(99949999999; 4)", CasMode::Exact), "9.995*10^10");
        assert_eq!(shown(&mut s, "Numerisk(x; 3)", CasMode::Exact), "x");
    }
    assert_eq!(shown(&mut with_significant(4), "0.0999949999999", CasMode::Numeric), "0.09999");
}

/// E38 (16): med ti gjeldende siffer valgt viser en numerisk løsning ti siffer, som andre svar.
#[test]
fn ten_chosen_digits_hold_for_numeric_solutions() {
    let mut s = with_significant(10);
    assert_eq!(
        shown(&mut s, "Løs(x^5 - 3x + 1 = 0)", CasMode::Exact),
        "x ≈ -1.388791984 ∨ x ≈ 0.3347341419 ∨ x ≈ 1.214648043"
    );
}
