//! Regresjonsvisningen i CAS-panelet (docs/regresjon.md): tabellen skriver raden `data := {…}`,
//! modellene regnes ut med forklaringsgrad, forhåndsvisningen lager ingen objekter, og «Bruk
//! modellen» skriver en rad som følger dataene.

use setika_api::{
    CasMode, CasResult, CasRowDto, DrawItem, Language, ModelKind, ModelOptions, Session, Viewport,
};

fn rows(points: &[(&str, &str)]) -> Vec<[String; 2]> {
    points.iter().map(|(x, y)| [x.to_string(), y.to_string()]).collect()
}

fn ok(result: CasResult) -> CasRowDto {
    match result {
        CasResult::Ok { row } => *row,
        CasResult::Error { error, .. } => panic!("{error:?}"),
    }
}

fn options() -> ModelOptions {
    ModelOptions { degree: 2, direct: false, natural: false, custom: String::new() }
}

const VP: Viewport =
    Viewport { xmin: -1.0, xmax: 6.0, ymin: -1.0, ymax: 12.0, width_px: 700.0, height_px: 650.0 };

#[test]
fn the_table_writes_one_data_row() {
    let mut s = Session::new();
    // En tom tabell lager ingen rad.
    assert_eq!(s.regression_data_set(None, &rows(&[("", "")])).unwrap(), None);
    assert!(s.cas_rows().is_empty());

    // Desimaltegnet er punktum: `2,5` gir forklaringen, ingen rad.
    let comma = s.regression_data_set(None, &rows(&[("1", "2,5")])).unwrap_err();
    assert_eq!(comma.code, "decimalComma");
    assert!(s.cas_rows().is_empty());

    let id = s.regression_data_set(None, &rows(&[("1", "2.5")])).unwrap().unwrap();
    let all = s.cas_rows();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].input, "data := {(1, 2.5)}");
    assert_eq!(all[0].object, Some(id));

    // Nye og rettede verdier går i samme rad; halvtomme rader blir en feil, ikke en rad.
    let same = s.regression_data_set(Some(id), &rows(&[("1", "2"), ("2", "4"), ("", "")]));
    assert_eq!(same.unwrap(), Some(id));
    assert_eq!(s.cas_rows()[0].input, "data := {(1, 2), (2, 4)}");
    assert!(s.regression_data_set(Some(id), &rows(&[("1", "2"), ("2", "")])).is_err());
    assert_eq!(s.cas_rows().len(), 1);

    // «+ Nytt»: et nytt datasett får neste navn.
    let second = s.regression_data_set(None, &rows(&[("0", "1")])).unwrap().unwrap();
    assert_ne!(second, id);
    assert_eq!(s.cas_rows()[1].input, "data_2 := {(0, 1)}");
    let sets: Vec<_> = s.regression_datasets().into_iter().map(|d| d.name).collect();
    assert_eq!(sets, ["data", "data_2"]);
    // Med egen farge.
    let color =
        |id: u64| s.construction().objects().find(|o| o.id.0 == id).unwrap().style.color.clone();
    assert_ne!(color(id), color(second));

    // Et tømt datasett er fortsatt et datasett, så tabellen holder på det.
    s.regression_data_set(Some(id), &rows(&[("", "")])).unwrap();
    let emptied = s.regression_datasets().into_iter().find(|d| d.id == id).expect("tømt datasett");
    assert!(emptied.rows.is_empty());
    assert_eq!(s.regression_data_set(Some(id), &rows(&[("3", "4")])).unwrap(), Some(id));
    assert_eq!(s.cas_rows()[0].input, "data := {(3, 4)}");
}

