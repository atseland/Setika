//! Vilkårene i `Hvis` avgjort med samme regel som en sammenligning i en egen rad ([`Checked`]), også
//! inne i funksjonene raden kaller. Et vilkår om et lokalt navn står. Eier ikke regelen
//! (`comparison`) eller hva en kommando binder (`figure_refs`).

use super::carried::substituted;
use super::comparison::{Basis, Leaf};
use super::figure_numbers::{functions, has_distribution};
use super::figure_refs::{map_places, own_names};
use super::references::rewrite;
use super::run::{Outcome, Statement};
use super::source::{custom_model, is_substitute};
use super::surface::names_in;
use crate::cas::engine::{Definition, Definitions, SymbolicCas};
use setika_expr::{Expr, Piece, RelOp};
use setika_geo::{Construction, angles, symbolic};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

/// `expr` med vilkårene i `Hvis` avgjort, og det de leste.
pub(super) struct Conditions {
    pub(super) expr: Expr,
    used: Vec<String>,
    /// Et vilkår er avgjort med sifrene som vises: tallene bak er ikke kjent som like.
    rounded: bool,
}

impl Conditions {
    /// Vilkårene i `Hvis` avgjort med samme regel som en sammenligning i en egen rad, så
    /// `Hvis(p == 0.84, 1, 2)` følger svaret på `p == 0.84`. `None` når tallene er eksakte: da er
    /// motorens svar det samme. `basis` er som i [`Outcome::on_inexact`].
    pub(super) fn of(
        expr: &Expr,
        c: &Construction,
        cas: &SymbolicCas,
        definitions: &Definitions,
        basis: &dyn Fn(&Leaf) -> (Basis, Option<bool>),
        definition: &dyn Fn(&[String]) -> Basis,
    ) -> Option<Conditions> {
        if !reaches_condition(expr, definitions, 0) {
            return None;
        }
        let found = RefCell::new((Vec::new(), false));
        let decided = |test: &Expr, local: &Local| {
            let statement = Statement { expr: test, c, cas, definitions };
            let computed = statement.computed(test)?;
            if computed.used.iter().any(|name| local.hides(name)) {
                return None;
            }
            let checked = statement.checked(computed)?;
            // Tallene i forskriften kommer fra raden som definerer funksjonen.
            let above = definition(&local.through);
            let (truth, on) = checked.truth(&|leaf| {
                let (basis, truth) = basis(leaf);
                (basis.max(above), truth)
            });
            if on == Basis::Exact {
                return None;
            }
            let mut found = found.borrow_mut();
            checked.read(&mut found.0);
            found.0.extend(local.through.iter().cloned());
            found.1 |= truth != checked.exact() || checked.meets();
            Some(truth)
        };
        let expr = decide_conditions(expr, &Local::default(), definitions, &decided)?;
        let (used, rounded) = found.into_inner();
        Some(Conditions { expr, used, rounded })
    }

    /// Svaret `outcome` på [`Self::expr`], med det vilkårene bygger på.
    pub(super) fn put_on(self, mut outcome: Outcome) -> Outcome {
        outcome.used.extend(self.used);
        outcome.approximate |= self.rounded && outcome.error.is_none();
        outcome
    }
}

/// Definisjonen `source` for figuren med vilkårene som leser en fordeling, avgjort som i raden, så
/// `Sirkel((0, 0), Hvis(p == 0.84, 1, 2))` tegner det raden svarer (#277). Figuren regner med
/// flyttall, og ville ellers svart på sin måte. Et vilkår som leser noe i figuren, står, så figuren
/// følger det.
pub(super) fn with_decided_conditions(source: Expr, c: &Construction) -> Expr {
    let mut read = Read::default();
    read.look(&source, c, 0);
    if !read.condition || !read.distribution {
        return source;
    }
    let (cas, definitions) = (SymbolicCas::default(), functions(c, &source));
    let decided = |test: &Expr, _: &Local| {
        let test = with_probabilities(test, c, 0);
        let own = names_in(&test).iter().all(|name| c.find(name).is_none());
        if !own || !has_distribution(&test) {
            return None;
        }
        let test = if c.degrees() { angles::radian_form(&test) } else { test };
        let statement = Statement { expr: &test, c, cas: &cas, definitions: &definitions };
        let checked = statement.checked(statement.computed(&test)?)?;
        Some(checked.truth(&|_| (Basis::Exact, None)).0)
    };
    decide_conditions(&source, &Local::default(), &definitions, &decided).unwrap_or(source)
}

/// `e` med tallene som er en fordeling (`p := Normalfordeling(0, 1, 1)`), satt inn der navnet står.
/// Et annet navn står: det kan være en glider, og figuren følger den uten å lese raden på nytt.
fn with_probabilities(e: &Expr, c: &Construction, depth: u32) -> Expr {
    rewrite(e, &|e| {
        let Expr::Symbol(name) = e else { return None };
        let own = (depth < DEPTH).then(|| c.definition_expr(c.find(name)?).ok()).flatten()?;
        let own = with_probabilities(&own, c, depth + 1);
        has_distribution(&own).then_some(own)
    })
}

