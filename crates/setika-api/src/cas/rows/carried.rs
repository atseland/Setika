//! Glidernavn og frie navn et svar bærer med seg (#154). En glider en rad lager (D14), heter det
//! samme som et fritt navn i radene under: med `f(x) := a x` og «Lag glidere» er a i `f(1) - a`
//! både glideren og et fritt navn. Det symbolske svaret slår dem sammen (`0`), så raden må
//! regnes med glidertallene eller gi en feil.

use super::references::placeholder;
use super::row::Row;
use super::source::is_substitute;
use crate::cas::engine::{self, Definitions};
use setika_expr::Expr;
use setika_expr::commands::CasOp;
use std::collections::{BTreeMap, BTreeSet};

/// Hva et svar eller en definisjon kan ha i seg med samme navn: glidere fra en rad med glidere,
/// skrevet med elevens navn (`a`, ikke det skjulte), og frie navn eleven har skrevet.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Carried {
    pub(super) sliders: BTreeSet<String>,
    pub(super) free: BTreeSet<String>,
    /// Glidernavn som alt er slått sammen med en parameter eller en definisjon i en definisjon over
    /// (`h(a) := f(a) + a`, #158, #159). Ingenting skiller dem igjen, heller ikke `Bytt`.
    pub(super) merged: BTreeSet<String>,
    /// De skjulte navnene til gliderne bak hvert glidernavn i `sliders` (`a` → `a_r1`): hvilken
    /// rad glideren kom fra, også gjennom `$n` (#193). To rader med hver sin a gir to navn.
    pub(super) hidden: BTreeMap<String, BTreeSet<String>>,
}

/// Det raden `asked` bærer, før den er regnet: det navnene den leser (`carried`) og radene den
/// viser til med `$n` (`refs`, etter radnummer) bærer, glidernavnene raden eier selv, og de frie
/// navnene i den. Inne i `Bytt` er navnene den setter tall for, borte (review S20b F2, S21 F2).
/// Den andre verdien er glidernavnene som bare kommer fra `$n` eller fra et navn uten glidertall
/// (`valued`), og derfor ikke kan holdes atskilt ved å regne med tallene. `own_hidden` er de
/// skjulte navnene til glidene raden eier (`a` → `a_r1`).
pub(super) fn of_row(
    asked: &Expr,
    saved: &Row,
    own_hidden: &BTreeMap<String, String>,
    definitions: &Definitions,
    carried: &BTreeMap<String, Carried>,
    refs: &dyn Fn(usize) -> Option<Carried>,
    valued: &dyn Fn(&str) -> bool,
) -> (Carried, BTreeSet<String>) {
    let own: BTreeSet<String> = saved.sliders.iter().map(|s| s.name.clone()).collect();
    let walk = Walk { definitions, carried, refs, valued, own: &own };
    let (mut row, mut apart) = walk.of(asked, &BTreeSet::new());
    row.sliders.extend(own.iter().cloned());
    for (name, hidden) in own_hidden {
        row.hidden.entry(name.clone()).or_default().insert(hidden.clone());
    }
    row.tidy();
    apart.extend(row.merged.iter().cloned());
    (row, apart)
}

struct Walk<'a> {
    definitions: &'a Definitions,
    carried: &'a BTreeMap<String, Carried>,
    refs: &'a dyn Fn(usize) -> Option<Carried>,
    valued: &'a dyn Fn(&str) -> bool,
    own: &'a BTreeSet<String>,
}

