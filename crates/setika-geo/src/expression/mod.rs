//! Uttrykk som viser til objekter: validering, avhengigheter og evaluering.
//!
//! All utregning går gjennom [`setika_expr::eval_f64`]; her ligger bare oppslagene. Måle­funksjonene
//! (`x(A)`, `Distance(A, B)` …) er [`Env::call_expr`]-kroker, så de virker overalt der et uttrykk
//! regnes ut med [`GeoEnv`].

use setika_expr::commands::{self, Op, Owner, TextOp};

/// Koordinatnavnene; de er bundet i likninger og ulikheter og blir aldri glidere.
pub(crate) const COORDINATES: [&str; 3] = ["x", "y", "z"];

/// Er navnet kommandoen for parameterkurver?
pub(crate) fn is_curve(name: &str) -> bool {
    commands::find(Owner::Curve, name).is_some()
}

/// Kommandoen for tekst i grafikkfeltet med dette navnet.
fn text_command(name: &str) -> Option<TextOp> {
    match commands::find(Owner::Text, name)?.op {
        Op::Text(op) => Some(op),
        _ => None,
    }
}

mod check;
mod directed;
mod env;
mod hooks;
mod parts;

pub(crate) use check::{
    Checked, called_names, check, check_numeric, free_names, invalid, rename_references, walk,
};
pub use directed::{Direction, Related, direction_of, related};
pub(crate) use directed::{measured, parallel_by_construction};
pub(crate) use env::GeoEnv;
pub use env::LimitReached;
pub(crate) use hooks::{Hook, is_angle_of_pieces, is_hook, lines_arc};
pub(crate) use parts::{
    PlaneCurve, curve_parts, domain_range, explicit_graph, free_ends, is_linear_equation,
    is_region, mentions_coordinate, open_ends, plane_curve, text_parts,
};

#[cfg(test)]
mod tests;
