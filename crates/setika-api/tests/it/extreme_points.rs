//! `Toppunkt`, `Bunnpunkt`, `Terrassepunkt` og `Ekstremalpunkt` på funksjoner, og kjeglesnittets
//! endepunkter på aksene under navnet `Aksepunkt`. `Toppunkt` er bare maksimum for funksjoner.

use crate::common::eval;
use crate::common::{code, put_at, run_rows, ten_digits};
use setika_api::{InputResult, Session};

#[test]
fn maximum_minimum_and_terrace_points_are_told_apart_by_the_sign_of_the_slope() {
    for (row, expected) in [
        ("Toppunkt(x^3 - 3x)", "{(-1, 2)}"),
        ("Bunnpunkt(x^3 - 3x)", "{(1, -2)}"),
        // `f'' = 0` i alle tre: andrederiverttesten ville svikte.
        ("Terrassepunkt(x^3)", "{(0, 0)}"),
        ("Bunnpunkt(x^4)", "{(0, 0)}"),
        ("Toppunkt(x^4)", "{}"),
        ("Terrassepunkt(x^4)", "{}"),
        ("Toppunkt(-x^4)", "{(0, 0)}"),
        ("Terrassepunkt(-x^3 + 1)", "{(0, 1)}"),
        // Et nullpunkt i `f'` uten fortegnsskifte, ikke ved origo.
        ("Terrassepunkt((x - 1)^3 + 2)", "{(1, 2)}"),
        // Knekk og spiss er ikke terrassepunkter.
        ("Terrassepunkt(abs(x))", "{}"),
        ("Bunnpunkt(abs(x))", "{(0, 0)}"),
        ("Terrassepunkt(x^(1/3))", "{}"),
        ("Toppunkt(2)", "{}"),
        ("Ekstremalpunkt(ln(1 + x^2))", "{Bunnpunkt = (0, 0)}"),
    ] {
        assert_eq!(run_rows(&[row]), expected, "{row}");
    }
}

/// Kommandoen på en funksjon som har definisjonsmengden `from <= x <= to`.
fn on(command: &str, body: &str, from: &str, to: &str) -> String {
    points(&[&format!("f(x) := {body}, {from} <= x <= {to}"), &format!("{command}(f)")])
}

/// Svaret på den siste raden, som [`run_rows`]: alle punktene når de står i stedet for svarlinja
/// (D383).
fn points(rows: &[&str]) -> String {
    let mut s = ten_digits();
    let last = rows.iter().map(|text| crate::common::put(&mut s, text)).last().expect("en rad");
    let named = |text: &str| !text.starts_with('{') && text.contains(" = (");
    match last.result.iter().all(|l| named(&l.value.text)) && !last.result.is_empty() {
        true => {
            let lines: Vec<_> = last.result.iter().map(|l| l.value.text.as_str()).collect();
            lines.join(", ")
        }
        false => run_rows(rows),
    }
}

#[test]
fn local_and_global_extrema_use_different_endpoint_rules() {
    for (command, body, from, to, expected) in [
        ("Toppunkt", "x^2", "-1", "2", "{}"),
        ("Bunnpunkt", "x^2", "-1", "2", "A = (0, 0)"),
        ("Ekstremalpunkt", "x^2", "-1", "2", "{Bunnpunkt = (0, 0)}"),
        ("Maks", "x^2", "-1", "2", "4"),
        ("Min", "x^2", "-1", "2", "0"),
        ("Min", "-x", "0", "3", "-3"),
        ("Bunnpunkt", "x^3", "0", "2", "{}"),
        ("Terrassepunkt", "x^3", "0", "2", "{}"),
        ("Terrassepunkt", "x^3", "-1", "2", "A = (0, 0)"),
        ("Maks", "-x", "1/2", "3", "-1/2"),
        ("Maks", "ln(x)", "1", "2", "ln(2)"),
        ("Ekstremalpunkt", "x^3", "-1", "2", "{}"),
    ] {
        assert_eq!(
            on(command, body, from, to),
            expected,
            "{command}(f), f = {body} på [{from}, {to}]"
        );
    }
    assert_eq!(run_rows(&["f(x) := x^2, -1 <= x < 2", "Maks(f)"]), "ERR fn.notAttained");
    assert_eq!(run_rows(&["f(x) := x^2, -2 <= x < 2", "Maks(f)"]), "4");
    // Et åpent endepunkt er aldri et punkt.
    assert_eq!(run_rows(&["f(x) := ln(x), 0 < x <= 2", "Bunnpunkt(f)"]), "{}");
}