impl Walk<'_> {
    /// `bound`: parametrene til en funksjonsdefinisjon rundt `e`. En parameter skygger for et navn
    /// utenfor (`g(u) := u + 1` med en funksjon `u` over) og bærer ingenting (#188).
    fn of(&self, e: &Expr, bound: &BTreeSet<String>) -> (Carried, BTreeSet<String>) {
        let mut row = Carried::default();
        let mut apart = BTreeSet::new();
        let mut add = |(c, a): (Carried, BTreeSet<String>)| {
            row.sliders.extend(c.sliders);
            row.free.extend(c.free);
            row.merged.extend(c.merged);
            for (name, hidden) in c.hidden {
                row.hidden.entry(name).or_default().extend(hidden);
            }
            apart.extend(a);
        };
        match e {
            Expr::Symbol(name) => match placeholder(name) {
                Some(n) => {
                    if let Some(c) = (self.refs)(n) {
                        add((c.clone(), c.sliders));
                    }
                }
                None => {
                    let param = bound.contains(name);
                    if !param {
                        add(self.named(name));
                    }
                    if (param || !self.definitions.contains_key(name)) && !self.own.contains(name) {
                        row.free.insert(name.clone());
                    }
                }
            },
            Expr::Call { name, args } => {
                if !bound.contains(name) {
                    add(self.named(name));
                }
                let op = setika_cas::command_op(name);
                // `Løs(f(1) = 3, f(2) = 9; a, b)` finner a og b i raden over (Å4).
                let solve = matches!(op, Some(CasOp::Solve | CasOp::ComplexSolve));
                let (main, options) = Expr::call_groups(name, args);
                for arg in main.iter().chain(options.into_iter().flatten()) {
                    if !(solve && unknown(arg)) {
                        add(self.of(arg, bound));
                    }
                }
                if is_substitute(name) {
                    for n in substituted(args) {
                        row.sliders.remove(&n);
                        row.hidden.remove(&n);
                        row.free.remove(&n);
                        apart.remove(&n);
                    }
                }
            }
            Expr::Assign { params, pieces, .. } => {
                let inner: BTreeSet<String> =
                    bound.iter().chain(params.iter().flatten()).cloned().collect();
                for piece in pieces {
                    add(self.of(&piece.value, &inner));
                    if let Some(condition) = &piece.condition {
                        add(self.of(condition, &inner));
                    }
                }
                // En parameter med samme navn som en glider kroppen bærer (`h(a) := f(a) + a`),
                // er et fritt navn her: den slås sammen med glideren (#158). Det gjelder også når
                // kroppen ikke bruker den (`h(a) := f(1)`, review S22 F1). Faller glideren bort
                // når funksjonene er satt inn (`h(a) := f(0) + a`), bærer kroppen den ikke (#162).
                for p in params.iter().flatten() {
                    let proven = !apart.contains(p)
                        && !row.merged.contains(p)
                        && !self.definitions.contains_key(p)
                        && !self.reads_free(pieces, p, &inner);
                    if row.sliders.contains(p) && proven && self.drops_out(pieces, p, &inner) {
                        row.sliders.remove(p);
                        row.hidden.remove(p);
                        row.free.remove(p);
                        apart.remove(p);
                    } else if row.sliders.contains(p) {
                        row.free.insert(p.clone());
                    } else {
                        row.free.remove(p);
                    }
                }
            }
            other => other.children().into_iter().for_each(|c| add(self.of(c, bound))),
        }
        (row, apart)
    }

    /// Faller glideren `name` bort fra kroppen `pieces` når funksjonene over er satt inn og
    /// parameteren med samme navn har fått et eget navn? `f(0) + a` blir `0 + t`: ja (#162).
    /// `f(1)` og `f(a) + a` har glideren igjen. Kan det ikke avgjøres, faller den ikke bort.
    /// `bound` er parametrene; de andre enn `name` står som de er (#188).
    fn drops_out(
        &self,
        pieces: &[setika_expr::Piece],
        name: &str,
        bound: &BTreeSet<String>,
    ) -> bool {
        let parts: Vec<&Expr> =
            pieces.iter().flat_map(|p| std::iter::once(&p.value).chain(&p.condition)).collect();
        let used: BTreeSet<String> = parts.iter().flat_map(|e| e.free_symbols()).collect();
        let Some(own) = (1..)
            .map(|n| format!("{name}_p{n}"))
            .find(|n| !used.contains(n) && !self.definitions.contains_key(n))
        else {
            return false;
        };
        // Står et kall eller et navn som bærer glideren igjen uutvidet (`f'(1)`, `Integral(f, 0,
        // 1)`), er fravær av frie symboler ikke noe bevis (review S30 F1).
        let carrier = |n: &str| {
            !bound.contains(n)
                && self
                    .carried
                    .get(n.trim_end_matches('\''))
                    .is_some_and(|c| c.sliders.contains(name))
        };
        // De andre parametrene skygger for navnene over når funksjonene settes inn.
        let params: Vec<String> =
            bound.iter().map(|p| if p == name { own.clone() } else { p.clone() }).collect();
        parts.iter().all(|e| {
            let wrapped = Expr::Assign {
                name: String::new(),
                params: Some(params.clone()),
                pieces: vec![setika_expr::Piece::plain(renamed(e, name, &own))],
            };
            let inserted = match engine::inserted(&wrapped, self.definitions) {
                Expr::Assign { mut pieces, .. } if pieces.len() == 1 => pieces.remove(0).value,
                other => other,
            };
            !mentions(&inserted, &carrier)
                && setika_cas::simplify(&inserted)
                    .is_ok_and(|e| !e.free_symbols().contains(name) && !mentions(&e, &carrier))
        })
    }

    /// Leser kroppen et navn som bærer `name` som et fritt navn (`r(x) := f(x) + a - a x - a`)?
    /// Da er glideren og den frie a-en alt slått sammen i det symbolske svaret.
    fn reads_free(
        &self,
        pieces: &[setika_expr::Piece],
        name: &str,
        bound: &BTreeSet<String>,
    ) -> bool {
        fn reads(e: &Expr, hit: &dyn Fn(&str) -> bool) -> bool {
            match e {
                Expr::Symbol(n) => hit(n),
                Expr::Call { name, .. } if hit(name) => true,
                other => other.children().into_iter().any(|c| reads(c, hit)),
            }
        }
        let hit = |n: &str| {
            !bound.contains(n)
                && self.carried.get(n.trim_end_matches('\'')).is_some_and(|c| c.free.contains(name))
        };
        pieces.iter().any(|p| std::iter::once(&p.value).chain(&p.condition).any(|e| reads(e, &hit)))
    }

    /// Det et definert navn bærer; `f'` er `f`.
    fn named(&self, name: &str) -> (Carried, BTreeSet<String>) {
        let name = name.trim_end_matches('\'');
        match self.carried.get(name) {
            Some(c) if (self.valued)(name) => (c.clone(), BTreeSet::new()),
            Some(c) => (c.clone(), c.sliders.clone()),
            None => Default::default(),
        }
    }
}

