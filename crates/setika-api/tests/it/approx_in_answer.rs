//! D374 (eierens valg 2026-12-25, #113, #114, #173): et svar som vises avrundet, har ≈ i selve
//! svaret, og `=` står bare når det som vises, er lik verdien.

use setika_api::{CasMode, ResultSign, Session};
use setika_doc::AnswerForm;

use crate::common::{put, put_at};

/// Tegnet og teksten på hver linje i raden.
fn lines(row: &setika_api::CasRowDto) -> Vec<(ResultSign, String)> {
    row.result.iter().map(|l| (row_sign(l), l.value.text.clone())).collect()
}

fn row_sign(line: &setika_api::ResultLine) -> ResultSign {
    line.sign
}

fn decimal_session() -> Session {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.answer_form = AnswerForm::Decimal;
    s.set_settings(settings);
    s
}

/// #113: et tall eleven har skrevet, som vises avrundet, står med ≈ mellom navnet og verdien.
#[test]
fn a_rounded_number_in_a_definition_has_approx_in_the_answer() {
    use ResultSign::Gives;
    let mut s = Session::new();
    let row = put(&mut s, "a := 1.23456");
    assert_eq!(lines(&row), [(Gives, "a ≈ 1.235".to_owned())]);
    assert_eq!(row.output.as_ref().unwrap().text, "a ≈ 1.235");
    // Det et klikk setter inn, er det som vises, med `=` (D342).
    assert_eq!(row.result[0].insert.as_deref(), Some("a = 1.235"));
    // D15: en funksjon som bruker tallet, viser det uavrundet.
    assert_eq!(
        lines(&put(&mut s, "m(x) := a x + 1")),
        [(Gives, "m(x) = 1.23456*x + 1".to_owned())]
    );
    // Redigert til et tall som vises som det er: `=`.
    assert_eq!(lines(&put_at(&mut s, 1, "a := 1.5")), [(Gives, "a = 1.5".to_owned())]);
    // Standardform alene runder ikke av.
    assert_eq!(lines(&put_at(&mut s, 1, "a := 0.0004")), [(Gives, "a = 4*10^-4".to_owned())]);
    assert_eq!(
        lines(&put_at(&mut s, 1, "a := 0.000123456")),
        [(Gives, "a ≈ 1.23*10^-4".to_owned())]
    );
    // Et punkt med en avrundet koordinat.
    assert_eq!(lines(&put(&mut s, "p := (1, 1.23456)")), [(Gives, "p ≈ (1, 1.235)".to_owned())]);
    // Slettet: raden under står med navnet.
    s.cas_delete(1);
    assert_eq!(s.cas_rows()[0].output.as_ref().unwrap().text, "m(x) = a*x + 1");
}

/// #113 med glider (D15): tallet vises avrundet med ≈, funksjonen med glidertallet.
#[test]
fn a_shown_slider_with_a_rounded_number_has_approx() {
    let mut s = Session::new();
    put(&mut s, "a := 1.23456");
    s.cas_show(1, true);
    put(&mut s, "m(x) := a x + 1");
    let rows = s.cas_rows();
    assert_eq!(rows[0].output.as_ref().unwrap().text, "a ≈ 1.235");
    assert_eq!(rows[1].output.as_ref().unwrap().text, "m(x) = 1.23456*x + 1");
}

