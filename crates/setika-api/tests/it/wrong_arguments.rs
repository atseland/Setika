//! #99 og #48: et kall til en kommando i registeret med riktig antall, men feil slags argumenter,
//! står aldri uregnet som et svar med `=`. Raden gir en feil med skrivemåten (D52), «Ukjent navn»
//! (D360) eller et glidertilbud (D364).

use crate::common::{run_rows, ten_digits_on};
use setika_api::{CasMode, CasResult, SurfaceKind};
use setika_expr::commands::{COMMANDS, Owner};

/// Går gjennom hele registeret med tall og punkter som argumenter, i planet og i rommet. En rad
/// uten feil, uten objekt og uten navn som kan bli glidere, der svaret er kallet selv, er et ekko.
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
                    let echoed = row
                        .output
                        .as_ref()
                        .is_some_and(|o| o.text.contains(&format!("{}(", command.name())));
                    if echoed
                        && !row.figure
                        && row.object.is_none()
                        && row.undefined_names.is_empty()
                    {
                        echoes.push(format!("{kind:?}: {input} → {}", row.output.unwrap().text));
                    }
                }
            }
        }
    }
    assert!(echoes.is_empty(), "ekko:\n{}", echoes.join("\n"));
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
