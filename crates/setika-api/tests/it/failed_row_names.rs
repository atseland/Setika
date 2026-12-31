//! #48: en rad som feiler, eier ikke navnet. `m(x) := x = 3` er ingen funksjon av x, så `m` er
//! like udefinert under som et navn ingen rad har skrevet, og en ny rad kan definere `m`. Rettes
//! raden, eier den navnet igjen. Også etter redigering og sletting i samme økt.

use crate::common::ten_digits;
use setika_api::{CasMode, CasResult, Session};

/// Hver rad: svaret, eller `ERR <kode>`.
fn shown(s: &Session) -> Vec<String> {
    s.cas_rows()
        .into_iter()
        .map(|row| {
            let row = serde_json::to_value(row).unwrap();
            match row["error"]["code"].as_str() {
                Some(code) => format!("ERR {code}"),
                None => row["output"]["text"].as_str().unwrap_or("").to_owned(),
            }
        })
        .collect()
}

fn write(s: &mut Session, row: usize, text: &str) {
    let _ = s.cas_eval(row, text, CasMode::Exact);
}

/// Koden når raden ikke kan leses; da lagres den ikke.
fn unread(s: &mut Session, row: usize, text: &str) -> String {
    match s.cas_eval(row, text, CasMode::Exact) {
        CasResult::Error { error, .. } => {
            serde_json::to_value(error).unwrap()["code"].as_str().unwrap().to_owned()
        }
        CasResult::Ok { .. } => panic!("{text} ble lest"),
    }
}

#[test]
fn a_failed_row_does_not_own_its_name() {
    let mut s = ten_digits();
    write(&mut s, 1, "m(x) := x = 3");
    // Som et navn ingen rad har definert (D357).
    assert_eq!(unread(&mut ten_digits(), 1, "q(1)"), "parse.notAFunction");
    assert_eq!(unread(&mut s, 2, "m(1)"), "parse.notAFunction");

    // En ny rad definerer navnet.
    write(&mut s, 2, "m(x) := 2x");
    write(&mut s, 3, "m(1)");
    assert_eq!(shown(&s), ["ERR row.verticalLineEquation", "m(x) = 2*x", "2"]);

    // Rettes den første raden, eier den navnet igjen.
    write(&mut s, 1, "m(x) := x + 5");
    assert_eq!(shown(&s), ["m(x) = x + 5", "ERR cas.alreadyDefined", "6"]);

    // Feiler den igjen, går navnet tilbake til raden under.
    write(&mut s, 1, "m(x) := x = 3");
    assert_eq!(shown(&s), ["ERR row.verticalLineEquation", "m(x) = 2*x", "2"]);

    // Den feilede raden slettes: navnet står.
    assert!(s.cas_delete(1));
    assert_eq!(shown(&s), ["m(x) = 2*x", "2"]);

    // Eieren slettes: navnet er udefinert igjen.
    assert!(s.cas_delete(1));
    assert_eq!(shown(&s), ["ERR parse.notAFunction"]);
}

#[test]
fn a_failed_row_under_a_shown_owner_stays_out_of_the_graphics() {
    let mut s = ten_digits();
    write(&mut s, 1, "m(x) := 2x");
    write(&mut s, 2, "m(x) := x = 3");
    assert_eq!(shown(&s), ["m(x) = 2*x", "ERR row.verticalLineEquation"]);
    // Raden over endres til feil: raden under er nå bare feil på egen hånd.
    write(&mut s, 1, "m(x) := x = 4");
    assert_eq!(shown(&s), ["ERR row.verticalLineEquation", "ERR row.verticalLineEquation"]);
    write(&mut s, 3, "m(x) := 3x");
    write(&mut s, 4, "m(2)");
    assert_eq!(shown(&s)[2..], ["m(x) = 3*x", "6"]);
    let shown_objects = s.cas_rows().iter().filter(|r| r.object.is_some()).count();
    assert_eq!(shown_objects, 1, "bare m(x) := 3x har et objekt");
}

/// De andre radene teksten gjør til feil (#12): en linje i rommet og `Parallell` med en funksjon.
#[test]
fn every_row_the_text_makes_an_error_leaves_the_name() {
    let mut space = crate::common::ten_digits_on(setika_api::SurfaceKind::Space);
    write(&mut space, 1, "l(x) := Linje((0, 0, 0), (1, 1, 1))");
    write(&mut space, 2, "l(x) := 2x");
    assert_eq!(shown(&space), ["ERR row.spaceLineFunction", "l(x) = 2*x"]);

    let mut s = ten_digits();
    for (row, text) in
        ["f(x) := x^2", "P = (1, 2)", "l(x) := Parallell(f, P)", "l(x) := 2x", "l(3)"]
            .iter()
            .enumerate()
    {
        write(&mut s, row + 1, text);
    }
    assert_eq!(shown(&s)[2..], ["ERR row.lineOfFunction", "l(x) = 2*x", "6"]);
}

