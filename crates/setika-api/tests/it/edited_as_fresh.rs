//! En rad som skrives om, gir nøyaktig det samme som de samme radene skrevet i et nytt dokument
//! (D366): raden selv, radene under og objektene i figuren. Tabellen prøver hver sak på alle veiene
//! eleven kan gå videre: nye rader, «Lag glider», lagre og åpne, angre og gjør om, og å skrive
//! den første teksten tilbake.

use serde_json::{Value, to_value};
use setika_api::{CasMode, CasResult, ObjectPatch, Session, Sliders, SurfaceKind};

use crate::common::ten_digits_on;
use SurfaceKind::{Plane, Space};

struct Case {
    surface: SurfaceKind,
    rows: &'static [&'static str],
    /// Rader (fra 1) som skrives om, i rekkefølge.
    edits: &'static [(usize, &'static str)],
    /// Rader eleven skriver etterpå.
    after: &'static [&'static str],
}

const fn case(
    surface: SurfaceKind,
    rows: &'static [&'static str],
    edits: &'static [(usize, &'static str)],
    after: &'static [&'static str],
) -> Case {
    Case { surface, rows, edits, after }
}

/// Raden mister objektet sitt fordi et navn mangler: punkter, linjer og sirkler.
const FIGURES: &[Case] = &[
    case(
        Plane,
        &["A := (1, 2)", "B := (3, 1)", "l := Linje(A, B)", "Avstand((0, 0), l)"],
        &[(2, "B := (3, k)")],
        &["Sirkel(A, B)", "Midtpunkt(A, B)", "Stigning(l)", "B = A", "Avstand(A, B)"],
    ),
    case(
        Plane,
        &["A := (1, 2)", "s := Linjestykke(A, (4, 6))", "Lengde(s)"],
        &[(1, "A := (h, 2)")],
        &["Lengde(s)", "Midtpunkt(s)"],
    ),
    case(
        Plane,
        &["l: y = 2x + 1", "Skjæring(l, y = 3)", "Stigning(l)"],
        &[(1, "l: y = a*x + 1")],
        &["P := Skjæring(l, y = 0)", "Avstand((0, 0), l)"],
    ),
    case(
        Plane,
        &["c: x^2 + y^2 = 4", "Areal(c)", "Skjæring(c, y = x)", "Radius(c)"],
        &[(1, "c: x^2 + y^2 = r")],
        &["Omkrets(c)", "Senter(c)"],
    ),
    case(
        Plane,
        &["c := Sirkel((0, 0), 2)", "Areal(c)"],
        &[(1, "c := Sirkel((0, 0), r)")],
        &["Omkrets(c)", "Radius(c)"],
    ),
];

