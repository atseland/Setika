//! Symbolske uttrykk: CAS-kommandoer (`Deriver(f)`, `Løs(x^2 = 4)`), summer og følger, og
//! deriverte skrevet `f'(x)`.
//!
//! [`evaluate`] setter inn definisjonene fra et [`Lookup`] og lar `setika-cas` regne ut svaret.
//! Konstruksjonen bruker det for avhengige objekter (kommandoen lagres, svaret regnes ut på nytt
//! når noe endres), og CAS-visningen bruker det med sine egne definisjoner.

use setika_expr::Message;
use setika_expr::msg;
use std::collections::BTreeSet;

use setika_cas as cas;
use setika_expr::commands::{self, CasOp, Op, Owner};
use setika_expr::{
    BinaryOp, Constant, EmptyEnv, Env, Expr, Piece, UnaryOp, eval_f64, is_builtin_function,
};

use crate::angles;
use crate::command::is_command as is_geo_command;
use crate::construction::{State, literal};
use crate::expression::{self, GeoEnv};
use crate::{Construction, Definition, GeoError, ObjectId, ObjectKind};
use crate::{fit, lists, vectors};

/// Dypeste kjede av definisjoner som settes inn i hverandre.
const MAX_DEPTH: u32 = 32;
/// Flere noder enn dette gir ikke et svar.
const MAX_NODES: usize = 5_000;
/// Flest ledd i en sum, et produkt eller en følge.
const MAX_TERMS: f64 = 1_000.0;
/// Gjeldende siffer i tall som hentes fra konstruerte objekter.
const DIGITS: usize = 12;

mod evaluator;
mod families;
mod inverse;
mod kinds;
mod piecewise;
mod scan;
mod sealed;
mod sequence;
mod state;
mod watched;
mod whole;

pub use evaluator::substitution_pairs;
pub(crate) use evaluator::undefined_at;
pub(crate) use families::calls_engine;
pub use families::contains;
pub(crate) use families::is_solution;
pub(crate) use kinds::{
    check, computed_curve, derive, figure, matrix_value, result_parameter, takes_over,
};
pub use kinds::{derivative_form, without_rewrites};
pub(crate) use scan::scan;
use sealed::Sealed;
use sequence::Tables;
pub use sequence::{MAX_INDEX, Sequence};
pub use state::lookup;
pub(crate) use state::{AsWritten, FunctionsOnly, StateLookup, lost_in};
pub use watched::watched;

use evaluator::Evaluator;
use families::{
    Family, Reading, between, command_variables, command_view, derived_function, derived_parameter,
    explicit_variables, family, is_command_call, primed, reading, series, series_body, series_flat,
};
use setika_expr::commands::SeriesOp as Series;

type Names = BTreeSet<String>;

/// Det et navn står for.
#[derive(Debug, Clone, PartialEq)]
pub enum Binding {
    Function {
        params: Vec<String>,
        /// Bitene i forskriften, i rekkefølgen eleven skrev dem. Betingelsen er definisjonsmengden:
        /// ulikheter om `params[0]` (se [`setika_expr::domain`]).
        pieces: Vec<Piece>,
    },
    /// Et uttrykk som kan vise til andre navn.
    Value(Expr),
    /// En rekursiv følge `a(n)`, regnet ut ett ledd om gangen.
    Sequence(Sequence),
    /// Navnet er et objekt som ikke kan regnes med symbolsk, eller som er udefinert.
    Unusable,
}

impl Binding {
    /// Parameterne og formelen til en funksjon med én bit. En delt forskrift har ingen felles
    /// formel; den som trenger en, må velge bit eller si fra at den ikke støttes.
    pub fn single_function(&self) -> Option<(&[String], &Expr)> {
        match self {
            Binding::Function { params, pieces } => match pieces.as_slice() {
                [piece] => Some((params, &piece.value)),
                _ => None,
            },
            _ => None,
        }
    }
}

impl Binding {
    /// Bindingen slik den kalles og deriveres: et navn på `Kurve(…)` er punktfunksjonen kurven står
    /// for (B27).
    pub(crate) fn callable(self) -> Self {
        let written = match &self {
            Binding::Value(value) => Some(value),
            Binding::Function { pieces, .. } => match pieces.as_slice() {
                [piece] => Some(&piece.value),
                _ => None,
            },
            _ => None,
        };
        match written.and_then(Expr::kurve_piece) {
            Some((param, piece)) => Binding::Function { params: vec![param], pieces: vec![piece] },
            None => self,
        }
    }
}

/// Definisjonene et uttrykk regnes ut mot.
pub trait Lookup {
    fn binding(&self, name: &str) -> Option<Binding>;

    /// Verdien av en målefunksjon (`x(A)`, `Distance(A, B)`).
    fn hook(&self, _name: &str, _args: &[Expr]) -> Option<Expr> {
        None
    }

    /// Har brukeren gitt noe dette navnet? En cellereferanse som `R2` teller ikke.
    fn defines(&self, name: &str) -> bool {
        self.binding(name).is_some()
    }

    /// Står navnet for en liste?
    fn is_list(&self, name: &str) -> bool {
        matches!(self.binding(name), Some(Binding::Value(e)) if lists::looks_like_list(&e))
    }

    /// Står navnet for løsningene fra en `Løs`? De er alternativer; en liste eleven har skrevet, er
    /// et likningssett.
    fn is_solutions(&self, _name: &str) -> bool {
        false
    }

    /// Står navnet for en matrise?
    fn is_matrix(&self, name: &str) -> bool {
        matches!(self.binding(name), Some(Binding::Value(Expr::Matrix(_))))
    }

    /// Definisjonen bak navnet, slik den er skrevet.
    fn definition(&self, _name: &str) -> Option<Expr> {
        None
    }

    /// Punktet navnet står for, med koordinatene slik de er skrevet, når `binding` gir flyttallene.
    fn exact_point(&self, _name: &str) -> Option<Expr> {
        None
    }
}

/// Kopi av uttrykket der `f` får bytte ut noder; ellers beholdes de.
pub(crate) fn rewrite(expr: &Expr, f: &dyn Fn(&Expr) -> Option<Expr>) -> Expr {
    f(expr).unwrap_or_else(|| expr.map_children(|e| rewrite(e, f)))
}

