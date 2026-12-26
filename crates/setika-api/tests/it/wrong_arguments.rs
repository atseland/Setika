//! #99 og #48: et kall til en kommando i registeret med riktig antall, men feil slags argumenter,
//! står aldri uregnet som et svar med `=`. Raden gir en feil med skrivemåten (D52), «Ukjent navn»
//! (D360) eller et glidertilbud (D364).

use crate::common::{run_rows, ten_digits_on};
use setika_api::{CasMode, CasResult, SurfaceKind};
use setika_expr::commands::{COMMANDS, Owner};

/// Går gjennom hele registeret med tall og punkter som argumenter, i planet og i rommet. En rad
/// uten feil, uten objekt og uten navn som kan bli glidere, der svaret er kallet selv, er et ekko.
/// En figurrad uten objekt, uten feil og uten navn som kan bli glidere, er like stum. En rad som
/// lager et objekt, skal regne også når den er skjult.
#[test]
fn no_command_echoes_arguments_of_the_wrong_kind() {
    let mut echoes = Vec::new();
    for kind in [SurfaceKind::Plane, SurfaceKind::Space] {
        for command in COMMANDS.iter().filter(|c| c.owner() != Owner::View) {
            let least = command.arity.min.max(1) as usize;
            for count in [least, least + 1].into_iter().filter(|&n| command.arity.accepts(n)) {
                for argument in ["1", "(1, 2)"] {
                    let input = format!("{}({})", command.name(), vec![argument; count].join(", "));
                    let mut session = ten_digits_on(kind);
                    let CasResult::Ok { row } = session.cas_eval(1, &input, CasMode::Exact) else {
                        continue;
                    };
                    if row.error.is_some() {
                        let code = serde_json::to_value(&row).unwrap()["error"]["code"].clone();
                        assert_ne!(code, "cas.usageHelp", "{input}: kommandoen mangler skrivemåte");
                        continue;
                    }
                    // En rad som lager et objekt, regner også skjult.
                    if row.object.is_some() {
                        let _ = session.cas_show(1, false);
                        let _ = session.cas_eval(1, &input, CasMode::Exact);
                        let hidden = serde_json::to_value(&session.cas_rows()[0]).unwrap();
                        if !hidden["error"].is_null() {
                            echoes.push(format!(
                                "{kind:?}: {input} skjult → {}",
                                hidden["error"]["code"]
                            ));
                        }
                    }
                    let echoed = row
                        .output
                        .as_ref()
                        .is_some_and(|o| o.text.contains(&format!("{}(", command.name())));
                    // En figurrad uten objekt og uten feil er like stum som et ekko.
                    if (echoed || row.figure)
                        && row.object.is_none()
                        && row.undefined_names.is_empty()
                    {
                        echoes.push(format!("{kind:?}: {input} → {}", row.output.unwrap().text));
                    }
                }
            }
        }
    }
    assert!(echoes.is_empty(), "ekko eller feil:\n{}", echoes.join("\n"));
}

#[test]
fn an_argument_of_the_wrong_kind_gives_the_usage() {
    for (rows, expected) in [
        (&["Vektor(1)"][..], "ERR cas.usage"),
        (&["Lengde(1)"], "ERR cas.usage"),
        (&["Radius(1)"], "ERR cas.usage"),
        (&["Radius(x)"], "ERR cas.usage"),
        (&["2 Radius(1)"], "ERR cas.usage"),
        (&["Tekst(1, 2)"], "ERR cas.usage"),
        (&["Kurve(1, 2, 3, 4)"], "ERR cas.usage"),
        // En figurrad som figuren avviser: skrivemåten, ellers figurens egen forklaring.
        (&["RegulærMangekant((0, 0), (1, 0), (1, 2))"], "ERR cas.usage"),
        (&["PunktPå((1, 2), (1, 2))"], "ERR geo.invalidDefinition"),
        (&["LinjestykkeMedLengde((1, 2), (1, 2))"], "ERR geo.invalidExpression"),
        (&["Midtpunkt((0, 0), (2, 2))"], "A = (1, 1)"),
        // En tekst uten punkt tegnes ikke heller med øyet (`geo.textForm`).
        (&["Tekst(\"Hei\")"], "ERR cas.usage"),
        (&["t2 = Tekst(\"Hei\")"], "ERR cas.usage"),
        // Et nakent navn som ikke er definert, er et ukjent navn (D360).
        (&["Radius(c)"], "ERR unknownName"),
        (&["Lengde(u)"], "ERR unknownName"),
        // Gyldige former regner som før.
        (&["u = Vektor((1, 2))", "Lengde(u)"], "2.236067978"),
        (&["Lengde([3, 4])"], "5"),
        (&["c = Sirkel((0, 0), 2)", "Radius(c)"], "2"),
        (&["A = (1, 2)", "x(A)"], "1"),
    ] {
        assert_eq!(run_rows(rows), expected, "{rows:?}");
    }
}

