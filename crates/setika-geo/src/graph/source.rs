//! Grafen bak et objekt: `Graph` gir `y` for hver `x` for funksjoner, likninger og delte forskrifter.

use super::terms::is_sequence;
use crate::construction::{GeoObject, State};
use crate::expression::{self, GeoEnv};
use crate::{GeoValue, ObjectId, ObjectKind};
use setika_expr::domain::{self, Bounds};
use setika_expr::{BindVar, Expr, Piece, eval_f64, pieces};

/// Noe som gir `y` for hver `x`.
pub(super) enum Graph<'a> {
    Body {
        body: &'a Expr,
        var: &'a str,
        domain: Option<Bounds>,
    },
    /// En delt forskrift: verdien er biten der `x` ligger, og udefinert i hull.
    Piecewise {
        var: &'a str,
        pieces: &'a [Piece],
    },
    Straight {
        slope: f64,
        intercept: f64,
    },
}

impl Graph<'_> {
    pub(super) fn at(&self, env: &GeoEnv<'_>, x: f64) -> f64 {
        match self {
            Graph::Body { domain, .. }
                if domain.as_ref().is_some_and(|d| d.admits(x, env) == Some(false)) =>
            {
                f64::NAN
            }
            Graph::Piecewise { var, pieces } => match pieces::index_at(pieces, var, x, env) {
                Some(i) => value_of(&pieces[i].value, var, env, x),
                None => f64::NAN,
            },
            _ => self.formula(env, x),
        }
    }

    /// Verdien uten hensyn til definisjonsmengden. Søk går over den og siler etterpå, så et åpent
    /// endepunkt ikke gjør at søket mister verdien like ved.
    fn formula(&self, env: &GeoEnv<'_>, x: f64) -> f64 {
        match self {
            Graph::Body { body, var, .. } => value_of(body, var, env, x),
            Graph::Piecewise { .. } => self.at(env, x),
            Graph::Straight { slope, intercept } => slope * x + intercept,
        }
    }
}

pub(super) fn value_of(body: &Expr, var: &str, env: &GeoEnv<'_>, x: f64) -> f64 {
    eval_f64(body, &BindVar { name: var, value: x, parent: env }).unwrap_or(f64::NAN)
}

/// Uttrykket og variabelen bak en graf, uavhengig av gjeldende verdier.
pub(super) fn body(object: &GeoObject) -> Option<(&Expr, &str)> {
    let expr = object.effective_expr()?;
    match (object.kind, expr) {
        // En delt forskrift har ikke ett uttrykk; den leses av `GeoEnv::function`.
        (ObjectKind::Function, Expr::Assign { params: Some(params), pieces, .. }) => {
            match (params.as_slice(), pieces.as_slice()) {
                ([var], [piece]) => Some((&piece.value, var.as_str())),
                _ => None,
            }
        }
        (ObjectKind::Equation, _) => expression::explicit_graph(expr).map(|g| (g, "x")),
        _ => None,
    }
}

/// Variabelen og bitene til en funksjon med delt forskrift (mer enn én bit).
pub(super) fn piecewise(object: &GeoObject) -> Option<(&str, &[Piece])> {
    match (object.kind, object.effective_expr()?) {
        (ObjectKind::Function, Expr::Assign { params: Some(params), pieces, .. })
            if pieces.len() > 1 =>
        {
            match params.as_slice() {
                [var] => Some((var.as_str(), pieces.as_slice())),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Grafen til et objekt, uten å se på om verdien er definert. En følge er løsrevne punkter
/// ([`super::terms`]) og har ingen.
pub(super) fn graph_of(object: &GeoObject) -> Option<Graph<'_>> {
    if is_sequence(object) {
        return None;
    }
    if let Some((var, pieces)) = piecewise(object) {
        return Some(Graph::Piecewise { var, pieces });
    }
    body(object).map(|(body, var)| Graph::Body { body, var, domain: bounds_of(object) })
}

/// Definisjonsmengden brukeren ga funksjonen, lest som grenser.
pub(super) fn bounds_of(object: &GeoObject) -> Option<Bounds> {
    let Expr::Assign { params: Some(params), pieces, .. } = object.effective_expr()? else {
        return None;
    };
    let [Piece { condition: Some(domain), .. }] = pieces.as_slice() else {
        return None;
    };
    domain::bounds(domain, params.first()?).ok()
}

/// Søkeområdet `[from, to]` innskrenket til definisjonsmengden. `None` når de ikke overlapper.
pub(super) fn within_domain(
    g: &Graph<'_>,
    env: &GeoEnv<'_>,
    from: f64,
    to: f64,
) -> Option<(f64, f64)> {
    let Graph::Body { domain: Some(d), .. } = g else { return Some((from, to)) };
    let end = |b: &Option<domain::Bound>| {
        b.as_ref().and_then(|b| eval_f64(&b.value, env).ok()).filter(|v| v.is_finite())
    };
    let (lo, hi) =
        (end(&d.lower).map_or(from, |v| v.max(from)), end(&d.upper).map_or(to, |v| v.min(to)));
    (lo <= hi).then_some((lo, hi))
}

/// Kan objektet leses som en graf? Rette linjer regnes med; loddrette gir udefinerte punkter.
/// Leddene i en følge er ikke en graf.
pub(crate) fn is_graph(object: &GeoObject) -> bool {
    object.kind == ObjectKind::Line || graph_of(object).is_some()
}

/// Kan objektet inngå i en skjæring med en graf?
pub(crate) fn meets_graphs(object: &GeoObject) -> bool {
    is_graph(object) || object.kind.is_intersectable()
}

/// Er objektet en implisitt kurve: en likning som verken er en graf, en linje, en sirkel eller et
/// kjeglesnitt (`x^3 + y^3 = 3x y`)?
pub(crate) fn is_implicit(object: &GeoObject) -> bool {
    object.kind == ObjectKind::Equation && graph_of(object).is_none()
}

/// Kan `Skjæring(a, b)` søkes langs en av kurvene? En graf møter alt som kan skjæres. En implisitt
/// kurve møter en graf, en linje, et linjestykke og en stråle: de gir `y` (eller `x`), så likningen
/// får én ukjent (#239).
pub(crate) fn can_meet(a: &GeoObject, b: &GeoObject) -> bool {
    let sliced = |o: &GeoObject| is_graph(o) || o.kind.is_straight();
    match (is_implicit(a), is_implicit(b)) {
        (true, true) => false,
        (true, false) => sliced(b),
        (false, true) => sliced(a),
        _ => meets_graphs(a) && meets_graphs(b) && (is_graph(a) || is_graph(b)),
    }
}

pub(super) fn graph(state: &State, id: ObjectId) -> Option<Graph<'_>> {
    let object = state.objects.get(&id)?;
    if !object.value.is_defined() {
        return None;
    }
    if let GeoValue::Line(l) = &object.value {
        return (l.b != 0.0).then(|| Graph::Straight { slope: -l.a / l.b, intercept: -l.c / l.b });
    }
    graph_of(object)
}
