//! Radene under en funksjon med radglidere (D14): når de regnes med glidertallene, og hva et
//! `Bytt` av glideren endrer (#124, #142, #149, #190, #193).

use super::carried::{self, Carried};
use super::references::{placeholder, rewrite};
use super::reuse::Trace;
use super::row::Row;
use super::surface::names_in;
use crate::cas::engine::{Definition, Definitions};
use setika_expr::commands::{self, CasOp};
use setika_expr::{Expr, Piece};
use setika_geo::Construction;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Funksjonen rad `saved` definerer med egne glidere (D14), med de skjulte glidernavnene satt inn
/// for navnene raden skriver, så motoren slår opp verdiene (#124), og de skjulte navnene. Bygget
/// på det raden definerer nå (`after`), ikke på figuren: grafen kan stå igjen med en eldre
/// definisjon mens raden venter på en ny glider, eller være borte når raden er skjult (review F1,
/// F2).
pub(super) fn owner_values(
    saved: &Row,
    after: Option<&Definition>,
    c: &Construction,
) -> Option<(Definition, BTreeSet<String>)> {
    let definition = after.filter(|d| d.params.is_some() && d.sequence.is_none())?;
    let params = definition.params.as_deref().unwrap_or_default();
    let named: BTreeMap<&str, &str> = saved
        .sliders
        .iter()
        .filter(|s| !params.contains(&s.name))
        .filter_map(|s| Some((s.name.as_str(), c.get(s.id)?.name.as_str())))
        .collect();
    if named.is_empty() {
        return None;
    }
    let hidden = |e: &Expr| {
        rewrite(e, &|e| match e {
            Expr::Symbol(name) => named.get(name.as_str()).map(|h| Expr::symbol((*h).to_owned())),
            _ => None,
        })
    };
    let pieces = definition
        .pieces
        .iter()
        .map(|p| Piece::new(hidden(&p.value), p.condition.as_ref().map(hidden)))
        .collect();
    let values =
        Definition::pieces(definition.params.clone(), pieces).of_solutions(definition.solutions);
    Some((values, named.values().map(|h| (*h).to_owned()).collect()))
}

/// Definisjonene visningen av raden `full` regnes mot når den bygger på en funksjon med radglidere
/// over (`valued`), og de skjulte navnene den da leser (#124, #142). `None` for andre rader, for en
/// rad med egne glidere (eierraden viser navnene), og for `Bytt`, der grafen bytter de skjulte
/// navnene selv (`with_foreign_keys`).
pub(super) fn values_scope(
    full: &Expr,
    saved: &Row,
    definitions: &Definitions,
    valued: &BTreeMap<String, (Definition, BTreeSet<String>)>,
) -> Option<(Definitions, BTreeSet<String>)> {
    if valued.is_empty() || !saved.sliders.is_empty() {
        return None;
    }
    let names = names_in(full);
    // `f'(x)` leser `f`.
    let hidden: BTreeSet<String> = names
        .iter()
        .filter_map(|n| valued.get(n.trim_end_matches('\'')))
        .flat_map(|(_, h)| h.iter().cloned())
        .collect();
    if hidden.is_empty() {
        return None;
    }
    // Et `Bytt` av en glider regnes med verdien eleven valgte; et `Bytt` av et annet navn
    // (`Bytt(b; b = 1)`) slår ikke av glidertallene (review S33 F1).
    if substitutes_a_slider(full, &hidden) {
        return None;
    }
    let mut over = definitions.clone();
    for (name, (d, _)) in valued {
        if definitions.contains_key(name) {
            over.insert(name.clone(), d.clone());
        }
    }
    Some((over, hidden))
}

/// Er raden `full` en kommando som gir et tall eller et punkt og bygger på en funksjon med
/// radglidere over (#149): den regnes bare med glidertallene ([`values_scope`]).
pub(super) fn valued_command(full: &Expr, definitions: &Definitions) -> bool {
    let defined = |n: &str| definitions.contains_key(n);
    let called = |n: &str| definitions.contains_key(n.trim_end_matches('\''));
    !matches!(full, Expr::Assign { params: Some(_), .. })
        && !number_or_point(full, &defined, &called, false)
        && number_or_point(full, &defined, &called, true)
}

