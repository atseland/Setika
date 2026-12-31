//! `$n` når raden er en figur: hvor i en rad den står for figuren selv, og hvor den står for tallet
//! eller likningen (#275), og at navnet på figuren aldri blir et navn raden selv binder (`f(a) :=
//! $1*a` når linjestykket på rad 1 heter a, #276). Svaret (`calculate`) og grafen (`source`) bruker
//! den samme regelen.

use super::carried::substituted;
use super::references::{placeholder, rewrite};
use super::source::is_substitute;
use setika_expr::commands::{self, CasOp, ListOp, Op, Owner};
use setika_expr::{Expr, Piece};
use std::collections::BTreeSet;

/// `asked` med `value` brukt på hver `$n` som står der raden regner med verdien av den, og `figure`
/// på hver `$n` som er figuren selv: argumentet til en kommando som tar figurer (`Midtpunkt($1)`),
/// og en rad som bare gir figuren et navn (`m := $4`).
pub(super) fn at_places(
    asked: &Expr,
    value: &dyn Fn(&str) -> Option<Expr>,
    figure: &dyn Fn(&str) -> Option<Expr>,
) -> Expr {
    if asked.assigned_value().is_some_and(is_reference) {
        return asked.clone();
    }
    rewrite(asked, &|e| match e {
        Expr::Symbol(name) if is_reference(e) => value(name),
        Expr::Call { name, args } if takes_figures(name) => Some(Expr::Call {
            name: name.clone(),
            args: args.iter().map(|a| within(a, value, figure)).collect(),
        }),
        _ => None,
    })
}

/// Et argument til en kommando som tar figurer: `$1` og `{$1, $2}` er figurene, `$1*2` et tall.
fn within(
    arg: &Expr,
    value: &dyn Fn(&str) -> Option<Expr>,
    figure: &dyn Fn(&str) -> Option<Expr>,
) -> Expr {
    match arg {
        Expr::Symbol(name) if is_reference(arg) => figure(name).unwrap_or_else(|| arg.clone()),
        Expr::List(_) => arg.map_children(|e| within(e, value, figure)),
        // Valgene etter semikolonet er samlet i ett argument.
        Expr::Call { name, .. } if name == ";" => arg.map_children(|e| within(e, value, figure)),
        _ => at_places(arg, value, figure),
    }
}

fn is_reference(e: &Expr) -> bool {
    matches!(e, Expr::Symbol(name) if placeholder(name).is_some())
}

/// Tar kommandoen `name` figurer (`Areal`, `Skjæring`, `Speil`)? En rekke, en liste med tall og en
/// kurve (`Sum($1*k; k, 1, 3)`, `Kurve($1*t, t, t, 0, 1)`) regner med verdien.
fn takes_figures(name: &str) -> bool {
    commands::named(name).any(|r| match r.op {
        Op::Cas(op) => op == CasOp::Tangent,
        _ => matches!(
            r.owner(),
            Owner::Construction
                | Owner::Space
                | Owner::Surface
                | Owner::Text
                | Owner::Measure
                | Owner::Vector
                | Owner::Path
                | Owner::Action
        ),
    })
}

/// `asked` der navnet `figure(n)` på figuren settes inn for `$n`. Binder raden selv navnet, som
/// parameter eller løpende variabel, får det raden binder et annet navn: `f(a) := $1*a` er
/// `f(x) := a*x`. `taken` er navnene som er i bruk.
pub(super) fn with_names(
    asked: &Expr,
    figure: &dyn Fn(&str) -> Option<String>,
    taken: &dyn Fn(&str) -> bool,
) -> Expr {
    if asked.assigned_value().is_some_and(is_reference) {
        return asked.clone();
    }
    let mut used = BTreeSet::new();
    symbols(asked, &mut used);
    let names: BTreeSet<String> = used.iter().filter_map(|n| figure(n)).collect();
    let mut out = asked.clone();
    for name in &names {
        out = apart(&out, name, &|n| used.contains(n) || names.contains(n) || taken(n));
        // Navnene som er valgt, er også i bruk: `a` og `b` i to nestede summer må ikke begge bli
        // `n` (#279).
        symbols(&out, &mut used);
    }
    rewrite(&out, &|e| match e {
        Expr::Symbol(n) => figure(n).map(Expr::symbol),
        _ => None,
    })
}

/// Alle navnene i uttrykket, også parametrene og funksjonene det kaller.
fn symbols(e: &Expr, out: &mut BTreeSet<String>) {
    match e {
        Expr::Symbol(name) => {
            out.insert(name.clone());
        }
        Expr::Call { name, .. } => {
            out.insert(name.clone());
        }
        Expr::Assign { params: Some(params), .. } => out.extend(params.iter().cloned()),
        _ => {}
    }
    e.children().into_iter().for_each(|child| symbols(child, out));
}

