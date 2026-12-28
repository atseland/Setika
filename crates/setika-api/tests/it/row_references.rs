//! Brukerens testing 2026-12-17: `$n` viser det eleven ser i rad n (T5), punktene fra
//! `Toppunkt(f)` og liknende tegnes med en gang (T3), og `Høyreside`/`Venstreside` (T8).

use setika_api::{CasMode, CasResult, DrawItem, ResultSign, Session, SurfaceKind, Viewport};
use setika_doc::{Rounding, RoundingMode};

use crate::common::{answer, code, names, put, put_at, ten_digits, ten_digits_on};

/// Appens standard: tre desimaler.
fn three_decimals() -> Session {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.rounding = Rounding { mode: RoundingMode::Decimals, digits: 3 };
    s.set_settings(settings);
    s
}

fn numeric(s: &mut Session, text: &str) -> setika_api::CasRowDto {
    let n = s.cas_rows().len() + 1;
    match s.cas_eval(n, text, CasMode::Numeric) {
        CasResult::Ok { row } => *row,
        CasResult::Error { error, .. } => panic!("{text}: {error:?}"),
    }
}

#[test]
fn a_reference_to_a_command_row_shows_its_answer_not_the_command() {
    let mut s = ten_digits();
    put(&mut s, "f(x) := x^3 - x");
    let top = put(&mut s, "Toppunkt(f)");
    let objects = names(&s).len();
    let r = put(&mut s, "$2");
    // Raden viser punktene (D383); `$2` er løsningene motoren ga.
    assert_eq!(answer(&top), "A = (-sqrt(3)/3, 2*sqrt(3)/9)");
    assert_eq!(answer(&r), "{(-sqrt(3)/3, 2*sqrt(3)/9)}");
    // `$2` alene er et oppslag: ingen kopi av punktene i grafikken.
    assert!(!r.shown);
    assert_eq!(names(&s).len(), objects);
    // Med navn er det en ny liste, og svaret er punktene.
    let r = put(&mut s, "L := $2");
    assert_eq!(answer(&r), "L = {(-sqrt(3)/3, 2*sqrt(3)/9)}");
}

#[test]
fn a_reference_to_a_graph_does_not_draw_it_again() {
    let mut s = ten_digits();
    put(&mut s, "f(x) := x^2");
    let r = put(&mut s, "$1");
    assert_eq!(answer(&r), "x^2");
    assert!(!r.shown);
    assert_eq!(names(&s), ["f"]);
    // Et uttrykk uten navn tegnes ikke, og `$n` til det heller ikke (D344 K1).
    let mut s = ten_digits();
    put(&mut s, "x^2");
    assert!(!put(&mut s, "$1").shown);
    assert!(names(&s).is_empty());
    // I en ny definisjon er `$1` uttrykket.
    let r = put(&mut s, "g(x) := $1 + 1");
    assert_eq!(answer(&r), "g(x) = x^2 + 1");
}

#[test]
fn a_reference_to_a_decimal_row_shows_decimals_and_computes_exactly() {
    let mut s = three_decimals();
    let root = numeric(&mut s, "sqrt(2)");
    assert_eq!(root.result[0].value.text, "1.414");
    // Det eleven ser i rad 1, med samme tegn.
    let r = put(&mut s, "$1");
    assert_eq!(answer(&r), "1.414");
    assert_eq!(r.result[0].sign, ResultSign::Approx);
    // Bare visningen: radene regner med det eksakte svaret, ikke med 1.414 (1.414² = 1.999396).
    let r = put(&mut s, "$1^2");
    assert_eq!(answer(&r), "2");
    assert_eq!(r.result[0].sign, ResultSign::Equals);
    // Raden kan fortsatt byttes til eksakt form.
    assert!(s.cas_rows()[1].alternate);
    s.cas_flip(2);
    assert_eq!(answer(&s.cas_rows()[1]), "sqrt(2)");
    // Byttes rad 1 til eksakt modus, viser `$1` det eksakte svaret.
    put_at(&mut s, 1, "sqrt(2)");
    s.cas_flip(2);
    assert_eq!(answer(&s.cas_rows()[1]), "sqrt(2)");
}

