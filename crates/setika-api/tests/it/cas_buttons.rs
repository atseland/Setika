//! CAS-knappene på rader som alt er skrevet med kommandoen: kommandoregisteret avgjør hva som er
//! samme kommando, uansett skrivemåte og språk.

use serde_json::{Value, json};
use setika_api::{Host, rpc};
use setika_expr::commands::{self, CasOp, Op, Owner};

fn row(text: &str, mode: &str) -> Value {
    let mut host = Host::new(None);
    let args = json!({ "row": 1, "text": text, "mode": mode });
    let reply = rpc::call(&mut host, "cas_eval", args).unwrap_or_else(|e| panic!("{text}: {e}"));
    reply["row"].clone()
}

fn answer(text: &str, mode: &str) -> String {
    let row = row(text, mode);
    assert_eq!(row["status"], "ok", "{text} [{mode}]: {row}");
    row["output"]["text"].as_str().unwrap().to_owned()
}

#[test]
fn a_button_on_a_row_that_already_is_the_command_does_not_apply_it_twice() {
    for (mode, op, argument) in [
        ("solve", CasOp::Solve, "x^2 = 4"),
        ("factor", CasOp::Factor, "x^2 - 4"),
        ("expand", CasOp::Expand, "(x + 1)^2"),
        ("derivative", CasOp::Derivative, "x^3"),
        ("integral", CasOp::Integral, "x^2"),
        ("numeric", CasOp::Numeric, "sqrt(2)"),
    ] {
        let alone = answer(argument, mode);
        let spellings: Vec<&str> = commands::get(Op::Cas(op)).unwrap().spellings().collect();
        assert!(commands::of(Owner::Cas).count() > 0 && !spellings.is_empty());
        for name in spellings {
            for written in [name.to_owned(), name.to_lowercase()] {
                let text = format!("{written}({argument})");
                assert_eq!(answer(&text, mode), alone, "{text} [{mode}]");
            }
        }
    }
}

#[test]
fn a_button_still_applies_its_command_to_another_one() {
    assert_eq!(answer("Faktoriser(x^2 - 4)", "derivative"), "2*x");
    assert_eq!(answer("Derivative(x^3)", "integral"), "x^3");
}

/// Tegnekommandoene for differensiallikninger svarer med kurven de tegner, også uten navn og under
/// alle skrivemåter (E40 (1); før svarte de `tool.drawnInGraphics`).
#[test]
fn the_commands_that_only_draw_are_drawn_under_every_spelling() {
    for command in commands::of(Owner::NumericOde) {
        for name in command.spellings() {
            let text = match command.arity.min {
                1 => format!("{name}(y' = y)"),
                _ => format!("{name}(y' = y; 0, 1)"),
            };
            let row = row(&text, "exact");
            assert!(row["error"].is_null(), "{text}: {row}");
            assert_eq!(row["shown"], true, "{text}: {row}");
            assert_eq!(row["output"]["text"], format!("kurve1 = {text}"), "{text}: {row}");
        }
    }
}
