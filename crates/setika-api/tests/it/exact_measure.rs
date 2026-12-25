//! Målinger på figurobjekter i CAS: eksakte når alt objektet bygger på er skrevet inn, ellers
//! numeriske.

use crate::common::{answer, make, mark, row};
use setika_api::{CasMode, CasResult, CasRowDto, Session};

/// Rader med objekter er figuren som er laget først; `line` teller fra første rad under dem.
fn below(s: &Session) -> usize {
    s.cas_rows().iter().filter(|r| r.object.is_some()).count()
}

fn eval(s: &mut Session, line: usize, text: &str, mode: CasMode) -> CasRowDto {
    let at = below(s) + line;
    row(s.cas_eval(at, text, mode))
}

/// Glideren `t = 1` og trekanten `T` med hjørnene `A = (0, 0)`, `B = (4, 0)` og `C = (t, 3)`.
fn triangle() -> Session {
    let mut s = crate::common::ten_digits();
    for text in ["t = 1", "A = (0, 0)", "B = (4, 0)", "C = (t, 3)", "T = Mangekant(A, B, C)"] {
        make(&mut s, text);
    }
    s
}

fn id(s: &Session, name: &str) -> u64 {
    s.objects().into_iter().find(|o| o.name.as_deref() == Some(name)).expect(name).id
}

#[test]
fn distance_between_written_points_is_exact() {
    let mut s = triangle();
    let r = eval(&mut s, 1, "Avstand(A, C)", CasMode::Exact);
    assert_eq!(answer(&r), "sqrt(10)");
}

#[test]
fn area_of_a_written_polygon_is_exact() {
    let mut s = triangle();
    assert_eq!(answer(&eval(&mut s, 1, "Areal(T)", CasMode::Exact)), "6");
}

/// L3-G-4: en mangekant som krysser seg selv har ikke noe areal; raden sier hvorfor i stedet for
/// å vise 0 eller et tall fra trekantene som kansellerer hverandre.
#[test]
fn area_of_a_self_crossing_polygon_is_refused_with_a_message() {
    // Under alle radene, så raden til glideren `t` ikke skrives over.
    let code = |s: &mut Session, text: &str| match s.cas_eval(
        s.cas_rows().len() + 1,
        text,
        CasMode::Exact,
    ) {
        CasResult::Error { error, .. } => error.code,
        CasResult::Ok { row } => {
            row.error.map(|e| e.code).unwrap_or_else(|| panic!("{text}: {:?}", row.output))
        }
    };
    let mut s = crate::common::ten_digits();
    for text in [
        "A = (0, 0)",
        "B = (2, 2)",
        "C = (0, 2)",
        "D = (2, 0)",
        "p = Mangekant(A, B, C, D)",
        // Asymmetrisk: lisseformelen gir 9/2, riktig fylt areal er 5,1.
        "E = (0, 0)",
        "F = (4, 3)",
        "G = (0, 3)",
        "H = (1, 0)",
        "q = Mangekant(E, F, G, H)",
        // Samme hjørner i rekkefølge uten kryss: et vanlig areal.
        "r = Mangekant(A, D, B, C)",
    ] {
        make(&mut s, text);
    }
    assert_eq!(code(&mut s, "Areal(p)"), "geo.polygonCrosses");
    assert_eq!(code(&mut s, "Areal(q)"), "geo.polygonCrosses");
    assert_eq!(code(&mut s, "Areal(Mangekant((0,0),(4,3),(0,3),(1,0)))"), "geo.polygonCrosses");
    assert_eq!(answer(&eval(&mut s, 1, "Areal(r)", CasMode::Exact)), "4");

    // Hjørner med navn: en glider og en CAS-definisjon er oppløst før kontrollen (Codex-review).
    make(&mut s, "t = 4");
    assert_eq!(code(&mut s, "Areal(Mangekant((0,0),(t,3),(0,3),(1,0)))"), "geo.polygonCrosses");
    let mut d = crate::common::ten_digits();
    eval(&mut d, 1, "u := 4", CasMode::Exact);
    assert_eq!(
        match d.cas_eval(2, "Areal(Mangekant((0,0),(u,3),(0,3),(1,0)))", CasMode::Exact) {
            CasResult::Error { error, .. } => error.code,
            CasResult::Ok { row } => row.error.map(|e| e.code).unwrap_or_default(),
        },
        "geo.polygonCrosses"
    );
    // E22: et funksjonskall i et hjørne, også med delt forskrift.
    for f in ["f(x) := 2*x", "f(x) := 2*x, x >= 0; -x, x < 0"] {
        let mut d = crate::common::ten_digits();
        eval(&mut d, 1, f, CasMode::Exact);
        let code =
            match d.cas_eval(2, "Areal(Mangekant((0,0),(f(2),3),(0,3),(1,0)))", CasMode::Exact) {
                CasResult::Error { error, .. } => error.code,
                CasResult::Ok { row } => row.error.map(|e| e.code).unwrap_or_default(),
            };
        assert_eq!(code, "geo.polygonCrosses", "{f}");
    }
}

