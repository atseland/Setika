//! Verdier som skal stemme med objektets type og dokumentets innstillinger.

mod common;

use setika_geo::{Construction, GeoValue, ObjectId, ObjectKind};

fn add(c: &mut Construction, text: &str) -> ObjectId {
    let expr = c.parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    c.input(expr).unwrap_or_else(|e| panic!("{text}: {e}"))[0]
}

#[test]
fn statistical_paths_follow_the_data() {
    let mut c = Construction::new();
    add(&mut c, "a=4");
    add(&mut c, "L={1,2,3,a}");
    let plots = [add(&mut c, "Histogram(L;2)"), add(&mut c, "Boksplott(L)")];
    for max in [4., 5.] {
        set(&mut c, "a", max);
        for id in plots {
            let Some(GeoValue::Locus(lines)) = c.value(id) else { panic!() };
            assert!(lines.iter().flatten().any(|p| (p.x - max).abs() < 1e-9), "{max} {lines:?}");
        }
    }
}

/// L4-C-3: klassegrenser og frekvenser; ulik bredde gir frekvenstetthet som høyde.
#[test]
fn grouped_histogram_uses_frequency_density() {
    let mut c = Construction::new();
    let id = add(&mut c, "Histogram({0,10,20,50};{5,8,3})");
    let Some(GeoValue::Locus(bars)) = c.value(id) else { panic!() };
    let heights: Vec<f64> = bars.iter().map(|b| b[1].y).collect();
    assert_eq!(bars.len(), 3);
    for (h, want) in heights.iter().zip([0.5, 0.8, 0.1]) {
        assert!((h - want).abs() < 1e-12, "{heights:?}");
    }
    assert!((bars[2][2].x - 50.0).abs() < 1e-12);
    // Feil antall frekvenser gir en feilmelding.
    let expr = c.parse("Histogram({0,10,20,50};{5,8})").unwrap();
    assert!(c.input(expr).is_err());
}

/// Søylene i et histogram som `(start, slutt, høyde)`.
fn bars(c: &Construction, id: ObjectId) -> Vec<(f64, f64, f64)> {
    let Some(GeoValue::Locus(bars)) = c.value(id) else { panic!("{:?}", c.value(id)) };
    bars.iter().map(|b| (b[0].x, b[2].x, b[1].y)).collect()
}

/// Feilkoden og verdiene fra en inntasting som skal avvises.
fn refusal(c: &mut Construction, text: &str) -> setika_expr::Message {
    let expr = c.parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    match c.input(expr) {
        Err(setika_geo::GeoError::InvalidExpression(m)) => m,
        other => panic!("{text}: {other:?}"),
    }
}