#[test]
fn a_reference_to_an_approximate_solution_keeps_more_digits_than_shown() {
    let mut s = three_decimals();
    put(&mut s, "Løs(x^3 - 2x - 5 = 0)");
    let r = put(&mut s, "$1");
    assert_eq!(answer(&r), "x ≈ 2.095");
    assert_eq!(r.result[0].sign, ResultSign::Gives);
    // Med 2.095 ville restleddet vært 0.005; med sifrene raden har, er det langt under.
    let r = put(&mut s, "Bytt(x^3 - 2x - 5; $1)");
    let shown = answer(&r);
    // Svaret står med tierpotens (`-2.597*10^-11`) eller som et vanlig tall.
    let rest = match shown.split_once("*10^") {
        Some((m, e)) => m.parse::<f64>().unwrap() * 10f64.powi(e.parse().unwrap()),
        None => shown.parse::<f64>().unwrap(),
    };
    assert!(rest.abs() < 1e-6, "{shown}");
}

#[test]
fn points_on_a_graph_are_drawn_when_the_row_is_entered() {
    let mut s = ten_digits();
    put(&mut s, "f(x) := x^3 - x");
    for (text, shown) in [
        ("Toppunkt(f)", "A = (-sqrt(3)/3, 2*sqrt(3)/9)"),
        ("Bunnpunkt(f)", "B = (sqrt(3)/3, -2*sqrt(3)/9)"),
        ("Vendepunkt(f)", "C = (0, 0)"),
    ] {
        let r = put(&mut s, text);
        assert!(r.shown, "{text}");
        // Svaret er punktet, eksakt fra motoren (D383).
        assert_eq!(answer(&r), shown, "{text}");
        assert_eq!(r.result[0].sign, ResultSign::Gives, "{text}");
    }
    // Ingen punkter: ingenting å tegne.
    assert!(!put(&mut s, "Terrassepunkt(f)").shown);
    // Tall, uttrykk og løsninger tegnes ikke.
    for text in ["2 + 3", "a*b", "Løs(f(x) = 0)", "Deriver(x^3)"] {
        assert!(!put(&mut s, text).shown, "{text}");
    }
}

#[test]
fn a_drawn_point_follows_the_function_and_goes_with_the_row() {
    let mut s = ten_digits();
    put(&mut s, "f(x) := x^3 - x");
    put(&mut s, "Toppunkt(f)");
    let before = names(&s).len();
    assert_eq!(before, 2);
    put_at(&mut s, 1, "f(x) := x^3 - 3x");
    let r = s.cas_rows().swap_remove(1);
    assert!(r.shown);
    assert_eq!(answer(&r), "A = (-1, 2)");
    // Ingen toppunkt: listen er tom, og raden står.
    put_at(&mut s, 1, "f(x) := x^2");
    assert_eq!(answer(&s.cas_rows()[1]), "{}");
    assert!(s.cas_delete(2));
    assert_eq!(names(&s), ["f"]);
}

#[test]
fn points_on_a_graph_are_not_drawn_in_space() {
    let mut s = ten_digits_on(SurfaceKind::Space);
    put(&mut s, "f(x) := x^3 - x");
    let r = put(&mut s, "Toppunkt(f)");
    assert!(!r.shown);
    assert_eq!(answer(&r), "{(-sqrt(3)/3, 2*sqrt(3)/9)}");
}

#[test]
fn right_and_left_side_take_solution_number_n() {
    let mut s = ten_digits();
    put(&mut s, "Løs(x^2 = 4)");
    assert_eq!(answer(&put(&mut s, "Høyreside($1, 1)")), "-2");
    assert_eq!(answer(&put(&mut s, "Høyreside($1, 2)")), "2");
    assert_eq!(answer(&put(&mut s, "Venstreside($1, 2)")), "x");
    // Uten nummer: alle høyresidene.
    assert_eq!(answer(&put(&mut s, "Høyreside($1)")), "{-2, 2}");
    // Én likning trenger ikke nummer.
    assert_eq!(answer(&put(&mut s, "Høyreside(x + 1 = 3)")), "3");
    assert_eq!(answer(&put(&mut s, "Venstreside(x + 1 = 3)")), "x + 1");
    assert_eq!(answer(&put(&mut s, "RightSide(2x = 6, 1)")), "6");
    // En løsning av et likningssett gir sidene som en liste.
    put_at(&mut s, 9, "Løs({x + y = 3, x - y = 1})");
    assert_eq!(answer(&put(&mut s, "Høyreside($9, 1)")), "{2, 1}");
    // En periodisk løsning har k i høyresiden.
    put_at(&mut s, 11, "Løs(sin(x) = 0)");
    assert_eq!(answer(&put(&mut s, "Høyreside($11, 1)")), "π*k");
}

