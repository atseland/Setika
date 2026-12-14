//! Funksjonsuttrykket og funksjonshodet i `f(x) = …`, `y = …` eller et rent uttrykk.

use skolecas_expr::msg;
use skolecas_expr::{Expr, Piece, is_builtin_function};

use crate::convert;
use crate::error::{self, Result, unsupported};
use crate::node::Node;

/// Funksjonsuttrykket i `f(x) = …`, `y = …` eller et rent uttrykk.
pub(crate) fn body(expr: &Expr) -> Result<&Expr> {
    match expr {
        Expr::Assign { name, pieces, .. } => match Piece::only(name, pieces) {
            Ok(piece) => Ok(&piece.value),
            Err(message) => unsupported(message),
        },
        Expr::Equation { lhs, rhs } if matches!(&**lhs, Expr::Symbol(s) if s == "y") => Ok(rhs),
        Expr::Equation { lhs, rhs } if function_head(lhs).is_some() => Ok(rhs),
        Expr::Equation { .. } | Expr::Relation { .. } | Expr::List(_) => {
            error::invalid(msg!("cas.expectedFunction"))
        }
        other => Ok(other),
    }
}

/// Parameteren i et funksjonshode `f(x)`. Inne i en kommando leses `f(x) = …` som en likning.
pub(crate) fn function_head(expr: &Expr) -> Option<&str> {
    match expr {
        Expr::Call { name, args } if !is_builtin_function(name) => match args.as_slice() {
            [Expr::Symbol(p)] => Some(p),
            _ => None,
        },
        _ => None,
    }
}

/// Komponentene når uttrykket (eller funksjonsdefinisjonen) er en vektor.
pub(crate) fn vector_parts(expr: &Expr) -> Option<&[Expr]> {
    match body(expr).ok()? {
        Expr::Tuple(v) => Some(v),
        _ => None,
    }
}

pub(crate) fn function_node(expr: &Expr) -> Result<Node> {
    convert::from_expr(body(expr)?)
}