/// #114: med «Svar som: Desimal» har alle avrundede svar ≈ i svaret, også punkter fra
/// `Skjæring`; et eksakt desimalsvar har `=`.
#[test]
fn decimal_answers_have_approx_when_rounded() {
    use ResultSign::{Approx, Equals, Gives};
    let mut s = decimal_session();
    let cut = put(&mut s, "Skjæring(x^2 + y^2 = 4, y = x)");
    let texts: Vec<_> = lines(&cut).into_iter().map(|(_, t)| t).collect();
    assert_eq!(texts, ["A ≈ (-1.414, -1.414)", "B ≈ (1.414, 1.414)"], "{cut:?}");
    assert!(cut.result.iter().all(|l| l.sign == Gives));
    assert_eq!(cut.output.as_ref().unwrap().text, "A ≈ (-1.414, -1.414)");
    assert_eq!(lines(&put(&mut s, "sqrt(2)")), [(Approx, "1.414".to_owned())]);
    assert_eq!(lines(&put(&mut s, "1/2")), [(Equals, "0.5".to_owned())]);
    assert_eq!(lines(&put(&mut s, "4")), [(Equals, "4".to_owned())]);
    assert_eq!(lines(&put(&mut s, "Løs(x^2 = 2)")), [(Gives, "x ≈ -1.414 ∨ x ≈ 1.414".to_owned())]);
    put(&mut s, "f(x) := x^2 - 2");
    let zeros = put(&mut s, "Nullpunkt(f)");
    let texts: Vec<_> = lines(&zeros).into_iter().map(|(_, t)| t).collect();
    assert_eq!(texts, ["C ≈ (-1.414, 0)", "D ≈ (1.414, 0)"]);
    // En vektor og en liste med blandet eksakte og avrundede tall.
    assert_eq!(lines(&put(&mut s, "Vektor((1, sqrt(2)))")), [(Gives, "u ≈ [1, 1.414]".to_owned())]);
    assert_eq!(lines(&put(&mut s, "{sqrt(2), 1/2}")), [(Approx, "{1.414, 0.5}".to_owned())]);
}

/// D383 (D81): et eksakt punkt har ≈-linje under seg bare når den eksakte verdien er uhåndterlig, og
/// da med ≈ mellom navnet og verdien (#114). Ellers gir knappen i raden desimaltallet.
#[test]
fn only_an_unwieldy_point_has_a_decimal_line_below() {
    use ResultSign::Gives;
    let mut s = Session::new();
    let cut = put(&mut s, "Skjæring(x^2 + y^2 = 4, y = x)");
    assert_eq!(
        lines(&cut),
        [
            (Gives, "A = (-sqrt(2), -sqrt(2))".to_owned()),
            (Gives, "B = (sqrt(2), sqrt(2))".to_owned()),
        ]
    );
    s.cas_flip(1);
    assert_eq!(
        lines(&s.cas_rows()[0]),
        [(Gives, "A ≈ (-1.414, -1.414)".to_owned()), (Gives, "B ≈ (1.414, 1.414)".to_owned())]
    );
    put(&mut s, "f(x) := sin(x) + 2cos(x), 0 <= x <= 6");
    assert_eq!(
        lines(&put(&mut s, "Toppunkt(f)")),
        [(Gives, "C = (atan(1/2), sqrt(5))".to_owned()), (Gives, "C ≈ (0.464, 2.236)".to_owned()),]
    );
}

/// Numerisk (Ctrl+Enter) på et eksakt tall som vises nøyaktig, står med `=`.
#[test]
fn a_numeric_row_that_is_exact_has_equals() {
    use ResultSign::{Approx, Equals, Gives};
    let mut s = Session::new();
    let row = |s: &mut Session, text: &str| {
        let n = s.cas_rows().len() + 1;
        crate::common::row(s.cas_eval(n, text, CasMode::Numeric))
    };
    assert_eq!(lines(&row(&mut s, "1/2")), [(Equals, "0.5".to_owned())]);
    assert_eq!(lines(&row(&mut s, "1/16")), [(Approx, "0.063".to_owned())]);
    assert_eq!(lines(&row(&mut s, "sqrt(2)")), [(Approx, "1.414".to_owned())]);
    assert_eq!(lines(&row(&mut s, "Løs(x^2 = 2)")), [(Gives, "x ≈ -1.414 ∨ x ≈ 1.414".to_owned())]);
}

/// #173: en linje med desimaltall som vises avrundet, står med ≈.
#[test]
fn a_line_with_rounded_numbers_has_approx() {
    use ResultSign::{Approx, Gives};
    let mut s = Session::new();
    assert_eq!(lines(&put(&mut s, "y = 0.9996x")), [(Approx, "l: y = 1*x".to_owned())]);
    assert_eq!(lines(&put(&mut s, "y = 2.0004x + 1")), [(Approx, "m: y = 2*x + 1".to_owned())]);
    assert_eq!(lines(&put(&mut s, "n: y = 0.12345x")), [(Approx, "n: y = 0.123*x".to_owned())]);
    // Tallene vises som de er: pil.
    assert_eq!(lines(&put(&mut s, "y = 0.5x + 1")), [(Gives, "p: y = 0.5*x + 1".to_owned())]);
    assert_eq!(lines(&put(&mut s, "y = 0.0004x")), [(Gives, "q: y = 4*10^-4*x".to_owned())]);
    // Redigert til tall som vises som de er.
    assert_eq!(lines(&put_at(&mut s, 1, "y = 0.5x")), [(Gives, "l: y = 0.5*x".to_owned())]);
}

