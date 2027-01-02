//! Utregningen: definisjonene settes inn, og kommandoene regnes ut.

use super::*;
use setika_expr::domain::split_whole;

pub(super) struct Evaluator<'a> {
    pub(super) lookup: &'a dyn Lookup,
    /// Definisjoner satt inn så langt; stopper eksponentiell vekst.
    pub(super) expansions: usize,
    /// Leddene i følgene som er regnet ut.
    pub(super) sequences: Tables,
    /// Ulikheter fra definisjonsmengdene til funksjonene som er satt inn med argumenter som ikke
    /// kan avgjøres ennå (`f(x)` i `Løs(f(x) = 16)`). Kommandoen som bruker uttrykket, tar dem med.
    pub(super) restrictions: Vec<Expr>,
    /// Variablene i differensiallikningene rundt: `y(0)` i `LøsODE(y' = 2y, y(0) = 1)` er
    /// betingelsen på den ukjente funksjonen, ingen koordinat.
    pub(super) ode_names: Names,
    /// Spørres det etter punktene på en graf, legges svaret på `Nullpunkt`/`Ekstremalpunkt` her.
    pub(super) graph: Option<GraphQuery>,
    /// Dybden argumentene til en `Bytt` som regnes ut, leses på. Definisjonene som settes inn, leses
    /// dypere.
    substituting: Option<u32>,
}

/// Definisjonene med parameterne til en funksjon bundet til tallene den kalles med.
struct Known<'a> {
    outer: &'a dyn Lookup,
    values: &'a [(String, Expr)],
}

impl Lookup for Known<'_> {
    fn binding(&self, name: &str) -> Option<Binding> {
        match self.values.iter().find(|(n, _)| n == name) {
            Some((_, value)) => Some(Binding::Value(value.clone())),
            None => self.outer.binding(name),
        }
    }

    fn hook(&self, name: &str, args: &[Expr]) -> Option<Expr> {
        self.outer.hook(name, args)
    }

    fn defines(&self, name: &str) -> bool {
        self.values.iter().any(|(n, _)| n == name) || self.outer.defines(name)
    }

    fn is_list(&self, name: &str) -> bool {
        self.values.iter().all(|(n, _)| n != name) && self.outer.is_list(name)
    }

    fn is_matrix(&self, name: &str) -> bool {
        self.values.iter().all(|(n, _)| n != name) && self.outer.is_matrix(name)
    }

    fn definition(&self, name: &str) -> Option<Expr> {
        self.outer.definition(name)
    }
}

/// Et spørsmål om punkter på en graf: svaret står her når kommandoen er regnet ut.
pub(super) struct GraphQuery {
    pub(super) at: cas::Where,
    pub(super) answer: Option<cas::GraphPoints>,
}

/// Kommandoer som regner i et punkt eller på et intervall og selv sjekker definisjonsmengden til
/// en funksjon (#150).
fn checks_domain(name: &str) -> bool {
    matches!(
        cas::command_op(name),
        Some(
            CasOp::Limit | CasOp::Taylor | CasOp::LowerSum | CasOp::UpperSum | CasOp::TrapezoidRule
        )
    )
}

/// Kommandoene som bare gir mening for en funksjon på tallinja: stigning, areal, nullpunkter og
/// ekstremalpunkter mellom leddene i en følge finnes ikke. `KLøs` søker blant de komplekse tallene.
fn needs_line(kind: Family, name: &str) -> bool {
    matches!(kind, Family::Derivative | Family::Integral | Family::Analysis | Family::StepSum)
        || cas::command_op(name) == Some(CasOp::ComplexSolve)
}

/// Feil når funksjonen `item`, med mengdene `found` fra funksjonene i den, er en følge i variabelen
/// kommandoen regner med. I `Deriver(a(k)*x; x)` er `a(k)` et tall.
fn refuse_sequence(
    kind: Family,
    name: &str,
    view: &[Expr],
    item: &Expr,
    found: &[Expr],
) -> Result<(), Message> {
    let explicit = match kind {
        Family::Tangent => None,
        _ => explicit_variables(kind, view).into_iter().next(),
    };
    let (value, conditions) = split_item(item);
    let (var, domains) = match &value {
        Expr::Assign { name: own, params: Some(params), pieces } => {
            let param = params.first().cloned();
            let var = if own.is_empty() { explicit.or(param) } else { param };
            (var, pieces.iter().filter_map(|p| p.condition.clone()).collect::<Vec<_>>())
        }
        // Uten bokstaver (`u(n)` med `u(n) := Følge(5)`) er det bare følgen selv igjen.
        other => {
            let free = other.free_symbols();
            let var = || cas::default_variable(&free).ok().filter(|v| free.contains(v));
            (explicit.or_else(var), Vec::new())
        }
    };
    match whole::indexed(found.iter().chain(&conditions).chain(&domains), var.as_deref()) {
        true => Err(whole::needs_function(name)),
        false => Ok(()),
    }
}

/// Feilen for `a'` når `a` er en følge.
fn no_derivative() -> Message {
    whole::needs_function(commands::norwegian(Op::Cas(CasOp::Derivative)))
}

/// `Grense(a(n); n, ∞)` av en følge er grensen av formelen når den finnes. Mot et tall har en følge
/// ingen grense. Kravet om hele tall tas ut av mengden, så resten sjekkes som for en funksjon.
fn at_infinity(name: &str, ready: &mut [Expr]) -> Result<(), Message> {
    let Some((Expr::Assign { params: Some(params), pieces, .. }, rest)) = ready.split_first_mut()
    else {
        return Ok(());
    };
    let conditions = pieces.iter().filter_map(|p| p.condition.as_ref());
    if !whole::indexed(conditions, params.first().map(String::as_str)) {
        return Ok(());
    }
    if !rest.iter().any(|a| piecewise::infinite(a).is_some()) {
        return Err(whole::needs_function(name));
    }
    for piece in pieces {
        piece.condition = piece.condition.as_ref().and_then(|c| split_whole(c).0);
    }
    Ok(())
}

/// Kommandoene som skal holde seg innenfor definisjonsmengdene til funksjonene i første argument.
fn respects_domain(name: &str) -> bool {
    matches!(
        cas::command_op(name),
        Some(
            CasOp::Solve
                | CasOp::ComplexSolve
                | CasOp::Roots
                | CasOp::Extremum
                | CasOp::LocalMaximum
                | CasOp::LocalMinimum
                | CasOp::StationaryInflection
                | CasOp::Inflection
                | CasOp::FunctionAsymptote
        )
    )
}

/// Kommandoene som regner på verdien av et svar med vilkår (`Når`). `Løs`, `Bytt` og
/// omskrivingene tar vilkårene selv.
fn takes_value(kind: Family) -> bool {
    matches!(
        kind,
        Family::Derivative
            | Family::Integral
            | Family::Analysis
            | Family::Limit
            | Family::Tangent
            | Family::StepSum
    )
}

/// Verdien og vilkårene i et argument med vilkår: et uttrykk, eller en funksjon med ett uttrykk.
fn split_item(item: &Expr) -> (Expr, Vec<Expr>) {
    match item {
        Expr::Assign { name, params, pieces } => {
            let [piece] = pieces.as_slice() else { return (item.clone(), Vec::new()) };
            let (value, conditions) = cas::split_conditions(&piece.value);
            let pieces = vec![Piece::new(value, piece.condition.clone())];
            (Expr::Assign { name: name.clone(), params: params.clone(), pieces }, conditions)
        }
        other => cas::split_conditions(other),
    }
}

/// `|x| < 1`, vilkåret for at en rekke konvergerer, skrevet med grenser: `-1 < x` og `x < 1`.
pub(super) fn as_bounds(condition: Expr) -> Vec<Expr> {
    if let Expr::Relation { op: op @ (setika_expr::RelOp::Lt | setika_expr::RelOp::Le), lhs, rhs } =
        &condition
        && let Expr::Call { name, args } = &**lhs
        && let ("abs", [inner]) = (name.as_str(), args.as_slice())
    {
        return vec![
            Expr::relation(*op, Expr::negate((**rhs).clone()), inner.clone()),
            Expr::relation(*op, inner.clone(), (**rhs).clone()),
        ];
    }
    vec![condition]
}

/// Ulikhetene i `parts` som én betingelse.
pub(super) fn all_of(parts: Vec<Expr>) -> Option<Expr> {
    parts.into_iter().reduce(|a, b| Expr::binary(BinaryOp::And, a, b))
}

fn complex_part(name: &str) -> bool {
    matches!(
        cas::command_op(name),
        Some(CasOp::RealPart | CasOp::ImaginaryPart | CasOp::Conjugate | CasOp::Argument)
    )
}

fn contains_complex_part(expr: &Expr) -> bool {
    matches!(expr, Expr::Call { name, .. } if complex_part(name))
        || expr.children().into_iter().any(contains_complex_part)
}

/// «Ikke definert for x = −1»: verdien ligger utenfor definisjonsmengden, eller uttrykket er ikke
/// definert der (D345).
pub(crate) fn undefined_at(variable: &str, value: &Expr) -> Message {
    msg!("cas.undefinedAt", variable = variable, value = setika_expr::display_text(value))
}

/// Navnene på funksjonene som kalles i `e` (`f` i `f(x) - g`).
fn called_names(e: &Expr) -> Vec<String> {
    let mut out = Vec::new();
    if let Expr::Call { name, .. } = e {
        out.push(name.clone());
    }
    for child in e.children() {
        out.extend(called_names(child));
    }
    out
}

/// Byttene i `Bytt(uttrykk; x, 3)` eller `Bytt(uttrykk; x = 3, y = 2)`, som motoren leser dem.
/// `None` for en annen form.
pub fn substitution_pairs(rest: &[Expr]) -> Option<Vec<(String, Expr)>> {
    let pairs: Vec<(String, Expr)> = match rest {
        [Expr::Symbol(v), value] => vec![(v.clone(), value.clone())],
        _ => {
            let items = match rest {
                [Expr::List(items)] => items.as_slice(),
                other => other,
            };
            items
                .iter()
                .map(|e| match e {
                    Expr::Equation { lhs, rhs } => match &**lhs {
                        Expr::Symbol(v) => Some((v.clone(), (**rhs).clone())),
                        _ => None,
                    },
                    Expr::Assign { name, params: None, pieces } => {
                        Some((name.clone(), pieces.first()?.value.clone()))
                    }
                    _ => None,
                })
                .collect::<Option<_>>()?
        }
    };
    (!pairs.is_empty()).then_some(pairs)
}

/// Er argumentet et tall (ingen ukjente)?
fn argument_is_number(values: &[(String, Expr)]) -> bool {
    values.iter().all(|(_, v)| v.free_symbols().is_empty())
}

impl<'a> Evaluator<'a> {
    pub(super) fn new(lookup: &'a dyn Lookup) -> Self {
        Self {
            lookup,
            expansions: 0,
            sequences: Tables::default(),
            restrictions: Vec::new(),
            ode_names: Names::new(),
            graph: None,
            substituting: None,
        }
    }
}

