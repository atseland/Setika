//! Delt forskrift: `f(a)` velger biten, kommandoene deler opp per bit (bølge 2A), og alt som ikke
//! deles gir en tydelig melding («støttes ikke ennå»), aldri et stille eller feil svar.

use serde_json::{Value, json};
use setika_api::{Host, rpc};
use setika_expr::commands::COMMANDS;

const F: &str = "f(x) := x^2 - 1, x < -1; 1 - x^2, -1 <= x < 1; x^2 - 1, x >= 1";

fn row(host: &mut Host, n: usize, text: &str) -> Value {
    let args = json!({ "row": n, "text": text, "mode": "exact" });
    let reply = rpc::call(host, "cas_eval", args).unwrap_or_else(|e| panic!("{text}: {e}"));
    // Feil som stopper raden, kommer som svaret selv med `code` og `message`.
    if reply["row"].is_null() { reply } else { reply["row"].clone() }
}

#[test]
fn the_piece_is_picked_by_the_argument() {
    let mut host = Host::new(None);
    assert_eq!(row(&mut host, 1, F)["status"], "ok");
    for (text, expected) in [("f(-2)", "3"), ("f(0)", "1"), ("f(3)", "8")] {
        let r = row(&mut host, 2, text);
        assert_eq!(r["status"], "ok", "{text}: {r}");
        assert_eq!(r["output"]["text"], expected, "{text}");
    }
}

#[test]
fn every_command_on_a_piecewise_function_answers_or_says_it_is_unsupported() {
    let mut silent = Vec::new();
    for command in COMMANDS {
        let name = command.names[0].text;
        for call in [
            format!("{name}(f)"),
            format!("{name}(f, x)"),
            format!("{name}(f; x)"),
            format!("{name}(f, 0, 1)"),
            format!("{name}(f(x))"),
            format!("{name}(f(x) = 0)"),
        ] {
            let mut host = Host::new(None);
            assert_eq!(row(&mut host, 1, F)["status"], "ok");
            let r = row(&mut host, 2, &call);
            let answered =
                r["status"] == "ok" && r["output"]["text"].as_str().is_some_and(|t| !t.is_empty());
            let error = if r["error"].is_null() { &r } else { &r["error"] };
            let explained = r["status"] == "error"
                && error["code"].as_str().is_some_and(|c| !c.is_empty())
                && error["message"].as_str().is_some_and(|m| !m.is_empty());
            if !answered && !explained {
                silent.push(format!("{call}: {r}"));
            }
        }
    }
    assert!(silent.is_empty(), "{} stille svar:\n{}", silent.len(), silent.join("\n"));
}

fn text(host: &mut Host, input: &str) -> String {
    let r = row(host, 9, input);
    match r["status"].as_str() {
        Some("ok") => r["output"]["text"].as_str().unwrap_or_default().to_owned(),
        _ => {
            format!("FEIL {}", if r["error"].is_null() { &r["code"] } else { &r["error"]["code"] })
        }
    }
}

/// Som [`text`], uten navnet linja får i grafikken (`f: y = …`).
fn line(host: &mut Host, input: &str) -> String {
    let shown = text(host, input);
    match shown.split_once(": ") {
        Some((_, rest)) if !shown.starts_with("FEIL") => rest.to_owned(),
        _ => shown,
    }
}

fn host_with(definition: &str) -> Host {
    let mut host = Host::new(None);
    assert_eq!(row(&mut host, 1, definition)["status"], "ok", "{definition}");
    host
}

