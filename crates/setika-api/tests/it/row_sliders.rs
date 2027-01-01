//! Gliderne eies av raden som lagde dem (G1, brukerens valg 2026-12-14).

use serde_json::{Value, json};
use setika_api::{
    CasMode, CasResult, CasRowDto, CellKind, DrawItem, Host, InputResult, ObjectPatch,
    PythonSeries, PythonSeriesDto, SeriesKind, Session, Viewport,
};
use setika_geo::{Sliders, TextPiece};

fn eval(s: &mut Session, row: usize, text: &str) -> CasRowDto {
    match s.cas_eval(row, text, CasMode::Exact) {
        CasResult::Ok { row } => *row,
        CasResult::Error { error, .. } => panic!("{text}: {error:?}"),
    }
}

fn make_sliders(s: &mut Session, row: usize) -> CasRowDto {
    match s.cas_show_with(row, true, Sliders::Create) {
        CasResult::Ok { row } => *row,
        CasResult::Error { error, .. } => panic!("{error:?}"),
    }
}

fn output(s: &Session, row: usize) -> String {
    s.cas_rows()[row - 1].output.clone().map(|o| o.text).unwrap_or_default()
}

fn slider_id(s: &Session, row: usize, name: &str) -> u64 {
    s.cas_rows()[row - 1].row_sliders.iter().find(|x| x.name == name).unwrap().id
}

/// Gliderne til raden, som `(navn, verdi)`.
fn values(s: &Session, row: usize) -> Vec<(String, f64)> {
    s.cas_rows()[row - 1].row_sliders.iter().map(|r| (r.name.clone(), r.slider.value)).collect()
}

fn set(s: &mut Session, row: usize, name: &str, value: f64) {
    assert!(s.set_slider(slider_id(s, row, name), value, None), "{name}");
}

/// Punktene på grafen til objektet raden viser, i et fast utsnitt.
fn graph(s: &Session, row: usize) -> Vec<[f64; 2]> {
    let object = s.cas_rows()[row - 1].object.expect("raden viser et objekt");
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
}

fn new_session_from(s: &Session) -> Session {
    let dir = std::env::temp_dir().join(format!("setika-row-sliders-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("rad.setika");
    setika_doc::save(&s.to_document().unwrap(), &path).unwrap();
    let mut loaded = crate::common::ten_digits();
    loaded.load_document(&setika_doc::load(&path).unwrap()).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    // Et åpnet dokument starter i planet; eleven velger rommet igjen.
    loaded.set_surface(s.selected_surface());
    loaded
}

#[test]
fn a_general_answer_stays_general_when_the_row_has_sliders() {
    let mut s = crate::common::ten_digits();
    let f = eval(&mut s, 1, "f(x) := a x e^(-k x)");
    assert_eq!(f.undefined_names, ["a", "k"]);
    let made = make_sliders(&mut s, 1);
    assert_eq!(made.row, 1);
    // Ingen gliderrader settes inn over raden.
    assert_eq!(s.cas_rows().len(), 1);
    assert!(s.cas_rows()[0].undefined_names.is_empty());
    eval(&mut s, 2, "Løs(f'(x) = 0; x)");
    let before = output(&s, 2);
    assert!(before.contains("1/k"), "{before}");
    for (name, value) in [("a", 3.0), ("k", 2.0)] {
        set(&mut s, 1, name, value);
    }
    assert_eq!(output(&s, 2), before);
    assert_eq!(output(&s, 1), "f(x) = a*x*e^(-k*x)", "{:?}", s.cas_rows()[0]);
}

#[test]
fn the_row_below_can_solve_for_the_names_of_the_row_above() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x^2 + b");
    make_sliders(&mut s, 1);
    // Gliderne står på 1 og 1 her; likningen skal likevel løses for a og b.
    eval(&mut s, 2, "Løs(f(1) = 3, f(2) = 9; a, b)");
    let solved = output(&s, 2);
    assert!(solved.contains("a = 2") && solved.contains("b = 1"), "{solved}");
    set(&mut s, 1, "a", 4.0);
    assert_eq!(output(&s, 2), solved);
}

#[test]
fn two_rows_own_their_own_a() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 1);
    make_sliders(&mut s, 2);
    set(&mut s, 1, "a", 2.0);
    set(&mut s, 2, "a", 5.0);
    assert_eq!(values(&s, 1), [("a".to_string(), 2.0)]);
    assert_eq!(values(&s, 2), [("a".to_string(), 5.0)]);
    assert_ne!(slider_id(&s, 1, "a"), slider_id(&s, 2, "a"));
    // Hver graf følger sin egen glider.
    assert!(graph(&s, 1).iter().all(|[x, y]| (y - 2.0 * x).abs() < 1e-6));
    assert!(graph(&s, 2).iter().all(|[x, y]| (y - 5.0 * x * x).abs() < 1e-6));
    set(&mut s, 1, "a", -1.0);
    assert!(graph(&s, 1).iter().all(|[x, y]| (y + x).abs() < 1e-6));
    assert_eq!(values(&s, 2), [("a".to_string(), 5.0)]);
    // Ingen av dem er et navn en annen rad kan skrive: `a` er fortsatt udefinert.
    let third = eval(&mut s, 3, "a + 1");
    assert_eq!(third.output.unwrap().text, "a + 1");
}

#[test]
fn the_button_is_only_offered_on_a_row_that_draws() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x e^(-k x)");
    eval(&mut s, 2, "f(1/k)");
    eval(&mut s, 3, "Løs(a x + k = 0; x)");
    eval(&mut s, 4, "a + k");
    assert_eq!(s.cas_rows()[0].undefined_names, ["a", "k"]);
    for row in 2..=4 {
        assert!(s.cas_rows()[row - 1].undefined_names.is_empty(), "{:?}", s.cas_rows()[row - 1]);
    }
    // Er navnet definert over, er det ikke udefinert, og det er ingen knapp.
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "a := 2");
    eval(&mut s, 2, "f(x) := a x");
    assert!(s.cas_rows()[1].undefined_names.is_empty());
}

#[test]
fn sliders_are_saved_and_reopened_with_their_owner() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x^2 + b");
    eval(&mut s, 2, "g(x) := a x");
    make_sliders(&mut s, 1);
    make_sliders(&mut s, 2);
    set(&mut s, 1, "a", 2.5);
    set(&mut s, 1, "b", -3.0);
    set(&mut s, 2, "a", 0.0);
    let mut loaded = new_session_from(&s);
    assert_eq!(values(&loaded, 1), [("a".to_string(), 2.5), ("b".to_string(), -3.0)]);
    assert_eq!(values(&loaded, 2), [("a".to_string(), 0.0)]);
    assert_eq!(loaded.cas_rows().len(), 2);
    // Ingen rader har blitt lagt til for gliderne ved lasting.
    assert!(loaded.cas_rows().iter().all(|r| r.row_sliders.len() <= 2));
    assert!(graph(&loaded, 1).iter().all(|[x, y]| (y - (2.5 * x * x - 3.0)).abs() < 1e-6));
    // Gliderne er fortsatt levende etter åpning: å dra dem flytter grafen.
    set(&mut loaded, 1, "b", 1.0);
    assert!(graph(&loaded, 1).iter().all(|[x, y]| (y - (2.5 * x * x + 1.0)).abs() < 1e-6));
    // Og de følger raden når den slettes.
    assert!(loaded.cas_delete(1));
    assert_eq!(
        loaded.construction().objects().count(),
        2,
        "{:?}",
        loaded.construction().objects().count()
    );
    assert_eq!(values(&loaded, 1), [("a".to_string(), 0.0)]);
}

#[test]
fn deleting_the_row_removes_its_sliders_and_undo_brings_them_back() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x^2 + b");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 3.0);
    assert_eq!(s.construction().objects().count(), 3);
    assert!(s.cas_delete(1));
    assert!(s.cas_rows().is_empty());
    assert_eq!(s.construction().objects().count(), 0);
    assert!(s.undo());
    assert_eq!(s.construction().objects().count(), 3);
    assert_eq!(values(&s, 1), [("a".to_string(), 3.0), ("b".to_string(), 1.0)]);
    assert!(graph(&s, 1).iter().all(|[x, y]| (y - (3.0 * x * x + 1.0)).abs() < 1e-6));
    assert!(s.redo());
    assert_eq!(s.construction().objects().count(), 0);
    // Å slette en annen rad rører ikke gliderne.
    assert!(s.undo());
    eval(&mut s, 2, "1 + 1");
    assert!(s.cas_delete(2));
    assert_eq!(s.construction().objects().count(), 3);
}

#[test]
fn rewriting_the_row_drops_sliders_it_no_longer_uses() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x^2 + b");
    make_sliders(&mut s, 1);
    assert_eq!(s.construction().objects().count(), 3);
    // `b` er borte fra raden: glideren går med, `a` blir.
    eval(&mut s, 1, "f(x) := a x^2");
    let names: Vec<String> = values(&s, 1).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["a"]);
    assert_eq!(s.construction().objects().count(), 2, "{:?}", s.construction().objects().count());
    // Skrives raden uten navn, forsvinner alle.
    eval(&mut s, 1, "f(x) := x^2");
    assert!(values(&s, 1).is_empty());
    assert_eq!(s.construction().objects().count(), 1);
    assert!(s.undo());
    assert_eq!(values(&s, 1).len(), 1);
}

#[test]
fn use_the_values_gives_a_text_with_a_decimal_point_and_a_free_name() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x e^(-k x)");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 3.0);
    set(&mut s, 1, "k", 2.5);
    let text = s.cas_use_values(1).unwrap();
    assert_eq!(text, "g(x) := Bytt(f(x); a = 3, k = 2.5)");
    // Teksten kjøres som den er, og gir en vanlig funksjon uten glidere.
    let row = eval(&mut s, 2, &text);
    assert!(row.error.is_none(), "{row:?}");
    assert!(row.undefined_names.is_empty(), "{row:?}");
    assert_eq!(output(&s, 2), "g(x) = 3*x*e^(-2.5*x)");
    assert!(s.cas_rows()[1].row_sliders.is_empty());
    // Grafen til g er den med verdiene satt inn: den følger ikke gliderne til f.
    let before = graph(&s, 2);
    assert!(
        before
            .iter()
            .all(|[x, y]| (y - 3.0 * x * (-2.5 * x).exp()).abs() <= 1e-3 * (1.0 + y.abs()))
    );
    set(&mut s, 1, "a", 1.0);
    set(&mut s, 1, "k", 0.5);
    assert_eq!(graph(&s, 2), before);
    assert_ne!(graph(&s, 1), before);
    set(&mut s, 1, "a", 3.0);
    set(&mut s, 1, "k", 2.5);
    let at3 = eval(&mut s, 3, "g(2)");
    let value = at3.output.unwrap().text;
    assert!(value.starts_with("0.04042"), "{value}"); // 6 e^(-5)
    // `g` er tatt, så neste gang er navnet `h`.
    assert!(s.cas_use_values(1).unwrap().starts_with("h(x) := "));
    // Verdien null skrives som 0, og et negativt tall som tall.
    set(&mut s, 1, "a", 0.0);
    set(&mut s, 1, "k", -1.5);
    assert!(s.cas_use_values(1).unwrap().ends_with("Bytt(f(x); a = 0, k = -1.5)"));
}

#[test]
fn use_the_values_needs_a_row_with_sliders() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := x^2");
    let CasResultErr(code) = CasResultErr::from(s.cas_use_values(1));
    assert_eq!(code, "cas.noRowSliders");
}

struct CasResultErr(String);

impl From<Result<String, setika_expr::Message>> for CasResultErr {
    fn from(result: Result<String, setika_expr::Message>) -> Self {
        Self(result.unwrap_err().code.into_owned())
    }
}

#[test]
fn a_stepped_slider_value_is_written_without_float_noise() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 0.1 + 0.2);
    assert_eq!(s.cas_use_values(1).unwrap(), "g(x) := Bytt(f(x); a = 0.3)");
}

#[test]
fn deleting_the_row_takes_the_rows_that_build_on_it_and_all_their_sliders() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := f(x) + 1");
    eval(&mut s, 3, "h(x) := b x");
    make_sliders(&mut s, 3);
    assert_eq!(s.construction().objects().count(), 5);
    assert!(s.cas_delete(1));
    // f og g går; h og glideren til h blir.
    let rows = s.cas_rows();
    assert_eq!(rows.iter().map(|r| r.input.as_str()).collect::<Vec<_>>(), ["h(x) := b x"]);
    assert_eq!(s.construction().objects().count(), 2, "{:?}", s.construction().objects().count());
    assert_eq!(values(&s, 1), [("b".to_string(), 1.0)]);
    assert!(s.undo());
    assert_eq!(s.construction().objects().count(), 5);
    assert_eq!(s.cas_rows().len(), 3);
}

#[test]
fn a_bad_rewrite_keeps_the_sliders_and_their_values() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x^2 + b");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 4.0);
    let refused = s.cas_eval(1, "f(x) := a x^", CasMode::Exact);
    assert!(matches!(refused, CasResult::Error { .. }), "{refused:?}");
    assert_eq!(values(&s, 1), [("a".to_string(), 4.0), ("b".to_string(), 1.0)]);
    // En ny glider for et nytt navn kommer til, de gamle står.
    let row = eval(&mut s, 1, "f(x) := a x^2 + b + c");
    assert_eq!(row.undefined_names, ["c"]);
    assert_eq!(values(&s, 1), [("a".to_string(), 4.0), ("b".to_string(), 1.0)]);
    make_sliders(&mut s, 1);
    assert_eq!(values(&s, 1).len(), 3);
    assert!(graph(&s, 1).iter().all(|[x, y]| (y - (4.0 * x * x + 2.0)).abs() < 1e-6));
}

#[test]
fn no_hidden_name_reaches_the_texts_of_the_rows() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x^2 + b");
    make_sliders(&mut s, 1);
    for (i, text) in
        ["g(x) := f(x) + 1", "f'(x)", "Tangent(1, f)", "P := (1, f(1))", "f(2)"].iter().enumerate()
    {
        eval(&mut s, i + 2, text);
    }
    let json = serde_json::to_string(&s.cas_rows()).unwrap();
    assert!(!json.contains("_r1") && !json.contains("_{r1}"), "{json}");
}

#[test]
fn the_hidden_names_never_reach_what_the_student_sees() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x^2 + b");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := f(x) + 1");
    eval(&mut s, 3, "Tangent(1, f)");
    // Objektene: navn, tekst og LaTeX, svar og feil.
    let objects = s.objects();
    assert_eq!(
        objects.iter().filter_map(|o| o.name.as_deref()).collect::<Vec<_>>(),
        ["f", "g", "l"]
    );
    let json = serde_json::to_string(&objects).unwrap();
    assert!(!json.contains("_r1") && !json.contains("_{r1}"), "{json}");
    let f = objects.iter().find(|o| o.name.as_deref() == Some("f")).unwrap();
    assert_eq!(f.text, "f(x) = a*x^2 + b");
    assert!(f.latex.contains('a') && !f.latex.contains("r1"), "{}", f.latex);
    // Gliderens eget objekt heter `a` og kan hentes på id.
    let id = s.cas_rows()[0].row_sliders[0].id;
    let slider = s.object(id).unwrap();
    assert_eq!((slider.name.as_deref(), slider.text.as_str()), (Some("a"), "a = 1"));
    // Skjermleseren leser `a`, ikke `a_r1`.
    let vp = Viewport {
        xmin: -5.0,
        xmax: 5.0,
        ymin: -5.0,
        ymax: 5.0,
        width_px: 400.0,
        height_px: 400.0,
    };
    let said =
        serde_json::to_string(&s.a11y_view("graphics", &vp, setika_api::Language::Nb)).unwrap();
    assert!(!said.contains("_r1") && said.contains("\"a\""), "{said}");
    // Forklaring-delappen lister glideren også, som `a`.
    let steps = serde_json::to_string(&s.protocol()).unwrap();
    assert!(!steps.contains("_r1") && !steps.contains("_{r1}"), "{steps}");
    // Eleven kan ikke skrive navnet.
    let error = match s.cas_eval(4, "a_r1 + 1", CasMode::Exact) {
        CasResult::Error { error, .. } => error,
        CasResult::Ok { row } => row.error.expect("ukjent navn"),
    };
    assert_eq!(error.code, "unknownName", "{error:?}");
    assert!(error.message.contains("a_r1"), "{error:?}");
}