pub(crate) fn substitute(expr: &Expr, values: &[(String, Expr)]) -> Expr {
    rewrite(expr, &|e| match e {
        Expr::Symbol(s) => values.iter().find(|(n, _)| n == s).map(|(_, v)| v.clone()),
        _ => None,
    })
}

fn size(expr: &Expr) -> usize {
    1 + expr.children().into_iter().map(size).sum::<usize>()
}

fn simplified(expr: &Expr) -> Result<Expr, Message> {
    let simple = |e: &Expr| cas::simplify(e).map_err(|e| e.message());
    if let Some(items) = expr.vector_items() {
        return Ok(Expr::vector(items.iter().map(simple).collect::<Result<_, _>>()?));
    }
    match expr {
        Expr::Tuple(v) => Ok(Expr::Tuple(v.iter().map(simple).collect::<Result<_, _>>()?)),
        other => simple(other),
    }
}

fn too_large() -> Message {
    msg!("tooLarge")
}

fn unusable(name: &str) -> Message {
    msg!("fn.unusable", name = name)
}

/// Tallet som eksakt uttrykk, avrundet til [`DIGITS`] gjeldende siffer.
pub fn number(value: f64) -> Result<Expr, Message> {
    let rounded: f64 =
        format!("{value:.precision$e}", precision = DIGITS - 1).parse().unwrap_or(value);
    literal(rounded).map_err(|_| msg!("geo.noValueDefined"))
}

/// Navnene kommandoen regner med som variabler, og som derfor ikke settes inn selv om de er
/// definert: den ukjente i `Løs(t^2 = 4)` når `t` er en glider.
pub fn command_unknowns(expr: &Expr, lookup: &dyn Lookup) -> BTreeSet<String> {
    let Expr::Call { name, args } = expr else { return BTreeSet::new() };
    let Some(kind) = family(name) else { return BTreeSet::new() };
    command_variables(kind, &command_view(kind, args), lookup)
}

/// Er hele uttrykket én kommando? Da beholdes formen motoren gir (f.eks. faktorisert).
pub fn is_single_command(expr: &Expr, lookup: &dyn Lookup) -> bool {
    match expr {
        Expr::Call { name, args } => is_command_call(name, args, lookup),
        Expr::Assign { .. } => expr.assigned_value().is_some_and(|v| is_single_command(v, lookup)),
        _ => false,
    }
}

/// `Tangent(P, f)` med flere tangenter gjennom punktet (E21 (3)) deles i ett uttrykk per tangent,
/// `Tangent(P, f, n)`, slik tangentene fra et punkt til en sirkel er hver sin linje. Navnet går
/// til den første.
pub(crate) fn numbered_tangents(state: &State, expr: &Expr) -> Option<Vec<Expr>> {
    let (name, value) = match expr {
        Expr::Assign { name, params: None, pieces } => (Some(name), &pieces.first()?.value),
        other => (None, other),
    };
    let Expr::Call { name: call, args } = value else { return None };
    if family(call) != Some(Family::Tangent) || args.len() != 2 {
        return None;
    }
    let Ok(Expr::List(lines)) = evaluate(value, &StateLookup(state)) else { return None };
    (lines.len() > 1).then(|| {
        (1..=lines.len() as i64)
            .map(|index| {
                let numbered = Expr::call(
                    call.clone(),
                    args.iter().cloned().chain([Expr::int(index)]).collect(),
                );
                match name.filter(|_| index == 1) {
                    Some(name) => Expr::assign(name.clone(), None, numbered),
                    None => numbered,
                }
            })
            .collect()
    })
}

/// Funksjonene av én variabel som står uten argument i `expr`, skrevet i `var`: `f + 1` er
/// `f(x) + 1`. En kommando har sin egen variabel og røres ikke.
pub fn named_functions_in(var: &str, expr: &Expr, lookup: &dyn Lookup) -> Expr {
    match expr {
        Expr::Symbol(s) if s != var => {
            let function = match lookup.binding(s) {
                Some(Binding::Function { params, .. }) => params.len() == 1,
                Some(_) => false,
                None => derived_parameter(s, lookup).is_some(),
            };
            match function {
                true => Expr::call(s.clone(), vec![Expr::symbol(var)]),
                false => expr.clone(),
            }
        }
        Expr::Call { name, .. }
            if lookup.binding(name).is_none() && commands::named(name).next().is_some() =>
        {
            expr.clone()
        }
        other => other.map_children(|e| named_functions_in(var, e, lookup)),
    }
}

/// `h(x) := f + 1` med `f(t) := t^2` er `x^2 + 1`: funksjonene gitt ved navn i en definisjon er
/// skrevet i parameteren til definisjonen.
fn in_own_parameter(value: &Expr, params: Option<&[String]>, lookup: &dyn Lookup) -> Expr {
    match params {
        Some([param]) => named_functions_in(param, value, lookup),
        _ => value.clone(),
    }
}

/// Sett inn definisjonene, regn ut kommandoene og forenkle.
pub fn evaluate(expr: &Expr, lookup: &dyn Lookup) -> Result<Expr, Message> {
    let result = cas::remembering_derived(|| evaluated(expr, lookup))?;
    // Kravet til en derivert (`y = Deriver(ln(x))`, #293). Uttrykket i `y = Forenkle(x^2/x)` har kravet
    // i seg, og `y = g(x)` uten kommando leser kravet i `g`. Leses når de deriverte er glemt, som i
    // [`lost_by_command`].
    let asked = || without_rewrites(&written_out(expr, lookup));
    if relates(&result)
        && contains(expr, lookup)
        && !lost_in_answer(&asked(), &[], None, Some(&result), lookup).is_empty()
    {
        return Err(msg!("fn.equationDomain"));
    }
    Ok(result)
}

/// En likning i to ukjente (`y = f(x)`) blir et objekt med navn (`eq1`), som ikke kan ha en
/// definisjonsmengde: feil, ikke en likning uten den (kontroll S23 F2).
fn relates(result: &Expr) -> bool {
    matches!(result, Expr::Equation { .. }) && result.free_symbols().len() != 1
}

