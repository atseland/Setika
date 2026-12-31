//! Objekter endres på én måte, `update_object`: reglene er de samme om endringen kommer fra
//! CAS-raden, egenskapsdialogen eller protokollen.

use crate::common::eval_json;
use crate::common::rpc;
use serde_json::{Value, json};
use setika_api::Host;

fn input(host: &mut Host, text: &str) -> u64 {
    let reply = eval_json(host, text);
    reply["object"]["id"].as_u64().unwrap_or_else(|| panic!("{text}: {reply}"))
}

/// `id` følger med ved siden av `ids`, så testen også kan kjøres mot den gamle kommandoen.
fn update(host: &mut Host, ids: &[u64], patch: Value) -> Value {
    rpc(host, "update_object", json!({ "id": ids[0], "ids": ids, "patch": patch }))
}

/// Koden som sier hva som var galt, også når den står som begrunnelse i en annen melding.
fn reason(reply: &Value) -> &str {
    let inner = &reply["params"]["reason"]["code"];
    inner.as_str().or_else(|| reply["code"].as_str()).unwrap_or_default()
}

fn props(host: &mut Host, id: u64) -> Value {
    rpc(host, "object_props", json!({ "ids": [id] }))[0].clone()
}

#[test]
fn a_colour_follows_the_same_rules_wherever_it_is_set() {
    let mut host = Host::new(None);
    let a = input(&mut host, "A = (1, 1)");
    let own = update(&mut host, &[a], json!({ "color": "#123456" }));
    assert_eq!(
        (own["status"].as_str(), own["object"]["color"].as_str()),
        (Some("ok"), Some("#123456"))
    );
    let word = update(&mut host, &[a], json!({ "color": "red" }));
    assert_eq!(reason(&word), "prop.colorForm", "{word}");
    assert_eq!(props(&mut host, a)["color"], "#123456");

    // En valgt farge erstatter den dynamiske, ellers ville valget ikke synes.
    update(&mut host, &[a], json!({ "colorRule": ["x(A)", "0", "0"] }));
    assert_eq!(props(&mut host, a)["colorRule"].as_array().unwrap().len(), 3);
    update(&mut host, &[a], json!({ "color": "--obj-3" }));
    assert_eq!(props(&mut host, a)["colorRule"], json!([]));
}

#[test]
fn one_edit_is_one_undo_step_and_goes_through_whole_or_not_at_all() {
    let mut host = Host::new(None);
    let a = input(&mut host, "a = 4");
    let before = props(&mut host, a);
    let range =
        update(&mut host, &[a], json!({ "sliderMin": 0, "sliderMax": 2, "color": "#123456" }));
    assert_eq!(range["object"]["slider"]["max"], 2.0, "{range}");
    assert_eq!(range["object"]["slider"]["value"], 2.0, "{range}");
    rpc(&mut host, "undo", json!({}));
    assert_eq!(props(&mut host, a), before);

    let f = input(&mut host, "f(x) = x");
    let before = props(&mut host, f);
    for (patch, code) in [
        (json!({ "definition": "f(x) = 2x", "color": "red" }), "prop.colorForm"),
        (json!({ "definition": "f(x) = 2x", "sliderMax": 3 }), "invalidRange"),
        (json!({ "visible": false, "condition": "ukjent_1 > 0" }), ""),
    ] {
        let reply = update(&mut host, &[f], patch);
        assert_eq!(reply["status"], "error", "{reply}");
        assert!(code.is_empty() || reason(&reply) == code, "{reply}");
        assert_eq!(props(&mut host, f), before, "{reply}");
    }
    let empty = update(&mut host, &[a], json!({ "sliderStep": 0 }));
    assert_eq!(empty["code"], "invalidRange", "{empty}");
}

#[test]
fn a_definition_that_does_not_parse_is_marked_in_the_text() {
    let mut host = Host::new(None);
    let f = input(&mut host, "f(x) = x");
    let reply = update(&mut host, &[f], json!({ "definition": "f(x) = (x" }));
    assert_eq!(reply["status"], "error", "{reply}");
    assert!(reply["end"].as_u64().unwrap() > 0, "{reply}");
}

#[test]
fn several_objects_change_together_and_an_unknown_one_stops_it() {
    let mut host = Host::new(None);
    let a = input(&mut host, "A = (1, 1)");
    let b = input(&mut host, "B = (2, 1)");
    update(&mut host, &[a, b], json!({ "visible": false, "exact": false }));
    assert_eq!(
        (props(&mut host, a)["visible"].clone(), props(&mut host, b)["visible"].clone()),
        (json!(false), json!(false))
    );
    let missing = update(&mut host, &[a, 9999], json!({ "visible": true }));
    assert_eq!(missing["code"], "notFound", "{missing}");
    assert_eq!(props(&mut host, a)["visible"], json!(false));
}

