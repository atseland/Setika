//! Punkt på en funksjonsgraf (E21): `x` er parameteren, `y = f(x)`.

mod common;

use common::*;
use setika_geo::{
    Construction, Definition as D, GeoError, GeoValue, ObjectId, ObjectKind as K, SliderSpec, Tool,
    ToolOutcome, ToolSession,
};

const TOL: f64 = 0.1;

#[track_caller]
fn input(c: &mut Construction, text: &str) -> Vec<ObjectId> {
    let expr = c.parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    c.input(expr).unwrap_or_else(|e| panic!("{text}: {e}"))
}

#[track_caller]
fn one(c: &mut Construction, text: &str) -> ObjectId {
    input(c, text)[0]
}

fn click(s: &mut ToolSession, c: &mut Construction, x: f64, y: f64) -> ToolOutcome {
    s.click_world(c, pt(x, y), TOL).expect("klikket lykkes")
}

#[track_caller]
fn run(c: &mut Construction, tool: Tool, clicks: &[(f64, f64)]) -> Vec<ObjectId> {
    let mut s = ToolSession::new(tool);
    let (last, first) = clicks.split_last().expect("minst ett klikk");
    for (x, y) in first {
        assert_eq!(click(&mut s, c, *x, *y), ToolOutcome::Pending);
    }
    match click(&mut s, c, last.0, last.1) {
        ToolOutcome::Created(ids) => ids,
        other => panic!("ikke fullført: {other:?}"),
    }
}

/// Lagre og last; alt kommer likt tilbake.
#[track_caller]
fn roundtrip(c: &Construction) {
    let records = c.export().unwrap();
    let copy = Construction::import(&records, Vec::new()).unwrap_or_else(|e| panic!("{e}"));
    for o in c.objects() {
        let other = copy.get(copy.find(&o.name).unwrap()).unwrap();
        assert_eq!(other.definition, o.definition, "{}", o.name);
        assert_eq!(other.value, o.value, "{}", o.name);
    }
}

fn line_y(c: &Construction, id: ObjectId, x: f64) -> f64 {
    let l = c.value(id).and_then(GeoValue::as_linear).expect("linje");
    l.origin.y + (x - l.origin.x) * l.dir.y / l.dir.x
}

#[test]
fn written_point_on_a_function_graph_follows_the_function() {
    let mut c = Construction::new();
    let f = one(&mut c, "f(x) = x^2");
    let p = one(&mut c, "P = PunktPå(f, 1)");
    assert_eq!(c.get(p).unwrap().kind, K::Point);
    assert_point(&c, p, 1.0, 1.0);
    c.edit_input(f, c.parse("f(x) = x^3 + 1").unwrap()).unwrap();
    assert_point(&c, p, 1.0, 2.0);
    roundtrip(&c);
}

#[test]
fn point_on_a_graph_can_be_defined_by_name_and_dragged_along_it() {
    let mut c = Construction::new();
    let f = one(&mut c, "f(x) = x^2");
    let p = add(&mut c, D::PointOnObject { object: f, param: 1.0 });
    assert_point(&c, p, 1.0, 1.0);
    assert!(c.get(p).unwrap().is_draggable_point());
    // x styrer: pekeren kan stå langt fra grafen.
    c.drag_point(p, 3.0, 50.0).unwrap();
    assert_point(&c, p, 3.0, 9.0);
    assert!(c.undo());
    assert_point(&c, p, 1.0, 1.0);
}

#[test]
fn a_written_point_on_a_graph_can_be_dragged() {
    let mut c = Construction::new();
    one(&mut c, "f(x) = x^2");
    let p = one(&mut c, "PunktPå(f, 1)");
    assert!(c.get(p).unwrap().is_draggable_point());
    c.drag_point(p, -2.0, 0.0).unwrap();
    assert_point(&c, p, -2.0, 4.0);
    roundtrip(&c);
}

