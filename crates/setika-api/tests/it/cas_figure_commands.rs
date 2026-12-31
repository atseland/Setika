//! Konstruksjonskommandoer i en CAS-rad (V2/Å2 i docs/en-flate.md): motoren regner dem ikke,
//! men raden står uten feil som figurrad, også når den er skjult. Handlinger (`Farge`, `Skjul`)
//! gjøres uten at raden eier objektet de virker på. En funksjon definert med `Hvis` står (Å6).

use crate::common::{code, put, put_at};
use setika_api::{CasMode, CasResult, ResultSign, Session, SurfaceKind, ToolClick};

fn setup() -> Session {
    let mut s = Session::new();
    for (i, text) in
        ["A := (1, 2)", "B := (5, 4)", "C := (2, 6)", "O := (0, 0)", "c := Sirkel(O, 3)"]
            .iter()
            .enumerate()
    {
        put_at(&mut s, i + 1, text);
    }
    s
}

#[test]
fn construction_commands_stand_as_figure_rows_shown_and_hidden() {
    for text in [
        "Midtpunkt(A, B)",
        "Skjæring(c, Linje(A, B))",
        "PunktPå(c, 1)",
        "Tyngdepunkt(Mangekant(A, B, C))",
        "Omsenter(A, B, C)",
        "Innsenter(A, B, C)",
        "Sirkel(O, 2)",
        "Linje(A, B)",
        "Linjestykke(A, B)",
        "Ellipse(A, B, 5)",
        "Mangekant(A, B, C)",
        "Normal(Linje(A, B), C)",
        "Vektor((1, 2))",
    ] {
        let mut s = setup();
        shown_and_hidden(&mut s, 6, text);
    }
}

/// Det samme for 3D-kommandoene, på 3D-flaten (2D-flaten nekter dem).
#[test]
fn space_commands_stand_as_figure_rows_shown_and_hidden() {
    for text in [
        "Kule((0, 0, 0), 2)",
        "Plan((1, 0, 0), (0, 1, 0), (0, 0, 1))",
        "Skjæring(Plan((1, 0, 0), (0, 1, 0), (0, 0, 1)), Linje((0, 0, 0), (1, 1, 1)))",
    ] {
        let mut s = Session::new();
        s.set_surface(SurfaceKind::Space);
        shown_and_hidden(&mut s, 1, text);
    }
}

fn shown_and_hidden(s: &mut Session, row: usize, text: &str) {
    let shown = put_at(s, row, text);
    assert!(shown.shown && shown.error.is_none(), "{text}: {shown:?}");
    assert!(matches!(s.cas_show(row, false), CasResult::Ok { .. }));
    let hidden = &s.cas_rows()[row - 1];
    assert!(!hidden.shown && hidden.error.is_none(), "{text} skjult: {hidden:?}");
}

#[test]
fn a_constructed_point_answers_with_its_value() {
    let mut s = setup();
    let row = put_at(&mut s, 6, "Midtpunkt(A, B)");
    // Punktet får navnet «D» i grafikken, og raden sier det (`cas_names`).
    assert_eq!(row.output.map(|o| o.text).as_deref(), Some("D = (3, 3)"));
}

#[test]
fn a_misspelt_name_is_still_an_error() {
    let mut s = setup();
    let row = put_at(&mut s, 6, "Midtpunkt(A, Q)");
    assert!(row.error.is_some() && !row.shown, "{row:?}");
}

#[test]
fn an_action_works_on_the_object_without_owning_it() {
    let mut s = setup();
    let a = s.construction().find("A").unwrap();
    let row = put_at(&mut s, 6, "Farge(A, \"red\")");
    assert!(row.error.is_none() && !row.shown, "{row:?}");
    let color = s.construction().get(a).unwrap().style.color.clone();
    assert_eq!(put_at(&mut s, 7, "Skjul(A)").error, None);
    assert!(!s.construction().get(a).unwrap().style.visible);
    // Raden eier ikke A: å slette radene tar ikke punktet med seg.
    assert!(s.cas_delete(7) && s.cas_delete(6));
    assert!(s.construction().get(a).is_some());
    assert_ne!(color, "", "Farge ga ingen farge");
    // Ett angresteg per rad.
    assert!(s.undo() && s.undo() && s.undo());
    assert!(s.construction().get(a).unwrap().style.visible);
}