/// `e` der det som bindes med navnet `name`, heter noe annet.
fn apart(e: &Expr, name: &str, taken: &dyn Fn(&str) -> bool) -> Expr {
    let to = |first: &[&str]| {
        let numbered = (1..).map(|n| format!("{name}_{n}"));
        let mut names = first.iter().map(|n| (*n).to_owned()).chain(numbered);
        names.find(|n| !taken(n)).unwrap_or_else(|| name.to_owned())
    };
    match e {
        Expr::Assign { name: own, params: Some(params), pieces }
            if params.iter().any(|p| p == name) =>
        {
            // En kurve har t som parameter, en graf x.
            let curve = pieces.iter().any(|p| p.value.coordinates().is_some());
            let new = to(if curve { &["t", "s", "u"] } else { &["x", "t", "u"] });
            let put = |e: &Expr| renamed(e, name, &new);
            let params = params.iter().map(|p| if p == name { new.clone() } else { p.clone() });
            Expr::Assign {
                name: own.clone(),
                params: Some(params.collect()),
                pieces: pieces
                    .iter()
                    .map(|p| Piece::new(put(&p.value), p.condition.as_ref().map(put)))
                    .collect(),
            }
        }
        // `Bytt(a*x; a = 2)` binder a i uttrykket og til venstre i likningen.
        Expr::Call { name: command, args }
            if is_substitute(command) && substituted(args).contains(name) =>
        {
            let new = to(&["n", "k", "m", "t"]);
            let put = |at: usize, arg: &Expr| match at {
                0 => renamed(arg, name, &new),
                _ => given(arg, name, &new, taken),
            };
            Expr::call(command, map_places(args, &put))
        }
        Expr::Call { name: command, args } => match bound_at(command, args, name) {
            Some(own) => {
                let new = to(&["n", "k", "m", "t"]);
                // Grensene etter variabelen står utenfor det kommandoen binder, men kan binde navnet
                // selv.
                let put = |at: usize, arg: &Expr| match at <= own {
                    true => renamed(arg, name, &new),
                    false => apart(arg, name, taken),
                };
                Expr::call(command, map_places(args, &put))
            }
            None => e.map_children(|c| apart(c, name, taken)),
        },
        _ => e.map_children(|c| apart(c, name, taken)),
    }
}

/// Det `Bytt` setter inn (`a = 2` eller en liste med slike), der `name` til venstre heter `new`.
fn given(e: &Expr, name: &str, new: &str, taken: &dyn Fn(&str) -> bool) -> Expr {
    match e {
        Expr::List(_) => e.map_children(|item| given(item, name, new, taken)),
        Expr::Equation { lhs, rhs } => Expr::Equation {
            lhs: renamed(lhs, name, new).into(),
            rhs: apart(rhs, name, taken).into(),
        },
        _ => apart(e, name, taken),
    }
}

fn bound_at(command: &str, args: &[Expr], name: &str) -> Option<usize> {
    own_names(command, args).into_iter().find(|(_, own)| *own == name).map(|(at, _)| at)
}

/// Navnene kallet binder selv (`a` i `Sum(a; a, 1, 3)`), hvert med plassen det står på.
pub(super) fn own_names<'e>(command: &str, args: &'e [Expr]) -> Vec<(usize, &'e str)> {
    let places: Vec<&Expr> = args
        .iter()
        .flat_map(|a| match a {
            Expr::Call { name, args } if name == ";" => args.as_slice(),
            other => std::slice::from_ref(other),
        })
        .collect();
    let binds = |at: usize| {
        commands::named(command).any(|r| match r.op {
            // Parameteren står foran de to grensene, i planet og i rommet.
            Op::Curve => at + 3 == places.len(),
            Op::Cas(CasOp::Substitute) => at == 1,
            Op::List(ListOp::Zip) => at % 2 == 1,
            Op::List(ListOp::Filter) => at == 2,
            _ => matches!(r.signature.get(at), Some(&("Variabel" | "u" | "v"))),
        })
    };
    let named = places.iter().enumerate().filter_map(|(at, arg)| match arg {
        Expr::Symbol(name) => Some((at, name.as_str())),
        _ => None,
    });
    named.filter(|(at, _)| binds(*at)).collect()
}

/// `args` med `f` brukt på hvert argument, også dem som står samlet etter et semikolon. `f` får
/// plassen argumentet har.
pub(super) fn map_places(args: &[Expr], f: &dyn Fn(usize, &Expr) -> Expr) -> Vec<Expr> {
    fn go(args: &[Expr], place: &mut usize, f: &dyn Fn(usize, &Expr) -> Expr) -> Vec<Expr> {
        let one = |arg: &Expr| match arg {
            Expr::Call { name, args } if name == ";" => Expr::call(name, go(args, place, f)),
            _ => {
                *place += 1;
                f(*place - 1, arg)
            }
        };
        args.iter().map(one).collect()
    }
    go(args, &mut 0, f)
}

/// `e` der symbolet `from` heter `to`.
pub(super) fn renamed(e: &Expr, from: &str, to: &str) -> Expr {
    match e {
        Expr::Symbol(n) if n == from => Expr::symbol(to.to_owned()),
        other => other.map_children(|c| renamed(c, from, to)),
    }
}