#[test]
fn a_point_on_a_graph_with_a_limited_domain_stays_inside() {
    let mut c = Construction::new();
    let f = one(&mut c, "f(x) = x^2, 0 <= x <= 2");
    let p = add(&mut c, D::PointOnObject { object: f, param: 1.0 });
    c.drag_point(p, 5.0, 0.0).unwrap();
    assert_point(&c, p, 2.0, 4.0);
    c.drag_point(p, -3.0, 0.0).unwrap();
    assert_point(&c, p, 0.0, 0.0);
    // Åpne ender: punktet ligger like innenfor og forsvinner ikke.
    let g = one(&mut c, "g(x) = x^2, 0 < x < 2");
    let q = add(&mut c, D::PointOnObject { object: g, param: 1.0 });
    c.drag_point(q, 7.0, 0.0).unwrap();
    let at = point(&c, q);
    assert!((at.x - 2.0).abs() < 1e-6 && at.y.is_finite(), "{at:?}");
}

#[test]
fn a_point_on_a_graph_without_a_declared_domain_stays_put_where_undefined() {
    let mut c = Construction::new();
    let f = one(&mut c, "f(x) = sqrt(x)");
    let p = add(&mut c, D::PointOnObject { object: f, param: 4.0 });
    assert_point(&c, p, 4.0, 2.0);
    c.drag_point(p, -5.0, 0.0).unwrap();
    assert_point(&c, p, 4.0, 2.0);
}

#[test]
fn graphs_of_explicit_equations_carry_points_but_implicit_curves_do_not() {
    let mut c = Construction::new();
    let g = one(&mut c, "g: y = x^3 - x");
    assert_eq!(c.get(g).unwrap().kind, K::Equation);
    let p = add(&mut c, D::PointOnObject { object: g, param: 2.0 });
    assert_point(&c, p, 2.0, 6.0);
    let implicit = one(&mut c, "k: x^3 + y^3 = 3x y");
    assert!(matches!(
        c.add(D::PointOnObject { object: implicit, param: 0.0 }),
        Err(GeoError::WrongType { .. })
    ));
}

#[test]
fn point_tool_on_a_graph_makes_a_point_that_follows_the_graph() {
    let mut c = Construction::new();
    let f = one(&mut c, "f(x) = x^2");
    let a = one(&mut c, "a = 1");
    let ids = run(&mut c, Tool::Point, &[(1.5, 2.25)]);
    let p = ids[0];
    assert!(matches!(c.get(p).unwrap().definition, D::PointOnObject { object, .. } if object == f));
    assert_point(&c, p, 1.5, 2.25);
    c.edit_input(f, c.parse("f(x) = a x^2").unwrap()).unwrap();
    c.set_number(a, 2.0).unwrap();
    assert_point(&c, p, 1.5, 4.5);
    // Ved klikk utenfor grafen blir punktet fritt.
    let free = run(&mut c, Tool::Point, &[(-3.0, 40.0)]);
    assert!(matches!(c.get(free[0]).unwrap().definition, D::FreePoint { .. }));
}

#[test]
fn point_on_object_tool_takes_a_graph() {
    let mut c = Construction::new();
    let f = one(&mut c, "f(x) = x^2");
    let ids = run(&mut c, Tool::PointOnObject, &[(2.0, 4.0)]);
    assert!(
        matches!(c.get(ids[0]).unwrap().definition, D::PointOnObject { object, .. } if object == f)
    );
    assert_point(&c, ids[0], 2.0, 4.0);
}