#[test]
fn commands_split_per_piece_and_merge() {
    let mut host = host_with(F);
    for (input, expected) in [
        ("Nullpunkt(f)", "A = (-1, 0)"),
        ("Løs(f(x) = 0)", "x = -1 ∨ x = 1"),
        ("Løs(f(x) = 0; x)", "x = -1 ∨ x = 1"),
        ("Toppunkt(f)", "C = (0, 1)"),
        ("Bunnpunkt(f)", "D = (-1, 0)"),
        ("Integral(f; x, -2, 2)", "4"),
        ("Grense(f(x); x, -1, -)", "0"),
        ("Grense(f(x); x, 1)", "0"),
        // Knekkpunktene er tatt ut av den deriverte, men grensene fra hver side finnes.
        ("Grense(f'(x); x, -1, -)", "-2"),
        ("Grense(f'(x); x, -1, +)", "2"),
        ("Deriver(f)", "f'(x) := 2*x, x < -1; -2*x, -1 < x < 1; 2*x, x > 1"),
        // Et uttrykk uten navn er ingen funksjon og får ikke navn (D344 K1).
        ("f(x) + 1", "x^2, x < -1; 2 - x^2, -1 <= x < 1; x^2, x >= 1"),
        ("2 f(x)", "2*x^2 - 2, x < -1; 2 - 2*x^2, -1 <= x < 1; 2*x^2 - 2, x >= 1"),
    ] {
        assert_eq!(text(&mut host, input), expected, "{input}");
    }
    // Alle punktene står i raden (D383).
    let r = row(&mut host_with(F), 2, "Bunnpunkt(f)");
    let points: Vec<_> =
        r["result"].as_array().unwrap().iter().map(|l| &l["value"]["text"]).collect();
    assert_eq!(points, ["A = (-1, 0)", "B = (1, 0)"]);
    // En definisjon av en delt forskrift gir en delt forskrift.
    assert_eq!(row(&mut host, 3, "g(x) := f(x) + 1")["status"], "ok");
    // Raden under definisjonen (rad 9 ville skrevet over den, og raden `g(0)` har ikke noe objekt).
    assert_eq!(row(&mut host, 4, "g(0)")["output"]["text"], "2");
    // Hver rad over står for seg (rad 9 er ny rad nederst), og radene `Toppunkt(f)` og
    // `Bunnpunkt(f)` eier punktene C, D og E (D382): konstanten får neste ledige navn.
    assert_eq!(
        text(&mut host, "Integral(f)"),
        "x^3/3 - x + C1, x < -1; -x^3/3 + x + 4/3 + C1, -1 <= x < 1; x^3/3 - x + 8/3 + C1, x >= 1"
    );
    // Knekk i x = 1: ingen tangent der (E42).
    assert_eq!(text(&mut host, "Tangent(1, f)"), "FEIL \"cas.tangentBreak\"");
}

/// `Tangent` for en delt funksjon bruker biten punktet ligger i; i et delepunkt finnes den bare
/// når bitene gir samme linje (E42).
#[test]
fn the_tangent_of_a_piecewise_function_uses_its_piece() {
    let mut host = host_with("p(x) := x^2, x < 0; 2x^2, x >= 0");
    assert_eq!(line(&mut host, "Tangent(1, p)"), "y = 4*x - 2");
    assert_eq!(line(&mut host, "Tangent(-1, p)"), "y = -2*x - 1");
    assert_eq!(line(&mut host, "Tangent(0, p)"), "y = 0");
    assert_eq!(line(&mut host, "Tangent((1, 2), p)"), "y = 4*x - 2");
    // Utenfor grafen: tangentene gjennom punktet, begge fra biten 2x^2 (E21 (3)).
    assert_eq!(
        text(&mut host, "Tangent((1, 1), p)"),
        "y = -2*sqrt(2)*x + 4*x + 2*sqrt(2) - 3 ∨ y = 2*sqrt(2)*x + 4*x - 2*sqrt(2) - 3"
    );
    let mut jump = host_with("r(x) := x^2, 0 <= x <= 2; 4, x > 2");
    assert_eq!(text(&mut jump, "Tangent(2, r)"), "FEIL \"cas.tangentBreak\"");
    assert_eq!(text(&mut jump, "Tangent(-1, r)"), "FEIL \"cas.undefinedAt\"");
    let mut smooth = host_with("s(x) := x^2, x < 1; 2x - 1, x >= 1");
    assert_eq!(line(&mut smooth, "Tangent(1, s)"), "y = 2*x - 1");
}

/// `Hvis(vilkår, a, b)` og `Hvis(vilkår, a)` som forskrift er en delt forskrift i kommandoene (E42).
#[test]
fn a_function_written_with_if_is_piecewise_in_commands() {
    let mut host = host_with("f(x) := Hvis(x < 1, x^2, 2x - 1)");
    assert_eq!(text(&mut host, "Deriver(f)"), "f'(x) := 2*x, x < 1; 2, x >= 1");
    assert_eq!(text(&mut host, "Løs(f = 4)"), "x = -2 ∨ x = 5/2");
    assert_eq!(line(&mut host, "Tangent(2, f)"), "y = 2*x - 1");
    assert_eq!(text(&mut host, "f(3)"), "5");
    let mut half = host_with("h(x) := Hvis(x > 0, x^2)");
    assert_eq!(text(&mut half, "Løs(h = 4)"), "x = 2");
    assert_eq!(line(&mut half, "Tangent(1, h)"), "y = 2*x - 1");
}