/// E107: `Maks`/`Min` på en funksjon med åpen definisjonsmengde gir verdien
/// når den finnes, og ellers en kode som sier hvorfor. Aldri et uregnet `max(…)`.
#[test]
fn max_and_min_on_an_open_domain_give_the_value_or_say_why_not() {
    let cases: &[(&[&str], &str)] = &[
        (&["f(x) := x^2", "Min(f)"], "0"),
        (&["Min(x^2)"], "0"),
        (&["f(x) := x^2, x >= 0", "Min(f)"], "0"),
        (&["Maks(sin(x))"], "1"),
        (&["Min(sin(x) + cos(x))"], "-sqrt(2)"),
        (&["Min(x^2 + 1/x^2)"], "2"),
        (&["Maks(x*e^(-x))"], "1/e"),
        (&["f(x) := x^2", "Maks(f)"], "ERR fn.maxUnbounded"),
        (&["Maks(x^3 - 3x)"], "ERR fn.maxUnbounded"),
        (&["Min(x^3 - 3x)"], "ERR fn.minUnbounded"),
        (&["Maks(-x^2 + 1/x)"], "ERR fn.maxUnbounded"),
        (&["f(x) := ln(x), x > 0", "Maks(f)"], "ERR fn.maxUnbounded"),
        (&["f(x) := x^2, x > 1", "Min(f)"], "ERR fn.notAttained"),
        (&["Min(1/(x^2 + 1))"], "ERR fn.notAttained"),
        (&["Maks(atan(x))"], "ERR fn.notAttained"),
        (&["f(x) := x^2", "Maks(f, -1, 3)"], "ERR list.summaryInterval"),
        (&["Maks(x^2, -1, 3)"], "ERR list.summaryInterval"),
        (&["f(x) := x^2", "Snitt(f)"], "ERR list.summaryFunction"),
        (&["Median(x^2)"], "ERR list.summaryFunction"),
        // Hull: grensen der funksjonen mangler et punkt, nås ikke (F1 i reviewen).
        (&["Min((x-1)^3/(x-1))"], "ERR fn.notAttained"),
        (&["Min((x^3 - x)/(x - 1))"], "-1/4"),
        (&["Min((x^2 + 1)*(x + 3)/(x + 3))"], "1"),
        (&["f(x) := (x-1)^3/(x-1), 0 <= x <= 2", "Min(f)"], "ERR fn.notAttained"),
        // Naturlige endepunkter inne på tallinja er med (F2).
        (&["Min(sqrt(x^2 - 1))"], "0"),
        (&["Maks(-sqrt(1 - x^2))"], "0"),
        (&["Min(sqrt(x))"], "0"),
        (&["Maks(sqrt(4 - x^2))"], "2"),
        (&["Maks(1/(x^2 - 1))"], "ERR fn.maxUnbounded"),
        (&["Min(x*ln(x))"], "-1/e"),
        // En grense som f64 ikke skiller fra prøvepunktet, avgjøres eksakt (F3).
        (&["f(x) := 10^16 + x, x > 0", "Min(f)"], "ERR fn.notAttained"),
        // `tan(x)` har uendelig mange poler, men i en avgrenset mengde teller bare de som ligger der.
        (&["f(x) := tan(x), 0 <= x <= 1", "Min(f)"], "0"),
        (&["f(x) := tan(x), 0 <= x <= 1", "Maks(f)"], "tan(1)"),
        (&["f(x) := tan(x), 1 <= x <= 2", "Min(f)"], "ERR fn.minUnbounded"),
        (&["h(x) := 1/sin(x), 1 <= x <= 2", "Min(h)"], "1"),
        // Stykkevis med hopp.
        (&["k(x) := -x^2, x < 1; 2, x >= 1", "Maks(k)"], "2"),
        (&["m(x) := x^2, x < 1; 0.5, x > 1", "Min(m)"], "0"),
        // Lister og tall er som før.
        (&["Maks({1, 5, 2})"], "5"),
        (&["Maks(3, 7)"], "7"),
        (&["a := 2", "Maks(a, 1, 2)"], "2"),
    ];
    for (rows, expected) in cases {
        assert_eq!(run_rows(rows), *expected, "{rows:?}");
    }
}