#[test]
fn tangent_tool_gives_the_tangent_of_a_graph_at_a_point_on_it() {
    let mut c = Construction::new();
    let f = one(&mut c, "f(x) = x^2");
    let p = run(&mut c, Tool::Point, &[(1.0, 1.0)])[0];
    // Punktet først, så grafen.
    let made = run(&mut c, Tool::Tangents, &[(1.0, 1.0), (0.5, 0.25)]);
    let t = *made.last().unwrap();
    assert_eq!(c.get(t).unwrap().kind, K::Line);
    assert!(c.get(t).unwrap().parents().contains(&p));
    assert!(c.get(t).unwrap().parents().contains(&f));
    assert_near(line_y(&c, t, 3.0), 5.0);
    // Dras punktet, følger tangenten med.
    c.drag_point(p, 2.0, 0.0).unwrap();
    assert_near(line_y(&c, t, 3.0), 8.0);
    // Når funksjonen endres, følger tangenten med.
    c.edit_input(f, c.parse("f(x) = x^3").unwrap()).unwrap();
    assert_near(line_y(&c, t, 3.0), 20.0);
}

#[test]
fn tangent_tool_takes_one_click_on_the_graph() {
    // D344: fra Graf lager klikket på grafen punktet der og tangenten i det.
    let mut c = Construction::new();
    let f = one(&mut c, "f(x) = x^2");
    let made = run(&mut c, Tool::GraphTangent, &[(1.0, 1.0)]);
    assert_eq!(made.len(), 2, "{made:?}");
    assert!(
        matches!(c.get(made[0]).unwrap().definition, D::PointOnObject { object, .. } if object == f)
    );
    assert_point(&c, made[0], 1.0, 1.0);
    let t = *made.last().unwrap();
    assert_eq!(c.get(t).unwrap().kind, K::Line);
    assert_near(line_y(&c, t, 3.0), 5.0);
    // Ett angresteg tar bort både punktet og tangenten.
    assert!(c.undo());
    assert_eq!(c.len(), 1);
}

#[test]
fn tangent_tool_takes_the_graph_first_and_then_a_click_on_it() {
    let mut c = Construction::new();
    one(&mut c, "f(x) = x^2");
    let made = run(&mut c, Tool::Tangents, &[(0.5, 0.25), (1.0, 1.0)]);
    let t = *made.last().unwrap();
    assert_eq!(c.get(t).unwrap().kind, K::Line);
    assert_near(line_y(&c, t, 3.0), 5.0);
    // Ett angresteg tar bort både punktet og tangenten.
    assert!(c.undo());
    assert_eq!(c.len(), 1);
}

#[test]
fn tangent_tool_from_a_point_off_the_graph_gives_each_tangent_or_nothing() {
    // Under parabelen (5, 20) går det to tangenter gjennom punktet (E21 (3)).
    let mut c = Construction::new();
    one(&mut c, "f(x) = x^2");
    let mut s = ToolSession::new(Tool::Tangents);
    click(&mut s, &mut c, 0.5, 0.25);
    let before = c.len();
    let made = s.click_world(&mut c, pt(5.0, 20.0), TOL).unwrap();
    let lines: Vec<_> = c.objects().filter(|o| matches!(o.value, GeoValue::Line(_))).collect();
    assert_eq!(lines.len(), 2, "{made:?}");
    assert!(c.len() > before);
    // Inni parabelen (0, 1) går det ingen, og ingenting blir stående.
    let mut c = Construction::new();
    one(&mut c, "f(x) = x^2");
    let mut s = ToolSession::new(Tool::Tangents);
    click(&mut s, &mut c, 0.5, 0.25);
    let before = c.len();
    assert!(s.click_world(&mut c, pt(0.0, 1.0), TOL).is_err());
    assert_eq!(c.len(), before);
}

#[test]
fn a_carrier_below_an_implicit_curve_still_gets_the_point() {
    let mut c = Construction::new();
    let line = one(&mut c, "l: y = 0");
    let curve = one(&mut c, "k: x^3 + y^3 = 3x y");
    assert_eq!(c.get(curve).unwrap().kind, K::Equation);
    // Under `k` går linja; det ligger ikke et skjæringspunkt der (4, 0).
    let p = run(&mut c, Tool::Point, &[(4.0, 0.0)])[0];
    assert!(
        matches!(c.get(p).unwrap().definition, D::PointOnObject { object, .. } if object == line)
    );
    // Et klikk på bare den implisitte kurven binder punktet til den (E21 (2)), med begge verktøyene.
    let q = run(&mut c, Tool::Point, &[(1.5, 1.5)])[0];
    assert!(
        matches!(c.get(q).unwrap().definition, D::PointOnImplicit { object, .. } if object == curve)
    );
    let r = run(&mut c, Tool::PointOnObject, &[(1.5, 1.5)])[0];
    assert!(
        matches!(c.get(r).unwrap().definition, D::PointOnImplicit { object, .. } if object == curve)
    );
}

