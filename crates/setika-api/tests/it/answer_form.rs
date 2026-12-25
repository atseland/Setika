//! Svarform i CAS-radene: motoren regner eksakt, dokumentets valg og bytte per rad bestemmer
//! bare hvilken form som vises.

use setika_api::{CasMode, CasRowDto, DocSettings, ResultSign, Session};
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
