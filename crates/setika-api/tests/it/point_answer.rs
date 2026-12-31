//! D383: en rad med en punktkommando viser bare punktene, én linje per punkt. Svarlinja står bare
//! når punktene ikke sier alt svaret sier: en løsning uten eget synlig punkt, eller en eksakt verdi
//! punktet ikke har.

use crate::common::{id, put, put_at};
use setika_api::{CasMode, CasResult, CasRowDto, ObjectPatch, ResultSign, RowForm, Session};
use setika_doc::{AngleUnit, AnswerForm};

fn lines(row: &CasRowDto) -> Vec<String> {
    row.result.iter().map(|l| l.value.text.clone()).collect()
}

fn shown(s: &Session, row: usize) -> Vec<String> {
    lines(&s.cas_rows()[row - 1])
}

/// Linjene til `call` når `f` er skrevet på raden over.
fn answer(f: &str, call: &str) -> Vec<String> {
    let mut s = Session::new();
    put(&mut s, f);
    lines(&put(&mut s, call))
}

fn set(s: &mut Session, form: AnswerForm, unit: AngleUnit) {
    let mut settings = s.settings();
    settings.answer_form = form;
    settings.angle_unit = unit;
    s.set_settings(settings);
}

fn visible(s: &mut Session, name: &str, visible: bool) {
    let id = id(s, name);
    s.update_objects(&[id], &ObjectPatch { visible: Some(visible), ..Default::default() });
}

#[test]
fn each_point_command_shows_only_the_points() {
    for (f, call, expected) in [
        ("f(x) := x^2 - 4", "Nullpunkt(f)", &["A = (-2, 0)", "B = (2, 0)"][..]),
        ("f(x) := x^2 - 4", "N = Nullpunkt(f)", &["N = (-2, 0)", "A = (2, 0)"]),
        ("f(t) := t^2 - 4", "Nullpunkt(f)", &["A = (-2, 0)", "B = (2, 0)"]),
        // Dobbeltrot: én løsning, ett punkt.
        ("f(x) := (x - 1)^2", "Nullpunkt(f)", &["A = (1, 0)"]),
        ("f(x) := x^2 - 2", "Nullpunkt(f)", &["A = (-sqrt(2), 0)", "B = (sqrt(2), 0)"]),
        ("f(x) := x^3 - 3x", "Toppunkt(f)", &["A = (-1, 2)"]),
        ("f(x) := x^3 - 3x", "Bunnpunkt(f)", &["A = (1, -2)"]),
        ("f(x) := x^3 - 3x", "Vendepunkt(f)", &["A = (0, 0)"]),
        ("f(x) := x^3", "Terrassepunkt(f)", &["A = (0, 0)"]),
        ("f(x) := x^2 - 1, x < 1; 3 - x, x >= 1", "Nullpunkt(f)", &["A = (-1, 0)", "B = (3, 0)"]),
        ("f(x) := x^2 - 2", "Skjæring(f, y = 0)", &["A = (-sqrt(2), 0)", "B = (sqrt(2), 0)"]),
        ("f(x) := x^2 - 2", "SkjæringYAkse(f)", &["A = (0, -2)"]),
        // Periodisk med definisjonsmengde: verdien kommer fra svaret i raden.
        ("f(x) := sin(x), 0 <= x <= 7", "Toppunkt(f)", &["A = (π/2, 1)"]),
        // Uhåndterlig eksakt verdi: ≈-linja står under (D81).
        (
            "f(x) := sin(x) + 2cos(x), 0 <= x <= 6",
            "Toppunkt(f)",
            &["A = (atan(1/2), sqrt(5))", "A ≈ (0.464, 2.236)"],
        ),
    ] {
        assert_eq!(answer(f, call), expected, "{f}: {call}");
    }
}

/// `Ekstremalpunkt` sier hvilken type hvert punkt er, så svarlinja står.
#[test]
fn extremal_points_keep_the_answer_line() {
    assert_eq!(
        answer("f(x) := x^2 - 2x", "Ekstremalpunkt(f)"),
        ["{Bunnpunkt = (1, -1)}", "A = (1, -1)"]
    );
}