/// Et funksjonsnavn alene er funksjonen med definisjonsmengden: `Løs(k = 4)` gir ikke `x = -2`.
#[test]
fn a_function_name_alone_keeps_its_domain() {
    let mut host = host_with("k(x) := x^2, x > 0");
    assert_eq!(text(&mut host, "Løs(k = 4)"), "x = 2");
    let mut split = host_with("p(x) := x^2, x < 1; 2x - 1, x >= 1");
    assert_eq!(text(&mut split, "Løs(p = 4)"), "x = -2 ∨ x = 5/2");
}

#[test]
fn two_sided_limit_needs_equal_sides() {
    let mut host = host_with("v(x) := abs(x), x < 0; x + 1, x >= 0");
    assert_eq!(text(&mut host, "Grense(v(x); x, 0, -)"), "0");
    assert_eq!(text(&mut host, "Grense(v(x); x, 0, +)"), "1");
    assert_eq!(text(&mut host, "Grense(v(x); x, 0)"), "FEIL \"cas.noLimit\"");
}

#[test]
fn a_break_is_an_extremum_only_when_both_sides_agree() {
    let mut host = host_with("u(x) := x^2, x < 1; x, x >= 1");
    assert_eq!(text(&mut host, "Bunnpunkt(u)"), "A = (0, 0)");
    assert_eq!(text(&mut host, "Toppunkt(u)"), "{}");
    let mut host = host_with("w(x) := x^2, x < 1; 2 - x, x >= 1");
    assert_eq!(text(&mut host, "Toppunkt(w)"), "A = (1, 1)");
}

#[test]
fn gaps_are_errors_not_guesses() {
    let mut host = host_with("j(x) := x, x < 0; x + 1, x > 1");
    assert_eq!(text(&mut host, "Integral(j; x, -1, 0)"), "-1/2");
    assert_eq!(text(&mut host, "Integral(j; x, -1, 2)"), "FEIL \"cas.undefinedAt\"");
    assert_eq!(text(&mut host, "Grense(j(x); x, 0.5)"), "FEIL \"cas.limitNoDomain\"");
    assert_eq!(text(&mut host, "j(0.5)"), "FEIL \"cas.undefinedAt\"");
}

#[test]
fn sums_of_piecewise_functions_split_on_common_breaks() {
    let mut host = host_with("s(x) := x, x < 0; x^2, x >= 0");
    assert_eq!(row(&mut host, 2, "t(x) := 1, x < -1; 2, x >= -1")["status"], "ok");
    assert_eq!(
        text(&mut host, "s(x) + t(x)"),
        "x + 1, x < -1; x + 2, -1 <= x < 0; x^2 + 2, x >= 0"
    );
    assert_eq!(text(&mut host, "Integral(s(x) + t(x); x, -2, 2)"), "23/3");
    assert_eq!(text(&mut host, "Løs(s(x) + t(x) = 3)"), "x = 1");
}

/// Kontinuitet slik eleven gjør det for hånd: definer f, ensidige grenser, sett lik, løs.
#[test]
fn continuity_is_solved_by_hand_with_parameters() {
    let mut host = host_with(
        "f(x) := a x^2 + 3x - 4, x < -2; b x + 6, -2 <= x <= 10/3; -a x^2 + 10 x + 6, x > 10/3",
    );
    assert_eq!(text(&mut host, "Grense(f(x); x, -2, -)"), "4*a - 10");
    assert_eq!(text(&mut host, "Grense(f(x); x, -2, +)"), "6 - 2*b");
    assert_eq!(
        text(
            &mut host,
            "Løs(Grense(f(x); x, -2, -) = Grense(f(x); x, -2, +), Grense(f(x); x, 10/3, -) = Grense(f(x); x, 10/3, +); a, b)"
        ),
        "a = 3/2, b = 5"
    );
    // Glatt skjøt med en bit gitt ved en annen funksjon, og knekkpunkt som ukjent.
    let mut host = host_with("p(x) := 2x^3 + 2x^2 - 2x");
    assert_eq!(row(&mut host, 2, "q(x) := p(x), x < k; c, x >= k")["status"], "ok");
    assert_eq!(
        text(
            &mut host,
            "Løs(Grense(q(x); x, k, -) = Grense(q(x); x, k, +), Grense(q'(x); x, k, -) = Grense(q'(x); x, k, +); c, k)"
        ),
        "(c = -10/27, k = 1/3) ∨ (c = 2, k = -1)"
    );
}

