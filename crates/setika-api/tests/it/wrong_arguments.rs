//! #99 og #48: et kall til en kommando i registeret med riktig antall, men feil slags argumenter,
//! står aldri uregnet som et svar med `=`. Raden gir en feil med skrivemåten (D52), «Ukjent navn»
//! (D360) eller et glidertilbud (D364).

use crate::common::{code, put, run_rows, ten_digits_on};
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
        (&["u = Vektor((1, 2))", "Lengde(u)"], "sqrt(5)"),
        (&["Lengde([3, 4])"], "5"),
        (&["c = Sirkel((0, 0), 2)", "Radius(c)"], "2"),
        (&["A = (1, 2)", "x(A)"], "1"),
    ] {
        assert_eq!(run_rows(rows), expected, "{rows:?}");
    }
}

/// #257: raden som skulle laget figuren, feilet. Navnet er da ukjent i radene under, også når målet
/// har et eget navn, og ikke et ekko av kallet.
#[test]
fn a_figure_from_a_row_that_failed_is_an_unknown_name() {
    for failed in ["m := Mangekant((0, 0), (4, 0))", "m := Sirkel(5, 5)"] {
        for uses in ["Areal(m)", "A := Areal(m)", "A = Areal(m)", "2 Areal(m)", "Midtpunkt(m)"] {
            assert_eq!(run_rows(&[failed, uses]), "ERR unknownName", "{failed}, så {uses}");
        }
    }
    // Rettes raden, regner målet.
    let mut s = ten_digits_on(SurfaceKind::Plane);
    for (row, text) in [(1, "m := Sirkel(5, 5)"), (2, "Areal(m)"), (1, "m := Sirkel((0, 0), 2)")] {
        assert!(matches!(s.cas_eval(row, text, CasMode::Exact), CasResult::Ok { .. }), "{text}");
    }
    assert_eq!(s.cas_rows()[1].output.as_ref().map(|o| o.text.as_str()), Some("4*π"));
}

/// #257: `x`, `y` og `z` er verken et punkt eller et tall, og kan ikke bli glidere.
#[test]
fn a_coordinate_is_not_a_place_in_a_figure() {
    use SurfaceKind::{Plane, Space};
    for (kind, inputs) in [
        (
            Plane,
            ["Sirkel(x, 2)", "c := Sirkel((0, 0), y)", "Linje(x, (0, 1))", "Sirkel((0, 0), z)"],
        ),
        (Space, ["Kule(x, 2)", "K := Kule(x, 2)", "K = Kule((0, 0, 0), z)", "Linje(y, (0, 0, 1))"]),
    ] {
        for input in inputs {
            let mut s = ten_digits_on(kind);
            let row = put(&mut s, input);
            assert!(code(&row).is_some_and(|c| c.starts_with("cas.usage")), "{input}");
            assert_eq!(row.object, None, "{input}");
        }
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

/// Et objekt som ikke er definert, er et ukjent navn i alle figurene, også i rommet og når figuren
/// står inne i et mål eller et uttrykk. En plass der et tall kan stå, tilbyr fortsatt en glider
/// (D364), og navnene et kall gir verdi selv, er ikke ukjente.
#[test]
fn an_undefined_point_is_an_unknown_name_in_every_figure() {
    use SurfaceKind::{Plane, Space};
    let last = |kind: SurfaceKind, input: &str| {
        let rows: &[&str] = match kind {
            Plane => &["A := (0, 0)", "C := (4, 0)", "D := (0, 3)"],
            Space => &["A := (0, 0, 0)", "C := (4, 0, 0)", "D := (0, 3, 0)"],
        };
        let mut session = ten_digits_on(kind);
        for (i, text) in rows.iter().enumerate() {
            session.cas_eval(i + 1, text, CasMode::Exact);
        }
        let CasResult::Ok { row } = session.cas_eval(4, input, CasMode::Exact) else {
            panic!("{input}")
        };
        serde_json::to_value(&row).unwrap()
    };
    for (kind, input) in [
        (Plane, "Mangekant(A, B, C)"),
        (Plane, "Areal(Mangekant(A, B, C))"),
        (Plane, "2*Areal(Mangekant(A, C, B)) + 1"),
        (Plane, "s := Lengde(Linjestykke(A, B))"),
        (Plane, "Avstand(A, Linje(B, C))"),
        (Plane, "Skjæring(Linje(A, B), Linje(C, D))"),
        (Plane, "g(x) := x*Areal(Mangekant(A, B, C))"),
        (Space, "Plan(A, B, (1, 1, 1))"),
        (Space, "p := Plan(B, A, C)"),
        (Space, "Pyramide(A, B, C, D)"),
        (Space, "P := Prisme(A, B, C, 2)"),
        (Space, "Prisme(Mangekant(A, B, C), 2)"),
        (Space, "Kule(B, 2)"),
        (Space, "K := Kule(B, r)"),
        (Space, "Sylinder(A, B, 2)"),
        (Space, "Kjegle(B, A, 2)"),
        (Space, "Kube(A, B, C)"),
        (Space, "Avstand(A, Plan(B, C, D))"),
        (Space, "Volum(Pyramide(A, B, C, D))"),
        (Space, "Skjæring(Plan(A, B, C), Linje(A, C))"),
    ] {
        let row = last(kind, input);
        assert_eq!(row["error"]["code"], "unknownName", "{input}: {row}");
        assert_eq!(row["error"]["params"]["name"], "B", "{input}: {row}");
    }
    for (kind, input, name) in [
        (Space, "Kule(A, r)", "r"),
        (Space, "Pyramide(A, C, D, h)", "h"),
        (Space, "Kube(A, a)", "a"),
        (Plane, "Sirkel(A, r)", "r"),
    ] {
        let row = last(kind, input);
        assert!(row["error"].is_null(), "{input}: {row}");
        assert_eq!(row["undefinedNames"], serde_json::json!([name]), "{input}: {row}");
    }
    for (kind, input) in [
        (Plane, "Følge(Avstand(D, Linje(A, (k, 1))), k, 1, 3)"),
        (Plane, "Følge(Areal(RegulærMangekant(A, C, k)), k, 3, 5)"),
        (Plane, "h(P) := Avstand(P, Linje(A, C))"),
        (Plane, "Løs(Areal(Mangekant(A, C, (0, h))) = 6; h)"),
        (Space, "h(P) := Avstand(P, Plan(A, C, D))"),
        (Space, "Avstand((0, 0, 1), Plan(A, C, D))"),
    ] {
        let row = last(kind, input);
        assert_ne!(row["error"]["code"], "unknownName", "{input}: {row}");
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