#[test]
fn models_are_listed_with_r_squared_or_a_reason() {
    let mut s = Session::new();
    let points = rows(&[("1", "2"), ("2", "4.1"), ("3", "5.9"), ("4", "8.2")]);
    let id = s.regression_data_set(None, &points).unwrap().unwrap();
    let models = s.regression_models(id, &options()).unwrap();
    let kinds: Vec<_> = models.iter().map(|m| m.kind).collect();
    assert_eq!(kinds, setika_api::MODEL_KINDS);
    let get = |kind| models.iter().find(|m| m.kind == kind).unwrap();
    assert_eq!(get(ModelKind::Linear).command, "RegLin(data)");
    assert_eq!(get(ModelKind::Polynomial).command, "RegPoly(data; 2)");
    assert!(get(ModelKind::Proportional).r_squared.unwrap() > 0.99);
    // Harmonisk trenger variasjon som passer en sinus; uten den står grunnen. Med fire punkter og
    // fire konstanter sier R² ingenting.
    let sine = get(ModelKind::Sine);
    assert!(sine.fitted || sine.error.is_some());
    assert_eq!(sine.r_squared, None);
    // Den egne modellen er ikke skrevet ennå.
    let custom = get(ModelKind::Custom);
    assert_eq!((custom.r_squared, &custom.error), (None, &None));

    // Ingen av forsøkene blir objekter eller rader.
    let before = s.construction().objects().count();
    let custom = ModelOptions { custom: "a x + b".into(), direct: false, natural: true, degree: 9 };
    let models = s.regression_models(id, &custom).unwrap();
    let get = |kind| models.iter().find(|m| m.kind == kind).unwrap();
    assert!(get(ModelKind::Custom).r_squared.unwrap() > 0.99);
    assert_eq!(get(ModelKind::Exponential).command, "RegEkspE(data)");
    // Graden holdes innenfor 2–7.
    assert_eq!(get(ModelKind::Polynomial).command, "RegPoly(data; 7)");
    assert_eq!(s.construction().objects().count(), before);
    assert_eq!(s.cas_rows().len(), 1);

    // Data som ikke passer en modell: grunnen står ved modellen.
    let zero = s.regression_data_set(None, &rows(&[("0", "1"), ("1", "2")])).unwrap().unwrap();
    let models = s.regression_models(zero, &options()).unwrap();
    let inverse = models.iter().find(|m| m.kind == ModelKind::InverseProportional).unwrap();
    assert_eq!(inverse.r_squared, None);
    assert!(inverse.error.as_ref().is_some_and(|e| e.code.contains("zeroX")), "{inverse:?}");
}

/// Modellvalget (D338): fast rekkefølge, ikke sortert etter R², og modeller som ikke kan brukes,
/// har grunnen.
#[test]
fn the_choice_has_a_fixed_order_and_reasons() {
    use ModelKind as K;
    let mut s = Session::new();
    // Et datasett der Potens og Logaritmisk passer bedre enn Lineær; rekkefølgen står likevel.
    let id = s
        .regression_data_set(None, &rows(&[("0", "1"), ("1", "3"), ("2", "4"), ("3", "4.6")]))
        .unwrap()
        .unwrap();
    let models = s.regression_models(id, &options()).unwrap();
    let kinds: Vec<_> = models.iter().map(|m| m.kind).collect();
    let order = [
        K::Linear,
        K::Polynomial,
        K::Exponential,
        K::Power,
        K::Proportional,
        K::InverseProportional,
        K::Logarithmic,
        K::Logistic,
        K::Sine,
        K::Custom,
    ];
    assert_eq!(kinds, order);
    // x = 0 i dataene: modellene med ln x eller x i nevneren er grå med grunnen.
    for kind in [K::Power, K::InverseProportional, K::Logarithmic] {
        let m = models.iter().find(|m| m.kind == kind).unwrap();
        assert!(!m.fitted && m.error.is_some() && m.expression.is_none(), "{m:?}");
    }
}

/// R² sier ingenting når modellen treffer alle punktene uansett, og vises da som «–» (`None`).
#[test]
fn r_squared_is_none_when_it_says_nothing() {
    use ModelKind as K;
    let mut s = Session::new();
    let r2 = |s: &Session, id, kind, o: &ModelOptions| {
        let models = s.regression_models(id, o).unwrap();
        let m = models.into_iter().find(|m| m.kind == kind).unwrap();
        assert!(m.fitted, "{m:?}");
        m.r_squared
    };
    // Ett punkt: proporsjonal og omvendt proporsjonal gikk før gjennom det med R² = 1.
    let one = s.regression_data_set(None, &rows(&[("2", "3")])).unwrap().unwrap();
    assert_eq!(r2(&s, one, K::Proportional, &options()), None);
    assert_eq!(r2(&s, one, K::InverseProportional, &options()), None);
    // To punkter: en rett linje går alltid gjennom begge.
    let two = s.regression_data_set(None, &rows(&[("1", "2"), ("2", "5")])).unwrap().unwrap();
    assert_eq!(r2(&s, two, K::Linear, &options()), None);
    assert!(r2(&s, two, K::Proportional, &options()).is_some());
    // Tre punkter og grad 2; to like punkter teller som ett.
    let three = s
        .regression_data_set(None, &rows(&[("1", "2"), ("2", "5"), ("3", "4"), ("3", "4")]))
        .unwrap()
        .unwrap();
    assert_eq!(r2(&s, three, K::Polynomial, &options()), None);
    assert!(r2(&s, three, K::Linear, &options()).is_some());
    // Egen modell: konstantene telles.
    let custom = ModelOptions { custom: "a x^2 + b x + c".into(), ..options() };
    assert_eq!(r2(&s, three, K::Custom, &custom), None);
    let custom = ModelOptions { custom: "a x + b".into(), ..options() };
    assert!(r2(&s, three, K::Custom, &custom).is_some());
    // Negativ R² sier ingenting og vises som «–» (stedfortrederen 2026-12-18, erstatter Q13).
    let falling = s
        .regression_data_set(None, &rows(&[("1", "10"), ("2", "9"), ("3", "8"), ("4", "7")]))
        .unwrap()
        .unwrap();
    assert_eq!(r2(&s, falling, K::Proportional, &options()), None);
}

