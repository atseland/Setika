//! LaTeX-inngangen til CAS-feltet (MathLive): `latex_to_input` gjør feltets LaTeX om til tekst i
//! dagens syntaks, og `input_to_latex` gjør tekst (et utkast, noe som limes inn) om til LaTeX
//! feltet kan redigere. Kjernen står i `skolecas_expr::latex_input`. Begge bare leser: teksten
//! lagres og regnes ut som før med `cas_eval`.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use skolecas_expr::{Message, msg};

use crate::Session;
use crate::wire::{arguments, reply};

/// Svaret fra `latex_to_input`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LatexInputDto {
    /// Teksten i dagens syntaks, slik den lagres og sendes til `cas_eval`.
    pub text: String,
}

/// Svaret fra `input_to_latex`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InputLatexDto {
    /// LaTeX matte-feltet kan redigere, eller `None` når teksten ikke kan leses eller ikke gir
    /// det samme tilbake. Grensesnittet setter da teksten inn som den er.
    pub latex: Option<String>,
}

#[derive(Deserialize)]
struct Latex {
    latex: String,
}

#[derive(Deserialize)]
struct Text {
    text: String,
}

pub(crate) fn handles(command: &str) -> bool {
    matches!(command, "latex_to_input" | "input_to_latex")
}

pub(crate) fn rpc(session: &Session, command: &str, args: Value) -> Result<Value, Message> {
    match command {
        "latex_to_input" => {
            let Latex { latex } = arguments(args)?;
            let text = skolecas_expr::latex_to_input(&latex).map_err(|e| e.message)?;
            reply(LatexInputDto { text })
        }
        "input_to_latex" => {
            let Text { text } = arguments(args)?;
            reply(InputLatexDto { latex: session.edit_latex(&text) })
        }
        other => Err(msg!("rpc.unknownCommand", name = other)),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn latex_becomes_text_or_a_coded_error() {
        let s = Session::new();
        let reply = rpc(&s, "latex_to_input", json!({ "latex": r"\frac{1}{2}x^{2}" })).unwrap();
        assert_eq!(reply, json!({ "text": "(1/2)x^2" }));
        let error = rpc(&s, "latex_to_input", json!({ "latex": r"x^{x)}" })).unwrap_err();
        assert_eq!(error.code.to_string(), "latex.unbalanced");
        let error = rpc(&s, "latex_to_input", json!({ "latex": r"\int x" })).unwrap_err();
        assert_eq!(error.code.to_string(), "latex.unknownCommand");
    }

    #[test]
    fn text_becomes_editable_latex_with_the_names_in_the_document() {
        let mut s = Session::new();
        let latex = |s: &Session, text: &str| {
            rpc(s, "input_to_latex", json!({ "text": text })).unwrap()["latex"].clone()
        };
        assert_eq!(latex(&s, "a := 1/2"), json!(r"a:=\frac{1}{2}"));
        assert_eq!(latex(&s, "x^(2"), Value::Null);
        s.cas_eval(1, "lengde := 3", crate::CasMode::Exact);
        assert_eq!(latex(&s, "2lengde"), json!("2lengde"));
    }
}