/// Radene, og navnet på objektet og endringen av det i Egenskaper. `Err` er feilen og raden den
/// viser til.
type Edit = (&'static [&'static str], &'static str, &'static str, &'static str);

fn edited(surface: &str, (rows, object, field, text): Edit) -> (Value, Vec<Value>, Vec<Value>) {
    let mut host = Host::new(None);
    rpc(&mut host, "set_surface", json!({ "surface": surface }));
    let shown = |host: &mut Host| -> Vec<Value> {
        let rows = rpc(host, "cas_rows", json!({ "surface": surface }));
        let rows = rows.as_array().unwrap().iter();
        rows.map(|r| json!([r["input"], r["result"], r["error"]["code"], r["object"]])).collect()
    };
    for (at, row) in rows.iter().enumerate() {
        let row = json!({ "surface": surface, "row": at + 1, "text": row, "mode": "exact" });
        rpc(&mut host, "cas_eval", row);
    }
    let objects = rpc(&mut host, "ui_snapshot", json!({}))["objects"]["items"].clone();
    let found = objects.as_array().unwrap().iter().find(|o| o["name"] == object);
    let id = found.unwrap_or_else(|| panic!("{object}: {objects}"))["id"].as_u64().unwrap();
    let before = shown(&mut host);
    let reply = update(&mut host, &[id], json!({ field: text }));
    (reply, before, shown(&mut host))
}

#[test]
fn a_name_a_cas_row_defines_is_taken_in_the_properties_too() {
    // G17: også et navn som ikke er i figuren, over eller under, og på begge flater.
    let point = |surface| if surface == "space" { "A := (1, 2, 3)" } else { "A := (1, 2)" };
    for surface in ["plane", "space"] {
        let a = point(surface);
        let cases: [(&[&str], &str, &str, u32); 8] = [
            (&["w := 5", a], "name", "w", 1),
            (&["w = 5", a], "name", "w", 1),
            (&[a, "L := {1, 2, 3}", "Sum(L)"], "name", "L", 2),
            (&["w := 5", a], "definition", "w := (0, 0)", 1),
            (&[a, "L := {1, 2, 3}"], "definition", "L = (0, 0)", 2),
            (&["a(1) := 1", "a(n) := a(n - 1) + 1", a], "name", "a", 1),
            (&["B := (1, 1)", a], "name", "B", 1),
            (&["(1, 1)", "P := (1, 1)", a], "name", "P", 2),
        ];
        for (rows, field, text, at) in cases {
            let rows: &'static [&'static str] = Vec::leak(rows.to_vec());
            let (reply, before, after) = edited(surface, (rows, "A", field, text));
            assert_eq!(reply["code"], "cas.alreadyDefined", "{surface} {rows:?} {text}: {reply}");
            assert_eq!(reply["params"]["row"], at.to_string(), "{surface} {rows:?}: {reply}");
            assert_eq!(before, after, "{surface} {rows:?} {text}");
        }
        // Et ledig navn, det samme navnet, og navnet en avvist rad ikke eier (#48).
        for (rows, text) in
            [(&["w := 5", a][..], "q"), (&["w := 5", a], "A"), (&[a, "x^2 = 4", "w"], "w")]
        {
            let rows: &'static [&'static str] = Vec::leak(rows.to_vec());
            let (reply, ..) = edited(surface, (rows, "A", "name", text));
            assert_eq!(reply["status"], "ok", "{surface} {rows:?} {text}: {reply}");
        }
    }
    let derivative: Edit = (&["f(x) := x^2", "g'(x) := x"], "f", "name", "g");
    assert_eq!(edited("plane", derivative).0["params"]["name"], "g'");
}