/// #124 (eierens valg 2026-12-24): en definisjon under en «Lag glidere»-rad viser glidertallene,
/// som med en global glider (D15), og følger gliderne i svaret og i figuren. D14 står: `a + 1` på
/// en rad under har fortsatt `a`, og det raden gir videre, er symbolsk. `f(2)` viser tallet (#142).
#[test]
fn a_definition_below_a_row_with_sliders_shows_the_slider_values() {
    let below = ["g(x) := f(x) + 1", "d(x) := f'(x)", "h(x) := 2g(x)"];
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x^2 + k");
    make_sliders(&mut s, 1);
    for (i, text) in below.iter().enumerate() {
        assert!(eval(&mut s, i + 2, text).shown, "{text}");
    }
    eval(&mut s, 5, "a + 1");
    eval(&mut s, 6, "f(2)");
    // Det samme med globale glidere med de samme verdiene.
    let global = |a: f64, k: f64| {
        let mut g = crate::common::ten_digits();
        eval(&mut g, 1, &format!("a := {a}"));
        eval(&mut g, 2, &format!("k := {k}"));
        for (i, text) in ["f(x) := a x^2 + k"].iter().chain(&below).enumerate() {
            eval(&mut g, i + 3, text);
        }
        g.cas_rows()[3..6].iter().map(|r| r.output.clone().unwrap()).collect::<Vec<_>>()
    };
    let shown = |s: &Session| -> Vec<_> {
        s.cas_rows()[1..4].iter().map(|r| r.output.clone().unwrap()).collect()
    };
    // Under draingen (én gest), også gjennom 0 og negativt.
    let (a, k) = (slider_id(&s, 1, "a"), slider_id(&s, 1, "k"));
    s.set_slider(k, 2.0, Some(7));
    for v in [3.0, 0.0, -2.0, 1.5] {
        s.set_slider(a, v, Some(7));
        assert_eq!(shown(&s), global(v, 2.0), "a = {v}");
        // Figuren følger også: d er 2a·x.
        let points = graph(&s, 3);
        assert!(points.iter().all(|p| (p[1] - 2.0 * v * p[0]).abs() < 1e-9), "{points:?}");
    }
    assert_eq!(output(&s, 2), "g(x) = 1.5*x^2 + 3");
    // D14: en rad som skriver navnet selv, står med a; et tall som bygger på f, viser tallet (#142).
    assert_eq!(output(&s, 5), "a + 1");
    assert_eq!(output(&s, 6), "8");
    let d = s.objects().into_iter().find(|o| o.name.as_deref() == Some("d")).unwrap();
    assert_eq!(d.exact_value.as_ref().map(|v| v.text.as_str()), Some("3*x"));
    // Gliderraden skrives om uten glidere: definisjonene under står med det nye.
    eval(&mut s, 1, "f(x) := 2x^2");
    assert_eq!(output(&s, 2), "g(x) = 2*x^2 + 1");
}

/// #124: to rader eier hver sin `a`; en definisjon som bruker begge funksjonene, viser hver sin
/// verdi. En `a` raden skriver selv, er et fritt navn (D14), og `Bytt` står som før.
#[test]
fn two_rows_owning_a_slider_with_the_same_name_give_their_own_values_below() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 2);
    set(&mut s, 1, "a", 2.0);
    set(&mut s, 2, "a", 3.0);
    eval(&mut s, 3, "h(x) := f(x) + g(x)");
    eval(&mut s, 4, "m(x) := f(x) + a");
    eval(&mut s, 5, "p(x) := Bytt(f(x); a = 5)");
    assert_eq!(output(&s, 3), "h(x) = 3*x^2 + 2*x");
    assert_eq!(output(&s, 4), "m(x) = 2*x + a");
    assert_eq!(output(&s, 5), "p(x) = 5*x");
}

/// D1, #149: `Ekstremalpunkt(f)` under en f med radglidere tegner punktet med gliderverdiene, og
/// raden viser det samme punktet.
#[test]
fn an_extremum_below_f_is_drawn_and_shown_with_the_slider_values() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x^2 + b x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    let row = eval(&mut s, 2, "Ekstremalpunkt(f)");
    assert!(row.error.is_none(), "{row:?}");
    // b = 1: bunnen i x = -1/4.
    assert_eq!(output(&s, 2), "{Bunnpunkt = (-1/4, -1/8)}");
    let point = s.objects().into_iter().find(|o| o.name.as_deref() == Some("A")).expect("punktet");
    assert_eq!(
        point.decimal_value.as_ref().map(|v| v.text.as_str()),
        Some("(-0.25, -0.125)"),
        "{point:?}"
    );
    assert!(!s.objects().iter().any(|o| o.text.contains("_r")), "ingen skjult navn");
}

/// F6: en rad skrevet om til et annet navn mister den gamle glideren i samme angresteg.
#[test]
fn rewriting_to_another_name_and_making_sliders_again_drops_the_old_slider() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    assert_eq!(values(&s, 1).len(), 1);
    // Raden bruker ikke `a` lenger, så glideren går med omskrivingen.
    eval(&mut s, 1, "f(x) := b x");
    assert!(values(&s, 1).is_empty());
    make_sliders(&mut s, 1);
    let names: Vec<String> = values(&s, 1).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["b"]);
    assert_eq!(s.construction().objects().count(), 2);
    // Ett angresteg fjerner `b`, og ett til gir raden og glideren `a` tilbake.
    assert!(s.undo());
    assert!(values(&s, 1).is_empty());
    assert!(s.undo());
    let names: Vec<String> = values(&s, 1).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["a"]);
}

/// F2: `Bytt` på en funksjon som bygger på f via en annen funksjon, bytter også glideren til f.
#[test]
fn substitute_reaches_the_sliders_of_f_through_other_functions() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := f(x) + 1");
    let h = eval(&mut s, 3, "h(x) := Bytt(g(x); a = 3)");
    assert!(h.shown, "{h:?}");
    set(&mut s, 1, "a", 5.0);
    let points = graph(&s, 3);
    assert!(points.iter().all(|p| (p[1] - (3.0 * p[0] + 1.0)).abs() < 1e-6), "{points:?}");
}

/// F3: to rader eier hver sin `a`; `Bytt(f(x) + g(x); a = 3)` bytter begge.
#[test]
fn substitute_replaces_every_slider_with_that_name_the_graph_depends_on() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 2);
    let h = eval(&mut s, 3, "h(x) := Bytt(f(x) + g(x); a = 3)");
    assert!(h.shown, "{h:?}");
    set(&mut s, 1, "a", 5.0);
    set(&mut s, 2, "a", -4.0);
    let points = graph(&s, 3);
    assert!(
        points.iter().all(|p| (p[1] - (3.0 * p[0] + 3.0 * p[0] * p[0])).abs() < 1e-6),
        "{points:?}"
    );
}

/// E52: `Tangent(1, f)` under en f med radglidere svarer i samlet form, og linjen i figuren følger
/// gliderne.
#[test]
fn a_tangent_below_f_with_sliders_is_collected_and_drawn_with_the_slider_values() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x e^(-k x)");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    set(&mut s, 1, "k", 0.0);
    let row = eval(&mut s, 2, "Tangent(1, f)");
    assert_eq!(output(&s, 2), "l: y = a*e^-k*(1 - k)*x + a*k*e^-k");
    assert!(row.error.is_none(), "{row:?}");
    // Med a = 2 og k = 0 er f(x) = 2x, så tangenten er y = 2x.
    let objects = s.objects();
    let line =
        objects.iter().find(|o| o.name.as_deref() == Some("l")).expect("tangenten i figuren");
    assert_eq!(
        line.exact_value.as_ref().map(|v| v.text.as_str()),
        Some("y = 2*x"),
        "{}",
        line.text
    );
}

// V21: ingen annen inngang enn raden selv når en radglider på det skjulte navnet.

/// `f(x) := a x^2` i rad 1 med egen glider (`a_r1` bak kulissene).
fn with_slider() -> Session {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x^2");
    make_sliders(&mut s, 1);
    s
}

/// Det celle A1 viser med formelen `text`.
fn cell(s: &mut Session, text: &str) -> (CellKind, String) {
    s.sheet_set("A1", text).unwrap();
    let cell = s.sheet_view(0, 1, 0, 1).cells.remove(0);
    (cell.kind, cell.text)
}

#[test]
fn a_cell_reads_the_hidden_name_as_an_unknown_name() {
    let mut s = with_slider();
    // `#NAVN?` for alle; `=Sum(b_r1, 1)` gir derimot `#TALL`, siden geo regner `Sum` selv.
    for formula in ["=a_r1", "=a_r1+1", "=a_r1(2)", "=Sum(a_r1, 1)", "=sqrt(a_r1)", "=x(a_r1)"] {
        assert_eq!(cell(&mut s, formula), (CellKind::Error, "#NAVN?".into()), "{formula}");
    }
    // Funksjonen regnes fortsatt med radens glider, også fra en celle og etter lagring.
    assert_eq!(cell(&mut s, "=f(2)"), (CellKind::Number, "4".into()));
    set(&mut s, 1, "a", 3.0);
    assert_eq!(cell(&mut s, "=f(2)"), (CellKind::Number, "12".into()));
    s.sheet_set("B1", "=a_r1").unwrap();
    let mut loaded = new_session_from(&s);
    let texts: Vec<String> =
        loaded.sheet_view(0, 1, 0, 2).cells.into_iter().map(|c| c.text).collect();
    assert_eq!(texts, ["12", "#NAVN?"]);
    set(&mut loaded, 1, "a", 2.0);
    assert!(graph(&loaded, 1).iter().all(|[x, y]| (y - 2.0 * x * x).abs() < 1e-6));
}

#[test]
fn a_definition_in_the_properties_cannot_name_the_hidden_slider() {
    let mut s = with_slider();
    eval(&mut s, 2, "P := (1, 1)");
    let p = s.cas_rows()[1].object.unwrap();
    for text in ["a_r1", "a_r1 + 1", "(a_r1, 1)", "f(a_r1)", "a_r1(2)", "y = a_r1 x"] {
        let patch = ObjectPatch { definition: Some(text.into()), ..Default::default() };
        let InputResult::Error { error, .. } = s.update_objects(&[p], &patch) else {
            panic!("{text} nådde glideren")
        };
        // `a_r1(2)` krever `*` (G4); feilen nevner navnet, men når ikke glideren.
        let want = if text == "a_r1(2)" { "parse.notAFunction" } else { "unknownName" };
        assert_eq!((error.code.as_str(), error.message.contains("a_r1")), (want, true), "{text}");
    }
    for patch in [
        ObjectPatch { condition: Some("a_r1 > 0".into()), ..Default::default() },
        ObjectPatch {
            color_rule: Some(vec!["a_r1".into(), "0".into(), "0".into()]),
            ..Default::default()
        },
    ] {
        let InputResult::Error { error, .. } = s.update_objects(&[p], &patch) else {
            panic!("{patch:?} nådde glideren")
        };
        assert!(serde_json::to_string(&error).unwrap().contains("unknownName"), "{error:?}");
    }
    assert_eq!(s.cas_rows()[1].input, "P := (1, 1)");
    assert_eq!(values(&s, 1), [("a".to_string(), 1.0)]);
}

#[test]
fn a_row_cannot_define_the_hidden_name() {
    let mut s = with_slider();
    for text in ["a_r1 := 5", "a_r1 = 5", "a_r1(x) := x"] {
        let error = match s.cas_eval(2, text, CasMode::Exact) {
            CasResult::Error { error, .. } => error,
            CasResult::Ok { row } => row.error.unwrap_or_else(|| panic!("{text} ga svar")),
        };
        assert_eq!(error.code, "unknownName", "{text}");
    }
    // Står navnet i en rad fra før, velger gliderne et annet.
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "a_r1 := 5");
    eval(&mut s, 2, "f(x) := a x^2");
    make_sliders(&mut s, 2);
    assert_eq!(values(&s, 2), [("a".to_string(), 1.0)]);
    assert!(eval(&mut s, 3, "a_r1 + 1").error.is_none());
    assert_eq!(output(&s, 3), "6");
}

/// Python leser og skriver ikke figuren; eneste vei dit er «Send til grafikk», som lager navnet uten
/// understrek.
#[test]
fn a_series_from_python_cannot_take_over_the_hidden_slider() {
    let mut s = with_slider();
    let series = PythonSeriesDto {
        name: "a_r1".into(),
        kind: SeriesKind::Points,
        points: vec![Some([7.0, 7.0])],
    };
    let sent = s.python_to_graphics(PythonSeries { series: vec![series], view: None }).unwrap();
    assert_eq!(sent.created, ["ar1"]);
    assert_eq!(values(&s, 1), [("a".to_string(), 1.0)]);
    assert!(graph(&s, 1).iter().all(|[x, y]| (y - x * x).abs() < 1e-6));
}

#[test]
fn a_custom_tool_does_not_take_the_hidden_slider_as_an_argument() {
    let mut host = crate::common::ten_digits_host();
    crate::common::cas_row_value(&mut host, 1, "f(x) := a x^2");
    make_sliders(&mut host.session, 1);
    let n = crate::common::input(&mut host, "n = 2");
    let m = crate::common::input(&mut host, "m = n + 1");
    crate::common::rpc(
        &mut host,
        "customtool_create",
        json!({ "name": "Neste", "help": "", "icon": "point", "inputs": [n], "outputs": [m],
                "library": false }),
    );
    let row = host.session.cas_rows().len() + 1;
    let call = json!({ "row": row, "text": "Neste(a_r1)", "mode": "exact" });
    let answer = crate::common::rpc(&mut host, "cas_eval", call);
    assert_eq!(answer["code"], "tool.argumentNames", "{answer}");
    assert!(host.session.cas_rows().iter().all(|r| !r.input.contains("a_r1")));
}

/// Glideren som flytter et punkt langs en kurve (B27), er like skjult som de andre.
#[test]
fn the_slider_of_a_curve_point_is_hidden_too() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "P := Punkt((a^2, 2a))");
    make_sliders(&mut s, 1);
    assert_eq!(values(&s, 1), [("a".to_string(), 1.0)]);
    assert!(s.object(s.cas_rows()[0].object.unwrap()).is_some());
    assert_eq!(cell(&mut s, "=a_r1"), (CellKind::Error, "#NAVN?".into()));
    let error = match s.cas_eval(2, "a_r1 := 5", CasMode::Exact) {
        CasResult::Error { error, .. } => error,
        CasResult::Ok { row } => row.error.expect("ukjent navn"),
    };
    assert_eq!(error.code, "unknownName");
}

/// `%navn` i en tekst tolkes for seg: det skjulte navnet leses som `b_r1`, uten verdi.
#[test]
fn a_text_does_not_read_the_hidden_slider() {
    let s = with_slider();
    let c = s.construction();
    for source in ["%a_r1", "%a_r1(2)"] {
        let unread = TextPiece::Literal(source.to_owned());
        assert!(c.text_pieces(source).contains(&unread), "{source}: {:?}", c.text_pieces(source));
    }
}

/// En radglider kan ikke være inngang i et eget verktøy: den foreslås ikke og avvises om den sendes.
#[test]
fn a_row_slider_is_never_an_input_of_a_custom_tool() {
    let mut host = crate::common::ten_digits_host();
    crate::common::cas_row_value(&mut host, 1, "f(x) := a x^2");
    make_sliders(&mut host.session, 1);
    let slider = host.session.cas_rows()[0].row_sliders[0].id;
    let f = host.session.cas_rows()[0].object.unwrap();
    let n = crate::common::input(&mut host, "n = 2");
    let m = crate::common::input(&mut host, "M := (n, f(n))");
    let fixed = crate::common::input(&mut host, "Q := (1, f(1))");
    let candidates = |host: &mut Host, output: u64| -> Vec<(u64, bool)> {
        let found =
            crate::common::rpc(host, "customtool_candidates", json!({ "outputs": [output] }));
        let pair = |c: &Value| (c["id"].as_u64().unwrap(), c["proposed"] == true);
        found.as_array().unwrap().iter().map(pair).collect()
    };
    let mut found = candidates(&mut host, m);
    found.sort_unstable();
    assert_eq!(found, [(f, false), (n, true)]);
    // Bygger utdata bare på glideren, foreslås ingen inngang, som for andre uten frie objekter.
    assert_eq!(candidates(&mut host, fixed), [(f, false)]);
    assert_eq!(candidates(&mut host, f), []);

    let create = |inputs: Vec<u64>| {
        json!({ "name": "Punktet", "help": "", "icon": "point", "inputs": inputs, "outputs": [m],
                "library": false })
    };
    for inputs in [vec![slider], vec![n, slider]] {
        assert_eq!(
            crate::common::refused(&mut host, "customtool_create", create(inputs)),
            "notFound"
        );
    }
    let made = crate::common::rpc(&mut host, "customtool_create", create(vec![n]));
    assert!(!made.to_string().contains("_r1"), "{made}");
}