/// #48: på en plass der figuren bare tar et fast tall, kan en glider ikke styre figuren, så et
/// navn som ikke er definert, er et ukjent navn, ikke et ekko eller en tom figurrad. Er navnet
/// definert, regner raden. Radien i `Sirkel` og parameteren i `PunktPå` kan bli en glider (D364,
/// #185).
#[test]
fn an_undefined_name_where_the_figure_takes_a_fixed_number_is_unknown() {
    for (rows, expected) in [
        (&["RegulærMangekant((0, 0), (1, 0), n)"][..], "ERR unknownName"),
        (&["f(x) := x^2", "g(x) := 2x", "GrafSkjæring(f, g, k)"], "ERR unknownName"),
        (&["f(x) := x^2", "g(x) := 2x", "GrafSkjæring(f, g, 1, 0, k)"], "ERR unknownName"),
        // Også navnene i et uttrykk på plassen.
        (&["RegulærMangekant((0, 0), (1, 0), n + 1)"], "ERR unknownName"),
        (&["f(x) := x^2", "g(x) := 2x", "GrafSkjæring(f, g, k - 1)"], "ERR unknownName"),
        (
            &["n = 4", "RegulærMangekant((0, 0), (1, 0), n + 1)"],
            "RegulærMangekant((0, 0), (1, 0), n + 1)",
        ),
        (&["f(x) := x^2", "b = 1", "PunktPå(f, b)"], "A = (1, 1)"),
        (&["f(x) := x^2", "g(x) := 2x", "k = 2", "GrafSkjæring(f, g, k)"], "A = (2, 4)"),
        // Bare variantene med så mange argumenter: punktet på en implisitt kurve.
        (&["k: x^4 + y^4 = 1", "PunktPå(k, 0.5, b)"], "ERR unknownName"),
        // På en fast tallplass er heller ikke `t` og `x` variabler.
        (&["f(x) := x^2", "PunktPå(f, t)"], "ERR unknownName"),
        (&["f(x) := x^2", "PunktPå(f, x)"], "ERR unknownName"),
        (&["RegulærMangekant((0, 0), (1, 0), x)"], "ERR unknownName"),
    ] {
        assert_eq!(run_rows(rows), expected, "{rows:?}");
    }
    let mut session = ten_digits_on(SurfaceKind::Plane);
    let CasResult::Ok { row } = session.cas_eval(1, "Sirkel((0, 0), r)", CasMode::Exact) else {
        panic!()
    };
    assert_eq!(row.undefined_names, ["r"]);
    for (text, names) in [("PunktPå(f, b)", ["b"]), ("PunktPå(f, 2b)", ["b"])] {
        session.cas_eval(2, "f(x) := x^2", CasMode::Exact);
        let CasResult::Ok { row } = session.cas_eval(3, text, CasMode::Exact) else { panic!() };
        assert_eq!(row.undefined_names, names, "{text}");
    }
}

/// #8 (f): et punkt som ikke er definert, er et ukjent navn; en radius som ikke er definert, kan
/// bli en glider (D364).
#[test]
fn a_circle_with_an_undefined_name() {
    for (rows, wanted) in [
        (&["A = (1, 1)", "Sirkel(A, B)"][..], "B"),
        (&["A = (1, 1)", "c = Sirkel(A, B)"], "B"),
        (&["Sirkel((0, 0), r)"], "r"),
    ] {
        let mut session = ten_digits_on(SurfaceKind::Plane);
        let mut last = None;
        for (i, text) in rows.iter().enumerate() {
            let CasResult::Ok { row } = session.cas_eval(i + 1, text, CasMode::Exact) else {
                panic!("{text}")
            };
            last = Some(row);
        }
        let row = last.unwrap();
        assert!(row.error.is_none(), "{rows:?}");
        assert_eq!(row.undefined_names, [wanted], "{rows:?}");
    }
    assert_eq!(run_rows(&["Sirkel(B, 2)"]), "ERR unknownName");
    assert_eq!(run_rows(&["A = (1, 1)", "Linje(A, B)"]), "ERR unknownName");
}

/// En rad eleven beholder uregnet (✓, D337), står som skrevet, også med et kall som ellers ville
/// gitt skrivemåten.
#[test]
fn a_kept_row_stays_as_written() {
    let mut s = ten_digits_on(SurfaceKind::Plane);
    for (row, text) in
        ["A = (0, 0)", "B = (4, 0)", "C = (2, 3)", "T = Mangekant(A, B, C)"].iter().enumerate()
    {
        let _ = s.cas_eval(row + 1, text, CasMode::Exact);
    }
    for (row, text) in [(5, "Omkrets(T)"), (6, "Lengde(1)")] {
        let CasResult::Ok { row } = s.cas_eval(row, text, CasMode::Keep) else { panic!("{text}") };
        assert!(row.error.is_none(), "{text}");
        assert_eq!(row.output.map(|o| o.text).as_deref(), Some(text));
    }
}