/// Funksjoner, løsninger av ett kall, objekter med navn fra appen, og en rad som venter lenge.
const FUNCTIONS_AND_NAMES: &[Case] = &[
    case(
        Plane,
        &["f(x) := x^2 - 4", "Nullpunkt(f)", "Tangent(1, f)", "f(2)", "g(x) := f(x) + 1"],
        &[(1, "f(x) := x^2 - a")],
        &["Bunnpunkt(f)", "f'(3)", "Integral(f, 0, 1)", "Skjæring(f, y = 2)"],
    ),
    // Uten navn i raden: objektet hadde et navn appen valgte. Nye objekter uten navn ville fått
    // det mens raden venter, så radene etterpå har navn.
    case(
        Plane,
        &["(1, 2)", "Avstand((0, 0), A)", "y = 2x", "Stigning(l)"],
        &[(1, "(1, k)"), (3, "y = m*x")],
        &["B := (3, 3)", "Avstand((0, 0), A)", "Stigning(l)"],
    ),
    // Mangekanten tar med seg sidene.
    case(
        Plane,
        &["A := (0, 0)", "T := Mangekant(A, (4, 0), (0, 3))", "Areal(T)"],
        &[(2, "T := Mangekant(A, (q, 0), (0, 3))")],
        &["Omkrets(T)", "a"],
    ),
    // Et kall med flere løsninger tar med seg alle.
    case(
        Plane,
        &["c: x^2 + y^2 = 25", "Skjæring(c, y = x + 1)", "Avstand(A, B)"],
        &[(2, "Skjæring(c, y = x + n)")],
        &["C := (7, 7)", "Avstand(A, B)"],
    ),
    // Et ukjent objekt, ikke et tall.
    case(
        Plane,
        &["A := (1, 2)", "B := (3, 1)", "l := Linje(A, B)", "Stigning(l)"],
        &[(3, "l := Linje(A, C)")],
        &["Vinkel(l, y = 0)", "Avstand((0, 0), l)"],
    ),
    // Navnet blir kjent i en rad over.
    case(
        Plane,
        &["w := 1", "B := (3, 1)", "Avstand((0, 0), B)"],
        &[(2, "B := (3, k)"), (1, "k := 2")],
        &["Avstand((1, 1), B)"],
    ),
    // Raden er skrevet om flere ganger mens den venter.
    case(
        Plane,
        &["A := (1, 2)", "Avstand((0, 0), A)"],
        &[(1, "A := (k, 2)"), (1, "A := (k, m)"), (1, "A := (k, 5)")],
        &["Linje(A, (0, 0))"],
    ),
    case(
        Plane,
        &["A := (1, 2)", "Avstand((0, 0), A)"],
        &[(1, "A := (k, 2)"), (1, "A := (3, 4)")],
        &["Linje(A, (0, 0))"],
    ),
    // Navnet blir et tall, en funksjon eller et annet navn.
    case(
        Plane,
        &["A := (1, 2)", "Avstand((0, 0), A)", "A + 1"],
        &[(1, "A := 5")],
        &["2A", "Linje(A, (0, 0))"],
    ),
    case(
        Plane,
        &["A := (1, 2)", "l := Linje(A, (0, 0))"],
        &[(1, "B := (k, 2)")],
        &["Avstand((0, 0), A)", "A := 3", "A + 1"],
    ),
    // Raden manglet noe da den ble skrevet, og får det nå.
    case(
        Plane,
        &["A := (1, 2)", "B := (3, k)", "l := Linje(A, B)", "Sirkel(A, B)", "Avstand(A, B)"],
        &[(2, "B := (3, 1)")],
        &["Midtpunkt(A, B)"],
    ),
    case(
        Plane,
        &["f(x) := x^2 - a", "Nullpunkt(f)", "g(x) := x + 1", "Skjæring(f, g)"],
        &[(1, "f(x) := x^2 - 4")],
        &["f(1)"],
    ),
    case(Plane, &["A := (1, 2)", "B := 2A", "l := Linje(A, (0, 0))"], &[(1, "A := 5")], &["B + 1"]),
];

const IN_SPACE: &[Case] = &[
    case(
        Space,
        &["B := (2, 0, 0)", "K := Kule(B, 1)", "Avstand((0, 0, 0), B)", "Volum(K)"],
        &[(1, "B := (t, 0, 0)")],
        &["Kule(B, 3)", "Avstand((0, 0, 0), K)", "Linje(B, (0, 1, 0))"],
    ),
    case(
        Space,
        &["K := Kule((0, 0, 0), 2)", "Volum(K)"],
        &[(1, "K := Kule((0, 0, 0), r)")],
        &["Overflate(K)", "Radius(K)", "Skjæring(K, z = 1)"],
    ),
    case(
        Space,
        &["p: x + y + z = 1", "Avstand((0, 0, 0), p)", "Skjæring(p, z = 0)"],
        &[(1, "p: x + y + a*z = 1")],
        &["Normalvektor(p)", "Vinkel(p, z = 0)"],
    ),
    case(
        Space,
        &["A := (1, 0, 0)", "l := Linje(A, (0, 1, 1))", "Avstand((0, 0, 0), l)"],
        &[(1, "A := (1, k, 0)")],
        &["Skjæring(l, z = 0)", "Plan(A, (0, 1, 0), (0, 0, 1))"],
    ),
    case(
        Space,
        &["f(x, y) := x^2 + y^2", "f(1, 2)"],
        &[(1, "f(x, y) := a*x^2 + y^2")],
        &["f(2, 2)"],
    ),
];

/// Radene slik eleven ser dem, uten id-ene, som følger når objektet ble laget.
fn seen(s: &Session) -> (Vec<Value>, Vec<Value>) {
    let objects = s.objects();
    let name = |id: u64| objects.iter().find(|o| o.id == id).map(|o| o.name.clone());
    let rows = s
        .cas_rows()
        .iter()
        .map(|row| {
            let mut seen = to_value(row).expect("JSON");
            seen["object"] = to_value(row.object.map(name)).expect("JSON");
            let fields = seen.as_object_mut().expect("en rad");
            fields.remove("owns");
            // Gliderne figuren følger, som id-er.
            fields.remove("sliders");
            for slider in
                fields.get_mut("rowSliders").and_then(Value::as_array_mut).into_iter().flatten()
            {
                slider.as_object_mut().expect("en glider").remove("id");
            }
            seen
        })
        .collect();
    let mut objects: Vec<Value> = objects
        .iter()
        .map(|o| to_value((&o.name, &o.kind, &o.text, o.visible, &o.decimal_value)).expect("JSON"))
        .collect();
    objects.sort_by_key(Value::to_string);
    (rows, objects)
}