#[test]
fn right_side_refuses_numbers_outside_and_rows_without_equations() {
    let mut s = ten_digits();
    put(&mut s, "Løs(x^2 = 4)");
    for text in ["Høyreside($1, 3)", "Høyreside($1, 0)", "Høyreside($1, 1.5)"] {
        assert_eq!(code(&put(&mut s, text)), Some("cas.sideNumber"), "{text}");
    }
    assert_eq!(code(&put(&mut s, "Høyreside(x^2 + 1)")), Some("cas.sideNotEquation"));
    put_at(&mut s, 6, "Løs(x^2 = -1)");
    assert_eq!(code(&put(&mut s, "Høyreside($6, 1)")), Some("cas.sideNoSolutions"));
    assert_eq!(code(&put(&mut s, "Høyreside($6)")), Some("cas.sideNoSolutions"));
}

#[test]
fn right_side_of_an_approximate_solution_is_approximate_and_precise() {
    let mut s = three_decimals();
    put(&mut s, "Løs(x^3 - 2x - 5 = 0)");
    let r = put(&mut s, "Høyreside($1, 1)");
    assert_eq!(answer(&r), "2.095");
    assert_eq!(r.result[0].sign, ResultSign::Approx);
    // Høyresiden er tallet raden har, ikke 2.095.
    let r = put(&mut s, "Høyreside($1, 1)^3 - 2Høyreside($1, 1) - 5");
    assert_ne!(answer(&r), "0.005");
}

/// En rad eller et objekt slik eleven ser det: navn eller tekst, svar eller feilkode, og om det vises.
type Seen<N> = Vec<(N, String, bool)>;

/// Radene slik eleven ser dem (tekst, svar eller feilkode, og om raden vises) og objektene.
fn seen(s: &Session) -> (Seen<String>, Seen<Option<String>>) {
    let rows = s
        .cas_rows()
        .iter()
        .map(|r| {
            let shown = r.output.as_ref().map(|o| o.text.clone());
            let error = r.error.as_ref().map(|e| e.code.clone());
            (r.input.clone(), shown.or(error).unwrap_or_default(), r.shown)
        })
        .collect();
    let objects = s.objects().into_iter().map(|o| (o.name, o.text, o.visible)).collect();
    (rows, objects)
}

/// #148: slettes raden en definisjon viser til (`$1`) eller bruker et navn fra (`a`), gir
/// definisjonen ikke lenger objektet sitt. Grafen går, og radene som bygger på den, gir feil, som
/// for en rad under en omskrevet rad (D366). Angre gir alt tilbake.
#[test]
fn deleting_the_row_a_definition_uses_drops_its_graph_like_a_new_document() {
    for (first, rest) in [
        ("-2", ["g(x) := x + $1", "g(1)", "Nullpunkt(g)"]),
        ("a := 3", ["f(x) := a*x", "f(1)", "Nullpunkt(f)"]),
    ] {
        let mut s = Session::new();
        put_at(&mut s, 1, first);
        for (i, text) in rest.iter().enumerate() {
            put_at(&mut s, i + 2, text);
        }
        assert!(s.cas_rows()[1].shown, "{first}");
        let before = seen(&s);
        assert!(s.cas_delete(1), "{first}");
        assert!(s.objects().is_empty(), "{first}: {:?}", s.objects());
        assert!(s.cas_rows().iter().all(|r| !r.shown && r.object.is_none()), "{first}");
        if first == "-2" {
            // Rad 1 er slettet: raden gir feil (#163), og det som bygger på g, også.
            let rows = s.cas_rows();
            let codes: Vec<Option<&str>> = rows.iter().map(code).collect();
            assert_eq!(
                codes,
                [Some("cas.rowDeleted"), Some("parse.notAFunction"), Some("unknownName")]
            );
        } else {
            // Uten `a` står radene som i et nytt dokument.
            let mut fresh = Session::new();
            for (i, text) in rest.iter().enumerate() {
                put_at(&mut fresh, i + 1, text);
            }
            assert_eq!(seen(&s), seen(&fresh), "{first}");
        }
        assert!(s.undo(), "{first}");
        assert_eq!(seen(&s), before, "{first}: angre");
    }
}