/// `full` med hvert `Bytt` av en av gliderne `hidden` byttet ut med verdien `value` gir det (et
/// tall, eller et uttrykk med de skjulte glidernavnene, #192), og ellers med et eget nytt navn som
/// verken raden eller `definitions` har (#190):
/// det som står utenfor byttet, kan da regnes med glidertallene, og hvert bytte beholder sin
/// verdi (review S36 F1). `None` når raden ikke har et slikt `Bytt`. Den andre verdien er de nye
/// navnene.
pub(super) fn outside_substitutes(
    full: &Expr,
    hidden: &BTreeSet<String>,
    definitions: &Definitions,
    value: &dyn Fn(&Expr) -> Option<Expr>,
) -> Option<(Expr, Vec<String>)> {
    struct Walk<'a> {
        hidden: &'a BTreeSet<String>,
        value: &'a dyn Fn(&Expr) -> Option<Expr>,
        fresh: Box<dyn FnMut() -> String + 'a>,
        names: Vec<String>,
    }
    impl Walk<'_> {
        fn walk(&mut self, e: &Expr) -> Expr {
            if !slider_substitute(e, self.hidden) {
                return e.map_children(|child| self.walk(child));
            }
            match (self.value)(e) {
                Some(value) => value,
                None => {
                    let name = (self.fresh)();
                    self.names.push(name.clone());
                    Expr::symbol(name)
                }
            }
        }
    }
    if !substitutes_a_slider(full, hidden) {
        return None;
    }
    let used = names_in(full);
    let mut next = 0;
    let fresh = Box::new(move || {
        loop {
            next += 1;
            let name = format!("bytt_{next}");
            if !used.contains(&name) && !definitions.contains_key(&name) {
                return name;
            }
        }
    });
    let mut walk = Walk { hidden, value, fresh, names: Vec::new() };
    let out = walk.walk(full);
    Some((out, walk.names))
}

/// Bytter et `Bytt` i `full` en av gliderne `hidden` (`a_r1`, eleven skriver `a`)? Et bytte som
/// ikke er på formen navn = verdi, kan bytte hva som helst og regnes som et bytte av gliderne.
fn substitutes_a_slider(full: &Expr, hidden: &BTreeSet<String>) -> bool {
    fn walk(e: &Expr, hidden: &BTreeSet<String>) -> bool {
        slider_substitute(e, hidden) || e.children().into_iter().any(|child| walk(child, hidden))
    }
    walk(full, hidden)
}

/// Er `e` selv et `Bytt` av en av gliderne `hidden` ([`substitutes_a_slider`])?
fn slider_substitute(e: &Expr, hidden: &BTreeSet<String>) -> bool {
    let Expr::Call { name, args } = e else { return false };
    if !super::source::is_substitute(name) {
        return false;
    }
    let bases: BTreeSet<&str> =
        hidden.iter().map(|h| h.rsplit_once("_r").map_or(h.as_str(), |(base, _)| base)).collect();
    let values = args.get(1..).unwrap_or_default();
    let values = match values {
        [only] => match only.as_options().unwrap_or(values) {
            [Expr::List(items)] => items.as_slice(),
            other => other,
        },
        _ => values,
    };
    values.is_empty()
        || values.iter().any(|v| match v {
            Expr::Equation { lhs, .. } => match &**lhs {
                Expr::Symbol(n) => bases.contains(n.replace('_', "").as_str()),
                _ => true,
            },
            _ => true,
        })
}

/// Er `e` et tall eller et punkt (#142): bare tall, konstanter, regning, innebygde funksjoner, navn
/// `name` godtar og funksjoner `call` godtar, og høyst en definisjon og et punkt ytterst. Ingen
/// mengde, likning eller ukjent (`f(x)`): de står med navnene, også når en verdi av glideren
/// tilfeldigvis gjør svaret til et tall. Med `commands` også kommandoene [`command_number`] godtar
/// (#149); ellers ingen kommando.
pub(super) fn number_or_point(
    e: &Expr,
    name: &dyn Fn(&str) -> bool,
    call: &dyn Fn(&str) -> bool,
    commands: bool,
) -> bool {
    let value = match e {
        Expr::Assign { params: None, pieces, .. } => match pieces.as_slice() {
            [only] if only.condition.is_none() => &only.value,
            _ => return false,
        },
        other => other,
    };
    match value {
        Expr::Tuple(coordinates) => coordinates.iter().all(|c| is_number(c, name, call, commands)),
        other => is_number(other, name, call, commands),
    }
}

