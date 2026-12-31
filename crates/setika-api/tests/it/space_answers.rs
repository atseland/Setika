//! Svaret CAS-raden gir for en figur i rommet: målene, og objektene med navn.

use crate::common::{code, put, put_at, session_on};
use setika_api::{CasRowDto, ResultSign, Session, SurfaceKind};

fn space(rows: &[&str]) -> Session {
    let mut s = session_on(SurfaceKind::Space);
    for text in rows {
        put(&mut s, text);
    }
    s
}

/// Det siste raden svarer: feilen, eller linjene med tegnet foran.
fn told(row: &CasRowDto) -> String {
    if let Some(code) = code(row) {
        return code.to_owned();
    }
    let sign = |s: &ResultSign| match s {
        ResultSign::Approx => "≈",
        ResultSign::Equals => "=",
        _ => "→",
    };
    let lines: Vec<String> =
        row.result.iter().map(|l| format!("{} {}", sign(&l.sign), l.value.text)).collect();
    lines.join(" | ")
}

fn last(rows: &[&str]) -> String {
    let (text, above) = rows.split_last().expect("en rad");
    told(&put(&mut space(above), text))
}

fn note(rows: &[&str]) -> Option<String> {
    let (text, above) = rows.split_last().expect("en rad");
    put(&mut space(above), text).note.map(|n| n.code)
}

/// R3: en mangekant i rommet med sider som krysser, har ikke noe areal, som i planet, og et legeme
/// over den har ikke noe volum. Omkretsen er summen av sidene.
#[test]
fn crossing_sides_in_space_have_no_area_or_volume() {
    let crossing = "(0,0,0),(3,3,0),(2,0,0),(0,2,0)";
    for text in [
        format!("Areal(Mangekant({crossing}))"),
        "Areal(Mangekant((0,0,0),(2,2,0),(2,0,0),(0,2,0)))".to_owned(),
        // Kryssingen ses i planet hjørnene ligger i, ikke ovenfra.
        "Areal(Mangekant((0,0,0),(0,3,3),(0,2,0),(0,0,2)))".to_owned(),
        format!("Volum(Pyramide({crossing},(0,0,3)))"),
        format!("Volum(Prisme({crossing},(0,0,3)))"),
        format!("Overflate(Pyramide(Mangekant({crossing}),4))"),
        format!("2*Volum(Pyramide({crossing},(0,0,3)))"),
    ] {
        assert_eq!(last(&[&text]), "geo.polygonCrosses", "{text}");
    }
    for (row, measure) in [
        (format!("m := Mangekant({crossing})"), "Areal(m)"),
        (format!("m := Pyramide({crossing},(0,0,3))"), "Volum(m)"),
        (format!("m := Prisme({crossing},(0,0,3))"), "Overflate(m)"),
    ] {
        assert_eq!(note(&[&row]).as_deref(), Some("geo.polygonCrosses"), "{row}");
        assert_eq!(last(&[&row, measure]), "geo.polygonCrosses", "{row}");
    }
    let named = ["A := (0,0,0)", "B := (2,0,0)", "C := (2,2,0)", "D := (0,2,0)"];
    let with = |text| last(&[named[0], named[1], named[2], named[3], text]);
    assert_eq!(with("Areal(Mangekant(A,C,B,D))"), "geo.polygonCrosses");
    assert_eq!(with("Omkrets(Mangekant(A,C,B,D))"), "= 4 + 4*sqrt(2)");
    assert_eq!(with("Areal(Mangekant(A,B,C,D))"), "= 4");
}

