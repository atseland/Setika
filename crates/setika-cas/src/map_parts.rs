//! Bruker en omskriving på hver algebraisk del av et uttrykk (likninger, lister, grener med
//! `Når`, definisjoner), med reglene for betingelser som er blitt tallutsagn.

use setika_expr::msg;
use setika_expr::{BinaryOp, EmptyEnv, Expr, Piece, eval_f64};

use crate::angle;
use crate::condition::{self, ALL};
use crate::convert;
use crate::decide;
use crate::error::{self, Result};
use crate::matrix;
use crate::node::Node;

/// Bruk `f` på hver algebraisk del av likninger, ulikheter, lister og definisjoner.
pub(crate) fn map_parts(expr: &Expr, f: &dyn Fn(Node) -> Result<Expr>) -> Result<Expr> {
    let go = |e: &Expr| map_parts(e, f);
    let all = |v: &[Expr]| v.iter().map(go).collect::<Result<Vec<_>>>();
    if let Some(v) = expr.vector_items() {
        return Ok(Expr::vector(all(v)?));
    }
    Ok(match expr {
        Expr::Equation { lhs, rhs } => Expr::equation(go(lhs)?, go(rhs)?),
        Expr::Relation { op, lhs, rhs } => Expr::relation(*op, go(lhs)?, go(rhs)?),
        Expr::Binary { op: op @ (BinaryOp::And | BinaryOp::Or), lhs, rhs } => {
            Expr::binary(*op, go(lhs)?, go(rhs)?)
        }
        // En gren med en betingelse som er blitt et usant tallutsagn (etter `Bytt`), faller bort.
        // Betingelsene avgjøres før verdien regnes ut: i `x = -1/a når a ≠ 0` med a = 0 er
        // verdien ikke definert, men grenen gjelder ikke (runde 2: L2-C-6).
        // En gren `{} når a = 0` som gjelder, er ingen løsning. Andre mengder står som de er: et
        // løsningspar i et system er `{{x = …, y = …}}`.
        // Faller alle grenene bort fordi et `≠`-vilkår er usant, er verdien utenfor formelen,
        // ikke uten løsning: `x = (…)/k når k ≠ 0` med k = 0 (T4-C-1). Da gir raden en feil, med
        // mindre en gren `{} når …` gjelder.
        Expr::List(v) => {
            let mut out = Vec::with_capacity(v.len());
            let mut outside = None;
            let mut empty = false;
            for e in v {
                let mapped = match excluded(e, f) {
                    true => None,
                    false => match go(e)? {
                        Expr::List(items) if is_when(e) && items.is_empty() => {
                            empty = true;
                            None
                        }
                        mapped => (!never(&mapped)).then_some(mapped),
                    },
                };
                match mapped {
                    Some(mapped) => out.push(mapped),
                    None if outside.is_none() => outside = false_unequal(e, f),
                    None => {}
                }
            }
            if let (true, false, Some(condition)) = (out.is_empty(), empty, outside) {
                return error::invalid(msg!(
                    "cas.formulaNotValid",
                    condition = condition::condition_text(&condition, false)
                ));
            }
            Expr::List(out)
        }
        Expr::Tuple(v) => Expr::Tuple(all(v)?),
        Expr::Interval { start, end, start_closed, end_closed } => Expr::Interval {
            start: Box::new(go(start)?),
            end: Box::new(go(end)?),
            start_closed: *start_closed,
            end_closed: *end_closed,
        },
        Expr::Assign { name, params, pieces } => Expr::Assign {
            name: name.clone(),
            params: params.clone(),
            pieces: pieces
                .iter()
                .map(|p| Ok(Piece::new(go(&p.value)?, p.condition.clone())))
                .collect::<Result<_>>()?,
        },
        Expr::Text(_) => expr.clone(),
        Expr::Call { name, .. } if name == ALL => expr.clone(),
        Expr::Call { name, args } if name == condition::WHEN => {
            let mut out = Vec::with_capacity(args.len());
            for (i, a) in args.iter().enumerate() {
                match a {
                    Expr::Call { name, .. } if i > 0 && name == angle::DEGREES => {
                        out.push(a.clone());
                    }
                    Expr::Call { name, args } if i > 0 && name == angle::INTEGER => {
                        let inner = all(args)?;
                        // Et tall satt inn for heltallsparameteren velger ett medlem av familien.
                        match inner.as_slice() {
                            [k] if k.free_symbols().is_empty() => {
                                if !eval_f64(k, &EmptyEnv).is_ok_and(|v| v.fract() == 0.0) {
                                    return error::invalid(msg!("cas.periodInteger"));
                                }
                            }
                            _ => out.push(Expr::call(name.clone(), inner)),
                        }
                    }
                    _ => {
                        let c = go(a)?;
                        // Betingelser som er blitt tallutsagn som stemmer, faller bort. Avgjort
                        // eksakt: `10^17 ≥ 10^17 + 1` er sant i flyttall.
                        if i == 0 || decide(&c) != Some(true) {
                            out.push(c);
                        }
                    }
                }
            }
            if out.len() == 1 { out.remove(0) } else { Expr::call(name.clone(), out) }
        }
        // En linje med ukjente tall (`Linje((1, 0, 0), [1, a, 0])`, fra `(1, 0, 0) + t*[1, a, 0]`)
        // kan ikke tegnes, men er et svar senere rader kan regne med (E61 (10)). I planet er den
        // likningen `y = …`, som linjer gjennom tall.
        Expr::Call { name, args } if written_line(name, args) => {
            // `Linje(P, v)` i planet går gjennom `P + v`.
            let through = match (&args[0], args[1].vector_items()) {
                (Expr::Tuple(p), Some(v)) if p.len() == 2 => Expr::Tuple(
                    p.iter()
                        .zip(v)
                        .map(|(a, b)| Expr::binary(BinaryOp::Add, a.clone(), b.clone()))
                        .collect(),
                ),
                _ => args[1].clone(),
            };
            let line = match crate::space_exact::plane_line(&args[0], &through)? {
                Some(equation) => go(&equation)?,
                None => Expr::call(name.clone(), all(args)?),
            };
            // Kan retningen bli nullvektoren, gjelder linjen bare med vilkåret (R3).
            let direction = crate::space_exact::written_direction(&args[0], &args[1]);
            match direction.map(|v| crate::space_exact::direction_condition(&v)).transpose()? {
                Some(Some(c)) => Expr::call(condition::WHEN, vec![line, c]),
                _ => line,
            }
        }
        // Et svar med vilkår regnet videre (`Avstand((0, 0), l) + 1` med `l: x = 1 når a ≠ 0`):
        // verdien regnes uten vilkårene, og de følger med svaret (E61 (12)).
        // `Når`-grenen regner verdien, så den regnes én gang (C4).
        other if has_inner_when(other) => {
            let mut conditions = Vec::new();
            let mut args = vec![without_when(other, &mut conditions)?];
            args.extend(conditions);
            go(&Expr::call(condition::WHEN, args))?
        }
        other if matrix::involves(other) => matrix::apply(other, f)?,
        other => f(convert::from_expr(other)?)?,
    })
}