/// Uttrykk med desimaltall som vises som de er, står med `=`, også med ukjente (D374).
#[test]
fn an_answer_shown_as_it_is_has_equals() {
    use ResultSign::{Approx, Equals, Gives};
    let mut s = Session::new();
    assert_eq!(lines(&put(&mut s, "x + 0.5")), [(Equals, "x + 0.5".to_owned())]);
    assert_eq!(lines(&put(&mut s, "Utvid((x + 0.5)^2)")), [(Equals, "x^2 + x + 0.25".to_owned())]);
    assert_eq!(lines(&put(&mut s, "{0.5, 0.25}")), [(Equals, "{0.5, 0.25}".to_owned())]);
    assert_eq!(lines(&put(&mut s, "(0.5, 0.25)")), [(Gives, "A = (0.5, 0.25)".to_owned())]);
    // Avrundet: `≈`.
    assert_eq!(lines(&put(&mut s, "0.12345x")), [(Approx, "0.123*x".to_owned())]);
    // En definisjon har pil, og `≈` mellom navnet og verdien, også med ukjente.
    assert_eq!(lines(&put(&mut s, "g := 1.23456x")), [(Gives, "g ≈ 1.235*x".to_owned())]);
    assert_eq!(lines(&put(&mut s, "h := 0.5x")), [(Gives, "h = 0.5*x".to_owned())]);
}

/// Med fem desimaler vises `1.23456` som det er, og tegnet blir `=` (D374).
#[test]
fn more_decimals_give_equals_when_nothing_is_rounded() {
    let mut s = Session::new();
    put(&mut s, "a := 1.23456");
    let mut settings = s.settings();
    settings.rounding =
        setika_doc::Rounding { mode: setika_doc::RoundingMode::Decimals, digits: 5 };
    s.set_settings(settings.clone());
    assert_eq!(s.cas_rows()[0].output.as_ref().unwrap().text, "a = 1.23456");
    settings.rounding = setika_doc::Rounding::default();
    s.set_settings(settings);
    assert_eq!(s.cas_rows()[0].output.as_ref().unwrap().text, "a ≈ 1.235");
}

/// Skjermleseren sier «omtrent lik» der `≈` vises og «er lik» der `=` vises, på alle tre språkene.
#[test]
fn the_screen_reader_says_approximately_where_approx_is_shown() {
    use crate::school::read_row;
    use setika_api::Language::{En, Nb, Nn};
    for (lang, approx, equals) in [
        (Nb, "omtrent lik", "er lik"),
        (Nn, "om lag lik", "er lik"),
        (En, "approximately", "equals"),
    ] {
        // Ny økt per språk: navnene er ledige.
        let mut s = Session::new();
        for row in ["a := 1.23456", "Løs(x^3 + x = 1)", "y = 0.9996x", "Skjæring(x^2, e^x)"] {
            let said = read_row(&mut s, row, lang);
            assert!(said.contains(approx), "{lang:?} {row}: {said}");
        }
        let said = read_row(&mut s, "b := 1.5", lang);
        assert!(said.contains(equals) && !said.contains(approx), "{lang:?}: {said}");
    }
}

/// D374: en løsning med parametere og betingelser, eller en periodisk løsning, som vises med
/// desimaltall, har ≈ når siffer er falt bort.
#[test]
fn solutions_with_parameters_have_approx_when_rounded() {
    let mut s = decimal_session();
    let rounded = put(&mut s, "Løs(a x = sqrt(2); x)");
    assert_eq!(
        lines(&rounded),
        [(ResultSign::Approx, "{x = 1.414/a når a ≠ 0, {} når a = 0}".into())]
    );
    let periodic = put_at(&mut s, 2, "Løs(sin(x) = 1/2; x)");
    assert_eq!(periodic.result[0].sign, ResultSign::Approx, "{periodic:?}");
    // En brøk med parameter står eksakt også med desimalsvar; ingenting er avrundet.
    let exact = put_at(&mut s, 3, "Løs(a x = 3/4; x)");
    assert_eq!(
        lines(&exact),
        [(ResultSign::Gives, "{x = 3/(4*a) når a ≠ 0, {} når a = 0}".into())]
    );
}

