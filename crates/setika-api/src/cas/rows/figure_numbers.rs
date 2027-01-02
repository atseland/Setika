//! Tallene en figur trenger, når bare CAS-en kan regne dem ut (`Sirkel(P, s)` med
//! `s := Integral(x; x, 0, 2)`, `RegulærMangekant(A, B, Snitt(4, 6))`): figuren får svaret
//! (#255). Radene, feltene og verktøyene leser tallene her, så de gir samme figur. Eier ikke
//! hva raden defineres med ellers (`source`), eller feltene (`field`).

use super::alone::{Question, alone};
use super::reading::free_names;
use super::references::rewrite;
use super::surface::names_in;
use crate::cas::engine::{self, Definitions, SymbolicCas};
use setika_expr::commands::{self, Op};
use setika_expr::{BinaryOp, EmptyEnv, Expr, Number, Piece, eval_f64};
use setika_geo::{Construction, GeoError, ObjectKind, angles, symbolic};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};

thread_local! {
    /// Svarene, etter uttrykket og definisjonene det leser: kilden til en rad regnes ofte.
    static KNOWN: RefCell<HashMap<String, Option<Expr>>> = RefCell::default();
}

/// Så mange svar huskes før hukommelsen tømmes.
const REMEMBERED: usize = 500;

/// Tallet CAS-en gir for `expr`, i en form figuren kan regne ut. Funksjonene i figuren står med
/// definisjonen sin, og gliderne med navnet, så figuren følger dem. `None` når svaret ikke er et
/// tall. Et navn uten verdi står i svaret (`a^2/2`), så figuren kan be om det.
pub(super) fn number_from_cas(c: &Construction, expr: &Expr) -> Option<Expr> {
    number(c, expr, c.degrees())
}

/// Se [`number_from_cas`]. `degrees`: vinklene i `expr` står i grader, som eleven skrev dem.
fn number(c: &Construction, expr: &Expr, degrees: bool) -> Option<Expr> {
    let answer = remembered(c, expr, &functions(c, expr), degrees);
    // Et svar med `x`, eller et som har mistet et krav om `x` (`Forenkle(x/x)`), er en graf, ikke et
    // tall: figuren regner kommandoen ut selv og beholder kravene
    // (`Skjæring(Forenkle((x^2-4)/(x-2)), 4)`).
    let graph = |number: &Expr| {
        number.free_symbols().contains("x")
            || free_names(expr).contains("x")
                && loses_by_command(expr, &["x".to_owned()], &functions(c, expr))
    };
    let answer = answer.filter(|number| !graph(number));
    answer.filter(|number| match c.eval(number) {
        Ok(_) => true,
        Err(e) => {
            matches!(e, GeoError::UnknownName(_))
                && !read_by(number).iter().any(|name| computed_by_cas(c, name))
        }
    })
}

/// [`answer`], husket etter uttrykket og definisjonene det leser.
fn remembered(
    c: &Construction,
    expr: &Expr,
    definitions: &Definitions,
    degrees: bool,
) -> Option<Expr> {
    let mut read: Vec<_> = definitions.iter().map(|(n, d)| format!("{n}={d:?}")).collect();
    read.sort();
    let key = format!("{}|{expr:?}|{}|{degrees}", c.degrees(), read.join("|"));
    let known = KNOWN.with_borrow(|known| known.get(&key).cloned());
    known.unwrap_or_else(|| {
        let answer = answer(c, expr, definitions, degrees);
        KNOWN.with_borrow_mut(|known| {
            if known.len() >= REMEMBERED {
                known.clear();
            }
            known.insert(key, answer.clone());
        });
        answer
    })
}

fn answer(c: &Construction, expr: &Expr, definitions: &Definitions, degrees: bool) -> Option<Expr> {
    let asked = if degrees { angles::radian_form(expr) } else { expr.clone() };
    let question = Question { text: "", written: expr, asked: &asked, angle: false };
    let cas = SymbolicCas::default();
    alone(&question, c, &cas, definitions, &|_| false, &|_| false).ok().map(|found| found.read)
}

/// Svaret raden `written` viser, når forenklingen tok bort et krav. `$n` i en figur er svaret, uten
/// skjulte krav, som i regning (D345): `g(x) := $1` med `x^2/x` på rad 1 er `x`, uten hull. En likning
/// og en definisjon viser kravet selv. `None` når raden kan brukes slik den er skrevet.
pub(super) fn answer_without_demands(c: &Construction, written: &Expr) -> Option<Expr> {
    let stands = match written {
        Expr::Binary { op, .. } => matches!(op, BinaryOp::And | BinaryOp::Or),
        Expr::Unary { .. } | Expr::Call { .. } => false,
        _ => true,
    };
    let variables: Vec<String> = written.free_symbols().into_iter().collect();
    if stands || variables.is_empty() || holds_figure(written) {
        return None;
    }
    let definitions = functions(c, written);
    let answer = remembered(c, written, &definitions, c.degrees())?;
    let radians = |e: &Expr| if c.degrees() { angles::radian_form(e) } else { e.clone() };
    let asked = radians(written);
    let whole = symbolic::without_rewrites(&engine::inserted(&asked, &definitions));
    let lost = !setika_cas::has_conditions(&answer)
        && (!setika_cas::lost_conditions(&whole, &radians(&answer), None).is_empty()
            || loses_by_command(&asked, &variables, &definitions));
    lost.then_some(answer)
}