/// E51: det skjulte navnet på en radglider tar ikke et navn eleven alt har skrevet, og et objekt
/// som får det skjulte navnet i Egenskaper, får det; glideren får et nytt.
#[test]
fn hidden_slider_names_leave_the_students_names_alone() {
    let mut s = Session::new();
    eval(&mut s, 1, "a_r1 + 1");
    eval(&mut s, 2, "f(x) = a x^2");
    make_sliders(&mut s, 2);
    set(&mut s, 2, "a", 3.0);
    // Raden over regnes ut på nytt og har fortsatt sitt eget navn.
    assert_eq!(eval(&mut s, 1, "a_r1 + 2").output.unwrap().text, "a_r1 + 2");
    assert_eq!(graph(&s, 2)[0][1], 3.0 * graph(&s, 2)[0][0].powi(2));

    // Omdøping til navnet glideren har, gir objektet navnet.
    let mut s = Session::new();
    eval(&mut s, 1, "f(x) = a x^2");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    eval(&mut s, 2, "P := (1, 1)");
    let b = s.cas_rows()[1].object.unwrap();
    let patch = ObjectPatch { name: Some("a_r1".into()), ..Default::default() };
    assert!(matches!(s.update_objects(&[b], &patch), InputResult::Ok { .. }));
    assert!(s.objects().iter().any(|o| o.name.as_deref() == Some("a_r1")));
    assert_eq!(values(&s, 1), [("a".to_owned(), 2.0)]);
    assert_eq!(graph(&s, 1)[0][1], 2.0 * graph(&s, 1)[0][0].powi(2));
}

/// B33: `a := 2` som eleven skriver, er global (brukerens valg 2026-12-16), mens gliderne fra
/// «Lag glidere» hører til raden (G1).
#[test]
fn a_written_slider_is_global_and_a_made_one_belongs_to_its_row() {
    let mut s = Session::new();
    eval(&mut s, 1, "a := 2");
    eval(&mut s, 2, "f(x) := a x");
    assert_eq!(eval(&mut s, 3, "f(3)").output.unwrap().text, "6");
    assert_eq!(eval(&mut s, 4, "a + 1").output.unwrap().text, "3");
    eval(&mut s, 5, "g(x) := k x");
    make_sliders(&mut s, 5);
    set(&mut s, 5, "k", 4.0);
    assert_eq!(values(&s, 5), [("k".to_owned(), 4.0)]);
    assert_eq!(eval(&mut s, 6, "k + 1").output.unwrap().text, "k + 1");
    // Et tall som bygger på g, viser glidertallet (#142).
    assert_eq!(eval(&mut s, 7, "g(2)").output.unwrap().text, "8");
}

/// E40 (7): en vist funksjonsrad som skrives om med et navn som ikke finnes, oppfører seg som en ny
/// rad. Figuren viser ikke den gamle definisjonen som om den var radens; «Lag glidere» tegner den
/// nye, og ett angresteg tar tilbake den gamle.
#[test]
fn a_shown_row_rewritten_with_a_missing_name_is_not_shown_until_sliders_are_made() {
    let mut s = Session::new();
    eval(&mut s, 1, "f(x) = x^2");
    s.cas_show(1, true);
    let row = eval(&mut s, 1, "f(x) = a x^2");
    assert_eq!(row.undefined_names, ["a"]);
    assert!(!row.shown, "raden står som vist mens figuren tegner den gamle f");
    assert!(s.construction().objects().all(|o| o.name != "f"), "den gamle f står igjen");
    let shown = s.cas_show_with(1, true, Sliders::Create);
    let CasResult::Ok { row } = shown else { panic!("{shown:?}") };
    assert!(row.shown);
    assert_eq!(row.output.unwrap().text, "f(x) = a*x^2");
    let f = s.construction().objects().find(|o| o.name == "f").unwrap();
    assert!(f.style.visible);
    assert!(s.undo());
    assert!(s.undo());
    let f = s.construction().objects().find(|o| o.name == "f").unwrap();
    assert!(f.style.visible);
    assert_eq!(s.cas_rows()[0].output.as_ref().unwrap().text, "f(x) = x^2");
}

/// E40 (7) for alle slags rader: en rettet rad vises igjen som en ny rad ved Enter, også når en
/// annen rad bygger på objektet; et objekt eleven selv har skjult, står skjult.
#[test]
fn a_row_waiting_for_names_is_shown_again_once_fixed() {
    let visible = |s: &Session, name: &str| {
        s.construction().objects().find(|o| o.name == name).is_some_and(|o| o.style.visible)
    };
    for (first, below, missing, fixed, name) in [
        ("f(x) = x^2", "", "f(x) = b x^2", "f(x) = 2x^2", "f"),
        ("A = (1, 2)", "Linjestykke(A, (3, 4))", "A = (b, 2)", "A = (3, 2)", "A"),
        ("c: x^2 + y^2 = 4", "", "c: x^2 + y^2 = r", "c: x^2 + y^2 = 9", "c"),
    ] {
        let mut s = Session::new();
        eval(&mut s, 1, first);
        if !below.is_empty() {
            eval(&mut s, 2, below);
        }
        let row = eval(&mut s, 1, missing);
        assert!(!row.shown && !row.undefined_names.is_empty(), "{missing}");
        assert!(!visible(&s, name), "{missing}");
        let row = eval(&mut s, 1, fixed);
        assert!(row.shown, "{fixed}");
        assert!(visible(&s, name), "{fixed}");
        assert!(s.construction().objects().all(|o| o.name.contains("_r") || o.style.visible));
    }
    // Skjult av eleven i Egenskaper: å skrive raden om viser den ikke.
    let mut s = Session::new();
    eval(&mut s, 1, "f(x) = x^2");
    let f = s.construction().objects().find(|o| o.name == "f").unwrap().id.0;
    s.update_objects(&[f], &ObjectPatch { visible: Some(false), ..ObjectPatch::default() });
    assert!(!eval(&mut s, 1, "f(x) = 2x^2").shown);
    assert!(!visible(&s, "f"));
}

/// Radiusen til objektet raden viser, som en sirkel i figuren har den.
fn radius(s: &Session, row: usize) -> f64 {
    let id = s.cas_rows()[row - 1].object.expect("raden viser et objekt");
    let o = s.construction().objects().find(|o| o.id.0 == id).unwrap();
    match &o.value {
        setika_geo::GeoValue::Circle { radius, .. } => *radius,
        other => panic!("{other:?}"),
    }
}

/// D364: `Sirkel((0, 0), r)` med en udefinert `r` tilbyr «Lag glidere r», som en funksjon (D31),
/// i stedet for `cas.notPoint`. Regelen følger plassen (radien, halvaksen), ikke bokstaven (D357).
#[test]
fn a_circle_with_an_undefined_radius_offers_a_slider() {
    for (text, names) in [
        ("Sirkel((0, 0), r)", vec!["r"]),
        ("Sirkel((0, 0), 2r)", vec!["r"]),
        ("c := Sirkel((1, 1), r)", vec!["r"]),
        ("Sirkel((0, 0), B)", vec!["B"]),
        ("Ellipse((0, 0), (4, 0), a)", vec!["a"]),
        ("Hyperbel((0, 0), (4, 0), a)", vec!["a"]),
    ] {
        let mut s = crate::common::ten_digits();
        let r = eval(&mut s, 1, text);
        assert!(r.error.is_none(), "{text}: {r:?}");
        assert_eq!(r.undefined_names, names, "{text}");
        assert!(!r.shown, "{text}");
        let r = make_sliders(&mut s, 1);
        assert!(r.shown && r.error.is_none(), "{text}: {r:?}");
        assert_eq!(values(&s, 1), [(names[0].to_string(), 1.0)], "{text}");
    }
    // Glideren følger sirkelen: dra, skriv om, lagre og åpne, slett og angre.
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "Sirkel((0, 0), r)");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "r", 3.0);
    assert!((radius(&s, 1) - 3.0).abs() < 1e-9);
    let loaded = new_session_from(&s);
    assert_eq!(values(&loaded, 1), [("r".to_string(), 3.0)]);
    assert!((radius(&loaded, 1) - 3.0).abs() < 1e-9);
    assert_eq!(loaded.cas_rows().len(), 1);
    eval(&mut s, 1, "Sirkel((0, 0), 2r)");
    assert!((radius(&s, 1) - 6.0).abs() < 1e-9);
    eval(&mut s, 1, "Sirkel((0, 0), 2)");
    assert!(values(&s, 1).is_empty());
    assert_eq!(s.construction().objects().count(), 1);
    assert!(s.undo());
    assert_eq!(values(&s, 1), [("r".to_string(), 3.0)]);
    assert!(s.cas_delete(1));
    assert_eq!(s.construction().objects().count(), 0);
    assert!(s.undo());
    assert!((radius(&s, 1) - 6.0).abs() < 1e-9);
    // Definert i en rad over tegnes sirkelen som før, uten knapp.
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "r := 2");
    let r = eval(&mut s, 2, "Sirkel((0, 0), r)");
    assert!(r.shown && r.undefined_names.is_empty(), "{r:?}");
    // Et navn som mangler der kommandoen tar et objekt, er fortsatt «Ukjent navn».
    let r = eval(&mut s, 3, "Linje((0, 0), Q)");
    assert_eq!(r.error.map(|e| e.code), Some("unknownName".to_string()));
    let r = eval(&mut s, 4, "Kule((0, 0, 0), Q, 2)");
    assert!(r.undefined_names.is_empty(), "{r:?}");
}

/// Verdien til objektet raden viser, som tekst.
fn shown_value(s: &Session, row: usize) -> String {
    let id = s.cas_rows()[row - 1].object.expect("raden viser et objekt");
    let o = s.construction().objects().find(|o| o.id.0 == id).unwrap();
    format!("{:?}", o.value)
}

fn session_in(space: bool) -> Session {
    let mut s = crate::common::ten_digits();
    if space {
        s.set_surface(setika_api::SurfaceKind::Space);
    }
    s
}

fn texts(s: &Session) -> Vec<String> {
    s.cas_rows().iter().map(|r| r.input.clone()).collect()
}

/// Kommandoene med et tall (D364): om vi er i rommet, radene over, raden og navnet som mangler.
const NUMBER_PLACES: [(bool, &str, &str, &str); 9] = [
    (false, "A := (1, 1)", "Sirkel(A, r)", "r"),
    (false, "A := (1, 1)", "Roter(A, (0, 0), v)", "v"),
    (false, "A := (1, 1)", "Skaler(A, (0, 0), k)", "k"),
    (false, "A := (1, 1)", "PunktIAvstand(A, d, 0)", "d"),
    (false, "A := (1, 1)", "LinjestykkeMedLengde(A, d)", "d"),
    (false, "A := (1, 1)", "Kurve(t, t^2, t, 0, s)", "s"),
    (true, "A := (1, 1, 1)", "Kule(A, r)", "r"),
    (true, "A := (1, 1, 1)", "Sylinder(A, (0, 0, 2), r)", "r"),
    (true, "A := (1, 1, 1)", "Kube(A, a)", "a"),
];

/// D364: et udefinert tall i en konstruksjon tilbyr «Lag glider», og figuren følger tallet, enten
/// det er en glider eller et tall definert i en rad over (`r := 3`, så `r := 5`).
#[test]
fn an_undefined_number_in_a_construction_offers_a_slider_and_the_figure_follows_the_number() {
    for (space, above, text, name) in NUMBER_PLACES {
        let mut s = session_in(space);
        eval(&mut s, 1, above);
        let r = eval(&mut s, 2, text);
        assert!(r.error.is_none(), "{text}: {r:?}");
        assert_eq!(r.undefined_names, [name], "{text}");
        let r = make_sliders(&mut s, 2);
        assert!(r.shown && r.error.is_none(), "{text}: {r:?}");
        assert_eq!(values(&s, 2), [(name.to_string(), 1.0)], "{text}");
        assert_eq!(texts(&s), [above, text], "{text}");
        let one = shown_value(&s, 2);
        set(&mut s, 2, name, 2.0);
        assert_ne!(shown_value(&s, 2), one, "{text}: glideren flyttes");
        let loaded = new_session_from(&s);
        assert_eq!(values(&loaded, 2), [(name.to_string(), 2.0)], "{text}: åpnet");
        assert_eq!(shown_value(&loaded, 2), shown_value(&s, 2), "{text}: åpnet");

        // Et tall fra en rad over: figuren følger når raden skrives om, som i et nytt dokument.
        let fresh = |value: &str| {
            let mut s = session_in(space);
            eval(&mut s, 1, above);
            eval(&mut s, 2, &format!("{name} := {value}"));
            let r = eval(&mut s, 3, text);
            assert!(r.shown && r.undefined_names.is_empty(), "{text}: {r:?}");
            shown_value(&s, 3)
        };
        let mut s = session_in(space);
        eval(&mut s, 1, above);
        eval(&mut s, 2, &format!("{name} := 3"));
        eval(&mut s, 3, text);
        eval(&mut s, 2, &format!("{name} := 5"));
        assert_eq!(shown_value(&s, 3), fresh("5"), "{text}: {name} := 5");
        assert_ne!(fresh("5"), fresh("3"), "{text}");
        assert!(s.undo());
        assert_eq!(shown_value(&s, 3), fresh("3"), "{text}: angret");
    }
}

/// En rad som skrives om til et udefinert tall og så får glidere, beholder teksten eleven skrev:
/// gliderens indre navn (`r_r1`) og objektets automatiske navn når aldri raden (#44, D364).
#[test]
fn making_sliders_on_a_rewritten_row_keeps_the_text_of_the_row() {
    for (space, above, after, name) in NUMBER_PLACES {
        let before = after.replace(&format!(", {name})"), ", 2)");
        let mut s = session_in(space);
        eval(&mut s, 1, above);
        eval(&mut s, 2, &before);
        let r = eval(&mut s, 2, after);
        assert_eq!(r.undefined_names, [name], "{after}");
        let r = make_sliders(&mut s, 2);
        assert!(r.shown && r.error.is_none(), "{after}: {r:?}");
        assert_eq!(texts(&s), [above, after], "{after}");
        assert_eq!(values(&s, 2), [(name.to_string(), 1.0)], "{after}");
        assert_eq!(texts(&new_session_from(&s)), [above, after], "{after}: åpnet");
        assert!(s.undo());
        assert_eq!(texts(&s), [above, after], "{after}: angret");
        assert!(values(&s, 2).is_empty(), "{after}: angret");
        assert!(s.redo());
        assert_eq!(texts(&s), [above, after], "{after}: gjort om");
        assert_eq!(values(&s, 2), [(name.to_string(), 1.0)], "{after}: gjort om");
    }
}

/// R-b: en rad ser bare oppover. `r := 3` under sirkelen styrer den ikke; der er `r` udefinert for
/// sirkelen, som tilbyr «Lag glider r», og glideren eies av raden (D14). Over styrer den (R-c).
#[test]
fn a_number_defined_below_the_construction_does_not_reach_it() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "Sirkel((0, 0), r)");
    let r = eval(&mut s, 2, "r := 3");
    assert!(r.error.is_none(), "{r:?}");
    assert_eq!(s.cas_rows()[0].undefined_names, ["r"]);
    assert!(!s.cas_rows()[0].shown);
    make_sliders(&mut s, 1);
    assert_eq!(values(&s, 1), [("r".to_string(), 1.0)]);
    assert!((radius(&s, 1) - 1.0).abs() < 1e-9);
    eval(&mut s, 2, "r := 5");
    assert!((radius(&s, 1) - 1.0).abs() < 1e-9, "raden under styrer ikke sirkelen");
    assert_eq!(texts(&s), ["Sirkel((0, 0), r)", "r := 5"]);
    let loaded = new_session_from(&s);
    assert!((radius(&loaded, 1) - 1.0).abs() < 1e-9);
    assert_eq!(values(&loaded, 1), [("r".to_string(), 1.0)]);
    // Over sirkelen styrer tallet den, og sirkelen følger når raden skrives om.
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "r := 3");
    let r = eval(&mut s, 2, "Sirkel((0, 0), r)");
    assert!(r.shown && r.undefined_names.is_empty(), "{r:?}");
    assert!((radius(&s, 2) - 3.0).abs() < 1e-9);
    eval(&mut s, 1, "r := 5");
    assert!((radius(&s, 2) - 5.0).abs() < 1e-9);
    assert_eq!(texts(&s), ["r := 5", "Sirkel((0, 0), r)"]);
}

/// #124, review F1: skrives gliderraden om til noe som venter på en ny glider, står den gamle
/// funksjonen igjen i figuren. Definisjonen under viser raden slik den står nå, aldri den gamle.
#[test]
fn a_definition_below_follows_the_rewritten_slider_row_not_the_old_graph() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    eval(&mut s, 2, "g(x) := f(x) + 1");
    assert_eq!(output(&s, 2), "g(x) = 2*x + 1");
    eval(&mut s, 1, "f(x) := a x^2 + b");
    assert_eq!(output(&s, 2), "g(x) = 2*x^2 + b + 1");
}

/// #124, review F2: gliderraden skjules med øyet. Gliderne står, og definisjonen under viser
/// fortsatt tallet og følger glideren.
#[test]
fn a_definition_below_a_hidden_slider_row_shows_the_slider_values() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    assert!(matches!(s.cas_show(1, false), CasResult::Ok { .. }));
    assert!(!s.cas_rows()[0].row_sliders.is_empty(), "gliderne står");
    eval(&mut s, 2, "g(x) := f(x) + 1");
    assert_eq!(output(&s, 2), "g(x) = 2*x + 1");
    set(&mut s, 1, "a", -3.0);
    assert_eq!(output(&s, 2), "g(x) = 1 - 3*x");
}