pub(super) fn is_number(
    e: &Expr,
    name: &dyn Fn(&str) -> bool,
    call: &dyn Fn(&str) -> bool,
    commands: bool,
) -> bool {
    match e {
        Expr::Number(_) | Expr::Constant(_) => true,
        Expr::Symbol(n) => name(n),
        Expr::Unary { expr, .. } => is_number(expr, name, call, commands),
        Expr::Binary { lhs, rhs, .. } => {
            is_number(lhs, name, call, commands) && is_number(rhs, name, call, commands)
        }
        Expr::Call { name: n, args } if setika_expr::is_builtin_function(n) || call(n) => {
            args.iter().all(|a| is_number(a, name, call, commands))
        }
        Expr::Call { name: n, args } if commands => command_number(n, args, name, call),
        _ => false,
    }
}

/// Gir kommandokallet `command(args)` et tall, et punkt eller en liste av dem for alle verdier av
/// navnene (#149): `Integral(f(x); 0, 1)`, `Ekstremalpunkt(f)`, `Nullpunkt(f(x))`. Funksjonen er et
/// navn `name` godtar eller et uttrykk der variabelen er det eneste ukjente navnet (to funksjoner i
/// `IntegralMellom`), og grensene er tall. Ubestemt `Integral(f)`, `Deriver(f)`, `Løs` og
/// `Tangent` gir et uttrykk, en likning eller en linje og godtas ikke; heller ikke
/// `Integral(f(x); 0, b)` med b ukjent.
fn command_number(
    command: &str,
    args: &[Expr],
    name: &dyn Fn(&str) -> bool,
    call: &dyn Fn(&str) -> bool,
) -> bool {
    let numbers =
        |e: &Expr, var: Option<&str>| is_number(e, &|n| name(n) || Some(n) == var, call, false);
    let op = setika_cas::command_op(command);
    // Hvor mange funksjoner kommandoen tar, og hvor mange tall etter dem den trenger for å gi et
    // tall: grensene.
    let (functions, bounds) = match op {
        Some(
            CasOp::Roots
            | CasOp::Extremum
            | CasOp::LocalMaximum
            | CasOp::LocalMinimum
            | CasOp::StationaryInflection
            | CasOp::Inflection,
        ) => (1, 0),
        Some(CasOp::Limit) => (1, 1),
        Some(CasOp::Integral | CasOp::Sum | CasOp::Product) => (1, 2),
        Some(CasOp::IntegralBetween) => (2, 2),
        Some(CasOp::LowerSum | CasOp::UpperSum | CasOp::TrapezoidRule) => (1, 3),
        _ => return false,
    };
    // `Sum(2, 4, 9)` og `Sum({2, 4, 9})` summerer tall, ikke en rekke (review S20 F2).
    if matches!(op, Some(CasOp::Sum | CasOp::Product)) && commands::series_arguments(args).is_none()
    {
        let plain = |e: &Expr| numbers(e, None);
        return !args.is_empty()
            && args.iter().all(|a| match a {
                Expr::List(items) => !items.is_empty() && items.iter().all(plain),
                other => plain(other),
            });
    }
    // Valgene etter `;` er argumenter som de andre (`Sum(f(n); n, 1, 3)`).
    let (main, options) = Expr::call_groups(command, args);
    let args: Vec<&Expr> = main.iter().chain(options.into_iter().flatten()).collect();
    if args.len() < functions {
        return false;
    }
    let (functions, rest) = args.split_at(functions);
    // Variabelen: skrevet som eget argument (`Integral(f(x), x, 0, 1)`), eller det eneste ukjente
    // navnet i funksjonen.
    let written: BTreeSet<&str> = rest
        .iter()
        .filter_map(|a| match *a {
            Expr::Symbol(n) if !name(n) => Some(n.as_str()),
            _ => None,
        })
        .collect();
    let unknown: BTreeSet<String> =
        functions.iter().flat_map(|f| f.free_symbols()).filter(|n| !name(n)).collect();
    let var = match (written.len(), unknown.len()) {
        (0, 0) => None,
        (0, 1) => unknown.first().map(String::as_str),
        (1, _) if unknown.iter().all(|n| written.contains(n.as_str())) => written.first().copied(),
        _ => return false,
    };
    let is_var = |a: &Expr| matches!(a, Expr::Symbol(n) if Some(n.as_str()) == var);
    // Retningen i en ensidig grense (`Grense(f(x); x, 2, +)`) er tekst (review S20 F3).
    let side = |a: &Expr| {
        matches!(op, Some(CasOp::Limit)) && matches!(a, Expr::Text(t) if t == "+" || t == "-")
    };
    let bounds_given = rest.iter().filter(|a| !is_var(a) && !side(a)).count();
    functions.iter().all(|f| numbers(f, var))
        && rest.iter().all(|a| is_var(a) || side(a) || numbers(a, None))
        && bounds_given >= bounds
}

