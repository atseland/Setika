//! Bokstaven en figurkommando mangler (#248, #270). En figur kan ikke tegnes med en ukjent bokstav,
//! verken når den står i kallet (`Punkt(q)`, `Tangent(P, f)` uten `f`) eller i definisjonen til et
//! navn i det (`Skjæring(f, 2)` med `f(x) = a*x^2`). Raden sier da hvilken det er. Regelen for hvilke
//! plasser som sjekkes før raden regnes, står i `reading`; her er det som gjelder når figuren eller
//! motoren ikke ga noe svar, og kurven i `Tangent`. En bokstav i et vanlig svar er ingen feil (D403).

use super::reading::{UNKNOWNS, own_variables};
use crate::cas::engine::Definitions;
use setika_expr::commands::{self, CasOp, Op, Owner};
use setika_expr::{Expr, Message, msg};
use setika_geo::Construction;

/// Navnene slik raden ser dem.
pub(super) struct Names<'a> {
    pub(super) known: &'a dyn Fn(&str) -> bool,
    pub(super) definitions: &'a Definitions,
    pub(super) c: &'a Construction,
}

impl Names<'_> {
    /// Bokstaven som mangler i figurkommandoene i `e`.
    pub(super) fn missing(&self, e: &Expr) -> Option<Message> {
        self.in_figure(e, &[]).map(|name| msg!("unknownName", name = name))
    }

    /// Navnet i en figurkommando i `e` når raden som definerer det, feilet (`Areal(m)` når
    /// `m := Mangekant(A, B, x)`): feilen står der, og `Areal(m)` er skrevet riktig (#275).
    pub(super) fn failed(&self, e: &Expr) -> Option<Message> {
        let name = self.in_figure(e, &[])?;
        self.row_failed(&name).then(|| msg!("unknownName", name = name))
    }

    /// Er `name` definert av en rad som ikke ga noe? `f'` finnes når `f` gjør det.
    fn row_failed(&self, name: &str) -> bool {
        let given = |n: &str| self.c.find(n).is_some() || self.definitions.contains_key(n);
        !is_variable(name)
            && (self.known)(name)
            && !given(name)
            && !given(name.trim_end_matches('\''))
    }

    /// Kurven i `Tangent(P, f)` når `f` er et nakent navn ingen har definert (#270): motoren leser
    /// det ellers som funksjonen med verdien `f` og svarer `y = f`. Første argument må være et punkt,
    /// et tall eller et ukjent navn: i `Tangent(x^2, a)` er det kurven, og `a` er x-verdien.
    pub(super) fn tangent_curve(&self, e: &Expr) -> Option<Message> {
        self.curve_in(e, &[]).map(|name| msg!("unknownName", name = name))
    }

    /// Har alle bokstavene i `e` en verdi, også de i definisjonene? `x`, `y` og `z` er variabler.
    pub(super) fn all_known(&self, e: &Expr) -> bool {
        e.free_symbols().iter().all(|n| {
            is_variable(n)
                || n.starts_with(super::references::PLACEHOLDER)
                || (self.known)(n) && self.inherited(n, &mut Vec::new()).is_none()
        })
    }

    fn curve_in(&self, e: &Expr, bound: &[String]) -> Option<String> {
        if let Expr::Call { name, args } = e
            && is_tangent(name)
            && let [at, Expr::Symbol(curve), ..] = args.as_slice()
            && (self.unknown(curve, bound) || !bound.contains(curve) && self.row_failed(curve))
            && !self.is_curve(at)
        {
            return Some(curve.clone());
        }
        let bound = with_own(bound, e);
        e.children().into_iter().find_map(|child| self.curve_in(child, &bound))
    }

    /// Kan `e` være kurven i en tangent? Et navn med en funksjon, en figur eller et uttrykk med
    /// variabelen i bak seg.
    fn is_curve(&self, e: &Expr) -> bool {
        let varies = |e: &Expr| e.free_symbols().iter().any(|n| n == "x" || n == "y" || n == "t");
        // `x` alene er grafen til `y = x`.
        let named = match e {
            Expr::Symbol(name) if !is_variable(name) => Some(name),
            _ => None,
        };
        let Some(name) = named else {
            return !matches!(e, Expr::Tuple(_)) && varies(e);
        };
        match self.definitions.get(name) {
            Some(d) => {
                d.params.is_some()
                    || d.pieces
                        .iter()
                        .any(|p| !matches!(p.value, Expr::Tuple(_)) && varies(&p.value))
            }
            None => {
                use setika_geo::ObjectKind as K;
                let object = self.c.find(name).and_then(|id| self.c.get(id));
                object.is_some_and(|o| !matches!(o.kind, K::Point | K::Number | K::Angle))
            }
        }
    }

    fn in_figure(&self, e: &Expr, bound: &[String]) -> Option<String> {
        if let Expr::Call { name, args } = e
            && builds(name)
            && e.vector_items().is_none()
        {
            // `Kurve((s, s^2), s, 0, 1)`: det andre argumentet er kurvens egen variabel.
            let curve = commands::named(name).any(|r| r.owner() == Owner::Curve);
            let places = args.iter().enumerate().filter(|(i, _)| !(curve && *i == 1));
            let names = places.filter_map(|(_, a)| match a {
                Expr::Symbol(n) if !bound.contains(n) => Some(n),
                _ => None,
            });
            for name in names {
                if self.unknown(name, bound) {
                    return Some(name.clone());
                }
                if let Some(letter) = self.inherited(name, &mut Vec::new()) {
                    return Some(letter);
                }
            }
        }
        let bound = with_own(bound, e);
        e.children().into_iter().find_map(|child| self.in_figure(child, &bound))
    }

    fn unknown(&self, name: &String, bound: &[String]) -> bool {
        !is_variable(name)
            && name != "t"
            && !name.starts_with(super::references::PLACEHOLDER)
            && !bound.contains(name)
            && !(self.known)(name)
    }

    /// Bokstaven uten verdi i definisjonen til `name`, eller i navnene den bygger på. Et objekt i
    /// figuren har alt en verdi. `t` er en bokstav som de andre når den ikke er parameteren:
    /// `f = t^2 - 1` er ingen graf. Feilet raden som definerer `name`, er det navnet selv som mangler
    /// (`Areal(m)` når `m := Mangekant(…, q)` ikke ga noe, #257).
    fn inherited(&self, name: &str, seen: &mut Vec<String>) -> Option<String> {
        if self.c.find(name).is_some() || seen.iter().any(|s| s == name) {
            return None;
        }
        seen.push(name.to_owned());
        let Some(definition) = self.definitions.get(name) else {
            let row = !is_variable(name) && !name.starts_with(super::references::PLACEHOLDER);
            return (row && (self.known)(name)).then(|| name.to_owned());
        };
        if definition.sequence.is_some() {
            return None;
        }
        let params = definition.params.as_deref().unwrap_or_default();
        let letters = definition.pieces.iter().flat_map(|p| p.value.free_symbols());
        letters.filter(|n| !is_variable(n) && !params.contains(n)).find_map(|n| {
            match (self.known)(&n) {
                true => self.inherited(&n, seen),
                false => Some(n),
            }
        })
    }
}

fn is_variable(name: &str) -> bool {
    UNKNOWNS.contains(&name)
}

fn is_tangent(name: &str) -> bool {
    commands::named(name).any(|r| r.op == Op::Cas(CasOp::Tangent))
}

/// Lager eller måler kommandoen en figur? `Tangent` er motorens, men linjen tegnes.
fn builds(name: &str) -> bool {
    use Owner::{Construction, Curve, Measure, Space, Vector};
    is_tangent(name)
        || commands::named(name)
            .any(|r| matches!(r.owner(), Construction | Curve | Measure | Space | Vector))
}

/// `bound` med navnene kallet eller definisjonen `e` gir verdi selv.
fn with_own(bound: &[String], e: &Expr) -> Vec<String> {
    let mut bound = bound.to_vec();
    if let Expr::Assign { params: Some(params), .. } = e {
        bound.extend(params.iter().cloned());
    }
    bound.extend(own_variables(e));
    bound
}
