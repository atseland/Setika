//! Svarform i CAS-radene: motoren regner eksakt, dokumentets valg og bytte per rad bestemmer
//! bare hvilken form som vises.

use setika_api::{CasMode, CasRowDto, DocSettings, ResultSign, RowForm, Session};
use setika_doc::{AnswerForm, Rounding, RoundingMode};

fn session(form: AnswerForm) -> Session {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.answer_form = form;
    settings.rounding = Rounding { mode: RoundingMode::Decimals, digits: 3 };
    s.set_settings(settings);
    s
}

fn row(s: &mut Session, n: usize, text: &str) -> CasRowDto {
    s.cas_eval(n, text, CasMode::Exact);
    s.cas_rows().swap_remove(n - 1)
}

fn shown_of(r: &CasRowDto) -> Vec<(ResultSign, String)> {
    r.result.iter().map(|l| (l.sign, l.value.text.clone())).collect()
}

#[test]
fn exact_is_the_default_and_decimal_is_one_flip_away() {
    let mut s = session(AnswerForm::Exact);
    assert_eq!(DocSettings::default().answer_form, AnswerForm::Exact);
    let r = row(&mut s, 1, "4 + 2*sqrt(13)");
    assert!(r.alternate);
    assert_eq!(r.result[0].sign, ResultSign::Equals);
    assert!(r.result[0].value.text.contains("sqrt(13)"));
    s.cas_flip(1);
    let r = s.cas_rows().swap_remove(0);
    assert_eq!(shown_of(&r), [(ResultSign::Approx, "11.211".to_owned())]);
    assert!(r.alternate);
    // Ett angresteg tilbake til eksakt.
    s.undo();
    assert!(s.cas_rows()[0].result[0].value.text.contains("sqrt(13)"));
}

#[test]
fn decimal_form_rounds_numbers_and_keeps_expressions() {
    let mut s = session(AnswerForm::Decimal);
    let r = row(&mut s, 1, "4 + 2*sqrt(13)");
    assert_eq!(shown_of(&r), [(ResultSign::Approx, "11.211".to_owned())]);
    let r = row(&mut s, 2, "1/3 + 1/4");
    assert_eq!(shown_of(&r), [(ResultSign::Approx, "0.583".to_owned())]);
    // Løsninger: tegnet står i svaret, fordi linjen er en påstand.
    let r = row(&mut s, 3, "Løs(x^2 = 2)");
    assert_eq!(shown_of(&r), [(ResultSign::Gives, "x ≈ -1.414 ∨ x ≈ 1.414".to_owned())]);
    assert!(r.alternate);
    // Uttrykk med variabler og definisjoner står som før, uten knapp.
    for (n, text) in [(4, "f(x) = x^2 + sqrt(2)"), (5, "Derivative(x^3)"), (6, "x^2 + y^2 = 2")] {
        let r = row(&mut s, n, text);
        assert!(!r.alternate, "{text}: {r:?}");
        assert!(r.result.iter().all(|l| l.sign != ResultSign::Approx), "{text}: {r:?}");
    }
    // Det som er likt i begge former, står likt med `=`.
    for (n, text) in [(7, "6"), (8, "0.5")] {
        let r = row(&mut s, n, text);
        assert!(!r.alternate, "{text}");
        assert_eq!(r.result.len(), 1);
        assert_eq!(r.result[0].sign, ResultSign::Equals, "{text}");
    }
}