/// Kravene en derivert eller omskriving i funksjonen `body` av `params` har mistet: `1/x`, den
/// deriverte av `ln(x)`, mister `x > 0`, og `Forenkle(x^2/x)` mister `x ≠ 0`. Er det noen, må den
/// som bruker funksjonen, regne med `body` slik den er skrevet. `domain` er den oppgitte
/// definisjonsmengden.
pub fn lost_by_command(
    body: &Expr,
    params: &[String],
    domain: Option<&Expr>,
    lookup: &dyn Lookup,
) -> Vec<Expr> {
    lost_in_answer(body, params, domain, None, lookup)
}

/// Som [`lost_by_command`], når hele svaret er `answer`: `y = f'(x) + f(x)` med `f(x) := ln(x)` har
/// kravet til `f'` i logaritmen.
fn lost_in_answer(
    body: &Expr,
    params: &[String],
    domain: Option<&Expr>,
    answer: Option<&Expr>,
    lookup: &dyn Lookup,
) -> Vec<Expr> {
    fn loses(e: &Expr, lookup: &dyn Lookup) -> bool {
        let here = match e {
            Expr::Symbol(name) => derived_parameter(name, lookup).is_some(),
            Expr::Call { name, .. } => {
                family(name) == Some(Family::Derivative)
                    || cas::rewrites(name)
                    || derived_parameter(name, lookup).is_some()
            }
            _ => false,
        };
        here || e.children().into_iter().any(|c| loses(c, lookup))
    }
    if !loses(body, lookup) {
        return Vec::new();
    }
    let derived = cas::remembering_derived(|| {
        let mark = cas::derived_mark();
        let bound: Names = params.iter().cloned().collect();
        let walked = Evaluator::new(lookup).walk(body, &bound, &Names::new(), 0);
        walked.map(|_| cas::derived_since(mark)).unwrap_or_default()
    });
    // Sammenlignes når de er glemt: ellers leses kravene til funksjonen i svaret også.
    let mut lost = Vec::new();
    let conditions =
        |d: &cas::Derived| cas::lost_conditions(&d.function, answer.unwrap_or(&d.answer), domain);
    for condition in derived.iter().flat_map(conditions) {
        if !lost.contains(&condition) {
            lost.push(condition);
        }
    }
    lost
}

/// Den utregnede funksjonen `function` slik grafen skal leses, når en kommando i den har mistet
/// kravene `lost`: `1/x` tegnes bare for `x > 0` når den er den deriverte av `ln(x)`. `None` når
/// kravene ikke kan skrives som intervaller.
pub(crate) fn within_lost(function: &Expr, lost: &[Expr], lookup: &dyn Lookup) -> Option<Expr> {
    let Expr::Assign { name, params: Some(params), pieces } = function else { return None };
    if params.len() != 1 {
        return None;
    }
    let pieces = carried(pieces.clone(), lost, Some(params), lookup).ok()?;
    Some(Expr::Assign {
        name: name.clone(),
        params: Some(params.clone()),
        pieces: somewhere(pieces).ok()?,
    })
}

/// Biten `computed` innenfor kravene en derivert i `asked`, biten slik den er skrevet, har mistet.
/// Kan de ikke skrives som intervaller, står biten som den er.
fn within_own(asked: &Expr, computed: Piece, param: &str, lookup: &dyn Lookup) -> Vec<Piece> {
    let params = [param.to_owned()];
    let lost = lost_by_command(asked, &params, computed.condition.as_ref(), lookup);
    carried(vec![computed.clone()], &lost, Some(&params), lookup).unwrap_or_else(|_| vec![computed])
}

fn evaluated(expr: &Expr, lookup: &dyn Lookup) -> Result<Expr, Message> {
    let mut evaluator = Evaluator::new(lookup);
    // `y'(x) = 2y(x)` i en rad for seg: `y(x)` er den ukjente funksjonen, ikke en koordinat.
    if let Expr::Equation { .. } = expr
        && let Ok(names) = cas::ode_names(std::slice::from_ref(expr))
    {
        evaluator.ode_names = names.unknowns().into_iter().collect();
    }
    match expr {
        Expr::Assign { name, params, pieces } => {
            let mut params = params.clone();
            let bound: Names = params.iter().flatten().cloned().collect();
            // `g(x) := Hvis(x < 0, f(x), 1)` med en delt `f` må selv være delt.
            let split = params
                .as_deref()
                .filter(|_| pieces.iter().any(|p| is_if(&p.value) && splits(&p.value, lookup)))
                .map(|params| if_pieces(params, pieces));
            let pieces = split.as_ref().unwrap_or(pieces);
            let mut out = Vec::with_capacity(pieces.len());
            for piece in pieces {
                let value = in_own_parameter(&piece.value, params.as_deref(), lookup);
                let mut result = finish(&mut evaluator, &value, &bound)?;
                // `f(x) = LøsODE(…)` er høyresiden i løsningen.
                if params.is_some() && is_ode(&piece.value, evaluator.lookup) {
                    result = match result {
                        Expr::Equation { rhs, .. } => *rhs,
                        _ => return Err(msg!("geo.noLongerOneFunction")),
                    };
                }
                // `g = Hvis(x < 1, x^2, 2x)`: et navn på en delt forskrift er en funksjon av
                // variabelen i forskriften. En verdi uten variabel har ikke plass til vilkårene.
                if params.is_none()
                    && let Expr::Assign { name, params: Some(inner), pieces } = &mut result
                    && name.is_empty()
                {
                    params = Some(inner.clone());
                    for piece in pieces {
                        let value = std::mem::replace(&mut piece.value, Expr::int(0));
                        piece.value = line_function(params.as_deref(), value);
                    }
                }
                result = line_function(params.as_deref(), result);
                let mut found = std::mem::take(&mut evaluator.restrictions);
                let (result, domain) = conditions_as_domain(result, params.as_deref());
                found.extend(domain);
                let pieces = spread(result, piece, params.as_deref())?;
                out.extend(carried(pieces, &found, params.as_deref(), evaluator.lookup)?);
            }
            Ok(Expr::Assign { name: name.clone(), params, pieces: somewhere(out)? })
        }
        other => {
            let result = finish(&mut evaluator, other, &Names::new())?;
            let found = std::mem::take(&mut evaluator.restrictions);
            if found.is_empty() {
                return Ok(result);
            }
            // Er det én ukjent (`S(r) = 4`), står likningen med mengden, som en ulikhet.
            if relates(&result) {
                return Err(msg!("fn.equationDomain"));
            }
            // `f(x) + x` med `f` på en mengde: svaret står med mengden, som en funksjon uten navn.
            match result {
                Expr::Assign { name, params: Some(params), pieces } => {
                    let pieces =
                        somewhere(carried(pieces, &found, Some(&params), evaluator.lookup)?)?;
                    Ok(Expr::Assign { name, params: Some(params), pieces })
                }
                result => {
                    // Også et konstant svar (`Deriver(u)` med `u(x) := 2x`) gjelder bare på mengden.
                    let params = vec![single_variable(&found)?];
                    let pieces = somewhere(carried(
                        vec![Piece::plain(result)],
                        &found,
                        Some(&params),
                        evaluator.lookup,
                    )?)?;
                    Ok(Expr::Assign { name: String::new(), params: Some(params), pieces })
                }
            }
        }
    }
}