/// R3: hjørner uten felles plan avgrenser ingen flate, og raden sier det.
#[test]
fn corners_without_a_common_plane_are_refused() {
    let corners = "(0,0,0),(2,0,0),(2,2,1),(0,2,0)";
    for text in [
        format!("Areal(Mangekant({corners}))"),
        format!("Omkrets(Mangekant({corners}))"),
        format!("Volum(Pyramide({corners},(0,0,3)))"),
        format!("Volum(Prisme({corners},(0,0,3)))"),
    ] {
        assert_eq!(last(&[&text]), "space.polygonPlane", "{text}");
    }
    let m = format!("m := Mangekant({corners})");
    assert_eq!(note(&[&m]).as_deref(), Some("space.polygonPlane"));
    assert_eq!(last(&[&m, "Areal(m)"]), "space.polygonPlane");
    // `1/10` og `0.1` er tall eleven har valgt, ikke en avrunding av et hjørne i planet.
    for z in ["1/10", "0.1", "1/1000"] {
        let text = format!("Areal(Mangekant((0,0,0),(1,0,0),(1,1,{z}),(0,1,0)))");
        assert_eq!(last(&[&text]), "space.polygonPlane", "{text}");
    }
}

/// Avrundede hjørner i et felles plan har både areal og figur, og et hjørne med en ukjent gir
/// svaret med den ukjente.
#[test]
fn rounded_and_unknown_corners_still_have_an_area() {
    let rounded = "(0,0,0),(1,0,0.333),(1,1,0.667),(0,1,0.333)";
    assert_eq!(last(&[&format!("Areal(Mangekant({rounded}))")]), "≈ 1.106");
    let m = format!("m := Mangekant({rounded})");
    assert_eq!(note(&[&m]), None);
    assert_eq!(last(&[&format!("Volum(Pyramide({rounded},(0,0,4)))")]), "≈ 1.334");
    assert_eq!(last(&["Areal(Mangekant((0,0,0),(1,0,1/3),(1,1,2/3),(0,1,1/3)))"]), "= sqrt(11)/3");
    assert_eq!(last(&["Areal(Mangekant((0,0,0),(1,0,0),(1,1,k),(0,1,k)))"]), "= sqrt(4*k^2 + 4)/2");
}

/// D399: linjen, sirkelen, mangekanten og legemet svarer det samme med navn som uten, bare med
/// elevens navn foran.
#[test]
fn a_named_figure_in_space_answers_as_without_the_name() {
    let above = ["K := Kule((0,0,0),2)", "g := Linje((1,0,0),(0,2,0))"];
    for (command, own) in [
        ("Linje((1,0,0),(0,2,0))", "l"),
        ("Skjæring(x+y+z=1,x-y=0)", "l"),
        ("Skjæring(K,z=1)", "c"),
        ("Skjæring(K,x+y+z=1)", "c"),
        ("Mangekant((0,0,0),(1,0,0),(0,1,0))", "mangekant1"),
        ("Pyramide((0,0,0),(1,0,0),(0,1,0),(0,0,1))", "figur1"),
        ("Prisme((0,0,0),(1,0,0),(0,1,0),(0,0,1))", "figur1"),
        ("Kube((0,0,0),(1,0,0))", "figur1"),
        ("Sylinder((0,0,0),(0,0,2),1)", "figur1"),
        ("Kjegle((0,0,0),(0,0,2),1)", "figur1"),
        ("Skjæring(g,x=0)", "A"),
    ] {
        let bare = last(&[above[0], above[1], command]);
        let named = last(&[above[0], above[1], &format!("N := {command}")]);
        assert!(!bare.is_empty(), "{command}");
        assert_eq!(named, bare.replace(&format!(" {own} "), " N "), "{command}");
    }
    // Målene står på flere linjer, alle med navnet.
    assert_eq!(last(&["S := Sylinder((0,0,0),(0,0,2),1)"]), "→ S = 2*π | → S ≈ 6.283");
    assert_eq!(last(&["m := Mangekant((0,0,0),(1,0,0),(0,1,0))"]), "→ m = 1/2 | → m = 0.5");
    assert_eq!(
        last(&[above[0], above[1], "S := Skjæring(K,g)"]),
        "→ S = (8/5, -6/5, 0) | → A = (0, 2, 0)"
    );
    // Kulen og planet har likningen sin, og en rad uten skjæring har ikke noe svar.
    assert_eq!(last(&["k := Kule((0,0,0),2)"]), "→ x^2 + y^2 + z^2 = 4");
    assert_eq!(last(&["k := Skjæring(Kule((0,0,0),2),z=5)"]), "");
    assert_eq!(note(&["k := Skjæring(Kule((0,0,0),2),z=5)"]).as_deref(), Some("row.noCrossing"));
}

