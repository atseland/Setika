//! En endring regner bare ut radene den kan ha betydd noe for ([`crate::cas::rows::Memo`]), og en ny
//! rad nederst tolker ikke radene over en gang til. Debug-bygg sammenligner gjenbruken med en full
//! utregning; her sjekkes også hvor mange rader som regnes ut, og at svarene stemmer.

use super::cas_differential::compare;
use super::*;

fn session(texts: &[&str]) -> Session {
    let mut s = Session::new();
    for text in texts {
        add(&mut s, text);
    }
    s.cas_rows();
    s
}

fn count(s: &Session) -> usize {
    document::rows(&s.surface.construction).len()
}

fn write(s: &mut Session, row: usize, text: &str) {
    match s.cas_eval(row, text, CasMode::Exact) {
        CasResult::Ok { .. } => {}
        CasResult::Error { error, .. } => panic!("{text}: {error:?}"),
    }
}

fn add(s: &mut Session, text: &str) {
    let row = count(s) + 1;
    write(s, row, text);
}

/// Svarene eller feilkodene, etter at de er sammenlignet med en full utregning.
fn answers(s: &Session) -> Vec<String> {
    compare(s, &["cas_incremental".to_owned()]);
    let text = |r: &CasRowDto| match (&r.error, &r.output) {
        (Some(e), _) => e.code.clone(),
        (None, Some(o)) => o.text.clone(),
        (None, None) => String::new(),
    };
    s.cas_rows().iter().map(text).collect()
}

/// Radene som ble regnet ut i siste gjennomgang.
fn redone(s: &Session) -> usize {
    s.cas_rows();
    s.surface.row_memo.borrow().redone
}

const SETUP: &[&str] = &["a := 3", "b := a + 1", "f(x) := x^2 + b", "1 + 1", "f(2)", "$4 * 5"];

#[test]
fn a_new_row_at_the_bottom_only_computes_itself() {
    let mut s = session(SETUP);
    for (text, want) in
        [("2 + 3", "5"), ("g(x) := 2 x", "g(x) = 2*x"), ("g(a) + f(1)", "11"), ("$5 + $4", "10")]
    {
        add(&mut s, text);
        assert_eq!(redone(&s), 1, "{text}");
        assert_eq!(answers(&s).last().unwrap(), want, "{text}");
    }
}

/// En ny rad som lager et objekt med et navn radene over leser som fritt, gir dem noe nytt å lese.
#[test]
fn a_new_row_redoes_the_rows_that_read_its_name() {
    let mut s = session(&["x*Q + 1", "2 + 2"]);
    add(&mut s, "Q := (1, 2)");
    assert_eq!(redone(&s), 2);
    assert_eq!(answers(&s)[..2], ["Q*x + 1", "4"]);
}

/// `2x` til `3x` bytter ingen navn: raden og den som leser den, regnes ut én gang hver, uten at
/// gjennomgangen forkastes og alt regnes på nytt.
#[test]
fn a_new_coefficient_redoes_the_row_and_its_readers_once() {
    for (first, second, answer) in
        [("f(x) := 2x", "f(x) := 3x", "9"), ("f(x) := 2x + 1", "f(x) := 12x + 1", "37")]
    {
        let mut s = session(&[first, "f(3)", "1 + 1", "2 + 2"]);
        write(&mut s, 1, second);
        assert_eq!(redone(&s), 2, "{second}");
        let answers = answers(&s);
        assert_eq!(answers[2..], ["2", "4"], "{second}");
        assert_eq!(answers[1], answer, "{second}");
    }
}

#[test]
fn an_edit_in_the_middle_redoes_the_rows_that_depend_on_it() {
    let mut s = session(SETUP);
    write(&mut s, 1, "a := 5");
    // `a`, `b`, `f` og `f(2)`; `1 + 1` og `$4 * 5` leser ingenting som er endret.
    assert_eq!(redone(&s), 4);
    assert_eq!(answers(&s), ["a = 5", "b = 6", "f(x) = x^2 + 6", "2", "10", "10"]);
    write(&mut s, 4, "1 + 7");
    assert_eq!(redone(&s), 2);
    assert_eq!(answers(&s)[3..], ["8", "10", "40"]);
}