/// Det en definisjon i figuren leser, også gjennom navnene i den.
#[derive(Default)]
struct Read {
    condition: bool,
    distribution: bool,
}

impl Read {
    fn look(&mut self, e: &Expr, c: &Construction, depth: u32) {
        self.condition |= has_condition(e);
        self.distribution |= has_distribution(e);
        self.called(e, c, depth);
    }

    fn called(&mut self, e: &Expr, c: &Construction, depth: u32) {
        if let Expr::Call { name, .. } | Expr::Symbol(name) = e
            && depth < DEPTH
            && let Some(id) = c.find(name)
            && let Ok(own) = c.definition_expr(id)
        {
            self.look(&own, c, depth + 1);
        }
        e.children().into_iter().for_each(|e| self.called(e, c, depth));
    }
}

/// Så dypt følges funksjoner som kaller hverandre.
const DEPTH: u32 = 6;

/// Navnene rundt et vilkår som ikke er dem eleven har definert.
#[derive(Default, Clone)]
struct Local {
    /// Parameterne og løpevariablene som er bundet der vilkåret står.
    bound: BTreeSet<String>,
    /// Funksjonene som er satt inn på veien dit.
    through: Vec<String>,
}

impl Local {
    fn hides(&self, name: &str) -> bool {
        self.bound.contains(name)
    }

    fn with(&self, names: impl IntoIterator<Item = String>) -> Local {
        let mut local = self.clone();
        local.bound.extend(names);
        local
    }
}

/// `e` med vilkårene `decided` avgjør, byttet ut med et som er sant eller usant. `None` når ingen
/// er avgjort. Et vilkår som leser et lokalt navn (`p` i `f(p) := Hvis(p > 0, p, -p)`), står, også
/// når navnet er definert utenfor (#278). Kallet av en funksjon med et vilkår blir forskriften når
/// vilkåret er avgjort: `f(0.84)` følger svaret på `0.84 == p`.
fn decide_conditions(
    e: &Expr,
    local: &Local,
    definitions: &Definitions,
    decided: &dyn Fn(&Expr, &Local) -> Option<bool>,
) -> Option<Expr> {
    let changed = Cell::new(false);
    let into = |e: &Expr, local: &Local| {
        let new = decide_conditions(e, local, definitions, decided);
        changed.set(changed.get() || new.is_some());
        new.unwrap_or_else(|| e.clone())
    };
    let truth =
        |test: &Expr, local: &Local| match test.free_symbols().iter().any(|name| local.hides(name))
        {
            true => None,
            false => decided(test, local),
        };
    let test = |test: &Expr, local: &Local| {
        let op = if truth(test, local)? { RelOp::Lt } else { RelOp::Gt };
        changed.set(true);
        Some(Expr::relation(op, Expr::int(0), Expr::int(1)))
    };
    let new = match e {
        Expr::Call { name, args } if name == "If" && args.len() >= 2 => {
            let tests = args.len() - args.len() % 2;
            let args = args.iter().enumerate().map(|(i, arg)| {
                let known = (i < tests && i % 2 == 0).then(|| test(arg, local)).flatten();
                known.unwrap_or_else(|| into(arg, local))
            });
            Expr::call(name.clone(), args.collect())
        }
        Expr::Call { name, args } if definitions.contains_key(name) && !local.hides(name) => {
            let own = &definitions[name];
            let params = own.params.as_deref().unwrap_or_default();
            let inside = own.sequence.is_none()
                && !local.through.contains(name)
                && params.len() == args.len()
                && reaches_condition(e, definitions, 0);
            // Av en liste er svaret verdien for hvert tall.
            if let ([Expr::List(items)], true) = (args.as_slice(), inside) {
                let each = items.iter().map(|item| Expr::call(name.clone(), vec![item.clone()]));
                return decide_conditions(&Expr::List(each.collect()), local, definitions, decided);
            }
            let args: Vec<Expr> = args.iter().map(|arg| into(arg, local)).collect();
            let value = inside.then(|| {
                let put = |e: &Expr| {
                    rewrite(e, &|e| match e {
                        Expr::Symbol(s) => {
                            params.iter().position(|p| p == s).map(|i| args[i].clone())
                        }
                        _ => None,
                    })
                };
                let mut within = local.clone();
                within.through.push(name.clone());
                chosen(own, &put, &|test| truth(test, &within))
                    .map(|value| {
                        let further = decide_conditions(&value, &within, definitions, decided);
                        further.unwrap_or(value)
                    })
                    .or_else(|| {
                        let [Piece { value, condition: None }] = own.pieces.as_slice() else {
                            return None;
                        };
                        decide_conditions(&put(value), &within, definitions, decided)
                    })
            });
            if let Some(value) = value.flatten() {
                return Some(value);
            }
            Expr::call(name.clone(), args)
        }
        Expr::Call { name, args } => {
            if let Some(filled) = filled_in(name, args)
                && let Some(value) = decide_conditions(&filled, local, definitions, decided)
            {
                return Some(value);
            }
            let own = bound_in(name, args);
            let put = |place: usize, arg: &Expr| {
                let own = own.iter().filter(|(last, _)| place <= *last);
                into(arg, &local.with(own.map(|(_, name)| name.clone())))
            };
            Expr::call(name.clone(), map_places(args, &put))
        }
        Expr::Assign { name, params, pieces } => {
            let local = local.with(params.iter().flatten().cloned());
            let pieces = pieces.iter().map(|p| Piece {
                value: into(&p.value, &local),
                condition: p
                    .condition
                    .as_ref()
                    .map(|c| test(c, &local).unwrap_or_else(|| c.clone())),
            });
            Expr::Assign { name: name.clone(), params: params.clone(), pieces: pieces.collect() }
        }
        e => e.map_children(|child| into(child, local)),
    };
    changed.get().then_some(new)
}

