//! Tallet eleven gir en figurkommando (`Roter(P, Q, α)`, `Skaler(P, Q, s)`), med navnene satt inn
//! slik motoren regner eksakt med dem. Figuren gir et mål (`α := Vinkel(A, B, C)`, `Avstand(A, B)`)
//! som flyttall, og flyttallet ville stått i svaret som en brøk (`cos(463647609001/500000000000)`).
//! Eier regelen om at et mål bare er med når det er eksakt.

use super::figure_answer::{angle_in_unit, exactly, measured_angle, name_value};
use super::measure::{exact_measure, found_numerically, in_written_form};
use crate::cas::engine::SymbolicCas;
use setika_expr::commands::{self, MeasureOp, Op};
use setika_expr::{EmptyEnv, Expr, eval_f64};
use setika_geo::symbolic::{self, Binding, Lookup};
use setika_geo::{Construction, ObjectKind};
use std::cell::Cell;

/// `e` med navnene satt inn. `None` når et av dem står for et mål uten eksakt verdi, eller når en
/// ukjent er igjen: da er svaret tallene i figuren, med ≈.
pub(super) fn exact_input(c: &Construction, e: &Expr) -> Option<Expr> {
    let lookup = Exact { c, figure: symbolic::lookup(c), measured: Cell::new(false) };
    let e = symbolic::expand(e, &lookup).ok()?;
    (!lookup.measured.get() && e.free_symbols().is_empty()).then_some(e)
}

/// Definisjonene i figuren, med målene eksakt. `measured` blir sann når et mål bare er et flyttall.
struct Exact<'c, L> {
    c: &'c Construction,
    figure: L,
    measured: Cell<bool>,
}

impl<L: Lookup> Lookup for Exact<'_, L> {
    fn binding(&self, name: &str) -> Option<Binding> {
        let binding = self.figure.binding(name)?;
        let measured = self.c.find(name).and_then(|id| self.c.get(id)).filter(|o| match o.kind {
            ObjectKind::Segment | ObjectKind::Segment3 | ObjectKind::Arc => true,
            ObjectKind::Angle if measured_angle(o) => true,
            ObjectKind::Number | ObjectKind::Angle => o.effective_expr().is_none(),
            _ => false,
        });
        let Some(object) = measured else { return Some(binding) };
        match name_value(self.c, object) {
            Some((exact, false)) => Some(Binding::Value(exact)),
            _ => {
                self.measured.set(true);
                Some(binding)
            }
        }
    }

    fn hook(&self, name: &str, args: &[Expr]) -> Option<Expr> {
        let in_figure = self.figure.hook(name, args)?;
        let exact = self.exact_hook(name, args).filter(|e| same_number(e, &in_figure));
        self.measured.set(self.measured.get() || exact.is_none());
        Some(exact.unwrap_or(in_figure))
    }

    fn defines(&self, name: &str) -> bool {
        self.figure.defines(name)
    }

    fn is_list(&self, name: &str) -> bool {
        self.figure.is_list(name)
    }

    fn is_matrix(&self, name: &str) -> bool {
        self.figure.is_matrix(name)
    }

    fn definition(&self, name: &str) -> Option<Expr> {
        self.figure.definition(name)
    }
}

impl<L> Exact<'_, L> {
    /// Målet `name(args)` regnet av motoren fra de eksakte formene, i vinkelmålet appen står i.
    fn exact_hook(&self, name: &str, args: &[Expr]) -> Option<Expr> {
        let searched = |a: &Expr| {
            a.free_symbols()
                .iter()
                .filter_map(|n| self.c.find(n))
                .any(|id| found_numerically(self.c, id))
        };
        if args.iter().any(searched) {
            return None;
        }
        let form = exact_measure(name, args, self.c)?;
        let value = in_written_form(&form, exactly(&form, &SymbolicCas::default())?)?;
        let angle = commands::named(name).any(|r| r.op == Op::Measure(MeasureOp::Angle));
        Some(if angle { angle_in_unit(self.c, value) } else { value })
    }
}

/// Er det eksakte tallet det figuren har målt, med plass til avrundingen i flyttallene?
fn same_number(exact: &Expr, in_figure: &Expr) -> bool {
    let number = |e: &Expr| eval_f64(e, &EmptyEnv).ok();
    let (Some(a), Some(b)) = (number(exact), number(in_figure)) else { return false };
    (a - b).abs() <= 1e-9 * (1.0 + b.abs())
}