/// E24: `Histogram(rådata; klassegrenser)`. To lister leses som rådata eller som grupperte data
/// når bare én lesning går, og avvises med begge skrivemåtene når begge går (PLs valg).
#[test]
fn a_histogram_reads_raw_data_with_class_limits_and_never_guesses() {
    let mut c = Construction::new();
    // Fem verdier og tre grenser passer ikke grupperingsformen: rådata.
    let raw = add(&mut c, "Histogram({1,2,2,3,7};{0,4,8})");
    assert_eq!(bars(&c, raw), vec![(0., 4., 4.), (4., 8., 1.)]);
    // Frekvensene stiger ikke, så de kan ikke være grenser: grupperte data som før.
    let grouped = add(&mut c, "Histogram({0,10,20,40};{5,8,3})");
    assert_eq!(bars(&c, grouped), vec![(0., 10., 0.5), (10., 20., 0.8), (20., 40., 0.15)]);
    // Som rådata ville 0 og 30 falt utenfor grensene 2 til 8, så bare den grupperte lesningen går.
    let wide = add(&mut c, "Histogram({0,10,20,30};{2,5,8})");
    assert_eq!(bars(&c, wide), vec![(0., 10., 2.), (10., 20., 5.), (20., 30., 8.)]);
    // Begge lesningene går: feilkoden viser begge skrivemåtene ferdig utfylt.
    let m = refusal(&mut c, "Histogram({1,2,3,4};{0,2,5})");
    assert_eq!(m.code, "geo.histogramAmbiguous");
    let text = |k: &str| format!("{:?}", m.params[k]);
    assert!(text("data").contains("{1, 2, 3, 4}"), "{m:?}");
    assert!(text("other").contains("{0, 2, 5}"), "{m:?}");
    // Ordet avgjør: rådata (ulik bredde gir frekvenstetthet) eller frekvenser.
    let as_raw = add(&mut c, "Histogram({1,2,3,4};{0,2,5},rådata)");
    assert_eq!(bars(&c, as_raw), vec![(0., 2., 0.5), (2., 5., 1.)]);
    let as_data = add(&mut c, "Histogram({1,2,3,4};{0,2,5},data)");
    assert_eq!(bars(&c, as_data), bars(&c, as_raw));
    let named_raw = add(&mut c, "h=Histogram({1,2,3,4};{0,2,5},rådata)");
    assert_eq!(bars(&c, named_raw), bars(&c, as_raw));
    assert!(c.find("rådata").is_none(), "ordet skal ikke bli en glider");
    let as_grouped = add(&mut c, "Histogram({1,2,3,4};{0,2,5},frekvenser)");
    assert_eq!(bars(&c, as_grouped), vec![(1., 2., 0.), (2., 3., 2.), (3., 4., 5.)]);
    assert_eq!(refusal(&mut c, "Histogram({1,2,3,4};{0,2,5},3)").code, "histogram.forms");
    // Verdier utenfor grensene ville falt bort uten at det synes.
    assert_eq!(refusal(&mut c, "Histogram({1,9};{0,4,8})").code, "geo.histogramOutside");
    assert_eq!(refusal(&mut c, "Histogram({1,9};{0,4,8},rådata)").code, "geo.histogramOutside");
    // Lister med navn følger glideren; går en verdi ut av grensene, er histogrammet udefinert.
    add(&mut c, "a=3");
    add(&mut c, "L={1,2,a}");
    add(&mut c, "G={0,2,4}");
    let named = add(&mut c, "Histogram(L;G)");
    assert_eq!(bars(&c, named), vec![(0., 2., 1.), (2., 4., 2.)]);
    set(&mut c, "a", 1.);
    assert_eq!(bars(&c, named), vec![(0., 2., 2.), (2., 4., 1.)]);
    set(&mut c, "a", -1.);
    assert!(!c.value(named).is_some_and(GeoValue::is_defined), "{:?}", c.value(named));
}