#[test]
fn tangent_tool_waits_for_a_point_after_an_implicit_curve() {
    // Ett klikk fra Graf gjelder funksjonsgrafer (D344); en implisitt kurve venter på punktet.
    let mut c = Construction::new();
    one(&mut c, "k: x^3 + y^3 = 3x y");
    let mut s = ToolSession::new(Tool::GraphTangent);
    assert_eq!(click(&mut s, &mut c, 1.5, 1.5), ToolOutcome::Pending);
}

#[test]
fn a_point_on_a_domain_that_shrinks_stands_at_the_end_until_the_domain_returns() {
    let mut c = Construction::new();
    let f = one(&mut c, "f(x) = x^2, 0 <= x <= 3");
    let p = one(&mut c, "P = PunktPå(f, 2)");
    assert_point(&c, p, 2.0, 4.0);
    c.edit_input(f, c.parse("f(x) = x^2, 0 <= x <= 1").unwrap()).unwrap();
    assert_point(&c, p, 1.0, 1.0);
    c.edit_input(f, c.parse("f(x) = x^2, 0 <= x <= 3").unwrap()).unwrap();
    assert_point(&c, p, 2.0, 4.0);
}

#[test]
fn a_slider_in_the_domain_recomputes_what_is_built_on_the_function() {
    let mut c = Construction::new();
    let a = one(&mut c, "a = 3");
    let f = one(&mut c, "f(x) = x^2, 0 <= x <= a");
    assert!(c.get(f).unwrap().parents().contains(&a));
    let p = one(&mut c, "P = PunktPå(f, 2)");
    assert_point(&c, p, 2.0, 4.0);
    c.set_number(a, 1.0).unwrap();
    assert_point(&c, p, 1.0, 1.0);
    c.set_number(a, 3.0).unwrap();
    assert_point(&c, p, 2.0, 4.0);
}

#[test]
fn dragging_towards_a_pole_leaves_the_point_where_it_was() {
    let mut c = Construction::new();
    let f = one(&mut c, "f(x) = 1/x");
    let p = add(&mut c, D::PointOnObject { object: f, param: 1.0 });
    c.drag_point(p, 0.0, 0.0).unwrap();
    assert_point(&c, p, 1.0, 1.0);
}

#[test]
fn a_click_beside_a_pole_gives_a_free_point() {
    let mut c = Construction::new();
    one(&mut c, "f(x) = 1/x");
    let p = run(&mut c, Tool::Point, &[(0.003, 0.0)])[0];
    assert!(matches!(c.get(p).unwrap().definition, D::FreePoint { .. }));
    // Langs grafen, utenfor polen, binder fortsatt punktet.
    let q = run(&mut c, Tool::Point, &[(2.0, 0.5)])[0];
    assert!(matches!(c.get(q).unwrap().definition, D::PointOnObject { .. }));
}

#[test]
fn point_on_object_beside_the_start_of_a_graph_leaves_nothing() {
    let mut c = Construction::new();
    one(&mut c, "f(x) = sqrt(x - 2)");
    let before = c.len();
    let mut s = ToolSession::new(Tool::PointOnObject);
    assert!(s.click_world(&mut c, pt(1.999, 0.0), TOL).is_err());
    assert_eq!(c.len(), before);
    // Der grafen har verdi, virker det.
    let p = run(&mut c, Tool::PointOnObject, &[(3.0, 1.0)])[0];
    assert_point(&c, p, 3.0, 1.0);
}