#[test]
fn perimeter_of_a_written_polygon_is_exact() {
    let mut s = triangle();
    let r = eval(&mut s, 1, "Omkrets(T)", CasMode::Exact);
    let text = answer(&r);
    assert!(text.contains("sqrt"), "eksakt uttrykk, ikke desimaltall: {text}");
    assert!(!text.contains('.'), "{text}");
}

#[test]
fn the_slider_is_the_unknown_when_solving_for_it() {
    let mut s = triangle();
    let sides = eval(&mut s, 1, "Løs(Avstand(A, C) + Avstand(B, C) + 4 = 12; t)", CasMode::Exact);
    assert_eq!(answer(&sides), "t = 0 ∨ t = 4");
    let perimeter = eval(&mut s, 2, "Løs(Omkrets(T) = 12; t)", CasMode::Exact);
    assert_eq!(answer(&perimeter), "t = 0 ∨ t = 4");
}

#[test]
fn the_exact_measure_follows_the_slider() {
    let mut s = triangle();
    eval(&mut s, 1, "Avstand(A, C)", CasMode::Exact);
    assert!(s.set_slider(id(&s, "t"), 2.0, None));
    let moved = &s.cas_rows()[below(&s)];
    assert_eq!(answer(moved), "sqrt(13)");
}

#[test]
fn points_with_decimal_coordinates_are_measured_with_decimals() {
    let mut s = crate::common::ten_digits();
    make(&mut s, "P = (1.25, 0)");
    make(&mut s, "Q = (0, 2.5)");
    let r = eval(&mut s, 1, "Avstand(P, Q)", CasMode::Exact);
    assert_eq!(answer(&r), "2.795084972");
}

#[test]
fn a_midpoint_of_written_points_is_measured_exactly() {
    let mut s = triangle();
    make(&mut s, "M = Midtpunkt(A, C)");
    let r = eval(&mut s, 1, "Avstand(A, M)", CasMode::Exact);
    assert_eq!(answer(&r), "sqrt(10)/2");
}

#[test]
fn the_unknown_of_a_solve_row_is_not_in_the_mark() {
    let mut s = crate::common::ten_digits();
    make(&mut s, "t = 1");
    let solved = eval(&mut s, 1, "t^2 = 4", CasMode::Solve);
    assert_eq!(answer(&solved), "t = -2 ∨ t = 2");
    assert_eq!(mark(&solved), None);
}