#[test]
fn a_definition_cannot_use_what_a_row_below_defines() {
    // G18: raden ser bare radene over seg (R-b), og det gjelder også definisjonsfeltet.
    let refused: [(&str, Edit, &str, &str); 6] = [
        (
            "plane",
            (
                &["P := (0, 0)", "Q := (4, 0)", "l := Linje(P, Q)", "R := (5, 3)"],
                "Q",
                "definition",
                "Midtpunkt(P, R)",
            ),
            "R",
            "4",
        ),
        (
            "space",
            (&["Q := (4, 0, 0)", "R := (5, 3, 0)"], "Q", "definition", "Midtpunkt(R, (0, 0, 0))"),
            "R",
            "2",
        ),
        ("plane", (&["Q := (4, 0)", "f(x) := x^2"], "Q", "definition", "PunktPå(f, 1)"), "f", "2"),
        ("plane", (&["Q := (4, 0)", "f(x) := x^2"], "Q", "definition", "(1, f(1))"), "f", "2"),
        ("plane", (&["Q := (4, 0)", "f(x) := x^2"], "Q", "definition", "(1, f'(1))"), "f'", "2"),
        ("plane", (&["f(x) := x^2", "g(x) := x"], "f", "definition", "f(x) = g(x) + 1"), "g", "2"),
    ];
    for (surface, edit, name, at) in refused {
        let (reply, before, after) = edited(surface, edit);
        assert_eq!(reply["code"], "cas.definedBelow", "{edit:?}: {reply}");
        assert_eq!(
            (reply["params"]["name"].as_str(), reply["params"]["row"].as_str()),
            (Some(name), Some(at)),
            "{edit:?}"
        );
        assert_eq!(before, after, "{edit:?}");
    }
    // Det raden selv kan bruke, går: navn over, parametre og bundne navn som også er definert under.
    let allowed: [Edit; 6] = [
        (&["R := (5, 3)", "P := (0, 0)", "Q := (4, 0)"], "Q", "definition", "Midtpunkt(P, R)"),
        (&["g(x) := x", "f(x) := x^2", "h := 3"], "f", "definition", "f(x) = g(x) + 1"),
        (&["f(x) := x^2", "a := 3"], "f", "definition", "f(a) = a^2 + 1"),
        (&["A := (0, 0)", "t := 5"], "A", "definition", "Kurve(t, t^2, t, 0, 1)"),
        (&["A := (0, 0)", "k := 5"], "A", "definition", "(Sum(k; k, 1, 3), 1)"),
        (&["f(x) := x^2", "Tangent(1, f)", "f'(x)"], "f", "definition", "f(x) = x^3"),
    ];
    for edit in allowed {
        let (reply, _, after) = edited("plane", edit);
        assert_eq!(reply["status"], "ok", "{edit:?}: {reply}");
        assert!(after.iter().all(|r| r[2].is_null()), "{edit:?}: {after:?}");
    }
}

/// Teksten i radene med feilkoden, og objektet hver rad viser.
fn rows(host: &mut Host) -> Vec<(String, String)> {
    let rows = rpc(host, "cas_rows", json!({}));
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let row = |r: &Value| (text(&r["input"]), text(&r["error"]["code"]));
    rows.as_array().unwrap().iter().map(row).collect()
}

/// #257: får løsning nummer to eller en side i en mangekant en ny definisjon i Egenskaper, står den
/// i en egen rad rett under den som laget den, så radene under fortsatt ser den.
#[test]
fn a_new_definition_of_another_solution_or_a_side_gets_its_own_row() {
    for (written, name, definition, row, at) in [
        (
            &["f(x) := x^2 - 4", "Nullpunkt(f)", "Avstand(A, B)"][..],
            "B",
            "(5, 1)",
            "B := (5, 1)",
            2,
        ),
        (
            &["c := Sirkel((0, 0), 5)", "Skjæring(c, y = 3)", "Linje(A, B)"],
            "B",
            "(1, 1)",
            "B := (1, 1)",
            2,
        ),
        (
            &[
                "A := (0, 0)",
                "B := (3, 0)",
                "C := (0, 4)",
                "m := Mangekant(A, B, C)",
                "2a",
                "Areal(m)",
            ],
            "a",
            "Linjestykke((0, 0), (1, 1))",
            "a := Linjestykke((0, 0), (1, 1))",
            4,
        ),
    ] {
        let mut host = Host::new(None);
        for (i, text) in written.iter().enumerate() {
            crate::common::cas_row_value(&mut host, i + 1, text);
        }
        let before = rows(&mut host);
        let objects = rpc(&mut host, "ui_snapshot", json!({}))["objects"]["items"].clone();
        let object = objects.as_array().unwrap().iter().find(|o| o["name"] == name);
        let id = object.unwrap_or_else(|| panic!("{name}: {objects}"))["id"].as_u64().unwrap();
        let reply = update(&mut host, &[id], json!({ "definition": definition }));
        assert_eq!(reply["status"], "ok", "{reply}");
        let mut expected = before.clone();
        expected.insert(at, (row.to_owned(), String::new()));
        assert_eq!(rows(&mut host), expected);
        // Den nye raden er en vanlig rad: definisjonen kan endres der, og én angring tar den bort.
        update(&mut host, &[id], json!({ "definition": definition.replace("1)", "2)") }));
        assert_eq!(rows(&mut host).len(), expected.len());
        rpc(&mut host, "undo", json!({}));
        assert_eq!(rows(&mut host), expected);
        rpc(&mut host, "undo", json!({}));
        assert_eq!(rows(&mut host), before);
    }
}