/// V4: en rad som lager flere objekter (begge skjæringspunktene, hjørnene til et bilde), tar dem
/// med seg når den skjules eller slettes. Skjult står de i konstruksjonen, for raden har svaret sitt
/// fra dem (#258).
#[test]
fn a_row_takes_what_it_made_with_it() {
    let seen = |s: &Session| s.construction().objects().filter(|o| o.style.visible).count();
    for (text, made) in
        [("E := Skjæring(c, Linje(A, (4, 2)))", 2), ("t' := Speil(t, Linje(O, (1, 0)))", 4)]
    {
        let mut s = setup();
        put_at(&mut s, 6, "t := Mangekant(A, B, C)");
        let before = s.construction().objects().count();
        assert!(put_at(&mut s, 7, text).shown, "{text}");
        assert_eq!(s.construction().objects().count(), before + made, "{text}");
        let shown = seen(&s);
        assert!(matches!(s.cas_show(7, false), CasResult::Ok { .. }));
        assert_eq!(seen(&s), shown - made, "{text} skjult");
        assert!(matches!(s.cas_show(7, true), CasResult::Ok { .. }));
        assert_eq!(seen(&s), shown, "{text} vist igjen");
        assert_eq!(s.construction().objects().count(), before + made, "{text} vist igjen");
        assert!(s.cas_delete(7));
        assert_eq!(s.construction().objects().count(), before, "{text} slettet");
    }
}

#[test]
fn a_function_defined_by_cases_stands_and_chooses_its_branch_when_used() {
    let mut s = Session::new();
    let row = put_at(&mut s, 1, "h(x) := Hvis(x < 1, x, 2)");
    assert!(row.error.is_none() && row.shown, "{row:?}");
    let row = put_at(&mut s, 2, "h(0) + h(5)");
    assert_eq!(row.output.map(|o| o.text).as_deref(), Some("2"));
}

/// Svaret på raden og tegnet foran det.
fn signed(row: &setika_api::CasRowDto) -> Vec<(ResultSign, String)> {
    row.result.iter().map(|l| (l.sign, l.value.text.clone())).collect()
}

const CONICS: [&str; 4] =
    ["F := (-3, 0)", "G := (3, 0)", "k := Ellipse(F, G, 5)", "h := Hyperbel(F, G, 2)"];

fn conics() -> Session {
    let mut s = Session::new();
    for (i, text) in CONICS.iter().enumerate() {
        put_at(&mut s, i + 1, text);
    }
    s
}

/// E138 (a): et tall figuren regner ut for et kjeglesnitt eller et sted, svarer med tallet, og
/// radene under regner med det. Eksentrisiteten av et kjeglesnitt gitt ved brennpunktene er eksakt
/// (#8 (a)); et sted er målt med flyttall (≈).
#[test]
fn a_number_the_figure_measures_answers_with_the_number() {
    let mut s = conics();
    let row = put_at(&mut s, 5, "Eksentrisitet(k)");
    assert_eq!(signed(&row), [(ResultSign::Gives, "3/5".to_owned())], "{row:?}");
    let row = put_at(&mut s, 6, "ε := Eksentrisitet(h)");
    assert_eq!(signed(&row), [(ResultSign::Gives, "ε = 3/2".to_owned())], "{row:?}");
    assert_eq!(signed(&put_at(&mut s, 7, "2ε")), [(ResultSign::Equals, "3".to_owned())]);
    // Kjeglesnittet endres: tallet følger med.
    put_at(&mut s, 3, "k := Ellipse(F, G, 6)");
    assert_eq!(signed(&s.cas_rows()[4]), [(ResultSign::Gives, "1/2".to_owned())]);
    // Et punkt har ingen eksentrisitet, og `e` er konstanten, ikke et navn.
    assert!(put_at(&mut s, 8, "Eksentrisitet(F)").error.is_some());
    let CasResult::Error { error, .. } = s.cas_eval(9, "e = Eksentrisitet(k)", CasMode::Exact)
    else {
        panic!("e = … ble lest");
    };
    assert_eq!(error.code, "parse.reservedName");

    let mut s = Session::new();
    put_at(&mut s, 1, "s := Polylinje((0, 0), (2, 4), (6, 0))");
    put_at(&mut s, 2, "A := (5, 0)");
    assert_eq!(signed(&put_at(&mut s, 3, "Verdi(s, 1)")), [(ResultSign::Approx, "2".to_owned())]);
    assert_eq!(
        signed(&put_at(&mut s, 4, "Verdi(s, x(A))")),
        [(ResultSign::Approx, "1".to_owned())]
    );
    put_at(&mut s, 2, "A := (4, 0)");
    assert_eq!(signed(&s.cas_rows()[3]), [(ResultSign::Approx, "2".to_owned())]);
}