/// #69: `Maks(f(x))` og `Min(f(x))` er største og minste verdi på definisjonsmengden til `f`, som
/// `Maks(f)`. Før ble `f(x)` satt inn uten mengden, og svaret gjaldt hele tallinja.
#[test]
fn max_and_min_of_a_function_called_with_its_variable_keep_its_domain() {
    let cases: &[(&[&str], &str)] = &[
        // Maks i et endepunkt, Min i det andre.
        (&["h(x) := -x^2 + 3, 1 <= x <= 2", "Maks(h(x))"], "2"),
        (&["h(x) := -x^2 + 3, 1 <= x <= 2", "Min(h(x))"], "-1"),
        // Maks er toppunktet inne i mengden.
        (&["f(x) := x^3 - 3x, -2 <= x <= 3/2", "Maks(f(x))"], "2"),
        // Toppunktet er ikke maks, bunnpunktet ikke min: endepunktene vinner.
        (&["g(x) := x^3 - 3x, -3 <= x <= 3", "Maks(g(x))"], "18"),
        (&["g(x) := x^3 - 3x, -3 <= x <= 3", "Min(g(x))"], "-18"),
        // Min er bunnpunktet inne i mengden.
        (&["p(x) := x^2 - 2x, -1 <= x <= 4", "Min(p(x))"], "-1"),
        (&["p(x) := x^2 - 2x, -1 <= x <= 4", "Maks(p(x))"], "8"),
        // Mengden følger med inn i et uttrykk og med en annen bokstav.
        (&["h(x) := -x^2 + 3, 1 <= x <= 2", "Maks(h(x) + 1)"], "3"),
        (&["h(x) := -x^2 + 3, 1 <= x <= 2", "Maks(h(t))"], "2"),
        // `max` og `min` er alias (D49).
        (&["h(x) := -x^2 + 3, 1 <= x <= 2", "max(h(x))"], "2"),
        (&["h(x) := -x^2 + 3, 1 <= x <= 2", "min(h(x))"], "-1"),
        (&["max(-x^2 + 4x)"], "4"),
        // Et åpent endepunkt gir ingen minste verdi.
        (&["q(x) := x^2, 0 < x <= 2", "Min(q(x))"], "ERR fn.notAttained"),
        (&["q(x) := x^2, 0 < x <= 2", "Maks(q(x))"], "4"),
        // En mengde som ikke kan leses som ett intervall i variabelen, gir en feil, aldri svaret
        // på hele tallinja.
        (&["h(x) := -x^2 + 3, 1 <= x <= 2", "Maks(h(2x))"], "ERR fn.extremeUnknown"),
        // Flere funksjoner med mengde: snittet av mengdene.
        (&["h(x) := -x^2 + 3, 1 <= x <= 2", "g(x) := x, 0 <= x <= 5", "Maks(h(x) + g(x))"], "3"),
        (&["f(x) := x^2, 0 <= x <= 3", "g(x) := x, 0 <= x <= 3", "Maks(f(x) - g(x))"], "6"),
        (&["f(x) := x^2, 0 <= x <= 3", "g(x) := x, 0 <= x <= 3", "Min(f(x) - g(x))"], "-1/4"),
        (&["f(x) := x^2, 0 <= x <= 3", "Maks(f(x)^2 + f(x))"], "90"),
        (
            &["h(x) := -x^2 + 3, 1 <= x <= 2", "g(x) := x, 3 <= x <= 5", "Maks(h(x) + g(x))"],
            "ERR fn.extremeUnknown",
        ),
        // Konstante funksjoner: tallet når mengdene møtes, ellers en feil (R1 i reviewen).
        (&["h(x) := 5, 0 <= x <= 1", "Maks(h(x))"], "5"),
        (&["h(x) := 5, 0 <= x <= 1", "g(x) := 3, 1/2 <= x <= 3", "Maks(h(x) + g(x))"], "8"),
        (
            &["h(x) := 5, 0 <= x <= 1", "g(x) := 3, 2 <= x <= 3", "Maks(h(x) + g(x))"],
            "ERR fn.extremeUnknown",
        ),
        (
            &["h(x) := 5, 0 <= x <= 1", "g(x) := 3, 2 <= x <= 3", "Min(h(x) + g(x))"],
            "ERR fn.extremeUnknown",
        ),
        // Grenser f64 ikke skiller, avgjøres ikke (R2 i reviewen).
        (
            &["h(x) := x, 0 <= x <= 1", "g(x) := x, 1 + 1/10^18 <= x <= 2", "Maks(h(x) + g(x))"],
            "ERR fn.extremeUnknown",
        ),
        (
            &["h(x) := x, 1 <= x <= 2", "g(x) := x, 1 + 1/10^18 <= x <= 2", "Min(h(x) + g(x))"],
            "ERR fn.extremeUnknown",
        ),
        // Ubegrenset mengde, med og uten største verdi.
        (&["Maks(-x^2 + 4x)"], "4"),
        (&["Maks(x^3 + x)"], "ERR fn.maxUnbounded"),
        // Flere ledd og en variabel er funksjonen max og min, som `max(k(x), x)` (#136).
        (&["k(x) := 6x - x^2", "Maks(k(x), x)"], "max(6*x - x^2, x)"),
        (&["k(x) := 6x - x^2", "Maks(k, x)"], "max(6*x - x^2, x)"),
        (&["Min(x^2, x, 0, 2)"], "min(x^2, x, 0, 2)"),
        (&["min(x^2, x, 0, 2)"], "min(x^2, x, 0, 2)"),
        (&["k(x) := 6x - x^2", "g(x) := Maks(k(x), x)", "g(6)"], "6"),
        (&["k(x) := 6x - x^2", "g(x) := Min(k(x), x)", "g(1)"], "1"),
        // I en funksjonsdefinisjon er variabelen et ledd, og `max` med bokstaver er funksjonen.
        (&["h(x) := Maks(x^2, x)"], "h(x) = max(x^2, x)"),
        (&["k(x) := 6x - x^2", "max(k(x), x)"], "max(6*x - x^2, x)"),
        (&["Snitt(x^2, x, 0, 2)"], "ERR list.summaryForm"),
        // Tall og lister som før; `max` med flere ledd og bokstaver er funksjonen `max`.
        (&["Maks(2, 8, 5)"], "8"),
        (&["Min({7, 3, 9})"], "3"),
        (&["max(2, 8)"], "8"),
        (&["max(x, 1)"], "max(x, 1)"),
        (&["Maks(x^2, 3)"], "max(x^2, 3)"),
        // Delt forskrift: `Maks(m(x))` er `Maks(m)` (#138); et tall inn er verdien der.
        (&["m(x) := Hvis(x < 0, 1 - x^2, 1 - x)", "Maks(m(x))"], "1"),
        (&["m(x) := Hvis(x < 0, 1 - x^2, 1 - x)", "Maks(m(t))"], "1"),
        (&["m(x) := Hvis(x < 0, 1 - x^2, 1 - x)", "Min(m(x))"], "ERR fn.minUnbounded"),
        (&["m(x) := Hvis(x < 0, 1 - x^2, 1 - x)", "Maks(m(2))"], "-1"),
        (&["p(x) := Hvis(x < 0, x + 3, 3 - x^2)", "Maks(p(x))"], "3"),
        (&["p(x) := Hvis(x < 0, x + 3, 3 - x^2)", "Maks(p)"], "3"),
        // Biter på intervaller med to ender, med og uten variabelen (#165).
        (&["p(x) := Hvis(-1 <= x < 0, x + 3, 0 <= x <= 2, 3 - x^2)", "Min(p(x))"], "-1"),
        (&["p(x) := Hvis(-1 <= x < 0, x + 3, 0 <= x <= 2, 3 - x^2)", "Min(p)"], "-1"),
    ];
    for (rows, expected) in cases {
        assert_eq!(run_rows(rows), *expected, "{rows:?}");
    }
}