/// `F(x) := Integral(1/t^2; t, 1, x)` har svaret `(x - 1)/x` når `x > 0`: vilkår som gir et
/// intervall for variabelen, er definisjonsmengden til funksjonen. Andre vilkår (`x ≠ 0`, eller om
/// en annen bokstav) blir stående på svaret.
fn conditions_as_domain(result: Expr, params: Option<&[String]>) -> (Expr, Vec<Expr>) {
    let Some([param]) = params else { return (result, Vec::new()) };
    let (value, conditions) = cas::split_conditions(&result);
    let bounds: Vec<Expr> = conditions.into_iter().flat_map(evaluator::as_bounds).collect();
    match piecewise::carried_domain(&bounds, param) {
        Ok(Some(_)) => (value, bounds),
        _ => (result, Vec::new()),
    }
}

/// Den ene bokstaven ulikhetene `found` handler om.
fn single_variable(found: &[Expr]) -> Result<String, Message> {
    let free: BTreeSet<String> = found.iter().flat_map(Expr::free_symbols).collect();
    let mut free = free.into_iter();
    match (free.next(), free.next()) {
        (Some(var), None) => Ok(var),
        _ => Err(msg!("fn.domainNotCarried")),
    }
}

/// Bitene i en definisjon med mengdene `found` til funksjonene som er kalt i den, lagt til
/// betingelsen i hver bit: `g(x) := f(x - 1)` med `f` på `0 <= x <= 1` får `1 <= x <= 2` (#150).
/// `h(x) := f(x^2)` med `f` på `1 <= x <= 4` får én bit for hvert av de to intervallene. Mengden
/// kastes aldri stille; kan den ikke skrives som intervaller i parameteren, er det
/// `fn.domainNotCarried`. En bit som ikke gjelder noe sted (`g(x) := Hvis(x > 1, f(x), x)` med `f`
/// på `x < 0`), faller bort; se [`somewhere`].
fn carried(
    pieces: Vec<Piece>,
    found: &[Expr],
    params: Option<&[String]>,
    lookup: &dyn Lookup,
) -> Result<Vec<Piece>, Message> {
    if found.is_empty() {
        return Ok(pieces);
    }
    let Some(params) = params else {
        // Et navn uten parameter har ingen mengde å få. Et punkt eller en vektor på en kurve
        // (`A := Punkt(r)`, `Tangentvektor(r, A)`) har glideren sin, som holder parameteren i
        // mengden, og et navn med verdi avgjøres der; der regnes det som før. Ellers ville
        // mengden forsvunnet (`c := f(t)`, kontroll S23 F1).
        let free: BTreeSet<String> = found.iter().flat_map(Expr::free_symbols).collect();
        let on_curve = pieces
            .iter()
            .all(|p| matches!(&p.value, Expr::Tuple(_)) || p.value.vector_items().is_some());
        return match on_curve || free.iter().all(|s| lookup.binding(s).is_some()) {
            true => Ok(pieces),
            false => Err(msg!("fn.domainNotCarried")),
        };
    };
    let [param] = params else { return Err(msg!("fn.domainNotCarried")) };
    let mut out = Vec::with_capacity(pieces.len());
    for p in pieces {
        // `Invers(f)` har betingelsen sin både i svaret og i restriksjonene (for `Løs` rundt).
        let extra: Vec<&Expr> = found.iter().filter(|c| p.condition.as_ref() != Some(*c)).collect();
        if extra.is_empty() {
            out.push(p);
            continue;
        }
        if matches!(p.value, Expr::Assign { .. }) {
            return Err(msg!("fn.domainNotCarried"));
        }
        let conditions: Vec<Expr> = extra.into_iter().cloned().chain(p.condition).collect();
        let places = piecewise::where_holds(&conditions, param)
            .ok_or_else(|| msg!("fn.domainNotCarried"))?;
        out.extend(places.into_iter().map(|place| Piece::new(p.value.clone(), place)));
    }
    Ok(out)
}

/// Bitene fra [`carried`] når minst én av dem gjelder et sted.
fn somewhere(pieces: Vec<Piece>) -> Result<Vec<Piece>, Message> {
    match pieces.is_empty() {
        true => Err(msg!("fn.domainNotCarried")),
        false => Ok(pieces),
    }
}

/// Verdien i en funksjonsdefinisjon. En linjelikning `y = 4x - 13` som en kommando gir (`Tangent`,
/// også gjennom `$n`) er funksjonen `4x - 13`: `t(x) := Tangent(4, f)` gir `t(x) = 4x - 13` og en graf
/// (T35). Det samme gjelder en linjelikning skrevet ut, `g(x) := y = 2x + 1` (R2, se
/// `Construction::shape_input`). Bare med én parameter som ikke er `y`, og når `y` ikke står på
/// høyre side.
pub(crate) fn line_function(params: Option<&[String]>, value: Expr) -> Expr {
    match (params, value) {
        (Some([p]), Expr::Equation { lhs, rhs })
            if p != "y"
                && matches!(&*lhs, Expr::Symbol(y) if y == "y")
                && !rhs.free_symbols().contains("y") =>
        {
            *rhs
        }
        (_, value) => value,
    }
}