/// E24, G1: lesningen velges ved inntasting og står i definisjonen. Gjør en glider formen ugyldig,
/// er histogrammet udefinert; det blir ikke et annet diagram.
#[test]
fn a_histogram_keeps_its_reading_when_a_slider_breaks_the_form() {
    let mut c = Construction::new();
    add(&mut c, "a=0");
    let id = add(&mut c, "Histogram({a,2,3};{1,4})");
    assert_eq!(bars(&c, id), vec![(0., 2., 0.5), (2., 3., 4.)]);
    set(&mut c, "a", 2.5);
    assert!(!c.value(id).is_some_and(GeoValue::is_defined), "{:?}", c.value(id));
    set(&mut c, "a", 1.);
    assert_eq!(bars(&c, id), vec![(1., 2., 1.), (2., 3., 4.)]);
    // Uten ord er det grupperte data, og teksten står slik eleven skrev den.
    let text = setika_expr::to_text(&c.definition_expr(id).unwrap());
    assert!(!text.contains("frekvenser"), "{text}");
    // Lengdene passer grupperingsformen, men grensene stiger ikke: bare rådata går, og ordet
    // legges inn så lesningen står fast.
    add(&mut c, "b=3");
    let raw = add(&mut c, "Histogram({b,1,2,4};{0,2,5})");
    assert_eq!(bars(&c, raw), vec![(0., 2., 0.5), (2., 5., 1.)]);
    let text = setika_expr::to_text(&c.definition_expr(raw).unwrap());
    assert!(text.ends_with(", rådata)"), "{text}");
    // `b = 0` ville gjort grupperte data gyldige; lesningen er likevel rådata.
    set(&mut c, "b", 0.);
    assert_eq!(bars(&c, raw), vec![(0., 2., 1.), (2., 5., 2. / 3.)]);
    // P1: en liste som endrer lengde, gjør ikke grupperte data om til rådata; histogrammet blir
    // udefinert til listene passer lesningen igjen.
    add(&mut c, "p={1,2,6}");
    add(&mut c, "q={0,5}");
    let grouped = add(&mut c, "Histogram(p;q)");
    assert_eq!(bars(&c, grouped), vec![(1., 2., 0.), (2., 6., 1.25)]);
    let q = c.find("q").unwrap();
    c.redefine(q, setika_geo::Definition::Expression(c.parse("{0,5,10}").unwrap())).unwrap();
    assert!(!c.value(grouped).is_some_and(GeoValue::is_defined), "{:?}", c.value(grouped));
    c.redefine(q, setika_geo::Definition::Expression(c.parse("{3,5}").unwrap())).unwrap();
    assert_eq!(bars(&c, grouped), vec![(1., 2., 3.), (2., 6., 1.25)]);
    // Og motsatt: rådata blir ikke grupperte data når grensene får grupperingsformen.
    add(&mut c, "r={1,2,3}");
    add(&mut c, "l={0,2,4,5}");
    let raw = add(&mut c, "Histogram(r;l)");
    assert_eq!(bars(&c, raw), vec![(0., 2., 0.5), (2., 4., 1.), (4., 5., 0.)]);
    let l = c.find("l").unwrap();
    c.redefine(l, setika_geo::Definition::Expression(c.parse("{0,5}").unwrap())).unwrap();
    assert_eq!(bars(&c, raw), vec![(0., 5., 3.)]);
}

#[test]
fn matrix_figures_follow_entries() {
    let mut c = Construction::new();
    for s in [
        "a=2",
        "M=[[a,0],[0,1]]",
        "A=(1,0)",
        "B=(0,1)",
        "C=(0,0)",
        "p=Mangekant(A,B,C)",
        "l=Linje(A,B)",
        "s=Linjestykke(A,B)",
        "k=Sirkel(C,1)",
        "q:x^2+2*y^2=1",
    ] {
        add(&mut c, s);
    }
    for s in ["M*p", "M*l", "M*s", "M*k", "M*q"] {
        let id = add(&mut c, s);
        let before = c.value(id).unwrap().clone();
        assert!(before.is_defined(), "{s}");
        set(&mut c, "a", 3.);
        assert_ne!(c.value(id).unwrap(), &before, "{s}");
        set(&mut c, "a", 2.);
    }
}

fn set(c: &mut Construction, name: &str, value: f64) {
    let id = c.find(name).unwrap();
    c.set_number(id, value).unwrap();
}