/// #69: endres definisjonsmengden, følger `Maks(f)` og `Maks(f(x))` med; slettes `f`, gir de en feil.
#[test]
fn max_follows_an_edited_domain_and_fails_when_the_function_is_deleted() {
    let mut s = ten_digits();
    put_at(&mut s, 1, "f(x) := x^2 - 4x, -1 <= x <= 5");
    put_at(&mut s, 2, "Maks(f)");
    put_at(&mut s, 3, "Maks(f(x))");
    let outputs = |s: &Session| -> Vec<String> {
        s.cas_rows()[1..]
            .iter()
            .map(|r| match (&r.output, code(r)) {
                (_, Some(code)) => format!("ERR {code}"),
                (Some(o), None) => o.text.clone(),
                (None, None) => String::new(),
            })
            .collect()
    };
    assert_eq!(outputs(&s), ["5", "5"]);
    put_at(&mut s, 1, "f(x) := x^2 - 4x, -1 <= x <= 3");
    assert_eq!(outputs(&s), ["5", "5"]);
    put_at(&mut s, 1, "f(x) := x^2 - 4x, 0 <= x <= 6");
    assert_eq!(outputs(&s), ["12", "12"]);
    put_at(&mut s, 1, "f(x) := x^2 - 4x, 0 <= x < 6");
    assert_eq!(outputs(&s), ["ERR fn.notAttained", "ERR fn.notAttained"]);
    assert!(s.cas_delete(1));
    // Radene rykker opp. Uten funksjonen er `f` et ukjent navn (#138), og `f(x)` ikke en funksjon.
    let after: Vec<String> =
        s.cas_rows().iter().map(|r| format!("ERR {}", code(r).unwrap_or("-"))).collect();
    assert_eq!(after, ["ERR unknownName", "ERR parse.notAFunction"]);
}

/// #138: `Maks(f)` og `Min(f)` med et navn som ikke finnes, gir «Ukjent navn» som `Nullpunkt(f)`
/// og `Deriver(f)`. Variabelen, en definert funksjon, et tall og en liste regnes som før.
#[test]
fn max_and_min_of_a_missing_function_name_give_unknown_name() {
    for line in ["Maks(f)", "Min(f)", "max(f)", "Maks(a)", "Nullpunkt(f)", "Ekstremalpunkt(f)"] {
        assert_eq!(run_rows(&[line]), "ERR unknownName", "{line}");
    }
    let cases: &[(&[&str], &str)] = &[
        (&["Maks(x)"], "ERR fn.maxUnbounded"),
        (&["Maks(x, 1)"], "max(x, 1)"),
        (&["Maks(a, 1)"], "max(a, 1)"),
        (&["f(x) := 1 - x^2", "Maks(f)"], "1"),
        (&["a := 3", "Maks(a)"], "3"),
        (&["l := {1, 4}", "Maks(l)"], "4"),
    ];
    for (rows, expected) in cases {
        assert_eq!(run_rows(rows), *expected, "{rows:?}");
    }
}

/// #165: et kall på `Maks` eller `Min` med et navn som ikke finnes, gir «Ukjent navn» også inne i
/// et uttrykk og i en definisjon, ikke «vokser uten grense». Det samme når raden med `f` er
/// slettet. Med `f` definert regnes radene, og funksjonens egen variabel er ikke ukjent.
#[test]
fn max_of_a_missing_function_inside_an_expression_gives_unknown_name() {
    for line in [
        "Maks(f) + 1",
        "2 Maks(f)",
        "Min(f) + 1",
        "g(x) := Maks(f) + x",
        "Deriver(a) + 1",
        "g(x) := Maks(f)",
        "g(x) := Min(f)",
        "g(x) := Deriver(a)",
    ] {
        assert_eq!(run_rows(&[line]), "ERR unknownName", "{line}");
    }
    let cases: &[(&[&str], &str)] = &[
        (&["f(x) := 4 - x^2", "Maks(f) + 1"], "5"),
        (&["f(x) := 4 - x^2", "2 Maks(f)"], "8"),
        (&["f(x) := 4 - x^2", "g(x) := Maks(f) + x"], "g(x) = x + 4"),
        (&["Maks(x) + 1"], "ERR fn.maxUnbounded"),
        (&["g(f) := Maks(f) + 1"], "ERR fn.maxUnbounded"),
        (&["f(x) := 4 - x^2", "g(x) := Maks(f)"], "g(x) = 4"),
        (&["a(x) := x^3", "g(x) := Deriver(a)"], "g(x) = 3*x^2"),
        (&["g(x) := Maks(x)"], "ERR fn.maxUnbounded"),
        (&["g(f) := Maks(f)"], "ERR fn.maxUnbounded"),
    ];
    for (rows, expected) in cases {
        assert_eq!(run_rows(rows), *expected, "{rows:?}");
    }
    let mut s = ten_digits();
    put_at(&mut s, 1, "f(x) := 4 - x^2");
    put_at(&mut s, 2, "Maks(f) + 1");
    put_at(&mut s, 3, "g(x) := Min(f) + x");
    assert!(s.cas_delete(1));
    let after: Vec<String> =
        s.cas_rows().iter().map(|r| format!("ERR {}", code(r).unwrap_or("-"))).collect();
    assert_eq!(after, ["ERR unknownName", "ERR unknownName"]);
}

/// #165: `Maks` og `Min` av en funksjon skrevet med `Hvis` og flere vilkår der hver bit har to
/// ender, som den samme forskriften med semikolon. En ende som ikke er med, gir ingen verdi der
/// (`fn.notAttained`). Overlapper vilkårene, gjelder det første som er sant.
#[test]
fn max_and_min_of_if_with_two_sided_pieces() {
    let m = "m(x) := Hvis(0 <= x <= 1, x, 1 < x <= 2, 2 - x)";
    for (rows, expected) in [
        ([m, "Maks(m)"], "1"),
        ([m, "Min(m)"], "0"),
        ([m, "Maks(m(x))"], "1"),
        // Som med semikolon: et navngitt punkt per nullpunkt (det første er `A`).
        ([m, "Nullpunkt(m)"], "A = (0, 0)"),
        ([m, "m(1.5)"], "0.5"),
        (["m(x) := Hvis(0 <= x < 1, x, 1 < x <= 2, 2 - x)", "Maks(m)"], "ERR fn.notAttained"),
        (["m(x) := Hvis(0 <= x < 1, x, 1 < x <= 2, 2 - x)", "Min(m)"], "0"),
        (["m(x) := Hvis(0 < x < 1, x^2, 1 <= x < 3, x - 1)", "Min(m)"], "0"),
        (["m(x) := Hvis(-1 <= x <= 0, x + 1, 2 <= x <= 3, x)", "Maks(m)"], "3"),
        (["m(x) := Hvis(0 <= x <= 1, x)", "Min(m)"], "0"),
        (["m(x) := Hvis(0 <= x <= 1, x, 2 - x)", "Maks(m)"], "ERR fn.maxUnbounded"),
        (["m(x) := Hvis(0 <= x <= 1, x, 2 - x)", "m(-1)"], "3"),
        (["m(x) := Hvis(0 <= x <= 1, x, 0.5 < x <= 2, 2 - x)", "Maks(m)"], "1"),
    ] {
        assert_eq!(run_rows(&rows), expected, "{rows:?}");
    }
}