/// E138 (a): `Asymptote(h)` for en hyperbel tegner linjene og svarer med dem, eksakt fra
/// brennpunktene (#8 (a)), som `Akse(h)`; en ellipse har ingen, og raden sier det. `Asymptote(f)` for en funksjon er motorens.
#[test]
fn the_asymptotes_of_a_hyperbola_are_drawn_and_answered() {
    let mut s = conics();
    let before = s.construction().objects().count();
    let row = put_at(&mut s, 5, "Asymptote(h)");
    assert!(row.shown && row.error.is_none(), "{row:?}");
    let texts: Vec<&str> = row.result.iter().map(|l| l.value.text.as_str()).collect();
    assert!(
        texts.contains(&"l: y = -sqrt(5)*x/2") && texts.contains(&"m: y = sqrt(5)*x/2"),
        "{row:?}"
    );
    assert_eq!(s.construction().objects().count(), before + 2);
    // Skjult og vist igjen.
    let answer = s.cas_rows()[4].result.clone();
    assert!(matches!(s.cas_show(5, false), CasResult::Ok { .. }));
    assert_eq!(s.construction().objects().filter(|o| o.style.visible).count(), before);
    assert_eq!(s.cas_rows()[4].result, answer);
    assert!(matches!(s.cas_show(5, true), CasResult::Ok { .. }));
    assert_eq!(s.construction().objects().count(), before + 2);
    // Hyperbelen endres: linjene og svaret følger med.
    put_at(&mut s, 4, "h := Hyperbel(F, G, 1)");
    let row = &s.cas_rows()[4];
    assert!(row.result.iter().any(|l| l.value.text == "m: y = 2*sqrt(2)*x"), "{row:?}");
    assert!(s.cas_delete(5));
    assert_eq!(s.construction().objects().count(), before);
    // En ellipse har ingen asymptoter.
    let row = put_at(&mut s, 5, "Asymptote(k)");
    assert_eq!(code(&row), Some("row.noPoints"), "{row:?}");
    put_at(&mut s, 6, "f(x) := 1/x + 2");
    assert_eq!(
        put_at(&mut s, 7, "Asymptote(f)").output.map(|o| o.text).as_deref(),
        Some("{x = 0, y = 2}")
    );
}

fn slider(s: &mut Session) -> u64 {
    let click = ToolClick {
        tool: "slider".to_owned(),
        view: "graphics".to_owned(),
        x: 1.0,
        y: 1.0,
        units_per_px: 0.01,
        object: None,
        x_range: Some([-5.0, 5.0]),
    };
    s.tool_click(&click);
    s.construction().find("α").expect("glideren heter α").0
}

fn number(s: &Session, name: &str) -> f64 {
    let c = s.construction();
    c.get(c.find(name).unwrap()).unwrap().value.as_number().unwrap()
}