#[test]
fn symbolic_breakpoint_and_parameter_can_be_bound_before_use() {
    let mut h = Host::new(None);
    for (i, text) in ["a := 2", "k := 3", "f(x) := a x, x < k; x^2, x >= k"].iter().enumerate() {
        let r = row(&mut h, i + 1, text);
        assert_eq!(r["status"], "ok", "{r}");
    }
    assert_eq!(row(&mut h, 4, "f(2)")["output"]["text"], "4");
    assert_eq!(row(&mut h, 5, "f(3)")["output"]["text"], "9");
}

/// Teksten i svarlinjene til en rad i en økt.
fn shown(s: &mut setika_api::Session, text: &str) -> Vec<String> {
    let row = crate::common::put(s, text);
    match &row.error {
        Some(e) => vec![format!("ERR {}", e.code)],
        None => row.result.iter().map(|l| l.value.text.clone()).collect(),
    }
}

/// D382 (S44 R1): en skjøt der funksjonen er kontinuerlig, er et vendepunkt når krumningen har
/// motsatt fortegn på hver side (også ved en knekk), og et terrassepunkt når `f'` er 0 fra begge
/// sider med samme fortegn. Raden og grafen (punktet med nummer) gir det samme, og nummeret teller
/// skjøten. En lineær bit krummer ikke, et hopp gir ikke punkt, og en skjøt som ikke kan avgjøres,
/// gir feilen, ikke et svar uten punktet.
/// Ingen derivert avgjør fortegnet til `e^(-1/x)` i 0, så søket må gi opp før det blir tungt. Et
/// polynom prøves til høy orden, for der er hver derivert enklere enn den forrige.
#[test]
fn a_seam_that_no_derivative_decides_is_given_up_quickly() {
    let start = std::time::Instant::now();
    for call in ["Vendepunkt(f)", "Terrassepunkt(f)", "Bunnpunkt(f)"] {
        let mut s = crate::common::session_on(setika_api::SurfaceKind::Plane);
        shown(&mut s, "f(x) := x^3, x <= 0; e^(-1/x), x > 0");
        assert_eq!(shown(&mut s, call), ["ERR fn.piecewiseUnsupported"], "{call}");
    }
    // Rundt to sekunder i dev-bygg; det var minutter.
    assert!(start.elapsed().as_secs() < 60, "{:?}", start.elapsed());
    let mut s = crate::common::session_on(setika_api::SurfaceKind::Plane);
    shown(&mut s, "f(x) := x^13, x <= 0; x^15, x > 0");
    assert_eq!(shown(&mut s, "Vendepunkt(f)"), ["A = (0, 0)"]);
}

