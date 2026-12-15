//! Topp-, bunn- og vendepunkter for en funksjon med parametre (`a x² - 4a x`, `a x e^(-k x)`).
//!
//! Alt regnes symbolsk, uten tallverdier for parametrene. Svaret gjelder generelt, det vil si for
//! parametre som ikke gjør funksjonen konstant eller degenerert (`a ≠ 0`); motoren legger ikke
//! betingelser i svaret. Avhenger svaret av fortegnet til en parameter, eller lar
//! definisjonsmengden seg ikke avgjøre uten tall, gir vi en feilkode i stedet for å gjette.

use num_integer::Integer;
use skolecas_expr::Expr;
use skolecas_expr::msg;

use super::{PointKind, point_with};
use crate::calculus;
use crate::condition::Assumptions;
use crate::constraint::Constraint;
use crate::convert;
use crate::error::{Result, invalid, unsupported};
use crate::node::Node;
use crate::sign;
use crate::simplify::simplify;
use crate::solve::{self, Domain, Root};

/// Høyeste orden på den deriverte som brukes til å avgjøre typen på et punkt.
const MAX_ORDER: u32 = 8;

/// Har funksjonen andre frie symboler enn variabelen?
pub(crate) fn applies(f: &Node, var: &str) -> bool {
    f.symbols().iter().any(|s| s != var)
}

/// Parameterne, adskilt med komma, til meldingene.
fn names(f: &Node, var: &str) -> String {
    let all: Vec<String> = f.symbols().into_iter().filter(|s| s != var).collect();
    all.join(", ")
}

fn has_parameter(n: &Node, var: &str) -> bool {
    n.symbols().iter().any(|s| s != var)
}

/// Nullpunktene til den deriverte av orden `order`, i generelt tilfelle.
fn zeros(
    f: &Node,
    var: &str,
    order: u32,
    restricted: bool,
    domain: &[Constraint],
) -> Result<Option<(Node, Vec<Root>)>> {
    // `abs` og en brøkpotens av `x` (`x^(2/3)`) kan ha spisser og et begrenset definisjonsområde, og
    // de finner ikke den numeriske analysen uten tall.
    let kinked = |m: &Node| match m {
        Node::Func(name, _) => name == "abs",
        Node::Pow(base, exp) => {
            base.depends_on(var) && matches!(&**exp, Node::Num(q) if !q.is_integer())
        }
        _ => false,
    };
    if restricted || f.any(&kinked) {
        return unsupported(msg!("cas.parameterDomain", names = names(f, var)));
    }
    let f = simplify(f)?;
    let d = calculus::derivative(&f, var, order)?;
    if d.is_zero() {
        return Ok(None);
    }
    let roots = solve::equation(&convert::to_expr(&d)?, var, Domain::Real)?;
    if roots.all {
        return invalid(msg!("cas.zeroEverywhere"));
    }
    let list = roots.list;
    if list.iter().any(|r| r.param.is_some()) {
        return unsupported(msg!("cas.infinitelyManyPoints"));
    }
    let assumed = Assumptions::new();
    for r in &list {
        // Om løsningen finnes, kan avhenge av fortegnet til en parameter.
        let conditional = !r.conditions.is_empty()
            || r.value.any(&|m| match m {
                Node::Pow(base, exp) => {
                    matches!(&**exp, Node::Num(q)
                    if !q.is_integer() && q.denom().is_even())
                        && !sign::nonneg(base, &assumed)
                }
                Node::Func(name, args) if name == "ln" => {
                    args.iter().any(|a| has_parameter(a, var) && !sign::positive(a, &assumed))
                }
                _ => false,
            });
        if conditional {
            return unsupported(msg!("cas.parameterSign", names = names(&f, var)));
        }
    }
    // Definisjonsmengden slik uttrykket er skrevet kan ikke kontrolleres mot en løsning med
    // parametre; et tall kan.
    if !domain.is_empty() {
        let symbolic = |r: &Root| has_parameter(&r.value, var);
        let parametric = domain.iter().any(|c| has_parameter(c.argument(), var));
        if parametric || list.iter().any(symbolic) {
            return unsupported(msg!("cas.parameterDomain", names = names(&f, var)));
        }
    }
    let list = list.into_iter().filter(|r| domain.iter().all(|c| c.holds(var, r))).collect();
    Ok(Some((f, list)))
}

/// Sorterer etter `x` når alle løsningene er tall; ellers beholdes løserens rekkefølge.
fn order_by_value<T>(list: &mut [(Root, T)]) {
    let value = |r: &Root| crate::numeric::value(&r.value);
    if list.iter().all(|(r, _)| value(r).is_some()) {
        list.sort_by(|a, b| {
            value(&a.0).partial_cmp(&value(&b.0)).unwrap_or(std::cmp::Ordering::Equal)
        });
    }
}

/// Topp-, bunn- og terrassepunktene. Typen følger av den første deriverte over første orden som ikke
/// er null i punktet; er fortegnet ikke bevist fra formen, avgjør parameterne svaret.
pub(crate) fn stationary(
    f: &Node,
    var: &str,
    restricted: bool,
    domain: &[Constraint],
    wanted: &[PointKind],
) -> Result<Vec<(PointKind, Expr)>> {
    let Some((f, roots)) = zeros(f, var, 1, restricted, domain)? else { return Ok(Vec::new()) };
    let assumed = Assumptions::new();
    let mut found: Vec<(Root, (PointKind, Expr))> = Vec::new();
    for root in roots {
        // Første ikke-forsvinnende deriverte av orden `m ≥ 2` i punktet avgjør typen: partall gir
        // topp eller bunn etter fortegnet, oddetall gir terrasse.
        let mut kind = None;
        for order in 2..=MAX_ORDER {
            let value = simplify(&calculus::derivative(&f, var, order)?.subs(var, &root.value))?;
            if value.is_zero() {
                continue;
            }
            kind = Some(if order % 2 == 1 {
                PointKind::Terrace
            } else if sign::nonneg(&value, &assumed) {
                PointKind::Minimum
            } else if sign::nonpos(&value, &assumed) {
                PointKind::Maximum
            } else {
                return unsupported(msg!("cas.parameterSign", names = names(&f, var)));
            });
            break;
        }
        let Some(kind) = kind else {
            return unsupported(msg!("cas.derivativeTestUndecided"));
        };
        if let Some(point) = point_with(&root, &f.subs(var, &root.value))? {
            found.push((root, (kind, point)));
        }
    }
    order_by_value(&mut found);
    Ok(found.into_iter().map(|(_, p)| p).filter(|(k, _)| wanted.contains(k)).collect())
}

/// Vendepunktene: der `f''` er null og `f'''` ikke er det.
pub(crate) fn inflections(
    f: &Node,
    var: &str,
    restricted: bool,
    domain: &[Constraint],
) -> Result<Vec<Expr>> {
    let Some((f, roots)) = zeros(f, var, 2, restricted, domain)? else { return Ok(Vec::new()) };
    let third = calculus::derivative(&f, var, 3)?;
    let mut out: Vec<(Root, Expr)> = Vec::new();
    for root in roots {
        if simplify(&third.subs(var, &root.value))?.is_zero() {
            return unsupported(msg!("cas.parameterSign", names = names(&f, var)));
        }
        if let Some(point) = point_with(&root, &f.subs(var, &root.value))? {
            out.push((root, point));
        }
    }
    order_by_value(&mut out);
    Ok(out.into_iter().map(|(_, p)| p).collect())
}