/// Glidernavnene som to eller flere ulike glidere bak raden `asked` har (`f(x) := a x` og
/// `g(x) := a x^2` med hver sin), alle (review S20 F2, S38 F1): gjennom funksjoner med
/// glidertall (`valued`), navn som bærer glidere (`carried`, `k := f(x)`) og `$n` (`traces`, #193).
/// To funksjoner med samme glider (`g(x) := f(x) + 1`) teller som én (review S20b F1). Inne i et
/// `Bytt` teller ikke gliderne byttet setter tall for (review S20b F2, #194), og et bytte som ikke
/// er på formen navn = verdi, kan bytte hva som helst og teller ikke. Den andre verdien sier om
/// gliderne ikke kan skilles: ett navn eller én `$n` alene bærer begge, eller en av dem står inne
/// i et `Bytt` (review S38 F2). Den tredje er de skjulte gliderne med navnet.
pub(super) fn shared_slider(
    asked: &Expr,
    valued: &BTreeMap<String, (Definition, BTreeSet<String>)>,
    carried: &BTreeMap<String, Carried>,
    traces: &[Arc<Trace>],
) -> Vec<(String, bool, BTreeSet<String>)> {
    fn base(h: &str) -> &str {
        h.rsplit_once("_r").map_or(h, |(base, _)| base)
    }
    struct Walk<'a> {
        valued: &'a BTreeMap<String, (Definition, BTreeSet<String>)>,
        carried: &'a BTreeMap<String, Carried>,
        traces: &'a [Arc<Trace>],
        /// De skjulte gliderne hver kilde bærer, og om kilden står inne i et `Bytt`.
        sources: Vec<(BTreeSet<&'a str>, bool)>,
    }
    impl<'a> Walk<'a> {
        fn add(&mut self, hidden: impl Iterator<Item = &'a String>, swapped: &BTreeSet<String>) {
            let kept: BTreeSet<&str> =
                hidden.map(String::as_str).filter(|h| !swapped.contains(base(h))).collect();
            if !kept.is_empty() {
                self.sources.push((kept, !swapped.is_empty()));
            }
        }
        fn name(&mut self, n: &str, swapped: &BTreeSet<String>) {
            let n = n.trim_end_matches('\'');
            if let Some((_, h)) = self.valued.get(n) {
                self.add(h.iter(), swapped);
            } else if let Some(c) = self.carried.get(n) {
                self.add(c.hidden.values().flatten(), swapped);
            }
        }
        fn walk(&mut self, e: &Expr, swapped: &BTreeSet<String>) {
            match e {
                Expr::Symbol(n) => match placeholder(n) {
                    Some(row) => {
                        let traces = self.traces;
                        if let Some(t) = row.checked_sub(1).and_then(|i| traces.get(i)) {
                            self.add(t.carried.hidden.values().flatten(), swapped);
                        }
                    }
                    None => self.name(n, swapped),
                },
                Expr::Call { name, args } if super::source::is_substitute(name) => {
                    if slider_substitute(e, &BTreeSet::new()) {
                        return;
                    }
                    let mut inner = swapped.clone();
                    inner.extend(carried::substituted(args).iter().map(|n| n.replace('_', "")));
                    if let Some((first, rest)) = args.split_first() {
                        self.walk(first, &inner);
                        rest.iter().for_each(|a| self.walk(a, swapped));
                    }
                }
                Expr::Call { name, args } => {
                    self.name(name, swapped);
                    args.iter().for_each(|a| self.walk(a, swapped));
                }
                other => other.children().into_iter().for_each(|c| self.walk(c, swapped)),
            }
        }
    }
    let mut walk = Walk { valued, carried, traces, sources: Vec::new() };
    walk.walk(asked, &BTreeSet::new());
    let mut seen: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for h in walk.sources.iter().flat_map(|(s, _)| s) {
        seen.entry(base(h)).or_default().insert(h);
    }
    seen.into_iter()
        .filter(|(_, h)| h.len() > 1)
        .map(|(name, hidden)| {
            let inseparable = walk.sources.iter().any(|(s, inside)| {
                let here = s.iter().filter(|h| base(h) == name).count();
                here > 1 || (*inside && here > 0)
            });
            (name.to_owned(), inseparable, hidden.into_iter().map(str::to_owned).collect())
        })
        .collect()
}