/// En bit av `Hvis` med et tomt intervall er ikke en del av funksjonen: den gir en feil, aldri
/// endepunktene sine som verdier (`Maks` var 100). Ett punkt er ikke et tomt intervall.
#[test]
fn an_if_piece_on_an_empty_interval_gives_no_value() {
    for m in [
        "m(x) := Hvis(2 <= x <= 1, 100, 3 <= x <= 4, x)",
        "m(x) := Hvis(3 <= x <= 4, x, 2 <= x <= 1, 100)",
        "m(x) := Hvis(1 < x <= 1, 100, 3 <= x <= 4, x)",
        "m(x) := Hvis(3 <= x <= 4, x, 1 <= x < 1, 100)",
        "m(x) := Hvis(1 < x < 1, -100, x^2)",
    ] {
        for extreme in ["Maks(m)", "Min(m)"] {
            let shown = run_rows(&[m, extreme]);
            assert!(shown.starts_with("ERR"), "{m}, {extreme}: {shown}");
        }
    }
    let point = "m(x) := Hvis(1 <= x <= 1, 5, 3 <= x <= 4, x)";
    assert_eq!(run_rows(&[point, "Maks(m)"]), "5");
    assert_eq!(run_rows(&[point, "Min(m)"]), "3");
}

#[test]
fn a_domain_gives_exact_points_when_the_whole_line_does() {
    assert_eq!(on("Toppunkt", "x*sqrt(2 - ln(x))", "1", "5"), "A = (e^(3/2), sqrt(2)*e^(3/2)/2)");
    // Uendelig mange løsninger på tallinja gir eksakte punkter i intervallet.
    assert_eq!(on("Toppunkt", "sin(x)", "0", "10"), "A = (π/2, 1), B = (5*π/2, 1)");
    // Med definisjonsmengde er svaret den endelige listen, eksakt, også nullpunktene.
    assert_eq!(on("Nullpunkt", "sin(x)", "0", "2π"), "A = (0, 0), B = (π, 0), C = (2*π, 0)");
}

#[test]
fn zeros_over_the_whole_line_are_the_general_solution() {
    // Samme form som `Løs`.
    assert_eq!(run_rows(&["Nullpunkt(sin(x))"]), run_rows(&["Løs(sin(x) = 0)"]));
    assert_eq!(run_rows(&["Nullpunkt(2sin(x) - 1)"]), run_rows(&["Løs(2sin(x) - 1 = 0)"]));
    // En ende av definisjonsmengden gir en grense på `k`.
    assert_eq!(run_rows(&["f(x) := sin(x), x >= 0", "Nullpunkt(f)"]), "x = k·π (k ∈ ℤ, k ≥ 0)");
    // Topp- og bunnpunkter har samme generelle form.
    assert_eq!(
        run_rows(&["Ekstremalpunkt(sin(x))"]),
        "Toppunkt = (π/2 + k·2π, 1) ∨ Bunnpunkt = (3*π/2 + k·2π, -1) (k ∈ ℤ)"
    );
    assert_eq!(run_rows(&["Toppunkt(sin(x))"]), "(π/2 + k·2π, 1) (k ∈ ℤ)");
    assert_eq!(run_rows(&["Bunnpunkt(sin(x))"]), "(3*π/2 + k·2π, -1) (k ∈ ℤ)");
    // Terrassepunkter har ingen generell form, men en periode uten noen avgjør at det ikke er noen.
    assert_eq!(run_rows(&["Terrassepunkt(sin(x))"]), "{}");
    assert_eq!(run_rows(&["Terrassepunkt(sin(x)^3)"]), "ERR cas.infinitelyManyPoints");
}

#[test]
fn the_interval_form_is_gone_and_says_where_the_domain_goes() {
    for row in [
        "Ekstremalpunkt(x^2, 0, 5)",
        "Toppunkt(x^2; 0, 5)",
        "Bunnpunkt(x^2; 0, 5)",
        "Terrassepunkt(x^3; -1, 2)",
        "Vendepunkt(x^3; -1, 2)",
        "Nullpunkt(x^2 - 1, -1, 1)",
        "Extremum(x^2, 0, 5)",
        "Toppunkt(x^2; 3, 1)",
    ] {
        assert_eq!(run_rows(&[row]), "ERR cas.intervalRemoved", "{row}");
    }
}