/// R5: et skjæringspunkt med navn er et punkt radene under regner med, eksakt når det kan være det.
#[test]
fn a_named_crossing_in_space_is_used_below() {
    let below = |rows: &[&str], text: &str| {
        let mut all = vec!["l := Linje((0,0,1),(1,1,2))", "Q := (0,0,0)"];
        all.extend(rows);
        all.push(text);
        last(&all)
    };
    let point = ["P := Skjæring(l,x=1)"];
    assert_eq!(below(&[], point[0]), "→ P = (1, 1, 2)");
    assert_eq!(below(&point, "P"), "= (1, 1, 2)");
    assert_eq!(below(&point, "abs(P)"), "= sqrt(6)");
    assert_eq!(below(&point, "Vektor(P,Q)"), "→ u = [-1, -1, -2]");

    // Uten eksakt form er verdien den i figuren, med ≈ også i radene under.
    let rounded = ["P := Skjæring(l,x=0.123456789)"];
    assert_eq!(below(&rounded, "P"), "≈ (0.123, 0.123, 1.123)");
    assert_eq!(below(&rounded, "abs(P)"), "≈ 1.137");
}

/// `u := [1, t]` er en vektor med en ukjent, som punktet `(1, t)`.
#[test]
fn a_vector_with_an_unknown_answers_as_the_point_does() {
    assert_eq!(last(&["u := [1,t,2]"]), "→ u = [1, t, 2]");
    assert_eq!(last(&["u := [1,t,2]", "u"]), "= [1, t, 2]");
    assert_eq!(last(&["A := (1,t,2)"]), "→ A = (1, t, 2)");
    let plane = |rows: &[&str]| {
        let mut s = session_on(SurfaceKind::Plane);
        rows.iter().map(|text| told(&put(&mut s, text))).last().unwrap_or_default()
    };
    assert_eq!(plane(&["u := [1,t]"]), "→ u = [1, t]");
    assert_eq!(plane(&["A := (1,t)"]), "→ A = (1, t)");
    assert_eq!(plane(&["[1,t]"]), "= [1, t]");
    assert_eq!(plane(&["u := [1,t]", "abs(u)"]), "= sqrt(t^2 + 1)");
    // En ukjent bokstav gir ingen feil: eleven løser likningen den står i, eller lager en glider.
    assert_eq!(plane(&["u := [1,a]"]), "→ u = [1, a]");
    assert_eq!(plane(&["[1,a]"]), "= [1, a]");
    assert_eq!(plane(&["u := [1,a]", "Løs(u*[1,2] = 0)"]), "→ a = -1/2");
    assert_eq!(last(&["u := [1,0,a]", "u*[1,2,3] = 0"]), "→ 3*a + 1 = 0");
    assert_eq!(last(&["u := [1,0,a]", "Løs(u*[1,2,3] = 0)"]), "→ a = -1/3");
    let mut s = session_on(SurfaceKind::Space);
    assert_eq!(put(&mut s, "u := [1,0,a]").undefined_names, ["a"]);
}

