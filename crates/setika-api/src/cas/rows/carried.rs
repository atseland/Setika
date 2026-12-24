//! Glidernavn og frie navn et svar bærer med seg (#154). En glider en rad lager (D14), heter det
//! samme som et fritt navn i radene under: med `f(x) := a x` og «Lag glidere» er a i `f(1) - a`
//! både glideren og et fritt navn. Det symbolske svaret slår dem sammen (`0`), så raden må
//! regnes med glidertallene eller gi en feil.

use super::references::placeholder;
use super::row::Row;
use super::source::is_substitute;
use super::surface::names_in;
use crate::cas::engine::Definitions;
use setika_expr::Expr;
use setika_expr::commands::CasOp;
use std::collections::{BTreeMap, BTreeSet};

/// Hva et svar eller en definisjon kan ha i seg med samme navn: glidere fra en rad med glidere,
/// skrevet med elevens navn (`a`, ikke det skjulte), og frie navn eleven har skrevet.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Carried {
    pub(super) sliders: BTreeSet<String>,
    pub(super) free: BTreeSet<String>,
}

/// Det raden `asked` bærer, før den er regnet (navnene `Bytt` setter tall for, unntatt): det navnene den leser (`carried`) og radene den
/// viser til med `$n` (`refs`) bærer, glidernavnene raden eier selv, og de frie navnene i den.
/// Den andre verdien er glidernavnene som bare kommer fra `$n` eller fra et navn uten
/// glidertall (`valued`), og derfor ikke kan holdes atskilt ved å regne med tallene.
pub(super) fn of_row(
    asked: &Expr,
    saved: &Row,
    definitions: &Definitions,
    carried: &BTreeMap<String, Carried>,
    refs: &[&Carried],
    valued: &dyn Fn(&str) -> bool,
) -> (Carried, BTreeSet<String>) {
    let own: BTreeSet<String> = saved.sliders.iter().map(|s| s.name.clone()).collect();
    let mut row = Carried { sliders: own.clone(), free: BTreeSet::new() };
    let mut apart = BTreeSet::new();
    for name in names_in(asked) {
        let name = name.trim_end_matches('\'');
        if let Some(c) = carried.get(name) {
            row.sliders.extend(c.sliders.iter().cloned());
            row.free.extend(c.free.iter().cloned());
            if !valued(name) {
                apart.extend(c.sliders.iter().cloned());
            }
        }
    }
    for c in refs {
        row.sliders.extend(c.sliders.iter().cloned());
        row.free.extend(c.free.iter().cloned());
        apart.extend(c.sliders.iter().cloned());
    }
    row.free.extend(
        written_free(asked).into_iter().filter(|n| {
            !definitions.contains_key(n) && placeholder(n).is_none() && !own.contains(n)
        }),
    );
    // `Bytt` setter tall for navnene: svaret bærer dem ikke (review S20b F2, «Bruk verdiene»).
    for name in substituted(asked) {
        row.sliders.remove(&name);
        row.free.remove(&name);
    }
    (row, apart)
}

/// Navnene som er både en glider og et fritt navn i raden. Tom for en rad med egne glidere
/// (review F5).
pub(super) fn mixed(saved: &Row, row: &Carried) -> BTreeSet<String> {
    match saved.sliders.is_empty() {
        true => row.sliders.intersection(&row.free).cloned().collect(),
        false => BTreeSet::new(),
    }
}

/// De frie navnene eleven skrev, også i verdien av en definisjon (`b := f(1) - a`), men ikke
/// parameterne til en funksjon eller navnene `Løs` løser for: `Løs(f(1) = 3, f(2) = 9; a, b)`
/// finner a og b i raden over (Å4).
fn written_free(e: &Expr) -> BTreeSet<String> {
    match e {
        Expr::Assign { params: None, pieces, .. } => {
            pieces.iter().flat_map(|p| written_free(&p.value)).collect()
        }
        Expr::Call { name, args }
            if matches!(setika_cas::command_op(name), Some(CasOp::Solve | CasOp::ComplexSolve)) =>
        {
            let (main, options) = Expr::call_groups(name, args);
            let unknown = |a: &Expr| match a {
                Expr::Symbol(_) => true,
                Expr::List(items) => items.iter().all(|i| matches!(i, Expr::Symbol(_))),
                _ => false,
            };
            main.iter()
                .chain(options.into_iter().flatten())
                .filter(|a| !unknown(a))
                .flat_map(Expr::free_symbols)
                .collect()
        }
        other => other.free_symbols(),
    }
}

/// Navnene `Bytt` får en verdi for (`Bytt(f(1) - a; a = 3)` gir a), også som verdien i en
/// definisjon (`g(x) := Bytt(f(x); a = 3)`, «Bruk verdiene»).
fn substituted(e: &Expr) -> BTreeSet<String> {
    if let Expr::Assign { pieces, .. } = e
        && let [only] = pieces.as_slice()
    {
        return substituted(&only.value);
    }
    let mut out = BTreeSet::new();
    let mut add = |e: &Expr| {
        if let Expr::Equation { lhs, .. } = e
            && let Expr::Symbol(n) = lhs.as_ref()
        {
            out.insert(n.clone());
        }
    };
    if let Expr::Call { name, args } = e
        && is_substitute(name)
    {
        for arg in args.iter().skip(1) {
            match arg {
                Expr::List(items) => items.iter().for_each(&mut add),
                other => add(other),
            }
        }
    }
    out
}
