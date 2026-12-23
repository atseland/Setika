//! #81: et kall til en kommando i registeret med et antall argumenter ingen form av kommandoen
//! har, står aldri uregnet som et svar med `=`. Feilene figuren, sannsynligheten og listene gir
//! selv, står som før.

use crate::common::run_rows;

#[test]
fn a_command_with_the_wrong_number_of_arguments_is_an_error() {
    for (rows, expected) in [
        (&["Lengde(1, 2)"][..], "ERR arity"),
        (&["Punkt(1, 2)"], "ERR arity"),
        (&["Lengde(Punkt(1, 2), Punkt(4, 6))"], "ERR arity"),
        (&["Radius(1, 2)"], "ERR arity"),
        (&["Enhetsvektor(1, 2)"], "ERR arity"),
        (&["ZoomInn(1, 2)"], "ERR arity"),
        (&["a := 2", "Volum(a, 3)"], "ERR arity"),
        (&["1 + Omkrets(1, 2)"], "ERR arity"),
        // Andre feil står som før.
        (&["Midtpunkt(1)"], "ERR geo.arguments"),
        (&["Binomisk(1)"], "ERR prob.commandArity"),
        (&["Sorter(3, 1, 2)"], "ERR list.required"),
        // Riktig antall virker, og et navn brukeren har definert selv, er ikke kommandoen.
        (&["Lengde([3, 4])"], "5"),
        (&["Avstand((1, 2), (4, 6))"], "5"),
    ] {
        assert_eq!(run_rows(rows), expected, "{rows:?}");
    }
}