#[test]
fn a_seam_is_an_inflection_or_terrace_point_in_the_row_and_the_graph() {
    use setika_api::SurfaceKind::Plane;
    for (f, call, answer) in [
        ("f(x) := x^3, x < 0; x^3 - x^4, x >= 0", "Vendepunkt(f)", "A = (0, 0) | B = (1/2, 1/16)"),
        ("f(x) := x^3, x <= 0; x^3 - x^4, x > 0", "Vendepunkt(f)", "A = (0, 0) | B = (1/2, 1/16)"),
        (
            "f(x) := x^3, x < 0; x^3*(2 - x)^3, x >= 0",
            "Terrassepunkt(f)",
            "A = (0, 0) | B = (2, 0)",
        ),
        ("f(x) := x^2, x < 0; -x^2, x >= 0", "Vendepunkt(f)", "A = (0, 0)"),
        ("f(x) := x^2, x < 0; -x^2, x >= 0", "Terrassepunkt(f)", "A = (0, 0)"),
        ("f(x) := x^2, x <= 0; -x^2, x > 0", "Terrassepunkt(f)", "A = (0, 0)"),
        // Knekk: krumningen skifter, men f' er ikke 0.
        ("f(x) := x^2, x < 0; x - x^2, x >= 0", "Vendepunkt(f)", "A = (0, 0)"),
        ("f(x) := x^2, x < 0; x - x^2, x >= 0", "Terrassepunkt(f)", "{}"),
        // Loddrett tangent: f'' er uendelig fra begge sider, med motsatt fortegn.
        ("f(x) := -sqrt(-x), x < 0; sqrt(x), x >= 0", "Vendepunkt(f)", "A = (0, 0)"),
        // Tre biter, to skjøter.
        (
            "f(x) := x^2, x < 0; -x^2, 0 <= x < 2; (x - 4)^2 - 8, x >= 2",
            "Vendepunkt(f)",
            // Motoren søkte etter vendepunktene, så punktene står med ≈ og svarlinja blir (D380).
            "{(0, 0), (2, -4)} | A ≈ (0, 0) | B ≈ (2, -4)",
        ),
        ("f(x) := x^2, x < 1; 2x - 1, x >= 1", "Vendepunkt(f)", "{}"),
        ("f(x) := x^2, x < 0; 1 - x^2, x >= 0", "Vendepunkt(f)", "{}"),
        // f'' er 0 fra begge sider uten å skifte fortegn: et bunnpunkt, ikke et vendepunkt.
        ("f(x) := x^4, x < 0; 2x^4, x >= 0", "Vendepunkt(f)", "{}"),
        ("f(x) := x^4, x < 0; 2x^4, x >= 0", "Bunnpunkt(f)", "A = (0, 0)"),
        ("f(x) := x^3, x <= 0; e^(-1/x), x > 0", "Vendepunkt(f)", "ERR fn.piecewiseUnsupported"),
    ] {
        let mut s = crate::common::session_on(Plane);
        shown(&mut s, f);
        assert_eq!(shown(&mut s, call).join(" | "), answer, "{f}: {call}");
    }
    // Nummeret teller skjøten, og punktet i grafen er det raden viser.
    let mut s = crate::common::session_on(Plane);
    shown(&mut s, "f(x) := x^3, x < 0; x^3 - x^4, x >= 0");
    assert_eq!(shown(&mut s, "U = Vendepunkt(f, 1)"), ["(0, 0)"]);
    assert_eq!(shown(&mut s, "x(U)"), ["0"]);
    // Et punkt inni en bit står med ≈, som topp- og bunnpunktene i en delt forskrift.
    assert_eq!(shown(&mut s, "W = Vendepunkt(f, 2)"), ["W ≈ (0.5, 0.063)"]);
    // En skjøt som ikke kan avgjøres, gir ingen punkter i grafen.
    let mut s = crate::common::session_on(Plane);
    shown(&mut s, "f(x) := x^3, x <= 0; e^(-1/x), x > 0");
    let row = crate::common::put(&mut s, "Vendepunkt(f)");
    assert!(row.owns.is_empty(), "{row:?}");
    assert_ne!(shown(&mut s, "V = Vendepunkt(f, 1)")[0], "V ≈ (0.5, 0.135)");
    // En glider i en bit: skjøten er et vendepunkt bare når bitene krummer hver sin vei.
    let mut s = crate::common::session_on(Plane);
    let slider = crate::common::put(&mut s, "a := 2").row;
    assert!(matches!(s.cas_show(slider, true), setika_api::CasResult::Ok { .. }));
    shown(&mut s, "f(x) := a*x^2, x < 0; -x^2, x >= 0");
    let v = crate::common::put(&mut s, "V = Vendepunkt(f)");
    let texts: Vec<_> = v.result.iter().map(|l| l.value.text.clone()).collect();
    assert_eq!(texts, ["V = (0, 0)"]);
    let v = v.row;
    shown(&mut s, "x(V)");
    let a = s.construction().find("a").unwrap().0;
    assert!(s.set_slider(a, -1.0, None));
    assert_eq!(s.cas_rows()[v - 1].result[0].value.text, "V = {}");
    assert!(s.set_slider(a, 3.0, None));
    assert_eq!(s.cas_rows()[v - 1].result[0].value.text, "V = (0, 0)");
    assert_eq!(s.cas_rows()[v].result[0].value.text, "0");
}
