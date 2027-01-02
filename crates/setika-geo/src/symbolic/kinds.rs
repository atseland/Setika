//! Typen et symbolsk objekt får, og svaret det regnes ut til.

use super::*;

/// Typen et symbolsk uttrykk får. Den følger av oppbygningen, så den ikke skifter med verdiene.
fn kind_of(state: &State, expr: &Expr) -> ObjectKind {
    // `z = f'(y) + x` er en flate på samme måte som uten `'`.
    if let Some(kind) = crate::space::shaped_kind(state, expr) {
        return kind;
    }
    match expr {
        // `a(t) := v'(t)` for en kurvefunksjon `v` er selv en kurve (E88).
        Expr::Assign { .. } if let Some(n) = computed_curve(state, expr) => {
            if n == 3 {
                ObjectKind::Curve3
            } else {
                ObjectKind::Curve
            }
        }
        Expr::Assign { params: Some(_), .. } => ObjectKind::Function,
        Expr::List(_) => ObjectKind::List,
        Expr::Tuple(v) if v.len() == 2 => ObjectKind::Point,
        Expr::Equation { .. } if expression::is_linear_equation(expr) => ObjectKind::Line,
        Expr::Equation { .. } if crate::conic::is_conic_equation(expr) => ObjectKind::Conic,
        Expr::Equation { .. } => ObjectKind::Equation,
        Expr::Relation { .. } => ObjectKind::Inequality,
        e if fit::model_of(e).is_some() => ObjectKind::Function,
        Expr::Call { name, args } => match (series(name, args), family(name)) {
            (Some(Series::Sequence), _) => ObjectKind::List,
            // Den generelle løsningen vises som en liste med likninger.
            (None, Some(Family::Ode)) => ObjectKind::List,
            (None, Some(Family::Solve | Family::Analysis)) => ObjectKind::List,
            (None, Some(Family::Tangent)) => ObjectKind::Line,
            _ => ObjectKind::Number,
        },
        Expr::Unary { op: UnaryOp::Degree, .. } => ObjectKind::Angle,
        _ => ObjectKind::Number,
    }
}

/// Antall koordinater i `a(t) := …` når den regnes ut til en kurvefunksjon (`a(t) := v'(t)` for en
/// kurvefunksjon `v`). Den regnes bare ut når den nevner en kurve, så en vanlig funksjon av én
/// variabel ikke regnes en ekstra gang (E88).
pub(crate) fn computed_curve(state: &State, expr: &Expr) -> Option<usize> {
    fn mentions_curve(state: &State, e: &Expr) -> bool {
        let curve = |name: &str| {
            state
                .by_name(name.trim_end_matches('\''))
                .is_ok_and(|o| matches!(o.kind, ObjectKind::Curve | ObjectKind::Curve3))
        };
        match e {
            Expr::Call { name, .. } | Expr::Symbol(name) if curve(name) => true,
            other => other.children().into_iter().any(|c| mentions_curve(state, c)),
        }
    }
    let Expr::Assign { params: Some(params), pieces, .. } = expr else { return None };
    let ([_], [piece]) = (params.as_slice(), pieces.as_slice()) else { return None };
    if !mentions_curve(state, &piece.value) {
        return None;
    }
    let worked = evaluate(expr, &StateLookup(state)).ok()?;
    worked.curve_function().map(|f| f.coordinates.len())
}

fn transformed(state: &State, expr: &Expr) -> Option<ObjectKind> {
    let Expr::Binary { op: BinaryOp::Mul, lhs, rhs } = expr else { return None };
    if !crate::matrices::is_matrix_valued(lhs, &StateLookup(state)) {
        return None;
    }
    use ObjectKind as K;
    match &**rhs {
        Expr::Tuple(v) if v.len() == 2 => Some(K::Point),
        Expr::Tuple(v) if v.len() == 3 => Some(K::Point3),
        Expr::Call { name, .. }
            if commands::named(name)
                .any(|r| matches!(r.op, Op::Vector(commands::VectorOp::Position))) =>
        {
            Some(if state.dimension == crate::Dimension::Space { K::Vector3 } else { K::Vector })
        }
        Expr::Symbol(n) => Some(state.by_name(n).ok()?.kind)
            .filter(|k| {
                matches!(
                    k,
                    K::Point
                        | K::Point3
                        | K::Vector
                        | K::Vector3
                        | K::Polygon
                        | K::Line
                        | K::Segment
                        | K::Circle
                        | K::Conic
                )
            })
            .map(|k| if k == K::Circle { K::Conic } else { k }),
        _ => None,
    }
}