/// Uten et eget synlig punkt for hver løsning står svarlinja.
#[test]
fn the_answer_line_stays_when_a_solution_has_no_point() {
    assert_eq!(answer("f(x) := x^2 + 1", "Nullpunkt(f)"), ["{}"]);
    assert_eq!(answer("f(x) := x", "Nullpunkt(x^2 - 4)"), ["x = -2 ∨ x = 2"]);
    assert_eq!(answer("f(x) := sin(x)", "Nullpunkt(f)")[0], "x = k·π (k ∈ ℤ)");
    // To like rader har hvert sitt sett punkter (#272).
    let mut s = Session::new();
    put(&mut s, "f(x) := x^2 - 4");
    put(&mut s, "Nullpunkt(f)");
    assert_eq!(lines(&put(&mut s, "Nullpunkt(f)")), ["C = (-2, 0)", "D = (2, 0)"]);
    // Et rom har ingen punkter på grafen.
    let mut s = crate::common::session_on(setika_api::SurfaceKind::Space);
    put(&mut s, "f(x) := x^2 - 4");
    assert_eq!(lines(&put(&mut s, "Nullpunkt(f)")), ["x = -2 ∨ x = 2"]);
}

/// Mange løsninger: enten har hver sitt punkt, eller så står svarlinja.
#[test]
fn many_solutions_are_all_shown_or_the_line_stays() {
    for end in [100, 400] {
        let got = answer(&format!("f(x) := sin(x), 0 <= x <= {end}"), "Toppunkt(f)");
        let count = (f64::from(end) / std::f64::consts::TAU + 0.75).floor() as usize;
        assert!(got[0].starts_with('{') || got.len() == count, "{end}: {} av {count}", got.len());
    }
}

/// I en definisjonsmengde er nullpunktene til en periodisk funksjon byttet ut med de eksakte, så
/// punktene er eksakte og raden har ingen merknad om søk (E147).
#[test]
fn periodic_zeros_in_a_domain_are_exact_points() {
    for (f, expected) in [
        ("f(x) := sin(x), 1 <= x <= 7", &["A = (π, 0)", "B = (2*π, 0)"][..]),
        ("f(x) := 2sin(pi/4*x) + sqrt(2), 0 <= x <= 8", &["A = (5, 0)", "B = (7, 0)"]),
    ] {
        let mut s = Session::new();
        put(&mut s, f);
        let row = put(&mut s, "Nullpunkt(f)");
        assert_eq!(lines(&row), expected, "{f}");
        assert_eq!(row.note, None, "{f}");
    }
}

/// D380: fant motoren løsningene ved søk, står punktene med ≈, og merknaden sier det.
#[test]
fn searched_solutions_never_give_an_exact_point() {
    let mut s = Session::new();
    put(&mut s, "f(x) := sin(x) - x/10, 1 <= x <= 8");
    let row = put(&mut s, "Nullpunkt(f)");
    assert_eq!(row.note.as_ref().map(|n| n.code.as_str()), Some("cas.searchedPoints"));
    assert_eq!(lines(&row), ["A ≈ (2.852, 0)", "B ≈ (7.068, 0)"]);
    // Uten definisjonsmengde: punktene sier det samme, og merknaden står.
    let mut s = Session::new();
    put(&mut s, "f(x) := e^x - 3x");
    let row = put(&mut s, "Nullpunkt(f)");
    assert_eq!(lines(&row), ["A ≈ (0.619, 0)", "B ≈ (1.512, 0)"]);
    assert_eq!(row.note.map(|n| n.code), Some("cas.searchedPoints".to_owned()));
}

#[test]
fn degrees_give_the_point_in_degrees() {
    let mut s = Session::new();
    set(&mut s, AnswerForm::Exact, AngleUnit::Degrees);
    put(&mut s, "f(x) := sin(x), 0 <= x <= 360");
    assert_eq!(lines(&put(&mut s, "T = Toppunkt(f)")), ["T = (90, 1)"]);
    assert_eq!(lines(&put(&mut s, "Bunnpunkt(f)")), ["A = (270, -1)"]);
}

