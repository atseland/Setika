//! Oppsummeringer av flere ledd, eksakt: `Sum`, `Produkt`, `Min`, `Maks`, `Snitt`, `Median`,
//! `Kvartil1`, `Kvartil3`, `Variasjonsbredde`, `Varians`, `Standardavvik` (og P-variantene) og `Antall`.
//!
//! Dette er den ene eksakte regnemåten. Listekommandoene, den symbolske motorens rekkeutvidelse
//! og alle navn som skrives på flere måter (`Maks`, `max`, `Max`) kommer hit; flyttallsversjonen
//! er [`setika_num::summarize`], og plassene medianen og kvartilene leses fra er felles
//! ([`setika_num::median_places`], [`setika_num::quartile_halves`]).

use std::cmp::Ordering;

use setika_expr::commands::ListOp;
use setika_expr::{BinaryOp, Expr, msg};

use crate::convert;
use crate::enclosure::{self, Enclosed};
use crate::error::{CasError, Result, invalid, unsupported};
use crate::long_sum::{EXACT_TERMS, longest_chain};
use crate::node;
use crate::simplify::{sign_proven, simplify};

/// Et balansert tre, så lange summer ikke gir dype uttrykk.
pub fn balanced(op: BinaryOp, mut terms: Vec<Expr>) -> Option<Expr> {
    while terms.len() > 1 {
        let mut next = Vec::with_capacity(terms.len().div_ceil(2));
        let mut rest = terms.into_iter();
        while let Some(a) = rest.next() {
            next.push(match rest.next() {
                Some(b) => Expr::binary(op, a, b),
                None => a,
            });
        }
        terms = next;
    }
    terms.pop()
}

/// `items` i stigende rekkefølge etter nøklene: tallverdien og det eksakte uttrykket, først den
/// første nøkkelen, så den neste (koordinatene til et punkt). Flyttall skiller ikke alltid to
/// eksakte tall som ligger tett (`2^53` og `2^53 + 1`), så naboer som er like eller nesten like som
/// flyttall, ordnes eksakt ([`compare`]). Kan rekkefølgen ikke avgjøres, er svaret en feil (#209):
/// da ville `Variasjonsbredde` kunnet bli negativ. Innsettingen er lineær når flyttallene alt står
/// riktig.
pub fn sort_exact<T>(items: Vec<(Vec<(f64, Expr)>, T)>) -> Result<Vec<T>> {
    let mut sorted = items;
    sorted.sort_by(|a, b| {
        let pairs = a.0.iter().zip(&b.0);
        pairs.fold(Ordering::Equal, |o, (p, q)| o.then_with(|| p.0.total_cmp(&q.0)))
    });
    for i in 1..sorted.len() {
        let mut k = i;
        while k > 0 && less(&sorted[k].0, &sorted[k - 1].0)? {
            sorted.swap(k, k - 1);
            k -= 1;
        }
    }
    Ok(sorted.into_iter().map(|(_, item)| item).collect())
}

fn less(a: &[(f64, Expr)], b: &[(f64, Expr)]) -> Result<bool> {
    for (p, q) in a.iter().zip(b) {
        match compare(p, q) {
            Some(Ordering::Equal) => {}
            Some(order) => return Ok(order == Ordering::Less),
            None => return unsupported(msg!("list.orderUndecided")),
        }
    }
    Ok(false)
}

/// Rekkefølgen på tallinja: flyttallene når de er klart ulike, ellers fortegnet til den eksakte
/// differansen eller verdiene med mange siffer. `None` når den ikke kan avgjøres. Står det et navn igjen i uttrykket (`x(A)` der
/// `A` er et punkt i figuren), er flyttallet verdien, og det avgjør.
fn compare(a: &(f64, Expr), b: &(f64, Expr)) -> Option<Ordering> {
    let rough = a.0.total_cmp(&b.0);
    if a.1 == b.1 {
        return Some(Ordering::Equal);
    }
    if (a.0 - b.0).abs() > 1e-10 * a.0.abs().max(1.0) {
        return Some(rough);
    }
    if [a, b].iter().any(|(_, e)| !e.free_symbols().is_empty()) {
        return Some(rough);
    }
    exact_order(&a.1, &b.1)
}

/// Rekkefølgen på to konstante uttrykk, også når flyttall ikke skiller dem: fortegnet til den
/// eksakte differansen, ellers verdiene med mange siffer ([`enclosure::compare`]). `None` når den
/// ikke kan avgjøres.
pub fn exact_order(a: &Expr, b: &Expr) -> Option<Ordering> {
    let (p, q) = (convert::from_expr(a).ok()?, convert::from_expr(b).ok()?);
    let difference = simplify(&node::sub(p.clone(), q.clone())).ok()?;
    if let Some(sign) = sign_proven(&difference) {
        return Some(sign.cmp(&0));
    }
    enclosure::compare(&p, &q)
}