/// Radene, uten feilene.
fn written(host: &mut Host) -> Vec<String> {
    rows(host).into_iter().map(|(input, _)| input).collect()
}

/// #276: bare det eleven endrer i Egenskaper, skrives tilbake. `(k,2)` med `k := 2` i raden over er
/// et punkt med tall for figuren, men raden og navnet er elevens.
#[test]
fn only_what_the_student_changes_is_written_back() {
    let patches = [
        json!({ "color": "#112233" }),
        json!({ "pointSize": 7.0 }),
        json!({ "labelVisible": false }),
        json!({ "labelContent": "caption", "caption": "hei" }),
        json!({ "visible": false }),
        json!({ "layer": 2, "selectable": false }),
        json!({ "fixed": true }),
        json!({ "trace": true }),
    ];
    for (surface, above, below, after) in [
        ("plane", "M := (k,k)", "A := (k,2)", "A = (7, 2)"),
        ("plane", "M := (k,k)", "(3,k)", "A = (3, 7)"),
        ("plane", "M := (k,k)", "A = (k,2)", "A = (7, 2)"),
        ("space", "M := (k,k,k)", "A := (k,2,1)", "A = (7, 2, 1)"),
    ] {
        let mut host = Host::new(None);
        rpc(&mut host, "set_surface", json!({ "surface": surface }));
        for (i, text) in ["k := 2", above, below].iter().enumerate() {
            crate::common::cas_row_value(&mut host, i + 1, text);
        }
        let before = written(&mut host);
        let id = crate::common::id(&host.session, "A");
        for patch in &patches {
            let reply = update(&mut host, &[id], patch.clone());
            assert_eq!(reply["status"], "ok", "{patch}: {reply}");
            assert_eq!(written(&mut host), before, "{patch}");
        }
        crate::common::cas_row_value(&mut host, 1, "k := 7");
        let answer = answer_of(&mut host, 3);
        assert!(after.ends_with(&answer), "{answer}");
    }
}

fn answer_of(host: &mut Host, row: usize) -> String {
    let rows = host.session.cas_rows();
    crate::common::answer(&rows[row - 1])
}

/// #276: å dra et annet punkt skriver ikke om `(k,2)`. Drar eleven punktet selv, får raden
/// koordinaten som er flyttet, og den andre står.
#[test]
fn dragging_writes_back_only_the_point_that_moved() {
    let mut host = Host::new(None);
    for (i, text) in ["k := 2", "A := (k,2)", "B := (5,5)", "Avstand(A,B)"].iter().enumerate() {
        crate::common::cas_row_value(&mut host, i + 1, text);
    }
    let of = |host: &Host, name: &str| crate::common::id(&host.session, name);
    let (a, b) = (of(&host, "A"), of(&host, "B"));
    assert!(host.session.move_point(b, 6.0, 6.0, 0.01, Some(1)));
    assert_eq!(written(&mut host)[1..3], ["A := (k,2)", "B := (6, 6)"]);
    assert!(host.session.move_point(a, 2.0, -1.0, 0.01, Some(2)));
    assert_eq!(written(&mut host)[1], "A := (k, -1)");
    assert!(host.session.move_point(a, 3.0, -1.0, 0.01, Some(3)));
    assert_eq!(written(&mut host)[1], "A := (3, -1)");
    rpc(&mut host, "undo", json!({}));
    assert_eq!(written(&mut host)[1], "A := (k, -1)");
    rpc(&mut host, "undo", json!({}));
    assert_eq!(written(&mut host)[1], "A := (k,2)");
    // En parameter fra en rad over følger også punktet når eleven drar det.
    let mut host = Host::new(None);
    for (i, text) in ["k := 2", "P := PunktPå(x^2, k)"].iter().enumerate() {
        crate::common::cas_row_value(&mut host, i + 1, text);
    }
    let p = of(&host, "P");
    assert!(host.session.move_point(p, -1.0, 1.0, 0.01, Some(1)));
    assert_eq!(written(&mut host)[1], "P := PunktPå(x^2, -1)");
    assert_eq!(answer_of(&mut host, 2), "(-1, 1)");
}