/// Vinkelen `asin(…)` og `atan(…)` i et eksakt punkt er i grader, som i figuren.
#[test]
fn degrees_give_inverse_functions_as_exact_points() {
    let mut s = Session::new();
    set(&mut s, AnswerForm::Exact, AngleUnit::Degrees);
    put(&mut s, "f(x) := sin(x) + 2cos(x), 0 <= x <= 360");
    let top = ["T = (atan(1/2), sqrt(5))", "T ≈ (26.565, 2.236)"];
    assert_eq!(lines(&put(&mut s, "T = Toppunkt(f)")), top);
    put(&mut s, "g(x) := 5sin(x) - 3, 0 <= x <= 360");
    assert_eq!(
        lines(&put(&mut s, "Nullpunkt(g)")),
        ["A = (asin(3/5), 0)", "A ≈ (36.87, 0)", "B = (180 - asin(3/5), 0)", "B ≈ (143.13, 0)"]
    );
    // Navnet alene er det samme punktet.
    assert_eq!(lines(&put(&mut s, "x(T)")).last().unwrap(), "26.565");
}

/// D337: knappen bytter alle punktlinjene, også i rader uten eget svar (`Skjæring`) og i 3D.
#[test]
fn the_button_switches_every_point_line() {
    let flat = |rows: &[&str], exact: &[&str], decimal: &[&str]| {
        let mut s = Session::new();
        for row in rows {
            put(&mut s, row);
        }
        let n = rows.len();
        assert_eq!(shown(&s, n), exact);
        s.cas_cycle(n);
        assert_eq!(shown(&s, n), decimal);
        assert_eq!(s.cas_rows()[n - 1].form.as_ref().unwrap().now, RowForm::Decimal);
        while s.cas_rows()[n - 1].form.as_ref().unwrap().now != RowForm::Exact {
            s.cas_cycle(n);
        }
        assert_eq!(shown(&s, n), exact);
    };
    let exact = ["A = (-sqrt(2), 0)", "B = (sqrt(2), 0)"];
    let decimal = ["A ≈ (-1.414, 0)", "B ≈ (1.414, 0)"];
    flat(&["f(x) := x^2 - 2", "Nullpunkt(f)"], &exact, &decimal);
    flat(&["f(x) := x^2 - 2", "Skjæring(f, y = 0)"], &exact, &decimal);
    flat(
        &["c: x^2/9 + y^2/4 = 1", "Brennpunkt(c)"],
        &["A = (-sqrt(5), 0)", "B = (sqrt(5), 0)"],
        &["A ≈ (-2.236, 0)", "B ≈ (2.236, 0)"],
    );
    let mut s = crate::common::session_on(setika_api::SurfaceKind::Space);
    put(&mut s, "Skjæring(Linje((0, 0, 0), (1, 1, 1)), Kule((0, 0, 0), 2))");
    assert!(shown(&s, 1).iter().all(|l| l.contains(" = ")), "{:?}", shown(&s, 1));
    s.cas_cycle(1);
    assert_eq!(shown(&s, 1), ["A ≈ (-1.155, -1.155, -1.155)", "B ≈ (1.155, 1.155, 1.155)"]);
}

/// «Svar som: Desimal», Ctrl+Enter og ✓ gir også én linje per punkt.
#[test]
fn every_form_has_one_line_per_point() {
    let decimal = ["A ≈ (-1.414, 0)", "B ≈ (1.414, 0)"];
    let mut s = Session::new();
    set(&mut s, AnswerForm::Decimal, AngleUnit::Radians);
    put(&mut s, "f(x) := x^2 - 2");
    assert_eq!(lines(&put(&mut s, "Nullpunkt(f)")), decimal);
    for (mode, expected) in
        [(CasMode::Numeric, decimal), (CasMode::Keep, ["A = (-sqrt(2), 0)", "B = (sqrt(2), 0)"])]
    {
        let mut s = Session::new();
        put(&mut s, "f(x) := x^2 - 2");
        let CasResult::Ok { row } = s.cas_eval(2, "Nullpunkt(f)", mode) else { panic!() };
        assert_eq!(lines(&row), expected, "{mode:?}");
    }
}