#[test]
fn deleting_and_moving_a_row_gives_the_same_answers_as_a_full_evaluation() {
    let mut s = session(SETUP);
    assert!(s.cas_delete(1));
    assert_eq!(answers(&s)[..3], ["b = a + 1", "f(x) = x^2 + a + 1", "2"]);
    add(&mut s, "z = 5");
    add(&mut s, "7 + 1");
    let before = count(&s);
    s.cas_move_to_space(before - 1).expect("flytt til 3D");
    // Flyttingen velger 3D.
    s.set_surface(SurfaceKind::Plane);
    assert_eq!(count(&s), before - 1);
    assert_eq!(answers(&s).last().unwrap(), "8");
    add(&mut s, "9 + 1");
    assert_eq!(redone(&s), 1);
    assert_eq!(answers(&s).last().unwrap(), "10");
}

#[test]
fn undo_and_redo_give_the_answers_of_each_state() {
    let mut s = session(SETUP);
    let first = answers(&s);
    add(&mut s, "f(1)");
    let second = answers(&s);
    write(&mut s, 1, "a := 7");
    let third = answers(&s);
    s.undo();
    assert_eq!(answers(&s), second);
    s.undo();
    assert_eq!(answers(&s), first);
    s.redo();
    assert_eq!(answers(&s), second);
    add(&mut s, "f(3)");
    assert_eq!(answers(&s).last().unwrap(), "13");
    s.undo();
    s.redo();
    assert_eq!(answers(&s).last().unwrap(), "13");
    assert_ne!(third, second);
}

#[test]
fn an_opened_file_reuses_its_rows_for_the_first_new_row() {
    let s = session(SETUP);
    let document = s.to_document().expect("dokument");
    let mut opened = Session::new();
    opened.load_document(&document).expect("lasting");
    let before = answers(&opened);
    add(&mut opened, "f(3)");
    assert_eq!(redone(&opened), 1);
    assert_eq!(answers(&opened)[..before.len()], before);
    assert_eq!(answers(&opened).last().unwrap(), "13");
}

#[test]
fn rows_with_their_own_sliders_and_points_on_curves_follow_new_rows() {
    let mut s = session(&["h(x) := c x^2"]);
    assert!(matches!(s.cas_show_with(1, true, Sliders::Create), CasResult::Ok { .. }));
    add(&mut s, "r(t) := (t, t^2)");
    add(&mut s, "Punkt(r)");
    add(&mut s, "h(2)");
    // Et tall under raden viser glidertallet (#142).
    assert_eq!(answers(&s).last().unwrap(), "4");
    add(&mut s, "Punkt(r(a))");
    add(&mut s, "1 + 1");
    // Viste rader med egne glidere regnes alltid ut på nytt (`Trace::tried`); de andre ikke.
    assert!(redone(&s) < count(&s));
    let found = answers(&s);
    assert_eq!(found[3], "4");
    assert_eq!(found.last().unwrap(), "2");
}

/// Å skrive om en rad midt i redefinerer bare objektene til raden og radene som leser det den
/// gir; de andre objektene er alt definert slik radene sier (E10). Før gikk hver rad under gjennom
/// hele konstruksjonen, og omskriving midt i en stor fil tok sekunder.
#[test]
fn a_rewrite_in_the_middle_redefines_only_the_rows_that_read_it() {
    let mut texts = vec!["a := 3".to_owned()];
    for k in 0..30 {
        texts.push(format!("P_{k} = ({k}, 1)"));
        texts.push(format!("n_{k} = {k} + 0.5"));
    }
    texts.push("B = (a, 2)".to_owned());
    texts.push("C = (1, 2)".to_owned());
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    let mut s = session(&texts);
    let at = |s: &Session, start: &str| {
        document::rows(&s.surface.construction).iter().position(|r| r.input.starts_with(start))
    };
    let n = at(&s, "P_10").expect("rad") + 1;
    crate::cas::rows::REDEFINED.set(0);
    write(&mut s, n, "P_10 = (7, 3)");
    assert_eq!(crate::cas::rows::REDEFINED.get(), 1, "bare raden selv");
    assert_eq!(answers(&s)[n - 1], "P_10 = (7, 3)");
    // `B` leser det lokale navnet `a`: objektet følger den nye verdien.
    crate::cas::rows::REDEFINED.set(0);
    write(&mut s, 1, "a := 5");
    assert_eq!(crate::cas::rows::REDEFINED.get(), 1, "bare B");
    let b = s.construction().find("B").expect("B");
    let value = s.construction().get(b).map(|o| format!("{:?}", o.value));
    assert!(value.as_deref().is_some_and(|v| v.contains("5.0")), "{value:?}");
}