/// Review F5: to rader eier hver sin `a`, og den andre bygger på den første
/// (`g(x) := f(x) + a`). En definisjon under g bruker hver glider sin verdi, aldri den andres.
#[test]
fn a_definition_below_two_chained_slider_rows_keeps_each_value() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    eval(&mut s, 2, "g(x) := f(x) + a");
    make_sliders(&mut s, 2);
    set(&mut s, 2, "a", 3.0);
    eval(&mut s, 3, "h(x) := g(x) + 1");
    // Det kan ikke avgjøres hvilken a som er hvilken: svaret står med navnene, også når gliderne
    // dras (gjenbruk).
    assert_eq!(output(&s, 3), "h(x) = a*x + a + 1");
    set(&mut s, 1, "a", 5.0);
    set(&mut s, 2, "a", -1.0);
    assert_eq!(output(&s, 3), "h(x) = a*x + a + 1");
    // Uten den andre gliderraden viser h tallet til f igjen.
    eval(&mut s, 2, "g(x) := f(x) + 1");
    assert_eq!(output(&s, 3), "h(x) = 5*x + 2");
}

/// #142 (eierens valg 2026-12-24): punkter og tall som bygger på f under en «Lag glidere»-rad,
/// viser glidertallene, som funksjonsdefinisjonene (#124), og følger gliderne når de dras, også
/// gjennom 0 og negativt. Et svar som ikke er et tall eller et punkt (`Løs`, `f(x)`), og en rad som
/// skriver navnet selv (D14), står med navnene.
#[test]
fn points_and_numbers_below_a_row_with_sliders_show_the_slider_values() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x^2 + k");
    make_sliders(&mut s, 1);
    let below = ["P := (1, f(1))", "b := f(2)", "f(2)", "b + 1", "f'(1)"];
    for (i, text) in below.iter().enumerate() {
        eval(&mut s, i + 2, text);
    }
    let named = ["Løs(f(x) = 0)", "f(x)", "a + 1", "f(2) + a"];
    for (i, text) in named.iter().enumerate() {
        eval(&mut s, i + 7, text);
    }
    let shown = |s: &Session| (2..=6).map(|r| output(s, r)).collect::<Vec<_>>();
    let (a, k) = (slider_id(&s, 1, "a"), slider_id(&s, 1, "k"));
    s.set_slider(k, 2.0, Some(7));
    // Under draingen (én gest).
    let steps = [
        (3.0, ["P = (1, 5)", "b = 14", "14", "15", "6"]),
        (0.0, ["P = (1, 2)", "b = 2", "2", "3", "0"]),
        (-2.0, ["P = (1, 0)", "b = -6", "-6", "-5", "-4"]),
        (1.5, ["P = (1, 3.5)", "b = 8", "8", "9", "3"]),
    ];
    for (v, texts) in steps {
        s.set_slider(a, v, Some(7));
        assert_eq!(shown(&s), texts, "a = {v}");
        for r in 7..=10 {
            assert!(output(&s, r).contains('a'), "{}: {}", named[r - 7], output(&s, r));
        }
    }
    // Punktet i figuren står der raden sier.
    let p = s.objects().into_iter().find(|o| o.name.as_deref() == Some("P")).unwrap();
    assert_eq!(p.decimal_value.as_ref().map(|v| v.text.as_str()), Some("(1, 3.5)"), "{p:?}");
    // Det raden gir videre, er symbolsk: `$n` står med navnene.
    eval(&mut s, 11, "$4 + 1");
    assert_eq!(output(&s, 11), "4*a + k + 1");
    // Gliderraden skjules: tallene står og følger glideren.
    assert!(matches!(s.cas_show(1, false), CasResult::Ok { .. }));
    s.set_slider(a, -1.0, Some(8));
    assert_eq!(shown(&s), ["P = (1, 1)", "b = -2", "-2", "-1", "-2"]);
    // Gliderraden skrives om: radene under følger det nye, med navnene der det ikke er glidere.
    eval(&mut s, 1, "f(x) := a x + c");
    assert_eq!(shown(&s), ["P = (1, c - 1)", "b = c - 2", "c - 2", "c - 1", "-1"]);
    eval(&mut s, 1, "f(x) := 3x");
    assert_eq!(shown(&s), ["P = (1, 3)", "b = 6", "6", "7", "3"]);
    // Med glidere igjen, lagret og åpnet: radene viser de samme tallene.
    eval(&mut s, 1, "f(x) := a x^2 + k");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", -2.0);
    let before = shown(&s);
    assert_eq!(before, ["P = (1, -1)", "b = -7", "-7", "-6", "-4"]);
    assert_eq!(shown(&new_session_from(&s)), before);
}

/// #142: to rader eier hver sin `a`. Et tall som bruker begge funksjonene, viser hver sin verdi.
/// Bygger en gliderrad selv på en funksjon med radglidere over (review F5), kan det ikke avgjøres
/// hvilken a som er hvilken, og tallet under står med navnene, også når gliderne dras.
#[test]
fn a_number_below_two_rows_owning_a_slider_named_a_never_shows_a_wrong_value() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 2);
    set(&mut s, 1, "a", 2.0);
    set(&mut s, 2, "a", 3.0);
    eval(&mut s, 3, "f(1) + g(2)");
    eval(&mut s, 4, "Q := (f(1), g(1))");
    eval(&mut s, 5, "m(x) := f(x) + a");
    make_sliders(&mut s, 5);
    set(&mut s, 5, "a", 5.0);
    eval(&mut s, 6, "m(1)");
    eval(&mut s, 7, "c := m(1) + 1");
    assert_eq!(output(&s, 3), "14");
    assert_eq!(output(&s, 4), "Q = (2, 3)");
    assert_eq!(output(&s, 6), "2*a");
    assert_eq!(output(&s, 7), "c = 2*a + 1");
    set(&mut s, 1, "a", -1.0);
    set(&mut s, 5, "a", 4.0);
    assert_eq!(output(&s, 3), "11");
    assert_eq!(output(&s, 4), "Q = (-1, 3)");
    assert_eq!(output(&s, 6), "2*a");
    assert_eq!(output(&s, 7), "c = 2*a + 1");
}

fn row_error(s: &Session, row: usize) -> Option<String> {
    s.cas_rows()[row - 1].error.as_ref().map(|e| e.code.clone())
}

/// Review S19 F1: f og g eier hver sin glider a. Det symbolske svaret slår dem sammen, så
/// `sqrt(f(1) - g(1))` blir 0; med glidertallene 2 og 3 er det roten av -1. Raden viser feilen,
/// aldri 0.
#[test]
fn a_number_below_two_owners_shows_the_error_from_the_slider_values() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 2);
    set(&mut s, 1, "a", 2.0);
    set(&mut s, 2, "a", 3.0);
    let _ = s.cas_eval(3, "sqrt(f(1) - g(1))", CasMode::Exact);
    let _ = s.cas_eval(4, "b := sqrt(f(1) - g(1))", CasMode::Exact);
    for row in [3, 4] {
        assert!(row_error(&s, row).is_some(), "rad {row}: {}", output(&s, row));
        assert_eq!(output(&s, row), "");
    }
    set(&mut s, 2, "a", 1.0);
    assert_eq!(output(&s, 3), "1");
    assert_eq!(output(&s, 4), "b = 1");
    set(&mut s, 1, "a", -2.0);
    assert!(row_error(&s, 3).is_some(), "{}", output(&s, 3));
}

/// Review S19 F2: det symbolske svaret av `1/(f(1) - g(1))` er divisjon på null, men med
/// glidertallene 2 og 3 er det -1. Raden viser tallet og følger gliderne, også fra like til ulike.
#[test]
fn a_number_below_two_owners_shows_the_value_when_only_the_symbolic_answer_fails() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 2);
    set(&mut s, 1, "a", 2.0);
    set(&mut s, 2, "a", 2.0);
    let _ = s.cas_eval(3, "1/(f(1) - g(1))", CasMode::Exact);
    let _ = s.cas_eval(4, "d := 1/(f(1) - g(1))", CasMode::Exact);
    let _ = s.cas_eval(5, "d + 1", CasMode::Exact);
    for row in [3, 4] {
        assert!(row_error(&s, row).is_some(), "rad {row}: {}", output(&s, row));
    }
    // d er ikke definert når raden over feiler.
    assert_eq!(output(&s, 5), "d + 1");
    set(&mut s, 2, "a", 3.0);
    assert_eq!(output(&s, 3), "-1");
    assert_eq!(output(&s, 4), "d = -1");
    assert_eq!(output(&s, 5), "0");
    assert_eq!(row_error(&s, 4), None);
    set(&mut s, 1, "a", 4.0);
    assert_eq!(output(&s, 3), "1");
    assert_eq!(output(&s, 5), "2");
    let copy = new_session_from(&s);
    assert_eq!(output(&copy, 3), "1");
    assert_eq!(output(&copy, 5), "2");
}

/// Review S19b F1: rad 3 viser -1 med glidertallene 2 og 3. Det raden gir videre (`$3`, navnet d),
/// er det samme tallet, ikke det symbolske 0 som slår de to a-ene sammen.
#[test]
fn a_number_below_two_owners_passes_on_what_it_shows() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 2);
    set(&mut s, 1, "a", 2.0);
    set(&mut s, 2, "a", 3.0);
    eval(&mut s, 3, "f(1) - g(1)");
    eval(&mut s, 4, "$3 + f(1)");
    eval(&mut s, 5, "d := f(1) - g(1)");
    eval(&mut s, 6, "d + f(1)");
    eval(&mut s, 7, "$3 + 1");
    let shown = |s: &Session| (3..=7).map(|r| output(s, r)).collect::<Vec<_>>();
    assert_eq!(shown(&s), ["-1", "1", "d = -1", "1", "0"]);
    set(&mut s, 2, "a", 2.0);
    assert_eq!(shown(&s), ["0", "2", "d = 0", "2", "1"]);
    set(&mut s, 1, "a", 5.0);
    assert_eq!(shown(&s), ["3", "8", "d = 3", "8", "4"]);
    assert_eq!(shown(&new_session_from(&s)), ["3", "8", "d = 3", "8", "4"]);
}

/// #149 (eierens valg 2026-12-24): en kommando som gir et tall eller et punkt og bygger på f under
/// en «Lag glidere»-rad, regnes med glidertallene og følger glideren, også gjennom 0 og negativt,
/// med skjult graf, når gliderraden skrives om eller slettes, og etter lagring og åpning. Det raden
/// gir videre (`$n`, navnet), er det den viser. Ubestemt `Integral(f)` og en grense med et fritt
/// navn står med navnene.
#[test]
fn commands_below_a_row_with_sliders_follow_the_slider_values() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x^2 + k x");
    make_sliders(&mut s, 1);
    let below = [
        "Integral(f(x); 0, 1)",
        "Ekstremalpunkt(f)",
        "I := Integral(f(x); 0, 1)",
        "$2 + 1",
        "I + 1",
        "B := Ekstremalpunkt(f)",
        "B",
    ];
    for (i, text) in below.iter().enumerate() {
        eval(&mut s, i + 2, text);
    }
    let named = ["Integral(f)", "Integral(f(x); 0, b)"];
    for (i, text) in named.iter().enumerate() {
        eval(&mut s, i + 9, text);
    }
    // En kommando der funksjonen har et fritt navn til, står som før.
    let _ = s.cas_eval(11, "Ekstremalpunkt(f(x) + c)", CasMode::Exact);
    assert_eq!(row_error(&s, 11).as_deref(), Some("cas.sliderNeedsValue"));
    let shown = |s: &Session| (2..=8).map(|r| output(s, r)).collect::<Vec<_>>();
    let a = slider_id(&s, 1, "a");
    // Under draingen (én gest), med k = 1.
    let steps = [
        (
            2.0,
            ["7/6", "{Bunnpunkt = (-1/4, -1/8)}", "I = 7/6", "13/6", "13/6"],
            "Bunnpunkt = (-1/4, -1/8)",
        ),
        (0.0, ["1/2", "{}", "I = 1/2", "3/2", "3/2"], ""),
        (
            -1.0,
            ["1/6", "{Toppunkt = (1/2, 1/4)}", "I = 1/6", "7/6", "7/6"],
            "Toppunkt = (1/2, 1/4)",
        ),
    ];
    for (v, texts, point) in steps {
        s.set_slider(a, v, Some(7));
        let point = format!("{{{point}}}");
        let expected: Vec<String> =
            texts.iter().map(ToString::to_string).chain([format!("B = {point}"), point]).collect();
        assert_eq!(shown(&s), expected, "a = {v}");
        for r in 9..=10 {
            assert!(output(&s, r).contains('a'), "{}: {}", named[r - 9], output(&s, r));
        }
    }
    // Gliderraden skjules: svarene står og følger glideren.
    assert!(matches!(s.cas_show(1, false), CasResult::Ok { .. }));
    s.set_slider(a, 3.0, Some(8));
    assert_eq!(shown(&s)[..3], ["3/2", "{Bunnpunkt = (-1/6, -1/12)}", "I = 3/2"]);
    // Lagret og åpnet: de samme svarene.
    let before = shown(&s);
    assert_eq!(shown(&new_session_from(&s)), before);
    // Gliderraden skrives om: radene under følger det nye, med navnene der det ikke er glidere.
    eval(&mut s, 1, "f(x) := a x + c");
    assert_eq!(output(&s, 2), "c + 3/2");
    eval(&mut s, 1, "f(x) := 3x^2");
    assert_eq!(shown(&s)[..3], ["1", "{Bunnpunkt = (0, 0)}", "I = 1"]);
    // Gliderraden slettes: ingen rad står igjen med et tall fra glideren.
    eval(&mut s, 1, "f(x) := a x^2 + k x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    assert_eq!(output(&s, 2), "7/6");
    assert!(s.cas_delete(1));
    // Radene som tegner punktene til f, går med (som `g(x) := f(x) + 1`); de andre sier at f mangler.
    let rows: Vec<_> = s.cas_rows().iter().map(|r| r.input.clone()).collect();
    assert_eq!(rows[..2], ["Integral(f(x); 0, 1)", "I := Integral(f(x); 0, 1)"]);
    assert!(!rows.iter().any(|r| r.contains("Ekstremalpunkt(f)")), "{rows:?}");
    for row in [1, 2] {
        assert_eq!(row_error(&s, row).as_deref(), Some("parse.notAFunction"));
        assert_eq!(output(&s, row), "");
    }
    assert_eq!(output(&s, 4), "I + 1");
    assert!(s.undo());
    assert_eq!(output(&s, 2), "7/6");
}

/// #149: f og g eier hver sin glider a. `Integral(f(x) - g(x); 0, 1)` regnes med hver sin verdi:
/// 2/2 - 3/3 = 0, der det symbolske svaret slår dem sammen til a/6; `IntegralMellom` likeså. Bygger en gliderrad selv på f
/// (review F5), står svaret under med navnene.
#[test]
fn a_command_below_two_rows_owning_a_slider_named_a_uses_each_value() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 2);
    set(&mut s, 1, "a", 2.0);
    set(&mut s, 2, "a", 3.0);
    eval(&mut s, 3, "Integral(f(x) - g(x); 0, 1)");
    eval(&mut s, 4, "Nullpunkt(f(x) - g(x))");
    eval(&mut s, 5, "m(x) := f(x) + a");
    make_sliders(&mut s, 5);
    eval(&mut s, 6, "Integral(m(x); 0, 1)");
    eval(&mut s, 7, "IntegralMellom(f, g; 0, 1)");
    assert_eq!(output(&s, 3), "0");
    assert_eq!(output(&s, 4), "x = 0 ∨ x = 2/3");
    assert!(output(&s, 6).contains('a'), "{}", output(&s, 6));
    assert_eq!(output(&s, 7), "0");
    set(&mut s, 2, "a", 1.0);
    assert_eq!(output(&s, 3), "2/3");
    assert_eq!(output(&s, 4), "x = 0 ∨ x = 2");
    assert_eq!(output(&s, 7), "2/3");
    set(&mut s, 5, "a", 4.0);
    assert!(output(&s, 6).contains('a'), "{}", output(&s, 6));
    let copy = new_session_from(&s);
    assert_eq!(output(&copy, 3), "2/3");
}