/// Et skjult punkt tar svarlinja tilbake, og den går bort når punktet vises. Angre, omskriving og
/// lagring gir samme rad.
#[test]
fn hiding_a_point_brings_the_answer_line_back() {
    let all = ["A = (-1, 0)", "B = (0, 0)", "C = (1, 0)"];
    let without = ["x = -1 ∨ x = 0 ∨ x = 1", "A = (-1, 0)", "C = (1, 0)"];
    let mut s = Session::new();
    put(&mut s, "f(x) := x^3 - x");
    assert_eq!(lines(&put(&mut s, "Nullpunkt(f)")), all);
    visible(&mut s, "B", false);
    assert_eq!(shown(&s, 2), without);
    let mut opened = Session::new();
    opened.load_document(&s.to_document().unwrap()).unwrap();
    assert_eq!(shown(&opened, 2), without);
    assert!(s.undo());
    assert_eq!(shown(&s, 2), all);
    let mut opened = Session::new();
    opened.load_document(&s.to_document().unwrap()).unwrap();
    assert_eq!(shown(&opened, 2), all);
    // Skrevet om, og angret.
    put_at(&mut s, 2, "Toppunkt(f)");
    assert_eq!(shown(&s, 2).len(), 1);
    assert!(s.undo());
    assert_eq!(shown(&s, 2), all);
}

/// Navnet og `$n` gir det samme som før, uansett hva raden viser.
#[test]
fn references_are_the_same_as_before() {
    let mut s = Session::new();
    put(&mut s, "f(x) := x^2 - 4");
    put(&mut s, "N = Nullpunkt(f)");
    assert_eq!(lines(&put(&mut s, "N")), ["(-2, 0)"]);
    assert_eq!(lines(&put(&mut s, "x(N)")), ["-2"]);
    let mut s = Session::new();
    put(&mut s, "f(x) := x^2 - 4");
    put(&mut s, "Nullpunkt(f)");
    assert_eq!(lines(&put(&mut s, "$2")), ["x = -2 ∨ x = 2"]);
}

/// Gir glideren flere løsninger enn raden hadde punkter, får hver sitt, og svarlinja trengs ikke (#278).
#[test]
fn a_slider_that_adds_solutions_gives_each_a_point() {
    let mut s = Session::new();
    put(&mut s, "a := 0");
    assert!(matches!(s.cas_show(1, true), CasResult::Ok { .. }));
    put(&mut s, "f(x) := x^2 - a");
    assert_eq!(lines(&put(&mut s, "Nullpunkt(f)")), ["A = (0, 0)"]);
    let slider = id(&s, "a");
    assert!(s.set_slider(slider, 4.0, None));
    assert_eq!(shown(&s, 3), ["A = (-2, 0)", "B = (2, 0)"]);
    assert!(s.set_slider(slider, 0.0, None));
    assert_eq!(shown(&s, 3), ["A = (0, 0)"]);
    assert!(s.set_slider(slider, -1.0, None));
    assert_eq!(shown(&s, 3), ["{}"]);
}

/// Svaret i raden (`output`) er den første linja, med ett klikkbart punkt per linje (D342).
#[test]
fn the_output_and_the_parts_follow_the_lines() {
    let mut s = Session::new();
    put(&mut s, "f(x) := x^2 - 4");
    let row = put(&mut s, "Nullpunkt(f)");
    assert_eq!(row.output.as_ref().unwrap().text, "A = (-2, 0)");
    assert_eq!(row.defines.as_deref(), Some("A"));
    for (line, point) in row.result.iter().zip(["(-2, 0)", "(2, 0)"]) {
        assert_eq!(line.sign, ResultSign::Gives);
        let picks: Vec<_> = line.parts.iter().filter_map(|p| p.pick.as_ref()).collect();
        assert_eq!(picks.iter().map(|p| p.text.as_str()).collect::<Vec<_>>(), [point]);
    }
}

/// Eksporten til Markdown har alle punktene, ikke bare det første.
#[test]
fn the_markdown_export_has_every_point() {
    let mut s = Session::new();
    put(&mut s, "f(x) := x^2 - 4");
    put(&mut s, "Nullpunkt(f)");
    let text = s.export_markdown().unwrap();
    assert!(text.contains("| A = (-2, 0)<br>B = (2, 0) |"), "{text}");
}