/// `w := Sum(…)` retter gjetningen om at `w` holder et uttrykk (`w(2)` er ingen funksjon og gir
/// feilen, G4). En ny rad som ikke skriver `w(`, leses likt uansett og bruker det huskede om
/// radene over (E10); `w(2)` leses med alle radene på nytt.
#[test]
fn a_corrected_guess_keeps_what_is_known_about_the_rows_above() {
    use crate::cas::rows::above::FULL_READS;
    let mut s = session(&["a := 3", "w := Sum(j; j, 1, 10)", "b := a + 1"]);
    FULL_READS.set(0);
    add(&mut s, "w + 1");
    assert_eq!(FULL_READS.get(), 0);
    add(&mut s, "w(2)");
    assert!(FULL_READS.get() > 0);
    assert_eq!(answers(&s)[3..], ["56", "parse.notAFunction"]);
}

/// `A := Nullpunkt(…)` retter også gjetningen, og en rad under har lest `A(x)` med alle radene. En
/// senere rad leser da raden over på samme måte, også når bare den er ny (#276).
#[test]
fn a_row_below_a_corrected_guess_is_read_as_before() {
    for first in ["A := Nullpunkt(x^2 + 1)", "A := Sum(k; k, 1, 3)"] {
        let mut s = session(&[first, "g(x) := A(x) + 1"]);
        add(&mut s, "g(2)");
        add(&mut s, "2 + 2");
        let before = answers(&s);
        assert_eq!(before[3], "4");
        for text in ["A := (1, 2)", "A := 3", "A(x) := x^2", "0"] {
            write(&mut s, 1, text);
            let edited = answers(&s);
            s.undo();
            assert_eq!(answers(&s), before, "{text}, angret");
            s.redo();
            assert_eq!(answers(&s), edited, "{text}, gjort om");
            s.undo();
        }
        s.cas_delete(1);
        assert_eq!(answers(&s)[2], "4");
    }
}

/// Å slette en rad midt i, og å angre det, regner bare ut radene som leste det raden ga, og
/// radene som viser til et radnummer (E10). Resten spilles av på de nye plassene.
#[test]
fn deleting_a_row_in_the_middle_redoes_only_its_readers() {
    let mut s = session(&[
        "a := 3",
        "b := a + 1",
        "c := 7",
        "d := b + c",
        "1 + 1",
        "k := 2",
        "g(x) := x + k",
        "g(1)",
        "$5 * 2",
    ]);
    let before = answers(&s);
    s.cas_delete(3);
    // `d := b + c` leser `c`, og `$5` er nå `$4` (raden er skrevet om eller viser til et nummer).
    // `d := b + c` leser `c`, og `$5 * 2` er skrevet om til `$4 * 2`.
    assert_eq!(redone(&s), 2);
    assert_eq!(answers(&s)[2..4], ["d = c + 4", "2"]);
    // Raden som kommer tilbake, og den som leser den.
    s.undo();
    assert_eq!(redone(&s), 3);
    assert_eq!(answers(&s), before);
}

/// En ny rad som leser et tall radene over definerer uten objekt (`k := 4`), tar ett steg fra
/// gjennomgangen den forrige raden lot etter seg, i stedet for å gå gjennom alle radene (E10).
#[test]
fn a_second_row_reading_a_number_above_walks_no_rows() {
    use crate::cas::rows::source::FULL_WALKS;
    let mut s = session(&["a := 3", "k := 4", "1 + 1"]);
    add(&mut s, "p(x) := k x^2");
    FULL_WALKS.set(0);
    add(&mut s, "q(x) := k x^2 + a");
    assert_eq!(FULL_WALKS.get(), 0);
    assert_eq!(answers(&s)[3..], ["p(x) = 4*x^2", "q(x) = 4*x^2 + 3"]);
}