#[test]
fn the_sign_is_approx_only_when_digits_are_lost() {
    let mut s = session(AnswerForm::Decimal);
    // Nøyaktig: brøken er akkurat desimaltallet.
    for (n, text, shown) in [(1, "1/4", "0.25"), (2, "3/8", "0.375")] {
        let r = row(&mut s, n, text);
        assert_eq!(shown_of(&r), [(ResultSign::Equals, shown.to_owned())], "{text}");
        assert!(r.alternate, "{text}");
    }
    // Avrundet.
    let r = row(&mut s, 3, "1/3");
    assert_eq!(shown_of(&r), [(ResultSign::Approx, "0.333".to_owned())]);
    // Heltall og eksakte desimaltall er like i begge former: ingen knapp.
    for (n, text) in [(4, "Faktoriser(12)"), (5, "0.5")] {
        let r = row(&mut s, n, text);
        assert!(!r.alternate, "{text}");
        assert_eq!(r.result[0].sign, ResultSign::Equals, "{text}");
    }
    // Rader med desimaltall og ukjente eller lister har alltid hatt `≈`.
    for (n, text) in [(6, "x/3 + 0.5"), (7, "(1/3, 0.5)")] {
        let r = row(&mut s, n, text);
        assert!(r.result[0].shown_approximate(), "{text}: {r:?}");
        assert!(!r.alternate, "{text}");
    }
    // Opplesing og eksport følger formen raden står i.
    let r = row(&mut s, 8, "4 + 2*sqrt(13)");
    assert_eq!(r.output.unwrap().text, "11.211");
}

#[test]
fn later_rows_still_use_the_exact_value() {
    let mut s = session(AnswerForm::Decimal);
    row(&mut s, 1, "sqrt(2)");
    row(&mut s, 2, "a := sqrt(2)");
    let r = row(&mut s, 3, "$1^2");
    assert_eq!(shown_of(&r), [(ResultSign::Equals, "2".to_owned())]);
    let r = row(&mut s, 4, "a^2");
    assert_eq!(shown_of(&r), [(ResultSign::Equals, "2".to_owned())]);
}

#[test]
fn flipping_goes_both_ways_and_is_one_undo_step() {
    let mut s = session(AnswerForm::Decimal);
    row(&mut s, 1, "sqrt(2)");
    s.cas_flip(1);
    let r = s.cas_rows().swap_remove(0);
    assert_eq!(r.result[0].value.text, "sqrt(2)");
    s.cas_flip(1);
    assert_eq!(s.cas_rows()[0].result[0].value.text, "1.414");
    s.cas_flip(1);
    s.undo();
    assert_eq!(s.cas_rows()[0].result[0].value.text, "1.414");
    // En rad uten annen form har ingen knapp, men valget kan lagres.
    assert!(!row(&mut s, 2, "6").alternate);
    assert!(matches!(s.cas_flip(9), setika_api::CasResult::Error { .. }));
}

#[test]
fn a_reference_alone_shows_the_form_its_row_shows() {
    // Desimalsvar som standard, men rad 1 er byttet til eksakt: `$1` viser det eleven ser i rad 1.
    let mut s = session(AnswerForm::Decimal);
    row(&mut s, 1, "sqrt(2)");
    s.cas_flip(1);
    assert_eq!(row(&mut s, 2, "$1").result[0].value.text, "sqrt(2)");
    // Og motsatt vei: eksakt som standard, rad 1 byttet til desimaltall.
    let mut s = session(AnswerForm::Exact);
    row(&mut s, 1, "sqrt(2)");
    s.cas_flip(1);
    assert_eq!(row(&mut s, 2, "$1").result[0].value.text, "1.414");
    // Raden med `$1` kan selv byttes, og regnegrunnlaget er fortsatt eksakt.
    s.cas_flip(2);
    assert_eq!(s.cas_rows()[1].result[0].value.text, "sqrt(2)");
    assert_eq!(row(&mut s, 3, "$1^2").result[0].value.text, "2");
}

#[test]
fn rows_without_a_graph_have_nothing_to_show() {
    let mut s = session(AnswerForm::Exact);
    assert!(row(&mut s, 1, "sqrt(2) + 1").no_graph);
    assert!(!row(&mut s, 2, "a := 3").no_graph);
    // D344 K1: et uttrykk i én variabel uten navn er ingen graf, så øyet vises ikke (S2).
    assert!(row(&mut s, 3, "x + 1").no_graph);
    assert!(row(&mut s, 4, "(x+2)^2").no_graph);
    assert!(!row(&mut s, 5, "f(x) = x^2").no_graph);
    assert!(!row(&mut s, 6, "(1, 2)").no_graph);
    assert!(!row(&mut s, 7, "y = 2x + 1").no_graph);
    assert!(!row(&mut s, 8, "g := x^2").no_graph);
    // En navngitt rad med en kommando som gir en funksjon, kan vises med øyet.
    assert!(!row(&mut s, 9, "h = Deriver(a*x^3 + x; x)").no_graph);
    assert!(matches!(s.cas_show(9, true), setika_api::CasResult::Ok { .. }));
    assert!(s.cas_rows()[8].shown, "raden vises");
    // Løsningene av en `Løs`-rad uten navn har ingen graf (D344 K1).
    assert!(row(&mut s, 10, "Løs(x^2 + x = 0)").no_graph);
    assert!(row(&mut s, 11, "Løs(x + y = 3, x - y = 1; x, y)").no_graph);
}