#[test]
fn point_on_object_takes_the_implicit_curve_on_top_of_a_line() {
    // Den implisitte kurven bærer punkter (E21 (2)), så det øverste objektet får punktet, som
    // for andre bærere.
    let mut c = Construction::new();
    one(&mut c, "l: y = 1.5");
    let curve = one(&mut c, "k: x^3 + y^3 = 3x y");
    let p = run(&mut c, Tool::PointOnObject, &[(1.5, 1.5)])[0];
    assert!(
        matches!(c.get(p).unwrap().definition, D::PointOnImplicit { object, .. } if object == curve)
    );
}

#[test]
fn a_click_on_a_steep_graph_makes_the_point_where_the_graph_is_hit() {
    let mut c = Construction::new();
    one(&mut c, "f(x) = 100x");
    let p = run(&mut c, Tool::Point, &[(0.05, 0.0)])[0];
    assert!(matches!(c.get(p).unwrap().definition, D::PointOnObject { .. }));
    // Punktet ligger innenfor treffavstanden fra klikket, ikke 5 enheter unna.
    assert!(point(&c, p).distance(pt(0.05, 0.0)) <= TOL, "{:?}", point(&c, p));
}

#[test]
fn a_function_with_a_domain_bound_saves_after_the_bound_it_reads() {
    let mut c = Construction::new();
    let f = one(&mut c, "f(x) = x^2");
    let p = one(&mut c, "P = PunktPå(f, 2)");
    let a = one(&mut c, "a = 3");
    c.edit_input(f, c.parse("f(x) = x^2, 0 <= x <= a").unwrap()).unwrap();
    assert!(c.get(f).unwrap().parents().contains(&a));
    assert_point(&c, p, 2.0, 4.0);
    let records = c.export().unwrap();
    let position = |name: &str| records.iter().position(|r| r.name == name).unwrap();
    assert!(position("a") < position("f") && position("f") < position("P"), "{records:?}");
    let copy = Construction::import(&records, Vec::new()).unwrap_or_else(|e| panic!("{e}"));
    assert_point(&copy, copy.find("P").unwrap(), 2.0, 4.0);
    assert_eq!(copy.export().unwrap(), records);
}

/// Punktet på en kurve (B27, G3): `Punkt((x(a), y(a)))` med en rads skjulte glider dras langs
/// kurven, innenfor gliderens grenser. Uten en slik glider kan det ikke dras.
#[test]
fn a_point_on_a_curve_is_dragged_by_its_hidden_slider() {
    let mut c = Construction::new();
    let slider = c.add_hidden_slider("a_r1").unwrap();
    let spec = SliderSpec { curve: true, ..SliderSpec::default() };
    c.set_slider_range(slider, spec).unwrap();
    // Slik raden bygger grafen sin: de skjulte navnene kan ikke skrives (V21), bare lagres.
    let input = |c: &mut Construction, text: &str| {
        let parsed = c.parse_stored(text).unwrap();
        c.input(parsed).unwrap()[0]
    };
    let point = input(&mut c, "A := Punkt((a_r1^2, 2*a_r1))");
    assert!(c.is_draggable_point(point) && c.is_movable(point));
    c.drag_point(point, 4.0, 4.0).unwrap();
    assert_eq!(c.get(slider).unwrap().value.as_number(), Some(2.0));
    // Utenfor grensene (-5 til 5): nærmeste punkt i enden.
    c.drag_point(point, 40.0, 40.0).unwrap();
    assert_eq!(c.get(slider).unwrap().value.as_number(), Some(5.0));

    // Et punkt på én vist glider dras med den (E88); på to står det i ro.
    let k = input(&mut c, "k := 2");
    let shared = input(&mut c, "B := Punkt((k, 1))");
    assert!(c.is_draggable_point(shared) && c.is_movable(shared));
    c.drag_point(shared, 1.0, 1.0).unwrap();
    assert_eq!(c.get(k).unwrap().value.as_number(), Some(1.0));
    input(&mut c, "m := 3");
    let free = input(&mut c, "D := Punkt((k, m))");
    assert!(!c.is_draggable_point(free) && !c.is_movable(free));
    assert!(c.drag_point(free, 1.0, 1.0).is_err());

    // En radglider som ikke er laget for et kurvepunkt, flytter ikke punktet.
    c.add_hidden_slider("b_r1").unwrap();
    let locked = input(&mut c, "C := Punkt((b_r1, 2))");
    assert!(!c.is_draggable_point(locked) && !c.is_movable(locked));
}