/// N13: en linje i rommet står med den eksakte formen til punktene og retningen, som punktene
/// selv, og ellers med svarrundingen og ≈.
#[test]
fn a_line_in_space_shows_the_exact_point_and_direction() {
    let above = ["A := (1/3, 0, 0)", "B := (0, 1/7, 1)", "v := [1, 1/3, 0]"];
    for (command, line) in [
        ("Linje(A, B)", "→ l = (1/3, 0, 0) + t·[-1/3, 1/7, 1]"),
        ("Linje(A, v)", "→ l = (1/3, 0, 0) + t·[1, 1/3, 0]"),
        ("Linje((sqrt(2), 0, 0), B)", "→ l = (sqrt(2), 0, 0) + t·[-sqrt(2), 1/7, 1]"),
        ("A + t*[1, 1/3, 0]", "→ l = (1/3, 0, 0) + t·[1, 1/3, 0]"),
        ("Skjæring(x + y + z = 1, x - y = 0)", "→ l = (1/3, 1/3, 1/3) + t·[1, 1, -2]"),
        // Figuren forkorter retningen [3, 3, -6]: linjen er den samme.
        ("Skjæring(3x + 3y + 3z = 3, x - y = 0)", "→ l = (1/3, 1/3, 1/3) + t·[1, 1, -2]"),
        ("Normal(A, x + y/3 = 1)", "→ l = (1/3, 0, 0) + t·[1, 1/3, 0]"),
        ("Linje(A, (0.5, 1, 1))", "≈ l = (0.333, 0, 0) + t·[0.167, 1, 1]"),
        ("Linje((0.5, 0, 0), (0, 1, 1))", "→ l = (0.5, 0, 0) + t·[-0.5, 1, 1]"),
    ] {
        let rows = |text: &str| last(&[above[0], above[1], above[2], text]);
        assert_eq!(rows(command), line, "{command}");
        assert_eq!(rows(&format!("l := {command}")), line, "{command} med navn");
    }
    // Linjen gjennom et punkt som bare er funnet numerisk, og sirkelen uten eksakt form.
    let numeric =
        ["Q := Skjæring(Linje((0,0,0),(1,1,1)), Kule((0.1,0,0),1), 2)", "Linje(Q, (0,0,1))"];
    assert!(last(&numeric).starts_with("≈ l = (0."), "{}", last(&numeric));
    assert_eq!(
        last(&["Skjæring(Kule((0,0,0),2), x + y + z = 1.1)"]),
        "≈ c = M = (0.367, 0.367, 0.367), r = 1.896"
    );
}

/// Knappen i raden og numerisk modus gir linjen med desimaltall.
#[test]
fn a_line_in_space_has_a_decimal_form() {
    let mut s = space(&[]);
    let row = put(&mut s, "l := Linje((1/3, 0, 0), (0, 0, 1))");
    assert!(row.alternate);
    assert!(!put(&mut space(&[]), "l := Linje((1, 0, 0), (0, 0, 1))").alternate);
    let decimal = "≈ l = (0.333, 0, 0) + t·[-0.333, 0, 1]";
    s.cas_eval(2, "m := Linje((1/3, 0, 0), (0, 0, 1))", setika_api::CasMode::Numeric);
    assert_eq!(told(&s.cas_rows()[1]), decimal.replace("l =", "m ="));
    let mut settings = s.settings();
    settings.answer_form = setika_doc::AnswerForm::Decimal;
    s.set_settings(settings);
    assert_eq!(told(&s.cas_rows()[0]), decimal);
}

/// Koordinatene til punktene dokumentet har, i den rekkefølgen de ble laget.
fn points(s: &Session) -> Vec<[f64; 3]> {
    s.construction()
        .objects()
        .filter_map(|o| match &o.value {
            setika_geo::GeoValue::Space(setika_geo::SpaceValue::Point(p)) => Some([p.x, p.y, p.z]),
            _ => None,
        })
        .collect()
}

fn near(found: &[[f64; 3]], wanted: &[[f64; 3]]) -> bool {
    found.len() == wanted.len()
        && found.iter().zip(wanted).all(|(p, q)| p.iter().zip(q).all(|(a, b)| (a - b).abs() < 1e-6))
}