/// `Linje(P, Q)` eller `Linje(P, v)` med punkter og vektorer skrevet rett ut, med ukjente tall.
/// En linje av bare tall er figurens: den tegnes og svarer der.
fn written_line(name: &str, args: &[Expr]) -> bool {
    use setika_expr::commands::{self, Op, SpaceOp};
    let size = |e: &Expr| match e {
        Expr::Tuple(v) => Some(v.len()),
        other => other.vector_items().map(<[Expr]>::len),
    };
    commands::named(name).any(|c| c.op == Op::Space(SpaceOp::Line))
        && matches!(args, [Expr::Tuple(p), q] if matches!(p.len(), 2 | 3) && size(q) == Some(p.len()))
        && args.iter().any(|a| !a.free_symbols().is_empty())
}

/// `Når(verdi, betingelser)` der en betingelse er et tallutsagn som ikke stemmer, som
/// `x = 2i når −16 ≥ 0` etter `Bytt(…; k = 0)` (L2-C-6). Avgjort eksakt: flyttall ville slettet
/// grenen i `a ≠ 10^12` med `a = 10^12 + 1`.
fn never(e: &Expr) -> bool {
    let Expr::Call { name, args } = e else { return false };
    name == condition::WHEN && args.iter().skip(1).any(|c| decide(c) == Some(false))
}