/// Rettes den feilede raden, eier den navnet og objektet igjen; raden under har ingen.
#[test]
fn a_corrected_row_owns_the_object_again() {
    let mut s = ten_digits();
    write(&mut s, 1, "m(x) := x = 3");
    write(&mut s, 2, "m(x) := 2x");
    write(&mut s, 1, "m(x) := x + 5");
    let rows = s.cas_rows();
    assert!(rows[0].object.is_some(), "rad 1 viser m");
    assert!(rows[1].object.is_none(), "rad 2 viser ingenting");
    let named_m = s.cas_rows().iter().filter(|r| r.defines.as_deref() == Some("m")).count();
    assert_eq!(named_m, 1);
}

/// Punktet `name` i figuren: `(synlig, x, y)`, eller `None` når det ikke finnes.
fn point(s: &Session, name: &str) -> Option<(bool, f64, f64)> {
    let o = s.construction().objects().find(|o| o.name == name)?;
    let p = o.value.as_point()?;
    Some((o.style.visible, p.x, p.y))
}

/// Radene som har et objekt.
fn with_object(s: &Session) -> Vec<usize> {
    s.cas_rows().iter().filter(|r| r.object.is_some()).map(|r| r.row).collect()
}

/// #48 (D379): en definisjonsrad utregningen avviser, eier ikke navnet,
/// som en rad teksten gjør til en feil. Raden under definerer navnet, og punktet både vises og
/// tegnes. Rettes raden, eier den navnet igjen; feiler den igjen, går navnet tilbake.
#[test]
fn a_row_the_computation_refuses_does_not_own_its_name() {
    let mut s = ten_digits();
    write(&mut s, 1, "A = (1, 2)");
    write(&mut s, 2, "M = (A + C)/2");
    let row = match s.cas_eval(3, "M = (2, 3)", CasMode::Exact) {
        CasResult::Ok { row } => row,
        other => panic!("{other:?}"),
    };
    // Svaret på skrivingen er raden etter merket: den viser punktet.
    assert!(row.object.is_some() && row.error.is_none(), "{row:?}");
    write(&mut s, 4, "M");
    write(&mut s, 5, "x(M)");
    assert_eq!(shown(&s), ["A = (1, 2)", "ERR cas.notPoint", "M = (2, 3)", "(2, 3)", "2"]);
    assert_eq!(point(&s, "M"), Some((true, 2.0, 3.0)));
    assert_eq!(with_object(&s), [1, 3]);

    // Rettes raden, eier den navnet igjen, og raden under er den andre definisjonen.
    write(&mut s, 2, "M = (5, 5)");
    let rows = shown(&s);
    assert_eq!(rows[1..2], ["M = (5, 5)"]);
    assert!(rows[2].starts_with("ERR cas."), "{rows:?}");
    assert_eq!(rows[3..], ["(5, 5)", "5"]);
    assert_eq!(point(&s, "M"), Some((true, 5.0, 5.0)));
    assert_eq!(with_object(&s), [1, 2]);

    // Feiler den igjen, går navnet tilbake til raden under.
    write(&mut s, 2, "M = (A + C)/2");
    assert_eq!(shown(&s), ["A = (1, 2)", "ERR cas.notPoint", "M = (2, 3)", "(2, 3)", "2"]);
    assert_eq!(point(&s, "M"), Some((true, 2.0, 3.0)));

    // Angre og gjør om: hvert steg står som det var, med punktet.
    assert!(s.undo());
    assert_eq!(point(&s, "M"), Some((true, 5.0, 5.0)));
    assert_eq!(shown(&s)[1], "M = (5, 5)");
    assert!(s.redo());
    assert_eq!(shown(&s), ["A = (1, 2)", "ERR cas.notPoint", "M = (2, 3)", "(2, 3)", "2"]);
    assert_eq!(point(&s, "M"), Some((true, 2.0, 3.0)));

    // Lagre og åpne.
    let mut opened = Session::new();
    opened.load_document(&s.to_document().expect("lagres")).expect("åpnes");
    assert_eq!(shown(&opened), shown(&s));
    assert_eq!(point(&opened, "M"), Some((true, 2.0, 3.0)));
    assert_eq!(with_object(&opened), [1, 3]);

    // Raden som definerer navnet, slettes: navnet er udefinert, og den avviste raden står.
    assert!(s.cas_delete(3));
    assert_eq!(shown(&s)[..3], ["A = (1, 2)", "ERR cas.notPoint", "M"]);
    assert_eq!(point(&s, "M"), None);
    assert!(s.undo());
    assert_eq!(point(&s, "M"), Some((true, 2.0, 3.0)));
    // Den avviste raden slettes: raden under eier navnet som før.
    assert!(s.cas_delete(2));
    assert_eq!(shown(&s), ["A = (1, 2)", "M = (2, 3)", "(2, 3)", "2"]);
    assert_eq!(point(&s, "M"), Some((true, 2.0, 3.0)));
}