/// #149: hver kommando med tall eller punkter som svar følger gliderne under f, også når f er 0
/// overalt (a = k = 0). En periodisk funksjon gir svaret med tallene, ikke det symbolske.
#[test]
fn every_command_with_numbers_or_points_follows_the_sliders() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x^3 + k x");
    make_sliders(&mut s, 1);
    // Radene lages med a = k = 1. En løsning som kommer til når glideren dras, får sitt eget punkt, og
    // da trengs ikke svarlinja (D383, #278).
    let table: [(&str, [&str; 3]); 12] = [
        ("Nullpunkt(f)", ["A = (-sqrt(3), 0)", "A = (0, 0)", ""]),
        ("Ekstremalpunkt(f)", ["{Toppunkt = (-1, 2), Bunnpunkt = (1, -2)}", "{}", "{}"]),
        ("Toppunkt(f)", ["G = (-1, 2)", "{}", "{}"]),
        ("Bunnpunkt(f)", ["H = (1, -2)", "{}", "{}"]),
        ("Vendepunkt(f)", ["B = (0, 0)", "B = (0, 0)", "{}"]),
        ("Terrassepunkt(f)", ["{}", "I = (0, 0)", "{}"]),
        ("Grense(f(x); 2)", ["2", "8", "0"]),
        ("Sum(f(n); n, 1, 3)", ["18", "36", "0"]),
        ("Produkt(f(n); n, 1, 2)", ["-4", "8", "0"]),
        ("NedreTrappesum(f; 0, 1, 2)", ["-27/16", "1/16", "0"]),
        ("ØvreTrappesum(f; 0, 1, 2)", ["-11/16", "9/16", "0"]),
        ("Trapesmetoden(f; 0, 1, 2)", ["-19/16", "5/16", "0"]),
    ];
    for (i, (text, _)) in table.iter().enumerate() {
        let _ = s.cas_eval(i + 2, text, CasMode::Exact);
    }
    for (step, (a, k)) in [(1.0, -3.0), (1.0, 0.0), (0.0, 0.0)].into_iter().enumerate() {
        set(&mut s, 1, "a", a);
        set(&mut s, 1, "k", k);
        for (i, (text, expected)) in table.iter().enumerate() {
            assert_eq!(output(&s, i + 2), expected[step], "{text}, a = {a}, k = {k}");
        }
    }
    // f er 0 overalt: feilen fra regningen med tallene.
    assert_eq!(row_error(&s, 2).as_deref(), Some("cas.zeroEverywhere"));
    eval(&mut s, 14, "g(x) := a sin(x)");
    make_sliders(&mut s, 14);
    set(&mut s, 14, "a", 2.0);
    eval(&mut s, 15, "Nullpunkt(g)");
    assert!(!output(&s, 15).contains("a ≠"), "{}", output(&s, 15));
}

/// Review S20 F1: en sum med en navngitt grense (`m := 3`) regnes med glidertallene. Det `$n` under
/// får, er tallet raden viser, ikke summen slik den er skrevet (`$3 + a` er `a + 12`, ikke `7a`).
#[test]
fn a_sum_with_a_named_bound_passes_on_what_it_shows() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    eval(&mut s, 2, "m := 3");
    eval(&mut s, 3, "Sum(f(n); n, 1, m)");
    eval(&mut s, 4, "$3 + a");
    assert_eq!(output(&s, 3), "12");
    assert_eq!(output(&s, 4), "a + 12");
    set(&mut s, 1, "a", -1.0);
    assert_eq!(output(&s, 3), "-6");
    assert_eq!(output(&s, 4), "a - 6");
}

/// Review S20 F2: `Sum` og `Produkt` med tall eller en liste regnes med hver eiers glidertall, og en
/// rad som ikke kan regnes med tallene, gir aldri et tall der de to a-ene er slått sammen: `Løs`
/// gir en feil, mens et svar med navnene står.
#[test]
fn sums_of_numbers_below_two_owners_use_each_value_and_never_merge_them() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 2);
    set(&mut s, 1, "a", 2.0);
    set(&mut s, 2, "a", 3.0);
    for (row, text) in [
        (3, "Sum(f(1), -g(1))"),
        (4, "Sum({f(1), -g(1)})"),
        (5, "Produkt(f(1), g(1))"),
        (6, "Løs(f(1) - g(1) = x)"),
        (7, "Integral(f(x) - g(x))"),
    ] {
        let _ = s.cas_eval(row, text, CasMode::Exact);
    }
    assert_eq!((3..=5).map(|r| output(&s, r)).collect::<Vec<_>>(), ["-1", "-1", "6"]);
    assert_eq!(row_error(&s, 6).as_deref(), Some("cas.sliderNameTwice"));
    assert!(output(&s, 7).contains('a'), "{}", output(&s, 7));
    set(&mut s, 2, "a", 1.0);
    assert_eq!((3..=5).map(|r| output(&s, r)).collect::<Vec<_>>(), ["1", "1", "2"]);
    assert_eq!(row_error(&s, 6).as_deref(), Some("cas.sliderNameTwice"));
}

/// Review S20 F3: en ensidig grense (`Grense(f(x); x, 2, +)`) følger glideren.
#[test]
fn a_one_sided_limit_follows_the_slider() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 3.0);
    eval(&mut s, 2, "Grense(f(x); x, 2, +)");
    eval(&mut s, 3, "Grense(f(x); x, 2, -)");
    assert_eq!(output(&s, 2), "6");
    assert_eq!(output(&s, 3), "6");
    set(&mut s, 1, "a", -1.0);
    assert_eq!(output(&s, 2), "-2");
}

/// Review S20b F1: g bygger på f og bruker samme glider, så det er ingen to glidere med samme
/// navn, og `g(x) - f(x)` regnes som før.
#[test]
fn two_functions_on_the_same_slider_are_not_two_sliders() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := f(x) + 1");
    eval(&mut s, 3, "g(x) - f(x)");
    assert_eq!(row_error(&s, 3), None);
    assert_eq!(output(&s, 3), "1");
}

/// Review S20b F2: med `Bytt` setter eleven selv tall for alle a-ene, så vakta mot to glidere med
/// samme navn gjelder ikke.
#[test]
fn substituting_the_shared_slider_name_yourself_stands() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 2);
    eval(&mut s, 3, "Bytt(f(x) + g(x); a = 3)");
    assert_eq!(row_error(&s, 3), None);
    assert_eq!(output(&s, 3), "3*x^2 + 3*x");
}

/// Det raden viser, eller feilkoden.
fn shown_or_error(s: &Session, rows: std::ops::RangeInclusive<usize>) -> Vec<String> {
    rows.map(|r| row_error(s, r).unwrap_or_else(|| output(s, r))).collect()
}

/// #154: med `f(x) := a x` og «Lag glidere» er a i `f(1) - a` både glideren og et fritt navn (D14).
/// De slås aldri sammen: et tall eller et punkt regnes med glidertallet og står med den frie a-en,
/// og en rad der de ikke kan holdes atskilt, gir en feil. `Bytt` med a setter eleven selv.
#[test]
fn a_free_name_below_a_row_with_sliders_is_never_merged_with_the_slider() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    let below = [
        "f(1) - a",
        "f(1) * a",
        "Integral(f(x); 0, 1) - a",
        "b := f(1) - a",
        "$2 + a",
        "b + a",
        "Bytt(f(1) - a; a = 3)",
        "c := f(2)",
        "c - a",
        "$9 + a",
        "Løs(f(x) = a)",
        "g(x) := f(x) + a",
        "g(1)",
        "Løs(g(x) = 0)",
        "Ekstremalpunkt(f(x) + a x^2)",
        "f(2) + a",
        "Bytt(f(1) - a; k = 3)",
        "$9 + 1",
        "k(x) := a x / f(1)",
    ];
    for (i, text) in below.iter().enumerate() {
        let _ = s.cas_eval(i + 2, text, CasMode::Exact);
    }
    let rows = 2..=below.len() + 1;
    // Uten glidere er a ett fritt navn.
    assert_eq!(output(&s, 2), "0");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    let free = "cas.sliderNameFree";
    // `Ekstremalpunkt(f(x) + a x^2)` gir `cas.parameterSignSlider`: fortegnet til den frie a-en
    // avgjør svaret, ikke glideren, som alt har tallet sitt (#160), og meldingen sier det (#163).
    let at_two = [
        "2 - a",
        "2*a",
        "1 - a",
        "b = 2 - a",
        "2",
        "2",
        "0",
        "c = 4",
        "4 - a",
        free,
        free,
        "g(x) = 2*x + a",
        "a + 2",
        free,
        "cas.parameterSignSlider",
        "a + 4",
        free,
        "2*a + 1",
        "k(x) = a*x/2",
    ];
    assert_eq!(shown_or_error(&s, rows.clone()), at_two);
    // Under draingen (én gest) følger radene glideren.
    let a = slider_id(&s, 1, "a");
    s.set_slider(a, 3.0, Some(2));
    let at_three = [
        "3 - a",
        "3*a",
        "3/2 - a",
        "b = 3 - a",
        "3",
        "3",
        "0",
        "c = 6",
        "6 - a",
        free,
        free,
        "g(x) = 3*x + a",
        "a + 3",
        free,
        "cas.parameterSignSlider",
        "a + 6",
        free,
        "2*a + 1",
        "k(x) = a*x/3",
    ];
    assert_eq!(shown_or_error(&s, rows.clone()), at_three);
    // Ved 0 gir k en feil, ikke det symbolske `a x/a`.
    s.set_slider(a, 0.0, Some(2));
    let at_zero = [
        "-a",
        "0",
        "-a",
        "b = -a",
        "0",
        "0",
        "0",
        "c = 0",
        "-a",
        free,
        free,
        "g(x) = a",
        "a",
        free,
        "cas.parameterSignSlider",
        "a",
        free,
        "2*a + 1",
        free,
    ];
    assert_eq!(shown_or_error(&s, rows.clone()), at_zero);
    s.set_slider(a, 3.0, Some(2));
    assert_eq!(shown_or_error(&s, rows.clone()), at_three);
    // Gliderraden skjules: radene står og følger glideren.
    assert!(matches!(s.cas_show(1, false), CasResult::Ok { .. }));
    s.set_slider(a, 2.0, Some(2));
    assert_eq!(shown_or_error(&s, rows.clone()), at_two);
    // Uten glider er a ett navn igjen, og radene som ga feil, svarer.
    eval(&mut s, 1, "f(x) := 3x");
    let plain = [
        "3 - a",
        "3*a",
        "3/2 - a",
        "b = 3 - a",
        "3",
        "3",
        "0",
        "c = 6",
        "6 - a",
        "a + 6",
        "x = a/3",
        "g(x) = 3*x + a",
        "a + 3",
        "x = -a/3",
        "cas.parameterSignOne",
        "a + 6",
        "3 - a",
        "7",
        "k(x) = a*x/3",
    ];
    assert_eq!(shown_or_error(&s, rows.clone()), plain);
    // Med glidere igjen, lagret og åpnet: radene viser det samme.
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    assert_eq!(shown_or_error(&s, rows.clone()), at_two);
    assert_eq!(shown_or_error(&new_session_from(&s), rows), at_two);
}

/// #154: slettes raden som gir videre `2 - a`, er b et fritt navn i raden under.
#[test]
fn deleting_the_row_with_a_free_name_leaves_the_rows_below_with_the_names() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    eval(&mut s, 2, "b := f(1) - a");
    eval(&mut s, 3, "b + a");
    eval(&mut s, 4, "f(1) - a");
    assert_eq!(output(&s, 3), "2");
    assert!(s.cas_delete(2));
    assert_eq!(shown_or_error(&s, 2..=3), ["b + a", "2 - a"]);
}

/// Review S21 F1: `g(1)` med `g(x) := f(x) + a` gir videre det den viser, så `$n` under følger det.
#[test]
fn a_reference_to_a_number_from_a_function_with_a_free_name_follows_what_it_shows() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    eval(&mut s, 2, "g(x) := f(x) + a");
    eval(&mut s, 3, "g(1)");
    let _ = s.cas_eval(4, "$3 + 1", CasMode::Exact);
    assert_eq!(shown_or_error(&s, 3..=4), ["a + 2", "a + 3"]);
    set(&mut s, 1, "a", 3.0);
    assert_eq!(shown_or_error(&s, 3..=4), ["a + 3", "a + 4"]);
}

/// Review S21 F2: `Bytt` inne i et uttrykk setter tallet for a der; en fri a utenfor står for seg.
#[test]
fn substitute_inside_an_expression_replaces_the_slider_name_there_only() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    for (row, text) in
        [(2, "Bytt(f(1); a = 3) + 1"), (3, "Bytt(f(1); a = 3) - a"), (4, "Bytt(f(1); k = 3) - a")]
    {
        let _ = s.cas_eval(row, text, CasMode::Exact);
    }
    assert_eq!(shown_or_error(&s, 2..=4), ["4", "3 - a", "cas.sliderNameFree"]);
}

/// Review S21 F3: et svar der glideren er borte (`f(0)` gir 0), bærer den ikke videre.
#[test]
fn an_answer_without_the_slider_name_does_not_carry_it() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    eval(&mut s, 2, "f(0)");
    let _ = s.cas_eval(3, "$2 - a", CasMode::Exact);
    eval(&mut s, 4, "c := f(0)");
    let _ = s.cas_eval(5, "c - a", CasMode::Exact);
    assert_eq!(shown_or_error(&s, 2..=5), ["0", "-a", "c = 0", "-a"]);
}

/// #158: med `f(x) := a x` og «Lag glidere» er a i `h(a) := f(a) + a` både glideren i f og
/// parameteren. Den symbolske definisjonen slår dem sammen (`h(t)` ga `t^2 + t`, og
/// `Løs(h(t) = 6)` en løsning for mye), og ingenting under, heller ikke `Bytt`, kan skille dem
/// igjen. Raden gir derfor en feil, og hver rad som leser h, gir den samme. En funksjon med fri a
/// (`r(x) := f(x) + a - a x - a`) står, men bærer a-ene videre også når det symbolske svaret har
/// mistet dem (`0`): `r(t)` gir en feil, ikke 0.
#[test]
fn a_parameter_with_the_slider_name_is_never_merged_with_the_slider() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    let below = [
        "h(a) := f(a) + a",
        "h(t)",
        "Løs(h(t) = 6)",
        "Bytt(h(t); a = 3)",
        "p(x) := h(x)",
        "q(a) := f(a)",
        "q(t)",
        "r(x) := f(x) + a - a x - a",
        "r(t)",
        "r(1)",
        "Løs(r(t) = 1)",
        "$11 + 1",
        "h(1)",
        "$14 + 1",
        "Deriver(h(t))",
        "Integral(h(t); 0, 1)",
        "Nullpunkt(h)",
        "p(t)",
    ];
    for (i, text) in below.iter().enumerate() {
        let _ = s.cas_eval(i + 2, text, CasMode::Exact);
    }
    let rows = 2..=below.len() + 1;
    let free = "cas.sliderNameFree";
    let at = |a: i32| {
        let mut out = vec![free.to_owned(); below.len()];
        out[7] = format!("r(x) = {a}*x - a*x");
        out[9] = format!("{a} - a");
        out[11] = format!("{} - a", a + 1);
        // `$14` viser til en rad med feil.
        out[13] = "cas.unknownRowUnnamed".to_owned();
        out
    };
    assert_eq!(shown_or_error(&s, rows.clone()), at(2));
    // Under draingen (én gest) følger radene glideren.
    let a = slider_id(&s, 1, "a");
    s.set_slider(a, 3.0, Some(2));
    assert_eq!(shown_or_error(&s, rows.clone()), at(3));
    s.set_slider(a, 2.0, Some(2));
    assert_eq!(shown_or_error(&new_session_from(&s), rows), at(2));
    // Med et annet navn på parameteren står h, og radene under står med navnene (D15).
    eval(&mut s, 2, "h(u) := f(u) + u");
    assert_eq!(
        shown_or_error(&s, 2..=5),
        ["h(u) = 3*u", "t*a + t", "cas.ambiguousVariable", "4*t"]
    );
    // Slettes h-raden, er h ukjent i radene under (D357).
    assert!(s.cas_delete(2));
    assert_eq!(shown_or_error(&s, 2..=3), ["parse.notAFunction", "parse.notAFunction"]);
}

/// #159: `a := 5` under `f(x) := a x` med «Lag glidere» er eleven sin a, ikke glideren. Et tall
/// regnes med glidertallet (`f(1)` gir 2, `f(1) + a` gir 7), og en rad der det symbolske svaret
/// ville satt 5 inn for glideren (`Løs(x = f(1))` ga `x = 5`, `f(x)` ga `5*x`), gir en feil.
/// En funksjon som bygger på begge (`g(x) := f(x) + a`), står ikke: den symbolske definisjonen har
/// alt satt 5 inn for glideren, og `Løs(g(x) = 0)` ga `x = -1`. Rader som leser g, gir feilen.
#[test]
fn a_defined_name_with_the_slider_name_is_never_merged_with_the_slider() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    let below = [
        "a := 5",
        "f(1)",
        "Løs(x = f(1))",
        "f(1) + a",
        "f(x)",
        "g(x) := f(x) + a",
        "Løs(g(x) = 0)",
        "Integral(f(x); 0, 1)",
        "b := f(1)",
        "b + a",
    ];
    for (i, text) in below.iter().enumerate() {
        let _ = s.cas_eval(i + 2, text, CasMode::Exact);
    }
    let rows = 2..=below.len() + 1;
    let free = "cas.sliderNameFree";
    let at_two = ["a = 5", "2", free, "7", free, free, free, "1", "b = 2", "7"];
    assert_eq!(shown_or_error(&s, rows.clone()), at_two);
    // Under draingen (én gest) følger tallene glideren.
    let a = slider_id(&s, 1, "a");
    s.set_slider(a, 3.0, Some(2));
    let at_three = ["a = 5", "3", free, "8", free, free, free, "3/2", "b = 3", "8"];
    assert_eq!(shown_or_error(&s, rows.clone()), at_three);
    s.set_slider(a, 2.0, Some(2));
    assert_eq!(shown_or_error(&new_session_from(&s), rows), at_two);
    // En annen verdi for a følges.
    eval(&mut s, 2, "a := 4");
    assert_eq!(shown_or_error(&s, 4..=5), [free, "6"]);
    // Slettes `a := 5`, er a et fritt navn igjen (D14, #154).
    assert!(s.cas_delete(2));
    assert_eq!(
        shown_or_error(&s, 2..=below.len()),
        ["2", "x = a", "a + 2", "a*x", "g(x) = 2*x + a", free, "1", "b = 2", "a + 2"]
    );
}