/// D374: i Kalkulator har en løsning med desimaltall i inndata ≈ når røttene er avrundet.
#[test]
fn calculator_solutions_from_decimals_have_approx_when_rounded() {
    let calc = |input: &str| match Session::new().calculate(input, &[]) {
        setika_api::CalcResult::Ok { answer } => answer,
        setika_api::CalcResult::Error { error, .. } => panic!("{input}: {}", error.message),
    };
    let rounded = calc("Løs(x^2 = 2.0)");
    assert_eq!(rounded.result[0].value.text, "x ≈ -1.414 ∨ x ≈ 1.414", "{:?}", rounded.result);
    assert!(rounded.result[0].shown_approximate());
    let exact = calc("Løs(x^2 = 0.25)");
    assert_eq!(exact.result[0].value.text, "x = -0.5 ∨ x = 0.5", "{:?}", exact.result);
    assert!(!exact.result[0].shown_approximate());
}

/// D374: et geometrisvar der flyttallene er tallene som vises, har `=`; ≈ står bare når siffer
/// faller bort.
#[test]
fn figure_answers_have_equals_when_nothing_is_rounded() {
    let mut s = crate::common::ten_digits_on(setika_api::SurfaceKind::Space);
    put(&mut s, "l := Linje((1, 1, 2), (3, 2, 1))");
    let crossing = put_at(&mut s, 2, "Skjæring(l, Plan(z = 0))");
    assert_eq!(lines(&crossing), [(ResultSign::Gives, "A = (5, 3, 0)".into())]);
    let mut s = Session::new();
    for (i, row) in ["P := (0, 0)", "Q := (4, 0)", "R := (0, 4)", "S := (1, 2)"].iter().enumerate()
    {
        put_at(&mut s, i + 1, row);
    }
    let right = put_at(&mut s, 5, "Vinkel(Q, P, R)");
    assert_eq!(lines(&right), [(ResultSign::Gives, "α = 90°".into())]);
    let other = put_at(&mut s, 6, "Vinkel(Q, P, S)");
    assert_eq!(lines(&other), [(ResultSign::Gives, "β ≈ 63.435°".into())]);
    let typed = put_at(&mut s, 7, "T := (1.5, 2.25)");
    assert_eq!(lines(&typed), [(ResultSign::Gives, "T = (1.5, 2.25)".into())]);
}

/// #184: en asymptote i en avgrenset definisjonsmengde og et linjestykke mellom punkter med eksakt
/// form står eksakt med `=`; bare det som er funnet numerisk, har ≈.
#[test]
fn an_exact_asymptote_and_length_have_equals() {
    use ResultSign::Gives;
    let mut s = Session::new();
    put(&mut s, "f(x) := (x - 1)/(x - 2), 0 <= x <= 5");
    let row = put(&mut s, "Asymptote(f)");
    assert_eq!(lines(&row), [(Gives, "x = 2".to_owned())]);
    assert!(row.note.is_none(), "{:?}", row.note);
    // Polen i sqrt(2) ble borte da den bare ble søkt etter som flyttall.
    put(&mut s, "g(x) := 1/(x^2 - 2), 0 <= x <= 5");
    assert_eq!(lines(&put(&mut s, "Asymptote(g)")), [(Gives, "x = sqrt(2)".to_owned())]);

    let mut s = Session::new();
    put(&mut s, "f(x) := x^2 - 2");
    put(&mut s, "Nullpunkt(f)");
    let row = put(&mut s, "s = Linjestykke(A, B)");
    assert_eq!(lines(&row)[0], (Gives, "s = 2*sqrt(2)".to_owned()));
    assert_eq!(lines(&row)[1].1, "s ≈ 2.828");

    // Punktene fra issuen: avstanden og lengden er hele, med `=`.
    let mut s = Session::new();
    put(&mut s, "f(x) := x^2 - x - 2");
    put(&mut s, "Nullpunkt(f)");
    assert_eq!(lines(&put(&mut s, "Avstand(A, B)")), [(ResultSign::Equals, "3".to_owned())]);
    assert_eq!(lines(&put(&mut s, "s = Linjestykke(A, B)")), [(Gives, "s = 3".to_owned())]);
    assert_eq!(lines(&put(&mut s, "Lengde(s)")), [(ResultSign::Equals, "3".to_owned())]);

    // Et punkt bare funnet numerisk gir fortsatt ≈.
    let mut s = Session::new();
    put(&mut s, "f(x) := 2^x");
    put(&mut s, "g(x) := 3x - 2");
    put(&mut s, "Skjæring(f, g)");
    assert_eq!(lines(&put(&mut s, "s = Linjestykke(A, B)")), [(Gives, "s ≈ 0.71".to_owned())]);
}