/// Parameteren og tallene i en romkurve skrevet som regnestykke står som navn, også når det finnes
/// et synlig tall med samme navn (B27).
#[test]
fn a_space_curve_written_as_arithmetic_keeps_its_parameter() {
    let mut c = Construction::new_space();
    input(&mut c, "t := 2");
    input(&mut c, "k := 3");
    let written = c.parse("(1, 2, 3) + t*[k, 1, 1]").unwrap();
    let coordinates = c.curve_coordinates(&written, "t").expect("koordinater");
    let free = coordinates.free_symbols();
    assert!(free.contains("t") && free.contains("k"), "{coordinates:?}");
}

/// En åpen ende trekkes ett steg inn, finere når intervallet er smalere enn steget (B27).
#[test]
fn the_slider_over_a_curve_parameter_stays_inside_open_ends() {
    let c = Construction::new();
    let limits = |domain: &str| {
        let domain = c.parse(domain).unwrap();
        let slider = c.curve_parameter_slider(Some(&domain), "t");
        (slider.min, slider.max)
    };
    assert_eq!(limits("2 < t < 4"), (2.01, 3.99));
    assert_eq!(limits("2 <= t <= 4"), (2.0, 4.0));
    let (min, max) = limits("0 < t < 0.01");
    assert!(min > 0.0 && max < 0.01 && min < max, "{min} {max}");
}

/// E21 (4): krymper definisjonsmengden forbi punktet, står det ved enden, og det går tilbake når
/// mengden blir stor nok igjen. Utenfor en graf uten oppgitt mengde (en pol) er det fortsatt
/// udefinert.
#[test]
fn a_point_moves_to_the_end_when_the_domain_shrinks_past_it() {
    let mut c = Construction::new();
    let a = one(&mut c, "a = 5");
    let f = one(&mut c, "f(x) = x^2, 0 <= x <= a");
    let p = add(&mut c, D::PointOnObject { object: f, param: 4.0 });
    assert_point(&c, p, 4.0, 16.0);
    c.edit_input(a, c.parse("a = 2").unwrap()).unwrap();
    assert_point(&c, p, 2.0, 4.0);
    c.edit_input(a, c.parse("a = 6").unwrap()).unwrap();
    assert_point(&c, p, 4.0, 16.0);
    let g = one(&mut c, "g(x) = 1/x");
    let q = add(&mut c, D::PointOnObject { object: g, param: 0.0 });
    assert!(!c.value(q).unwrap().is_defined());
    // En åpen ende er ikke med i mengden: punktet har ingen verdi der (#247), og går tilbake når
    // mengden blir stor nok.
    let b = one(&mut c, "b = 5");
    let h = one(&mut c, "h(x) = x^2, 0 <= x < b");
    let r = add(&mut c, D::PointOnObject { object: h, param: 4.0 });
    for end in ["b = 4", "b = 3"] {
        c.edit_input(b, c.parse(end).unwrap()).unwrap();
        assert!(!c.value(r).unwrap().is_defined(), "{end}: {:?}", c.value(r));
    }
    c.edit_input(b, c.parse("b = 6").unwrap()).unwrap();
    assert_point(&c, r, 4.0, 16.0);
}