/// «Velg denne modellen» gir funksjonen modellvalget viste, med samme uttrykk, også med formvalg.
#[test]
fn choosing_gives_the_function_that_was_shown() {
    use ModelKind as K;
    let mut s = Session::new();
    let points = rows(&[("1", "13.4"), ("2", "15.2"), ("3", "16.6"), ("4", "18.9"), ("5", "21")]);
    let id = s.regression_data_set(None, &points).unwrap().unwrap();
    let cases = [
        (K::Exponential, options(), "RegEksp(data)"),
        (K::Exponential, ModelOptions { natural: true, ..options() }, "RegEkspE(data)"),
        (K::Power, ModelOptions { direct: true, ..options() }, "RegPot(data; \"L2\")"),
        (K::Polynomial, ModelOptions { degree: 3, ..options() }, "RegPoly(data; 3)"),
        (K::Linear, options(), "RegLin(data)"),
    ];
    for (kind, o, command) in cases {
        let shown = s.regression_models(id, &o).unwrap().into_iter().find(|m| m.kind == kind);
        let shown = shown.unwrap().expression.expect("uttrykk");
        let row = ok(s.regression_apply(id, kind, &o));
        let name = row.input.split('(').next().unwrap().to_owned();
        assert_eq!(row.input, format!("{name}(x) := {command}"));
        assert_eq!(row.result[0].value.text, format!("{name}(x) = {}", shown.text));
        assert_eq!(row.result[0].value.latex, format!("{name}(x) = {}", shown.latex));
    }
}

#[test]
fn english_command_names() {
    let mut s = Session::new();
    s.set_language(Language::En);
    let id = s.regression_data_set(None, &rows(&[("1", "2"), ("2", "4")])).unwrap().unwrap();
    let models = s.regression_models(id, &options()).unwrap();
    assert_eq!(models[0].command, "FitLine(data)");
}

#[test]
fn the_overlay_is_dashed_and_creates_nothing() {
    let mut s = Session::new();
    let points = rows(&[("1", "2"), ("2", "4"), ("3", "6.5"), ("4", "8")]);
    let id = s.regression_data_set(None, &points).unwrap().unwrap();
    let before = s.construction().objects().count();
    let list = s.regression_overlay(id, Some((ModelKind::Linear, &options())), Some(1), &VP);
    assert_eq!(s.construction().objects().count(), before);
    let lines: Vec<_> = list
        .items
        .iter()
        .filter_map(|i| match i {
            DrawItem::Polyline { style, object, .. } => Some((style.dash.is_some(), *object)),
            _ => None,
        })
        .collect();
    assert!(!lines.is_empty());
    assert!(lines.iter().all(|&(dashed, object)| dashed && object.is_none()));
    // Raden som er valgt i tabellen, ringes inn i grafikken.
    let ring = list.items.iter().find_map(|i| match i {
        DrawItem::Marker { pos, object: None, .. } => Some(*pos),
        _ => None,
    });
    assert_eq!(ring, Some([2.0, 4.0]));
}

#[test]
fn measured_points_cannot_be_dragged() {
    let mut s = Session::new();
    let id = s.regression_data_set(None, &rows(&[("1", "2"), ("2", "4")])).unwrap().unwrap();
    // Å dra listen flytter ingenting (Q7).
    assert!(!s.drag_object(id, 1.0, 1.0, 1));
    assert_eq!(s.cas_rows()[0].input, "data := {(1, 2), (2, 4)}");
    let list = s.draw_list("graphics", &VP);
    let draggable = list.items.iter().any(|i| {
        matches!(
            i,
            DrawItem::Point { draggable: true, .. } | DrawItem::Marker { draggable: true, .. }
        )
    });
    assert!(!draggable);
}