/// Grensene til gliderne leser radene én gang, ikke én gang per rad: før gikk de i annen potens
/// med antallet rader (ytelse.md, post 4). Punktraden leses slik CAS-raden leses, så en skjult
/// kurverad fortsatt er en funksjon (D357, P25), og da trengs radene over, men bare én
/// gjennomgang. Tolkningen rad for rad (`locals_before`) brukes ikke.
#[test]
fn curve_points_and_row_sliders_walk_the_rows_once() {
    use crate::cas::rows::locals::ROWS_READ;
    use crate::cas::rows::source::ABOVE_WALKS;
    use crate::cas::rows::{drop_unused_sliders, slider_ranges, use_values_text};
    let mut s = session(&["a := 3", "r(t) := (t, t^2)", "Punkt(r)", "h(x) := k x^2"]);
    assert!(matches!(s.cas_show_with(4, true, Sliders::Create), CasResult::Ok { .. }));
    let mut rows = document::rows(&s.surface.construction);
    let c = &mut s.surface.construction;
    ROWS_READ.set(0);
    ABOVE_WALKS.set(0);
    // Rad 3 og 4 har glidere: én gjennomgang for begge.
    assert_eq!(slider_ranges(&rows, c).len(), 1);
    assert_eq!(ABOVE_WALKS.get(), 1);
    assert!(use_values_text(c, &rows, 4).is_ok());
    drop_unused_sliders(c, &mut rows, 3).unwrap();
    drop_unused_sliders(c, &mut rows, 4).unwrap();
    // «Bruk verdiene» og hver omskrevet rad: én gjennomgang hver.
    assert_eq!(ABOVE_WALKS.get(), 4);
    assert_eq!(ROWS_READ.get(), 0);
}

/// Tangentene til punktene på en kurve leser punktraden med gjennomgangen som pågår, ikke med en
/// ny: før startet hver `Tangentvektor(r, A)` en gjennomgang av radene over, som igjen startet en
/// for hver tangent over seg, så gjennomgangene ble dobbelt så mange for hvert par (S4 F1).
#[test]
fn tangent_vectors_between_curve_points_walk_the_rows_once() {
    use crate::cas::rows::slider_ranges;
    use crate::cas::rows::source::ABOVE_WALKS;
    let mut texts = vec!["r(t) := [t, t^2]".to_owned()];
    for i in 1..=6 {
        texts.push(format!("A_{i} := Punkt(r)"));
        texts.push(format!("v_{i} := Tangentvektor(r, A_{i})"));
    }
    texts.push("B := Punkt(r)".to_owned());
    let mut s = session(&texts.iter().map(String::as_str).collect::<Vec<_>>());
    let rows = document::rows(&s.surface.construction);
    let c = &mut s.surface.construction;
    ABOVE_WALKS.set(0);
    assert_eq!(slider_ranges(&rows, c).len(), 7);
    assert_eq!(ABOVE_WALKS.get(), 1);
}

/// `$n` slår opp svaret på rad `n`. Før kopierte hver rad alle svarene over seg for å sette det
/// inn (ytelse.md, post 1).
#[test]
fn a_reference_looks_up_only_the_row_it_names() {
    use crate::cas::rows::compute::ANSWERS_READ;
    let texts: Vec<String> = (1..=30).map(|i| format!("{i} + 1")).collect();
    let mut s = session(&texts.iter().map(String::as_str).collect::<Vec<_>>());
    ANSWERS_READ.set(0);
    add(&mut s, "$3 * 2");
    s.cas_rows();
    // Én gang: svaret som finnes, er det som settes inn.
    assert_eq!(ANSWERS_READ.get(), 1);
    assert_eq!(answers(&s).last().unwrap(), "8");
}

/// Prøven på om en rad som ikke vises, mangler navn, holder ikke regnearket i takt. Før tolket
/// den alle formlene i regnearket for hver ny rad (ytelse.md, post 5).
// Telleren i setika-geo finnes bare i debug.
#[cfg(debug_assertions)]
#[test]
fn trying_out_a_row_does_not_settle_the_sheet() {
    use crate::cas::rows::undefined_in;
    use setika_geo::spreadsheet::CellRef;
    let mut s = session(&["a := 2", "g(x) := a x"]);
    assert!(matches!(s.cas_show_with(2, false, Sliders::Reject), CasResult::Ok { .. }));
    s.surface
        .construction
        .edit_sheet(|sheet, env| {
            sheet.set("A1".parse::<CellRef>().unwrap(), "=a*10", env);
            Ok(())
        })
        .unwrap();
    let rows = document::rows(&s.surface.construction);
    let mut copy = s.surface.construction.clone();
    assert!(rows[1].object(&copy).is_none());
    let before = setika_geo::sheet_settled();
    assert!(undefined_in(&mut copy, &rows, 2, None).is_empty());
    assert_eq!(setika_geo::sheet_settled(), before);
}