/// Oppsummeringen `op` av `items` som et forenklet, eksakt uttrykk. `values` er tallverdien til
/// hvert ledd (like mange som leddene); de brukes bare til rekkefølgen for `Min`, `Maks`, `Median`,
/// kvartilene og `Variasjonsbredde` ([`sort_exact`]). Kaller må ha sjekket at alle leddene er tall.
pub fn reduce(op: ListOp, items: &[Expr], values: &[f64]) -> Result<Expr> {
    let n = items.len();
    if op == ListOp::Count {
        return Ok(Expr::int(n as i64));
    }
    let needed = match op {
        ListOp::Sum | ListOp::Product => 0,
        ListOp::DeviationSample | ListOp::VarianceSample => 2,
        _ => 1,
    };
    if n < needed {
        return invalid(msg!("list.tooFew"));
    }
    let add = |v: Vec<Expr>| balanced(BinaryOp::Add, v).unwrap_or_else(|| Expr::int(0));
    let over = |e: Expr, d: usize| Expr::binary(BinaryOp::Div, e, Expr::int(d as i64));
    let mean = || over(add(items.to_vec()), n);
    let order = || {
        sort_exact(
            values.iter().zip(items).map(|(v, e)| (vec![(*v, e.clone())], e.clone())).collect(),
        )
    };
    // Medianen av `count` ledd fra plass `from` i den sorterte rekken.
    let median_of =
        |sorted: &[Expr], from: usize, count: usize| match setika_num::median_places(from, count) {
            (k, None) => sorted[k].clone(),
            (k, Some(l)) => over(add(vec![sorted[k].clone(), sorted[l].clone()]), 2),
        };
    // Variansen der `middle` er gjennomsnittet.
    let variance = |middle: &Expr| -> Expr {
        let squares = items
            .iter()
            .map(|x| {
                let d = Expr::binary(BinaryOp::Sub, x.clone(), middle.clone());
                Expr::binary(BinaryOp::Pow, d, Expr::int(2))
            })
            .collect();
        let sample = matches!(op, ListOp::VarianceSample | ListOp::DeviationSample);
        over(add(squares), if sample { n - 1 } else { n })
    };
    let root = |e: Expr| Expr::call("sqrt", vec![e]);
    if matches!(
        op,
        ListOp::Variance | ListOp::VarianceSample | ListOp::Deviation | ListOp::DeviationSample
    ) {
        let whole = |v: Expr| match op {
            ListOp::Deviation | ListOp::DeviationSample => root(v),
            _ => v,
        };
        let exact = crate::simplify(&mean()).and_then(|middle| {
            // Kvadratene får et ledd for hvert par av leddene i gjennomsnittet.
            if longest_chain(&middle).pow(2) > 2 * EXACT_TERMS {
                return Err(CasError::TooLarge);
            }
            let spread = variance(&middle);
            let direct = crate::simplify(&whole(spread.clone()));
            if n > FEW {
                return direct;
            }
            // `√2` og `√3` har avviket `(√3 - √2)/2`, som bare finnes før kvadratene er ganget ut;
            // ellers er den utgangne variansen kortest under rottegnet.
            let steps = crate::simplify(&whole(crate::simplify(&spread)?))?;
            Ok(direct.ok().filter(|d| nodes(d) <= nodes(&steps)).unwrap_or(steps))
        });
        let exact =
            exact.and_then(|e| if nodes(&e) > LONGEST { Err(CasError::TooLarge) } else { Ok(e) });
        return short_or_decimal(exact, || {
            let middle = Enclosed::single(&mean(), &|_| None)?;
            let spread = whole(variance(&Expr::symbol(MEAN)));
            Enclosed::single(&spread, &|_| Some(middle.clone()))
        });
    }
    let exact = match op {
        ListOp::Sum => add(items.to_vec()),
        ListOp::Product => balanced(BinaryOp::Mul, items.to_vec()).unwrap_or(Expr::int(1)),
        ListOp::Min => order()?.swap_remove(0),
        ListOp::Max => order()?.swap_remove(n - 1),
        ListOp::Range => {
            let sorted = order()?;
            Expr::binary(BinaryOp::Sub, sorted[n - 1].clone(), sorted[0].clone())
        }
        ListOp::Mean => mean(),
        ListOp::Median => median_of(&order()?, 0, n),
        ListOp::Quartile1 | ListOp::Quartile3 => {
            let sorted = order()?;
            if n == 1 {
                sorted[0].clone()
            } else {
                let (lower, upper) = setika_num::quartile_halves(n);
                let (from, count) = if op == ListOp::Quartile1 { lower } else { upper };
                median_of(&sorted, from, count)
            }
        }
        _ => return invalid(msg!("list.notSummary")),
    };
    short_or_decimal(crate::simplify(&exact), || Enclosed::single(&exact, &|_| None))
}

/// Flest tall variansen ganges ut for: med flere ledd enn dette blir svaret uansett desimaltall.
const FEW: usize = 13;
/// Flest deler et eksakt avvik kan ha.
const LONGEST: usize = 1_000;

fn nodes(e: &Expr) -> usize {
    1 + e.children().into_iter().map(nodes).sum::<usize>()
}

/// Gjennomsnittet i uttrykket for variansen.
const MEAN: &str = "\u{1}snitt";

/// Et eksakt svar med flere ledd eller faktorer enn noen kan lese, eller som er for stort til å
/// regnes ut, blir et desimaltall, som i en lang sum ([`crate::LongSum`]). Lar `value` seg ikke regne
/// ut (en ukjent i leddene), står det eksakte svaret eller feilen.
fn short_or_decimal(exact: Result<Expr>, value: impl Fn() -> Option<Enclosed>) -> Result<Expr> {
    let long = match &exact {
        Ok(e) => longest_chain(e) > EXACT_TERMS,
        Err(e) => matches!(e, CasError::TooLarge),
    };
    match long.then(value).flatten().map(|v| v.number()) {
        Some(Ok(number)) => Ok(number),
        _ => exact,
    }
}