#[test]
fn apply_writes_a_function_row_that_follows_the_data() {
    let mut s = Session::new();
    let id = s.regression_data_set(None, &rows(&[("1", "2"), ("2", "4")])).unwrap().unwrap();
    let row = ok(s.regression_apply(id, ModelKind::Linear, &options()));
    assert_eq!(row.input, "f(x) := RegLin(data)");
    let again = ok(s.regression_apply(id, ModelKind::Proportional, &options()));
    assert_eq!(again.input, "g(x) := RegProp(data)");
    let check = |s: &mut Session| {
        let n = s.cas_rows().len() + 1;
        ok(s.cas_eval(n, "f(10)", CasMode::Exact)).result[0].value.text.clone()
    };
    assert_eq!(check(&mut s), "20");
    s.regression_data_set(Some(id), &rows(&[("1", "2"), ("2", "5")])).unwrap();
    assert_eq!(s.cas_rows()[0].input, "data := {(1, 2), (2, 5)}");
    assert_eq!(check(&mut s), "29");
    // Tømmes tabellen, blir dataraden og modellene stående.
    s.regression_data_set(Some(id), &rows(&[("", "")])).unwrap();
    assert_eq!(s.cas_rows()[0].input, "data := {}");
    assert!(s.cas_rows().iter().any(|r| r.input == "f(x) := RegLin(data)"));
}

#[test]
fn constant_values_fit_with_undefined_r_squared() {
    let mut s = Session::new();
    let points = rows(&[("1", "5"), ("2", "5"), ("3", "5")]);
    let id = s.regression_data_set(None, &points).unwrap().unwrap();
    let models = s.regression_models(id, &options()).unwrap();
    let get = |kind| models.iter().find(|m| m.kind == kind).unwrap();
    // y = kx treffer ikke de like verdiene: R² er ikke definert, men modellen kan brukes.
    let proportional = get(ModelKind::Proportional);
    assert!(proportional.fitted && proportional.error.is_none(), "{proportional:?}");
    assert_eq!(proportional.r_squared, None);
    // En vannrett linje treffer dem, men uten variasjon i y sier R² ingenting (0/0): «–», og
    // modellen kan fortsatt velges.
    let linear = get(ModelKind::Linear);
    assert!(linear.fitted && linear.error.is_none(), "{linear:?}");
    assert_eq!(linear.r_squared, None);
    assert!(models.iter().all(|m| m.r_squared.is_none()), "{models:?}");
    let overlay = s.regression_overlay(id, Some((ModelKind::Proportional, &options())), None, &VP);
    assert!(overlay.items.iter().any(|i| matches!(i, DrawItem::Polyline { .. })));
    let row = ok(s.regression_apply(id, ModelKind::Proportional, &options()));
    assert_eq!(row.input, "f(x) := RegProp(data)");
    assert_eq!(value_at(&mut s, "f", "7"), "15");
}

#[test]
fn a_list_with_exact_values_can_be_opened_and_stays_exact() {
    let mut s = Session::new();
    let row = ok(s.cas_eval(1, "data := {(1/2, 2), (1, 4), (3/2, log(2, 64))}", CasMode::Exact));
    let id = row.object.unwrap();
    let set = s.regression_datasets().into_iter().find(|d| d.id == id).expect("datasettet");
    assert_eq!(set.rows[0], ["1/2".to_owned(), "2".to_owned()]);
    // Åpning endrer ingenting; en retting beholder uttrykkene.
    assert_eq!(s.cas_rows()[0].input, "data := {(1/2, 2), (1, 4), (3/2, log(2, 64))}");
    let mut edited = set.rows;
    edited[1][1] = "4.5".into();
    s.regression_data_set(Some(id), &edited).unwrap();
    assert_eq!(s.cas_rows()[0].input, "data := {(1/2, 2), (1, 4.5), (3/2, log(2, 64))}");
    let models = s.regression_models(id, &options()).unwrap();
    assert!(models.iter().find(|m| m.kind == ModelKind::Linear).unwrap().fitted);
}