/// Å flytte en rad til rommet regner ikke ut alle radene i 2D på nytt: tilbudet er det de huskede
/// radene viste, og 2D mister raden slik en sletting gjør (E10).
#[test]
fn moving_a_row_to_space_does_not_redo_all_rows() {
    use crate::cas::rows::compute::FULL_ROWS;
    let mut s = session(&["a := 3", "b := a + 1", "z = 5", "c := 7", "1 + 1"]);
    assert_eq!(answers(&s)[4], "2");
    FULL_ROWS.set(0);
    s.cas_move_to_space(3).expect("flytt til rommet");
    s.set_surface(SurfaceKind::Plane);
    s.cas_rows();
    // Bare raden i 3D, to ganger: prøven på om den passer der, og den første utregningen der.
    assert_eq!(FULL_ROWS.get(), 2);
    assert_eq!(answers(&s), ["a = 3", "b = 4", "c = 7", "2"]);
}

/// En rad uten objekt (`w := Sum(…)`) bryter ikke kjeden: raden etter den fører gjennomgangen av
/// radene over videre i stedet for å gå gjennom alle (E10).
#[test]
fn a_row_without_an_object_does_not_break_the_walk_for_the_next() {
    use crate::cas::rows::source::FULL_WALKS;
    let mut s = session(&["a := 3", "M := (1, 2)", "1 + 1", "k := 4"]);
    add(&mut s, "h(x) := k x^2");
    add(&mut s, "w := Sum(j; j, 1, 10)");
    add(&mut s, "v := 2");
    FULL_WALKS.set(0);
    add(&mut s, "w + 1");
    add(&mut s, "g(x) := v x");
    assert_eq!(FULL_WALKS.get(), 0);
    assert_eq!(answers(&s)[7..], ["56", "g(x) = 2*x"]);
}

/// Et navn som kommer til eller forsvinner, kan endre hvordan et sammensatt ord deles opp: uten
/// `ax` er `axy` det samme som `a*x*y`, med er det en feil (`ax*y`?). Foran en parentes
/// (`ag(2)`) gjelder ordet bare med `ag` definert. Navnet kommer eller går med en omskriving, en
/// sletting, angre og gjør om (Astra Y1). `answers` sammenligner med en full utregning, og
/// debug-bygg sammenligner hver gjenbrukte gjennomgang.
#[test]
fn a_name_that_comes_or_goes_splits_the_words_that_contain_it_again() {
    for (rows, rewritten) in
        [(&["ay := 5", "axy"][..], "ax := 5"), (&["ag(x) := 3x", "ag(2)"][..], "k := 1")]
    {
        let mut s = Session::new();
        for (i, text) in rows.iter().enumerate() {
            let written = s.cas_eval(i + 1, text, CasMode::Exact);
            assert!(matches!(written, CasResult::Ok { .. }), "{text}");
        }
        let first = answers(&s);
        assert!(matches!(s.cas_eval(1, rewritten, CasMode::Exact), CasResult::Ok { .. }));
        let second = answers(&s);
        assert_ne!(first.last(), second.last(), "{rewritten}");
        assert!(s.cas_delete(1));
        let deleted = answers(&s);
        assert!(s.undo());
        assert_eq!(answers(&s), second, "{rewritten}");
        assert!(s.redo());
        assert_eq!(answers(&s), deleted, "{rewritten}");
        assert!(s.undo());
        assert!(s.undo());
        assert_eq!(answers(&s), first, "{rewritten}");
    }
}

/// Et navn med indeks kan skrives med og uten klammer (`ax_{1}` er `ax_1`); når definisjonen
/// slettes og kommer tilbake med angre, regnes raden som leser det ut på nytt (kontrollen etter Y1).
#[test]
fn a_name_with_an_index_in_braces_is_found_again_after_undo() {
    let mut s = session(&["ax_1 := 5", "ax_{1} + 1"]);
    let first = answers(&s);
    assert_eq!(first.last().map(String::as_str), Some("6"));
    assert!(s.cas_delete(1));
    let deleted = answers(&s);
    assert_ne!(deleted.last(), first.last());
    assert!(s.undo());
    assert_eq!(answers(&s), first);
}