/// En avvist rad lykkes når en rad over endres: den eier navnet igjen uten å skrives om selv.
#[test]
fn a_refused_row_owns_its_name_again_when_a_row_above_changes() {
    let mut s = ten_digits();
    write(&mut s, 1, "u := 3");
    write(&mut s, 2, "A = (1, 2)");
    write(&mut s, 3, "M = A + u");
    write(&mut s, 4, "M = (2, 3)");
    assert_eq!(shown(&s)[2..], ["ERR cas.notPoint", "M = (2, 3)"]);
    write(&mut s, 1, "u := [1, 1]");
    let rows = shown(&s);
    assert_eq!(rows[2], "M = (2, 3)", "{rows:?}");
    assert!(rows[3].starts_with("ERR cas."), "{rows:?}");
    assert_eq!(point(&s, "M"), Some((true, 2.0, 3.0)));
    assert_eq!(with_object(&s), [1, 2, 3]);
    // Og avvises igjen.
    write(&mut s, 1, "u := 3");
    assert_eq!(shown(&s)[2..], ["ERR cas.notPoint", "M = (2, 3)"]);
    assert_eq!(point(&s, "M"), Some((true, 2.0, 3.0)));
    assert!(!with_object(&s).contains(&3) && with_object(&s).contains(&4));
}

/// Funnet i S41: en avvist `D := f(t)` etterlater ikke et navn som svarer, og er ikke i figuren.
/// En `Skjæring` av de samme grafene avvises ikke: punktet ligger i definisjonsmengden.
#[test]
fn a_refused_definition_leaves_no_object() {
    let mut s = ten_digits();
    write(&mut s, 1, "f(x) := e^x, 0 <= x <= 2");
    write(&mut s, 2, "g(x) := 3 - x");
    let row = match s.cas_eval(3, "D := f(t)", CasMode::Exact) {
        CasResult::Ok { row } => row,
        other => panic!("{other:?}"),
    };
    assert!(row.object.is_none() && row.owns.is_empty(), "{row:?}");
    write(&mut s, 4, "D");
    assert_eq!(shown(&s)[2..], ["ERR fn.domainNotCarried", "D"]);
    assert_eq!(point(&s, "D"), None);
    assert_eq!(with_object(&s), [1, 2]);
    write(&mut s, 3, "D = Skjæring(f, g)");
    assert!(point(&s, "D").is_some_and(|p| p.0), "{:?}", shown(&s));
}

/// Mange avviste rader i én handling: hver av dem slipper navnet, også når de er flere enn et tak
/// for kjeder, etter åpning og når en rad over gjør alle avvist på én gang.
#[test]
fn many_refused_rows_all_leave_their_names() {
    for n in [1, 9, 20] {
        let mut s = ten_digits();
        write(&mut s, 1, "u := [1, 1]");
        write(&mut s, 2, "A = (1, 2)");
        for i in 1..=n {
            write(&mut s, 2 + i, &format!("M_{i} = A + u"));
        }
        for i in 1..=n {
            write(&mut s, 2 + n + i, &format!("M_{i} = ({i}, 1)"));
        }
        assert_eq!(point(&s, &format!("M_{n}")), Some((true, 2.0, 3.0)), "n = {n}");
        // Én redigering gjør alle n radene avvist.
        write(&mut s, 1, "u := 3");
        let all = |s: &Session| {
            (1..=n).all(|i| point(s, &format!("M_{i}")) == Some((true, i as f64, 1.0)))
        };
        let got: Vec<_> = (1..=n).map(|i| point(&s, &format!("M_{i}"))).collect();
        assert!(all(&s), "redigering, n = {n}: {got:?}");
        let mut opened = Session::new();
        opened.load_document(&s.to_document().expect("lagres")).expect("åpnes");
        assert!(all(&opened), "åpning, n = {n}: {:?}", shown(&opened));
        assert_eq!(shown(&opened), shown(&s));
    }
}