/// E34 (1), L3-C-6: et areal fra verktøyet forklarer hvorfor det er udefinert når mangekanten
/// dras til å krysse seg selv, og mangekanten beholder verdien.
#[test]
fn the_area_tool_explains_a_polygon_dragged_to_cross_itself() {
    use setika_api::{Session, ToolClick};
    use setika_geo::GeoValue;
    let click = |s: &mut Session, tool: &str, x: f64, y: f64| {
        s.tool_click(&ToolClick {
            tool: tool.into(),
            view: "graphics".into(),
            x,
            y,
            units_per_px: 0.02,
            object: None,
            x_range: Some([-10.0, 10.0]),
        })
    };
    let mut s = Session::new();
    for (x, y) in [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0), (0.0, 0.0)] {
        click(&mut s, "polygon", x, y);
    }
    click(&mut s, "area", 1.0, 1.0);
    let d = s.construction().objects().find(|o| o.name == "D").unwrap().id.0;
    assert!(s.move_point(d, 1.0, -1.0, 0.01, None));
    let rows = s.cas_rows();
    let area = rows.iter().find(|r| r.input.contains("Areal(")).expect("arealraden");
    assert_eq!(area.error.as_ref().map(|e| e.code.as_str()), Some("geo.polygonCrosses"));
    let polygon = s.construction().objects().find(|o| o.name == "firkant1").unwrap();
    assert!(matches!(polygon.value, GeoValue::Polygon(_)));
}

/// E64 (6): avstanden fra et punkt til en sirkel er `|PM - r|`, eksakt når sirkelen er skrevet
/// inn, og også når sirkelen står rett i raden.
#[test]
fn distance_from_a_point_to_a_circle() {
    let mut s = crate::common::ten_digits();
    let rows = [
        ("Avstand((3, 4), Sirkel((0, 0), 1))", "4"),
        ("c := Sirkel((1, 1), sqrt(2))", ""),
        ("Avstand((4, 5), c)", "5 - sqrt(2)"),
        ("M := (1, 1)", ""),
        ("P := (2, 1)", ""),
        ("k := Sirkel(M, P)", ""),
        ("Avstand(k, (1, 1/2))", "1/2"),
        ("Avstand((1, 9), Sirkel(M, 3))", "5"),
        ("q: x^2 + y^2 = 4", ""),
        ("Avstand((0, 1/2), q)", "3/2"),
        // En ellipse har ingen radius; avstanden er den korteste, regnet i figuren.
        ("u: x^2/4 + y^2 = 1", ""),
        ("Avstand((0, 3), u)", "2"),
    ];
    for (text, expected) in rows {
        let r = crate::common::put(&mut s, text);
        assert_eq!(r.error.as_ref().map(|e| e.code.clone()), None, "{text}");
        if !expected.is_empty() {
            assert_eq!(answer(&r), expected, "{text}");
        }
    }
}

/// E64 (3): en måling av et punkt konstruksjonen bygger inne i raden (`Midtpunkt(A, B)`) står
/// ikke som et ekko, men med tallet i figuren, merket `≈`, og med navnet når raden har et.
#[test]
fn a_measure_of_a_point_built_in_the_row_shows_the_figure_value() {
    use setika_api::ResultSign;
    let mut s = crate::common::ten_digits();
    make(&mut s, "A = (1, 2)");
    make(&mut s, "B = (2, 5)");
    let r = eval(&mut s, 1, "Avstand(Midtpunkt(A, B), (0, 0))", CasMode::Exact);
    assert_eq!(answer(&r), "3.807886553");
    assert_eq!(r.result.first().map(|l| l.sign), Some(ResultSign::Approx));
    let r = eval(&mut s, 2, "d := Avstand(Midtpunkt(Linjestykke(A, B)), (0, 0))", CasMode::Exact);
    assert_eq!(answer(&r), "d = 3.807886553");
}