fn write(s: &mut Session, rows: &[&str]) {
    for text in rows {
        let next = s.cas_rows().len() + 1;
        let _ = s.cas_eval(next, text, CasMode::Exact);
    }
}

fn fresh(surface: SurfaceKind, rows: &[&str]) -> Session {
    let mut s = ten_digits_on(surface);
    write(&mut s, rows);
    s
}

fn reopened(s: &Session, surface: SurfaceKind) -> Session {
    let mut opened = ten_digits_on(surface);
    opened.load_document(&s.to_document().expect("lagres")).expect("åpnes");
    opened.set_surface(surface);
    opened
}

/// Trykk «Lag glider» på raden, når den tilbyr det.
fn make_sliders(s: &mut Session, row: usize) -> bool {
    !s.cas_rows()[row - 1].undefined_names.is_empty()
        && matches!(s.cas_show_with(row, true, Sliders::Create), CasResult::Ok { .. })
}

/// Hva som er ulikt i de to øktene, tomt når eleven ser det samme.
fn differences(what: &str, edited: &Session, fresh: &Session) -> Vec<String> {
    let ((rows, objects), (want_rows, want_objects)) = (seen(edited), seen(fresh));
    let mut found = Vec::new();
    if rows.len() != want_rows.len() {
        found.push(format!("{what}: {} rader, ikke {}", rows.len(), want_rows.len()));
    }
    for (row, want) in rows.iter().zip(&want_rows) {
        let (Some(fields), Some(want)) = (row.as_object(), want.as_object()) else { continue };
        for (field, value) in fields.iter().filter(|(k, v)| want.get(*k) != Some(v)) {
            found.push(format!(
                "{what}: rad {} {}: {field} er {value}, ikke {}",
                row["row"],
                row["input"],
                want.get(field).unwrap_or(&Value::Null)
            ));
        }
    }
    for object in objects.iter().filter(|o| !want_objects.contains(o)) {
        found.push(format!("{what}: objektet {object} finnes ikke i det nye dokumentet"));
    }
    for object in want_objects.iter().filter(|o| !objects.contains(o)) {
        found.push(format!("{what}: objektet {object} mangler"));
    }
    found
}

fn check(case: &Case) -> Vec<String> {
    let &Case { surface, rows, edits, after } = case;
    let mut texts = rows.to_vec();
    let mut edited = fresh(surface, rows);
    for &(row, text) in edits {
        texts[row - 1] = text;
        let _ = edited.cas_eval(row, text, CasMode::Exact);
    }
    let new = fresh(surface, &texts);
    let mut found = differences("skrevet om", &edited, &new);

    let mut opened = reopened(&edited, surface);
    found.extend(differences("åpnet", &opened, &new));

    // Angre går tilbake til den første teksten, og gjør om fram igjen.
    for _ in edits {
        edited.undo();
    }
    found.extend(differences("angret", &edited, &fresh(surface, rows)));
    for _ in edits {
        edited.redo();
    }
    found.extend(differences("gjort om", &edited, &new));

    // Radene eleven skriver etterpå, i økten og i den åpnede fila.
    texts.extend(after);
    let longer = fresh(surface, &texts);
    write(&mut edited, after);
    found.extend(differences("nye rader", &edited, &longer));
    write(&mut opened, after);
    found.extend(differences("nye rader, åpnet", &opened, &longer));

    // «Lag glider» på den omskrevne raden, og angret igjen. Radene under tegnes med glideren, som
    // når eleven lager den før de skrives.
    let (row, _) = edits[0];
    let mut with_sliders = fresh(surface, &texts[..row]);
    make_sliders(&mut with_sliders, row);
    write(&mut with_sliders, &texts[row..]);
    make_sliders(&mut opened, row);
    found.extend(differences("glider, åpnet", &opened, &with_sliders));
    let made = make_sliders(&mut edited, row);
    found.extend(differences("glider", &edited, &with_sliders));
    if made {
        edited.undo();
    }

    // Den første teksten skrevet tilbake.
    for &(row, _) in edits {
        texts[row - 1] = rows[row - 1];
        let _ = edited.cas_eval(row, rows[row - 1], CasMode::Exact);
    }
    found.extend(differences("rettet", &edited, &fresh(surface, &texts)));
    found.iter().map(|f| format!("{edits:?} {f}")).collect()
}