/// E138 (b): `SettVerdi` setter en glider fra Glider-verktøyet uten å svare med et ekko, og sier
/// fra når verdien ikke kan settes.
#[test]
fn set_value_moves_a_slider_from_the_tool() {
    let mut s = Session::new();
    let id = slider(&mut s);
    let at = s.cas_rows().len() + 1;
    let row = put_at(&mut s, at, "SettVerdi(α, 3)");
    assert!(row.error.is_none() && row.result.is_empty(), "{row:?}");
    assert_eq!(number(&s, "α"), 3.0);
    // Glideren kan dras etterpå, og raden setter den ikke tilbake.
    assert!(s.set_slider(id, 2.0, None));
    put_at(&mut s, at + 1, "α + 1");
    assert_eq!(number(&s, "α"), 2.0);
    // Raden skrives om og slettes; glideren står.
    put_at(&mut s, at, "SettVerdi(α, 4)");
    assert_eq!(number(&s, "α"), 4.0);
    assert!(s.cas_delete(at));
    assert_eq!(number(&s, "α"), 4.0);

    // Det som ikke kan settes, gir en feil i stedet for en stille rad.
    let b = put(&mut s, "b := 2α").row;
    assert!(matches!(s.cas_show(b, true), CasResult::Ok { .. }));
    let at = b + 1;
    for (text, wanted) in [
        ("SettVerdi(b, 3)", "geo.notFreeNumber"),
        ("SettVerdi(α, (1, 2))", "geo.invalidExpression"),
        ("SettVerdi(Q, 3)", "unknownName"),
        ("Skjul(Q)", "unknownName"),
    ] {
        assert_eq!(code(&put_at(&mut s, at, text)), Some(wanted), "{text}");
        assert_eq!(number(&s, "α"), 4.0, "{text}");
    }
    // Et tall som bare står i CAS, er ingen glider før raden vises.
    let a = put(&mut s, "a := 1").row;
    assert_eq!(code(&put(&mut s, "SettVerdi(a, 3)")), Some("cas.notShown"));
    assert!(matches!(s.cas_show(a, true), CasResult::Ok { .. }));
    assert_eq!(put_at(&mut s, a + 1, "SettVerdi(a, 3)").error, None);
    assert_eq!(number(&s, "a"), 3.0);
}

/// #48: `Midtpunkt(A, C)` med et punkt skrevet med en ukjent i CAS svarer med midtpunktet som
/// tallpar, slik appens eget forslag for `(A + C)/2` sier. Med `t` definert lages punktet i figuren
/// som før.
#[test]
fn a_midpoint_with_an_unknown_is_the_pair_of_averages() {
    let mut s = Session::new();
    put_at(&mut s, 1, "A = (1, 1)");
    put_at(&mut s, 2, "C = (t + 3, 2t + 1)");
    let row = put_at(&mut s, 3, "M = (A + C)/2");
    assert_eq!(code(&row), Some("cas.pointMidpoint"));
    let row = put_at(&mut s, 3, "M = Midtpunkt(A, C)");
    assert_eq!(signed(&row), [(ResultSign::Gives, "M = (t/2 + 2, t + 1)".to_owned())], "{row:?}");
    let row = put_at(&mut s, 4, "Avstand(A, M)");
    assert_eq!(row.result[0].value.text, "sqrt(t^2 + (t/2 + 1)^2)");
    put_at(&mut s, 5, "t = 2");
    let row = put_at(&mut s, 6, "Midtpunkt((1, 1), (t + 3, 2t + 1))");
    assert_eq!(signed(&row), [(ResultSign::Gives, "B = (3, 3)".to_owned())], "{row:?}");
}

