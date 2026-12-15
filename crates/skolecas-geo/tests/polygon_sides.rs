//! Sidene i en trekant heter det skolen bruker (B22 A6): siden overfor A heter `a`, overfor B `b`
//! og overfor C `c`, og navnene vises i figuren. Andre mangekanter beholder tegnerekkefølgen.

use skolecas_geo::{Construction, Definition, GeoError, Labeling, ObjectId, ObjectKind};

fn input(c: &mut Construction, text: &str) -> Result<Vec<ObjectId>, GeoError> {
    let expr = c.parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    c.input(expr)
}

fn put(c: &mut Construction, text: &str) {
    input(c, text).unwrap_or_else(|e| panic!("{text}: {e}"));
}

fn id(c: &Construction, name: &str) -> ObjectId {
    c.find(name).unwrap_or_else(|| panic!("{name} mangler"))
}

/// Punktene siden `name` går mellom, som navn i alfabetisk rekkefølge.
fn ends(c: &Construction, name: &str) -> String {
    let Definition::Segment { a, b } = c.get(id(c, name)).unwrap().definition else {
        panic!("{name} er ikke en side")
    };
    let mut names = [c.get(a).unwrap().name.clone(), c.get(b).unwrap().name.clone()];
    names.sort();
    names.concat()
}

fn labeled(c: &Construction, name: &str) -> bool {
    c.get(id(c, name)).unwrap().style.label_visible
}

fn sides(c: &Construction) -> Vec<String> {
    let mut names: Vec<String> =
        c.objects().filter(|o| o.kind == ObjectKind::Segment).map(|o| o.name.clone()).collect();
    names.sort();
    names
}

fn points(c: &mut Construction, names: &[(&str, f64, f64)]) {
    for (name, x, y) in names {
        put(c, &format!("{name} = ({x}, {y})"));
    }
}

#[test]
fn a_triangle_names_each_side_after_the_corner_opposite_it() {
    let mut c = Construction::new();
    points(&mut c, &[("A", 0.0, 0.0), ("B", 4.0, 0.0), ("C", 0.0, 3.0)]);
    put(&mut c, "t = Mangekant(A, B, C)");
    assert_eq!(sides(&c), ["a", "b", "c"]);
    assert_eq!(
        (ends(&c, "a"), ends(&c, "b"), ends(&c, "c")),
        ("BC".into(), "AC".into(), "AB".into())
    );
    // Navnene vises i figuren.
    assert!(["a", "b", "c"].iter().all(|n| labeled(&c, n)));
}

#[test]
fn the_order_the_corners_are_given_in_does_not_change_the_names() {
    let mut c = Construction::new();
    points(&mut c, &[("A", 0.0, 0.0), ("B", 4.0, 0.0), ("C", 0.0, 3.0)]);
    put(&mut c, "t = Mangekant(C, A, B)");
    assert_eq!(
        (ends(&c, "a"), ends(&c, "b"), ends(&c, "c")),
        ("BC".into(), "AC".into(), "AB".into())
    );
}

#[test]
fn a_name_that_is_taken_gets_the_next_free_one_with_an_index() {
    let mut c = Construction::new();
    points(&mut c, &[("A", 0.0, 0.0), ("B", 4.0, 0.0), ("C", 0.0, 3.0)]);
    put(&mut c, "a = 9");
    put(&mut c, "t = Mangekant(A, B, C)");
    // Det som fantes, er urørt.
    assert_eq!(c.get(id(&c, "a")).unwrap().kind, ObjectKind::Number);
    assert_eq!(ends(&c, "a_1"), "BC");
    assert_eq!((ends(&c, "b"), ends(&c, "c")), ("AC".into(), "AB".into()));
    assert!(labeled(&c, "a_1"));
    // Et navn som en CAS-rad har tatt, regnes også som tatt.
    let mut other = Construction::new();
    other.reserve_names(["b".to_owned()].into());
    points(&mut other, &[("A", 0.0, 0.0), ("B", 4.0, 0.0), ("C", 0.0, 3.0)]);
    put(&mut other, "t = Mangekant(A, B, C)");
    assert_eq!(ends(&other, "b_1"), "AC");
}