pub(crate) fn figure(state: &State, expr: &Expr) -> bool {
    matches!(
        transformed(state, expr),
        Some(ObjectKind::Polygon | ObjectKind::Line | ObjectKind::Segment | ObjectKind::Conic)
    )
}

pub(crate) fn matrix_value(state: &State, expr: &Expr) -> Option<Expr> {
    evaluate(expr, &StateLookup(state)).ok()
}

/// Typesjekken av en symbolsk definisjon.
pub(crate) fn check(state: &State, expr: &Expr) -> Result<expression::Checked, GeoError> {
    let found = scan(state, expr);
    if let Some(e) = found.unknown {
        return Err(e);
    }
    if let Some(name) = found.missing.into_iter().next() {
        return Err(GeoError::UnknownName(name));
    }
    let kind = lists::static_kind(state, expr).unwrap_or_else(|| kind_of(state, expr));
    if let Expr::Assign { params: Some(_), pieces, .. } = expr
        && pieces.iter().any(|p| crate::matrices::is_matrix_valued(&p.value, &StateLookup(state)))
    {
        return Err(GeoError::InvalidDefinition(msg!("geo.matrixFunction")));
    }
    let kind = if let Some(k) = transformed(state, expr) {
        k
    } else if crate::matrices::is_matrix_valued(expr, &StateLookup(state)) {
        ObjectKind::Matrix
    } else {
        kind
    };
    Ok(expression::Checked { kind, parents: found.parents.into_iter().collect() })
}

/// Svaret `result` på definisjonen `asked` der en bit som mistet et krav i forenklingen, står som
/// skrevet med kommandoene regnet ut, så grafen holder seg innenfor kravet (D345, #290):
/// `x^2/x + Deriver(x^2)` er `x^2/x + 2x`, med hull i 0, ikke `3x`. Er hele definisjonen én
/// kommando, er svaret dens eget.
fn with_demands(asked: &Expr, result: Expr, lookup: &dyn Lookup) -> Expr {
    // `Forenkle(Hvis(…))` er omskrivingen av hver bit.
    let each_piece = matches!(&result, Expr::Assign { pieces, .. } if pieces.len() > 1)
        && matches!(asked.assigned_value(), Some(Expr::Call { name, .. }) if cas::rewrites(name));
    if is_single_command(asked, lookup) && !each_piece {
        return result;
    }
    let lost = |written: &Expr, answer: &Expr, domain: Option<&Expr>| {
        // Et svar som bare gjelder på et vilkår, har egne regler.
        !cas::has_conditions(written) && !cas::lost_conditions(written, answer, domain).is_empty()
    };
    match (asked, result) {
        (
            Expr::Assign { params: Some(own), pieces: typed, .. },
            Expr::Assign { name, params, pieces },
        ) => {
            // `Hvis` og delte funksjoner gir flere biter enn det er skrevet.
            let written = match typed.len() == pieces.len() {
                true => Some(typed.clone()),
                false => divided(asked, lookup).filter(|written| written.len() == pieces.len()),
            };
            let Some(written) = written else { return Expr::Assign { name, params, pieces } };
            let split = pieces.len() > 1;
            let read = pieces.into_iter().zip(written).flat_map(|(mut piece, typed)| {
                let typed = without_rewrites(&typed.value);
                let plain = Expr::assign(name.clone(), Some(own.clone()), typed.clone());
                if let Ok(Expr::Assign { pieces: expanded, .. }) = expand(&plain, lookup)
                    && let [expanded] = expanded.as_slice()
                    && lost(&expanded.value, &piece.value, piece.condition.as_ref())
                {
                    piece.value = expanded.value.clone();
                }
                // Med én bit står kravet til en derivert på objektet ([`lost_in`]).
                match own.as_slice() {
                    [param] if split => within_own(&typed, piece, param, lookup),
                    _ => vec![piece],
                }
            });
            let pieces = read.collect();
            Expr::Assign { name, params, pieces }
        }
        // `y = Forenkle(x^2/x)` har ingen plass til kravet, så grafen leser uttrykket kommandoen skrev
        // om.
        (Expr::Equation { .. }, result @ Expr::Equation { .. }) => {
            match expand(&without_rewrites(&written_out(asked, lookup)), lookup) {
                Ok(written) if lost(&written, &result, None) => written,
                _ => result,
            }
        }
        (_, result) => result,
    }
}

