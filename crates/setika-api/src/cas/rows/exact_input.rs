//! Tallet eleven gir en figurkommando (`Roter(P, Q, α)`, `Skaler(P, Q, s)`), med navnene satt inn
//! slik motoren regner eksakt med dem. Figuren gir et mål (`α := Vinkel(A, B, C)`, `Avstand(A, B)`)
//! som flyttall, og flyttallet ville stått i svaret som en brøk (`cos(463647609001/500000000000)`).
//! Eier regelen om at et mål bare er med når det er eksakt.

use super::figure_answer::{angle_in_unit, exactly, measured_angle, name_value};
use super::measure::{
    exact_measure, found_numerically, in_written_form, space_form, vector_between,
};
use crate::cas::engine::SymbolicCas;
use setika_expr::commands::{self, MeasureOp, Op};
use setika_expr::{EmptyEnv, Expr, eval_f64};
use setika_geo::symbolic::{self, Binding, Lookup};
use setika_geo::{Construction, GeoObject, ObjectKind, angles};
use std::borrow::Cow;
use std::cell::Cell;

/// `e`, slik det står i definisjonen til en figur, i motorens form: i gradmodus er `sin(60)` i et
/// punkt `sin(60°)`. Alt som leses fra en definisjon, går gjennom denne én gang, så de eksakte
/// formene her og i modulene ved siden av alltid er i motorens form (radianer). De skrives tilbake
/// i grader når de vises ([`as_read`]).
pub(crate) fn defined(c: &Construction, e: &Expr) -> Expr {
    if c.degrees() { angles::figure_form(e) } else { e.clone() }
}

/// `e` i motorens form, skrevet slik figuren og eleven leser det (i grader i gradmodus), uten å
/// forenkle.
pub(crate) fn as_read<'e>(c: &Construction, e: &'e Expr) -> Cow<'e, Expr> {
    match c.degrees() {
        true => Cow::Owned(angles::written_degree_form(e)),
        false => Cow::Borrowed(e),
    }
}

/// Tallet figuren får for `e` i motorens form.
pub(super) fn in_figure(c: &Construction, e: &Expr) -> Option<f64> {
    c.eval(&as_read(c, e)).ok()
}

/// Argumentene til kommandoen `object` er laget med, i motorens form ([`defined`]).
pub(super) fn defined_args(c: &Construction, object: &GeoObject) -> Option<Vec<Expr>> {
    match object.definition.expr()? {
        Expr::List(args) => Some(args.iter().map(|a| defined(c, a)).collect()),
        _ => None,
    }
}

/// `e` i motorens form med navnene satt inn. `None` når et av dem står for et mål uten eksakt verdi, eller når en
/// ukjent er igjen: da er svaret tallene i figuren, med ≈.
pub(crate) fn exact_input(c: &Construction, e: &Expr) -> Option<Expr> {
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
            kind if kind.has_size() => true,
            // Et punkt eller en vektor kan også bare være funnet i figuren (`Roter(u, A, 90°)`).
            ObjectKind::Point | ObjectKind::Vector | ObjectKind::Point3 | ObjectKind::Vector3 => {
                true
            }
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
        if let Some(coordinate) = self.coordinate(name, args) {
            return Some(coordinate);
        }
        let form = exact_measure(name, args, self.c)?;
        let value = in_written_form(&form, exactly(&form, &SymbolicCas::default())?)?;
        let angle = commands::named(name).any(|r| r.op == Op::Measure(MeasureOp::Angle));
        Some(if angle { angle_in_unit(self.c, value) } else { value })
    }

    /// `x(P)`, `y(P)` eller `z(P)` av et punkt eller en vektor med eksakt form.
    fn coordinate(&self, name: &str, args: &[Expr]) -> Option<Expr> {
        let index = ["x", "y", "z"].iter().position(|n| *n == name)?;
        let [arg] = args else { return None };
        let named = match arg {
            Expr::Symbol(name) => self.c.find(name).and_then(|id| self.c.get(id)),
            _ => None,
        };
        let written = match named {
            Some(o) if matches!(o.kind, ObjectKind::Point | ObjectKind::Vector) => {
                match name_value(self.c, o)? {
                    (value, false) => value,
                    _ => return None,
                }
            }
            _ => vector_between(space_form(self.c, arg, 8)?),
        };
        let item = match &written {
            Expr::Tuple(items) => items.get(index),
            other => other.vector_items()?.get(index),
        }?;
        exact_input(self.c, item)
    }
}

/// Er det eksakte tallet det figuren har målt, med plass til avrundingen i flyttallene?
fn same_number(exact: &Expr, in_figure: &Expr) -> bool {
    let number = |e: &Expr| eval_f64(e, &EmptyEnv).ok();
    let (Some(a), Some(b)) = (number(exact), number(in_figure)) else { return false };
    (a - b).abs() <= 1e-9 * (1.0 + b.abs())
}