const CLOSE: &str = "ERR space.crossingTooClose";
const TOUCHES: &str = "P := Skjæring(K, z = 1)";
const NEARLY: &str = "P := Skjæring(K, z = 1 + 1/10^17)";

/// #275: flyttallene i figuren kan ikke avgjøre skjæringen. Raden sier det, og punktet figuren
/// tok den for, finnes ikke under raden heller, med eller uten navn og skrevet rett inn.
#[test]
fn a_crossing_too_close_to_tell_leaves_no_point() {
    let mut s = crate::common::ten_digits_on(setika_api::SurfaceKind::Space);
    write(&mut s, 1, "K := Kule((0, 0, 0), 1)");
    write(&mut s, 2, NEARLY);
    write(&mut s, 3, "Linje(P, (0, 0, 0))");
    assert_eq!(shown(&s)[1..], [CLOSE, "ERR unknownName"]);
    assert_eq!(with_object(&s), [1]);

    // Rettet gir den punktet, og linjen under kommer. Avvist igjen går begge.
    for _ in 0..2 {
        write(&mut s, 2, TOUCHES);
        assert_eq!(with_object(&s), [1, 2, 3], "{:?}", shown(&s));
        write(&mut s, 2, NEARLY);
        assert_eq!(with_object(&s), [1], "{:?}", shown(&s));
    }
    assert!(s.undo());
    assert_eq!(with_object(&s), [1, 2, 3]);
    assert!(s.redo());
    assert_eq!(with_object(&s), [1]);
    let opened = crate::edited_as_fresh::reopened(&s, setika_api::SurfaceKind::Space);
    assert_eq!(shown(&opened), shown(&s));
    assert_eq!(with_object(&opened), [1]);

    // Navnet er ledig for en rad under, og slettes den, er alt borte.
    write(&mut s, 4, "P := (1, 1, 1)");
    assert_eq!(with_object(&s), [1, 4], "{:?}", shown(&s));
    assert!(s.cas_delete(4));
    assert_eq!(with_object(&s), [1]);

    for row in [
        "Skjæring(K, z = 1 + 1/10^17)",
        "Linje(Skjæring(K, z = 1 + 1/10^17), (0, 0, 0))",
        "Avstand(Skjæring(K, z = 1 + 1/10^17), (0, 0, 0))",
        "Q := Midtpunkt(Skjæring(K, z = 1 + 1/10^17), (0, 0, 0))",
        "Skjæring(z = 0, z + x/10^12 = 0)",
    ] {
        let mut s = crate::common::ten_digits_on(setika_api::SurfaceKind::Space);
        write(&mut s, 1, "K := Kule((0, 0, 0), 1)");
        write(&mut s, 2, row);
        assert_eq!(shown(&s)[1], CLOSE, "{row}");
        assert_eq!(with_object(&s), [1], "{row}");
    }
}

/// #275: drar eleven glideren til planet nesten berører kula, går punktet og det som bygger på det,
/// og kommer tilbake når planet flyttes. Angre tar hele draget.
#[test]
fn dragging_into_a_crossing_too_close_takes_the_point_away() {
    let mut s = crate::common::ten_digits_on(setika_api::SurfaceKind::Space);
    write(&mut s, 1, "K := Kule((0, 0, 0), 1)");
    write(&mut s, 2, "k := 0");
    let _ = s.cas_show(2, true);
    write(&mut s, 3, "P := Skjæring(K, z = 1 + k/10^17)");
    write(&mut s, 4, "l := Linje(P, (0, 0, 0))");
    let whole = with_object(&s);
    assert!(whole.contains(&3) && whole.contains(&4), "{:?}", shown(&s));
    let k = s.objects().into_iter().find(|o| o.name.as_deref() == Some("k")).unwrap().id;
    assert!(s.set_slider(k, 1.0, Some(1)));
    assert_eq!(shown(&s)[2..], [CLOSE, "ERR unknownName"]);
    assert!(!with_object(&s).contains(&3) && !with_object(&s).contains(&4));
    assert!(s.set_slider(k, 0.0, Some(1)));
    assert_eq!(with_object(&s), whole, "{:?}", shown(&s));
    assert!(s.set_slider(k, 2.0, Some(1)));
    assert!(s.undo());
    assert_eq!(with_object(&s), whole, "{:?}", shown(&s));
    assert_eq!(s.cas_rows()[1].input, "k := 0");
}

