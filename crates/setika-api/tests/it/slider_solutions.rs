//! #278: raden viser alle løsningene av et kall i planet når en glider eller et punkt er dratt, også når
//! kallet ikke hadde noen løsning da raden ble skrevet.

use crate::common::{code, put, put_at};
use setika_api::Session;

fn rows(texts: &[&str]) -> Session {
    let mut s = Session::new();
    for text in texts {
        put(&mut s, text);
        if s.cas_rows().len() == 1 {
            s.cas_show(1, true);
        }
    }
    s
}

/// Det siste raden svarer: feilkoden, eller linjene.
fn last(s: &Session) -> String {
    let rows = s.cas_rows();
    let row = rows.last().expect("en rad");
    code(row).map_or_else(
        || row.result.iter().map(|l| l.value.text.clone()).collect::<Vec<_>>().join(" | "),
        str::to_owned,
    )
}

fn drag(s: &mut Session, value: f64) -> String {
    let a = s.construction().find("a").expect("glideren").0;
    assert!(s.set_slider(a, value, Some(1)), "{value}");
    last(s)
}

/// Radene, og svaret i den siste for hver verdi av glideren.
type Case<'a> = (&'a [&'a str], &'a [(f64, &'a str)]);

/// Hver rad står med alle løsningene for hver verdi, uten nye rader, i begge retninger.
#[test]
fn every_solution_appears_as_the_slider_moves() {
    let cases: &[Case<'_>] = &[
        (
            &["a := 0", "f(x) := x^2", "Skjæring(f, y = a)"],
            &[
                (4.0, "A = (-2, 4) | B = (2, 4)"),
                (0.0, "A = (0, 0)"),
                (-1.0, ""),
                (1.0, "A = (-1, 1) | B = (1, 1)"),
            ],
        ),
        (
            &["a := 0", "f(x) := x^2", "l: y = a", "P := Skjæring(f, l)"],
            &[(4.0, "P = (-2, 4) | A = (2, 4)")],
        ),
        // Ingen løsning da raden ble skrevet.
        (
            &["a := -1", "f(x) := x^2", "Skjæring(f, y = a)"],
            &[(-2.0, ""), (4.0, "A = (-2, 4) | B = (2, 4)"), (0.0, "A = (0, 0)")],
        ),
        (
            &["a := 0", "f(x) := x^2 - a", "Nullpunkt(f)"],
            &[(4.0, "A = (-2, 0) | B = (2, 0)"), (1.0, "A = (-1, 0) | B = (1, 0)")],
        ),
        (
            &["a := 1", "k: x^2 + y^2 = 1", "Skjæring(k, y = a)"],
            &[(0.0, "A = (-1, 0) | B = (1, 0)"), (2.0, "")],
        ),
        (
            &["a := 1", "k := Sirkel((0, 0), a)", "l: y = 1", "Skjæring(k, l)"],
            &[(2.0, "A = (-sqrt(3), 1) | B = (sqrt(3), 1)")],
        ),
        (
            &["a := 1", "k: x^2 + y^2 = 1", "Tangent((a, 0), k)"],
            &[(2.0, "l: y = 0.577x - 1.155 | m: y = -0.577x + 1.155"), (1.0, "l: x = 1")],
        ),
        // Skrevet med nummer gir raden én.
        (
            &["a := 0", "f(x) := x^2", "Skjæring(f, y = a, 1)"],
            &[(4.0, "A = (-2, 4)"), (1.0, "A = (-1, 1)")],
        ),
    ];
    for (texts, steps) in cases {
        let mut s = rows(texts);
        for (value, wanted) in *steps {
            let told = drag(&mut s, *value);
            // Uten punkter står raden tom eller med feilen den ble skrevet med.
            let told = if told == "row.noCrossing" { String::new() } else { told };
            assert_eq!(told, *wanted, "{texts:?} a = {value}");
            assert_eq!(s.cas_rows().len(), texts.len(), "{texts:?} a = {value}");
        }
    }
}

/// Draget er ett angresteg, punktene er de samme når raden, glideren eller dokumentet leses igjen,
/// og de går med raden.
#[test]
fn the_new_points_belong_to_the_row() {
    let both = "A = (-2, 4) | B = (2, 4)";
    for start in ["a := 0", "a := -1"] {
        let mut s = rows(&[start, "f(x) := x^2", "Skjæring(f, y = a)"]);
        let before = last(&s);
        drag(&mut s, 1.0);
        assert_eq!(drag(&mut s, 4.0), both, "{start}");
        assert!(s.release_gesture(Some(1)));
        assert!(s.undo());
        assert_eq!(last(&s), before, "{start}");
        assert!(s.construction().find("B").is_none(), "{start}");
        assert!(s.redo());
        assert_eq!(last(&s), both, "{start}");

        let mut opened = Session::new();
        opened.load_document(&s.to_document().expect("lagret")).expect("åpnet");
        assert_eq!(last(&opened), both, "{start}");
        assert_eq!(drag(&mut opened, 1.0), "A = (-1, 1) | B = (1, 1)", "{start}");

        put_at(&mut s, 1, "a := 9");
        assert_eq!(last(&s), "A = (-3, 9) | B = (3, 9)", "{start}");
        assert!(s.cas_delete(3));
        assert!(s.construction().find("A").is_none() && s.construction().find("B").is_none());
    }
}

/// En skjult rad får løsningene skjult, og de vises med den.
#[test]
fn a_hidden_row_stays_hidden() {
    let mut s = rows(&["a := 0", "f(x) := x^2", "Skjæring(f, y = a)"]);
    s.cas_show(3, false);
    assert_eq!(drag(&mut s, 4.0), "A = (-2, 4) | B = (2, 4)");
    let visible = |s: &Session, name: &str| {
        let id = s.construction().find(name).expect("punktet");
        s.construction().get(id).expect("punktet").style.visible
    };
    assert!(!visible(&s, "A") && !visible(&s, "B"));
    s.release_gesture(Some(1));
    s.cas_show(3, true);
    assert!(visible(&s, "A") && visible(&s, "B"));
}

/// Det som bygger på et punkt som ikke fantes da raden ble skrevet, kommer med det. En rad som venter på
/// noe annet enn løsninger, står som før.
#[test]
fn what_builds_on_a_new_point_is_drawn_with_it() {
    let mut s =
        rows(&["a := -1", "f(x) := x^2", "A := Skjæring(f, y = a)", "Linjestykke(A, (0, 0))"]);
    assert_eq!(drag(&mut s, 4.0), "b = 2*sqrt(5) | b ≈ 4.472");
    assert_eq!(drag(&mut s, -1.0), "");
    let mut s = rows(&["a := 2", "b := 1/(a - 2)"]);
    drag(&mut s, 3.0);
    assert!(s.construction().find("b").is_none());
}

/// Tallet til slutt i `PunktPå(c, x, y)` er en koordinat, ikke nummeret på en løsning.
#[test]
fn a_point_on_a_curve_stays_one_point() {
    let mut s = rows(&["c: x^3 + y^3 = 6x*y", "PunktPå(c, 1)"]);
    let a = s.construction().find("A").expect("punktet").0;
    assert!(s.move_point(a, 3.0, 3.0, 0.5, Some(2)));
    assert!(s.construction().find("B").is_none());
}

/// Et punkt som dras, gir også alle løsningene.
#[test]
fn every_solution_appears_as_a_point_is_dragged() {
    let mut s =
        rows(&["P := (0, 0)", "f(x) := x^2", "Q := (5, 0)", "l := Linje(P, Q)", "Skjæring(f, l)"]);
    assert_eq!(last(&s), "A = (0, 0)");
    let p = s.construction().find("P").expect("punktet").0;
    assert!(s.move_point(p, -5.0, 5.0, 0.01, Some(2)));
    assert_eq!(s.cas_rows().last().expect("raden").result.len(), 2, "{}", last(&s));
    assert!(s.move_point(p, 0.0, 0.0, 0.01, Some(2)));
    assert_eq!(last(&s), "A = (0, 0)");
}