/// #272: en kurve i rommet uten definisjonsmengde går over alle parameterverdier, så `Skjæring`
/// finner også punktene der parameteren er langt fra null.
#[test]
fn a_curve_in_space_is_met_wherever_the_parameter_goes() {
    let parabola = "r(t) := (t, t^2, 1)";
    let turn = "r(t) := (cos(t), sin(t), t)";
    for (rows, wanted) in [
        ([parabola, "Skjæring(x = 20, r)"], vec![[20., 400., 1.]]),
        ([parabola, "Skjæring(y = 400, r)"], vec![[-20., 400., 1.], [20., 400., 1.]]),
        ([parabola, "Skjæring(r, x = 1/10^9)"], vec![[1e-9, 1e-18, 1.]]),
        ([turn, "Skjæring(z = 50, r)"], vec![[50f64.cos(), 50f64.sin(), 50.]]),
        (
            ["r(t) := (t, 0, 0)", "Skjæring(Kule((0,0,0),50), r)"],
            vec![[-50., 0., 0.], [50., 0., 0.]],
        ),
        (["r(t) := (t, 0, 0), t > 0", "Skjæring(Kule((0,0,0),50), r)"], vec![[50., 0., 0.]]),
        (
            ["r(t) := (t, t^2, 0)", "Skjæring(r, z = x^2 + y^2 - 160400)"],
            vec![[-20., 400., 0.], [20., 400., 0.]],
        ),
    ] {
        let found = points(&space(&rows));
        assert!(near(&found, &wanted), "{rows:?}: {found:?}");
        assert_eq!(note(&rows), None, "{rows:?}");
    }
    let crossed = space(&["r(t) := (t, 30, 1)", "s(t) := (25, t, 1)", "Skjæring(r, s)"]);
    assert!(near(&points(&crossed), &[[25., 30., 1.]]), "{:?}", points(&crossed));
}

/// Kan ikke alle treffene finnes, sier raden hvor det er lett. Ligger kurven i det andre, sier den det.
#[test]
fn a_search_along_a_curve_in_space_tells_where_it_looked() {
    let turn = "r(t) := (cos(t), sin(t), t)";
    for (rows, wanted) in [
        (vec![turn, "Skjæring(x = 0, r)"], "row.curveSearched"),
        (vec!["r(t) := (0, cos(t) + t/20, 0)", "Skjæring(y = 2, r)"], "row.curveNotFound"),
        (vec!["r(t) := (cos(t), sin(t), 1)", "Skjæring(z = 1, r)"], "row.coincide"),
        (vec!["r(t) := (t, t, t)", "s(t) := (2t, 2t, 2t)", "Skjæring(r, s)"], "row.coincide"),
        (vec!["r(t) := (t, t^2, 1)", "Skjæring(y = -1, r)"], "row.noCrossing"),
    ] {
        assert_eq!(note(&rows).as_deref(), Some(wanted), "{rows:?}");
    }
}

/// Codex-funnene på S71 (F1, F2): to objekter som nesten berører hverandre, eller nesten er
/// parallelle, svarer etter de eksakte tallene. Er de tettere enn figuren kan skille, sier raden det.
#[test]
fn nearly_touching_objects_are_told_apart_by_the_exact_numbers() {
    for (row, told, note_code) in [
        ("Skjæring(x = 1, y = 2, x = 1 + 1/10^12)", "", Some("row.noCrossing")),
        ("Skjæring(x = 1, y = 2, x + z/10^12 = 1)", "→ A = (1, 2, 0)", None),
        ("Skjæring(x = 1, y = 2, 2x = 2)", "→ A = (1, 2, 0) + t·[0, 0, 1]", None),
        ("Skjæring(Kule((0,0,0),1), z = 1 + 1/10^12)", "", Some("row.noCrossing")),
        ("Skjæring(Kule((0,0,0),1), z = 1)", "→ c = (0, 0, 1)", None),
        ("Skjæring(Kule((0,0,0),sqrt(1/2)), z = sqrt(2)/2)", "→ c = (0, 0, sqrt(2)/2)", None),
        ("Skjæring(z = 0, z = 0)", "", Some("row.coincide")),
        // Flyttallene er like, eller vinkelen mellom planene er for liten for figuren.
        ("Skjæring(x = 1, y = 2, x = 1 + 1/10^17)", "space.crossingTooClose", None),
        ("Skjæring(Kule((0,0,0),1), z = 1 + 1/10^17)", "space.crossingTooClose", None),
        ("Skjæring(z = 0, z + x/10^12 = 0)", "space.crossingTooClose", None),
    ] {
        let found = last(&[row]);
        let exact = found.split(" | ").next().unwrap_or_default();
        assert_eq!(exact, told, "{row}");
        assert_eq!(note(&[row]).as_deref(), note_code, "{row}");
    }
    let small = last(&["Skjæring(Kule((0,0,0),1), z = 1 - 1/10^12)"]);
    assert!(small.contains("sqrt(1999999999999)/1000000000000"), "{small}");
}