/// #276: Definisjon viser og lagrer navnene fra radene, også med null som verdi.
#[test]
fn the_definition_field_keeps_the_names_from_the_rows() {
    for (first, definition, shown, after) in [
        ("A := (0,0)", "(k,1)", "A = (k, 1)", "A = (7, 1)"),
        ("A := (0,0)", "A = (1,k)", "A = (1, k)", "A = (1, 7)"),
        ("f(x) := x", "k*x", "f(x) = k*x", "f(x) = 7*x"),
        (
            "c := Sirkel((0,0),1)",
            "Sirkel((0,0),k+1)",
            "c = Sirkel((0, 0), k + 1)",
            "x^2 + y^2 = 64",
        ),
    ] {
        for value in ["k := 3", "k := 0"] {
            let mut host = Host::new(None);
            crate::common::cas_row_value(&mut host, 1, value);
            crate::common::cas_row_value(&mut host, 2, first);
            let name = &first[..1];
            let id = crate::common::id(&host.session, name);
            let reply = update(&mut host, &[id], json!({ "definition": definition }));
            assert_eq!(reply["status"], "ok", "{definition}: {reply}");
            assert_eq!(props(&mut host, id)["definition"], shown);
            let before = written(&mut host);
            assert!(before[1].contains('k'), "{before:?}");
            // Teksten feltet viser, sendt tilbake med en annen endring, er ingen endring.
            let same = json!({ "definition": shown, "color": "#112233" });
            assert_eq!(update(&mut host, &[id], same)["status"], "ok");
            assert_eq!(written(&mut host), before);
            crate::common::cas_row_value(&mut host, 1, "k := 7");
            assert_eq!(answer_of(&mut host, 2), after);
        }
    }
}

/// #279: feltet sammenlignes med teksten eleven så. Skriver eleven tallene navnene hadde
/// (`(3, 1)` der raden er `(k,1)` og k er 3), er det en endring, og objektet slipper k.
#[test]
fn a_definition_typed_with_numbers_no_longer_follows_the_name() {
    for (surface, first, own, typed, follows, fixed) in [
        ("plane", "A := (k,1)", 'A', "(3, 1)", "A = (7, 1)", "A = (3, 1)"),
        ("plane", "A := (k,1)", 'A', "A = (3, 1)", "A = (7, 1)", "A = (3, 1)"),
        ("plane", "v := [k,2]", 'v', "[3, 2]", "v = [7, 2]", "v = [3, 2]"),
        ("plane", "f(x) := k*x", 'f', "3*x", "f(x) = 7*x", "f(x) = 3*x"),
        ("plane", "g: y = k*x", 'g', "y = 3*x", "g: y = 7*x", "g: y = 3*x"),
        (
            "plane",
            "c := Sirkel((0,0),k)",
            'c',
            "Sirkel((0, 0), 3)",
            "x^2 + y^2 = 49",
            "x^2 + y^2 = 9",
        ),
        ("space", "A := (k,2,1)", 'A', "(3, 2, 1)", "A = (7, 2, 1)", "A = (3, 2, 1)"),
    ] {
        for value in ["k := 3", "k = 3"] {
            let what = format!("{value}, {first}, {typed}");
            let mut host = Host::new(None);
            rpc(&mut host, "set_surface", json!({ "surface": surface }));
            crate::common::cas_row_value(&mut host, 1, value);
            crate::common::cas_row_value(&mut host, 2, first);
            let id = crate::common::id(&host.session, &own.to_string());
            let before = written(&mut host);
            let shown = props(&mut host, id)["definition"].as_str().unwrap().to_owned();
            // Den samme teksten er ingen endring, heller ikke med mellomrom rundt.
            for same in [shown.clone(), format!("  {shown} ")] {
                assert_eq!(update(&mut host, &[id], json!({ "definition": same }))["status"], "ok");
                assert_eq!(written(&mut host), before, "{what}");
            }
            // Et tomt felt er en feil, og raden står.
            for empty in ["", "   "] {
                let reply = update(&mut host, &[id], json!({ "definition": empty }));
                assert_eq!(reply["status"], "error", "{what}: {reply}");
                assert_eq!(written(&mut host), before, "{what}");
            }
            let reply = update(&mut host, &[id], json!({ "definition": typed }));
            assert_eq!(reply["status"], "ok", "{what}: {reply}");
            let after = written(&mut host);
            assert!(after[1].contains('3') && after[1] != before[1], "{what}: {after:?}");
            crate::common::cas_row_value(&mut host, 1, "k := 7");
            assert_eq!(answer_of(&mut host, 2), fixed, "{what}");
            rpc(&mut host, "undo", json!({}));
            rpc(&mut host, "undo", json!({}));
            assert_eq!(written(&mut host), before, "{what}");
            crate::common::cas_row_value(&mut host, 1, "k := 7");
            assert_eq!(answer_of(&mut host, 2), follows, "{what}, angret");
        }
    }
}