/// Punktene `Nullpunkt(…)` eller `Ekstremalpunkt(…)` gir, som tall, med definisjonene satt inn og
/// funksjonenes definisjonsmengder med. Svaret sier om det er tilnærmet og om søket så alt.
pub fn graph_points(
    expr: &Expr,
    lookup: &dyn Lookup,
    at: cas::Where,
) -> Result<cas::GraphPoints, Message> {
    let mut evaluator = Evaluator::new(lookup);
    evaluator.graph = Some(evaluator::GraphQuery { at, answer: None });
    evaluator.walk(expr, &Names::new(), &Names::new(), 0)?;
    evaluator.graph.and_then(|q| q.answer).ok_or_else(|| msg!("cas.cannotSolve"))
}

/// Bitene en definisjon får av en bit `piece` hvis svar er `result`. Er svaret selv en delt
/// forskrift (`g(x) := f(x) + 1`), blir bitene definisjonens egne, innenfor betingelsen til `piece`.
fn spread(result: Expr, piece: &Piece, params: Option<&[String]>) -> Result<Vec<Piece>, Message> {
    let Expr::Assign { name, params: Some(inner), pieces } = result else {
        return Ok(vec![Piece::new(result, piece.condition.clone())]);
    };
    let rename = match (params, inner.as_slice()) {
        (Some([own]), [var]) if own != var => Some((var.clone(), Expr::symbol(own.clone()))),
        (Some([_]), [_]) | (None, [_]) => None,
        _ if !name.is_empty() => {
            return Ok(vec![Piece::new(Expr::Assign { name, params: Some(inner), pieces }, None)]);
        }
        _ => return Err(msg!("fn.piecewiseUnsupported", name = "")),
    };
    if params.is_none() && !name.is_empty() {
        return Ok(vec![Piece::new(Expr::Assign { name, params: Some(inner), pieces }, None)]);
    }
    let rename = |e: &Expr| match &rename {
        Some(pair) => substitute(e, std::slice::from_ref(pair)),
        None => e.clone(),
    };
    let var = params.unwrap_or(&inner).first().map_or("", String::as_str);
    Ok(pieces
        .into_iter()
        .filter_map(|p| {
            let own = p.condition.as_ref().map(rename);
            let condition = piecewise::both(piece.condition.clone(), own, var)?;
            Some(Piece::new(rename(&p.value), condition))
        })
        .collect())
}

/// Bruker uttrykket en delt funksjon eller `Hvis`, slik at det selv er delt?
fn splits(expr: &Expr, lookup: &dyn Lookup) -> bool {
    let named = |name: &String| Evaluator::new(lookup).is_piecewise(name);
    match expr {
        Expr::Symbol(name) => named(name),
        Expr::Call { name, args } => {
            is_if(expr) || args.len() == 1 && named(name) || args.iter().any(|a| splits(a, lookup))
        }
        other => other.children().into_iter().any(|e| splits(e, lookup)),
    }
}

/// Bitene til en funksjon slik figuren leser den: `Hvis` ([`if_pieces`]) og kall av delte
/// funksjoner (`g(x) := f(x) + 1`) skrevet ut, uten å forenkle. En bit som bygger på en følge
/// (`b(n) := a(n) - 5`), har mengden til følgen.
pub(crate) fn drawn_pieces(params: &[String], pieces: &[Piece], lookup: &dyn Lookup) -> Vec<Piece> {
    let split = if_pieces(params, pieces);
    let [param] = params else { return split };
    let lifted = lifted_pieces(param, split, lookup);
    lifted.into_iter().map(|piece| whole::inherited(piece, param, lookup)).collect()
}

fn lifted_pieces(param: &String, split: Vec<Piece>, lookup: &dyn Lookup) -> Vec<Piece> {
    if !split.iter().any(|p| splits(&p.value, lookup)) {
        return split;
    }
    let sealed = Sealed::new(lookup);
    let mut evaluator = Evaluator::new(&sealed);
    let bound = Names::from([param.clone()]);
    let mut out = Vec::new();
    for piece in &split {
        match evaluator.lift(&sealed.seal(&piece.value, param), &bound, &Names::new(), 0) {
            Ok(None) => out.push(piece.clone()),
            Ok(Some(lifted)) if lifted.var == *param => {
                for p in lifted.pieces {
                    let both = piecewise::both(piece.condition.clone(), p.condition, param);
                    let Some(condition) = both else { continue };
                    let asked = without_rewrites(&sealed.open(&p.value));
                    let value = expand(&asked, lookup).unwrap_or_else(|_| p.value.clone());
                    out.extend(within_own(&asked, Piece::new(value, condition), param, lookup));
                }
            }
            _ => return split,
        }
    }
    out
}

/// Uttrykket `e` i `var` som biter: én, eller flere når det bygger på en delt funksjon.
pub fn pieces_in(var: &str, e: &Expr, lookup: &dyn Lookup) -> Vec<Piece> {
    drawn_pieces(&[var.to_owned()], &[Piece::new(e.clone(), None)], lookup)
}

fn is_ode(expr: &Expr, lookup: &dyn Lookup) -> bool {
    matches!(expr, Expr::Call { name, .. }
        if family(name) == Some(Family::Ode) && lookup.binding(name).is_none())
}