/// En avrundet linje under det eksakte svaret står med ≈, som i raden.
#[test]
fn the_markdown_export_marks_rounded_lines() {
    let mut s = Session::new();
    put(&mut s, "ln(2)");
    put(&mut s, "f(x) := e^x - 2");
    put(&mut s, "Nullpunkt(f)");
    let text = s.export_markdown().unwrap();
    assert!(text.contains("| ln(2)<br>≈ 0.693 |"), "{text}");
    assert!(text.contains("| A = (ln(2), 0)<br>A ≈ (0.693, 0) |"), "{text}");
}

/// #206: samme løsning fra to faktorer står én gang, så punktene sier alt svaret sier.
#[test]
fn a_solution_shared_by_two_factors_is_shown_once() {
    for f in ["sqrt(x)*sin(x)", "x*sin(x)"] {
        assert_eq!(
            answer(&format!("f(x) := {f}, 0 <= x <= 10"), "Nullpunkt(f)"),
            ["A = (0, 0)", "B = (π, 0)", "C = (2*π, 0)", "D = (3*π, 0)"],
            "{f}"
        );
    }
    // To ekte løsninger tett sammen er fortsatt to.
    let near = answer("f(x) := (x-1)*(x-1-1/10^6), 0 <= x <= 10", "Nullpunkt(f)");
    assert_eq!(near.iter().filter(|l| l.contains(" = ")).count(), 2, "{near:?}");
}

/// #206: navnet eleven ga, står på første linje også når raden ga flere punkter.
#[test]
fn the_first_of_several_points_has_the_name_from_the_row() {
    let mut s = Session::new();
    s.set_surface(setika_api::SurfaceKind::Space);
    for text in ["A = (0, 0, 0)", "B = (1, 0, 0)", "K = Kule(A, 3)", "g = Linje(A, B)"] {
        put(&mut s, text);
    }
    let row = put(&mut s, "P = Skjæring(K, g)");
    assert_eq!(lines(&row), ["P = (-3, 0, 0)", "C = (3, 0, 0)"]);
    assert_eq!(row.output.as_ref().unwrap().text, "P = (-3, 0, 0)");
}

/// #206: ≈ står også på første linje i Markdown-eksporten når svaret bare er avrundet.
#[test]
fn the_markdown_export_marks_a_rounded_first_line() {
    let mut s = Session::new();
    s.cas_eval(1, "2/3", CasMode::Numeric);
    put(&mut s, "f(x) := x + e^x");
    put(&mut s, "Nullpunkt(f)");
    put(&mut s, "4/2");
    let text = s.export_markdown().unwrap();
    assert!(text.contains("| ≈ 0.667 |"), "{text}");
    // Et navngitt punkt har tegnet i linja selv, og et eksakt svar har ikke noe tegn.
    assert!(text.contains("| A ≈ (-0.567, 0) |"), "{text}");
    assert!(text.contains("| 2 |") && !text.contains("≈ 2 |"), "{text}");
}

/// Linjene med tegnet foran, for svar uten navn.
fn signed(s: &Session, row: usize) -> Vec<(ResultSign, String)> {
    s.cas_rows()[row - 1].result.iter().map(|l| (l.sign, l.value.text.clone())).collect()
}