/// #275: feilen sier at en `Hvis` må ha et navn for å tegnes, så raden uten navn har ingen graf og
/// tar ikke `f`. En funksjon med en rot som blir udefinert mens glideren dras, beholder grafen.
#[test]
fn an_undecided_if_without_a_name_leaves_no_graph() {
    let mut s = ten_digits();
    write(&mut s, 1, "If(sin(x) > 0, x, -x)");
    write(&mut s, 2, "f(x) := 2x");
    assert_eq!(shown(&s), ["ERR cas.ifUndecided", "f(x) = 2*x"]);
    assert_eq!(with_object(&s), [2]);
    write(&mut s, 1, "h(x) := If(sin(x) > 0, x, -x)");
    assert_eq!(with_object(&s), [1, 2]);

    let mut s = ten_digits();
    write(&mut s, 1, "k := 1");
    let _ = s.cas_show(1, true);
    write(&mut s, 2, "f(x) := sqrt(k)*x");
    write(&mut s, 3, "Skjæring(f, y = 1)");
    let k = s.objects().into_iter().find(|o| o.name.as_deref() == Some("k")).unwrap().id;
    let whole = with_object(&s);
    for value in [-1.0, 1.0] {
        assert!(s.set_slider(k, value, Some(1)));
        assert_eq!(with_object(&s), whole, "{:?}", shown(&s));
    }
}

/// #275: `Areal(m)` er skrevet riktig når feilen er i `m := Mangekant(A, B, x)`: raden sier at `m`
/// mangler, ikke at kommandoen er brukt feil. Det gjelder alle kommandoer som tar en figur.
#[test]
fn a_command_on_a_name_from_a_failed_row_says_the_name_is_missing() {
    let above = [
        "A := (0, 0)",
        "B := (2, 0)",
        "m := Mangekant(A, B, x)",
        "l := Linje(A, 3)",
        "s := Linjestykke(A, x)",
    ];
    for (text, name) in [
        ("Areal(m)", "m"),
        ("Omkrets(m)", "m"),
        ("Hjørne(m, 1)", "m"),
        ("Areal(m) + 1", "m"),
        ("q := Areal(m)", "m"),
        ("n := Speil(m, y = 1)", "m"),
        ("Tangent(A, m)", "m"),
        ("Midtpunkt(s)", "s"),
        ("Lengde(s)", "s"),
        ("Avstand(A, l)", "l"),
        ("Normal(A, l)", "l"),
        ("Skjæring(l, y = 1)", "l"),
    ] {
        let mut s = ten_digits();
        for (i, row) in above.iter().enumerate() {
            write(&mut s, i + 1, row);
        }
        let _ = s.cas_eval(6, text, CasMode::Exact);
        let row = serde_json::to_value(&s.cas_rows()[5]).unwrap();
        assert_eq!(row["error"]["code"], "unknownName", "{text}");
        assert_eq!(row["error"]["params"]["name"], name, "{text}");
    }
    // Feilen i raden selv står.
    let mut s = ten_digits();
    write(&mut s, 1, "A := (0, 0)");
    write(&mut s, 2, "Mangekant(A, (2, 0), x)");
    write(&mut s, 3, "Areal(A)");
    assert_eq!(shown(&s)[1..], ["ERR cas.usageHelp", "ERR geo.arguments"]);
}

#[test]
fn a_measure_follows_the_failed_row_when_it_is_mended() {
    let mut s = ten_digits();
    for (i, text) in ["A := (0, 0)", "B := (2, 0)", "m := Mangekant(A, B, x)"].iter().enumerate() {
        write(&mut s, i + 1, text);
    }
    write(&mut s, 4, "Areal(m)");
    let area = |s: &Session| shown(s)[3].clone();
    assert_eq!(area(&s), "ERR unknownName");
    write(&mut s, 3, "m := Mangekant(A, B, (0, 3))");
    assert_eq!(area(&s), "3");
    write(&mut s, 3, "m := Mangekant(A, B, x)");
    assert_eq!(area(&s), "ERR unknownName");
    s.undo();
    assert_eq!(area(&s), "3");
    s.redo();
    assert_eq!(area(&s), "ERR unknownName");
    write(&mut s, 3, "m := 5");
    assert_eq!(area(&s), "ERR geo.arguments");
    assert!(s.cas_delete(3));
    assert_eq!(shown(&s)[2], "ERR unknownName");
}