/// E93: tallet fra en slik måling kan brukes videre, også når det er avrundet (`≈` følger med).
#[test]
fn a_measure_built_in_the_row_can_be_used_below() {
    use setika_api::ResultSign;
    let mut s = crate::common::ten_digits();
    make(&mut s, "A = (1, 2)");
    make(&mut s, "B = (5, 6)");
    eval(&mut s, 1, "d := Avstand(Midtpunkt(A, B), (0, 0))", CasMode::Exact);
    let r = eval(&mut s, 2, "d + 1", CasMode::Exact);
    assert_eq!(answer(&r), "6");
    // Målt i flyttall: eksakt kan ikke fastslås, så svaret under er merket ≈ (R2).
    assert_eq!(r.result.first().map(|l| l.sign), Some(ResultSign::Approx));
    make(&mut s, "P = (4, 7)");
    eval(&mut s, 3, "g := Avstand(Midtpunkt(A, P), (0, 0))", CasMode::Exact);
    let r = eval(&mut s, 4, "g + 1", CasMode::Exact);
    assert_eq!(answer(&r), "6.14781507");
    assert_eq!(r.result.first().map(|l| l.sign), Some(ResultSign::Approx));
    // Et mål som er 1 + 1/(8·10^16) i flyttall, er ikke eksakt 1 i radene under.
    make(&mut s, "C = (1, 0)");
    make(&mut s, "D = (1, 1/100000000)");
    eval(&mut s, 5, "h := Avstand(Midtpunkt(C, D), (0, 0))", CasMode::Exact);
    let r = eval(&mut s, 6, "h - 1", CasMode::Exact);
    assert_eq!(r.result.first().map(|l| l.sign), Some(ResultSign::Approx), "{}", answer(&r));
}

/// E64 (3): bare mål som er tall, får tallet fra figuren; et ja/nei-svar blir ikke `0`.
#[test]
fn a_yes_no_question_built_in_the_row_is_not_shown_as_a_number() {
    let mut s = crate::common::ten_digits();
    make(&mut s, "A = (1, 2)");
    make(&mut s, "B = (2, 5)");
    let r =
        eval(&mut s, 1, "ErParallell(Linje(Midtpunkt(A, B), (0, 0)), Linje(A, B))", CasMode::Exact);
    assert_ne!(answer(&r), "0");
    let r = eval(&mut s, 2, "Areal(Mangekant(Midtpunkt(A, B), (0, 0), (1, 0)))", CasMode::Exact);
    assert_eq!(answer(&r), "1.75");
}

/// #106: målet av en sirkel, mangekant eller kule skrevet rett inn er eksakt, som for et objekt
/// med navn, og påstår ikke at det bygger på tilnærmede verdier. Desimaltallet er den andre
/// svarformen, og radene under regner med det eksakte.
#[test]
fn a_measure_of_a_figure_written_in_the_row_is_exact() {
    use setika_api::ResultSign;
    let mut s = Session::new();
    let mut line = 0;
    let mut eval = |s: &mut Session, text: &str, mode: CasMode| {
        line += 1;
        row(s.cas_eval(line, text, mode))
    };
    for (text, want) in [
        ("Omkrets(Sirkel((0, 0), 1/2))", "π"),
        ("Areal(Sirkel((0, 0), 1/2))", "π/4"),
        ("Radius(Sirkel((1, 1), sqrt(2)))", "sqrt(2)"),
        ("Areal(Sirkel((1, 2), sqrt(2)))", "2*π"),
        ("Omkrets(Mangekant((0, 0), (1, 0), (0, 1)))", "2 + sqrt(2)"),
        ("c := Omkrets(Sirkel((0, 0), 1/2))", "c = π"),
        ("c + 1", "1 + π"),
    ] {
        let r = eval(&mut s, text, CasMode::Exact);
        assert_eq!(answer(&r), want, "{text}");
        assert_ne!(r.result.first().map(|l| l.sign), Some(ResultSign::Approx), "{text}");
        assert!(r.form.as_ref().and_then(|f| f.reason.as_ref()).is_none(), "{text}: {:?}", r.form);
    }
    // Regnet numerisk står desimaltallet, uten påstanden om tilnærmede verdier.
    let r = eval(&mut s, "Omkrets(Sirkel((0, 0), 1/2))", CasMode::Numeric);
    assert_eq!(answer(&r), "3.142");
    assert!(r.form.as_ref().and_then(|f| f.reason.as_ref()).is_none(), "{:?}", r.form);
    // Volumet av en kule i rommet.
    let mut s = Session::new();
    s.set_surface(setika_api::SurfaceKind::Space);
    let r = row(s.cas_eval(1, "Volum(Kule((0, 0, 0), 2))", CasMode::Exact));
    assert_eq!(answer(&r), "32*π/3");
}