/// `expr` med uttrykket kommandoene som bare skriver om, fikk, der de står ([`cas::rewrites`]).
pub fn without_rewrites(expr: &Expr) -> Expr {
    match expr {
        Expr::Call { name, args } if cas::rewrites(name) && !args.is_empty() => {
            without_rewrites(&args[0])
        }
        other => other.map_children(without_rewrites),
    }
}

/// Svaret på en symbolsk definisjon, regnet ut mot gjeldende verdier.
pub(crate) fn derive(state: &State, definition: &Definition) -> Option<Result<Expr, Message>> {
    let Definition::Expression(expr) = definition else { return None };
    if figure(state, expr) {
        return None;
    }
    let lookup = StateLookup(state);
    contains(expr, &lookup).then(|| {
        let result = if !state.degrees {
            evaluate(expr, &lookup).map(|r| with_demands(expr, r, &lookup))
        } else {
            let asked = angles::radian_form(expr);
            evaluate(&asked, &lookup)
                .map(|r| with_demands(&asked, r, &lookup))
                .map(|r| angles::read_back(true, &with_functions(expr, &lookup), &r))
        };
        if matches!(transformed(state, expr), Some(ObjectKind::Vector3)) {
            return result.map(|r| match r {
                Expr::Tuple(items) => {
                    Expr::call(commands::norwegian(Op::Space(commands::SpaceOp::Vector)), items)
                }
                other => other,
            });
        }
        // Objektet er en liste med løsninger når det ikke er en funksjon.
        if is_ode(expr, &lookup) {
            return result.map(|r| match r {
                Expr::List(_) => r,
                other => Expr::List(vec![other]),
            });
        }
        result
    })
}

/// Variabelen en inntasting uten funksjonshode skal være en funksjon av, hvis svaret er en
/// funksjon: `Deriver(f)` blir `g(x) = Deriver(f)`. `sliders` er navnene som blir glidere.
pub(crate) fn result_parameter(
    state: &State,
    expr: &Expr,
    sliders: &BTreeSet<String>,
) -> Result<Option<String>, GeoError> {
    // En regresjon er en funksjon av x.
    if fit::model_of(expr).is_some() {
        return Ok(Some("x".to_owned()));
    }
    if lists::static_kind(state, expr).is_some_and(|k| k != ObjectKind::Number) {
        return Ok(None);
    }
    if crate::matrices::is_matrix_valued(expr, &StateLookup(state)) {
        return Ok(None);
    }
    // En løsning uten frie konstanter er en funksjon og kan tegnes.
    if let Expr::Call { name, args } = expr
        && is_ode(expr, &StateLookup(state))
    {
        debug_assert!(family(name) == Some(Family::Ode));
        let result = evaluate(expr, &StateLookup(state)).map_err(GeoError::Symbolic)?;
        let names = families::ode_names(args, &StateLookup(state))
            .map_err(|e| GeoError::Symbolic(e.message()))?;
        let known =
            |s: &String| *s == names.independent || sliders.contains(s) || state.by_name(s).is_ok();
        let single = matches!(&result, Expr::Equation { rhs, .. }
            if rhs.free_symbols().iter().all(known));
        return Ok(single.then_some(names.independent));
    }
    if kind_of(state, expr) != ObjectKind::Number {
        return Ok(None);
    }
    let lookup = StateLookup(state);
    let result = evaluate(expr, &lookup).map_err(GeoError::Symbolic)?;
    let unbound = |s: &String| state.by_name(s).is_err() && !sliders.contains(s);
    if matches!(result, Expr::List(_) | Expr::Equation { .. } | Expr::Relation { .. }) {
        return Ok(None);
    }
    if let Expr::Call { name, args } = expr {
        let kind = family(name);
        let indefinite = kind == Some(Family::Integral) && args.len() <= 2;
        if kind == Some(Family::Derivative) || indefinite {
            let explicit = args.get(1).and_then(|a| match a {
                Expr::Symbol(s) => Some(s.clone()),
                _ => None,
            });
            let own = match args.first() {
                Some(Expr::Symbol(f)) => match lookup.binding(f) {
                    Some(Binding::Function { mut params, .. }) if params.len() == 1 => {
                        Some(params.remove(0))
                    }
                    _ => derived_parameter(f, &lookup),
                },
                _ => None,
            };
            let free = result.free_symbols();
            let left = free.iter().find(|s| unbound(s)).cloned();
            return Ok(Some(explicit.or(own).or(left).unwrap_or_else(|| "x".to_owned())));
        }
    }
    let free: Vec<String> = result.free_symbols().into_iter().filter(unbound).collect();
    Ok(if free.iter().any(|s| s == "x") { Some("x".to_owned()) } else { free.into_iter().next() })
}