#[expect(clippy::float_cmp, reason = "n er et heltall")]
#[test]
fn an_element_with_a_variable_number_never_has_the_wrong_type() {
    for start in [2.0, 1.0] {
        let mut c = Construction::new();
        add(&mut c, "A = (1, 2)");
        add(&mut c, "l = {A, 7}");
        add(&mut c, &format!("n = {start}"));
        // Leddene i lista har ulik type, og nummeret kan endres: objektet er et tall.
        let w = add(&mut c, "w = Element(l; n)");
        assert_eq!(c.get(w).unwrap().kind, ObjectKind::Number);
        for n in [1.0, 2.0, 1.0, 2.0] {
            set(&mut c, "n", n);
            let value = c.value(w).unwrap();
            let expected = if n == 2.0 { GeoValue::Number(7.0) } else { GeoValue::Undefined };
            assert_eq!(*value, expected, "n = {n}");
        }
    }
    // Er alle leddene punkter, følger objektet nummeret.
    let mut c = Construction::new();
    add(&mut c, "l = {(1, 2), (3, 4)}");
    add(&mut c, "n = 1");
    let w = add(&mut c, "w = Element(l; n)");
    set(&mut c, "n", 2.0);
    assert_eq!(c.value(w).and_then(GeoValue::as_point), Some(common::pt(3.0, 4.0)));
}

#[test]
fn every_name_of_the_numeric_command_keeps_a_matrix() {
    for name in ["Numerisk", "Numeric", "Tilnærm"] {
        let mut c = Construction::new();
        add(&mut c, "M = [[1, 2], [3, 4]]");
        let n = add(&mut c, &format!("N = {name}(M)"));
        assert_eq!(c.get(n).unwrap().kind, ObjectKind::Matrix, "{name}");
        assert!(c.value(n).unwrap().is_defined(), "{name}");
    }
}

#[test]
fn a_cancelled_group_follows_the_angle_unit() {
    let mut c = Construction::new();
    let a = add(&mut c, "a = sin(90)");
    let radians = c.value(a).unwrap().as_number().unwrap();
    c.begin_group();
    c.set_degrees(true);
    c.cancel_group();
    assert!(c.degrees());
    assert_eq!(c.value(a).unwrap().as_number(), Some(1.0), "radianverdien var {radians}");
    // Også gjennom en transaksjon som feiler.
    let failed: Result<(), _> = c.transaction(|c| {
        c.set_degrees(false);
        Err(setika_geo::GeoError::NotDraggable)
    });
    assert!(failed.is_err());
    assert_eq!(c.value(a).unwrap().as_number(), Some(radians));
}

/// Midthøyden til boksplottet (medianstreken står midt i boksen).
fn box_mid(c: &Construction, id: ObjectId) -> f64 {
    let Some(GeoValue::Locus(lines)) = c.value(id) else { panic!("{:?}", c.value(id)) };
    lines[2][0].y.midpoint(lines[2][1].y)
}

/// #73: to boksplott står over hverandre i konstruksjonsrekkefølge, ikke oppå hverandre. Slettes
/// det nederste, flytter det andre ned; angring gir den gamle plassen igjen.
#[test]
fn box_plots_stack_in_the_order_they_were_made() {
    let mut c = Construction::new();
    let first = add(&mut c, "Boksplott({10,12,15,18,22})");
    add(&mut c, "a=2");
    let second = add(&mut c, "Boksplott({8,9,11,14,25})");
    assert_eq!((box_mid(&c, first), box_mid(&c, second)), (1., 3.));
    // Skjult teller det med: ingenting flytter seg.
    c.set_visible(first, false).unwrap();
    assert_eq!(box_mid(&c, second), 3.);
    // Med fila lest inn igjen står de på samme plass.
    let loaded = Construction::import(&c.export().unwrap(), Vec::new()).unwrap();
    let ids: Vec<ObjectId> =
        loaded.objects().filter(|o| o.kind == ObjectKind::Locus).map(|o| o.id).collect();
    assert_eq!(ids.iter().map(|id| box_mid(&loaded, *id)).collect::<Vec<_>>(), [1., 3.]);
    c.delete(first).unwrap();
    assert_eq!(box_mid(&c, second), 1.);
    assert!(c.undo());
    assert_eq!(box_mid(&c, second), 3.);
    // Et boksplott definert om til noe annet gir også plassen fra seg.
    c.edit_input(first, c.parse("{1,2}").unwrap()).unwrap();
    assert_eq!(box_mid(&c, second), 1.);
}