/// Uttrykket i `Bytt(…; x = 3)` med verdien satt inn, så vilkårene i det leses med den. `None` når
/// uttrykket selv har en kommando som må regnes først (`Bytt(Deriver(f(x)); x = 3)`).
fn filled_in(name: &str, args: &[Expr]) -> Option<Expr> {
    fn has_command(e: &Expr) -> bool {
        matches!(e, Expr::Call { name, args }
            if setika_cas::command_op(name).is_some() || !own_names(name, args).is_empty())
            || e.children().into_iter().any(has_command)
    }
    if !is_substitute(name) {
        return None;
    }
    let (main, options) = Expr::call_groups(name, args);
    let (of, rest) = main.split_first()?;
    let rest: Vec<Expr> = rest.iter().chain(options.into_iter().flatten()).cloned().collect();
    let pairs = symbolic::substitution_pairs(&rest)?;
    (!has_command(of)).then(|| {
        rewrite(of, &|e| match e {
            Expr::Symbol(s) => pairs.iter().find(|(name, _)| name == s).map(|(_, v)| v.clone()),
            _ => None,
        })
    })
}

/// Biten i den delte forskriften `own` som gjelder, når vilkårene fram til den er avgjort.
fn chosen(
    own: &Definition,
    put: &dyn Fn(&Expr) -> Expr,
    truth: &dyn Fn(&Expr) -> Option<bool>,
) -> Option<Expr> {
    let pieces = symbolic::if_pieces(own.params.as_deref()?, &own.pieces);
    let pieces = setika_expr::domain::statement_pieces(&pieces);
    for piece in &pieces {
        if truth(&put(piece.condition.as_ref()?))? {
            return Some(put(&piece.value));
        }
    }
    None
}

/// Navnene kallet binder selv, hvert med den siste plassen det gjelder i. Grensene etter en
/// løpevariabel står utenfor, og i `Bytt(…; p = 3)` gjelder `p` bare uttrykket.
pub(super) fn bound_in(name: &str, args: &[Expr]) -> Vec<(usize, String)> {
    let mut own: Vec<(usize, String)> =
        own_names(name, args).into_iter().map(|(at, name)| (at, name.to_owned())).collect();
    if is_substitute(name) {
        own.extend(substituted(args).into_iter().map(|name| (0, name)));
    }
    // Variabelen og konstantene i `RegModell(data; a x + b)` tilpasses.
    if custom_model(name)
        && let Some(model) = args.last()
    {
        own.extend(model.free_symbols().into_iter().map(|name| (args.len(), name)));
    }
    own
}

/// Har `e` et vilkår i seg, eller i en funksjon det kaller?
fn reaches_condition(e: &Expr, definitions: &Definitions, depth: u32) -> bool {
    let called = |name: &String| {
        depth < DEPTH
            && definitions.get(name).is_some_and(|d| {
                d.sequence.is_none()
                    && d.params.is_some()
                    && d.pieces.iter().any(|p| {
                        p.condition.is_some() || reaches_condition(&p.value, definitions, depth + 1)
                    })
            })
    };
    has_condition(e)
        || matches!(e, Expr::Call { name, .. } if called(name))
        || e.children().into_iter().any(|e| reaches_condition(e, definitions, depth))
}

/// Har `e` et vilkår i seg: `Hvis`, eller en delt definisjon?
fn has_condition(e: &Expr) -> bool {
    matches!(e, Expr::Call { name, .. } if name == "If")
        || matches!(e, Expr::Assign { pieces, .. } if pieces.iter().any(|p| p.condition.is_some()))
        || e.children().into_iter().any(has_condition)
}