fn finish(evaluator: &mut Evaluator<'_>, expr: &Expr, bound: &Names) -> Result<Expr, Message> {
    // `f(x) + 1` med en delt `f`: operasjonen gjøres i hver bit.
    if !is_single_command(expr, evaluator.lookup)
        && !matches!(expr, Expr::Text(_))
        && let Some(lifted) = evaluator.lift(expr, bound, &Names::new(), 0)?
    {
        let pieces = lifted
            .pieces
            .into_iter()
            .map(|p| Ok(Piece::new(simplified(&p.value)?, p.condition)))
            .collect::<Result<Vec<_>, Message>>()?;
        // `p` eller `p(x)` alene er funksjonen selv, og vises med navnet.
        let name = match expr {
            Expr::Symbol(f) => f.clone(),
            Expr::Call { name: f, args } if matches!(args.as_slice(), [Expr::Symbol(v)] if *v == lifted.var) => {
                f.clone()
            }
            _ => String::new(),
        };
        return Ok(Expr::Assign { name, params: Some(vec![lifted.var]), pieces });
    }
    let walked = evaluator.walk(expr, bound, &Names::new(), 0)?;
    // `(1, 2, 3) + (3, 4, 5)`, `abs((3, 4))`, `Skalarprodukt(u, v)`.
    let walked = cas::lower_with_source(&walked, expr).map_err(|e| e.message())?;
    // `Skjæring(Hvis(x < 1, a, b), 2)`: figuren leser grafen selv, og den har ikke én formel å
    // forenkle.
    let drawn = matches!(&walked, Expr::Call { name, args }
        if commands::named(name).any(|c| matches!(c.owner(), Owner::Construction | Owner::Curve))
            && args.iter().any(|a| splits(a, evaluator.lookup)));
    if drawn || is_single_command(expr, evaluator.lookup) || matches!(expr, Expr::Text(_)) {
        Ok(walked)
    } else {
        cas::simplify(&walked).map_err(|e| e.message())
    }
}

/// Sett inn definisjonene uten å forenkle (kommandoene regnes ut).
pub fn expand(expr: &Expr, lookup: &dyn Lookup) -> Result<Expr, Message> {
    let mut evaluator = Evaluator::new(lookup);
    match expr {
        Expr::Assign { name, params, pieces } => {
            let bound: Names = params.iter().flatten().cloned().collect();
            let mut out = Vec::with_capacity(pieces.len());
            for piece in pieces {
                let value = in_own_parameter(&piece.value, params.as_deref(), lookup);
                let result = evaluator.walk(&value, &bound, &Names::new(), 0)?;
                out.push(Piece::new(result, piece.condition.clone()));
            }
            Ok(Expr::Assign { name: name.clone(), params: params.clone(), pieces: out })
        }
        other => evaluator.walk(other, &Names::new(), &Names::new(), 0),
    }
}

/// Spørsmålet med de definerte funksjonene av én variabel satt inn, uten å regne ut noe. Brukes
/// til å avgjøre om svaret på en likning er vinkler.
pub fn with_functions(expr: &Expr, lookup: &dyn Lookup) -> Expr {
    unfold(expr, lookup, 1, &Names::new(), 0)
}

/// Uttrykket med kallene av alle definerte funksjoner satt inn, så oppbygningen viser hva som
/// faktisk regnes ut. Blir det for stort eller går det for dypt, står kallet igjen.
pub(crate) fn written_out(expr: &Expr, lookup: &dyn Lookup) -> Expr {
    unfold(expr, lookup, usize::MAX, &Names::new(), 0)
}

/// Sett inn funksjonene med høyst `variables` variabler. En parameter (`bound`) skygger for et navn
/// utenfor: i `g(u) := u + 1` er `u` parameteren, også når en funksjon `u` er definert (#188).
fn unfold(expr: &Expr, lookup: &dyn Lookup, variables: usize, bound: &Names, depth: u32) -> Expr {
    let function = |name: &str| match lookup.binding(name)?.single_function() {
        Some((params, body)) if params.len() <= variables && depth < 6 => {
            Some((params.to_vec(), body.clone()))
        }
        _ => None,
    };
    match expr {
        Expr::Assign { name, params: Some(params), pieces } => {
            let inner: Names = bound.iter().chain(params).cloned().collect();
            let put = |e: &Expr| unfold(e, lookup, variables, &inner, depth);
            let pieces = pieces
                .iter()
                .map(|p| Piece::new(put(&p.value), p.condition.as_ref().map(put)))
                .collect();
            return Expr::Assign { name: name.clone(), params: Some(params.clone()), pieces };
        }
        Expr::Call { name, args } if !is_builtin_function(name) && !bound.contains(name) => {
            if let Some((params, body)) = function(name)
                && params.len() == args.len()
            {
                let values: Vec<(String, Expr)> = params
                    .iter()
                    .cloned()
                    .zip(args.iter().map(|a| unfold(a, lookup, variables, bound, depth)))
                    .collect();
                // I kroppen er parametrene funksjonens egne, ikke navn utenfor.
                let own: Names = params.into_iter().collect();
                return substitute(&unfold(&body, lookup, variables, &own, depth + 1), &values);
            }
        }
        Expr::Symbol(name) if !bound.contains(name) => {
            if let Some((params, body)) = function(name)
                && params.len() == 1
            {
                let own: Names = params.into_iter().collect();
                return unfold(&body, lookup, variables, &own, depth + 1);
            }
        }
        _ => {}
    }
    let out = expr.map_children(|e| unfold(e, lookup, variables, bound, depth));
    if size(&out) <= MAX_NODES { out } else { expr.clone() }
}

/// Bitene i definisjonen `expr` av én variabel når forskriften er delt (`Hvis(x < 5, x/x, 7)`, eller
/// `f(x)` med en delt `f`), med definisjonene satt inn og uten forenkling, så kravene i hver bit kan
/// leses. En kommando som mister et krav, står som skrevet. `None` når forskriften ikke er delt.
pub fn divided(expr: &Expr, lookup: &dyn Lookup) -> Option<Vec<Piece>> {
    let Expr::Assign { params: Some(params), pieces, .. } = expr else { return None };
    let ([param], [Piece { value, condition }]) = (params.as_slice(), pieces.as_slice()) else {
        return None;
    };
    let bound = Names::from([param.clone()]);
    let sealed = Sealed::new(lookup);
    let value = sealed.seal(value, param);
    let lifted = Evaluator::new(&sealed).lift(&value, &bound, &Names::new(), 0).ok()??;
    if lifted.var != *param {
        return None;
    }
    let within = |p: Piece| {
        let common = piecewise::both(condition.clone(), p.condition, param)?;
        Some(Piece::new(sealed.open(&p.value), common))
    };
    Some(lifted.pieces.into_iter().filter_map(within).collect())
}