/// Svarene og regnearket etter en endring av dokumentet utenom radene: det huskede (`Above`,
/// `Memo`, gjenbruken, regnearkets tolking) er nullstilt eller gir det samme som en full
/// utregning. Regnearket sammenlignes med en ny økt som åpner det samme dokumentet (Astra Y3).
#[test]
fn settings_new_and_open_give_the_answers_of_a_full_evaluation() {
    use setika_doc::{AngleUnit, AnswerForm, Language, Rounding, RoundingMode};
    use setika_geo::spreadsheet::CellRef;
    let cells = ["A1", "A2", "A3"].map(|c| c.parse::<CellRef>().unwrap());
    let built = || {
        let mut s = session(&[
            "a := 1/3",
            "b := 2a + 0.5",
            "Løs(x^2 = 2)",
            "sin(30)",
            "1 < 2",
            "P := (a, 2)",
            "Vinkel((1, 0), (0, 0), (0, 1))",
            "z = 5",
        ]);
        s.surface
            .construction
            .edit_sheet(|sheet, env| {
                for (cell, text) in cells.iter().zip(["=SIN(30)", "=x(P)*3", "=A1+A2"]) {
                    sheet.set(*cell, text, env);
                }
                Ok(())
            })
            .unwrap();
        s
    };
    // Regnearket og svarene slik en ny økt med det samme dokumentet gir dem.
    let check = |s: &mut Session, what: &str| -> Vec<String> {
        let found = answers(s);
        let mut fresh = Session::new();
        fresh.set_language(s.language);
        fresh.load_document(&s.to_document().unwrap()).unwrap();
        assert_eq!(answers(&fresh), found, "{what}: radene i en ny økt");
        for cell in cells {
            assert_eq!(
                s.surface.construction.sheet().value(cell),
                fresh.surface.construction.sheet().value(cell),
                "{what}: {cell:?}"
            );
        }
        // En ny rad nederst etter endringen bygger på det som er husket etter den.
        add(s, "b + 1");
        answers(s);
        assert!(s.undo());
        assert_eq!(answers(s), found, "{what}: angre den nye raden");
        found
    };
    let mut s = built();
    let start = check(&mut s, "start");
    type Change = (&'static str, fn(&mut Session));
    let changes: [Change; 6] = [
        ("numerisk rad", |s| {
            let text = s.cas_rows()[2].input.clone();
            assert!(matches!(s.cas_eval(3, &text, CasMode::Numeric), CasResult::Ok { .. }));
        }),
        ("desimaltall", |s| {
            s.set_settings(DocSettings { answer_form: AnswerForm::Decimal, ..s.settings() });
        }),
        ("fem desimaler", |s| {
            let rounding = Rounding { mode: RoundingMode::Decimals, digits: 5 };
            s.set_settings(DocSettings { rounding, ..s.settings() });
        }),
        ("grader", |s| {
            s.set_settings(DocSettings { angle_unit: AngleUnit::Degrees, ..s.settings() });
        }),
        ("radianer", |s| {
            s.set_settings(DocSettings { angle_unit: AngleUnit::Radians, ..s.settings() });
        }),
        ("engelsk", |s| s.set_language(Language::En)),
    ];
    for (what, change) in changes {
        let before = s.cas_rows();
        change(&mut s);
        // Endringen har noe å si for radene, ellers prøver testen ingenting. Språket endrer ingen
        // av disse radene (meldingene er koder); der må alle radene være regnet ut på nytt.
        let all = redone(&s) == count(&s);
        assert!(s.cas_rows() != before || all, "{what}");
        check(&mut s, what);
    }
    // Ny og Åpne: ingenting fra dokumentet før gjelder.
    s.new_document();
    assert!(answers(&s).is_empty());
    add(&mut s, "a := 7");
    assert_eq!(answers(&s), ["a = 7"]);
    let document = built().to_document().unwrap();
    s.load_document(&document).unwrap();
    s.set_language(Language::Nb);
    assert_eq!(check(&mut s, "åpnet"), start);
}