fn check_all(cases: &[Case]) {
    let found: Vec<String> = cases.iter().flat_map(check).collect();
    assert!(found.is_empty(), "{} forskjeller:\n{}", found.len(), found.join("\n"));
}

/// Et objekt eleven har skjult, står skjult når raden er rettet, og stilen er den samme, også når
/// noe bygger på det og når fila er lagret mens raden ventet (E131). Et som var vist, vises.
#[test]
fn a_repaired_row_gets_its_object_back_as_the_student_left_it() {
    for (surface, first, missing, fixed, below) in [
        (Plane, "A := (1, 2)", "A := (k, 2)", "A := (3, 4)", "Linje(A, (0, 0))"),
        (Plane, "c: x^2 + y^2 = 4", "c: x^2 + y^2 = r", "c: x^2 + y^2 = 9", "Areal(c)"),
        (Plane, "f(x) := x^2", "f(x) := a*x", "f(x) := 3x", "g(x) := f(x) + 1"),
        (
            Space,
            "K := Kule((0, 0, 0), 2)",
            "K := Kule((0, 0, 0), r)",
            "K := Kule((1, 0, 0), 3)",
            "",
        ),
        (Space, "p: x + y + z = 1", "p: x + y + a*z = 1", "p: x + y = 1", "Skjæring(p, z = 0)"),
    ] {
        for visible in [true, false] {
            let mut s = fresh(surface, &[first, below]);
            let id = s.cas_rows()[0].object.expect(first);
            let style = ObjectPatch {
                line_width: Some(6.0),
                visible: Some(visible),
                ..ObjectPatch::default()
            };
            s.update_objects(&[id], &style);
            let _ = s.cas_eval(1, missing, CasMode::Exact);
            assert!(s.objects().iter().all(|o| o.id != id), "{missing}: står i figuren");
            let mut opened = reopened(&s, surface);
            for (s, how) in [(&mut s, "økten"), (&mut opened, "åpnet")] {
                let _ = s.cas_eval(1, fixed, CasMode::Exact);
                let row = &s.cas_rows()[0];
                assert_eq!(row.shown, visible, "{fixed} i {how}");
                let object = s.objects().into_iter().find(|o| Some(o.id) == row.object);
                let object = object.unwrap_or_else(|| panic!("{fixed} i {how}: ikke noe objekt"));
                assert_eq!((object.line_width, object.visible), (6.0, visible), "{fixed} i {how}");
            }
            assert_eq!(s.cas_rows()[0].object, Some(id), "{fixed}: samme objekt");
        }
    }
}

/// Slettes en rad som venter, er objektet borte for godt, og navnet er ledig.
#[test]
fn a_deleted_row_does_not_keep_its_waiting_object() {
    let mut s = fresh(Plane, &["A := (1, 2)"]);
    let _ = s.cas_eval(1, "A := (k, 2)", CasMode::Exact);
    assert!(s.cas_delete(1));
    write(&mut s, &["(3, 4)", "Avstand((0, 0), A)"]);
    assert!(
        differences("slettet", &s, &fresh(Plane, &["(3, 4)", "Avstand((0, 0), A)"])).is_empty()
    );
    // Tømt i stedet for slettet.
    let mut s = fresh(Plane, &["A := (1, 2)"]);
    let _ = s.cas_eval(1, "A := (k, 2)", CasMode::Exact);
    let _ = s.cas_eval(1, "3", CasMode::Exact);
    write(&mut s, &["(3, 4)"]);
    assert!(differences("skrevet om", &s, &fresh(Plane, &["3", "(3, 4)"])).is_empty());
}

#[test]
fn a_figure_row_rewritten_with_an_unknown_name_is_as_in_a_new_document() {
    check_all(FIGURES);
}

#[test]
fn a_function_row_rewritten_with_an_unknown_name_is_as_in_a_new_document() {
    check_all(FUNCTIONS_AND_NAMES);
}

#[test]
fn a_space_row_rewritten_with_an_unknown_name_is_as_in_a_new_document() {
    check_all(IN_SPACE);
}