/// `Når(verdi, betingelser)` der en av betingelsene blir et usant tallutsagn med `f`. Verdien
/// regnes ikke ut. Lar en betingelse seg ikke regne ut, avgjør resten som før.
fn excluded(e: &Expr, f: &dyn Fn(Node) -> Result<Expr>) -> bool {
    let Expr::Call { args, .. } = e else { return false };
    is_when(e) && args.iter().skip(1).any(|c| {
        !matches!(c, Expr::Call { name, .. } if name == angle::DEGREES || name == angle::INTEGER)
            && map_parts(c, f).is_ok_and(|c| decide(&c) == Some(false))
    })
}

/// Det første `≠`-vilkåret i grenen `Når(verdi, betingelser)` som blir usant med `f`, slik det
/// står skrevet (`k ≠ 0`).
fn false_unequal(e: &Expr, f: &dyn Fn(Node) -> Result<Expr>) -> Option<Expr> {
    fn parts<'a>(c: &'a Expr, out: &mut Vec<&'a Expr>) {
        match c {
            Expr::Binary { op: BinaryOp::And, lhs, rhs } => {
                parts(lhs, out);
                parts(rhs, out);
            }
            other => out.push(other),
        }
    }
    let Expr::Call { args, .. } = e else { return None };
    if !is_when(e) {
        return None;
    }
    let mut all = Vec::new();
    for c in args.iter().skip(1) {
        parts(c, &mut all);
    }
    all.into_iter()
        .find(|c| {
            matches!(c, Expr::Relation { op: setika_expr::RelOp::Ne, .. })
                && map_parts(c, f).is_ok_and(|c| decide(&c) == Some(false))
        })
        .cloned()
}

fn is_when(e: &Expr) -> bool {
    matches!(e, Expr::Call { name, .. } if name == condition::WHEN)
}

/// Delene av et regneuttrykk vilkår kan løftes ut av: regneoperasjoner og funksjoner, ikke
/// kommandoer (de tar vilkårene selv, som `Avstand` med en linje med vilkår) eller logikk.
fn arithmetic_parts(e: &Expr) -> Vec<&Expr> {
    match e {
        Expr::Unary { expr, .. } => vec![expr],
        Expr::Binary { op, lhs, rhs } if !matches!(op, BinaryOp::And | BinaryOp::Or) => {
            vec![lhs, rhs]
        }
        Expr::Call { name, args } if !crate::command::is_command(name) => args.iter().collect(),
        _ => Vec::new(),
    }
}

/// Står `Når(verdi, vilkår …)` inne i et regneuttrykk (ikke ytterst)?
fn has_inner_when(e: &Expr) -> bool {
    fn inside(e: &Expr) -> bool {
        is_when(e) || arithmetic_parts(e).into_iter().any(inside)
    }
    !is_when(e) && arithmetic_parts(e).into_iter().any(inside)
}

/// `e` med hver `Når(verdi, vilkår …)` i regneuttrykket byttet med verdien; vilkårene samles i
/// `conditions`, hvert én gang. `Når()` uten verdi er ingen verdi med vilkår (C5).
fn without_when(e: &Expr, conditions: &mut Vec<Expr>) -> Result<Expr> {
    if let Expr::Call { name, args } = e
        && name == condition::WHEN
    {
        let Some((value, given)) = args.split_first() else {
            return error::invalid(msg!("cas.unknownCommand", name = condition::WHEN));
        };
        for c in given {
            if !conditions.contains(c) {
                conditions.push(c.clone());
            }
        }
        return without_when(value, conditions);
    }
    Ok(match e {
        Expr::Unary { op, expr } => {
            Expr::Unary { op: *op, expr: Box::new(without_when(expr, conditions)?) }
        }
        Expr::Binary { op, lhs, rhs } if !matches!(op, BinaryOp::And | BinaryOp::Or) => {
            Expr::binary(*op, without_when(lhs, conditions)?, without_when(rhs, conditions)?)
        }
        Expr::Call { name, args } if !crate::command::is_command(name) => Expr::call(
            name.clone(),
            args.iter().map(|a| without_when(a, conditions)).collect::<Result<_>>()?,
        ),
        other => other.clone(),
    })
}