/// D384 (#127): slettes et tall, står radene som bruker det, akkurat som i et dokument uten tallet,
/// enten tallet er vist som glider eller ikke. Lages tallet igjen, kommer objektene tilbake, og
/// angre og lagring gir det samme.
#[test]
fn deleting_a_number_leaves_the_rows_that_use_it_like_a_new_document() {
    let below: [&[&str]; 10] = [
        &["f(x) := a*x^2", "f(3)", "g(x) := f(x) + 1", "Nullpunkt(g)"],
        &["y = a*x"],
        &["A = (a, 2)", "B = (0, 0)", "Linje(A, B)", "Avstand(A, B)"],
        &["Sirkel((0, 0), a)"],
        &["b := a + 1", "h(x) := b*x"],
        &["f(x) := a*x^2", "P := PunktPå(f, a)", "Tangent(a, f)"],
        &["A = (a, 0)", "B = (4, 0)", "C = (0, 3)", "Mangekant(A, B, C)"],
        &["f(x) := a*x^2", "T = Ekstremalpunkt(f)", "T"],
        &["Mangekant((a, 0), (4, 0), (0, 3))"],
        &["f(x) := x^2 - a", "N = Nullpunkt(f)", "Skjæring(f, y = a)"],
    ];
    let with = |first: Option<&str>, rest: &[&str]| {
        let mut s = Session::new();
        for (i, text) in first.iter().chain(rest).enumerate() {
            put_at(&mut s, i + 1, text);
        }
        s
    };
    for rest in below {
        for slider in [false, true] {
            let case = format!("{rest:?}, glider: {slider}");
            let mut s = Session::new();
            put_at(&mut s, 1, "a := 2");
            if slider {
                assert!(matches!(s.cas_show(1, true), CasResult::Ok { .. }));
            }
            for (i, text) in rest.iter().enumerate() {
                put_at(&mut s, i + 2, text);
            }
            let before = seen(&s);
            let report = s.cas_delete_reporting(1).expect("raden slettes");
            assert_eq!(report.name, if slider { "a" } else { "a := 2" }, "{case}");
            assert!(report.dependents.is_empty(), "{case}: {report:?}");
            assert_eq!(seen(&s), seen(&with(None, rest)), "{case}");
            let mut opened = Session::new();
            opened.load_document(&s.to_document().unwrap()).unwrap();
            assert_eq!(seen(&opened), seen(&s), "{case}: lagret og åpnet");
            // Slettes en rad til etterpå, og angres begge, er alt tilbake.
            assert!(s.cas_delete(1), "{case}");
            assert!(s.undo() && s.undo(), "{case}");
            assert_eq!(seen(&s), before, "{case}: angre");
            assert!(s.redo(), "{case}");
            assert_eq!(seen(&s), seen(&with(None, rest)), "{case}: gjør om");
        }
    }
}

/// D384 (#127): etter at glideren er slettet, tegnes grafen igjen når eleven lager tallet på nytt
/// over raden, og bare det raden selv sier. En graf eleven har skjult, står skjult (E131). Et
/// punkt som slettes, tar fortsatt radene med seg (C5).
#[test]
fn a_graph_comes_back_when_the_deleted_number_is_made_again() {
    for hide in [false, true] {
        let mut s = Session::new();
        put_at(&mut s, 1, "1 + 1");
        put_at(&mut s, 2, "a := 2");
        assert!(matches!(s.cas_show(2, true), CasResult::Ok { .. }));
        put_at(&mut s, 3, "f(x) := a*x^2");
        if hide {
            assert!(matches!(s.cas_show(3, false), CasResult::Ok { .. }));
        }
        assert!(s.cas_delete(2));
        assert_eq!(answer(&s.cas_rows()[1]), "f(x) = a*x^2");
        assert!(s.construction().find("f").is_none());
        put_at(&mut s, 1, "a := 0");
        assert_eq!(s.cas_rows()[1].shown, !hide, "skjult av eleven: {hide}");
        assert_eq!(s.construction().find("f").is_some(), !hide);
        assert!(s.undo());
        assert!(!s.cas_rows()[1].shown);
    }
    let mut s = Session::new();
    for (i, text) in ["A = (1, 2)", "B = (0, 0)", "Linje(A, B)"].iter().enumerate() {
        put_at(&mut s, i + 1, text);
    }
    let report = s.cas_delete_reporting(1).expect("raden slettes");
    assert_eq!(report.dependents.len(), 1, "{report:?}");
    assert_eq!(s.cas_rows().len(), 1);
}

