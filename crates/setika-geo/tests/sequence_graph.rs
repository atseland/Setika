//! En følge tegnes som ett punkt for hvert ledd, og er ikke en graf å lete etter punkter på (D398).

use setika_geo::{Construction, ObjectId, Viewport};

fn view(xmax: f64) -> Viewport {
    Viewport { xmin: -4.0, xmax, ymin: -40.0, ymax: 40.0, px_width: 800.0, px_height: 800.0 }
}

fn add(c: &mut Construction, text: &str) -> ObjectId {
    let expr = c.parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    c.input(expr).unwrap_or_else(|e| panic!("{text}: {e}"))[0]
}

/// Punktene i tegningen; hver er en polylinje med to like punkter.
fn dots(c: &Construction, id: ObjectId, view: &Viewport) -> Vec<(f64, f64)> {
    let lines = c.curves(id, view);
    lines.iter().for_each(|l| assert!(l.len() == 2 && l[0] == l[1], "ikke et punkt: {l:?}"));
    lines.iter().map(|l| l[0]).collect()
}

#[test]
fn a_sequence_is_drawn_as_its_terms() {
    let mut c = Construction::new();
    let a = add(&mut c, "a(n) := Følge(2n + 1)");
    assert_eq!(dots(&c, a, &view(4.0)), [(1.0, 3.0), (2.0, 5.0), (3.0, 7.0), (4.0, 9.0)]);
    assert!(c.graph_ends(a, &view(4.0)).is_empty(), "leddene har ingen ender");
    // En følge som bygger på den, og en der `2n` må være helt.
    let b = add(&mut c, "b(n) := a(n) - 5");
    assert_eq!(dots(&c, b, &view(3.0)), [(1.0, -2.0), (2.0, 0.0), (3.0, 2.0)]);
    let d = add(&mut c, "d(n) := a(2n)");
    assert_eq!(dots(&c, d, &view(1.5)), [(0.5, 3.0), (1.0, 5.0), (1.5, 7.0)]);
    // Glideren flytter følgen, og leddene følger med.
    let k = add(&mut c, "k = 1");
    let g = add(&mut c, "g(n) := b(n + k)");
    assert_eq!(dots(&c, g, &view(1.0)), [(0.0, -2.0), (1.0, 0.0)]);
    c.set_number(k, 2.0).unwrap();
    assert_eq!(dots(&c, g, &view(0.0)), [(-1.0, -2.0), (0.0, 0.0)]);
}

/// Mellom leddene er det ingen verdi, så en linje der har ingen skjæring med følgen.
#[test]
fn a_function_built_on_a_sequence_is_no_graph_either() {
    let mut c = Construction::new();
    add(&mut c, "a(n) := Følge(2n + 1)");
    add(&mut c, "b(n) := a(n) - 5");
    for text in ["Skjæring(a, y = 4)", "Skjæring(b, y = 1)", "PunktPå(b, 0)"] {
        let expr = c.parse(text).unwrap();
        assert_eq!(c.input(expr).unwrap_err().message().code, "sequence.needsFunction", "{text}");
    }
}

#[test]
fn a_mixed_rule_has_points_and_a_graph() {
    let mut c = Construction::new();
    add(&mut c, "a(n) := Følge(2n + 1)");
    let f = add(&mut c, "f(n) := Hvis(n < 3, a(n), n)");
    let lines = c.curves(f, &view(6.0));
    let points: Vec<_> = lines.iter().filter(|l| l.len() == 2 && l[0] == l[1]).collect();
    assert_eq!(points.len(), 2, "{lines:?}");
    let last = lines.last().unwrap();
    assert_eq!((last[0].0, last[last.len() - 1].0), (3.0, 6.0));
}

/// Langt ute er det flere ledd enn piksler. Da tegnes et utvalg, med begge fortegnene.
#[test]
fn a_wide_view_draws_a_limited_number_of_terms() {
    let mut c = Construction::new();
    let a = add(&mut c, "a(n) := Følge((-1)^n)");
    let found = dots(&c, a, &view(1e6));
    assert!((100..=800).contains(&found.len()), "{}", found.len());
    assert!(found.iter().any(|p| p.1 > 0.0) && found.iter().any(|p| p.1 < 0.0));
}

#[test]
fn a_click_hits_the_terms_and_nothing_between_them() {
    let mut c = Construction::new();
    let a = add(&mut c, "a(n) := Følge(2n + 1)");
    assert!(c.hit_test(2.0, 5.1, 0.2).contains(&a));
    assert!(!c.hit_test(2.5, 6.0, 0.2).contains(&a));
}

#[test]
fn the_frame_holds_the_first_terms() {
    let mut c = Construction::new();
    let a = add(&mut c, "a(n) := Følge(2n + 1)");
    assert!(c.has_curved_graph(&[a]));
    let key = c.graph_frame(&[a], (-10.0, 10.0)).key;
    assert!(key.iter().any(|p| (p.x, p.y) == (1.0, 3.0)), "{key:?}");
    assert!(key.len() > 1 && key.iter().all(|p| p.x.fract() == 0.0 && p.x >= 1.0), "{key:?}");
    // Det foreslås ingen nullpunkter eller skjæringer med y-aksen.
    assert!(c.suggestions(a).is_empty());
}