/// #205: radene under regner med det eksakte punktet raden viste, ikke figurens flyttall.
#[test]
fn rows_below_use_the_exact_point_the_row_showed() {
    let exact = |text: &str| vec![(ResultSign::Equals, text.to_owned())];
    let mut s = Session::new();
    put(&mut s, "f(x) := sin(x), 0 <= x <= 7");
    put(&mut s, "E = Ekstremalpunkt(f)");
    for (text, expected) in [
        ("E", "(π/2, 1)"),
        ("x(E)", "π/2"),
        // Punktet uten navn i raden.
        ("x(A)", "3*π/2"),
        ("Avstand(E, A)", "sqrt(4 + π^2)"),
        ("f(x(E))", "1"),
    ] {
        put(&mut s, text);
        assert_eq!(signed(&s, s.cas_rows().len()), exact(expected), "{text}");
    }
    let row = put(&mut s, "1/(x(E) - π/2)");
    assert_eq!(row.error.map(|e| e.code), Some("cas.undefined".to_owned()));

    // Endres funksjonen, følger radene under med, også når svaret slutter å være eksakt.
    put_at(&mut s, 1, "f(x) := 2sin(x), 0 <= x <= 7");
    assert_eq!(signed(&s, 3), exact("(π/2, 2)"));
    put_at(&mut s, 1, "f(x) := sin(x) - x^2/10, 0 <= x <= 7");
    assert_eq!(signed(&s, 4)[0].0, ResultSign::Approx, "{:?}", signed(&s, 4));
    put_at(&mut s, 1, "f(x) := sin(x), 0 <= x <= 7");
    assert_eq!(signed(&s, 4), exact("π/2"));

    // Grader.
    set(&mut s, AnswerForm::Exact, AngleUnit::Degrees);
    put_at(&mut s, 1, "f(x) := sin(x), 0 <= x <= 360");
    assert_eq!(signed(&s, 4), exact("90"));
}

/// #205: et tilnærmet svar gir tilnærmede rader under.
#[test]
fn rows_below_an_approximate_answer_stay_approximate() {
    let mut s = Session::new();
    put(&mut s, "f(x) := sin(x) - x^2/10, 0 <= x <= 7");
    put(&mut s, "T = Toppunkt(f)");
    for text in ["T", "x(T)", "Avstand(T, (0, 0))"] {
        put(&mut s, text);
        let shown = signed(&s, s.cas_rows().len());
        assert!(shown.iter().all(|l| l.0 == ResultSign::Approx), "{text}: {shown:?}");
    }
}

/// #209: hver løsning hører til ett punkt, også når to ligger så tett at de er like i desimalene.
#[test]
fn a_point_never_shows_the_value_of_the_neighbouring_solution() {
    for (f, call, expected) in [
        ("f(x) := sin(x)*(x-1/10^7), 0 <= x <= 3", "Nullpunkt(f)", &["(0, 0)", "(1/10000000, 0)"]),
        ("f(x) := sqrt(x)*(x-1/10^9)", "Nullpunkt(f)", &["(0, 0)", "(1/1000000000, 0)"]),
        ("f(x) := sqrt(x)*(x-1/10^9)", "Skjæring(f, y = 0)", &["(0, 0)", "(1/1000000000, 0)"]),
        ("f(x) := x*(x-1/10^13)", "Skjæring(f, y = 0)", &["(0, 0)", "(1/10000000000000, 0)"]),
    ] {
        let mut s = Session::new();
        let form = s.settings().answer_form;
        set(&mut s, form, AngleUnit::Radians);
        put(&mut s, f);
        let shown = lines(&put(&mut s, call));
        for (name, value) in ["A", "B"].iter().zip(expected) {
            assert!(shown.contains(&format!("{name} = {value}")), "{f} {call}: {shown:?}");
        }
    }
    for (f, call, count) in [
        ("f(x) := x^3/3 - x^2/(2*10^9)", "Ekstremalpunkt(f)", 2),
        ("f(x) := x^4/12 - x^3/(6*10^13)", "Vendepunkt(f)", 2),
    ] {
        let mut s = Session::new();
        put(&mut s, f);
        assert_eq!(put(&mut s, call).owns.len(), count, "{f}");
    }
}

/// #209: punktene følger funksjonen når den endres, og er de samme etter angre og åpning.
#[test]
fn close_solutions_survive_editing_undo_and_reopening() {
    let mut s = Session::new();
    put(&mut s, "f(x) := x*(x-1/10^9)");
    put(&mut s, "Nullpunkt(f)");
    let close = ["A = (0, 0)", "B = (1/1000000000, 0)", "B ≈ (1·10^-9, 0)"];
    assert_eq!(shown(&s, 2), close);
    put_at(&mut s, 1, "f(x) := x*(x-1)");
    assert_eq!(shown(&s, 2), ["A = (0, 0)", "B = (1, 0)"]);
    put_at(&mut s, 1, "f(x) := x^2");
    assert_eq!(shown(&s, 2), ["A = (0, 0)"]);
    assert!(s.undo() && s.undo());
    assert_eq!(shown(&s, 2), close);
    let mut opened = Session::new();
    opened.load_document(&s.to_document().unwrap()).unwrap();
    assert_eq!(shown(&opened, 2), close);
    assert!(s.cas_delete(1));
    assert!(s.undo());
    assert_eq!(shown(&s, 2), close);
}