/// E106: nummeret på punktet med et intervall etter (`Ekstremalpunkt(f, 1, -20, 20)`) sto som ekko
/// av inndata uten feil. Intervallet er fjernet også etter nummeret, og et nummer som ikke er et helt
/// tall fra 1, sier hva som gjelder. Et gyldig nummer gir fortsatt punktet.
#[test]
fn a_numbered_point_with_an_interval_or_a_bad_number_is_an_error_not_an_echo() {
    let f = "f(x) := x^3 - 3x";
    for row in [
        "Ekstremalpunkt(f, 1, -20, 20)",
        "Nullpunkt(f, 1, -20, 20)",
        "A := Nullpunkt(f, 2, -2, 2)",
        "Extremum(f, 1, -20, 20)",
        "Ekstremalpunkt(x^3 - 3x, 1, -20, 20)",
        "Ekstremalpunkt(f, 1, -20)",
        // Med variabelen der nummeret står: figuren nektet kallet, og raden ble ekko.
        "Ekstremalpunkt(f, x, -20, 20)",
        "Nullpunkt(f, x, -20, 20)",
        "A := Ekstremalpunkt(f, x, -20, 20)",
        // Med ukjente grenser nekter CAS-motoren kallet inne i figuren; meldingen er svaret.
        "Ekstremalpunkt(f, x, a, b)",
        "Nullpunkt(f, 1, a, b)",
        // D382: Toppunkt-familien har de samme formene som `Ekstremalpunkt`.
        "Bunnpunkt(f, 1, -20, 20)",
        "Toppunkt(f, x, -20, 20)",
    ] {
        assert_eq!(run_rows(&[f, row]), "ERR cas.intervalRemoved", "{row}");
    }
    for row in [
        "Ekstremalpunkt(f, 0)",
        "Ekstremalpunkt(f, -1)",
        "Nullpunkt(f, 1.5)",
        "Toppunkt(f, 0)",
        "Vendepunkt(f, 1.5)",
        "Terrassepunkt(f, -1)",
    ] {
        assert_eq!(run_rows(&[f, row]), "ERR cas.pointNumber", "{row}");
    }
    assert_eq!(run_rows(&[f, "Ekstremalpunkt(f, 2)"]), "A = (1, -2)");
    assert_eq!(run_rows(&[f, "Bunnpunkt(f, 1)"]), "A = (1, -2)");
    assert_eq!(run_rows(&[f, "Toppunkt(f, 2)"]), "ERR geo.noSuchSolution");
}

/// En variabel som ikke står i funksjonen (`Ekstremalpunkt(f, a)` med `a` udefinert) ga svaret for
/// en konstant funksjon, `{}`, som så ut som «ingen ekstremalpunkter». Nå sier raden hvilken
/// variabel funksjonen har, i alle kommandoene som tar en funksjon og en variabel.
#[test]
fn a_variable_the_function_does_not_have_is_an_error_not_an_empty_answer() {
    let f = "f(x) := x^3 - 3x";
    for row in [
        "Ekstremalpunkt(f, a)",
        "Ekstremalpunkt(f; t)",
        "Nullpunkt(f, a)",
        "Toppunkt(f; a)",
        "Bunnpunkt(f; a)",
        "Vendepunkt(f; a)",
        "Terrassepunkt(f; a)",
        "Asymptote(f; a)",
        "Derivert(f; a)",
        "Integral(f; a)",
        "Integral(f; a, 0, 1)",
        "Grense(f; a, 2)",
        "Taylor(f; a, 0, 3)",
        "Ekstremalpunkt(x^3 - 3x; a)",
        "Asymptote(1/x; a)",
    ] {
        assert_eq!(run_rows(&[f, row]), "ERR cas.foreignVariable", "{row}");
    }
    // Funksjonens egen variabel, en bokstav som står i uttrykket, og derivert av en konstant.
    assert_eq!(run_rows(&[f, "Ekstremalpunkt(f; x)"]), "{Toppunkt = (-1, 2), Bunnpunkt = (1, -2)}");
    assert_eq!(run_rows(&["Ekstremalpunkt(x^3 - a x; a)"]), "{}");
    assert_eq!(run_rows(&["Derivert(x^2; a)"]), "0");
    assert_eq!(run_rows(&["Integral(5; x)"]), "5*x");
}

/// Variabelen står etter semikolon eller komma, som i `Ekstremalpunkt` (D382), og et intervall
/// etter komma er den fjernede intervallformen.
#[test]
fn the_variable_may_follow_a_comma_or_a_semicolon() {
    for text in ["Toppunkt(x^2, 0, 5)", "Bunnpunkt(x^2, 0, 5)"] {
        assert_eq!(run_rows(&[text]), "ERR cas.intervalRemoved", "{text}");
    }
    assert_eq!(run_rows(&["Terrassepunkt(x^3, x)"]), "{(0, 0)}");
    assert_eq!(run_rows(&["Vendepunkt(x^3, x)"]), "{(0, 0)}");
    assert_eq!(run_rows(&["Bunnpunkt(x^3 - 3x; x)"]), "{(1, -2)}");
    assert_eq!(run_rows(&["Nullpunkt(x^2 - 1; x)"]), "x = -1 ∨ x = 1");
    assert_eq!(
        run_rows(&["Ekstremalpunkt(x^3 - 3x; x)"]),
        "{Toppunkt = (-1, 2), Bunnpunkt = (1, -2)}"
    );
}

#[test]
fn the_interval_form_is_gone_in_the_algebra_field_too() {
    let mut s = Session::new();
    input(&mut s, "f(x) = x^2");
    for text in ["Ekstremalpunkt(f, 0, 5)", "Toppunkt(f; 0, 5)", "Nullpunkt(f, -1, 1)"] {
        let InputResult::Error { error, .. } = eval(&mut s, text) else {
            panic!("{text}: skulle gitt en feil")
        };
        assert_eq!(error.code, "cas.intervalRemoved", "{text}");
    }
    // Definisjonsmengden på funksjonen virker som før.
    input(&mut s, "g(x) := x^2, -1 <= x <= 5");
    input(&mut s, "Ekstremalpunkt(g)");
    // Intervaller i andre kommandoer er urørt.
    input(&mut s, "Integral(x^2; 0, 1)");
}