/// Økten lagret til fil og åpnet igjen.
fn saved_and_opened(s: &Session) -> Session {
    // Én mappe per kall: testene i samme binær kjører samtidig i samme prosess (K3).
    static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("setika-following-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("glider.setika");
    setika_doc::save(&s.to_document().unwrap(), &path).unwrap();
    let mut loaded = Session::new();
    loaded.load_document(&setika_doc::load(&path).unwrap()).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    loaded
}

fn output(row: &setika_api::CasRowDto) -> String {
    row.output.as_ref().map(|o| o.text.clone()).unwrap_or_default()
}

/// #185 (D364): `PunktPå(f, α)` med en glider fra Glider-verktøyet lager punktet, og punktet og
/// raden følger glideren. Punktet dras ikke (det ville skrevet over glideren). Slettes glideren,
/// går punktet med den, og angre gir begge tilbake.
#[test]
fn a_point_on_a_graph_follows_a_slider_from_the_tool() {
    let mut s = Session::new();
    let slider_id = slider(&mut s);
    let slider_row = s.cas_rows().len();
    put(&mut s, "f(x) := x^2");
    let row = put(&mut s, "P := PunktPå(f, α)");
    assert!(row.shown && row.error.is_none(), "{row:?}");
    assert_eq!(output(&row), "(1, 1)");
    let point = row.object.expect("punktet");
    assert!(s.set_slider(slider_id, 2.0, None));
    let row = &s.cas_rows()[row.row - 1];
    assert_eq!(output(row), "(2, 4)", "{row:?}");
    let at = |s: &Session| {
        s.construction().get(setika_geo::ObjectId(point)).map(|o| o.value.as_point().unwrap())
    };
    assert_eq!(at(&s).map(|p| (p.x, p.y)), Some((2.0, 4.0)));
    // Punktet dras ikke; glideren gjør det.
    assert!(!s.drag_object(point, 1.0, 1.0, 1));
    assert_eq!(at(&s).map(|p| (p.x, p.y)), Some((2.0, 4.0)));
    // Lagret og åpnet følger punktet fortsatt glideren.
    let mut loaded = saved_and_opened(&s);
    let id = loaded.construction().find("α").unwrap().0;
    assert!(loaded.set_slider(id, 3.0, None));
    let p = loaded.construction().find("P").unwrap();
    let value = loaded.construction().get(p).unwrap().value.as_point().unwrap();
    assert_eq!((value.x, value.y), (3.0, 9.0));
    // Slettes glideren, går punktet, men raden står (D384); angre gir det tilbake.
    let before = s.cas_rows().len();
    assert!(s.cas_delete(slider_row));
    assert!(at(&s).is_none());
    assert_eq!(s.cas_rows().len(), before - 1);
    assert!(s.cas_rows().iter().any(|r| r.input.starts_with("P :=") && !r.shown));
    assert!(s.undo());
    assert_eq!(at(&s).map(|p| (p.x, p.y)), Some((2.0, 4.0)));
    // Skrevet om til et fast tall står punktet der og kan dras.
    let row = s.cas_rows().iter().find(|r| r.input.starts_with("P :=")).unwrap().row;
    let row = put_at(&mut s, row, "P := PunktPå(f, 1)");
    assert_eq!(output(&row), "(1, 1)");
    assert!(s.construction().is_draggable_point(setika_geo::ObjectId(row.object.unwrap())));
}

/// #185: på en plass som ikke kan følge et tall (løsningsnummer, antall, søkegrenser) gir en
/// glider en feil som sier det, ikke et ekko.
#[test]
fn a_slider_where_a_fixed_number_is_needed_gives_an_error() {
    let mut s = Session::new();
    slider(&mut s);
    for text in ["f(x) := x^2", "g(x) := 2 - x", "A := (0, 0)", "B := (1, 0)"] {
        put(&mut s, text);
    }
    for text in [
        "Skjæring(f, g, α)",
        "RegulærMangekant(A, B, α)",
        "GrafSkjæring(f, g, 1, -5, α)",
        "Hjørne(Mangekant(A, B, (0, 1)), α)",
    ] {
        let row = put(&mut s, text);
        let error = row.error.as_ref().unwrap_or_else(|| panic!("{text}: {row:?}"));
        assert_eq!(error.code, "geo.invalidDefinition", "{text}");
        assert!(format!("{:?}", error.params).contains("geo.argumentFixed"), "{text}: {error:?}");
    }
}

/// #185: et tall skrevet i CAS (`a := 2`) virker som før på begge slags plasser, også når raden
/// er vist som glider; en ukjent `k` i `PunktIAvstand` tilbyr glider (D364), og punktet følger den.
#[test]
fn a_number_from_cas_and_a_made_slider_also_work() {
    let mut s = Session::new();
    for text in ["f(x) := x^2", "g(x) := 2 - x", "a := 1"] {
        put(&mut s, text);
    }
    let row = put(&mut s, "P := PunktPå(f, a)");
    assert_eq!(output(&row), "(1, 1)");
    let row = put(&mut s, "Skjæring(f, g, a)");
    assert!(row.error.is_none(), "{row:?}");
    // Raden med a vises: a blir en glider i figuren, og punktet følger den.
    assert!(matches!(s.cas_show(3, true), CasResult::Ok { .. }));
    let a = s.construction().find("a").unwrap().0;
    assert!(s.set_slider(a, 2.0, None));
    assert_eq!(output(&s.cas_rows()[3]), "(2, 4)", "{:?}", s.cas_rows()[3]);
    // Skjæringen tar et løsningsnummer: når a er en glider, sier raden det, i stedet for å stå
    // med svaret fra før.
    let fixed_at = |s: &Session, row: usize| {
        let error = s.cas_rows()[row - 1].error.clone().expect("feil");
        assert_eq!(error.code, "geo.invalidDefinition");
        assert!(format!("{:?}", error.params).contains("geo.argumentFixed"), "{error:?}");
    };
    fixed_at(&s, 5);
    // Nummeret på en tangent er også fast, enten punktet er skrevet inn eller har et navn (#197).
    put(&mut s, "c := Sirkel((0, 0), 1)");
    put(&mut s, "T := (5, 5)");
    for text in ["Tangent((5, 5), c, a)", "Tangent(T, c, a)"] {
        let tangent = put(&mut s, text);
        fixed_at(&s, tangent.row);
    }
    assert!(s.set_slider(a, 1.0, None));
    fixed_at(&s, 5);
    // Med et fast tall virker den som før.
    let tangent = put(&mut s, "Tangent((5, 5), c, 1)");
    assert_eq!(output(&tangent), "l: y = 3*x/4 + 5/4");
    assert_eq!(output(&s.cas_rows()[3]), "(1, 1)");

    let row = put(&mut s, "Q := PunktIAvstand((0, 0), 2, k)");
    assert_eq!(row.undefined_names, ["k"], "{row:?}");
    let made = match s.cas_show_with(row.row, true, setika_geo::Sliders::Create) {
        CasResult::Ok { row } => *row,
        CasResult::Error { error, .. } => panic!("{error:?}"),
    };
    assert!(made.error.is_none() && made.object.is_some(), "{made:?}");
    let slider = s.cas_rows()[row.row - 1].row_sliders[0].id;
    assert!(s.set_slider(slider, 0.0, None));
    let q = s.construction().find("Q").unwrap();
    let value = s.construction().get(q).unwrap().value.as_point().unwrap();
    assert!((value.x - 2.0).abs() < 1e-12 && value.y.abs() < 1e-12, "{value:?}");
}

/// R1: et dokument der punktet er udefinert når det lagres (`1/a` med a = 0), kan åpnes, og
/// punktet kommer tilbake når glideren flyttes.
#[test]
fn a_document_with_an_undefined_point_opens_and_the_point_comes_back() {
    for (make, back) in
        [("P := PunktPå(f, 1/a)", "(0.5, 0.25)"), ("P := PunktIAvstand((0, 0), 2, 1/a)", "")]
    {
        let mut s = Session::new();
        for text in ["f(x) := x^2", "a := 1"] {
            put(&mut s, text);
        }
        assert!(matches!(s.cas_show(2, true), CasResult::Ok { .. }));
        put(&mut s, make);
        let a = s.construction().find("a").unwrap().0;
        assert!(s.set_slider(a, 0.0, None));
        let mut opened = saved_and_opened(&s);
        let a = opened.construction().find("a").unwrap().0;
        assert!(opened.set_slider(a, 2.0, None), "{make}");
        let p = opened.construction().find("P").expect(make);
        let value = opened.construction().get(p).unwrap().value.as_point();
        assert!(value.is_some(), "{make}: {value:?}");
        if !back.is_empty() {
            assert_eq!(output(&opened.cas_rows()[2]), back, "{make}");
        }
    }
}

/// K2: «Lag glider» tilbys bare der glideren kan virke. På en graf følger punktet glideren; på en
/// implisitt kurve tar `PunktPå(k, a)` et fast x, så en ukjent a er et ukjent navn.
#[test]
fn a_slider_is_offered_on_a_graph_but_not_for_the_anchor_on_an_implicit_curve() {
    let mut s = Session::new();
    put(&mut s, "f(x) := x^2");
    let row = put(&mut s, "P := PunktPå(f, a)");
    assert_eq!(row.undefined_names, ["a"], "{row:?}");
    let mut s = Session::new();
    let k = put(&mut s, "k: x^3 + y^3 = 3x y");
    assert!(k.error.is_none() && k.object.is_some(), "{k:?}");
    let row = put(&mut s, "P := PunktPå(k, a)");
    assert!(row.undefined_names.is_empty(), "{row:?}");
    assert_eq!(row.error.as_ref().map(|e| e.code.as_str()), Some("unknownName"), "{row:?}");
    // Med et fast x lages punktet på kurven.
    let row = put(&mut s, "Q := PunktPå(k, 1)");
    assert!(row.error.is_none(), "{row:?}");
}