/// #209: kan ikke rekkefølgen avgjøres, er svaret en feil, ikke en negativ variasjonsbredde.
#[test]
fn an_undecided_order_is_an_error() {
    let mut s = Session::new();
    for call in ["Variasjonsbredde", "Min", "Sorter"] {
        let CasResult::Ok { row } = s.cas_eval(
            s.cas_rows().len() + 1,
            &format!("{call}({{1+e^(-3000)-e^(-3001), 1}})"),
            CasMode::Exact,
        ) else {
            panic!("{call}")
        };
        assert_eq!(row.error.map(|e| e.code).as_deref(), Some("list.orderUndecided"), "{call}");
    }
    // Fortegnet til `e^(-3000)` er vist av formen, selv om flyttallet er 0.
    let tiny = lines(&put(&mut s, "Variasjonsbredde({1+e^(-3000), 1})"));
    assert_eq!(tiny[0], "1/e^3000");
    let range = &lines(&put(&mut s, "Variasjonsbredde({sqrt(10^200+1), 10^100})"))[0];
    assert!(range.starts_with("sqrt("), "{range}");
    // Like verdier som er skrevet ulikt, er ikke en feil.
    let same = lines(&put(&mut s, "Median({ln(6), ln(2)+ln(3), 1})"));
    assert_eq!(same[0], "ln(6)");
    let same = lines(&put(&mut s, "Variasjonsbredde({sqrt(3+2*sqrt(2)), 1+sqrt(2)})"));
    assert_eq!(same.last().map(String::as_str), Some("0"));
    let sorted = &lines(&put(&mut s, "Sorter({9007199254740993, 9007199254740992})"))[0];
    assert!(sorted.starts_with("{9007199254740992"), "{sorted}");
    let points = &lines(&put(&mut s, "Sorter({(1, 9007199254740993), (1, 9007199254740992)})"))[0];
    assert!(points.ends_with("{(1, 9007199254740992), (1, 9007199254740993)}"), "{points}");
}

/// #219: om en linje møter et kjeglesnitt, avgjøres av tallene slik de er skrevet, også når en rad
/// over endres, slettes og angres.
#[test]
fn a_near_touch_follows_the_written_numbers() {
    fn missing(s: &Session, row: usize) -> Option<String> {
        let row = &s.cas_rows()[row - 1];
        let error = row.error.as_ref().map(|e| e.code.clone());
        error.or_else(|| row.note.as_ref().map(|n| n.code.clone()))
    }
    let none = Some("row.noCrossing".to_string());
    let mut s = Session::new();
    put(&mut s, "a := 0.9999999999999");
    put(&mut s, "Skjæring(x^2 - y^2 = 1, y = a*x)");
    let far = shown(&s, 2);
    assert!(far.len() == 2 && far.iter().all(|l| l.contains('≈')), "{far:?}");
    assert_eq!(s.cas_rows()[1].owns.len(), 2);
    put_at(&mut s, 1, "a := 1");
    assert_eq!((missing(&s, 2), shown(&s, 2).len()), (none.clone(), 0));
    put_at(&mut s, 1, "a := 0.6");
    assert_eq!(shown(&s, 2), ["A = (-1.25, -0.75)", "B = (1.25, 0.75)"]);
    assert!(s.undo() && s.undo());
    assert_eq!(shown(&s, 2), far);
    assert!(s.cas_delete(1));
    assert!(s.undo());
    assert_eq!(shown(&s, 2), far);

    let mut s = Session::new();
    put(&mut s, "k: x^2 + 4y^2 = 4");
    put(&mut s, "l: y = 1.0000000000000001");
    put(&mut s, "Skjæring(k, l)");
    assert_eq!(missing(&s, 3), none);
    put_at(&mut s, 2, "l: y = 1");
    assert_eq!(shown(&s, 3), ["A = (0, 1)"]);
    put_at(&mut s, 2, "l: y = 1.0000000000000001");
    assert_eq!(missing(&s, 3), none);
}