/// `f(x) := Hvis(vilkår, a, b)` som den delte forskriften `a, vilkår; b, motsatt vilkår`, og
/// `Hvis(vilkår, a)` som `a, vilkår` (E42). Da går den samme veien gjennom kommandoene som en
/// forskrift skrevet med semikolon. Bare når forskriften er ett `Hvis`-kall og hvert vilkår er
/// ulikheter om parameteren alene; ellers står den som den er. Med flere vilkår
/// (`Hvis(x < 2, a, x < 4, b, c)`) gjelder det første som er sant, så hver bit får det vilkåret
/// sitt har igjen etter dem foran (`2 <= x < 4`), og `ellers` får resten. Da må grensene være tall.
pub fn if_pieces(params: &[String], pieces: &[Piece]) -> Vec<Piece> {
    match (params, pieces) {
        ([param], [Piece { value, condition: None }]) => {
            split_if(param, value).unwrap_or_else(|| pieces.to_vec())
        }
        _ => pieces.to_vec(),
    }
}

fn split_if(param: &str, value: &Expr) -> Option<Vec<Piece>> {
    use setika_expr::domain::{self, Bounds};
    let Expr::Call { name, args } = value else { return None };
    if name != "If" || args.len() < 2 {
        return None;
    }
    // Et krav om hele tall har ikke et motsatt vilkår skrevet som intervaller.
    let direct = |c: &Expr| domain::bounds(c, param).ok().filter(|b: &Bounds| b.whole.is_empty());
    // Vilkåret slik en mengde skrives: `-2 < x < 0` for `x < 0 ∧ x > -2`.
    let shown = |c: &Expr| domain::normalize(c, param).unwrap_or_else(|_| c.clone());
    let read = |c: &Expr| -> Option<Vec<Bounds>> {
        let free = c.free_symbols();
        if !free.contains(param) || free.len() != 1 {
            return None;
        }
        match direct(c) {
            Some(b) => nonempty(&b).then(|| vec![b]),
            // `|x| < 2` og `x < 0 ∨ x > 3` er like klare vilkår, og leses av løsningen.
            None => setika_cas::solution_intervals(c, param)?.iter().map(as_bounds).collect(),
        }
    };
    if let [condition, then, otherwise] = args.as_slice()
        && !is_if(otherwise)
        && direct(condition).is_some()
    {
        // Det motsatte vilkåret: én ulikhet, eller to biter utenfor et intervall.
        let mut out = vec![Piece::new(then.clone(), Some(shown(condition)))];
        for rest in read(condition)?.iter().flat_map(outside) {
            out.push(Piece::new(otherwise.clone(), Some(rest.to_expr(param)?)));
        }
        return Some(out);
    }
    // Et `Hvis` som `ellers` er flere vilkår til i samme rekke.
    let (mut pairs, mut otherwise) = (Vec::new(), None);
    let mut args = args.as_slice();
    loop {
        let (chunks, last) = args.as_chunks::<2>();
        pairs.extend(chunks);
        match last {
            [Expr::Call { args: inner, .. }] if is_if(&last[0]) => args = inner,
            [value] => {
                otherwise = Some(value);
                break;
            }
            _ => break,
        }
    }
    // Et vilkår som gjelder for alle verdier (`x^2 >= 0`), gir én bit uten betingelse.
    let mut left = vec![Bounds::default()];
    let mut out = Vec::new();
    for [condition, value] in pairs {
        // Der vilkåret ikke er definert (`1/x > 0` i 0), har `Hvis` ingen verdi, heller ikke `ellers`.
        let defined = defined_in(condition, param, &direct, &read)?;
        if defined != [Bounds::default()] {
            left = common(&left, &defined)?;
        }
        for b in read(condition)? {
            let mut rest = Vec::new();
            for free in left {
                let own = meet(&free, &b)?;
                if nonempty(&own) {
                    let as_written = direct(condition).is_some_and(|b| b == own);
                    let own = if as_written { Some(shown(condition)) } else { own.to_expr(param) };
                    out.push(Piece::new(value.clone(), own));
                }
                for side in outside(&b) {
                    rest.extend(Some(meet(&free, &side)?).filter(nonempty));
                }
            }
            left = rest;
        }
    }
    if let Some(value) = otherwise {
        for free in left {
            out.push(Piece::new(value.clone(), free.to_expr(param)));
        }
    }
    Some(out)
}

type Intervals = Vec<setika_expr::domain::Bounds>;

/// Der vilkåret `c` har en verdi. I `og` og `eller` regnes den andre siden bare ut der den første
/// ikke avgjør alene (`x > 0 og 1/x > 2` er usant i 0), som i [`setika_cas::computed_parts`].
/// `direct` og `read` leser et vilkår som ett og flere intervaller.
fn defined_in(
    c: &Expr,
    param: &str,
    direct: &dyn Fn(&Expr) -> Option<setika_expr::domain::Bounds>,
    read: &dyn Fn(&Expr) -> Option<Intervals>,
) -> Option<Intervals> {
    use setika_expr::domain::Bounds;
    let required = setika_cas::written_domain(c, param)?;
    if required.is_empty() {
        return Some(vec![Bounds::default()]);
    }
    if let Expr::Binary { op: op @ (BinaryOp::And | BinaryOp::Or), lhs, rhs } = c
        && let Some(holds) = read(lhs)
    {
        let mut fails = vec![Bounds::default()];
        for b in &holds {
            fails = common(&fails, &outside(b).collect::<Vec<_>>())?;
        }
        let (decided, open) = if *op == BinaryOp::Or { (holds, fails) } else { (fails, holds) };
        let first = defined_in(lhs, param, direct, read)?;
        let mut out = common(&first, &decided)?;
        out.extend(common(&common(&first, &open)?, &defined_in(rhs, param, direct, read)?)?);
        return joined(out);
    }
    piecewise::where_holds(&required, param)?
        .iter()
        .map(|place| match place {
            Some(place) => direct(place),
            None => Some(Bounds::default()),
        })
        .collect()
}

/// Det som ligger i begge.
fn common(a: &Intervals, b: &Intervals) -> Option<Intervals> {
    let mut out = Vec::new();
    for a in a {
        for b in b {
            out.extend(Some(meet(a, b)?).filter(nonempty));
        }
    }
    Some(out)
}