/// #158, #159: radene under en funksjon der glideren a er slått sammen med en parameter eller en
/// definert a, gir feilen også når funksjonsraden gjenbrukes og bare radene under regnes på nytt
/// (glideren k i en annen rad dras), og etter lagring og åpning.
#[test]
fn rows_below_a_merged_function_give_the_error_when_the_function_row_is_reused() {
    let free = "cas.sliderNameFree";
    let cases: [(&str, &[&str]); 2] = [
        ("h(a) := f(a) + a", &["h(1) + m(1)", "Bytt(h(t); a = 3) + m(1)", "Nullpunkt(h)"]),
        ("a := 5", &["g(x) := f(x) + a", "g(1) + m(1)", "Bytt(g(t); a = 3) + m(1)"]),
    ];
    for (first, below) in cases {
        let mut s = crate::common::ten_digits();
        eval(&mut s, 1, "f(x) := a x");
        make_sliders(&mut s, 1);
        eval(&mut s, 2, "m(x) := k x");
        make_sliders(&mut s, 2);
        let _ = s.cas_eval(3, first, CasMode::Exact);
        for (i, text) in below.iter().enumerate() {
            let _ = s.cas_eval(i + 4, text, CasMode::Exact);
        }
        let rows = 4..=below.len() + 3;
        let k = slider_id(&s, 2, "k");
        for value in [2.0, 3.0] {
            s.set_slider(k, value, Some(7));
            for row in rows.clone() {
                assert_eq!(
                    row_error(&s, row).as_deref(),
                    Some(free),
                    "{first}: rad {row}, k = {value}"
                );
            }
        }
        let opened = new_session_from(&s);
        assert_eq!(shown_or_error(&opened, rows.clone()), shown_or_error(&s, rows));
    }
}

/// Review S22 F1, F2: en parameter med glidernavnet slås sammen med glideren også når den ikke
/// står i kroppen (`h(a) := f(1)` ga `h(a) = a`, så `h(t)` ga t, ikke 2), og når raden eier en
/// annen glider selv (`h(a) := f(a) + k` med «Lag glidere» for k).
#[test]
fn a_parameter_with_the_slider_name_is_caught_unused_and_beside_an_own_slider() {
    let free = "cas.sliderNameFree";
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    for (row, text) in [(2, "h(a) := f(1)"), (3, "h(t)"), (4, "g(a, b) := f(b)"), (5, "g(t, 1)")] {
        let _ = s.cas_eval(row, text, CasMode::Exact);
    }
    assert_eq!(shown_or_error(&s, 2..=5), [free; 4]);
    let _ = s.cas_eval(6, "m(a) := f(a) + k", CasMode::Exact);
    let _ = s.cas_show_with(6, true, Sliders::Create);
    let _ = s.cas_eval(7, "m(t)", CasMode::Exact);
    assert_eq!(shown_or_error(&s, 6..=7), [free; 2]);
    assert_eq!(shown_or_error(&new_session_from(&s), 2..=7), [free; 6]);
}

fn shown(s: &mut Session, row: usize, on: bool) {
    let done = s.cas_show(row, on);
    assert!(matches!(done, CasResult::Ok { .. }), "vis rad {row} {on}: {done:?}");
}

fn visible(s: &Session, name: &str) -> bool {
    s.objects().into_iter().find(|o| o.name.as_deref() == Some(name)).expect(name).visible
}

/// #126: å skjule og vise en rad endrer aldri hva raden betyr. `a := 2` vist som glider, med
/// `f(x) := a x^2` under: a står skjult fordi f bygger på det, og raden tar det tilbake når den
/// vises igjen (ga `nameTaken`). Også med en annen rad som bruker a, etter sletting av en rad over,
/// etter redigering og etter lagring og åpning.
#[test]
fn hiding_and_showing_a_slider_row_keeps_what_it_means() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "7");
    eval(&mut s, 2, "a := 2");
    shown(&mut s, 2, true);
    eval(&mut s, 3, "f(x) := a x^2");
    eval(&mut s, 4, "b := a + 1");
    for _ in 0..2 {
        shown(&mut s, 2, false);
        assert!(!visible(&s, "a"));
        assert!(!s.cas_rows()[1].shown, "øyet er av");
        shown(&mut s, 2, true);
        assert!(visible(&s, "a"));
        assert!(s.cas_rows()[1].shown, "øyet er på");
        assert!(s.cas_rows()[1].object.is_some(), "raden eier glideren igjen");
        assert_eq!(shown_or_error(&s, 2..=4), ["a = 2", "f(x) = 2*x^2", "b = 3"]);
    }
    // Skjult, lagret og åpnet: raden vises igjen uten feil.
    shown(&mut s, 2, false);
    let mut opened = new_session_from(&s);
    shown(&mut opened, 2, true);
    assert_eq!(shown_or_error(&opened, 2..=4), ["a = 2", "f(x) = 2*x^2", "b = 3"]);
    // Etter sletting av raden over: rad 1 er gliderraden.
    assert!(s.cas_delete(1));
    shown(&mut s, 1, true);
    assert!(visible(&s, "a"));
    shown(&mut s, 1, false);
    shown(&mut s, 1, true);
    assert_eq!(shown_or_error(&s, 1..=3), ["a = 2", "f(x) = 2*x^2", "b = 3"]);
    // Raden redigeres etterpå: f og b følger.
    eval(&mut s, 1, "a := 3");
    assert_eq!(shown_or_error(&s, 1..=3), ["a = 3", "f(x) = 3*x^2", "b = 4"]);
    shown(&mut s, 1, false);
    eval(&mut s, 1, "a := 4");
    shown(&mut s, 1, true);
    assert_eq!(shown_or_error(&s, 1..=3), ["a = 4", "f(x) = 4*x^2", "b = 5"]);
    // Den skjulte raden slettes: f og b står med a udefinert, som når den vises (D384), og angre
    // gir alt tilbake.
    let mut seen = new_session_from(&s);
    assert!(seen.cas_delete(1));
    let left = ["f(x) = a*x^2", "b = a + 1"];
    assert_eq!(shown_or_error(&seen, 1..=2), left, "vist");
    assert!(seen.construction().find("f").is_none(), "grafen er borte");
    shown(&mut s, 1, false);
    let before = shown_or_error(&s, 1..=3);
    assert!(s.cas_delete(1));
    assert_eq!(shown_or_error(&s, 1..=2), left, "skjult");
    s.undo();
    assert_eq!(shown_or_error(&s, 1..=3), before);
    assert!(!s.cas_rows()[0].shown);
    shown(&mut s, 1, true);
    assert!(visible(&s, "a"));
    // Raden gjøres om til et deloppgavemerke og tilbake mens a er skjult.
    shown(&mut s, 1, false);
    eval(&mut s, 1, "b)");
    eval(&mut s, 1, "a := 4");
    shown(&mut s, 1, true);
    assert_eq!(shown_or_error(&s, 1..=3), ["a = 4", "f(x) = 4*x^2", "b = 5"]);
    assert!(visible(&s, "a"));
}

/// #126 med «Lag glidere»: å skjule og vise funksjonsraden beholder gliderne og svaret.
#[test]
fn hiding_and_showing_a_row_with_own_sliders_keeps_them() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x^2");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    eval(&mut s, 2, "f(1)");
    shown(&mut s, 1, false);
    shown(&mut s, 1, true);
    assert_eq!(values(&s, 1), [("a".to_owned(), 2.0)]);
    assert_eq!(shown_or_error(&s, 1..=2), ["f(x) = a*x^2", "2"]);
}

/// #162: med `f(x) := a x` og «Lag glidere» er `f(0)` 0 uansett glidertall, så parameteren a i
/// `h(a) := f(0) + a` slås ikke sammen med noen glider: raden regnes (`h(a) = a`), og radene som
/// bruker h, også. Tilfellene der glideren står igjen (#158, review S22 F1), gir fortsatt feilen.
#[test]
fn a_parameter_with_the_slider_name_stands_when_the_slider_drops_out() {
    let free = "cas.sliderNameFree";
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    set(&mut s, 1, "a", 2.0);
    let below = [
        "h(a) := f(0) + a",
        "h(3)",
        "h(t)",
        "g(a) := f(1) - f(1) + a^2",
        "g(3)",
        "k(a) := f(1) + a",
        "m(a) := f(a - a) + a",
        "q(a) := f(0)",
        "q(5)",
    ];
    for (i, text) in below.iter().enumerate() {
        let _ = s.cas_eval(i + 2, text, CasMode::Exact);
    }
    let rows = 2..=below.len() + 1;
    let at_two = ["h(a) = a", "3", "t", "g(a) = a^2", "9", free, "m(a) = a", "q(a) = 0", "0"];
    assert_eq!(shown_or_error(&s, rows.clone()), at_two);
    // Under draingen og etter lagring og åpning er det det samme.
    s.set_slider(slider_id(&s, 1, "a"), 3.0, Some(2));
    assert_eq!(shown_or_error(&s, rows.clone()), at_two);
    assert_eq!(shown_or_error(&new_session_from(&s), rows), at_two);
    // Skrives raden om så glideren står igjen, gir den feilen.
    eval(&mut s, 2, "h(a) := f(1) + a");
    assert_eq!(shown_or_error(&s, 2..=4), [free; 3]);
}

/// #162, review: glideren faller bare bort når det er bevist. Kommer den gjennom `$n`, et navn
/// uten glidertall, en blandet funksjon eller en definert a (#159), gir raden og radene under
/// fortsatt feilen. En glider raden eier selv, står ved siden av.
#[test]
fn a_parameter_with_the_slider_name_is_merged_unless_the_slider_provably_drops_out() {
    let free = "cas.sliderNameFree";
    let cases: [(&[&str], &[&str]); 5] = [
        (&["f(x)", "h(a) := $2 + a", "h(t)", "h(3)"], &["a*x", free, free, free]),
        (&["d := f(x) + 1", "h(a) := d + a", "h(t)", "h(3)"], &["d = a*x + 1", free, free, free]),
        (
            &["r(x) := f(x) + a - a x - a", "h(a) := r(1) + a", "h(t)", "h(3)"],
            &["r(x) = 2*x - a*x", free, free, free],
        ),
        (&["a := 5", "h(a) := f(1)", "h(t)", "h(3)"], &["a = 5", free, free, free]),
        (
            &["d(x) := f(x) + 1", "h(a) := d(0) + a", "h(t)", "h(3)"],
            &["d(x) = 2*x + 1", "h(a) = a + 1", "t + 1", "4"],
        ),
    ];
    for (below, expected) in cases {
        let mut s = crate::common::ten_digits();
        eval(&mut s, 1, "f(x) := a x");
        make_sliders(&mut s, 1);
        set(&mut s, 1, "a", 2.0);
        for (i, text) in below.iter().enumerate() {
            let _ = s.cas_eval(i + 2, text, CasMode::Exact);
        }
        assert_eq!(shown_or_error(&s, 2..=below.len() + 1), expected, "{below:?}");
    }
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    let _ = s.cas_eval(2, "m(a) := f(0) + a + k", CasMode::Exact);
    let _ = s.cas_show_with(2, true, Sliders::Create);
    let _ = s.cas_eval(3, "m(t)", CasMode::Exact);
    assert_eq!(shown_or_error(&s, 2..=3), ["m(a) = a + k", "t + k"]);
}

/// Review S30 F1: fravær av frie symboler er bevis bare når alle kall som bærer glideren, er
/// utvidet. `f'(1)`, `f''(1)`, `Integral`, `Verdi` og en funksjon av en funksjon med glideren
/// igjen gir feilen; `f(f(0))` faller bort.
#[test]
fn a_slider_is_proven_gone_only_when_every_call_carrying_it_is_expanded() {
    let free = "cas.sliderNameFree";
    let cases: [(&str, [&str; 2]); 8] = [
        ("h(a) := f'(1) + a", [free, free]),
        ("h(a) := f''(1) + a", [free, free]),
        ("h(a) := Integral(f; 0, 1) + a", [free, free]),
        ("h(a) := Integral(f(x); 0, 1) + a", [free, free]),
        ("h(a) := Deriver(f(x); x) + a", [free, free]),
        ("h(a) := Verdi(f, 1) + a", [free, free]),
        ("h(a) := f(f(1)) + a", [free, free]),
        ("h(a) := f(f(0)) + a", ["h(a) = a", "t"]),
    ];
    for (text, expected) in cases {
        let mut s = crate::common::ten_digits();
        eval(&mut s, 1, "f(x) := a x");
        make_sliders(&mut s, 1);
        set(&mut s, 1, "a", 2.0);
        let _ = s.cas_eval(2, text, CasMode::Exact);
        let _ = s.cas_eval(3, "h(t)", CasMode::Exact);
        assert_eq!(shown_or_error(&s, 2..=3), expected, "{text}");
    }
}

/// Review S30 F3 (#126): en rad med to skjæringspunkter der noe bygger på det ene. Å skjule
/// raden skjuler begge punktene; øyet på viser begge igjen.
#[test]
fn showing_a_hidden_row_again_shows_every_object_it_hid() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := x^2");
    eval(&mut s, 2, "g(x) := 4");
    let before: Vec<u64> = s.objects().into_iter().map(|o| o.id).collect();
    eval(&mut s, 3, "Skjæring(f, g)");
    if !s.cas_rows()[2].shown {
        shown(&mut s, 3, true);
    }
    let points: Vec<(u64, String)> = s
        .objects()
        .into_iter()
        .filter(|o| !before.contains(&o.id))
        .map(|o| (o.id, o.name.unwrap_or_default()))
        .collect();
    assert_eq!(points.len(), 2, "{points:?}");
    eval(&mut s, 4, &format!("Linje({}, (0, 0))", points[0].1));
    let seen = |s: &Session| -> Vec<bool> {
        let objects = s.objects();
        points.iter().map(|(id, _)| objects.iter().any(|o| o.id == *id && o.visible)).collect()
    };
    assert_eq!(seen(&s), [true, true]);
    shown(&mut s, 3, false);
    assert_eq!(seen(&s), [false, false]);
    assert!(!s.cas_rows()[2].shown);
    shown(&mut s, 3, true);
    assert_eq!(seen(&s), [true, true]);
    assert!(s.cas_rows()[2].shown);
}

/// #182: et skjæringspunkt eleven selv har skjult, står skjult når raden skjules og vises igjen,
/// både når objektene lages på nytt og når de blir stående fordi noe bygger på dem, og etter at
/// dokumentet er lagret mens raden var skjult.
#[test]
fn a_point_hidden_by_the_student_stays_hidden_when_the_row_is_shown_again() {
    let see = |s: &mut Session, id: u64, visible: bool| {
        let patch = ObjectPatch { visible: Some(visible), ..Default::default() };
        s.update_objects(&[id], &patch);
    };
    for built_on in [false, true] {
        let mut s = crate::common::ten_digits();
        eval(&mut s, 1, "f(x) := x^2");
        eval(&mut s, 2, "g(x) := 4");
        eval(&mut s, 3, "Skjæring(f, g)");
        if !s.cas_rows()[2].shown {
            shown(&mut s, 3, true);
        }
        let points = |s: &Session| -> Vec<(u64, String, bool)> {
            s.objects()
                .into_iter()
                .filter(|o| o.kind == setika_api::ObjectKind::Point)
                .map(|o| (o.id, o.name.unwrap_or_default(), o.visible))
                .collect()
        };
        let made = points(&s);
        assert_eq!(made.len(), 2, "{made:?}");
        if built_on {
            eval(&mut s, 4, &format!("Linje({}, (0, 0))", made[0].1));
        }
        see(&mut s, made[1].0, false);
        let seen = |s: &Session| points(s).into_iter().map(|p| p.2).collect::<Vec<_>>();
        for _ in 0..2 {
            shown(&mut s, 3, false);
            assert!(!seen(&s).contains(&true));
            // Også etter lagring og åpning mens raden er skjult.
            let file = s.to_document().unwrap();
            s = crate::common::ten_digits();
            s.load_document(&file).unwrap();
            shown(&mut s, 3, true);
            assert_eq!(seen(&s), [true, false], "bygget på: {built_on}");
        }
        // Eleven viser det igjen selv: da følger det raden.
        let second = points(&s)[1].0;
        see(&mut s, second, true);
        shown(&mut s, 3, false);
        shown(&mut s, 3, true);
        assert_eq!(seen(&s), [true, true]);
    }
}