/// Codex-funnene på S71 (F4, F6): en skjæring brukes videre som det den er nå, med navn og skrevet
/// rett inn, også etter at planet er endret.
#[test]
fn a_crossing_is_used_as_what_it_is() {
    let line = "l := Skjæring(z = 0, 2z = 0, x = 1)";
    assert_eq!(last(&[line, "Skjæring(l, y = 2)"]), "→ A = (1, 2, 0)");
    assert_eq!(last(&["Skjæring(Skjæring(z = 0, 2z = 0, x = 1), y = 2)"]), "→ A = (1, 2, 0)");
    let touching = "Skjæring(Kule((0,0,0),1), z = 1)";
    let through = "→ l = (0, 0, 1) + t·[0, 0, -1]";
    assert_eq!(last(&[&format!("P := {touching}"), "Linje(P, (0,0,0))"]), through);
    assert_eq!(last(&[&format!("Linje({touching}, (0,0,0))")]), through);
    // Et ekte snitt er en sirkel, som det ikke går en linje gjennom.
    let cut = "Linje(Skjæring(Kule((0,0,0),1), z = 0), (0,0,0))";
    assert_eq!(last(&[cut]), "geo.invalidDefinition");

    // Planet flyttes: linjen blir et punkt, og tilbake.
    let mut s =
        space(&["p := Plan(2z = 0)", "l := Skjæring(z = 0, p, x = 1)", "Skjæring(l, y = 2)"]);
    let second = |s: &Session| s.cas_rows()[2].clone();
    assert_eq!(told(&second(&s)), "→ A = (1, 2, 0)");
    put_at(&mut s, 1, "p := Plan(y = 2)");
    assert_ne!(told(&second(&s)), "→ A = (1, 2, 0)");
    put_at(&mut s, 1, "p := Plan(z = 0)");
    assert_eq!(told(&second(&s)), "→ A = (1, 2, 0)");
}

/// Punktene i rad `at`, som [`told`].
fn told_at(s: &Session, at: usize) -> String {
    told(&s.cas_rows()[at])
}

/// #277: en skjæring med en kurve gir alle punktene i raden, som i planet, og eksakt når
/// parameteren er det. Et nummer velger ett av dem.
#[test]
fn a_curve_in_space_gives_all_the_crossings_in_the_row() {
    let parabola = "q(t) := [t, t^2, 0]";
    assert_eq!(last(&[parabola, "Skjæring(y = 4, q)"]), "→ A = (-2, 4, 0) | → B = (2, 4, 0)");
    assert_eq!(last(&[parabola, "Skjæring(q, y = 4)"]), "→ A = (-2, 4, 0) | → B = (2, 4, 0)");
    assert_eq!(
        last(&[parabola, "P := Skjæring(q, y = 5)"]),
        "→ P = (-sqrt(5), 5, 0) | → A = (sqrt(5), 5, 0)"
    );
    assert_eq!(last(&[parabola, "Skjæring(q, y = 4)", "Avstand(A, B)"]), "= 4");
    let cubic = "q(t) := [t^3 - t, t, 0]";
    assert_eq!(
        last(&[cubic, "Skjæring(q, x = 0)"]),
        "→ A = (0, -1, 0) | → B = (0, 0, 0) | → C = (0, 1, 0)"
    );
    assert_eq!(last(&[cubic, "Skjæring(q, x = 0, 3)"]), "→ A = (0, 1, 0)");
    assert_eq!(note(&[cubic, "Skjæring(q, x = 0, 4)"]).as_deref(), Some("row.noCrossing"));
    let line = "s(t) := (t, 2, 0)";
    assert_eq!(
        last(&["r(t) := (t, t^2, 0)", line, "Skjæring(r, s)"]),
        "→ A = (-sqrt(2), 2, 0) | → B = (sqrt(2), 2, 0)"
    );
    let circle = "r(t) := (cos(t), sin(t), t), 0 <= t <= 2pi";
    assert_eq!(last(&[circle, "Skjæring(r, x = 0)"]), "→ A = (0, 1, π/2) | → B = (0, -1, 3*π/2)");
    // Med desimaltall i tallene er punktene avrundet (D45).
    let rounded = last(&["q(t) := [t, t^2, 0.5]", "Skjæring(q, y = 2)"]);
    assert_eq!(rounded, "→ A ≈ (-1.414, 2, 0.5) | → B ≈ (1.414, 2, 0.5)");
}