/// Intervallene fra venstre, der to som møtes, er ett. De overlapper ikke fra før. `None` når en
/// grense ikke er et tall.
fn joined(mut parts: Intervals) -> Option<Intervals> {
    use setika_expr::domain::Bound;
    let at = |b: &Option<Bound>, open: f64| match b {
        Some(b) => eval_f64(&b.value, &EmptyEnv).ok().filter(|v| !v.is_nan()),
        None => Some(open),
    };
    for part in &parts {
        at(&part.lower, f64::NEG_INFINITY)?;
    }
    parts.sort_by(|a, b| {
        let key = |p: &setika_expr::domain::Bounds| at(&p.lower, f64::NEG_INFINITY);
        // `[2, 2]` står foran `(2, 3)`.
        let open = |p: &setika_expr::domain::Bounds| p.lower.as_ref().is_some_and(|l| !l.closed);
        key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal).then(open(a).cmp(&open(b)))
    });
    let mut out: Intervals = Vec::new();
    for part in parts {
        if let Some(last) = out.last_mut()
            && let (Some(end), Some(start)) = (&last.upper, &part.lower)
            && at(&last.upper, f64::INFINITY)?
                .partial_cmp(&at(&part.lower, f64::NEG_INFINITY)?)
                .is_some_and(std::cmp::Ordering::is_eq)
            && (end.closed || start.closed)
        {
            last.upper = part.upper;
        } else {
            out.push(part);
        }
    }
    Some(out)
}

/// Endene av et intervall fra løsningen av en ulikhet. `None` når en ende ikke kan regnes ut her
/// (`x == Normalfordeling(0, 1, 1)`): en slik ende er ikke det samme som ingen grense.
fn as_bounds(interval: &Expr) -> Option<setika_expr::domain::Bounds> {
    use setika_expr::domain::{Bound, Bounds};
    let Expr::Interval { start, end, start_closed, end_closed } = interval else { return None };
    let bound = |value: &Expr, closed: bool| match eval_f64(value, &EmptyEnv) {
        Ok(v) if v.is_finite() => Some(Some(Bound { value: value.clone(), closed })),
        Ok(v) if v.is_infinite() => Some(None),
        _ => None,
    };
    Some(Bounds {
        lower: bound(start, *start_closed)?,
        upper: bound(end, *end_closed)?,
        ..Bounds::default()
    })
}

fn is_if(e: &Expr) -> bool {
    matches!(e, Expr::Call { name, args } if name == "If" && args.len() >= 2)
}

/// En bit med et tomt intervall (`2 <= x <= 1`, `1 < x <= 1`) er ikke en del av funksjonen, men
/// endepunktene ville bli tatt med som verdier. Ett punkt (`1 <= x <= 1`) er ikke tomt. Usant også
/// når en grense ikke er et tall.
fn nonempty(b: &setika_expr::domain::Bounds) -> bool {
    b.overlaps(b, &EmptyEnv) == Some(true)
}

/// Det som ligger under og over intervallet.
fn outside(b: &setika_expr::domain::Bounds) -> impl Iterator<Item = setika_expr::domain::Bounds> {
    use setika_expr::domain::{Bound, Bounds};
    let flipped = |b: &Bound| Some(Bound { value: b.value.clone(), closed: !b.closed });
    let below = b.lower.as_ref().map(|l| Bounds { upper: flipped(l), ..Bounds::default() });
    let above = b.upper.as_ref().map(|u| Bounds { lower: flipped(u), ..Bounds::default() });
    below.into_iter().chain(above)
}

/// Snittet av to intervaller, også når det er tomt. `None` når en grense ikke er et tall.
fn meet(
    a: &setika_expr::domain::Bounds,
    b: &setika_expr::domain::Bounds,
) -> Option<setika_expr::domain::Bounds> {
    use setika_expr::domain::{self, Bound, Bounds};
    let tightest = |a: &Option<Bound>, b: &Option<Bound>, sign: f64| {
        let (Some(p), Some(q)) = (a, b) else { return Some(a.clone().or_else(|| b.clone())) };
        let value = |b: &Bound| eval_f64(&b.value, &EmptyEnv).ok().filter(|v| !v.is_nan());
        let order = (sign * value(p)?).total_cmp(&(sign * value(q)?));
        // Like grenser: den åpne er strengest.
        let first = order.is_gt() || order.is_eq() && !p.closed;
        Some(Some(if first { p } else { q }.clone()))
    };
    Some(Bounds {
        lower: tightest(&a.lower, &b.lower, 1.0)?,
        upper: tightest(&a.upper, &b.upper, -1.0)?,
        whole: domain::both_whole(a, b),
    })
}

#[cfg(test)]
mod unfold_tests {
    use super::*;

    /// `u(t) := t + 2` og `f(x) := 3x`.
    struct Two;
    impl Lookup for Two {
        fn binding(&self, name: &str) -> Option<Binding> {
            let (param, body) = match name {
                "u" => ("t", "t + 2"),
                "f" => ("x", "3x"),
                _ => return None,
            };
            Some(Binding::Function {
                params: vec![param.into()],
                pieces: vec![Piece::plain(setika_expr::parse(body).ok()?)],
            })
        }
    }

    fn parsed(text: &str) -> Expr {
        setika_expr::parse(text).unwrap()
    }

    fn unfolded(text: &str) -> Expr {
        with_functions(&parsed(text), &Two)
    }

    /// #188: en parameter skygger for en funksjon med samme navn, også i kroppen til en funksjon
    /// som settes inn, og med flere parametre.
    #[test]
    fn a_parameter_shadows_a_function_with_the_same_name() {
        assert_eq!(unfolded("g(u) := u + 1"), parsed("g(u) := u + 1"));
        assert_eq!(unfolded("g(u, f) := u + f(1)"), parsed("g(u, f) := u + f(1)"));
        assert_eq!(unfolded("g(f) := f + 1"), parsed("g(f) := f + 1"));
        // Utenfor parameteren settes funksjonen inn som før.
        assert_eq!(unfolded("g(x) := u(x) + f(x)"), parsed("g(x) := (x + 2) + 3x"));
        assert_eq!(unfolded("g(u) := u + f(1)"), parsed("g(u) := u + 3*1"));
    }
}