/// #247: ved en åpen ende grafen vokser uten grense mot, finnes ikke noe punkt, verken skrevet eller
/// dratt dit. Der grafen har en grense, legger draingen punktet like innenfor.
#[test]
fn no_point_beside_an_open_end_the_graph_runs_away_at() {
    let mut c = Construction::new();
    let f = one(&mut c, "f(x) = 1/(1-x), -1 < x < 1");
    for x in [1.0, 2.0, -1.0, -5.0] {
        let p = add(&mut c, D::PointOnObject { object: f, param: x });
        assert!(!c.value(p).unwrap().is_defined(), "{x}: {:?}", c.value(p));
    }
    let p = add(&mut c, D::PointOnObject { object: f, param: 0.5 });
    c.drag_point(p, 3.0, 0.0).unwrap();
    assert_point(&c, p, 0.5, 2.0);
    let g = one(&mut c, "g(x) = ln(2-x), x < 2");
    let q = add(&mut c, D::PointOnObject { object: g, param: 1.0 });
    c.drag_point(q, 3.0, 0.0).unwrap();
    assert_point(&c, q, 1.0, 0.0);
    // Den andre enden er åpen uten at grafen vokser der: punktet går dit, tett ved enden.
    c.drag_point(p, -3.0, 0.0).unwrap();
    let at = c.value(p).unwrap().as_point().unwrap();
    assert!(at.x > -1.0 && at.x + 1.0 < 1e-6 && (at.y - 0.5).abs() < 1e-6, "{at:?}");
}

/// E21 (1): et punkt på en graf kan animeres og drive et geometrisk sted. Uten definisjonsmengde
/// går det over utsnittet; med en lukket mengde mellom endene.
#[test]
fn a_point_on_a_graph_moves_and_drives_a_locus() {
    let mut c = Construction::new();
    one(&mut c, "f(x) = x^2");
    one(&mut c, "P = PunktPå(f, 1)");
    one(&mut c, "A = (0, 2)");
    one(&mut c, "M = Midtpunkt(P, A)");
    let s = one(&mut c, "s = GeometriskSted(M, P)");
    let corners = [pt(-4.0, -3.0), pt(6.0, 3.0)];
    let p = c.find("P").unwrap();
    let motion = c.motion(p, &corners).expect("punktet kan animeres");
    assert_eq!((motion.from, motion.to, motion.period), (-4.0, 6.0, None));
    assert_eq!(c.motion(s, &corners).map(|m| m.driver), Some(p));
    c.begin_group();
    c.set_motion(p, 2.0).unwrap();
    assert_point(&c, c.find("M").unwrap(), 1.0, 3.0);
    c.cancel_group();
    // Stedet er parabelen (x/2, x²/2 + 1): punktene på det ligger på den.
    let GeoValue::Locus(lines) = c.value(s).unwrap() else { panic!("{:?}", c.value(s)) };
    let points: Vec<_> = lines.iter().flatten().collect();
    assert!(points.len() > 20, "{points:?}");
    for q in points {
        assert!((q.y - (2.0 * q.x * q.x + 1.0)).abs() < 1e-6 * (1.0 + q.y.abs()), "{q:?}");
    }
    assert!(
        lines.iter().flatten().any(|q| q.x < -1.0) && lines.iter().flatten().any(|q| q.x > 1.0)
    );
    // Med lukket definisjonsmengde går bevegelsen mellom endene.
    one(&mut c, "g(x) = x^3, -1 <= x <= 2");
    let q = one(&mut c, "Q = PunktPå(g, 0)");
    let motion = c.motion(q, &corners).unwrap();
    assert_eq!((motion.from, motion.to), (-1.0, 2.0));
    // Åpen til den ene siden: stedet starter ved enden og går utover.
    one(&mut c, "h(x) = x^2, x >= 1");
    one(&mut c, "R = PunktPå(h, 2)");
    let t = one(&mut c, "t = GeometriskSted(Midtpunkt(R, A), R)");
    let GeoValue::Locus(lines) = c.value(t).unwrap() else { panic!("{:?}", c.value(t)) };
    let xs: Vec<f64> = lines.iter().flatten().map(|q| q.x).collect();
    assert!(xs.iter().all(|x| *x >= 0.5 - 1e-9) && xs.iter().any(|x| *x > 3.0), "{xs:?}");
    assert!(xs.iter().any(|x| (*x - 0.5).abs() < 1e-6), "{xs:?}");
    // En pol bryter stedet.
    one(&mut c, "k(x) = 1/x");
    one(&mut c, "S = PunktPå(k, 1)");
    let u = one(&mut c, "u = GeometriskSted(Midtpunkt(S, A), S)");
    let GeoValue::Locus(lines) = c.value(u).unwrap() else { panic!("{:?}", c.value(u)) };
    assert!(lines.len() >= 2, "{}", lines.len());
}

