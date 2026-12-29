//! Hele leddnumre. En følge er bare definert for hele tall, og kravet står i definisjonsmengden
//! ([`setika_expr::domain::whole`]). Her er det som er felles for kommandoene: å skrive kravet kortest mulig, og
//! å si nei til det som bare gir mening for en funksjon på tallinja.

use super::*;
use setika_expr::domain::{needs_whole, split_whole, whole};

/// Kravet om at `value` er helt, skrevet enklest: `n + 1` og `5 - n` er hele når `n` er det.
pub(super) fn requirement(value: &Expr) -> Expr {
    let mut free = value.free_symbols().into_iter();
    let (Some(var), None) = (free.next(), free.next()) else { return whole(value.clone()) };
    let shift = |sign: BinaryOp| {
        let rest = Expr::binary(sign, value.clone(), Expr::symbol(var.clone()));
        cas::simplify(&rest).is_ok_and(|r| is_integer(&r))
    };
    match shift(BinaryOp::Sub) || shift(BinaryOp::Add) {
        true => whole(Expr::symbol(var)),
        false => whole(value.clone()),
    }
}

fn is_integer(e: &Expr) -> bool {
    e.free_symbols().is_empty() && cas::decide(&whole(e.clone())) == Some(true)
}

/// Er `value` et helt tall for alle hele `var`? Leses av formen: summer, differanser, produkter og
/// potenser av hele tall.
pub(super) fn follows(value: &Expr, var: &str) -> bool {
    match value {
        Expr::Symbol(s) => s == var,
        Expr::Unary { op: UnaryOp::Neg, expr } => follows(expr, var),
        Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul, lhs, rhs } => {
            follows(lhs, var) && follows(rhs, var)
        }
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs } => {
            follows(lhs, var)
                && is_integer(rhs)
                && eval_f64(rhs, &EmptyEnv).is_ok_and(|exponent| exponent >= 0.0)
        }
        other => is_integer(other),
    }
}

/// Gjelder et av kravene i `conditions` variabelen `var`? Uten en kjent variabel: finnes det et krav?
pub(super) fn indexed<'a>(
    conditions: impl IntoIterator<Item = &'a Expr>,
    var: Option<&str>,
) -> bool {
    conditions.into_iter().filter(|c| needs_whole(c)).any(|c| {
        var.is_none_or(|v| split_whole(c).1.iter().any(|value| value.free_symbols().contains(v)))
    })
}

/// Står kravet i oppgaven slik den er skrevet, alene eller blant andre ulikheter?
pub(super) fn written(problem: &Expr) -> bool {
    match problem {
        Expr::List(items) => items.iter().any(written),
        other => needs_whole(other),
    }
}

/// Feilen når kommandoen `name` trenger en funksjon på tallinja og får en følge.
pub(super) fn needs_function(name: &str) -> Message {
    msg!("sequence.needsFunction", command = name)
}

/// Biten med mengdene til følgene den bygger på: `a(n) - 5` er bare definert der `a(n)` er det.
/// Uten en følge står biten som den er.
pub(super) fn inherited(piece: Piece, var: &str, lookup: &dyn Lookup) -> Piece {
    let mut found = Vec::new();
    sequence_domains(&piece.value, var, lookup, &mut found);
    if found.is_empty() {
        return piece;
    }
    // En mengde som ikke er lineær (`a(n^2)`), har bare kravet om hele tall igjen.
    let domain = piecewise::carried_domain(&found, var).or_else(|_| {
        let whole: Vec<Expr> = found.iter().flat_map(|d| split_whole(d).1).map(whole).collect();
        piecewise::carried_domain(&whole, var)
    });
    match domain {
        Ok(domain) => match piecewise::both(piece.condition.clone(), domain, var) {
            Some(condition) => Piece::new(piece.value, condition),
            None => piece,
        },
        Err(_) => piece,
    }
}

/// Mengdene til følgene som kalles i `e`, med argumentet og verdiene til gliderne satt inn.
fn sequence_domains(e: &Expr, var: &str, lookup: &dyn Lookup, out: &mut Vec<Expr>) {
    if let Expr::Call { name, args } = e
        && let [argument] = args.as_slice()
        && let Some(Binding::Function { params, pieces }) = lookup.binding(name)
        && let ([param], [Piece { condition: Some(domain), .. }]) =
            (params.as_slice(), pieces.as_slice())
        && needs_whole(domain)
    {
        let domain = substitute(domain, &[(param.clone(), argument.clone())]);
        let values: Vec<(String, Expr)> = domain
            .free_symbols()
            .into_iter()
            .filter(|s| s != var)
            .filter_map(|s| match lookup.binding(&s)? {
                Binding::Value(value) => Some((s, value)),
                _ => None,
            })
            .collect();
        out.push(substitute(&domain, &values));
    }
    e.children().into_iter().for_each(|child| sequence_domains(child, var, lookup, out));
}