/// Står det en kommando i uttrykket `e` som har mistet et krav om `variables`?
fn loses_by_command(e: &Expr, variables: &[String], definitions: &Definitions) -> bool {
    let own = [Piece::plain(e.clone())];
    engine::command_loses_domain(Some(variables), &own, &own, definitions)
}

fn holds_figure(e: &Expr) -> bool {
    is_figure(e) || e.children().into_iter().any(holds_figure)
}

/// Navnene og funksjonene `e` leser, uten variabelen en kommando får oppgitt: `k` i `Sum(k; k, 1, 3)`
/// er ikke objektet `k`.
fn read_by(e: &Expr) -> BTreeSet<String> {
    let free = free_names(e);
    let own: BTreeSet<String> = e.free_symbols().difference(&free).cloned().collect();
    names_in(e).into_iter().filter(|n| !own.contains(n)).collect()
}

/// Funksjonene i figuren `expr` leser, også gjennom hverandre og som derivert (`f'(2)`).
pub(super) fn functions(c: &Construction, expr: &Expr) -> Definitions {
    let mut found = BTreeSet::new();
    let mut todo: Vec<String> = read_by(expr).into_iter().collect();
    while let Some(name) = todo.pop() {
        let Some(id) = c.find(name.trim_end_matches('\'')) else { continue };
        let function = c.get(id).is_some_and(|o| o.kind == ObjectKind::Function);
        if function && found.insert(id) {
            todo.extend(c.definition_expr(id).iter().flat_map(read_by));
        }
    }
    engine::definitions_of(c, found.iter().filter_map(|id| c.get(*id)))
}

/// Definisjonen `source`, med tallene figurene i den ikke kan regne ut selv, satt inn. En funksjon
/// eller et uttrykk står som det er: der regner figuren og svaret med det som er skrevet.
pub(super) fn with_numbers(source: Expr, c: &Construction) -> Expr {
    rewrite(&source, &|e| is_figure(e).then(|| numbers_in(e, c, c.degrees())))
}

/// Uttrykket raden regner med (vinklene i radianer), med de samme tallene i figurene som er skrevet
/// inne i det: `Areal(Sirkel(A, Integral(x; x, 0, 2)))`.
pub(super) fn with_numbers_inside(full: Expr, c: &Construction) -> Expr {
    if is_figure(full.assigned_value().unwrap_or(&full)) {
        return full;
    }
    rewrite(&full, &|e| is_figure(e).then(|| numbers_in(e, c, false)))
}

/// Lager uttrykket en figur?
fn is_figure(e: &Expr) -> bool {
    let Expr::Call { name, .. } = e else { return false };
    // `Areal` og `Lengde` finnes også som objekter, men måler det som står i dem.
    commands::named(name).any(|r| matches!(r.op, Op::Construction { .. } | Op::Space(_)))
        && commands::named(name).all(|r| r.owner() != commands::Owner::Measure)
}

/// Figuren `e` med tallene i argumentene.
fn numbers_in(e: &Expr, c: &Construction, degrees: bool) -> Expr {
    let Expr::Call { name, args } = e else { return e.clone() };
    let value = |e: &Expr| {
        let Expr::Call { name, .. } = e else { return None };
        if !computed_by_cas(c, name) || eval_f64(e, &EmptyEnv).is_ok() {
            return None;
        }
        // Et tall som henger på figuren, følger den selv når den kan regne det ut.
        let own = read_by(e).iter().any(|n| c.find(n).is_some()) && c.eval(e).is_ok();
        (!own).then(|| number(c, e, degrees)).flatten()
    };
    Expr::call(name.clone(), args.iter().map(|a| rewrite(a, &value)).collect())
}

/// `e` med fordelingene som tall, regnet i figuren: motoren kjenner dem ikke, og med en glider i
/// seg (`Binomisk(3, p, 1)`) står de som kall i definisjonen.
pub(super) fn distributions(e: Expr, c: &Construction) -> Expr {
    rewrite(&e, &|e| match e {
        Expr::Call { name, .. } if is_distribution(name) => {
            Number::decimal(c.eval(e).ok()?).map(Expr::Number)
        }
        _ => None,
    })
}

/// Leser `e` en fordeling?
pub(super) fn has_distribution(e: &Expr) -> bool {
    matches!(e, Expr::Call { name, .. } if is_distribution(name))
        || e.children().into_iter().any(has_distribution)
}

fn is_distribution(name: &str) -> bool {
    commands::named(name).any(|r| matches!(r.op, Op::Distribution { .. }))
}

/// Er `name` en kommando som gir et tall uten å lese figuren (`Integral`, `Snitt`, `Binomisk`), eller
/// en derivert (`f'`)?
fn computed_by_cas(c: &Construction, name: &str) -> bool {
    commands::named(name)
        .any(|r| matches!(r.op, Op::Cas(_) | Op::List(_) | Op::Distribution { .. }))
        || name.ends_with('\'') && c.find(name.trim_end_matches('\'')).is_some()
}