/// #8: en bue og en sektor står med svarrundingen, ikke med de ti sifrene Egenskaper viser (D5),
/// og raden som gir halvsirkelen navn, viser lengden som raden uten navn.
#[test]
fn an_arc_is_rounded_like_other_answers() {
    use ResultSign::Gives;
    let mut s = Session::new();
    for text in ["A = (0, 0)", "B = (5, 0)", "C = (0, 5)"] {
        put(&mut s, text);
    }
    let texts =
        |row: &setika_api::CasRowDto| lines(row).into_iter().map(|l| l.1).collect::<Vec<_>>();
    assert_eq!(texts(&put(&mut s, "Halvsirkel(A, B)")), ["c = 5*π/2", "c ≈ 7.854"]);
    assert_eq!(lines(&put(&mut s, "Sirkelbue(A, B, (3, 4))")), [(Gives, "d ≈ 4.636".to_owned())]);
    assert_eq!(texts(&put(&mut s, "Sektor(A, B, C)")), ["sektor1 = 25*π/4", "sektor1 ≈ 19.635"]);
    let named = put(&mut s, "h = Halvsirkel(A, C)");
    assert_eq!(lines(&named)[0], (Gives, "h = 5*π/2".to_owned()));
    assert_eq!(texts(&named)[1], "h ≈ 7.854");
    assert_eq!(crate::common::answer(&put(&mut s, "h + 1")), "1 + 5*π/2");
}

/// #7: et skjæringspunkt nær asymptoten til en hyperbel er dårlig betinget i figuren (tredje
/// desimal feil). Har motoren den eksakte løsningen, står den, og ≈-linjen er den avrundet.
#[test]
fn a_point_near_the_asymptote_shows_the_exact_digits() {
    let mut s = Session::new();
    put(&mut s, "h: x^2 - y^2 = 1");
    let row = put(&mut s, "Skjæring(h, y = 9999999999/10000000000 x)");
    let texts: Vec<String> = lines(&row).into_iter().map(|l| l.1).collect();
    assert!(texts.contains(&"A ≈ (-70710.678, -70710.678)".to_owned()), "{texts:?}");
    assert!(texts.contains(&"B ≈ (70710.678, 70710.678)".to_owned()), "{texts:?}");
    assert!(texts.iter().all(|t| !t.contains("70710.675")), "{texts:?}");
    let x = put(&mut s, "x(B)");
    assert_eq!(lines(&x)[0].1, "10000000000*sqrt(19999999999)/19999999999");
    assert_eq!(lines(&x)[1], (ResultSign::Approx, "70710.678".to_owned()));
    // K2: linjestykket mellom punktene står med den eksakte lengden avrundet, ikke figurens tall,
    // som ville gitt 199999.9917 med ti siffer.
    let mut s = crate::common::ten_digits();
    put(&mut s, "h: x^2 - y^2 = 1");
    put(&mut s, "Skjæring(h, y = 9999999999/10000000000 x)");
    let segment = lines(&put(&mut s, "s = Linjestykke(A, B)"));
    assert_eq!(segment[0].1, "s = 2*sqrt(3999999999400000000039999999999)/19999999999");
    assert_eq!(segment[1].1, "s ≈ 200000", "{segment:?}");
}

/// #7: ≈-linjen under et eksakt punkt regnes av den eksakte formen, som står i radianer, også i
/// gradmodus (`cos(π/9)`, ikke `cos(π/9°)`).
#[test]
fn the_rounded_line_of_an_exact_point_is_right_in_degree_mode() {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.angle_unit = setika_doc::AngleUnit::Degrees;
    s.set_settings(settings);
    put(&mut s, "k: x^2 + y^2 = 4");
    let texts: Vec<String> =
        lines(&put(&mut s, "Skjæring(k, x = 2cos(20°))")).into_iter().map(|l| l.1).collect();
    assert!(texts.contains(&"B ≈ (1.879, 0.684)".to_owned()), "{texts:?}");
}