/// #224: siden eleven skjulte, er den samme når mangekanten vises igjen, også når en egen rad
/// har laget en av de andre sidene mens raden var skjult, og etter lagring.
#[test]
fn the_hidden_side_of_a_polygon_is_the_same_side_when_another_row_made_one_of_them() {
    let ends = |s: &Session, id: u64| {
        let c = s.construction();
        let Some(setika_geo::Definition::Segment { a, b }) =
            c.get(setika_geo::ObjectId(id)).map(|o| &o.definition)
        else {
            return String::new();
        };
        let mut names = [*a, *b].map(|p| c.get(p).unwrap().name.clone());
        names.sort();
        names.concat()
    };
    let sides = |s: &Session| -> Vec<(String, bool, u64)> {
        let mut sides: Vec<_> = s
            .objects()
            .into_iter()
            .filter(|o| o.kind == setika_api::ObjectKind::Segment)
            .map(|o| (ends(s, o.id), o.visible, o.id))
            .collect();
        sides.sort();
        sides
    };
    for hidden in ["AB", "AC", "BC"] {
        for save in [false, true] {
            let mut s = crate::common::ten_digits();
            for (row, text) in
                ["A = (0, 0)", "B = (4, 0)", "C = (0, 3)", "Mangekant(A, B, C)"].iter().enumerate()
            {
                eval(&mut s, row + 1, text);
            }
            if !s.cas_rows()[3].shown {
                shown(&mut s, 4, true);
            }
            let side = sides(&s).into_iter().find(|side| side.0 == hidden).unwrap().2;
            let patch = ObjectPatch { visible: Some(false), ..Default::default() };
            s.update_objects(&[side], &patch);
            shown(&mut s, 4, false);
            eval(&mut s, 5, "Linjestykke(A, B)");
            if !s.cas_rows()[4].shown {
                shown(&mut s, 5, true);
            }
            if save {
                let file = s.to_document().unwrap();
                s = crate::common::ten_digits();
                s.load_document(&file).unwrap();
            }
            shown(&mut s, 4, true);
            for (name, visible, id) in sides(&s) {
                // Linjestykket AB har sin egen rad og er synlig.
                let own = s.cas_rows()[4].object == Some(id);
                assert_eq!(visible, name != hidden || own, "{hidden} {save}: {name}");
            }
        }
    }
}

/// #181: en funksjon under en «Lag glidere»-rad som er udefinert for glidertallene
/// (`f(1)/f(1) + t` ved a = 0), gir samme svar som med en global glider: definisjonen og radene
/// som bruker den, gir feilen, ikke et tall der `a/a` er forkortet til 1. Dras glideren videre,
/// kommer svarene tilbake.
#[test]
fn a_function_undefined_for_the_slider_values_gives_the_error_below() {
    let below = [
        "u(t) := f(1)/f(1) + t",
        "u(3)",
        "v(x) := f(x)/f(x)",
        "v(2)",
        "w(t) := f(1)^0 + t",
        "w(2)",
        "b := u(1)",
        "f(1)/f(1) + 3",
        // Rader som leser u uten å være tall, gir også feilen, ikke det forkortede `t + 1`.
        "u(t)",
        "u'(t)",
        "Løs(u(x) = 4)",
        "k(t) := u(t) + 1",
        "k(3)",
        "k(t)",
    ];
    let answers = |s: &Session, first: usize| -> Vec<(String, Option<String>)> {
        s.cas_rows()[first..first + below.len()]
            .iter()
            .enumerate()
            .map(|(i, r)| {
                // Radglidere viser `1*x/(1*x)` der den globale viser `x/x` (ikke #181), og `Løs`
                // står med navnet a (D15).
                let text = match i {
                    2 | 10 => String::new(),
                    _ => r.output.clone().map(|o| o.text).unwrap_or_default(),
                };
                (text, r.error.clone().map(|e| e.code))
            })
            .collect()
    };
    let global = |a: f64| {
        let mut g = crate::common::ten_digits();
        eval(&mut g, 1, &format!("a := {a}"));
        eval(&mut g, 2, "f(x) := a x");
        for (i, text) in below.iter().enumerate() {
            let _ = g.cas_eval(i + 3, text, CasMode::Exact);
        }
        answers(&g, 2)
    };
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    let a = slider_id(&s, 1, "a");
    s.set_slider(a, 1.0, None);
    for (i, text) in below.iter().enumerate() {
        let _ = s.cas_eval(i + 2, text, CasMode::Exact);
    }
    assert_eq!(answers(&s, 1), global(1.0), "a = 1");
    // Under draingen (én gest) til 0, forbi og tilbake.
    for v in [0.0, 2.0, 0.0, 1.0] {
        s.set_slider(a, v, Some(3));
        assert_eq!(answers(&s, 1), global(v), "a = {v}");
    }
    // Rett etter glideren settes, uten gest.
    set(&mut s, 1, "a", 0.0);
    let zero = answers(&s, 1);
    assert_eq!(zero, global(0.0));
    assert_eq!(zero[1].1.as_deref(), Some("cas.undefinedAt"), "{zero:?}");
    for row in 9..=13 {
        assert!(s.cas_rows()[row].error.is_some(), "rad {}: {:?}", row + 1, zero[row - 1]);
    }
    // Raden skjules: svarene står.
    assert!(matches!(s.cas_show(2, false), CasResult::Ok { .. }));
    assert_eq!(answers(&s, 1), zero);
    // Raden skrives om: radene under følger den nye definisjonen.
    eval(&mut s, 2, "u(t) := f(1) + t");
    assert_eq!(output(&s, 3), "3");
    assert_eq!(output(&s, 10), "t + a");
    assert_eq!(output(&s, 11), "u'(t) = 1");
    // Raden slettes: u er et ukjent navn for radene under, ikke den gamle definisjonen.
    set(&mut s, 1, "a", 0.0);
    eval(&mut s, 2, "u(t) := f(1)/f(1) + t");
    assert!(s.cas_delete(2));
    let after = &s.cas_rows()[1];
    assert_eq!(after.input, "u(3)");
    assert_eq!(after.error.as_ref().map(|e| e.code.as_str()), Some("parse.notAFunction"));
}

/// Review S33: et `Bytt` av glideren regnes med verdien eleven valgte, også gjennom en annen
/// funksjon (F2), og et `Bytt` av et annet navn slår ikke av feilen fra glidertallene (F1).
#[test]
fn a_substitute_of_the_slider_uses_the_chosen_value_and_another_substitute_keeps_the_error() {
    let below = [
        "u(t) := 1/f(1) + t",
        "Bytt(u(3); a = 2)",
        "Bytt(u(3); a = 0)",
        "g(t) := u(t) + 1",
        "Bytt(g(3); a = 2)",
        "v(t) := f(1)/f(1) + t + Bytt(b; b = 1)",
        "v(3)",
        "w(t) := f(1)/f(1) + t",
        "Bytt(w(3); a = 2)",
    ];
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    for (i, text) in below.iter().enumerate() {
        let _ = s.cas_eval(i + 2, text, CasMode::Exact);
    }
    let answer = |s: &Session, row: usize| {
        let r = &s.cas_rows()[row - 1];
        match &r.error {
            Some(e) => e.code.clone(),
            None => r.output.clone().map(|o| o.text).unwrap_or_default(),
        }
    };
    for (v, v3) in [(1.0, "5"), (0.0, "cas.undefined")] {
        set(&mut s, 1, "a", v);
        let got: Vec<String> = [3, 4, 6, 8, 10].iter().map(|&r| answer(&s, r)).collect();
        assert_eq!(got, ["7/2", "cas.undefinedAt", "9/2", v3, "4"], "a = {v}");
    }
}

/// #188: en parameter skygger for et navn utenfor, også under en «Lag glidere»-rad: en funksjon
/// over (`u`, `f`) og glideren (`a`). Svarene er de samme som med en global glider.
#[test]
fn a_parameter_shadows_a_function_or_slider_with_the_same_name() {
    let below = [
        "u(t) := f(1)/f(1) + t",
        "g(u) := u + 1",
        "g(2)",
        "m(u, a) := u a",
        "m(2, 3)",
        "q(f) := f + 1",
        "q(2)",
        "n(u, f) := u + f",
        "v(t) := f(1) + t",
        "p(v) := v^2",
        "p(3)",
    ];
    let answer = |s: &Session, row: usize| {
        let r = &s.cas_rows()[row - 1];
        match &r.error {
            Some(e) => e.code.clone(),
            None => r.output.clone().map(|o| o.text).unwrap_or_default(),
        }
    };
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    for (i, text) in below.iter().enumerate() {
        eval(&mut s, i + 2, text);
    }
    let rows = [3, 4, 5, 6, 7, 8, 9, 11, 12];
    let expected = [
        "g(u) = u + 1",
        "3",
        "m(u, a) = u*a",
        "6",
        "q(f) = f + 1",
        "3",
        "n(u, f) = u + f",
        "p(v) = v^2",
        "9",
    ];
    // Glideren på 0 (u feiler), dratt bort fra 0 og tilbake.
    for v in [0.0, 2.0, 0.0] {
        set(&mut s, 1, "a", v);
        let got: Vec<String> = rows.iter().map(|&r| answer(&s, r)).collect();
        assert_eq!(got, expected, "a = {v}");
    }
    // Raden redigeres: en annen parameter, så er u funksjonen igjen (og gir feilen ved a = 0).
    eval(&mut s, 3, "g(s) := u(s) + 1");
    assert_eq!(answer(&s, 4), "cas.undefinedAt");
    set(&mut s, 1, "a", 2.0);
    assert_eq!(answer(&s, 4), "4");
    eval(&mut s, 3, "g(u) := u + 1");
    assert_eq!(answer(&s, 4), "3");
    // Funksjonen u slettes: parameteren er den samme.
    assert!(s.cas_delete(2));
    assert_eq!(answer(&s, 2), "g(u) = u + 1");
    assert_eq!(answer(&s, 3), "3");
}

fn answer_or_error(s: &Session, row: usize) -> String {
    let r = &s.cas_rows()[row - 1];
    match &r.error {
        Some(e) => e.code.clone(),
        None => r.output.clone().map(|o| o.text).unwrap_or_default(),
    }
}

/// #189 (eierens valg 2026-12-25): en rad som står med navnene (D14, D15), er udefinert når
/// glidertallene gjør den udefinert. Det som bare er udefinert i enkeltpunkter for x, gir svaret.
#[test]
fn a_row_with_the_names_is_undefined_where_the_slider_values_make_it_undefined() {
    let below = [
        "f(x)/f(x)",
        "f(x)/x",
        "f(x)",
        "Deriver(f(x)/f(x))",
        "1/f(x)",
        "f(x) - f(x)",
        "Løs(f(x) = 0)",
        "b := f(x)/f(x)",
    ];
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    for (i, text) in below.iter().enumerate() {
        eval(&mut s, i + 2, text);
    }
    let got = |s: &Session| (2..=9).map(|r| answer_or_error(s, r)).collect::<Vec<_>>();
    let defined = ["1", "a", "a*x", "0", "1/(a*x)", "0"];
    for v in [1.0, 0.0, 2.0, 0.0, -1.0] {
        set(&mut s, 1, "a", v);
        let now = got(&s);
        match v == 0.0 {
            true => assert_eq!(
                now[..6],
                ["cas.undefined", "a", "a*x", "cas.undefined", "cas.undefined", "0"],
                "a = 0"
            ),
            false => assert_eq!(now[..6], defined, "a = {v}"),
        }
        assert_eq!(now[7].starts_with("cas."), v == 0.0, "b, a = {v}: {now:?}");
        assert!(!now[6].starts_with("cas."), "Løs, a = {v}: {now:?}");
    }
    // Under draingen (én gest) til 0 og tilbake.
    let a = slider_id(&s, 1, "a");
    s.set_slider(a, 0.0, Some(7));
    assert_eq!(answer_or_error(&s, 2), "cas.undefined");
    s.set_slider(a, 3.0, Some(7));
    assert_eq!(answer_or_error(&s, 2), "1");
    // Raden redigeres: definert også ved a = 0.
    set(&mut s, 1, "a", 0.0);
    eval(&mut s, 2, "f(x)/x");
    assert_eq!(answer_or_error(&s, 2), "a");
    eval(&mut s, 2, "f(x)/f(x)");
    assert_eq!(answer_or_error(&s, 2), "cas.undefined");
    // Funksjonen slettes: f er et ukjent navn, ikke den gamle definisjonen.
    assert!(s.cas_delete(1));
    assert_ne!(answer_or_error(&s, 1), "cas.undefined");
    assert_eq!(s.cas_rows()[0].input, "f(x)/f(x)");
}

/// #190: et `Bytt` av glideren i én del av raden skjuler ikke 0/0 i resten.
#[test]
fn a_substitute_in_one_part_of_the_row_does_not_hide_the_rest() {
    let below = [
        "u(t) := f(1)/f(1) + t + Bytt(f(1); a = 2)",
        "u(3)",
        "Bytt(u(3); a = 2)",
        "u(3) + Bytt(u(3); a = 2)",
        "f(x)/f(x) + Bytt(f(1); a = 2)",
        "f(1)/f(1) + Bytt(f(1); a = 2)",
        "w(t) := f(1) + t + Bytt(f(1); a = 2)",
        "w(3)",
    ];
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    for (i, text) in below.iter().enumerate() {
        eval(&mut s, i + 2, text);
    }
    let got = |s: &Session| (2..=9).map(|r| answer_or_error(s, r)).collect::<Vec<_>>();
    let undefined = "cas.undefined";
    let at = "cas.undefinedAt";
    for v in [1.0, 0.0, 2.0, 0.0] {
        set(&mut s, 1, "a", v);
        let expected: Vec<String> = match v == 0.0 {
            true => vec![
                undefined.into(),
                // Som i #181: «ikke definert for t = 3».
                at.into(),
                "6".into(),
                at.into(),
                undefined.into(),
                undefined.into(),
                "w(t) = t + a + 2".into(),
                "a + 5".into(),
            ],
            false => vec![
                // Raden står med glideren som navn, så kravet a ≠ 0 står også (D345, #285).
                "u(t) = a*1/(a*1) + t + 2".into(),
                "6".into(),
                "6".into(),
                "12".into(),
                "3".into(),
                "3".into(),
                // Med et `Bytt` står raden med navnene, som før.
                "w(t) = t + a + 2".into(),
                "a + 5".into(),
            ],
        };
        assert_eq!(got(&s), expected, "a = {v}");
    }
    // Raden redigeres: uten 0/0 står definisjonen, og u(3) følger den.
    eval(&mut s, 2, "u(t) := f(1) + t + Bytt(f(1); a = 2)");
    assert_eq!(answer_or_error(&s, 3), "a + 5");
    eval(&mut s, 2, "u(t) := f(1)/f(1) + t + Bytt(f(1); a = 2)");
    assert_eq!(answer_or_error(&s, 3), at);
    let error = s.cas_rows()[2].error.clone().unwrap();
    assert!(!format!("{:?}", error.params).contains("bytt"), "{error:?}");
    // Definisjonen slettes: u er et ukjent navn for radene under.
    assert!(s.cas_delete(2));
    assert_eq!(s.cas_rows()[1].input, "u(3)");
    assert_eq!(s.cas_rows()[1].error.as_ref().map(|e| e.code.as_str()), Some("parse.notAFunction"));
}

/// Review S36 F1: hvert `Bytt` beholder sin egen verdi når resten regnes med glidertallene.
#[test]
fn each_substitute_keeps_its_own_value_in_the_check() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "1/(f(x) + Bytt(f(1); a = 2) - Bytt(f(1); a = 1))");
    eval(&mut s, 3, "1/(f(x) + Bytt(f(1); a = 0))");
    for v in [0.0, 1.0, 0.0] {
        set(&mut s, 1, "a", v);
        assert_eq!(answer_or_error(&s, 2), "g(x) = 1/(a*x + 1)", "a = {v}");
        let third = answer_or_error(&s, 3);
        assert_eq!(third == "cas.undefined", v == 0.0, "a = {v}: {third}");
    }
    // Raden redigeres: bytte til 1 gir en nevner som ikke er null.
    eval(&mut s, 3, "1/(f(x) + Bytt(f(1); a = 1))");
    assert!(answer_or_error(&s, 3).ends_with("1/(a*x + 1)"));
}

/// Review S36 F2: `$n` med svaret fra en rad som bygger på glideren, regnes med glidertallene i
/// kontrollen fra #189.
#[test]
fn a_row_reference_keeps_the_slider_values_in_the_check() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "f(x)");
    eval(&mut s, 3, "$2/$2");
    for (v, shown) in [(0.0, "cas.undefined"), (2.0, "1"), (0.0, "cas.undefined")] {
        set(&mut s, 1, "a", v);
        assert_eq!(answer_or_error(&s, 3), shown, "a = {v}");
    }
    // Rad 2 redigeres: definert også ved a = 0.
    eval(&mut s, 2, "f(x) + 1");
    assert_eq!(answer_or_error(&s, 3), "1");
    eval(&mut s, 2, "f(x)");
    assert_eq!(answer_or_error(&s, 3), "cas.undefined");
    // Glideren slettes med raden sin: a er et fritt navn, og a x/(a x) er 1.
    assert!(s.cas_delete(1));
    assert_ne!(answer_or_error(&s, 2), "cas.undefined");
}