/// #147: objektlista og Egenskaper viser en definisjon med `$n` slik raden gjør (D369): `x + $1`
/// med `-2` på rad 1 er `x - 2` begge steder, og verdien er den samme. Det eleven skriver selv
/// (`x + (-2)`), står. Skrives rad 1 om, følger begge med.
#[test]
fn the_object_list_shows_a_negative_row_reference_like_the_row() {
    let object = |s: &Session, name: &str| {
        s.objects().into_iter().find(|o| o.name.as_deref() == Some(name)).expect(name).text
    };
    // Punktene på grafen til objektet på rad `row`.
    let graph = |s: &Session, row: usize| {
        let object = s.cas_rows()[row - 1].object.expect("objektet");
        let vp = Viewport {
            xmin: -5.0,
            xmax: 5.0,
            ymin: -50.0,
            ymax: 50.0,
            width_px: 400.0,
            height_px: 400.0,
        };
        s.draw_list("graphics", &vp)
            .items
            .into_iter()
            .find_map(|i| match i {
                DrawItem::Polyline { points, object: Some(o), .. } if o == object => Some(points),
                _ => None,
            })
            .expect("grafen er tegnet")
    };
    for (definition, typed, shown, at_zero) in [
        ("g(x) := x + $1", "g(x) := x + (-2)", "g(x) = x - 2", "-2"),
        ("g(x) := x - $1", "g(x) := x - (-2)", "g(x) = x + 2", "2"),
        ("g(x) := $1^2 + x", "g(x) := (-2)^2 + x", "g(x) = (-2)^2 + x", "4"),
        ("g(x) := 3*$1*x", "g(x) := 3*(-2)*x", "g(x) = -3*2*x", "0"),
    ] {
        let mut s = Session::new();
        put_at(&mut s, 1, "-2");
        assert_eq!(answer(&put_at(&mut s, 2, definition)), shown, "{definition}");
        // Grafen er den samme som for tallet skrevet inn selv.
        let mut written = Session::new();
        put_at(&mut written, 1, typed);
        assert_eq!(graph(&s, 2), graph(&written, 1), "{definition}");
        assert_eq!(object(&s, "g"), shown, "{definition}");
        let id = s.cas_rows()[1].object.expect("g");
        assert_eq!(s.object_props(&[id])[0].definition, shown, "{definition}: Egenskaper");
        assert_eq!(answer(&put_at(&mut s, 3, "g(0)")), at_zero, "{definition}");
        // Lagret og åpnet igjen: det samme.
        let mut loaded = Session::new();
        loaded.load_document(&s.to_document().unwrap()).unwrap();
        assert_eq!(object(&loaded, "g"), shown, "{definition} lastet");
        assert_eq!(answer(&loaded.cas_rows()[2]), at_zero, "{definition} lastet");
    }
    // Rad 1 skrevet om: objektet følger raden.
    let mut s = Session::new();
    put_at(&mut s, 1, "-2");
    put_at(&mut s, 2, "g(x) := x + $1");
    put_at(&mut s, 1, "3");
    assert_eq!(object(&s, "g"), "g(x) = x + 3");
    put_at(&mut s, 1, "-1/3");
    assert_eq!(object(&s, "g"), "g(x) = x - 1/3");
    assert_eq!(answer(&s.cas_rows()[1]), "g(x) = x - 1/3");
    // Skrevet av eleven: står.
    let mut s = Session::new();
    put_at(&mut s, 1, "g(x) := x + (-2)");
    assert_eq!(object(&s, "g"), "g(x) = x + -2");
}

/// Review S24 F2: sletting av en rad den ikke bruker, endrer ikke en rad som alt ventet på et navn
/// (`f(x) := a*x` uten a): objektet står skjult med stilen sin og vises igjen når raden er rettet.
#[test]
fn deleting_an_unrelated_row_keeps_a_row_waiting_for_a_name() {
    use setika_api::ObjectPatch;
    let mut s = Session::new();
    put_at(&mut s, 1, "7");
    put_at(&mut s, 2, "f(x) := x^2");
    let f = s.cas_rows()[1].object.expect("f");
    let patch = ObjectPatch { line_width: Some(6.0), ..ObjectPatch::default() };
    s.update_objects(&[f], &patch);
    let _ = s.cas_eval(2, "f(x) := a*x", CasMode::Exact);
    assert!(!s.cas_rows()[1].shown);
    assert!(s.cas_delete(1));
    let row = put_at(&mut s, 1, "f(x) := 2x");
    assert!(row.shown, "{row:?}");
    assert_eq!(row.object, Some(f), "samme objekt");
    let object = s.objects().into_iter().find(|o| o.id == f).expect("f");
    assert_eq!(object.line_width, 6.0);
}
