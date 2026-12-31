//! Om et punkt ligger på en kurve. Raden og figuren spør begge her, så `Tangent` ikke tar punktet som
//! et punkt på kurven det ene stedet og som et punkt utenfor det andre (#280).

use crate::{command, decide, on_graph};
use setika_expr::Expr;

/// Den relative avstanden et punkt med avrundede koordinater kan ha til kurven det er ment å ligge på.
/// Geometrien bruker den samme for et punkt på et objekt.
pub const ROUNDED: f64 = 1e-8;

/// Et punkt sett fra en kurve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    On,
    /// Punktet er skrevet med desimaltall og ligger så nær at det er ment å ligge på kurven. Et svar
    /// som bygger på det, er tilnærmet.
    Rounded,
    Beside,
}

/// Plassen til et punkt der likningen `F = 0` til kurven har verdien `off`. Tallene avgjør når de er
/// eksakte: `1/10^10` er ikke null. `decimals` sier at noe av punktet er et desimaltall, og `near` at
/// det er innenfor [`ROUNDED`]; det siste avgjør også når `off` ikke kan avgjøres eksakt.
pub fn position(off: &Expr, decimals: bool, near: bool) -> Position {
    match decide(&Expr::equation(off.clone(), Expr::int(0))) {
        Some(true) => Position::On,
        Some(false) if decimals && near => Position::Rounded,
        None if near => Position::On,
        _ => Position::Beside,
    }
}

/// Ligger det eksakte punktet `exact` ved siden av kurven, selv om tallene i figuren, `rounded`, er så
/// nær at de leses som et punkt på den?
pub fn beside_when_exact(curve: &Expr, rounded: &Expr, exact: &Expr) -> bool {
    let outside = crate::approximation();
    let on = |at: &Expr| match (command::implicit_curve(curve), at) {
        (Some(f), Expr::Tuple(p)) => {
            let [x, y] = p.as_slice() else { return None };
            command::implicit_position(&f, x, y).ok().map(|p| p != Position::Beside)
        }
        (None, Expr::Tuple(p)) => {
            let [x, y] = p.as_slice() else { return None };
            let (body, var) = command::curve_body(curve)?;
            on_graph(&body, &var, x, y).ok()
        }
        _ => None,
    };
    let beside = on(rounded) == Some(true) && on(exact) == Some(false);
    crate::set_approximation(outside);
    beside
}