/// #192: et `Bytt` som gir et uttrykk (ikke et tall), regnes med uttrykket i kontrollen fra #189,
/// så en nevner som blir null med glidertallene, gir feilen.
#[test]
fn a_substitute_with_an_expression_keeps_its_expression_in_the_check() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "1/(f(x) + Bytt(f(x); a = 1))");
    eval(&mut s, 3, "1/(f(x) + Bytt(f(x); a = 1) - Bytt(f(x); a = 2) + Bytt(f(x); a = 2))");
    eval(&mut s, 4, "f(x)");
    eval(&mut s, 5, "1/($4 + Bytt($4; a = 1))");
    eval(&mut s, 6, "1/(f(x) + Bytt(f(x); a = 2))");
    for v in [1, -1, 2, -1, -2] {
        set(&mut s, 1, "a", f64::from(v));
        for row in [2, 3, 5] {
            let got = answer_or_error(&s, row);
            assert_eq!(got == "cas.undefined", v == -1, "rad {row}, a = {v}: {got}");
        }
        let got = answer_or_error(&s, 6);
        assert_eq!(got == "cas.undefined", v == -2, "rad 6, a = {v}: {got}");
    }
    // Raden redigeres: bytte til 2 gir ingen nullnevner ved a = -1.
    set(&mut s, 1, "a", -1.0);
    eval(&mut s, 2, "1/(f(x) + Bytt(f(x); a = 2))");
    assert_ne!(answer_or_error(&s, 2), "cas.undefined");
    eval(&mut s, 2, "1/(f(x) + Bytt(f(x); a = 1))");
    assert_eq!(answer_or_error(&s, 2), "cas.undefined");
    let error = s.cas_rows()[1].error.clone().unwrap();
    assert!(!format!("{:?}", error.params).contains("bytt"), "{error:?}");
    assert!(!format!("{:?}", error.params).contains("_r"), "{error:?}");
}

/// #192: et `Bytt` av én av to glidere har den andre igjen i svaret, og den regnes med sitt tall.
/// I en definisjon skygger parameteren for et navn over (#188), også inne i `Bytt`.
#[test]
fn a_substitute_of_one_of_two_sliders_keeps_the_other_in_the_check() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "t := 5");
    eval(&mut s, 2, "p(x) := b x + c");
    make_sliders(&mut s, 2);
    eval(&mut s, 3, "1/(p(x) - Bytt(p(x); b = 1))");
    eval(&mut s, 4, "u(t) := 1/(p(t) - Bytt(p(t); b = 1))");
    eval(&mut s, 5, "u(3)");
    eval(&mut s, 6, "1/(p(x) - Bytt(p(x); b = 1, c = 0))");
    for (b, cv) in [(2.0, 1.0), (1.0, 1.0), (1.0, 0.0), (3.0, 0.0)] {
        set(&mut s, 2, "b", b);
        set(&mut s, 2, "c", cv);
        let got: Vec<String> = (3..=6).map(|r| answer_or_error(&s, r)).collect();
        let undefined = |yes: bool| yes == got.iter().all(|g| g.starts_with("cas.undefined"));
        match (b, cv) {
            (1.0, 0.0) => assert!(undefined(true), "b = {b}, c = {cv}: {got:?}"),
            (1.0, _) => {
                assert!(got[..3].iter().all(|g| g.starts_with("cas.undefined")), "{got:?}");
                assert!(!got[3].starts_with("cas."), "{got:?}");
            }
            _ => assert!(got.iter().all(|g| !g.starts_with("cas.")), "b = {b}, c = {cv}: {got:?}"),
        }
    }
    // Byttet slettes fra raden: 1/p(x) er definert ved b = 1.
    set(&mut s, 2, "b", 1.0);
    eval(&mut s, 3, "1/p(x)");
    assert!(!answer_or_error(&s, 3).starts_with("cas."));
}

/// #193: `$n` bærer glideren fra raden den kom fra, også når en annen rad over har en glider med
/// samme navn.
#[test]
fn a_row_reference_keeps_its_own_slider_when_another_row_has_one_with_the_same_name() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 2);
    eval(&mut s, 3, "f(x)");
    eval(&mut s, 4, "$3/$3");
    eval(&mut s, 5, "g(x)");
    eval(&mut s, 6, "$5/$5");
    let cases = [(0.0, 2.0), (1.0, 2.0), (2.0, 0.0), (0.0, 0.0), (3.0, 3.0)];
    for (a1, a2) in cases {
        set(&mut s, 1, "a", a1);
        set(&mut s, 2, "a", a2);
        let four = answer_or_error(&s, 4);
        let six = answer_or_error(&s, 6);
        assert_eq!(four, if a1 == 0.0 { "cas.undefined" } else { "1" }, "rad 4, {a1}, {a2}");
        assert_eq!(six, if a2 == 0.0 { "cas.undefined" } else { "1" }, "rad 6, {a1}, {a2}");
    }
    // Rad 3 redigeres: definert også ved a = 0.
    set(&mut s, 1, "a", 0.0);
    eval(&mut s, 3, "f(x) + 1");
    assert_eq!(answer_or_error(&s, 4), "1");
    eval(&mut s, 3, "f(x)");
    assert_eq!(answer_or_error(&s, 4), "cas.undefined");
    // Rad 2 slettes: rad 3 (`$2/$2`) følger glideren fra rad 1.
    assert!(s.cas_delete(2));
    assert_eq!(s.cas_rows()[2].input, "$2/$2");
    assert_eq!(answer_or_error(&s, 3), "cas.undefined");
    set(&mut s, 1, "a", 2.0);
    assert_eq!(answer_or_error(&s, 3), "1");
    // Rad 2 slettes også: raden `$2` viste til, er borte.
    assert!(s.cas_delete(2));
    set(&mut s, 1, "a", 0.0);
    assert_eq!(answer_or_error(&s, 2), "cas.rowDeleted");
}

/// #193: to `$n` med hver sin glider som heter a, slås sammen i det symbolske svaret. Står a
/// ikke igjen i svaret, er det ikke sikkert, og raden gir feilen (som `f(x)/g(x)`, review S20 F2).
#[test]
fn row_references_with_two_sliders_of_the_same_name_are_not_merged() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 2);
    eval(&mut s, 3, "f(x)");
    eval(&mut s, 4, "g(x)");
    let below = [
        "$3/$4",
        "$3 - $4",
        "f(x) + g(x)",
        "$7/$7",
        "1/Bytt($3; a = 1)",
        "1/($3 + Bytt($3; a = 1))",
    ];
    for (i, text) in below.iter().enumerate() {
        eval(&mut s, i + 5, text);
    }
    let twice = "cas.sliderNameTwice";
    for (a1, a2) in [(1, 2), (0, 2), (-1, 3), (2, 0)] {
        set(&mut s, 1, "a", f64::from(a1));
        set(&mut s, 2, "a", f64::from(a2));
        let got: Vec<String> = (5..=10).map(|r| answer_or_error(&s, r)).collect();
        let first = if a2 == 0 { "cas.undefined" } else { twice };
        let last = if a1 == -1 { "cas.undefined".to_owned() } else { "j(x) = 1/(a*x + x)".into() };
        let expected = [first, "a*x - a*x^2", "a*x^2 + a*x", twice, "h(x) = 1/x", &last];
        assert_eq!(got, expected, "a = {a1}, {a2}");
    }
    // Rad 4 redigeres: med f(x) er det samme glider, og svaret står.
    set(&mut s, 2, "a", 2.0);
    eval(&mut s, 4, "f(x)");
    assert_eq!(answer_or_error(&s, 5), "1");
}

/// #193: et navn som holder et uttrykk med glideren (`k := f(x)`), regnes med glideren det bærer,
/// også når en annen rad har en glider med samme navn.
#[test]
fn a_name_holding_an_expression_keeps_its_slider_in_the_check() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 2);
    eval(&mut s, 3, "k := f(x)");
    eval(&mut s, 4, "k/k");
    for (a1, a2, shown) in [(0, 2, "cas.undefined"), (1, 0, "1"), (0, 0, "cas.undefined")] {
        set(&mut s, 1, "a", f64::from(a1));
        set(&mut s, 2, "a", f64::from(a2));
        assert_eq!(answer_or_error(&s, 4), shown, "a = {a1}, {a2}");
    }
    // Rad 3 redigeres: definert også ved a = 0.
    eval(&mut s, 3, "k := f(x) + 1");
    assert_eq!(answer_or_error(&s, 4), "1");
    eval(&mut s, 3, "k := f(x)");
    assert_eq!(answer_or_error(&s, 4), "cas.undefined");
    // Definisjonen slettes: k er et fritt navn, og k/k er 1.
    assert!(s.cas_delete(3));
    assert_eq!(answer_or_error(&s, 3), "1");
}

/// Review S37 F1, F2: navn som holder et uttrykk med hver sin glider a (`k/m`), slås sammen i det
/// symbolske svaret og gir `cas.sliderNameTwice`, også når raden har et `Bytt` av et annet navn.
#[test]
fn names_holding_two_sliders_of_the_same_name_are_not_merged() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 2);
    eval(&mut s, 3, "f(x)");
    eval(&mut s, 4, "g(x)");
    eval(&mut s, 5, "k := f(x)");
    eval(&mut s, 6, "m := g(x)");
    let below = ["k/m", "$3/$4 + Bytt(b; b = 1)", "k - m", "k/m + Bytt(m; a = 1)", "k/k"];
    for (i, text) in below.iter().enumerate() {
        eval(&mut s, i + 7, text);
    }
    let twice = "cas.sliderNameTwice";
    for (a1, a2) in [(2, 3), (1, 1), (2, 5)] {
        set(&mut s, 1, "a", f64::from(a1));
        set(&mut s, 2, "a", f64::from(a2));
        let got: Vec<String> = (7..=11).map(|r| answer_or_error(&s, r)).collect();
        assert_eq!(got[..3], [twice, twice, "a*x - a*x^2"], "a = {a1}, {a2}");
        // #194: et `Bytt` av a i én del av raden skiller ikke a-ene i `k/m`.
        assert_eq!(got[3], twice, "a = {a1}, {a2}");
        assert_eq!(got[4], "1", "a = {a1}, {a2}");
    }
    // Rad 6 redigeres til samme glider: svaret står.
    eval(&mut s, 6, "m := f(x) x");
    assert_eq!(answer_or_error(&s, 7), "1/x");
    // Rad 6 slettes: m er et fritt navn.
    assert!(s.cas_delete(6));
    assert_eq!(answer_or_error(&s, 6), "a*x/m");
}

/// Review S37 F3: et `Bytt` av én glider regnes med gliderne selve byttet bærer, også når raden
/// har en annen glider med samme navn utenfor byttet.
#[test]
fn a_substitute_keeps_its_own_sliders_when_another_row_has_one_with_the_same_name() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "p(x) := b x + c");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := c x");
    make_sliders(&mut s, 2);
    eval(&mut s, 3, "1/(Bytt(p(x); b = 0) + g(1))");
    for (c1, c2) in [(1, -1), (1, 2), (-2, 2), (0, 3)] {
        set(&mut s, 1, "c", f64::from(c1));
        set(&mut s, 2, "c", f64::from(c2));
        let got = answer_or_error(&s, 3);
        assert_eq!(got == "cas.undefined", c1 + c2 == 0, "c = {c1}, {c2}: {got}");
    }
}

/// #194: et `Bytt` av glideren gjelder bare deluttrykket det står i. Står begge a-ene inne i
/// byttet, har eleven selv satt tallet for dem.
#[test]
fn a_substitute_only_separates_the_sliders_inside_it() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 2);
    eval(&mut s, 3, "k := f(x)");
    eval(&mut s, 4, "m := g(x)");
    eval(&mut s, 5, "k/m + Bytt(m; a = 1)");
    eval(&mut s, 6, "Bytt(k/m; a = 1)");
    eval(&mut s, 7, "f(x)/g(x) + Bytt(g(x); a = 1)");
    eval(&mut s, 8, "Bytt(f(x)/g(x); a = 1)");
    set(&mut s, 1, "a", 2.0);
    set(&mut s, 2, "a", 3.0);
    let got: Vec<String> = (5..=8).map(|r| answer_or_error(&s, r)).collect();
    let twice = "cas.sliderNameTwice";
    assert_eq!(got[0], twice);
    assert_eq!(got[1], "1/x");
    assert_eq!(got[2], twice);
    assert_eq!(got[3], "1/x");
    // Byttet slettes fra raden: k/m alene gir feilen.
    eval(&mut s, 5, "k/m");
    assert_eq!(answer_or_error(&s, 5), twice);
}

/// #195: to glidere som heter a, slås bare sammen der de står i samme deluttrykk. `$3/$3 + $4/$4`
/// bruker hver sin a i hver brøk og er 2; `$7/$7` med `f(x) + g(x)` blander dem.
#[test]
fn two_sliders_of_the_same_name_in_separate_parts_give_the_answer() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 2);
    eval(&mut s, 3, "f(x)");
    eval(&mut s, 4, "g(x)");
    eval(&mut s, 5, "k := f(x)");
    eval(&mut s, 6, "m := g(x)");
    eval(&mut s, 7, "f(x) + g(x)");
    let below =
        ["$3/$3 + $4/$4", "k/k + m/m", "f(x)/f(x) + g(x)/g(x)", "$7/$7", "$3/$4", "$3/$3 + $4/$3"];
    for (i, text) in below.iter().enumerate() {
        eval(&mut s, i + 8, text);
    }
    let twice = "cas.sliderNameTwice";
    for (a1, a2) in [(2, 3), (1, 1), (0, 3), (2, 0)] {
        set(&mut s, 1, "a", f64::from(a1));
        set(&mut s, 2, "a", f64::from(a2));
        let got: Vec<String> = (8..=13).map(|r| answer_or_error(&s, r)).collect();
        let two = if a1 == 0 || a2 == 0 { "cas.undefined" } else { "2" };
        assert_eq!(got[..3], [two, two, two], "a = {a1}, {a2}");
        assert_eq!(got[3], twice, "a = {a1}, {a2}");
        let undefined_or = |yes: bool| if yes { "cas.undefined" } else { twice };
        assert_eq!(got[4], undefined_or(a2 == 0), "a = {a1}, {a2}");
        assert_eq!(got[5], undefined_or(a1 == 0), "a = {a1}, {a2}");
    }
    // Rad 4 redigeres til samme glider som rad 3: alt står.
    set(&mut s, 1, "a", 2.0);
    eval(&mut s, 4, "f(x) x");
    assert_eq!(answer_or_error(&s, 12), "1/x");
}

/// Review S38 F1: to navn som begge kolliderer (a og b), sjekkes begge før svaret får stå.
#[test]
fn every_name_with_two_sliders_is_checked() {
    let mut s = crate::common::ten_digits();
    for (row, text) in
        [(1, "f(x) := a x"), (2, "g(x) := a x^2"), (3, "h(x) := b x"), (4, "j(x) := b x^2")]
    {
        eval(&mut s, row, text);
        make_sliders(&mut s, row);
    }
    eval(&mut s, 5, "f(x)/f(x) + g(x)/g(x) + h(x)/j(x)");
    eval(&mut s, 6, "f(x)/f(x) + g(x)/g(x) + h(x)/h(x) + j(x)/j(x)");
    set(&mut s, 3, "b", 2.0);
    set(&mut s, 4, "b", 3.0);
    assert_eq!(answer_or_error(&s, 5), "cas.sliderNameTwice");
    assert_eq!(answer_or_error(&s, 6), "4");
    // Raden redigeres: uten b-ene står svaret.
    eval(&mut s, 5, "f(x)/f(x) + g(x)/g(x)");
    assert_eq!(answer_or_error(&s, 5), "2");
}

/// Review S38 F2: et `Bytt` av b skiller ikke de to a-ene inne i byttet.
#[test]
fn a_substitute_of_another_slider_keeps_two_sliders_of_the_same_name_apart() {
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "f(x) := a*b x");
    make_sliders(&mut s, 1);
    eval(&mut s, 2, "g(x) := a x^2");
    make_sliders(&mut s, 2);
    eval(&mut s, 3, "Bytt(f(x)/g(x); b = 1) + x");
    eval(&mut s, 4, "Bytt(f(x)/f(x); b = 1) + g(x)/g(x)");
    set(&mut s, 1, "a", 2.0);
    set(&mut s, 2, "a", 3.0);
    assert_eq!(answer_or_error(&s, 3), "cas.sliderNameTwice");
    let fourth = answer_or_error(&s, 4);
    assert!(fourth == "2" || fourth == "cas.sliderNameTwice", "{fourth}");
}