/// Draing med toleranse gir parameteren og ankeret så få desimaler at punktet står innenfor
/// toleransen, så raden kan skrive dem (E111). En vinkel rundes av i grader, som den skrives
/// (E114). Uten toleranse rundes ingenting av.
#[test]
fn a_point_dragged_within_a_tolerance_gets_a_short_parameter() {
    let mut c = Construction::new();
    let circle = one(&mut c, "c: x^2 + y^2 = 4");
    let p = add(&mut c, D::PointOnObject { object: circle, param: 0.5 });
    c.drag_point_within(p, 0.0, 2.0, 0.005).unwrap();
    assert!(
        matches!(c.get(p).unwrap().definition, D::PointOnObject { param, .. } if (param - 90f64.to_radians()).abs() < 1e-15)
    );
    let at = c.get(p).unwrap().value.as_point().unwrap();
    assert!(at.x.hypot(at.y - 2.0) < 0.005, "{at:?}");
    c.drag_point(p, 0.0, -2.0).unwrap();
    assert!(
        matches!(c.get(p).unwrap().definition, D::PointOnObject { param, .. } if (param + 1.57).abs() > 1e-9)
    );
    let curve = one(&mut c, "k: x^3 + y^3 = 9");
    let q = one(&mut c, "PunktPå(k, 2, 1)");
    c.drag_point_within(q, 0.3, 2.1, 0.005).unwrap();
    let D::PointOnImplicit { object, x, y } = c.get(q).unwrap().definition else { panic!() };
    assert_eq!(object, curve);
    let short = |v: f64| ((v * 100.0).round() / 100.0 - v).abs() < 1e-12;
    assert!(short(x) && short(y), "{x}, {y}");
}

/// Kontrollen etter E111 (F1): en avrundet parameter utenfor definisjonsmengden godtas ikke, selv
/// om grafen klemmer den til enden, så raden ikke sier `PunktPå(f, 2)` for et punkt ved 1,6.
#[test]
fn a_rounded_parameter_stays_inside_the_domain() {
    let mut c = Construction::new();
    let f = one(&mut c, "f(x) = x^2, 0 <= x <= 1.6");
    let p = add(&mut c, D::PointOnObject { object: f, param: 1.0 });
    c.drag_point_within(p, 3.0, 9.0, 0.5).unwrap();
    let D::PointOnObject { param, .. } = c.get(p).unwrap().definition else { panic!() };
    assert!(param <= 1.6 + 1e-12, "{param}");
    c.drag_point_within(p, 1.58, 1.58 * 1.58, 0.1).unwrap();
    let D::PointOnObject { param, .. } = c.get(p).unwrap().definition else { panic!() };
    assert!(param <= 1.6 + 1e-12, "{param}");
}

/// Kontrollen etter E111 (F2): finner ikke draingen noe sted (ved en pol), står parameteren som
/// den var, uten avrunding.
#[test]
fn a_drag_towards_a_pole_does_not_round_the_parameter() {
    let mut c = Construction::new();
    let f = one(&mut c, "f(x) = 1/x");
    let p = add(&mut c, D::PointOnObject { object: f, param: 1.001 });
    c.drag_point_within(p, 0.0, 0.0, 0.01).unwrap();
    let D::PointOnObject { param, .. } = c.get(p).unwrap().definition else { panic!() };
    assert_eq!(param, 1.001);
}