/// #178: et punkt med en ørliten koordinat vises avrundet, men radene under regner med tallet
/// punktet har, også gjennom `$n`.
#[test]
fn a_tiny_coordinate_is_carried_on() {
    let mut s = Session::new();
    put(&mut s, "f(x) := e^x - 2");
    put(&mut s, "Skjæring(f, y = 10^13*x)");
    let points = shown(&s, 2);
    assert!(points.len() == 2 && points[0] == "A ≈ (0, -1)", "{points:?}");
    put(&mut s, "10^13*x(A)");
    put(&mut s, "P := $2");
    put(&mut s, "10^13*x(P)");
    for row in [3, 5] {
        assert_eq!(shown(&s, row), ["-1"], "rad {row}");
    }
    put_at(&mut s, 2, "Skjæring(f, y = 2*10^13*x)");
    assert_eq!(shown(&s, 3), ["-0.5"]);
    assert!(s.undo());
    assert_eq!(shown(&s, 3), ["-1"]);
}

/// #219: et tall som avrundes i visningen, står med ≈, ikke som et eksakt uttrykk.
#[test]
fn a_rounded_constant_is_marked() {
    let mut s = Session::new();
    put(&mut s, "f(x) := x - 0.9999999999999999");
    for call in ["f(x)", "g(x) := f(x)", "x - 0.9999999999999999"] {
        let row = put(&mut s, call);
        for line in row.result.iter().filter(|l| l.value.text.ends_with("x - 1")) {
            assert!(
                line.sign == ResultSign::Approx || line.value.text.contains('≈'),
                "{call}: {}",
                line.value.text
            );
        }
        assert!(!row.result.is_empty(), "{call}");
    }
    assert_eq!(put(&mut s, "f(x)").result[0].sign, ResultSign::Approx);
}

/// En skjæring er den samme i begge rekkefølger. Grafikken lagrer funksjonen først, og raden viste
/// da bare det første punktet når kurven sto først.
#[test]
fn a_crossing_shows_every_point_whichever_curve_is_first() {
    for (curve, f, expected) in [
        ("k: x^2 + y^2 = 4", "f(x) := x", &["A = (-sqrt(2), -sqrt(2))", "B = (sqrt(2), sqrt(2))"]),
        ("k := Sirkel((0, 0), 2)", "f(x) := 0.5x", &["A ≈ (-1.789, -0.894)", "B ≈ (1.789, 0.894)"]),
        ("k: x^2 - y^2 = 1", "f(x) := 0.5x", &["A ≈ (-1.155, -0.577)", "B ≈ (1.155, 0.577)"]),
        ("k: x*y = 1", "f(x) := 4x", &["A = (-1/2, -2)", "B = (1/2, 2)"]),
    ] {
        for call in ["Skjæring(k, f)", "Skjæring(f, k)"] {
            let mut s = Session::new();
            put(&mut s, curve);
            put(&mut s, f);
            assert_eq!(lines(&put(&mut s, call)), expected, "{curve}, {f}: {call}");
            assert_eq!(shown(&s, 3), expected, "{curve}, {f}: {call}");
        }
    }
    // Etter en endring som fjerner punktene og en som gir dem tilbake.
    let mut s = Session::new();
    put(&mut s, "k: x^2 + y^2 = 4");
    put(&mut s, "f(x) := x");
    put(&mut s, "Skjæring(k, f)");
    let before = shown(&s, 3);
    put_at(&mut s, 2, "f(x) := x + 9");
    assert!(shown(&s, 3).iter().all(|l| !l.contains("sqrt")), "{:?}", shown(&s, 3));
    put_at(&mut s, 2, "f(x) := x");
    assert_eq!(shown(&s, 3), before);
}