#[test]
fn too_many_points_are_refused_whole() {
    let mut s = Session::new();
    let id = s.regression_data_set(None, &rows(&[("1", "2")])).unwrap().unwrap();
    let many: Vec<[String; 2]> = (0..1001).map(|i| [i.to_string(), "1".to_owned()]).collect();
    let error = s.regression_data_set(Some(id), &many).unwrap_err();
    assert!(error.code.contains("tooManyPoints"), "{error:?}");
    assert_eq!(s.cas_rows()[0].input, "data := {(1, 2)}");
    // Akkurat grensen går.
    assert!(s.regression_data_set(Some(id), &many[..1000]).is_ok());
}

#[test]
fn a_subtask_marker_holding_the_data_is_not_overwritten() {
    let mut s = Session::new();
    let id = s.regression_data_set(None, &rows(&[("1", "2"), ("2", "4")])).unwrap().unwrap();
    ok(s.regression_apply(id, ModelKind::Linear, &options()));
    // Dataraden skrives om til et deloppgavemerke; det holder listen skjult for modellen.
    ok(s.cas_eval(1, "b)", CasMode::Exact));
    assert!(s.construction().get(setika_geo::ObjectId(id)).is_some(), "listen holdes skjult");
    assert!(s.regression_datasets().iter().all(|d| d.id != id));
    assert!(s.regression_data_set(Some(id), &rows(&[("1", "3")])).is_err());
    assert_eq!(s.cas_rows()[0].input, "b)");
}

/// Funksjonsverdien `name(x)` regnet i en ny CAS-rad.
fn value_at(s: &mut Session, name: &str, x: &str) -> String {
    let n = s.cas_rows().len() + 1;
    ok(s.cas_eval(n, &format!("{name}({x})"), CasMode::Exact)).result[0].value.text.clone()
}

#[test]
fn a_custom_model_keeps_its_constants_when_applied() {
    // En tidligere rad `a := 100` settes ikke inn for konstanten `a` i modellen.
    let mut s = Session::new();
    ok(s.cas_eval(1, "a := 100", CasMode::Exact));
    let points = rows(&[("0", "1"), ("1", "3"), ("2", "5"), ("3", "7")]);
    let id = s.regression_data_set(None, &points).unwrap().unwrap();
    let custom = ModelOptions { custom: "a x + b".into(), ..options() };
    let models = s.regression_models(id, &custom).unwrap();
    let preview = models.iter().find(|m| m.kind == ModelKind::Custom).unwrap();
    assert!((preview.r_squared.unwrap() - 1.0).abs() < 1e-9, "{preview:?}");
    let row = ok(s.regression_apply(id, ModelKind::Custom, &custom));
    let f = row.object.expect("funksjonen");
    let applied = s.construction().regression_r_squared(setika_geo::ObjectId(f));
    assert!((applied.unwrap() - 1.0).abs() < 1e-9, "{applied:?}");
    let name = row.input[..1].to_owned();
    assert_eq!(value_at(&mut s, &name, "10"), "21");
}

/// Årstall som x-verdier: modellen som skrives, bommer ikke på grunn av avrunding (flyttet fra
/// statistikkdialogens regresjon, D348).
#[test]
fn a_regression_on_years_is_not_ruined_by_rounding() {
    use ModelKind as K;
    let points =
        rows(&[("2000", "10"), ("2005", "23"), ("2010", "41"), ("2015", "64"), ("2020", "92")]);
    for (kind, o) in [(K::Linear, options()), (K::Polynomial, options())] {
        let mut s = Session::new();
        let id = s.regression_data_set(None, &points).unwrap().unwrap();
        let row = ok(s.regression_apply(id, kind, &o));
        let name = row.input.split('(').next().unwrap().to_owned();
        let n = s.cas_rows().len() + 1;
        let at = ok(s.cas_eval(n, &format!("{name}(2010)"), CasMode::Numeric));
        let value: f64 = at.result[0].value.text.parse().expect("et tall");
        assert!((value - 43.0).abs() < 4.0, "{kind:?}: {value}");
    }
}

#[test]
fn direct_fit_is_saved_in_the_row() {
    for kind in [ModelKind::Power, ModelKind::Exponential] {
        let mut s = Session::new();
        let id = s
            .regression_data_set(None, &rows(&[("1", "2"), ("2", "5"), ("3", "8"), ("4", "20")]))
            .unwrap()
            .unwrap();
        let opts = ModelOptions { direct: true, ..options() };
        let model =
            s.regression_models(id, &opts).unwrap().into_iter().find(|m| m.kind == kind).unwrap();
        assert!(model.r_squared.is_some(), "{model:?}");
        let row = ok(s.regression_apply(id, kind, &opts));
        assert!(row.input.contains(&model.command), "{}", row.input);
        assert!(row.input.contains("L2"));
    }
}