#[test]
fn extremal_points_list_maxima_and_minima_with_their_label_but_no_terrace_points() {
    assert_eq!(
        run_rows(&["Ekstremalpunkt(x^3 - 3x)"]),
        "{Toppunkt = (-1, 2), Bunnpunkt = (1, -2)}"
    );
    // Et terrassepunkt er ikke et ekstremalpunkt; det finnes bare via `Terrassepunkt`.
    assert_eq!(run_rows(&["Ekstremalpunkt(x^3)"]), "{}");
    assert_eq!(run_rows(&["Terrassepunkt(x^3)"]), "{(0, 0)}");
    assert_eq!(run_rows(&["Ekstremalpunkt(x^4 - 4x^3)"]), "{Bunnpunkt = (3, -27)}");
    assert_eq!(run_rows(&["Terrassepunkt(x^4 - 4x^3)"]), "{(0, 0)}");
    assert_eq!(run_rows(&["Ekstremalpunkt(x^4 - 2x^3)"]), "{Bunnpunkt = (3/2, -27/16)}");
    // Engelske navn.
    assert_eq!(run_rows(&["LocalMaximum(x^3 - 3x)"]), "{(-1, 2)}");
    assert_eq!(run_rows(&["LocalMinimum(x^3 - 3x)"]), "{(1, -2)}");
    assert_eq!(run_rows(&["StationaryInflection(x^3)"]), "{(0, 0)}");
    assert_eq!(run_rows(&["Extremum(x^3 - 3x)"]), "{Toppunkt = (-1, 2), Bunnpunkt = (1, -2)}");
}

#[test]
fn wrong_use_is_an_error_code() {
    assert_eq!(run_rows(&["Toppunkt(x^2; 3, 1)"]), "ERR cas.intervalRemoved");
    // Som `Ekstremalpunkt()`: kommandoen er også en konstruksjon (D382).
    assert_eq!(run_rows(&["Toppunkt()"]), "ERR geo.arguments");
}

fn objects(s: &Session) -> Vec<String> {
    s.objects().into_iter().filter_map(|o| o.name).collect()
}

fn input(s: &mut Session, text: &str) {
    let r = eval(s, text);
    assert!(matches!(r, InputResult::Ok { .. }), "{text}: {r:?}");
}

/// Bare faktiske kjeglesnitt avvises i `Toppunkt`; en funksjonsgraf skrevet som likning gir
/// maksimum som før.
#[test]
fn toppunkt_of_an_explicit_graph_still_works() {
    let mut s = Session::new();
    input(&mut s, "g: y = 4 - x^2");
    for text in ["Toppunkt(y = 4 - x^2)", "Toppunkt(g)"] {
        match eval(&mut s, text) {
            InputResult::Ok { .. } => {}
            other => panic!("{text}: {other:?}"),
        }
    }
}

#[test]
fn the_conic_vertex_is_called_aksepunkt_and_toppunkt_is_only_for_functions() {
    let mut s = Session::new();
    for text in ["F = (-3, 0)", "G = (3, 0)", "P = (0, 4)", "k = Ellipse(F, G, P)"] {
        input(&mut s, text);
    }
    let before = objects(&s).len();
    input(&mut s, "Aksepunkt(k)");
    input(&mut s, "AxisPoint(k, 2)");
    assert!(objects(&s).len() > before);
    input(&mut s, "f(x) = x^3 - 3x");
    input(&mut s, "t = Toppunkt(f)");
    input(&mut s, "Aksepunkt(x^2/25 + y^2/9 = 1)");
    // Likningen `x^2 = y` er en graf for motoren, men parabelen er et kjeglesnitt (#276).
    input(&mut s, "p = Parabel((0, 1/4), y = -1/4)");
    // Et kjeglesnitt i `Toppunkt` og `Vertex` gir en feil som viser til `Aksepunkt`.
    for text in ["Toppunkt(k)", "toppunkt(k)", "Toppunkt(p)", "Toppunkt(x^2/25 + y^2/9 = 1)"] {
        match eval(&mut s, text) {
            InputResult::Error { error, .. } => {
                assert!(error.message.contains("Aksepunkt"), "{text}: {}", error.message);
            }
            other => panic!("{text}: {other:?}"),
        }
    }
    // `Vertex` er bare hjørnet i en mangekant.
    assert!(matches!(eval(&mut s, "Vertex(k)"), InputResult::Error { .. }));
}

#[test]
fn second_derivative_checks_the_seam_again() {
    let f = "f(x):=x^2,x<0;2*x^2,x>=0";
    assert_eq!(run_rows(&[f, "g(x):=Derivert(f;2)", "g(0)"]), run_rows(&[f, "f''(0)"]));
}

#[test]
fn flat_seam_is_a_minimum() {
    assert_eq!(run_rows(&["f(x):=x^4,x<=0;2*x^4,x>0", "Bunnpunkt(f)"]), "A = (0, 0)");
    assert_eq!(run_rows(&["f(x):=1+x^4,x<=0;1+2*x^4,x>0", "Bunnpunkt(f)"]), "A = (0, 1)");
}

#[test]
fn integrable_singularity_has_no_maximum() {
    assert!(run_rows(&["f(x):=1/sqrt(abs(x-1)), 0<=x<=4", "Maks(f)"]).starts_with("ERR "));
}