/// #277: raden eier punktene når kurven, raden eller en glider endres, og når noe angres.
#[test]
fn the_row_keeps_all_the_crossings_with_a_curve() {
    let both = "→ A = (-2, 4, 0) | → B = (2, 4, 0)";
    let mut s = space(&["f(t) := [t, t^2, 0]", "Skjæring(f, y = 4)", "l := Linje(B, (0, 0, 1))"]);
    for (curve, wanted) in
        [("[t, t^2 + 4, 0]", "→ A = (0, 4, 0)"), ("[t, t^2 + 5, 0]", ""), ("[t, t^2, 0]", both)]
    {
        put_at(&mut s, 1, &format!("f(t) := {curve}"));
        assert_eq!(told_at(&s, 1), wanted, "{curve}");
        assert_eq!(s.cas_rows().len(), 3, "{curve}");
    }
    assert!(!told_at(&s, 2).is_empty());
    put_at(&mut s, 2, "Skjæring(f, y = 4, 2)");
    assert_eq!(told_at(&s, 1), "→ A = (2, 4, 0)");
    assert!(s.undo());
    assert_eq!(told_at(&s, 1), both);
    assert!(s.cas_delete(2));
    assert!(s.construction().objects().all(|o| o.name != "A" && o.name != "B"));

    let mut s = space(&["a := 0", "f(t) := [t, t^2, 0]", "Skjæring(f, y = a)"]);
    s.cas_show(1, true);
    put_at(&mut s, 3, "Skjæring(f, y = a)");
    assert_eq!(told_at(&s, 2), "→ A = (0, 0, 0)");
    let a = s.construction().find("a").expect("glideren").0;
    assert!(s.set_slider(a, 4.0, None));
    assert_eq!(told_at(&s, 2), both);
    assert!(s.set_slider(a, -1.0, None));
    assert_eq!(told_at(&s, 2), "");
    assert!(s.set_slider(a, 4.0, None));
    assert_eq!((told_at(&s, 2).as_str(), s.cas_rows().len()), (both, 3));
    let mut opened = session_on(SurfaceKind::Space);
    opened.load_document(&s.to_document().expect("lagret")).expect("åpnet");
    opened.set_surface(SurfaceKind::Space);
    assert_eq!((told_at(&opened, 2).as_str(), opened.cas_rows().len()), (both, 3));
    while told_at(&s, 2) != "→ A = (0, 0, 0)" {
        assert!(s.undo());
    }
    assert!(s.construction().find("B").is_none());
}

/// #277: der koordinatene ikke er definert slik de er skrevet, er det et hull og ikke noe treff.
#[test]
fn a_hole_in_a_curve_in_space_is_not_a_crossing() {
    let hole = "r(t) := (sqrt(t), (t^2 - 2)/(t^2 - 2), t^2)";
    let line = "r(t) := (t, (t^2 - 4)/(t - 2), t^2)";
    for rows in [
        &[hole, "Skjæring(r, z = 2)"] as &[&str],
        &[line, "Skjæring(r, x = 2)"],
        &["r(t) := (t, t/t, 0)", "s(t) := (0, 1, t)", "Skjæring(r, s)"],
        &["r(t) := (t, t/t, 0)", "s(t) := (0, 1, t)", "Skjæring(s, r)"],
    ] {
        assert_eq!(last(rows), "", "{rows:?}");
        assert_eq!(note(rows).as_deref(), Some("row.noCrossing"), "{rows:?}");
    }
    assert_eq!(last(&[line, "Skjæring(r, z = 4)"]), "→ A = (-2, 0, 4)");
    assert_eq!(last(&[hole, "Skjæring(r, z = 4)"]), "→ A = (sqrt(2), 1, 4)");
}
