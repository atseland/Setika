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