/// `Tangent(A, f)` med et punkt utenfor grafen gir tangentene gjennom punktet (E21 (3)), ikke
/// tangenten i x(A) i stillhet. Her finnes ingen.
#[test]
fn a_point_off_the_graph_without_tangents_is_an_error() {
    let mut s = Session::new();
    input(&mut s, "f(x) = x^2");
    input(&mut s, "A = (1, 1)");
    input(&mut s, "B = (1, 5)");
    input(&mut s, "t = Tangent(A, f)");
    match eval(&mut s, "u = Tangent(B, f)") {
        InputResult::Error { error, .. } => assert_eq!(error.code, "cas.noTangentFromPoint"),
        other => panic!("{other:?}"),
    }
    assert_eq!(
        run_rows(&["f(x) := x^2", "B := (1, 5)", "Tangent(B, f)"]),
        "ERR cas.noTangentFromPoint"
    );
    assert_eq!(run_rows(&["f(x) := x^2", "A := (1, 1)", "Tangent(A, f)"]), "l: y = 2*x - 1");
    // Et punkt utenfor definisjonsmengden ligger ikke på grafen, selv om formelen passer.
    let domain = "f(x) := x^2, 0 <= x <= 2";
    assert_eq!(run_rows(&[domain, "A := (-1, 1)", "Tangent(A, f)"]), "ERR cas.noTangentFromPoint");
    assert_eq!(run_rows(&[domain, "A := (1, 1)", "Tangent(A, f)"]), "l: y = 2*x - 1");
    // `f(x)` som argument er den samme funksjonen som `f`, med definisjonsmengden (E42).
    assert_eq!(
        run_rows(&[domain, "A := (-1, 1)", "Tangent(A, f(x))"]),
        "ERR cas.noTangentFromPoint"
    );
    assert_eq!(run_rows(&[domain, "A := (1, 1)", "Tangent(A, f(x))"]), "l: y = 2*x - 1");
    // En konstant funksjon sendes inn som funksjon, ikke som tallet 5 (E42).
    for call in ["Tangent(A, f)", "Tangent(A, f(x))"] {
        assert_eq!(run_rows(&["f(x) := 5", "A := (-1, 1)", call]), "ERR cas.noTangentFromPoint");
        assert_eq!(run_rows(&["f(x) := 5", "A := (1, 5)", call]), "l: y = 5");
    }
    // sqrt i origo ligger på grafen, men har ikke noe stigningstall: den opprinnelige feilen.
    assert_eq!(run_rows(&["f(x) := sqrt(x)", "A := (0, 0)", "Tangent(A, f)"]), "ERR cas.undefined");
}

#[test]
fn parametric_functions_give_points_in_the_parameters_or_an_explaining_code() {
    for (rows, expected) in [
        (["f(x) := a^2 x^2 - 4 a^2 x", "Bunnpunkt(f)"], "{(2, -4*a^2)}"),
        (["f(x) := a x^3 - 3 a x", "Vendepunkt(f)"], "{(0, 0)}"),
        // Fortegnet til `a` avgjør om punktet er topp eller bunn.
        (["f(x) := a x^2 - 4 a x", "Toppunkt(f)"], "ERR cas.parameterSignOne"),
        (["f(x) := a x^2 - 4 a x", "Ekstremalpunkt(f)"], "ERR cas.parameterSignOne"),
        // Med definisjonsmengde kan endepunktene ikke avgjøres uten tall.
        (["f(x) := a x^2 e^(-k x), x >= 0", "Vendepunkt(f)"], "ERR cas.parameterDomain"),
    ] {
        assert_eq!(run_rows(&rows), expected, "{rows:?}");
    }
}

/// #205: terrassepunktet i en knekk der stigningen er null, og skjøter langt fra origo.
#[test]
fn kinks_and_seams_are_decided_exactly() {
    for (rows, expected) in [
        (&["f(x) := x*abs(x)", "Terrassepunkt(f)"][..], "A = (0, 0)"),
        (&["f(x) := x*abs(x)", "Ekstremalpunkt(f)"], "{}"),
        (&["f(x) := x*abs(x) + x/1000", "Terrassepunkt(f)"], "{}"),
        (&["f(x) := 1+x^10, x < 0; 1+x^12, x >= 0", "Bunnpunkt(f)"], "A = (0, 1)"),
        // For flat til at motoren kan avgjøre den: en feil, ikke «ingen punkter».
        (&["f(x) := 1+x^30, x < 0; 1+x^32, x >= 0", "Bunnpunkt(f)"], "ERR fn.piecewiseUnsupported"),
        (
            &["f(x) := (x-100001)^2, x < 100000; 1-2*(x-100000), x >= 100000", "Ekstremalpunkt(f)"],
            "{}",
        ),
    ] {
        assert_eq!(run_rows(rows), expected, "{rows:?}");
    }
    // Knekken er bare kjent tilnærmet. Stigningen der er 0, 10^-6 eller umulig å avgjøre.
    for (f, expected) in [
        ("(x^3-x-1)*abs(x^3-x-1), 1 <= x <= 2", "A ≈ (1.324717957, 0)"),
        // Den deriverte er aldri 0, men det er ikke vist: en feil, ikke «ingen punkter» (D18).
        ("(x^3-x-1)*abs(x^3-x-1)+x/1000000, 1 <= x <= 2", "ERR cas.noPointsFound"),
        ("(x^3-x-1)*abs((x^3-x-1)*(x-3)), 1 <= x <= 2", "ERR cas.terraceUndecided"),
        ("(e^x+x)*abs(e^x+x), -2 <= x <= 2", "A ≈ (-0.5671432904, 0)"),
        ("(e^x+x)*abs(e^x+x)+x/1000000, -2 <= x <= 2", "ERR cas.noPointsFound"),
        ("sin(x)*abs(sin(x)), 1 <= x <= 4", "A = (π, 0)"),
        ("sin(x)*abs(sin(x))+x/1000000, 1 <= x <= 4", "ERR cas.noPointsFound"),
        ("(x-2)*abs(x-2)", "A = (2, 0)"),
        ("x^2*abs(x)", "{}"),
    ] {
        let define = format!("f(x) := {f}");
        assert_eq!(run_rows(&[define.as_str(), "Terrassepunkt(f)"]), expected, "{f}");
    }
    // Et uønsket terrassepunkt gjør ikke svaret tilnærmet.
    let mut s = Session::new();
    crate::common::put(&mut s, "f(x) := (x^3-x-1)*abs(x^3-x-1)");
    let row = crate::common::put(&mut s, "Toppunkt(f)");
    assert_eq!(row.result[0].value.text, "D = (-sqrt(3)/3, 4*sqrt(3)/9 - 31/27)".replace('D', "A"));
}