#[test]
fn a_quadrilateral_keeps_the_drawing_order_and_shows_no_names() {
    let mut c = Construction::new();
    points(&mut c, &[("A", 0.0, 0.0), ("B", 4.0, 0.0), ("C", 4.0, 3.0), ("D", 0.0, 3.0)]);
    put(&mut c, "q = Mangekant(A, B, C, D)");
    assert_eq!(sides(&c), ["a", "b", "c", "d"]);
    assert_eq!(
        (ends(&c, "a"), ends(&c, "b"), ends(&c, "c"), ends(&c, "d")),
        ("AB".into(), "BC".into(), "CD".into(), "AD".into())
    );
    assert!(["a", "b", "c", "d"].iter().all(|n| !labeled(&c, n)));
}

#[test]
fn corners_with_other_names_give_small_letters_or_the_old_order() {
    let mut c = Construction::new();
    points(&mut c, &[("P", 0.0, 0.0), ("Q", 4.0, 0.0), ("R", 0.0, 3.0)]);
    put(&mut c, "t = Mangekant(P, Q, R)");
    assert_eq!(
        (ends(&c, "p"), ends(&c, "q"), ends(&c, "r")),
        ("QR".into(), "PR".into(), "PQ".into())
    );
    // `e` kan ikke være navn: siden overfor E får det neste ledige automatiske navnet.
    let mut c = Construction::new();
    points(&mut c, &[("D", 0.0, 0.0), ("E", 4.0, 0.0), ("F", 0.0, 3.0)]);
    put(&mut c, "t = Mangekant(D, E, F)");
    assert_eq!(
        (ends(&c, "d"), ends(&c, "f"), ends(&c, "a")),
        ("EF".into(), "DE".into(), "DF".into())
    );
    // Alle sidene i en trekant viser navnet, også den som fikk et reservenavn.
    assert!(["d", "f", "a"].iter().all(|n| labeled(&c, n)));
    // Et hjørne med et navn på flere tegn: siden får et automatisk navn.
    let mut c = Construction::new();
    points(&mut c, &[("A", 0.0, 0.0), ("B", 4.0, 0.0), ("P_1", 0.0, 3.0)]);
    put(&mut c, "t = Mangekant(A, B, P_1)");
    assert_eq!(sides(&c).len(), 3);
    assert_eq!((ends(&c, "a"), ends(&c, "b")), ("BP_1".into(), "AP_1".into()));
    assert_eq!(ends(&c, "c"), "AB");
    assert!(["a", "b", "c"].iter().all(|n| labeled(&c, n)));
}

#[test]
fn deleting_and_editing_afterwards_leaves_the_names_alone() {
    let mut c = Construction::new();
    points(&mut c, &[("A", 0.0, 0.0), ("B", 4.0, 0.0), ("C", 0.0, 3.0), ("D", 5.0, 5.0)]);
    put(&mut c, "t = Mangekant(A, B, C)");
    let side_a = id(&c, "a");
    c.delete(side_a).unwrap();
    let triangle = id(&c, "t");
    // Samme hjørner: siden eleven slettet, kommer ikke tilbake.
    let same = c.parse("t = Mangekant(A, B, C)").unwrap();
    c.edit_input(triangle, same).unwrap();
    assert_eq!(sides(&c), ["b", "c"]);
    // Nytt hjørne: bare sidene som mangler lages. BD er overfor A, og navnet `a` er ledig igjen;
    // DA er overfor B, og `b` er tatt.
    let moved = c.parse("t = Mangekant(A, B, D)").unwrap();
    c.edit_input(triangle, moved).unwrap();
    assert_eq!(ends(&c, "a"), "BD");
    assert_eq!(ends(&c, "b_1"), "AD");
    assert_eq!((ends(&c, "b"), ends(&c, "c")), ("AC".into(), "AB".into()));
    // Å gi hjørnet et nytt navn endrer ikke siden.
    c.rename(id(&c, "A"), "K").unwrap();
    assert_eq!(ends(&c, "a"), "BD");
    // Angre tar bort alt som redigeringen laget, og navnene kommer tilbake.
    assert!(c.undo());
    assert!(c.undo());
    assert_eq!(ends(&c, "b"), "AC");
    assert!(c.find("b_1").is_none());
}

#[test]
fn the_names_stay_hidden_when_labels_are_switched_off() {
    for labeling in [Labeling::Off, Labeling::PointsOnly] {
        let mut c = Construction::new();
        c.set_labeling(labeling);
        points(&mut c, &[("A", 0.0, 0.0), ("B", 4.0, 0.0), ("C", 0.0, 3.0)]);
        put(&mut c, "t = Mangekant(A, B, C)");
        assert_eq!(sides(&c), ["a", "b", "c"]);
        assert!(["a", "b", "c"].iter().all(|n| !labeled(&c, n)), "{labeling:?}");
    }
}