// E80: svaret sier om oppgaven har andre figurer enn datasettet, så panelet lar målestokken stå.
#[test]
fn the_data_reply_says_whether_the_task_has_other_figures() {
    use serde_json::json;
    let mut h = setika_api::Host::new(None);
    let set = |h: &mut setika_api::Host, id: serde_json::Value, rows: serde_json::Value| {
        let args = json!({ "id": id, "rows": rows, "points": [] });
        crate::common::rpc(h, "regression_data_set", args)
    };
    let first = set(&mut h, json!(null), json!([["1", "2"], ["2", "3"]]));
    assert_eq!(first["shared"], false, "{first}");
    // Datasettet selv teller ikke.
    let again = set(&mut h, first["id"].clone(), json!([["1", "2"], ["2", "4"]]));
    assert_eq!(again["shared"], false, "{again}");
    // Heller ikke modellen fra «Velg denne modellen», som følger datasettet.
    let id = first["id"].as_u64().unwrap();
    ok(h.session.regression_apply(id, ModelKind::Linear, &options()));
    let model = set(&mut h, first["id"].clone(), json!([["1", "2"], ["2", "4.5"]]));
    assert_eq!(model["shared"], false, "{model}");
    // Men det som bygger på modellen, er elevens egen figur (Astra F2, api).
    crate::common::put(&mut h.session, "Sirkel((0, 0), f(1))");
    let built = set(&mut h, first["id"].clone(), json!([["1", "2"], ["2", "4.6"]]));
    assert_eq!(built["shared"], true, "{built}");
    crate::common::put(&mut h.session, "Sirkel((0, 0), 1)");
    let shared = set(&mut h, first["id"].clone(), json!([["1", "2"], ["2", "5"]]));
    assert_eq!(shared["shared"], true, "{shared}");
}

/// Negativ R² (y = kx gjennom data langt fra origo) sier ingenting og vises som «–», men modellen
/// kan fortsatt velges.
#[test]
fn negative_r_squared_is_none() {
    let mut s = Session::new();
    let points = rows(&[("1", "10"), ("2", "11"), ("3", "12")]);
    let id = s.regression_data_set(None, &points).unwrap().unwrap();
    let models = s.regression_models(id, &options()).unwrap();
    let get = |kind| models.iter().find(|m| m.kind == kind).unwrap();
    let proportional = get(ModelKind::Proportional);
    assert!(proportional.fitted && proportional.error.is_none(), "{proportional:?}");
    assert_eq!(proportional.r_squared, None);
    assert!(get(ModelKind::Linear).r_squared.is_some_and(|r| (r - 1.).abs() < 1e-9));
    assert!(models.iter().all(|m| m.r_squared.is_none_or(|r| r >= 0.)), "{models:?}");
}

/// En for høy grad er et valg eleven kan rette: polynomet kan velges, så gradvelgeren nås (D338).
/// Med for få punkter til laveste grad er det dataene som ikke passer.
#[test]
fn a_degree_that_is_too_high_can_be_adjusted() {
    let mut s = Session::new();
    let four = rows(&[("1", "2"), ("2", "5"), ("3", "4"), ("4", "8")]);
    let id = s.regression_data_set(None, &four).unwrap().unwrap();
    let high = ModelOptions { degree: 7, ..options() };
    let models = s.regression_models(id, &high).unwrap();
    let get = |kind| models.iter().find(|m| m.kind == kind).unwrap();
    let polynomial = get(ModelKind::Polynomial);
    assert!(!polynomial.fitted && polynomial.error.is_some(), "{polynomial:?}");
    assert!(polynomial.adjustable, "{polynomial:?}");
    assert!(!get(ModelKind::Linear).adjustable);
    let two = rows(&[("1", "2"), ("2", "5")]);
    let id = s.regression_data_set(None, &two).unwrap().unwrap();
    let models = s.regression_models(id, &high).unwrap();
    let polynomial = models.iter().find(|m| m.kind == ModelKind::Polynomial).unwrap();
    assert!(polynomial.error.is_some() && !polynomial.adjustable, "{polynomial:?}");
}