#[test]
fn the_form_and_flipped_rows_survive_a_file() {
    let mut s = session(AnswerForm::Decimal);
    row(&mut s, 1, "sqrt(2)");
    row(&mut s, 2, "1/3");
    s.cas_flip(2);
    let dir = std::env::temp_dir().join(format!("setika-answer-form-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("svar.setika");
    setika_doc::save(&s.to_document().unwrap(), &path).unwrap();
    let mut t = Session::new();
    t.load_document(&setika_doc::load(&path).unwrap()).unwrap();
    assert_eq!(t.settings().answer_form, AnswerForm::Decimal);
    let rows = t.cas_rows();
    assert_eq!(rows[0].result[0].value.text, "1.414");
    assert_eq!(rows[1].result[0].value.text, "1/3");
    std::fs::remove_dir_all(dir).ok();
}

/// E85 (3): svar med frie navn og betingede svar har også en desimalform; betingelsen står som før.
#[test]
fn answers_with_parameters_and_conditions_have_a_decimal_form() {
    let mut s = session(AnswerForm::Exact);
    let cases = [
        ("sqrt(2) a", ResultSign::Approx, "1.414*a", None),
        ("pi k + 1/3", ResultSign::Approx, "3.142*k + 0.333", None),
        // D374: løsninger med parametere og periodiske løsninger har også `≈` når siffer er
        // falt bort.
        (
            "Løs(x^2 = 2a; x)",
            ResultSign::Approx,
            "{x = -1.414*sqrt(a) når a ≥ 0, x = 1.414*sqrt(a) når a ≥ 0}",
            None,
        ),
        (
            "Løs(a x = sqrt(2); x)",
            ResultSign::Approx,
            "{x = 1.414/a når a ≠ 0, {} når a = 0}",
            None,
        ),
        (
            "Løs(sin(x) = 1/2; x)",
            ResultSign::Approx,
            "x = 0.524 + k·6.283 ∨ x = 2.618 + k·6.283 (k ∈ ℤ)",
            None,
        ),
    ];
    for (at, (text, sign, decimal, condition)) in cases.into_iter().enumerate() {
        assert!(row(&mut s, at + 1, text).alternate, "{text}");
        s.cas_flip(at + 1);
        let r = s.cas_rows().swap_remove(at);
        assert_eq!(shown_of(&r), [(sign, decimal.to_owned())], "{text}");
        assert_eq!(r.result[0].condition.as_ref().map(|c| c.text.as_str()), condition, "{text}");
    }
    // Ingen tall blir desimaltall, eller raden er en funksjonsdefinisjon: ingen knapp.
    for (at, text) in ["Løs(x^2 = a; x)", "x/2 + a", "f(x) := sqrt(2) x"].into_iter().enumerate() {
        assert!(!row(&mut s, at + 6, text).alternate, "{text}");
    }
}

/// E85 (3): den snudde raden beholder betingelsen også i svaret som lagres og eksporteres.
#[test]
fn a_flipped_conditional_answer_keeps_its_condition() {
    let mut s = session(AnswerForm::Exact);
    row(&mut s, 1, "Løs(x^2 = 2a; x)");
    s.cas_flip(1);
    let r = s.cas_rows().swap_remove(0);
    let output = r.output.unwrap().text;
    assert!(output.contains("1.414") && output.contains("når a ≥ 0"), "{output}");
    let text = s.export_markdown().unwrap();
    assert!(text.contains("når a ≥ 0"), "{text}");
}

/// E85 (3), sporets valg: i et dokument med desimalsvar står svar med parametere som desimaltall
/// når et tall blir desimaltall; uttrykk uten slike tall står som de er.
#[test]
fn a_decimal_document_shows_parameters_with_decimals() {
    let mut s = session(AnswerForm::Decimal);
    for (at, (text, shown)) in [
        ("2 pi r", (ResultSign::Approx, "6.283*r")),
        ("Integral(x^2; x)", (ResultSign::Equals, "x^3/3")),
        ("Løs(3x = a; x)", (ResultSign::Gives, "x = a/3")),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(shown_of(&row(&mut s, at + 1, text)), [(shown.0, shown.1.to_owned())], "{text}");
    }
}

/// E148: et desimaltall motoren har regnet ut fra eksakte inndata (forklaringsgraden, en lang
/// sum), og som er avrundet i visningen, står med `≈`, ikke `=`. Et desimaltall som er akkurat
/// det svaret viser, står med `=`.
#[test]
fn a_computed_decimal_from_exact_input_is_approx_when_rounded() {
    let mut s = session(AnswerForm::Exact);
    row(&mut s, 1, "f(x) = 2x + 1");
    for (n, text, shown) in [
        (2, "Forklaringsgrad(RegLin((0, 1), (1, 3), (2, 4)))", "0.964"),
        (3, "Forklaringsgrad((0, 1), (1, 3), (2, 4); f)", "0.786"),
        (4, "Sum(1/k; k, 1, 1001)", "7.486"),
    ] {
        let r = row(&mut s, n, text);
        assert_eq!(shown_of(&r), [(ResultSign::Approx, shown.to_owned())], "{text}: {r:?}");
    }
    // Rader under som bruker svaret, regner med en tilnærmet verdi.
    let r = row(&mut s, 5, "$2 + 1");
    assert_eq!(r.result[0].sign, ResultSign::Approx, "{r:?}");
}

/// D81: et svar med mer enn ti ledd, eller en brøk med mer enn 40 siffer, står som desimaltall til
/// eleven ber om det eksakte. Ti ledd, hele tall og svar med ukjente står eksakt.
#[test]
fn a_long_answer_is_decimal_until_asked() {
    let mut s = session(AnswerForm::Exact);
    let cases = [
        // Ti ledd og elleve ledd.
        ("Sum(sqrt(k); k, 2, 14) - Sum(sqrt(k); k, 11, 11)", None),
        ("Trapesmetoden(sin(x); 0, 2, 10)", None),
        ("Trapesmetoden(sin(x); 0, 2, 11)", Some("1.412")),
        // Leddene telles i svaret, ikke i summen.
        ("Sum(k; k, 1, 100)", None),
        ("2^200", None),
        ("Utvid((x + 1)^12)", None),
        ("(5/6)^20", None),
        ("(5/6)^40", Some("0.001")),
        ("{1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12}", None),
        ("a = Trapesmetoden(sin(x); 0, 2, 20)", Some("a ≈ 1.415")),
        ("Løs(x = Trapesmetoden(sin(x); 0, 2, 20))", Some("x ≈ 1.415")),
    ];
    for (at, (text, decimal)) in cases.into_iter().enumerate() {
        let r = row(&mut s, at + 1, text);
        assert!(r.error.is_none(), "{text}: {:?}", r.error);
        assert_eq!(r.long, decimal.is_some(), "{text}");
        match decimal {
            Some(decimal) => {
                assert_eq!(r.result.len(), 1, "{text}");
                assert_eq!(r.result[0].value.text, decimal, "{text}");
                assert!(r.showing_decimal && r.alternate, "{text}");
                assert!(!r.form.unwrap().approximate, "{text}");
            }
            None => assert!(!r.showing_decimal, "{text}: {:?}", shown_of(&r)),
        }
    }
}

/// D81: motoren regner videre med det eksakte svaret, og radene som bruker det, telles for seg.
#[test]
fn a_long_answer_is_used_exactly() {
    let mut s = session(AnswerForm::Exact);
    row(&mut s, 1, "S := Trapesmetoden(sin(x); 0, 2, 20)");
    assert_eq!(row(&mut s, 2, "S - S + sqrt(2)").result[0].value.text, "sqrt(2)");
    let r = row(&mut s, 3, "2S + 1");
    assert_eq!(shown_of(&r), [(ResultSign::Approx, "3.83".to_owned())]);
    // `$n` alene følger rad n (T5).
    let r = row(&mut s, 4, "$3");
    assert_eq!(shown_of(&r), [(ResultSign::Approx, "3.83".to_owned())]);
    s.cas_flip(3);
    let rows = s.cas_rows();
    assert!(rows[2].result[0].value.text.contains("sin"), "{:?}", shown_of(&rows[2]));
    assert_eq!(rows[2].result[0].sign, ResultSign::Equals);
    assert!(rows[2].long && !rows[2].showing_decimal);
    assert_eq!(rows[3].result[0].value.text, rows[2].result[0].value.text);
}

/// D81, D337: knappen går fra ≈ til ✓ og så til det eksakte svaret, og videre til ≈.
#[test]
fn the_button_shows_a_long_answer_exactly() {
    for form in [AnswerForm::Exact, AnswerForm::Decimal] {
        let mut s = session(form);
        row(&mut s, 1, "Trapesmetoden(sin(x); 0, 2, 20)");
        let now = |s: &Session| {
            let r = s.cas_rows().swap_remove(0);
            (r.form.unwrap().now, r.result[0].value.text.contains("sin"))
        };
        assert_eq!(now(&s), (RowForm::Decimal, false), "{form:?}");
        s.cas_cycle(1);
        assert_eq!(now(&s).0, RowForm::Keep, "{form:?}");
        s.cas_cycle(1);
        assert_eq!(now(&s), (RowForm::Exact, true), "{form:?}");
        s.cas_cycle(1);
        assert_eq!(now(&s), (RowForm::Decimal, false), "{form:?}");
        // Direkte bytte begge veier.
        s.cas_flip(1);
        assert_eq!(now(&s), (RowForm::Exact, true), "{form:?}");
        s.cas_flip(1);
        assert_eq!(now(&s), (RowForm::Decimal, false), "{form:?}");
    }
}

/// D81: en rad eleven har satt til desimaltall, står med desimaltall også når en glider gjør svaret
/// langt eller kort.
#[test]
fn the_chosen_form_stands_when_the_length_changes() {
    let mut s = session(AnswerForm::Exact);
    row(&mut s, 1, "n = 4");
    row(&mut s, 2, "Trapesmetoden(sin(x); 0, 2, n)");
    let decimal = |s: &Session| s.cas_rows()[1].showing_decimal;
    assert!(!decimal(&s));
    s.cas_flip(2);
    assert!(decimal(&s));
    for (n, long) in [(20, true), (4, false)] {
        row(&mut s, 1, &format!("n = {n}"));
        assert!(decimal(&s), "n = {n}");
        assert_eq!(s.cas_rows()[1].long, long, "n = {n}");
    }
    s.cas_flip(2);
    for n in [4, 20, 4] {
        row(&mut s, 1, &format!("n = {n}"));
        assert!(!decimal(&s), "n = {n}");
    }
    // Uten valg følger formen lengden.
    row(&mut s, 3, "Trapesmetoden(cos(x); 0, 2, n)");
    for (n, long) in [(4, false), (20, true), (4, false)] {
        row(&mut s, 1, &format!("n = {n}"));
        assert_eq!(s.cas_rows()[2].showing_decimal, long, "n = {n}");
    }
}

/// D81: ber eleven om det eksakte mens svaret er kort og dokumentet viser desimaltall, står det
/// eksakt også når svaret blir langt.
#[test]
fn the_exact_form_chosen_for_a_short_answer_stands() {
    let mut s = session(AnswerForm::Decimal);
    row(&mut s, 1, "n = 4");
    row(&mut s, 2, "Trapesmetoden(sin(x); 0, 2, n)");
    s.cas_flip(2);
    for n in [4, 20, 4] {
        row(&mut s, 1, &format!("n = {n}"));
        assert!(!s.cas_rows()[1].showing_decimal, "n = {n}");
    }
}

/// D81: lengden på et svar bytter bare formen i raden selv, ikke i radene som viser til den.
#[test]
fn a_long_answer_does_not_change_the_rows_that_refer_to_it() {
    let mut s = session(AnswerForm::Exact);
    row(&mut s, 1, "n = 4");
    row(&mut s, 2, "Trapesmetoden(sin(x); 0, 2, n)");
    row(&mut s, 3, "$2 - $2 + sqrt(2)");
    row(&mut s, 4, "$2 - $2 + sqrt(3)");
    row(&mut s, 5, "$2");
    s.cas_flip(4);
    for n in [4, 20, 4] {
        row(&mut s, 1, &format!("n = {n}"));
        let rows = s.cas_rows();
        assert_eq!(rows[2].result[0].value.text, "sqrt(2)", "n = {n}");
        assert_eq!(rows[3].result[0].value.text, "1.732", "n = {n}");
        assert_eq!(rows[4].showing_decimal, rows[1].showing_decimal, "n = {n}");
    }
    // `$2` alene følger rad 2, også når det lange svaret står eksakt, og kan byttes for seg.
    row(&mut s, 1, "n = 20");
    s.cas_flip(2);
    let decimal = |s: &Session, n: usize| s.cas_rows()[n - 1].showing_decimal;
    assert!(!decimal(&s, 2) && !decimal(&s, 5));
    s.cas_flip(5);
    assert!(!decimal(&s, 2) && decimal(&s, 5));
    s.cas_flip(5);
    assert!(!decimal(&s, 5));
}

/// D81: valget om å se det lange svaret eksakt følger fila.
#[test]
fn a_long_exact_answer_survives_a_file() {
    let mut s = session(AnswerForm::Exact);
    row(&mut s, 1, "Trapesmetoden(sin(x); 0, 2, 20)");
    s.cas_flip(1);
    let mut t = Session::new();
    t.load_document(&s.to_document().unwrap()).unwrap();
    let r = t.cas_rows().swap_remove(0);
    assert!(r.long && !r.showing_decimal, "{:?}", shown_of(&r));
}

/// #230: et langt svar kan regnes videre med, og en lang sum gir et svar i stedet for «for stort».
#[test]
fn long_answers_never_become_too_large() {
    let mut s = session(AnswerForm::Exact);
    row(&mut s, 1, "S := Trapesmetoden(e^(-x^2); 0, 2, 40)");
    for (input, expected) in [
        ("S^2", "0.778"),
        ("1/S", "1.134"),
        ("S/(S + 1)", "0.469"),
        ("Trapesmetoden(e^(-x^2); 0, 2, 400)", "0.882"),
        ("Sum(1/(1 + sqrt(k)); k, 1, 40)", "8.381"),
        ("Produkt(1 + sqrt(k); k, 1, 20)", "829005881423.352"),
    ] {
        let r = row(&mut s, 2, input);
        assert_eq!(shown_of(&r), [(ResultSign::Approx, expected.to_owned())], "{input}");
    }
    // Ledd som trekkes sammen, er fortsatt eksakte.
    let r = row(&mut s, 2, "Sum(k*π; k, 1, 300)");
    assert_eq!(shown_of(&r)[0], (ResultSign::Equals, "45150*π".to_owned()));
}

/// En rot regnes som sin egen bokstav når et uttrykk faktoriseres. Blir en faktor et tall, går den inn
/// i tallet foran, og tallene står foran bokstavene.
#[test]
fn a_factor_that_is_a_number_joins_the_coefficient() {
    for (question, expected) in [
        ("Faktoriser((x + 1)^(3/2) - x*sqrt(x + 1))", "sqrt(x + 1)"),
        ("Faktoriser(sqrt(x)*x + sqrt(x)*(2 - x))", "2*sqrt(x)"),
        ("Faktoriser(sqrt(x)*x - sqrt(x)*(x + 3))", "-3*sqrt(x)"),
        ("Faktoriser(sqrt(2)*x)", "sqrt(2)*x"),
        ("Faktoriser(x^2 - 5x + 6)", "(x - 3)*(x - 2)"),
        ("acot(1)", "π/4"),
        ("acot(-sqrt(3))", "-π/6"),
        ("acosh(1)", "0"),
        ("atanh(1)", "FEIL Ikke definert."),
    ] {
        assert_eq!(crate::common::run_one(question), expected, "{question}");
    }
}