impl Evaluator<'_> {
    /// En funksjon settes inn med argumentet `argument`: ligger det utenfor
    /// definisjonsmengden `domain` (ulikheter om parameteren), er det en feil. Kan det ikke
    /// avgjøres ennå, huskes betingelsen for kommandoen funksjonen står i. Leddnummeret i en følge
    /// må i tillegg være et helt tall.
    fn within(
        &mut self,
        name: &str,
        param: &str,
        domain: &Expr,
        argument: &Expr,
    ) -> Result<(), Message> {
        let at = [(param.to_owned(), argument.clone())];
        let (range, indices) = split_whole(domain);
        if let Some(range) = range {
            let condition = substitute(&range, &at);
            match cas::decide(&condition) {
                Some(true) => {}
                Some(false) => return Err(undefined_at(param, argument)),
                None => self.restrictions.push(condition),
            }
        }
        for index in indices {
            let condition = whole::requirement(&substitute(&index, &at));
            match cas::decide(&condition) {
                Some(true) => {}
                Some(false) => return Err(msg!("sequence.notInteger", name = name)),
                None => self.restrictions.push(condition),
            }
        }
        Ok(())
    }

    /// Biten av en delt forskrift som gjelder for argumentet: den første der betingelsen holder.
    /// Ligger argumentet utenfor alle bitene, er det `cas.undefinedAt`. Kan det ikke avgjøres
    /// (argumentet har en ukjent), støttes det ikke ennå.
    #[expect(
        clippy::too_many_arguments,
        reason = "forskriften, argumentet og tilstanden til gjennomgangen går inn hver for seg"
    )]
    fn chosen_piece<'p>(
        &mut self,
        name: &str,
        params: &[String],
        pieces: &'p [Piece],
        walked: &[Expr],
        inner: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<&'p Piece, Message> {
        let mut decided_all = true;
        for piece in pieces {
            let Some(condition) = &piece.condition else {
                return Err(msg!("fn.piecewiseUnsupported", name = name));
            };
            let condition = self.walk(condition, inner, keep, depth + 1)?;
            let condition = substitute(&condition, &[(params[0].clone(), walked[0].clone())]);
            match cas::decide(&condition) {
                Some(true) => return Ok(piece),
                Some(false) => {}
                None => decided_all = false,
            }
        }
        if !decided_all {
            return Err(msg!("fn.piecewiseUnsupported", name = name));
        }
        Err(undefined_at(&params[0], &walked[0]))
    }

    pub(super) fn binding(&mut self, name: &str, depth: u32) -> Result<Option<Binding>, Message> {
        let found = self.lookup.binding(name);
        if found.is_some() {
            self.expansions += 1;
            if depth >= MAX_DEPTH || self.expansions > MAX_NODES {
                return Err(too_large());
            }
        }
        Ok(found)
    }

    /// Den deriverte funksjonen bak `f'`, med definisjonene satt inn.
    fn derivative(
        &mut self,
        name: &str,
        keep: &Names,
        depth: u32,
    ) -> Result<Option<(String, Expr)>, Message> {
        let Some((mut params, body, order)) = derived_function(name, self.lookup) else {
            let base = primed(name).filter(|_| self.lookup.binding(name).is_none());
            return match base {
                Some((base, _)) if self.is_recursive(base) => Err(no_derivative()),
                _ => Ok(None),
            };
        };
        self.expansions += 1;
        if depth >= MAX_DEPTH || self.expansions > MAX_NODES {
            return Err(too_large());
        }
        let param = params.remove(0);
        let before = self.restrictions.len();
        let body = self.walk(&body, &Names::from([param.clone()]), keep, depth + 1)?;
        // En følge har bare verdier for hele tall, så den har ingen derivert.
        let own = self.base_domain(name, keep, depth)?.map(|(_, domain)| domain);
        if whole::indexed(self.restrictions[before..].iter().chain(&own), Some(&param)) {
            return Err(no_derivative());
        }
        // `S'` der `S` er en rekke som bare gjelder på en mengde: den deriverte gjelder der.
        let (body, conditions) = cas::split_conditions(&body);
        let result = cas::derivative(&body, &param, order).map_err(|e| e.message())?;
        cas::remember_derivative(&result, &body);
        Ok(Some((param, cas::with_conditions(result, conditions))))
    }

    /// `f'(a)` hører til samme definisjonsmengde som `f`: ligger `a` utenfor, er det en feil, og
    /// kan det ikke avgjøres ennå, huskes betingelsen for kommandoen kallet står i (N1).
    fn within_base_domain(
        &mut self,
        name: &str,
        argument: &Expr,
        keep: &Names,
        depth: u32,
    ) -> Result<(), Message> {
        match self.base_domain(name, keep, depth)? {
            Some((param, domain)) => self.within(name, &param, &domain, argument),
            None => Ok(()),
        }
    }

    /// De deriverte som er regnet ut etter `mark`, står i en funksjon som kalles med argumentene i
    /// `values`. En derivert er bare definert der funksjonen den er derivert av, er: med
    /// `f(x) := ln(x)` er `f'(-1)` ikke definert, selv om `1/x` er det. Kan det ikke avgjøres,
    /// følger kravet med til kommandoen kallet står i.
    fn within_derived(mark: usize, values: &[(String, Expr)]) -> Result<(), Message> {
        if values.iter().all(|(param, a)| matches!(a, Expr::Symbol(s) if s == param)) {
            return Ok(());
        }
        let derived = cas::derived_since(mark);
        let points: Vec<Vec<(String, Expr)>> = match values {
            [(param, Expr::List(items))] => {
                items.iter().map(|i| vec![(param.clone(), i.clone())]).collect()
            }
            _ => vec![values.to_vec()],
        };
        for mut point in points {
            point.retain(|(_, value)| value.free_symbols().is_empty());
            for d in &derived {
                let slope = d.origin == cas::Origin::Derivative;
                let at = cas::undefined_where(&d.function, &point, slope);
                if let Some(error) = cas::undefined_message(&at) {
                    return Err(error);
                }
            }
        }
        let placed = |e: &Expr| substitute(e, values);
        let derived = derived.into_iter().map(|d| cas::Derived {
            answer: placed(&d.answer),
            function: placed(&d.function),
            ..d
        });
        cas::replace_derived(mark, derived.collect());
        Ok(())
    }

    /// Definisjonsmengden til `f`, som den deriverte `f'` har arvet, og parameteren den er skrevet i.
    fn base_domain(
        &mut self,
        name: &str,
        keep: &Names,
        depth: u32,
    ) -> Result<Option<(String, Expr)>, Message> {
        let base = primed(name).and_then(|(base, _)| self.lookup.binding(base));
        let Some(Binding::Function { params, pieces }) = base.map(Binding::callable) else {
            return Ok(None);
        };
        let ([param], [Piece { condition: Some(domain), .. }]) =
            (params.as_slice(), pieces.as_slice())
        else {
            return Ok(None);
        };
        let domain = self.walk(domain, &Names::from([param.clone()]), keep, depth + 1)?;
        Ok(Some((param.clone(), domain)))
    }

    /// Sett inn definisjonene og regn ut kommandoene. `bound` er variablene til en funksjon,
    /// `keep` variablene til en omsluttende kommando.
    pub(super) fn walk(
        &mut self,
        expr: &Expr,
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        let stated;
        let expr = match expr {
            Expr::Binary { op: BinaryOp::And | BinaryOp::Or, .. } => {
                stated = self.solutions_stated(expr, bound, keep, depth)?;
                &stated
            }
            other => other,
        };
        let out = match expr {
            Expr::Symbol(name) if !bound.contains(name) && !keep.contains(name) => {
                if let Some((param, body)) = self.derivative(name, keep, depth)? {
                    self.within_base_domain(name, &Expr::Symbol(param), keep, depth)?;
                    body
                } else {
                    match self.binding(name, depth)? {
                        None => expr.clone(),
                        Some(Binding::Value(v)) => self.walk(&v, &Names::new(), keep, depth + 1)?,
                        // `k` alene er `k(x)`: definisjonsmengden og bitene følger med, så
                        // `Løs(k = 4)` med `k(x) := x^2, x > 0` gir bare `x = 2` (E42).
                        Some(Binding::Function { ref params, .. })
                            if let [param] = params.as_slice()
                                && !is_builtin_function(name) =>
                        {
                            let argument = [Expr::Symbol(param.clone())];
                            self.call(name, &argument, bound, keep, depth)?
                        }
                        Some(Binding::Function { params, pieces }) => {
                            let [piece] = pieces.as_slice() else {
                                return Err(msg!("fn.piecewiseUnsupported", name = name));
                            };
                            let inner = params.into_iter().collect();
                            if let Some(domain) = &piece.condition {
                                let domain = self.walk(domain, &inner, keep, depth + 1)?;
                                self.restrictions.push(domain);
                            }
                            self.walk(&piece.value, &inner, keep, depth + 1)?
                        }
                        // `a` alene er ikke et ledd; bare `a(k)` regnes ut.
                        Some(Binding::Sequence(_)) => expr.clone(),
                        Some(Binding::Unusable) => return Err(unusable(name)),
                    }
                }
            }
            Expr::Call { name, args } => self.call(name, args, bound, keep, depth)?,
            Expr::Assign { params: Some(params), .. } => {
                let mut inner = bound.clone();
                inner.extend(params.iter().cloned());
                expr.try_map_children(|e| self.walk(e, &inner, keep, depth))?
            }
            // Avgjør den første siden alene, regnes den andre ikke ut, så bruddene i den gjelder
            // ikke: `x > 0 og 1/x > 2` er usant i 0 ([`cas::computed_parts`]).
            Expr::Binary { op: op @ (BinaryOp::And | BinaryOp::Or), lhs, rhs }
                if watched::active() =>
            {
                let lhs = self.walk(lhs, bound, keep, depth)?;
                let (walked, broken) = watched::aside(|| self.walk(rhs, bound, keep, depth));
                let decided = cas::decide(&lhs) == Some(*op == BinaryOp::Or);
                let rhs = match walked {
                    Err(e) if decided && watched::is_outside(&e) => (**rhs).clone(),
                    other => other?,
                };
                if !decided {
                    watched::found(broken);
                }
                Expr::binary(*op, lhs, rhs)
            }
            other => other.try_map_children(|e| self.walk(e, bound, keep, depth))?,
        };
        if size(&out) > MAX_NODES {
            return Err(too_large());
        }
        watched::check_here(&out);
        Ok(out)
    }

    /// `Tangentvektor(r, t)` er den deriverte `r'(t)` som vektor. `r` må være en kurve: en
    /// funksjon som gir to eller tre koordinater.
    fn tangent(
        &mut self,
        name: &str,
        args: &[Expr],
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        let [curve, at] = args else { return Err(msg!("arity", name = name)) };
        let Expr::Symbol(curve) = curve else { return Err(msg!("cas.tangentCurve")) };
        if bound.contains(curve) || keep.contains(curve) {
            return Err(msg!("cas.tangentCurve"));
        }
        // Et punkt har ingen parameter, med mindre det er laget med `Punkt(r…)` (det skrives om
        // til parameteren før raden kommer hit).
        if self.walk(at, bound, keep, depth + 1)?.coordinates().is_some() {
            return Err(msg!("cas.tangentAtPoint"));
        }
        let derived =
            self.call(&format!("{curve}'"), std::slice::from_ref(at), bound, keep, depth)?;
        match derived.coordinates() {
            Some(c) if matches!(c.len(), 2 | 3) => Ok(Expr::vector(c.to_vec())),
            _ => Err(msg!("cas.tangentCurve")),
        }
    }

    fn call(
        &mut self,
        name: &str,
        args: &[Expr],
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        // `Toppunkt` er bare maksimum for funksjoner; kjeglesnittets punkter heter `Aksepunkt`.
        if is_local_maximum(name)
            && match args.first() {
                Some(e @ Expr::Equation { .. }) => crate::conic::is_conic_equation(e),
                Some(Expr::Symbol(s)) => {
                    !bound.contains(s)
                        && !keep.contains(s)
                        && match self.lookup.binding(s) {
                            Some(Binding::Value(e @ Expr::Equation { .. })) => {
                                crate::conic::is_conic_equation(&e)
                            }
                            // Kjeglesnittet står som konstruksjonen det ble laget med.
                            Some(Binding::Value(Expr::Call { name, .. })) => {
                                commands::named(&name).any(|r| r.owner() == Owner::Construction)
                            }
                            _ => false,
                        }
                }
                _ => false,
            }
        {
            return Err(msg!("cas.conicAxisPoint"));
        }
        if vectors::is_tangent(name) && self.lookup.binding(name).is_none() {
            return self.tangent(name, args, bound, keep, depth);
        }
        match reading(name, args, self.lookup) {
            Some(Reading::List(op)) => return self.list(op, name, args, bound, keep, depth),
            Some(Reading::Regression(command)) => {
                return self.regression(command, args, bound, keep, depth);
            }
            Some(Reading::Series(kind)) if self.lookup.binding(name).is_none() => {
                return self.series(kind, name, args, bound, keep, depth);
            }
            Some(Reading::Command(Family::Between)) if self.lookup.binding(name).is_none() => {
                if let Some((integral, args)) = between(name, args) {
                    return self.command(Family::Integral, integral, &args, bound, keep, depth);
                }
                return self.command(Family::Between, name, args, bound, keep, depth);
            }
            Some(Reading::Command(kind)) if self.lookup.binding(name).is_none() => {
                return self.command(kind, name, args, bound, keep, depth);
            }
            _ => {}
        }
        // `x(Z)` i `Filtrer(l; x(Z) > 0, Z)`: `Z` er leddet, ikke et objekt med samme navn.
        let own = |a: &Expr| matches!(a, Expr::Symbol(s) if keep.contains(s));
        if !args.iter().any(own)
            && let Some(value) = self.lookup.hook(name, args)
        {
            return Ok(value);
        }
        let before = self.restrictions.len();
        // `Skjæring(f, g)` og `Skjæring(2f(x), x + 1)`: figuren bruker selve grafene og holder seg i
        // definisjonsmengdene deres, så svaret trenger dem ikke.
        let in_figure = self.lookup.binding(name).is_none()
            && commands::named(name)
                .any(|r| matches!(r.owner(), Owner::Construction | Owner::Curve));
        // Parameteren i `Kurve(2a, a^2, a, 0, 1)` er kurvens egen, også når a er definert (#276).
        let own_parameter = args.len().checked_sub(3).and_then(|at| match args.get(at) {
            Some(Expr::Symbol(name)) => Some(name.clone()),
            _ => None,
        });
        let is_curve = in_figure && commands::named(name).any(|r| r.owner() == Owner::Curve);
        let bound = &match own_parameter.filter(|_| is_curve) {
            Some(parameter) => bound.iter().cloned().chain([parameter]).collect(),
            None => bound.clone(),
        };
        // I `Hvis` gjelder bruddene bare i det som regnes ut (se etter løkka).
        let choosing = name == "If" && watched::active();
        let mut broken = Vec::new();
        // Et brudd som stoppet utregningen av en gren (`Bytt(x/x; x, 0)`), til grenen er valgt.
        let mut stopped: Vec<(usize, Message)> = Vec::new();
        let mut walked = Vec::with_capacity(args.len());
        for arg in args {
            let known = self.restrictions.len();
            // Grafen til en delt funksjon er hele funksjonen; den har ikke én formel å sette inn.
            if in_figure && self.lift(arg, bound, keep, depth)?.is_some() {
                self.restrictions.truncate(known);
                walked.push(arg.clone());
                continue;
            }
            let value = if choosing {
                let (value, found) = watched::aside(|| self.walk(arg, bound, keep, depth));
                broken.push(found);
                match value {
                    Err(e) if watched::is_outside(&e) => {
                        stopped.push((walked.len(), e));
                        arg.clone()
                    }
                    other => other?,
                }
            } else {
                self.walk(arg, bound, keep, depth)?
            };
            let graph = value.coordinates().is_none() && value.free_symbols().contains("x");
            if in_figure && (matches!(arg, Expr::Symbol(_)) || graph) {
                self.restrictions.truncate(known);
            }
            walked.push(value);
        }
        if choosing {
            let chosen = cas::chosen_arguments(&walked);
            // Er ingen gren valgt ennå, gjelder feilen: grenen kan bli den som regnes ut.
            let tests = args.len() / 2;
            let settled = chosen.last().is_some_and(|i| i % 2 == 1 || *i >= 2 * tests);
            if let Some((_, error)) =
                stopped.into_iter().find(|(i, _)| !settled || chosen.contains(i))
            {
                return Err(error);
            }
            let first = chosen.into_iter().find_map(|i| broken[i].take());
            watched::found(first);
        }
        // `max(f(x), x)` med `f` på et intervall: leddene sammenlignes uten mengden, så det er en
        // feil, som for `Maks` (review F1).
        if matches!(name, "max" | "min")
            && self.lookup.binding(name).is_none()
            && walked.len() > 1
            && self.restrictions.len() > before
        {
            return Err(msg!("list.extremeDomain", name = name));
        }
        // `z(r(4))`: koordinaten når argumentet regnes ut til en vektor eller et punkt. Ellers er
        // `x(…)` ingen funksjon, og eleven skriver `x*(f(x))` (KR12, G4; brukerens valg
        // 2026-12-20). Lexeren gjør bare `x ( f(…) )` til et kall.
        if self.lookup.binding(name).is_none()
            && !self.ode_names.contains(name)
            && let Some(index) = ["x", "y", "z"].iter().position(|n| *n == name)
            && let ([arg], [value]) = (args, walked.as_slice())
        {
            return match value.coordinates() {
                Some(items) => {
                    let item = items.get(index).ok_or_else(|| msg!("cas.pointOperation"))?;
                    self.restrictions.extend(lost_beside(items, item));
                    Ok(item.clone())
                }
                None => {
                    let suggestion = format!("{name}*({})", setika_expr::to_text(arg));
                    Err(msg!("cas.coordinateOfValue", name = name, suggestion = suggestion))
                }
            };
        }
        // `Punkt(5)` og `Punkt(f)` for en vanlig funksjon har ingen vektor å lage punktet av (E88).
        if self.lookup.binding(name).is_none()
            && vectors::is_point_of_vector(name)
            && let ([arg], [value]) = (args, walked.as_slice())
            && value.coordinates().is_none()
            && (value.free_symbols().is_empty()
                || matches!(arg, Expr::Symbol(f) if matches!(
                    self.lookup.binding(f),
                    Some(Binding::Function { pieces, .. })
                        if pieces.iter().all(|p| p.value.coordinates().is_none())
                )))
        {
            return Err(msg!("cas.pointNeedsVector"));
        }
        // Vinkel mellom tallpar regnes i radianer, så gradmodus må kunne omregne den.
        if self.lookup.binding(name).is_none()
            && vectors::is_literal_angle(name, args)
            && let Some(out) = vectors::literal_angle(&walked)
        {
            return simplified(&out);
        }
        // `y(0)` i en betingelse er den ukjente, ikke noe dokumentet har definert.
        if keep.contains(name) {
            return Ok(Expr::call(name, walked));
        }
        if !is_builtin_function(name) {
            // `f({1, 2, 3})` med `f` på en mengde eller delt: mengden og biten avgjøres for hvert
            // tall, så svaret er lista av verdiene, som for en funksjon uten mengde.
            if let [Expr::List(items)] = walked.as_slice()
                && self.is_restricted(name)
            {
                let values = items
                    .iter()
                    .map(|i| self.call(name, std::slice::from_ref(i), bound, keep, depth + 1));
                return Ok(Expr::List(values.collect::<Result<_, _>>()?));
            }
            if let [argument] = walked.as_slice()
                && primed(name).is_some()
                && self.lookup.binding(name).is_none()
                && self.is_piecewise(name)
            {
                let param = self.piecewise_parameter(name, depth)?;
                let mark = cas::derived_mark();
                let parts = self.function_pieces(name, &param, keep, depth)?;
                let inner = Names::from([param.clone()]);
                let p = self.chosen_piece(
                    name,
                    std::slice::from_ref(&param),
                    &parts,
                    &walked,
                    &inner,
                    keep,
                    depth,
                )?;
                // Bare biten som gjelder i punktet, stiller krav der.
                let own = cas::derived_since(mark).into_iter().filter(|d| d.answer == p.value);
                cas::replace_derived(mark, own.collect());
                let values = [(param, argument.clone())];
                Self::within_derived(mark, &values)?;
                return Ok(substitute(&p.value, &values));
            }
            let mark = cas::derived_mark();
            if let [argument] = walked.as_slice()
                && let Some((param, body)) = self.derivative(name, keep, depth)?
            {
                self.within_base_domain(name, argument, keep, depth)?;
                let values = [(param, argument.clone())];
                Self::within_derived(mark, &values)?;
                return Ok(substitute(&body, &values));
            }
            match self.binding(name, depth)?.map(Binding::callable) {
                Some(Binding::Function { params, pieces }) => {
                    if params.len() != walked.len() {
                        return Err(msg!("arity", name = name));
                    }
                    let inner = params.iter().cloned().collect();
                    let piece = if let [only] = pieces.as_slice() {
                        if let Some(domain) = &only.condition {
                            let domain = self.walk(domain, &inner, keep, depth + 1)?;
                            self.within(name, &params[0], &domain, &walked[0])?;
                        }
                        only
                    } else {
                        self.chosen_piece(name, &params, &pieces, &walked, &inner, keep, depth)?
                    };
                    let mark = cas::derived_mark();
                    let body = self.walk(&piece.value, &inner, keep, depth + 1)?;
                    let values: Vec<(String, Expr)> = params.into_iter().zip(walked).collect();
                    Self::within_derived(mark, &values)?;
                    // `f({1, 2, 3})` med `f(x) := 3` er verdien for hvert tall, som når formelen
                    // har `x` i seg.
                    if let [(param, Expr::List(items))] = values.as_slice()
                        && !body.free_symbols().contains(param)
                    {
                        return Ok(Expr::List(vec![body; items.len()]));
                    }
                    let out = substitute(&body, &values);
                    if argument_is_number(&values)
                        && let Err(error) = cas::simplify(&out).map_err(|e| e.message())
                        && matches!(error.code.as_ref(), "cas.undefined" | "cas.formulaNotValid")
                    {
                        return self.with_numbers(&piece.value, &values, keep, depth).map_err(
                            |e| {
                                match values.as_slice() {
                                    // `f(-1)` der uttrykket ikke er definert (`(x + 1)/(x^2 - 1)`):
                                    // feilen sier hvor (D345).
                                    [(param, argument)] if e.code == "cas.undefined" => {
                                        undefined_at(param, argument)
                                    }
                                    _ => e,
                                }
                            },
                        );
                    }
                    watched::check_at(&body, &values);
                    // Et ledd `a(n)` i funksjonen kan først regnes ut når `n` har fått en verdi.
                    // Det samme gjelder en `Sum` eller et `Produkt` med `n` i grensen.
                    let counted = || argument_is_number(&values) && has_standing_series(&out);
                    if self.has_sequence_call(&out) || contains_complex_part(&out) || counted() {
                        return self.walk(&out, bound, keep, depth + 1);
                    }
                    return Ok(out);
                }
                Some(Binding::Sequence(sequence)) => {
                    return self.sequence_call(name, &sequence, walked, depth);
                }
                // `g(2)` der `g := Deriver(f)` holder `3x²`: bokstaven i uttrykket byttes med
                // argumentet, valgt som i `Løs` (T2-C-1). Er verdien blitt et tall, ganges den
                // som før; er bokstaven uklar (`a b`), er det ikke et kall.
                Some(Binding::Value(value)) if walked.len() == 1 => {
                    let mark = cas::derived_mark();
                    let value = self.walk(&value, &Names::new(), keep, depth + 1)?;
                    let free = value.free_symbols();
                    let argument = walked[0].clone();
                    if free.is_empty() {
                        return Ok(Expr::binary(BinaryOp::Mul, value, argument));
                    }
                    return match cas::default_variable(&free) {
                        Ok(var) if free.contains(&var) => {
                            let values = [(var, argument)];
                            Self::within_derived(mark, &values)?;
                            watched::check_at(&value, &values);
                            Ok(substitute(&value, &values))
                        }
                        _ => Err(msg!("fn.notFunction", name = name)),
                    };
                }
                Some(_) => return Err(msg!("fn.notFunction", name = name)),
                None if name.chars().count() == 1
                    && name.starts_with(char::is_uppercase)
                    && commands::named(name).next().is_none()
                    && !bound.contains(name) =>
                {
                    return Err(msg!("unknownFunction", name = name));
                }
                None => {}
            }
        }
        Ok(Expr::call(name, walked))
    }

    /// Formelen `body` regnet ut med tallene i `values` satt inn fra starten. Det trengs når den
    /// lukkede formen ikke gjelder for dem: `S(x) = Rekke(x^k; k, 0, ∞)` divergerer i 3, og
    /// `Sum(x^k; k, 0, n)` er `n + 1` i 1, der formelen for `x ≠ 1` er 0/0.
    fn with_numbers(
        &mut self,
        body: &Expr,
        values: &[(String, Expr)],
        keep: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        let known = Known { outer: self.lookup, values };
        let mut inner = Evaluator {
            lookup: &known,
            expansions: self.expansions,
            sequences: Tables::default(),
            restrictions: Vec::new(),
            ode_names: self.ode_names.clone(),
            graph: None,
            substituting: None,
        };
        let keep = keep.iter().filter(|k| values.iter().all(|(v, _)| v != *k)).cloned().collect();
        let (out, broken) = watched::aside(|| inner.walk(body, &Names::new(), &keep, depth + 1));
        let out = out?;
        watched::found(broken.and_then(|_| cas::undefined_message(values)));
        self.expansions = inner.expansions;
        // En kommando med samme variabel (`Deriver(x^2)`) svarer med variabelen i.
        cas::simplify(&substitute(&out, values)).map_err(|e| e.message())
    }

    fn command(
        &mut self,
        kind: Family,
        name: &str,
        args: &[Expr],
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        // `Invers(f)` for en funksjon; en matrise går til matriseinversen (#20).
        if cas::command_op(name) == Some(CasOp::Inverse)
            && let Some(inverse) = self.inverse_function(name, args, bound, keep, depth)?
        {
            return Ok(inverse);
        }
        // `Fakultet(n)` er en skrivemåte for `n!`, ikke en kommando med et svar for seg, så kravet
        // `n ≥ 0` følger med til kommandoen rundt.
        if cas::command_op(name) == Some(CasOp::Factorial)
            && let [n] = args
        {
            let n = self.walk(n, bound, keep, depth)?;
            if !n.free_symbols().is_empty() && !matches!(n, Expr::List(_)) {
                return Ok(Expr::unary(UnaryOp::Factorial, n));
            }
        }
        // Den deriverte og det omskrevne beholder betingelsene sine i det som løses (KR12, G3). I
        // `Bytt(Forenkle(f(x)); x, 2)` er det omskrevne selv det eleven regner på: ren algebra.
        let outer = self.substituting;
        let rewrites = cas::rewrites(name);
        let algebra = rewrites && outer == Some(depth);
        if !rewrites {
            self.substituting = (kind == Family::Substitute).then_some(depth);
        }
        let run = || self.run_command(kind, name, args, bound, keep, depth);
        let result = match args.first() {
            Some(function) if cas::command_op(name) == Some(CasOp::Derivative) => {
                cas::derived_scope(function, cas::Origin::Derivative, run)
            }
            Some(function) if rewrites && !algebra => {
                cas::derived_scope(function, cas::Origin::Rewritten, run)
            }
            _ => cas::computed_scope(run),
        };
        self.substituting = outer;
        result
    }

    /// `written` med verdiene til navnene i rekkegrensene satt inn: `m*n` med `m := 12` blir
    /// `12 n`, så `Løs` kontrollerer grensen med tallet (T4-G-3). Variablene til funksjonen og
    /// kommandoen (`bound`, `keep`) står.
    fn known_in_bounds(
        &mut self,
        written: &Expr,
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        let written = &self.unfolded_counts(written, bound, keep, depth)?;
        let mut values = Vec::new();
        for name in cas::counted_names(written) {
            if bound.contains(&name) || keep.contains(&name) {
                continue;
            }
            if let Some(Binding::Value(v)) = self.binding(&name, depth)? {
                values.push((name, self.walk(&v, &Names::new(), keep, depth + 1)?));
            }
        }
        Ok(substitute(written, &values))
    }

    /// `written` der en funksjon (`S(n)`) eller et navn med en verdi (`T`) hvis definisjon har en
    /// rekke med bokstav i grensen (`S(n) := Sum(2k; k, 1, n)`), er byttet med definisjonen slik
    /// den er skrevet. `Løs` leser antall ledd der, ikke i den utregnede lukkede formen, så
    /// `Løs(S(n) = 110)` gir bare hele `n` som `Løs(Sum(2k; k, 1, n) = 110)` (E33). Bare til
    /// å lese grensene: svaret regnes fortsatt ut fra den ferdige oppgaven.
    fn unfolded_counts(
        &mut self,
        written: &Expr,
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        if depth >= MAX_DEPTH {
            return Ok(written.clone());
        }
        let unfold = |me: &mut Self, e: &Expr| me.unfolded_counts(e, bound, keep, depth + 1);
        Ok(match written {
            Expr::Call { name, args } => {
                let args = args.iter().map(|a| unfold(self, a)).collect::<Result<Vec<_>, _>>()?;
                match self.lookup.binding(name) {
                    Some(Binding::Function { params, pieces })
                        if params.len() == args.len()
                            && matches!(pieces.as_slice(), [p] if p.condition.is_none()) =>
                    {
                        let body = unfold(self, &pieces[0].value)?;
                        if cas::counted_names(&body).is_empty() {
                            Expr::Call { name: name.clone(), args }
                        } else {
                            substitute(&body, &params.into_iter().zip(args).collect::<Vec<_>>())
                        }
                    }
                    _ => Expr::Call { name: name.clone(), args },
                }
            }
            Expr::Symbol(name) if !bound.contains(name) && !keep.contains(name) => {
                match self.lookup.binding(name) {
                    Some(Binding::Value(v)) => {
                        let body = unfold(self, &v)?;
                        if cas::counted_names(&body).is_empty() { written.clone() } else { body }
                    }
                    _ => written.clone(),
                }
            }
            other => other.try_map_children(|e| unfold(self, e))?,
        })
    }

    /// Variabelen til funksjonene eleven har definert og bruker i `expr`, når det er én og samme:
    /// parameteren for en funksjon gitt ved navn (`f`), bokstaven den kalles med ellers (`f(s)`).
    fn own_variable(&self, expr: &Expr, bound: &Names, inner: &Names) -> Option<String> {
        fn collect(
            this: &Evaluator<'_>,
            expr: &Expr,
            bound: &Names,
            inner: &Names,
            found: &mut BTreeSet<String>,
        ) {
            let free = |v: &String| {
                !bound.contains(v) && !inner.contains(v) && this.lookup.binding(v).is_none()
            };
            let one_variable = |f: &String| {
                if bound.contains(f) || inner.contains(f) {
                    return None;
                }
                match this.lookup.binding(f) {
                    Some(Binding::Function { params, .. }) if params.len() == 1 => {
                        params.into_iter().next()
                    }
                    _ => None,
                }
            };
            match expr {
                Expr::Symbol(f) => found.extend(one_variable(f)),
                Expr::Call { name: f, args } => {
                    if one_variable(f).is_some()
                        && let [Expr::Symbol(v)] = args.as_slice()
                        && free(v)
                    {
                        found.insert(v.clone());
                    }
                    for a in args {
                        collect(this, a, bound, inner, found);
                    }
                }
                other => {
                    for child in other.children() {
                        collect(this, child, bound, inner, found);
                    }
                }
            }
        }
        let mut found = BTreeSet::new();
        collect(self, expr, bound, inner, &mut found);
        let mut found = found.into_iter();
        match (found.next(), found.next()) {
            (Some(var), None) => Some(var),
            _ => None,
        }
    }

    /// Uttrykket med funksjonene gitt ved navn skrevet i `var`: `f/2` blir `f(k)/2`. En kommando
    /// inni har sin egen variabel og røres ikke.
    fn applied_to(&self, e: &Expr, var: &str, skip: &dyn Fn(&str) -> bool) -> Expr {
        let function = |s: &str| {
            matches!(self.lookup.binding(s),
                Some(Binding::Function { params, .. }) if params.len() == 1)
                || derived_parameter(s, self.lookup).is_some()
        };
        match e {
            Expr::Symbol(s) if s != var && !skip(s) && function(s) => {
                Expr::call(s.clone(), vec![Expr::symbol(var)])
            }
            Expr::Call { name, .. } if cas::command_op(name).is_some() => e.clone(),
            Expr::Call { name, args } => Expr::call(
                name.clone(),
                args.iter().map(|a| self.applied_to(a, var, skip)).collect(),
            ),
            other => other.map_children(|c| self.applied_to(c, var, skip)),
        }
    }

    /// Leddet i en rekke, en følge eller `Zip` som et uttrykk i løpevariablene `vars`: `f` er
    /// `f(k)`, som i `Integral(f; 1, 3)`, og det en kommando med samme variabel svarer
    /// (`Deriver(k^2)` er `2k`), regnes ut før tallene settes inn.
    fn running_term(
        &mut self,
        term: &Expr,
        vars: &[String],
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        let skip = |s: &str| vars.iter().any(|v| v == s) || bound.contains(s) || keep.contains(s);
        let mut named = Vec::new();
        self.named_functions(term, &skip, &mut named);
        let mut term = term.clone();
        if !named.is_empty() {
            let var = match vars {
                [one] => one,
                // `Zip(f + g; x, {1, 2}, t, {3, 4})`: variabelen er parameteren til funksjonene.
                many => many
                    .iter()
                    .find(|v| named.iter().all(|(_, param)| param == *v))
                    .ok_or_else(|| msg!("cas.ambiguousVariable"))?,
            };
            // `Sum(f; a, 1, 3)` med `f(x) = a*x^2`: `a` er en parameter i `f`.
            if self.letters_in(named.into_iter().map(|(name, _)| name)).contains(var) {
                return Err(msg!("cas.ambiguousVariable"));
            }
            term = self.applied_to(&term, var, &skip);
        }
        let mut inner = keep.clone();
        inner.extend(vars.iter().cloned());
        self.own_commands(&term, vars, bound, &inner, depth)
    }

    /// Navnene på funksjonene av én variabel som står uten argument i `e`, med parameteren.
    fn named_functions(
        &self,
        e: &Expr,
        skip: &dyn Fn(&str) -> bool,
        out: &mut Vec<(String, String)>,
    ) {
        match e {
            Expr::Symbol(s) if !skip(s) => {
                let param = match self.lookup.binding(s) {
                    Some(Binding::Function { mut params, .. }) if params.len() == 1 => params.pop(),
                    Some(Binding::Function { .. }) => None,
                    _ => derived_parameter(s, self.lookup),
                };
                out.extend(param.map(|param| (s.clone(), param)));
            }
            Expr::Call { name, .. } if cas::command_op(name).is_some() => {}
            other => {
                other.children().into_iter().for_each(|c| self.named_functions(c, skip, out));
            }
        }
    }

    /// Bokstavene som står fritt i funksjonene `names` (`s` i `g(t) := t + s`): de er parametere,
    /// og den felles variabelen kan ikke være en av dem (kontroll S23 F6).
    fn letters_in(&self, names: impl Iterator<Item = String>) -> BTreeSet<String> {
        let mut taken = BTreeSet::new();
        for name in names {
            let base = primed(&name).map_or(name.as_str(), |(base, _)| base);
            if let Some(Binding::Function { params: own, pieces }) = self.lookup.binding(base) {
                for piece in &pieces {
                    let mut free = piece.value.free_symbols();
                    free.extend(piece.condition.iter().flat_map(Expr::free_symbols));
                    taken.extend(free.into_iter().filter(|s| !own.contains(s)));
                }
            }
        }
        taken
    }

    /// `e` der kommandoene og rekkene som selv binder en av `vars`, er regnet ut.
    fn own_commands(
        &mut self,
        e: &Expr,
        vars: &[String],
        bound: &Names,
        inner: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        if let Expr::Call { name, args } = e
            && self.lookup.binding(name).is_none()
        {
            let binds = match reading(name, args, self.lookup) {
                Some(Reading::Command(kind)) if kind != Family::Tangent => {
                    let mut own = command_variables(kind, &command_view(kind, args), self.lookup);
                    // `Deriver(f)` svarer i variabelen til `f`.
                    if own.is_empty()
                        && let Some(Expr::Symbol(f)) = args.first()
                        && let Some(Binding::Function { params, .. }) = self.lookup.binding(f)
                    {
                        own.extend(params);
                    }
                    vars.iter().any(|v| own.contains(v))
                }
                Some(Reading::Series(kind)) => series_body(&series_flat(kind, args))
                    .is_some_and(|(own, _)| vars.contains(&own)),
                _ => false,
            };
            if binds {
                return self.walk(e, bound, inner, depth);
            }
        }
        e.try_map_children(|c| self.own_commands(c, vars, bound, inner, depth))
    }

    /// `Integral(f - g; 0, 1)` med `f(x) := x` og `g(t) := t`: funksjonene gitt ved navn har
    /// ulike parametre, men integreres i samme variabel, så `f` blir `f(x)` og `g` blir `g(x)`
    /// (review F3). Variabelen er den eleven har oppgitt, ellers den en av funksjonene kalles med
    /// i uttrykket, ellers `x` når en av funksjonene er skrevet i `x`, og ellers den første når
    /// uttrykket ikke har andre bokstaver. Ellers er variabelen ikke gitt: `cas.ambiguousVariable`.
    /// `None` når navnene har samme parameter (eller det bare er ett), og uttrykket er som før.
    #[expect(clippy::too_many_arguments, reason = "kommandoen, argumentet og navnene i omfang")]
    fn common_variable(
        &self,
        kind: Family,
        name: &str,
        index: usize,
        expr: &Expr,
        args: &[Expr],
        bound: &Names,
        inner: &Names,
    ) -> Result<Option<Expr>, Message> {
        fn bare(
            this: &Evaluator<'_>,
            e: &Expr,
            skip: &dyn Fn(&str) -> bool,
            out: &mut Vec<(String, bool)>,
        ) {
            match e {
                Expr::Symbol(s) if !skip(s) => {
                    if let Some(Binding::Function { params, .. }) = this.lookup.binding(s)
                        && let [param] = params.as_slice()
                    {
                        out.push((param.clone(), true));
                    }
                }
                // En kommando inni (`Deriver(f; t)`) har sin egen variabel (review S23b F1).
                Expr::Call { name, .. } if cas::command_op(name).is_some() => {}
                // `f(x)` er skrevet i `x`, som teller med blant variablene.
                Expr::Call { name, args } => {
                    if !skip(name)
                        && let [Expr::Symbol(v)] = args.as_slice()
                        && this.lookup.binding(v).is_none()
                        && matches!(this.lookup.binding(name),
                            Some(Binding::Function { params, .. }) if params.len() == 1)
                    {
                        out.push((v.clone(), false));
                    }
                    args.iter().for_each(|a| bare(this, a, skip, out));
                }
                other => other.children().into_iter().for_each(|c| bare(this, c, skip, out)),
            }
        }
        // `Løs(f = g)` med én likning løses i én felles variabel som de andre (#151); et
        // likningssett løses for alle ukjente.
        let one_equation =
            matches!(cas::command_op(name), Some(CasOp::Solve | CasOp::ComplexSolve))
                && matches!(expr, Expr::Equation { .. });
        if index != 0 || !(cas::takes_function(name) || one_equation) {
            return Ok(None);
        }
        if matches!(expr, Expr::Symbol(_)) {
            return Ok(None);
        }
        let skip = |s: &str| bound.contains(s) || inner.contains(s);
        let mut found = Vec::new();
        bare(self, expr, &skip, &mut found);
        // Har alle funksjonene argumenter (`f(x) - f(a)`), er det ingenting å skrive om.
        if !found.iter().any(|(_, bare)| *bare) {
            return Ok(None);
        }
        let mut params: Vec<String> = found.into_iter().map(|(p, _)| p).collect();
        let letters: Vec<String> = expr
            .free_symbols()
            .into_iter()
            .filter(|s| !bound.contains(s) && self.lookup.binding(s).is_none())
            .collect();
        // `g - x` med `g(t) := t`: `x` står fritt og er en variabel som de andre.
        if letters.iter().any(|s| s == "x") {
            params.push("x".to_owned());
        }
        params.sort();
        params.dedup();
        if params.len() < 2 {
            return Ok(None);
        }
        // En variabel eleven har skrevet (`Deriver(f - g; x)`), styrer.
        // I `Løs(f = g; t)` står variabelen blant tilleggsvalgene.
        let explicit = match explicit_variables(kind, args).as_slice() {
            [v] => Some(v.clone()),
            _ => match args.get(1).and_then(Expr::as_options) {
                Some([Expr::Symbol(v)]) if one_equation => Some(v.clone()),
                _ => None,
            },
        };
        let names = expr.free_symbols().into_iter().chain(called_names(expr));
        let taken = self.letters_in(names.filter(|name| !skip(name)));
        let free_choice = |p: &&String| self.lookup.binding(p).is_none() && !taken.contains(*p);
        let var = match explicit {
            Some(v) => v,
            None => {
                let called: Vec<&String> = letters.iter().filter(|s| params.contains(s)).collect();
                match called.as_slice() {
                    [one] => (*one).clone(),
                    [] if params.iter().any(|p| p == "x") => "x".to_owned(),
                    // En parameter som også er et navn med verdi (`s := 5`), ville blitt
                    // satt inn som tallet.
                    [] if letters.is_empty() => match params.iter().find(free_choice) {
                        Some(p) => p.clone(),
                        None => return Err(msg!("cas.ambiguousVariable")),
                    },
                    _ => return Err(msg!("cas.ambiguousVariable")),
                }
            }
        };
        if taken.contains(&var) {
            return Err(msg!("cas.ambiguousVariable"));
        }
        Ok(Some(self.applied_to(expr, &var, &skip)))
    }

    /// Oppgaven til `Løs` med løsningene fra en annen `Løs` (`u og x > 0`, `Løs(Løs(…) og …)`) skrevet
    /// som utsagnet de er, med «eller» mellom. Ellers leses lista som et likningssett, der alle
    /// løsningene skal gjelde samtidig, og svaret blir tomt (#274).
    fn solutions_stated(
        &mut self,
        asked: &Expr,
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        let solutions = match asked {
            Expr::Symbol(s) => {
                !bound.contains(s) && !keep.contains(s) && self.lookup.is_solutions(s)
            }
            Expr::Call { name, .. } => matches!(
                cas::command_op(name),
                Some(CasOp::Solve | CasOp::ComplexSolve | CasOp::Roots)
            ),
            Expr::List(_) | Expr::Binary { op: BinaryOp::And | BinaryOp::Or, .. } => {
                let mut failed = None;
                let stated = asked.map_children(|e| {
                    self.solutions_stated(e, bound, keep, depth).unwrap_or_else(|message| {
                        failed.get_or_insert(message);
                        e.clone()
                    })
                });
                return failed.map_or(Ok(stated), Err);
            }
            _ => false,
        };
        if !solutions {
            return Ok(asked.clone());
        }
        let found = self.walk(asked, bound, keep, depth)?;
        cas::solutions_as_statement(&found).ok_or_else(|| msg!("cas.cannotSolve"))
    }

    fn run_command(
        &mut self,
        kind: Family,
        name: &str,
        args: &[Expr],
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        if kind == Family::Ode {
            return self.ode(args, bound, keep, depth);
        }
        let mut inner = keep.clone();
        let view = command_view(kind, args);
        let view: &[Expr] = &view;
        inner.extend(command_variables(kind, view, self.lookup));
        let solves = matches!(cas::command_op(name), Some(CasOp::Solve | CasOp::ComplexSolve));
        let stated;
        let args = match solves {
            true => {
                stated = args
                    .iter()
                    .map(|a| self.solutions_stated(a, bound, &inner, depth))
                    .collect::<Result<Vec<_>, _>>()?;
                &stated
            }
            false => args,
        };
        let mut ready = Vec::with_capacity(args.len());
        let mut integrand_domain = Vec::new();
        // Vilkårene et svar med vilkår (`Rekke(x^k; k, 0, ∞)`) har med inn, og som følger svaret ut.
        let mut carried = Vec::new();
        let mut value_domain = Vec::new();
        let mut substituted = Vec::new();
        // Første argument med funksjonene skrevet i den felles variabelen (`f(x) = g(x)`).
        let mut common_first = None;
        // Mengdene til funksjonene i hvert argument til `Tangent`, der funksjonen kan stå først
        // eller sist.
        let mut tangent_domains = Vec::new();
        let system = solves && commands::solve_equation_count(args) > 1;
        // Kravet en følge har på leddnummeret, tas ut av oppgaven og siler løsningene. Har eleven selv
        // skrevet `floor(x) >= x`, ville svaret (`x > 2`) mistet en ulikhet i oppgaven.
        if solves && args.iter().any(whole::written) {
            return Err(msg!("cas.inequalitySteps"));
        }
        for (index, a) in args.iter().enumerate() {
            if let Some(items) = a.as_options() {
                let walked = items
                    .iter()
                    .map(|item| self.walk(item, bound, &inner, depth))
                    .collect::<Result<Vec<_>, _>>()?;
                ready.push(Expr::options(walked));
                continue;
            }
            let curve = index == 0 || kind == Family::Tangent;
            if curve && (matches!(kind, Family::Tangent | Family::Limit) || needs_line(kind, name))
            {
                self.refuse_recursive(name, &explicit_variables(kind, view), a, &[bound, &inner])?;
            }
            let outer = std::mem::take(&mut self.restrictions);
            // `Tangent(A, f(v))` betyr funksjonen `f` selv, med definisjonsmengden (E42), skrevet i
            // `v`. Får motoren bare uttrykket, må den gjette hvilken bokstav som er variabelen, og
            // `Tangent(b, f(t))` blir `y = b` (E65).
            let named;
            let mut renamed = None;
            let a = match a {
                Expr::Call { name: f, args: call }
                    if kind == Family::Tangent
                        && let [Expr::Symbol(v)] = call.as_slice()
                        && !bound.contains(v)
                        && !inner.contains(v)
                        && self.lookup.binding(v).is_none()
                        && let Some(Binding::Function { params, pieces }) =
                            self.lookup.binding(f)
                        && let [own] = params.as_slice()
                        && (v == own
                            || pieces.iter().all(|p| {
                                !p.value.free_symbols().contains(v)
                                    && p.condition
                                        .as_ref()
                                        .is_none_or(|c| !c.free_symbols().contains(v))
                            })) =>
                {
                    renamed = Some(v.clone());
                    named = Expr::Symbol(f.clone());
                    &named
                }
                other => other,
            };
            let common;
            let a = match self.common_variable(kind, name, index, a, args, bound, &inner)? {
                Some(rewritten) => {
                    common_first = Some(rewritten.clone());
                    common = rewritten;
                    &common
                }
                None => a,
            };
            // En funksjon gitt ved navn sendes med parameteren sin, så motoren kjenner variabelen
            // og ikke må skille den fra punktet eller parameterne på de frie bokstavene (E65).
            let function = match a {
                Expr::Symbol(s) if !bound.contains(s) && !inner.contains(s) => {
                    if self.graph.is_none() && self.is_piecewise(s) {
                        let param = self.piecewise_parameter(s, depth)?;
                        let pieces = self.function_pieces(s, &param, &inner, depth)?;
                        Some((s.clone(), vec![param], pieces))
                    } else {
                        match self.derivative(s, &inner, depth)? {
                            Some((param, body)) => {
                                let domain = self.base_domain(s, &inner, depth)?;
                                let piece = Piece::new(body, domain.map(|(_, domain)| domain));
                                Some((s.clone(), vec![param], vec![piece]))
                            }
                            None => match self.binding(s, depth)? {
                                Some(Binding::Function { params, pieces }) => {
                                    let own = params.iter().cloned().collect();
                                    let mut walked = Vec::with_capacity(pieces.len());
                                    for piece in pieces {
                                        let body =
                                            self.walk(&piece.value, &own, &inner, depth + 1)?;
                                        let domain = piece
                                            .condition
                                            .map(|d| self.walk(&d, &own, &inner, depth + 1))
                                            .transpose()?;
                                        walked.push(Piece::new(body, domain));
                                    }
                                    Some((s.clone(), params, walked))
                                }
                                _ => None,
                            },
                        }
                    }
                }
                _ => None,
            };
            let function =
                function.map(|(name, params, pieces)| match (&renamed, params.as_slice()) {
                    (Some(v), [own]) if v != own => {
                        let to = [(own.clone(), Expr::Symbol(v.clone()))];
                        let pieces = pieces
                            .into_iter()
                            .map(|p| {
                                Piece::new(
                                    substitute(&p.value, &to),
                                    p.condition.map(|c| substitute(&c, &to)),
                                )
                            })
                            .collect();
                        (name, vec![v.clone()], pieces)
                    }
                    _ => (name, params, pieces),
                });
            // Funksjonen er første argument, eller det andre i `Tangent(2, f(x) + 1)`.
            let curve = index == 0 || kind == Family::Tangent && !matches!(a, Expr::Tuple(_));
            let lifted = if function.is_none() && curve && self.graph.is_none() {
                self.lift(a, bound, &inner, depth)?
            } else {
                None
            };
            let mut item = match function {
                Some((name, params, pieces)) => Expr::Assign { name, params: Some(params), pieces },
                None if lifted.is_some() => {
                    let lifted = lifted.unwrap_or_else(|| unreachable!());
                    Expr::Assign {
                        name: String::new(),
                        params: Some(vec![lifted.var]),
                        pieces: lifted.pieces,
                    }
                }
                None if kind == Family::Derivative && is_integral_of_variable(a) => {
                    self.unevaluated_integral(a, bound, &inner, depth)?
                }
                None => self.walk(a, bound, &inner, depth)?,
            };
            // Et uttrykk med funksjoner eleven har definert i én og samme variabel (`f - b` med
            // `f(t) := t^2`), sendes som funksjon i den variabelen, så motoren ikke må gjette den
            // blant parameterne (E65).
            if index == 0
                && cas::takes_function(name)
                && !matches!(item, Expr::Assign { .. } | Expr::Equation { .. })
                && let Some(var) = self.own_variable(a, bound, &inner)
                && item.free_symbols().contains(&var)
            {
                item = Expr::Assign {
                    name: String::new(),
                    params: Some(vec![var]),
                    pieces: vec![Piece::plain(item)],
                };
            }
            // Funksjonene som står i argumentet har sine definisjonsmengder med inn i kommandoen.
            let mut found = std::mem::replace(&mut self.restrictions, outer);
            if index == 0 && needs_line(kind, name) {
                refuse_sequence(kind, name, view, &item, &found)?;
            }
            // Kommandoen regner på verdien av et svar med vilkår. Vilkår på variabelen er
            // mengden verdien gjelder på, og leses som definisjonsmengden til en funksjon; de
            // andre følger med svaret, og det gjør alle når svaret er et uttrykk i variabelen.
            if takes_value(kind) && !matches!(item, Expr::Equation { .. } | Expr::List(_)) {
                let (value, conditions) = split_item(&item);
                // Punktet og grensene er tall; funksjonen er første argument, i `Tangent` den etter
                // punktet.
                let function = index == usize::from(kind == Family::Tangent)
                    || matches!(item, Expr::Assign { .. });
                if !conditions.is_empty() {
                    item = value;
                    let var = match &item {
                        Expr::Assign { params: Some(params), .. } => params.first().cloned(),
                        other => match args.get(1) {
                            Some(Expr::Symbol(v)) if kind != Family::Tangent => Some(v.clone()),
                            _ => cas::default_variable(&other.free_symbols()).ok(),
                        },
                    };
                    let (on_variable, others): (Vec<_>, Vec<_>) =
                        conditions.into_iter().partition(|c| {
                            function && var.as_ref().is_some_and(|v| c.free_symbols().contains(v))
                        });
                    carried.extend(others);
                    if kind == Family::Derivative {
                        carried.extend(on_variable);
                    } else if kind == Family::Integral && !checks_domain(name) {
                        value_domain = on_variable;
                    } else if index == 0 && (respects_domain(name) || checks_domain(name)) {
                        found.extend(on_variable);
                    } else {
                        let bounds = on_variable.into_iter().flat_map(as_bounds).collect();
                        item = self.restricted(name, item, bounds)?;
                    }
                }
            }
            // `Deriver(f)` og `Faktoriser(f)` med `f` på en mengde: svaret er definert der `f`
            // er, så mengden følger med ut som for `f(x)` (#150).
            if index == 0
                && matches!(kind, Family::Derivative | Family::Rewrite | Family::Substitute)
                && let Expr::Assign { params: Some(params), pieces, .. } = &item
                && let ([_], [piece]) = (params.as_slice(), pieces.as_slice())
            {
                found.extend(piece.condition.clone());
            }
            if kind == Family::Tangent {
                tangent_domains.push(found);
            } else if solves
                && (index > 0 || system)
                && !matches!(item, Expr::Assign { params: Some(_), .. })
            {
                // Hver likning i et sett holder seg i mengdene til sine egne funksjoner, og det
                // gjør en ulikhet ved siden av likningen også.
                if !found.is_empty() {
                    item = Expr::List(std::iter::once(item).chain(found).collect());
                }
            } else if index == 0 && respects_domain(name) {
                item = self.restricted(name, item, found)?;
            } else if index == 0 && checks_domain(name) {
                // `Grense`, `Taylor` og trappesummene sjekker mengden selv når den følger med som
                // definisjonsmengden til en funksjon; går det ikke, gir de ikke et svar uten den.
                if !found.is_empty() {
                    item = self.restricted(name, item, found)?;
                    if !matches!(item, Expr::Assign { params: Some(_), .. }) {
                        return Err(msg!("fn.domainNotCarried"));
                    }
                }
            } else if index == 0 && kind == Family::Derivative {
                // Den deriverte er definert der funksjonen er: mengden følger med til kommandoen
                // utenfor (`Løs(Deriver(U(x); x) = 0)` med `U` på et intervall; KR12, G3).
                self.restrictions.extend(found);
            } else if index == 0 && kind == Family::Integral {
                integrand_domain = found;
            } else if index == 0 && kind == Family::Rewrite {
                // `Faktoriser(f(x) - x)` er definert der `f` er.
                self.restrictions.extend(found);
            } else if index == 0 && kind == Family::Substitute {
                substituted = found;
            } else {
                // `Integral(f; 0, g(t))` med `g` på en mengde: grensen er bare definert der (F4),
                // og det gjelder alle tall og uttrykk en kommando tar etter funksjonen.
                self.restrictions.extend(found);
            }
            ready.push(item);
        }
        // Tangenten bruker funksjonen på mengden dens. Punktet er bare definert der funksjonene
        // i det er, så de vilkårene følger svaret ut.
        if kind == Family::Tangent {
            let curve = match ready.as_slice() {
                [first, second, ..] => usize::from(cas::tangent_curve_is_second(first, second)),
                _ => 0,
            };
            // Et punkt like ved grafen ligger ikke på den når tallene slik de er skrevet, sier det.
            // Raden regner på de samme tallene (#280).
            let at = 1 - curve;
            if let (Some(Expr::Symbol(point)), Some(Expr::Tuple(_))) = (args.get(at), ready.get(at))
                && let Some(exact) = self.lookup.exact_point(point)
                && cas::beside_when_exact(&ready[curve], &ready[at], &exact)
            {
                ready[at] = exact;
            }
            for (index, found) in tangent_domains.into_iter().enumerate() {
                if index == curve {
                    let item = std::mem::replace(&mut ready[index], Expr::int(0));
                    refuse_sequence(kind, name, view, &item, &found)?;
                    ready[index] = self.restricted(name, item, found)?;
                } else {
                    self.restrictions.extend(found);
                }
            }
        }
        // `Bytt(f(x) + x; x, 3)`: betingelsene får det samme byttet, og en verdi utenfor mengden
        // er en feil (#150).
        if !substituted.is_empty() {
            let pairs =
                substitution_pairs(&ready[1..]).ok_or_else(|| msg!("fn.domainNotCarried"))?;
            for written in substituted {
                let condition = substitute(&written, &pairs);
                match cas::decide(&condition) {
                    Some(true) => {}
                    Some(false) => {
                        let free = written.free_symbols();
                        let (var, value) =
                            pairs.iter().find(|(v, _)| free.contains(v)).unwrap_or(&pairs[0]);
                        return Err(undefined_at(var, value));
                    }
                    None => self.restrictions.push(condition),
                }
            }
        }
        // `Deriver(g(s))`: variabelen er den funksjonen kalles med, ikke en bokstav i uttrykket (N2).
        if kind == Family::Derivative
            && let [Expr::Call { name: function, args: call }] = args
            && let [Expr::Symbol(variable)] = call.as_slice()
            && self.lookup.binding(variable).is_none()
            && !is_builtin_function(function)
            && matches!(
                self.lookup.binding(function),
                Some(Binding::Function { params, .. }) if params.len() == 1
            )
        {
            ready.push(Expr::Symbol(variable.clone()));
        }
        // `Løs(f = b)` med `f(t) := t^2` løses for `t`, variabelen til funksjonen (E65). Bare for
        // én likning: et likningssett løses for alle ukjente.
        if solves
            && !system
            && let [written] = args
            && !matches!(written, Expr::List(_))
            && let Some(var) =
                self.own_variable(common_first.as_ref().unwrap_or(written), bound, &inner)
            && let Some(equation) = ready.first()
            && equation.free_symbols().contains(&var)
            && equation.free_symbols().len() > 1
        {
            ready.push(Expr::options(vec![Expr::Symbol(var)]));
        }
        // Bare ekte integraler (`Integral`, og `IntegralMellom` som blir det); `Taylor` er også i
        // familien, men tar et punkt og en grad (kontroll S17 F2).
        // Med en grense som ikke er et tall, gir integralet mengden videre (`A(t) := Integral(f; 0,
        // t)` får `0 <= t <= 1`, #152); uten grenser følger mengden til funksjonen svaret.
        if matches!(cas::command_op(name), Some(CasOp::Integral)) {
            let whole: Vec<Expr> = integrand_domain.iter().chain(&value_domain).cloned().collect();
            match piecewise::integral_within(&ready, &whole)? {
                Some(inherited) => self.restrictions.extend(inherited),
                None => {
                    carried.extend(value_domain);
                    self.restrictions.extend(integrand_domain);
                    if let Some(Expr::Assign { params: Some(params), pieces, .. }) = ready.first()
                        && let ([_], [piece]) = (params.as_slice(), pieces.as_slice())
                    {
                        self.restrictions.extend(piece.condition.clone());
                    }
                }
            }
        }
        // `Grense(f(x); x, 2)` og `Taylor(f; 2, 2)` med `f` på `[0, 1]`: punktet må ligge i
        // mengden, for `Taylor` inne i den (#150).
        if cas::command_op(name) == Some(CasOp::Limit) {
            at_infinity(name, &mut ready)?;
        }
        if let Some(op @ (CasOp::Limit | CasOp::Taylor)) = cas::command_op(name)
            && let Some(Expr::Assign { params: Some(params), pieces, .. }) = ready.first()
            && let ([var], [Piece { condition: Some(condition), .. }]) =
                (params.as_slice(), pieces.as_slice())
        {
            let point = match &ready[1..] {
                [Expr::Symbol(_), point, ..]
                    if ready.len() >= 3 + usize::from(op == CasOp::Taylor) =>
                {
                    point
                }
                [point, ..] => point,
                [] => return Err(msg!("fn.domainNotCarried")),
            };
            if op == CasOp::Taylor {
                match piecewise::holds_at(condition, var, point, false) {
                    Some(true) => {}
                    Some(false) => return Err(undefined_at(var, point)),
                    None => return Err(msg!("fn.domainNotCarried")),
                }
                // I et endepunkt finnes ingen omegn.
                if piecewise::holds_at(condition, var, point, true) != Some(true) {
                    return Err(msg!("cas.taylorUndefined"));
                }
            } else {
                // `Grense(f(x); x, 1, -)` går mot endepunktet fra innsiden og er med; fra
                // utsiden finnes ikke grensen (review S23b F2).
                let above = match ready.get(3) {
                    Some(Expr::Text(t)) if t == "+" => Some(true),
                    Some(Expr::Text(t)) if t == "-" || t == "−" => Some(false),
                    _ => None,
                };
                match piecewise::approachable(condition, var, point, above) {
                    Some(piecewise::Approach::Inside) => {}
                    Some(piecewise::Approach::Outside) => return Err(undefined_at(var, point)),
                    Some(piecewise::Approach::WrongSide) => {
                        return Err(msg!(
                            "cas.limitSideOutsideDomain",
                            variable = var,
                            value = setika_expr::display_text(point)
                        ));
                    }
                    None => return Err(msg!("fn.domainNotCarried")),
                }
            }
        }
        if kind == Family::Tangent
            && self.graph.is_none()
            && let [_, Expr::Assign { pieces, .. }] = ready.as_slice()
            && pieces.len() > 1
        {
            return cas::computed_scope(|| self.piecewise_tangent(name, &ready));
        }
        if let Some(Expr::Assign { pieces, .. }) = ready.first()
            && pieces.len() > 1
            && self.graph.is_none()
        {
            return cas::computed_scope(|| self.piecewise_command(name, &ready));
        }
        // Grafen spør etter skjøtene i en delt funksjon for seg; bitene spørres hver for seg.
        if let Some(query) = &mut self.graph
            && let Some(op @ (CasOp::Inflection | CasOp::StationaryInflection | CasOp::Extremum)) =
                cas::command_op(name)
            && let Some(Expr::Assign { name: written, params: Some(params), pieces }) =
                ready.first()
            && let [var] = params.as_slice()
            && pieces.len() > 1
        {
            let label = if written.is_empty() { name } else { written };
            let found: Vec<(Expr, Option<cas::PointKind>)> = match op {
                CasOp::Extremum => piecewise::seam_extrema(pieces, var, label)?
                    .into_iter()
                    .map(|(point, kind)| (point, Some(kind)))
                    .collect(),
                _ => piecewise::seam_points(pieces, var, label, op)?
                    .into_iter()
                    .map(|point| (point, None))
                    .collect(),
            };
            let range = match query.at {
                cas::Where::Whole => None,
                cas::Where::Range(a, b) | cas::Where::View(a, b) => Some((a, b)),
            };
            let mut points: Vec<cas::GraphPoint> = found
                .iter()
                .filter_map(|(p, kind)| match p {
                    Expr::Tuple(xy) => match xy.as_slice() {
                        [x, y] => Some(cas::GraphPoint {
                            x: eval_f64(x, &EmptyEnv).ok()?,
                            y: eval_f64(y, &EmptyEnv).ok()?,
                            kind: *kind,
                        }),
                        _ => None,
                    },
                    _ => None,
                })
                .filter(|p| range.is_none_or(|(a, b)| p.x >= a && p.x <= b))
                .collect();
            points.sort_by(|a, b| a.x.total_cmp(&b.x));
            query.answer = Some(cas::GraphPoints { points, complete: true, ..Default::default() });
            return Ok(Expr::List(Vec::new()));
        }
        if let Some(query) = &mut self.graph
            && matches!(
                cas::command_op(name),
                Some(
                    CasOp::Roots
                        | CasOp::Extremum
                        | CasOp::StationaryInflection
                        | CasOp::Inflection
                )
            )
        {
            let points = cas::eval_graph(name, &ready, query.at).map_err(|e| e.message())?;
            query.answer = Some(points);
            return Ok(Expr::List(Vec::new()));
        }
        // En funksjonsparameter kan få en kompleks verdi ved kallet.
        if complex_part(name)
            && ready.iter().any(|arg| arg.free_symbols().iter().any(|s| bound.contains(s)))
        {
            return Ok(Expr::call(name, ready));
        }
        // Første argument slik det står skrevet: `Løs` leser antall ledd i rekker der (L2-C-1),
        // med kjente verdier satt inn i grensene (T4-G-3).
        let written = match args.first() {
            Some(w) => Some(self.known_in_bounds(w, bound, &inner, depth)?),
            None => None,
        };
        let result = match &written {
            Some(written) => cas::eval_command_written(name, &ready, cas::Mode::Exact, written),
            None => cas::eval_command(name, &ready, cas::Mode::Exact),
        }
        .map_err(|e| e.message())?;
        let result = match result {
            Expr::Assign { params: Some(_), mut pieces, .. } if pieces.len() == 1 => {
                pieces.remove(0).value
            }
            other => other,
        };
        Ok(cas::with_conditions(result, carried))
    }

    /// Funksjonen eller likningen `item` med ulikhetene `found` fra funksjonene som er satt inn i
    /// den, som `variabel ↦ item` med ulikhetene om variabelen som definisjonsmengde: samme form
    /// som en funksjon gitt ved navn. Ulikheter om andre bokstaver (`f(a)*x`) er vilkår for
    /// svaret og følger det ut.
    fn restricted(&mut self, name: &str, item: Expr, found: Vec<Expr>) -> Result<Expr, Message> {
        if found.is_empty() {
            return Ok(item);
        }
        let (name, params, pieces) = match item {
            Expr::Assign { name, params: Some(params), pieces } => (name, params, pieces),
            other => {
                let free = other.free_symbols();
                // `f(x) = y` med `f` på en mengde: mengdens ulikheter hører til systemet, så
                // en gren utenfor mengden ikke kommer med (N1). Det samme når likningen selv ikke
                // har variabelen: `Invers(f) = 2`, og `f(x) = a` der `f` er et tall.
                let own = free.len() == 1 && found.iter().all(|c| c.free_symbols() == free);
                if !own && matches!(cas::command_op(name), Some(CasOp::Solve | CasOp::ComplexSolve))
                {
                    return Ok(Expr::List(std::iter::once(other).chain(found).collect()));
                }
                let var = cas::default_variable(&free).map_err(|e| e.message())?;
                (String::new(), vec![var], vec![Piece::plain(other)])
            }
        };
        let [var] = params.as_slice() else { return Err(msg!("fn.domainNotCarried")) };
        let (inside, others): (Vec<_>, Vec<_>) =
            found.into_iter().partition(|c| c.free_symbols().contains(var));
        self.restrictions.extend(others);
        if inside.is_empty() {
            return Ok(Expr::Assign { name, params: Some(params), pieces });
        }
        let pieces = pieces
            .into_iter()
            .map(|p| {
                let all: Vec<Expr> =
                    p.condition.into_iter().chain(inside.iter().cloned()).collect();
                // `0 <= x - 1` fra `f(x - 1)` skrives som en grense på variabelen når det går.
                let condition =
                    piecewise::carried_domain(&all, var).unwrap_or_else(|_| all_of(all));
                Piece::new(p.value, condition)
            })
            .collect();
        Ok(Expr::Assign { name, params: Some(params), pieces })
    }

    /// `Integral(f; t, a, b)` med definisjonene satt inn, men uten å regnes ut: `Deriver` av et
    /// integral med variabel grense bruker analysens fundamentalteorem, og integranden trenger
    /// ikke ha en antiderivert.
    fn unevaluated_integral(
        &mut self,
        integral: &Expr,
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        let Expr::Call { name, args } = integral else {
            return self.walk(integral, bound, keep, depth);
        };
        let mut inside = keep.clone();
        inside.extend(command_variables(Family::Integral, args, self.lookup));
        let walked = args
            .iter()
            .enumerate()
            .map(|(i, a)| self.walk(a, bound, if i < 2 { &inside } else { keep }, depth))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Expr::call(name.clone(), walked))
    }

    /// Differensiallikningen med dokumentets verdier satt inn for parametrene.
    fn ode(
        &mut self,
        args: &[Expr],
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        let mut inner = keep.clone();
        let own = command_variables(Family::Ode, args, self.lookup);
        inner.extend(own.iter().cloned());
        let outer = self.ode_names.clone();
        self.ode_names.extend(own);
        // En likning skrevet øverst i argumentet kan være lest som en tilordning.
        let ready = self.walk_all(args, bound, &inner, depth);
        self.ode_names = outer;
        cas::solve_ode(&ready?).map_err(|e| e.message())
    }

    /// Argumentene til en regresjon med innsatte navn, valgene etter semikolon som egen gruppe.
    /// I en egen modell settes ingen navn inn i modellen: de er variabelen og konstantene.
    fn walk_regression(
        &mut self,
        model: fit::Model,
        args: &[Expr],
        keep: &Names,
        depth: u32,
    ) -> Result<Vec<Expr>, Message> {
        if model == fit::Model::Custom {
            let (data, written) = fit::custom_parts(args)?;
            let mut walked = self.walk_all(data, &Names::new(), keep, depth)?;
            let own: Names = written.free_symbols().into_iter().collect();
            walked.push(Expr::options(vec![self.walk(written, &own, keep, depth)?]));
            return Ok(walked);
        }
        let (main, options) = Expr::call_groups("", args);
        let mut walked = self.walk_all(main, &Names::new(), keep, depth)?;
        if let Some(options) = options {
            walked.push(Expr::options(self.walk_all(options, &Names::new(), keep, depth)?));
        }
        Ok(walked)
    }

    fn walk_all(
        &mut self,
        args: &[Expr],
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Vec<Expr>, Message> {
        args.iter().map(|a| self.walk(a, bound, keep, depth)).collect()
    }

    fn list(
        &mut self,
        op: lists::Op,
        name: &str,
        args: &[Expr],
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        // Oppsummeringer på en funksjon (E107): `Maks(f)` og `Min(f)` er største og minste verdi,
        // `Maks(f, a, b)` peker på definisjonsmengden, og de andre tar ikke funksjoner.
        let extreme = matches!(op, lists::Op::Max | lists::Op::Min);
        let on_values = op.summarizes()
            && !matches!(op, lists::Op::Sum | lists::Op::Product | lists::Op::Count);
        if extreme && let [arg] = args {
            self.refuse_recursive(name, &[], arg, &[bound, keep])?;
        }
        // `Maks(m(x))` og `Maks(2*m(x) + 1)` med delt forskrift: bitene kan ikke velges før x er
        // kjent, så uttrykket deles som i de andre kommandoene, og verdiene sammenlignes (#138).
        if on_values
            && let [arg, rest @ ..] = args
            && matches!(rest.len(), 0 | 2)
            && rest.iter().all(|e| e.free_symbols().is_empty())
            && !matches!(arg, Expr::Symbol(_) | Expr::List(_))
        {
            let outer = std::mem::take(&mut self.restrictions);
            let lifted = self.lift(arg, bound, keep, depth);
            let found = std::mem::replace(&mut self.restrictions, outer);
            if let Some(piecewise::Lifted { var, pieces }) = lifted? {
                match (extreme, rest) {
                    (true, []) => {}
                    (true, _) => return Err(msg!("list.summaryInterval", name = name)),
                    (false, _) => return Err(msg!("list.summaryFunction", name = name)),
                }
                let own = std::slice::from_ref(&var);
                let pieces = somewhere(carried(pieces, &found, Some(own), self.lookup)?)?;
                return piecewise::global_value(&pieces, &var, op == lists::Op::Max, name);
            }
        }
        // `f'` alene er `f'(x)`, og har mengden og bitene til `f`.
        if on_values
            && let [Expr::Symbol(s), rest @ ..] = args
            && !bound.contains(s)
            && !keep.contains(s)
            && let Some(var) = derived_parameter(s, self.lookup)
        {
            let call = Expr::call(s.clone(), vec![Expr::Symbol(var)]);
            let args = [&[call], rest].concat();
            return self.list(op, name, &args, bound, keep, depth);
        }
        if op.summarizes()
            && let [Expr::Symbol(s), rest @ ..] = args
            && (rest.is_empty() || on_values && rest.len() == 2)
            && !bound.contains(s)
            && !keep.contains(s)
            && let Some(Binding::Function { params, pieces }) = self.binding(s, depth)?
            && let [var] = params.as_slice()
        {
            return match (extreme, rest) {
                (true, []) => {
                    let parts = self.extreme_parts(s, var, &pieces, keep, depth)?;
                    piecewise::global_value(&parts, var, op == lists::Op::Max, name)
                }
                (true, _) => Err(msg!("list.summaryInterval", name = name)),
                (false, _) => Err(msg!("list.summaryFunction", name = name)),
            };
        }
        // Et navn uten verdi er ikke en liste. Lista kan ha stått i en rad som nå feiler, og da er
        // `Sum(liste1)` ikke `liste1` og `Antall(liste1)` ikke 1. `x` er variabelen i et uttrykk.
        if op.summarizes()
            && let [Expr::Symbol(s)] = args
            && s != "x"
            && !bound.contains(s)
            && !keep.contains(s)
            && !self.lookup.defines(s)
            && self.binding(s, depth)?.is_none()
        {
            return Err(msg!("list.notAList", name = s));
        }
        let walked = if op == lists::Op::Zip {
            let names = lists::zip_names(args)?;
            // Sett inn leddene før kommandoer som Derivert regnes ut.
            let mut out = vec![self.running_term(&args[0], &names, bound, keep, depth)?];
            for pair in args[1..].as_chunks::<2>().0 {
                out.push(pair[0].clone());
                out.push(self.walk(&pair[1], bound, keep, depth)?);
            }
            let expanded = lists::apply(op, name, &out)?;
            if size(&expanded) > MAX_NODES {
                return Err(too_large());
            }
            return self.walk(&expanded, bound, keep, depth + 1);
        } else if op == lists::Op::Filter {
            // Variabelen i vilkåret settes inn ledd for ledd, ikke fra definisjonene.
            let args = &lists::with_coordinates(args);
            let mut inner = keep.clone();
            inner.extend(lists::bound_in_filter(args, self.lookup));
            let mut out = vec![
                self.walk(&args[0], bound, keep, depth)?,
                self.walk(&args[1], bound, &inner, depth)?,
            ];
            out.extend(args.get(2).cloned());
            out
        } else if on_values {
            // Definisjonsmengden til en funksjon som kalles med variabelen (`Maks(h(x))`), følger
            // med til største og minste verdi. Uten den regnes hele tallinja (#69).
            let outer = std::mem::take(&mut self.restrictions);
            let walked = self.walk_all(args, bound, keep, depth);
            let found = std::mem::replace(&mut self.restrictions, outer);
            let walked = walked?;
            if let Some(message) = piecewise::summary_of_expression(op, name, &walked, &found) {
                return message;
            }
            self.restrictions.extend(found);
            walked
        } else {
            let walked = self.walk_all(args, bound, keep, depth)?;
            // `Sum(l)` med `l` ukjent er ikke «ett ledd»: i `f(l) := Sum(l)` skal `f({1, 2, 3})` være
            // 6, og summen av leddet `l` er `l`.
            if op.summarizes()
                && let [e] = walked.as_slice()
                && piecewise::function_like(e)
            {
                return Err(msg!("list.summaryFunction", name = name));
            }
            walked
        };
        // Regning med lister (`2L`, `L^2`) er selv en liste.
        let walked = walked
            .iter()
            .map(|a| cas::lower_vectors(a).map_err(|e| e.message()))
            .collect::<Result<Vec<_>, _>>()?;
        lists::apply(op, name, &walked)
    }

    fn regression(
        &mut self,
        command: fit::Command,
        args: &[Expr],
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        let var = bound.iter().next().cloned().unwrap_or_else(|| "x".to_owned());
        let fit::Command::RSquared = command else {
            let fit::Command::Fit(model) = command else { unreachable!() };
            let walked = self.walk_regression(model, args, keep, depth)?;
            let fitted = fit::expression(model, &walked, &var)?;
            if !fit::is_exact(model, &walked, &fitted, &var) {
                cas::raise_approximation(cas::Approximation::Rounded);
            }
            return Ok(fitted);
        };
        // `Forklaringsgrad(f)` eller `Forklaringsgrad(RegLin(l))`: dataene står i regresjonen.
        let (data, function, written) = match args {
            [model] => {
                let written = match model {
                    Expr::Symbol(f) => self.lookup.definition(f),
                    other => Some(other.clone()),
                };
                let call = written.map(|e| match e.assigned_value() {
                    Some(value) => value.clone(),
                    None => e,
                });
                let Some(Expr::Call { name, args }) = &call else {
                    return Err(msg!("fit.input"));
                };
                let Some(fit::Command::Fit(kind)) = fit::claims(name, args, self.lookup) else {
                    return Err(msg!("fit.input"));
                };
                let walked = self.walk_regression(kind, args, keep, depth)?;
                (fit::points(kind, &walked)?.0, model.clone(), walked)
            }
            [] => return Err(msg!("fit.input")),
            // `Forklaringsgrad(data; f)`: funksjonen står etter semikolonet.
            _ => match Expr::call_groups("", args) {
                (data, Some([function])) if !data.is_empty() => {
                    let walked = self.walk_all(data, &Names::new(), keep, depth)?;
                    (fit::r_squared_data(&walked)?, function.clone(), walked)
                }
                (data, None) => {
                    let name =
                        commands::norwegian(Op::Regression(commands::RegressionOp::RSquared));
                    let mut written = data[..data.len() - 1].to_vec();
                    written.push(Expr::options(vec![data[data.len() - 1].clone()]));
                    let example = setika_expr::to_text(&Expr::call(name, written));
                    return Err(msg!("parse.optionsSemicolon", name = name, example = example));
                }
                _ => return Err(msg!("fit.input")),
            },
        };
        let (var, body) = match &function {
            Expr::Symbol(f) => match self.binding(f, depth)? {
                Some(Binding::Function { params, pieces }) if params.len() == 1 => {
                    let [piece] = pieces.as_slice() else {
                        return Err(msg!("fn.piecewiseUnsupported", name = f));
                    };
                    let var = params[0].clone();
                    let inner = Names::from([var.clone()]);
                    (var, self.walk(&piece.value, &inner, keep, depth + 1)?)
                }
                // `g = RegLin(L)`: navnet står for uttrykket, som om det sto skrevet.
                Some(Binding::Value(_)) => self.model_body(&function, keep, depth)?,
                _ => return Err(msg!("fn.notOneVariable", name = f)),
            },
            other => self.model_body(other, keep, depth)?,
        };
        let value = fit::r_squared(&data, &body, &var)?;
        // Regnet med flyttall. Bare når modellen går gjennom alle punktene, er 1 eksakt.
        if !fit::passes_through(&written, &data, &body, &var) {
            cas::raise_approximation(cas::Approximation::Rounded);
        }
        number(value)
    }

    /// En modell skrevet som uttrykk, og variabelen den er en funksjon av: den ene bokstaven som
    /// står igjen, ellers `x`.
    fn model_body(
        &mut self,
        model: &Expr,
        keep: &Names,
        depth: u32,
    ) -> Result<(String, Expr), Message> {
        let body = self.walk(model, &Names::from(["x".to_owned()]), keep, depth)?;
        let free = body.free_symbols();
        let var = match free.first() {
            Some(only) if free.len() == 1 => only.clone(),
            _ => "x".to_owned(),
        };
        Ok((var, body))
    }

    fn series(
        &mut self,
        kind: Series,
        name: &str,
        args: &[Expr],
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        let flat = series_flat(kind, args);
        let args: &[Expr] = &flat;
        let Some((var, body)) = series_body(args) else {
            return Err(msg!("fn.secondVariable", name = name));
        };
        let body = self.running_term(&body, std::slice::from_ref(&var), bound, keep, depth)?;
        let mut inner = keep.clone();
        inner.insert(var.clone());
        let limits = args[2..]
            .iter()
            .map(|a| self.walk(a, bound, keep, depth))
            .collect::<Result<Vec<_>, _>>()?;
        let numbers: Option<Vec<f64>> =
            limits.iter().map(|e| eval_f64(e, &EmptyEnv).ok().filter(|v| v.is_finite())).collect();
        // Lukkede former når leddene ikke kan telles opp.
        let countable = numbers
            .as_ref()
            .is_some_and(|n| (n[1] - n[0]) / n.get(2).copied().unwrap_or(1.0) < MAX_TERMS);
        let closed_form = match kind {
            Series::Sum => Some(cas::sum as fn(&Expr, &Expr, &Expr, &Expr) -> cas::Result<Expr>),
            Series::Product => Some(cas::product as _),
            Series::Sequence => None,
        };
        let before = self.restrictions.len();
        if let Some(closed_form) = closed_form.filter(|_| args.len() == 4 && !countable) {
            let term = self.open_term(&body, &var, &limits, bound, &inner, depth)?;
            let term = cas::lower_vectors(&term).unwrap_or(term);
            // En divergent rekke skal gi feilmelding, ikke bli stående uregnet.
            let infinite = limits.iter().any(|l| match l {
                Expr::Unary { op: UnaryOp::Neg, expr } => {
                    **expr == Expr::Constant(Constant::Infinity)
                }
                other => *other == Expr::Constant(Constant::Infinity),
            });
            match closed_form(&term, &Expr::symbol(var.clone()), &limits[0], &limits[1]) {
                Ok(closed) => return Ok(closed),
                Err(e) if infinite => return Err(e.message()),
                Err(_) => self.restrictions.truncate(before),
            }
        }
        let Some(numbers) = numbers else {
            // Ukjente grenser: la uttrykket stå.
            let body = self.open_term(&body, &var, &limits, bound, &inner, depth)?;
            let mut options = vec![Expr::symbol(var)];
            options.extend(limits);
            return Ok(match kind {
                Series::Sequence => {
                    let mut out = vec![body];
                    out.extend(options);
                    Expr::call(name, out)
                }
                _ => Expr::call(name, vec![body, Expr::options(options)]),
            });
        };
        let (from, to) = (numbers[0], numbers[1]);
        let step = numbers.get(2).copied().unwrap_or(1.0);
        if kind != Series::Sequence && (from.fract() != 0.0 || to.fract() != 0.0) {
            return Err(msg!("fn.integerBounds", name = name));
        }
        if step == 0.0 {
            return Err(msg!("list.zeroStep"));
        }
        let count = ((to - from) / step + 1e-9).floor() + 1.0;
        if count > MAX_TERMS {
            return Err(too_large());
        }
        let count = count.max(0.0) as usize;
        if kind == Series::Sum
            && let Some(sum) = self.long_sum((&var, &body), (from, count), bound, keep, depth)?
        {
            return Ok(sum);
        }
        let mut terms = Vec::with_capacity(count);
        let mut total = 0;
        for k in 0..count {
            let at = number(from + step * k as f64)?;
            let term = self.term_at(&body, &var, at, bound, keep, depth)?;
            // `Sum(Avstand((k, 0), A); k, 1, 3)`: leddene er tall, ikke mål av punkter (#248).
            let mut term = cas::lower_vectors(&term).unwrap_or(term);
            // Fordelingene i en lang sum er tall her: motoren kjenner dem ikke, og summen av
            // hundrevis av kall som står, er for stor å regne videre med.
            if count > cas::EXACT_TERMS {
                term = with_distributions(&term);
            }
            // Brukerens valg 2026-12-07: leddene i en sum med desimaltall regnes som desimaltall.
            // Eksakt blir summen av mange ledd med `e^(-0.4k)` en brøk uten ende.
            if term.free_symbols().is_empty() && cas::has_decimal(&term) {
                term = cas::decimalize(&term, 15).map_err(|e| e.message())?;
            }
            total += size(&term);
            if total > 4 * MAX_NODES {
                return Err(too_large());
            }
            terms.push(term);
        }
        // Leddene settes sammen av den felles regnemåten for `Sum` og `Produkt`.
        let reduced = match kind {
            Series::Sequence => return cas::simplify(&Expr::List(terms)).map_err(|e| e.message()),
            Series::Sum => cas::reduce(lists::Op::Sum, &terms, &[]),
            Series::Product => cas::reduce(lists::Op::Product, &terms, &[]),
        };
        reduced.map_err(|e| e.message())
    }

    /// Leddet `body` i en rekke, regnet ut for `var = at`.
    fn term_at(
        &mut self,
        body: &Expr,
        var: &str,
        at: Expr,
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        let value = [(var.to_owned(), at)];
        let term = substitute(body, &value);
        let (term, broken) = watched::aside(|| self.walk(&term, bound, keep, depth));
        watched::found(broken.and_then(|_| cas::undefined_message(&value)));
        term
    }

    /// Leddet i en rekke der leddene ikke telles opp, som uttrykk i løpevariabelen `var`.
    /// Mengdene til funksjonene i det gjelder hvert ledd fra `limits[0]` til `limits[1]`. Løpe-
    /// variabelen finnes ikke i svaret, så vilkårene om den blir vilkår om grensene: en lineær
    /// ulikhet holder for alle leddene når den holder i den enden der den er strengest.
    fn open_term(
        &mut self,
        body: &Expr,
        var: &str,
        limits: &[Expr],
        bound: &Names,
        inner: &Names,
        depth: u32,
    ) -> Result<Expr, Message> {
        let before = self.restrictions.len();
        let term = self.walk(body, bound, inner, depth)?;
        let [from, to] = limits else { return Ok(term) };
        for found in self.restrictions.split_off(before) {
            if !found.free_symbols().contains(var) {
                self.restrictions.push(found);
                continue;
            }
            for condition in piecewise::each_term(&found, var, from, to)? {
                self.restrictions.push(condition);
            }
        }
        Ok(term)
    }

    /// `Sum` av tall med så mange ledd at svaret kan bli desimaltall ([`cas::LongSum`]). `None` for
    /// få ledd, og når et ledd ikke er et eksakt tall.
    fn long_sum(
        &mut self,
        (var, body): (&str, &Expr),
        (from, count): (f64, usize),
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Option<Expr>, Message> {
        if count <= cas::EXACT_TERMS {
            return Ok(None);
        }
        let mut sum = cas::LongSum::default();
        for k in 0..count {
            let at = number(from + k as f64)?;
            let term = self.term_at(body, var, at, bound, keep, depth)?;
            if cas::has_decimal(&term) || eval_f64(&term, &EmptyEnv).is_err() {
                return Ok(None);
            }
            sum.add(term).map_err(|e| e.message())?;
        }
        sum.finish(None).map(Some).map_err(|e| e.message())
    }
}

/// Står det en rekke eller et produkt som ikke er regnet ut, i uttrykket?
fn has_standing_series(e: &Expr) -> bool {
    matches!(e, Expr::Call { name, args } if series(name, args).is_some())
        || e.children().into_iter().any(has_standing_series)
}

/// Uttrykket der fordelingene med tall som argumenter er regnet ut.
fn with_distributions(e: &Expr) -> Expr {
    if let Expr::Call { name, args } = e
        && let Some(value) = crate::distributions::value(name, args)
        && let Some(value) = setika_expr::Number::decimal(value)
    {
        return Expr::Number(value);
    }
    e.map_children(with_distributions)
}

/// `Integral(f; t, a, b)` med en variabel som andre argument.
fn is_integral_of_variable(e: &Expr) -> bool {
    matches!(e, Expr::Call { name, args }
        if args.len() == 4
            && matches!(args[1], Expr::Symbol(_))
            && cas::command_op(name) == Some(CasOp::Integral))
}

/// Er `name` `Toppunkt` (uansett store og små bokstaver)?
fn is_local_maximum(name: &str) -> bool {
    use setika_expr::commands::{self, CasOp, Op, Owner};
    commands::find_any_case(Owner::Cas, name).is_some_and(|c| c.op == Op::Cas(CasOp::LocalMaximum))
}

/// Kravene de andre koordinatene i `items` stiller, og som `item` alene ikke viser: `x(r(t))` med
/// `r(t) := [t^2, sqrt(t)]` finnes bare for `t ≥ 0`, der punktet finnes.
fn lost_beside(items: &[Expr], item: &Expr) -> Vec<Expr> {
    let whole = items.iter().cloned().reduce(|a, b| Expr::binary(BinaryOp::Add, a, b));
    whole.map_or_else(Vec::new, |whole| cas::lost_conditions(&whole, item, None))
}