/// Navnet og definisjonen til den deriverte av en navngitt funksjon (D335): `Deriver(f)` heter
/// `f'` og `Deriver(f; 2)` heter `f''`. `f'(x)` og `f''(x)` får de samme navnene og skrives om
/// til `Deriver(f)` og `Deriver(f; 2)`, så objektet `f'` følger `f` uten å vise til seg selv.
/// Om `f` er en funksjon av variabelen i kallet, avgjør den som bruker svaret.
pub fn derivative_form(expr: &Expr) -> Option<(String, Expr)> {
    // `f'` alene er det samme som `f'(x)`.
    if let Expr::Symbol(name) = expr {
        let call = Expr::Call { name: name.clone(), args: vec![Expr::symbol("x")] };
        return derivative_form(&call).filter(|(_, d)| *d != call);
    }
    let Expr::Call { name, args } = expr else { return None };
    let primes = |order: usize, f: &str| format!("{f}{}", "'".repeat(order));
    match (family(name), args.as_slice()) {
        (Some(Family::Derivative), [Expr::Symbol(f), rest @ ..]) => {
            let order = match rest {
                [] | [Expr::Symbol(_)] => 1,
                [n] | [Expr::Symbol(_), n] => {
                    let n = setika_expr::sequence::int_literal(n)?;
                    usize::try_from(n).ok().filter(|k| (1..=3).contains(k))?
                }
                _ => return None,
            };
            Some((primes(order, f), expr.clone()))
        }
        (None, [Expr::Symbol(_)]) if name.ends_with('\'') => {
            let f = name.trim_end_matches('\'');
            let order = name.len() - f.len();
            let mut args = vec![Expr::Symbol(f.to_owned())];
            if order > 1 {
                args.push(Expr::int(i64::try_from(order).ok()?));
            }
            let call = Expr::Call {
                name: commands::norwegian(Op::Cas(CasOp::Derivative)).to_owned(),
                args,
            };
            (!f.is_empty()).then(|| (name.clone(), call))
        }
        _ => None,
    }
}

/// Skal en geometrikommando som ikke passer argumentene, overlates til den symbolske motoren?
/// `Tangent(a, f)` og `Nullpunkt(x^2 - 1)` er symbolske; `Tangent(A, B)` er en feil.
pub(crate) fn takes_over(state: &State, name: &str, args: &[Expr]) -> bool {
    debug_assert!(is_geo_command(name));
    family(name).is_some()
        && args.iter().any(|a| match a {
            Expr::Symbol(s) => state.by_name(s).is_ok_and(|o| o.kind == ObjectKind::Function),
            _ => true,
        })
}