/// Står et symbol eller et kall med et navn `hit` godtar, i `e`?
fn mentions(e: &Expr, hit: &dyn Fn(&str) -> bool) -> bool {
    match e {
        Expr::Symbol(n) if hit(n) => true,
        Expr::Call { name, .. } if hit(name) => true,
        other => other.children().into_iter().any(|c| mentions(c, hit)),
    }
}

/// `e` med symbolet `from` skrevet som `to`.
fn renamed(e: &Expr, from: &str, to: &str) -> Expr {
    match e {
        Expr::Symbol(n) if n == from => Expr::symbol(to.to_owned()),
        other => other.map_children(|c| renamed(c, from, to)),
    }
}

/// Et navn eller en liste av navn: det `Løs` løser for.
fn unknown(a: &Expr) -> bool {
    match a {
        Expr::Symbol(_) => true,
        Expr::List(items) => items.iter().all(|i| matches!(i, Expr::Symbol(_))),
        _ => false,
    }
}

impl Carried {
    /// Bare navnene svaret `result` har, bæres videre: `f(0)` gir 0 og bærer ingen glider (review
    /// S21 F3).
    pub(super) fn keep_in(&mut self, result: &Expr) {
        let mut names = result.free_symbols();
        if let Expr::Assign { params: None, pieces, .. } = result {
            names.extend(pieces.iter().flat_map(|p| p.value.free_symbols()));
        }
        self.sliders.retain(|n| names.contains(n));
        self.free.retain(|n| names.contains(n));
        self.tidy();
    }

    /// Ingen glider bærer svaret (det viser glidertallene).
    pub(super) fn clear_sliders(&mut self) {
        self.sliders.clear();
        self.hidden.clear();
    }

    /// Bare glidernavnene svaret bærer, har skjulte navn.
    fn tidy(&mut self) {
        self.hidden.retain(|n, _| self.sliders.contains(n));
    }

    /// Det ene skjulte navnet bak hvert glidernavn som har ett (`a` → `a_r1`). Et navn med to
    /// (to rader med hver sin a) er ikke med.
    pub(super) fn unique_hidden(&self) -> BTreeMap<&str, &str> {
        self.hidden
            .iter()
            .filter_map(|(n, h)| match h.len() {
                1 => h.first().map(|h| (n.as_str(), h.as_str())),
                _ => None,
            })
            .collect()
    }
}

/// Navnene som er både en glider og et fritt navn i raden, eller et navn eleven har definert over
/// (`a := 5`, #159): det symbolske svaret setter da definisjonen inn for glideren. En rad med egne
/// glidere (review F5) tar bare med glidere fra radene over som også er frie navn
/// (`h(a) := f(a) + k` med glideren k, review S22 F2), og navnene som alt er slått sammen over
/// (`merged`).
pub(super) fn mixed(saved: &Row, row: &Carried, definitions: &Definitions) -> BTreeSet<String> {
    let mut out = row.merged.clone();
    let own = !saved.sliders.is_empty();
    out.extend(
        row.sliders
            .iter()
            .filter(|n| {
                if own {
                    row.free.contains(*n) && !saved.sliders.iter().any(|s| &s.name == *n)
                } else {
                    row.free.contains(*n) || definitions.contains_key(*n)
                }
            })
            .cloned(),
    );
    out
}

/// Det første navnet i `mixed` som funksjonsdefinisjonen `full` har som parameter
/// (`h(a) := f(a) + a`, #158) eller leser som en definisjon over (`a := 5`, så
/// `g(x) := f(x) + a`, #159). Den symbolske definisjonen har da alt satt parameteren eller
/// definisjonen inn for glideren (`h(t)` gir `t^2 + t`, `g` gir `5x + 5`), og ingenting under,
/// heller ikke `Bytt`, kan skille dem igjen.
pub(super) fn captured<'m>(
    full: &Expr,
    mixed: &'m BTreeSet<String>,
    definitions: &Definitions,
) -> Option<&'m String> {
    match full {
        Expr::Assign { params: Some(params), .. } => {
            mixed.iter().find(|n| params.contains(n) || definitions.contains_key(*n))
        }
        _ => None,
    }
}

/// Navnene `Bytt(uttrykk; a = 3, k = 2)` får en verdi for.
pub(super) fn substituted(args: &[Expr]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut add = |e: &Expr| {
        if let Expr::Equation { lhs, .. } = e
            && let Expr::Symbol(n) = lhs.as_ref()
        {
            out.insert(n.clone());
        }
    };
    for arg in args.iter().skip(1) {
        match arg {
            Expr::List(items) => items.iter().for_each(&mut add),
            other => add(other),
        }
        if let Some(options) = arg.as_options() {
            options.iter().for_each(&mut add);
        }
    }
    out
}
