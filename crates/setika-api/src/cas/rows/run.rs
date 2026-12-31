//! Utregningen av én rad mot motoren (`run`) og svaret den gir (`Outcome`), med sann/usann, følger og
//! definisjoner. Eier ikke gjennomgangen av alle radene (`compute`) og ikke målingene mot figuren (`measure`).

use super::comparison::{Basis, Checked, Computed, Leaf};
use super::corners::measured_fault;
use super::figure_exact::straight_direction;
use super::measure::{
    Measures, bare_r_squared, distribution_lines, exact_points_inserted, measured_from,
    measures_solutions, regression_asked, wrong_list_arity,
};
use super::origin::{
    self, Origin, PASSED_DIGITS, Written, carried_decimals, passed_digits, short_enough,
    without_marks,
};
use super::references::{MAX_NODES, rewrite, size};
use super::surface::names_in;
use super::written_form::{Question, WrittenForm, plain_definition};
use crate::cas::engine::{self, shown};
use crate::cas::engine::{Definition, Definitions, SymbolicCas};
use crate::cas::sequences;
use crate::format;
use crate::result;
use crate::{CasMode, CasStatus, ErrorDto};
use crate::{ResultLine, ResultSign, ValueDto};
use setika_expr::Message;
use setika_expr::commands::{self, CasOp, MeasureOp, Op};
use setika_expr::msg;
use setika_expr::{BinaryOp, Expr, Number, UnaryOp};
use setika_geo::Construction;
use setika_geo::angles;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

thread_local! {
    /// Er raden som regnes nå, skrevet av eleven uten `$n` ([`as_typed`])?
    static TYPED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Kjør `f` for en rad eleven har skrevet selv (`typed`: uten `$n`). Da vises en
/// funksjonsdefinisjon slik den er skrevet (#71, D345); ellers forenklet som før.
pub(super) fn as_typed<T>(typed: bool, f: impl FnOnce() -> T) -> T {
    let before = TYPED.replace(typed);
    let out = f();
    TYPED.set(before);
    out
}

fn typed() -> bool {
    TYPED.get()
}

thread_local! {
    /// Navnene som er frie i raden som regnes nå med glidertallene ([`with_free_names`]).
    static FREE: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
}

/// Kjør `f` for en rad som regnes med glidertallene, der `names` har navnet til en glider over,
/// men er frie navn eleven har skrevet (`Ekstremalpunkt(f(x) + a x^2)`, #160). Glideren har alt
/// tallet sitt, så en feil om `names` gjelder det frie navnet, ikke glideren ([`unvalued_slider`]).
pub(super) fn with_free_names<T>(names: &BTreeSet<String>, f: impl FnOnce() -> T) -> T {
    let before = FREE.replace(names.clone());
    let out = f();
    FREE.set(before);
    out
}

thread_local! {
    /// `Løs`-kallet svaret på raden som regnes nå, kommer fra ([`solutions_of`]).
    static SOLVED: RefCell<Option<Expr>> = const { RefCell::new(None) };
}

/// Kjør `f` for en rad med løsningene av `call` (`super::reuse::Trace::solved`), så de leses som i
/// raden som løste likningen: med gradtegn på vinkler og ∨ mellom intervaller.
pub(super) fn solutions_of<T>(call: Option<&Expr>, f: impl FnOnce() -> T) -> T {
    let before = SOLVED.replace(call.cloned());
    let out = f();
    SOLVED.set(before);
    out
}

thread_local! {
    /// Raden som regnes nå, med `$n` som plassholdere, og svaret hver av dem står for
    /// ([`with_references`]).
    static REFERENCES: RefCell<Option<(Expr, BTreeMap<String, Expr>)>> = const { RefCell::new(None) };
}

/// Kjør `f` for en rad med `$n`: `written` er raden med plassholderne og `values` svarene som
/// settes inn. Visningen trekker da sammen fortegnet til et negativt svar fra en rad over, som for
/// en glider (#141, eierens valg 2026-12-24): `x + $1` med `-2` på rad 1 står som `x - 2`. Bare
/// det som settes inn for `$n`, endres; `x + (-2)` som eleven skriver selv, står.
pub(super) fn with_references<T>(
    written: &Expr,
    values: &BTreeMap<String, Expr>,
    f: impl FnOnce() -> T,
) -> T {
    let before = REFERENCES.replace(Some((written.clone(), values.clone())));
    let out = f();
    REFERENCES.set(before);
    out
}

pub(super) struct Outcome {
    pub(super) approximate: bool,
    pub(super) output: Option<ValueDto>,
    pub(super) status: CasStatus,
    pub(super) error: Option<ErrorDto>,
    /// Det senere rader får når de viser til denne.
    pub(super) result: Option<Expr>,
    pub(super) lines: Vec<ResultLine>,
    /// Svaret som desimaltall, når det skrives annerledes enn `lines`.
    pub(super) decimal: Option<Vec<ResultLine>>,
    /// Det eksakte svaret er langt ([`result::long`]): raden viser `decimal` til eleven ber om det
    /// eksakte.
    pub(super) long: bool,
    /// Sammenligningen er avgjort til sann eller usann.
    pub(super) boolean: Option<bool>,
    /// Sammenligningen, også den et navn står for (`t := p > 0.5`), delutsagn for delutsagn:
    /// tallene som bare finnes som sifre, leses som i visningen ([`Outcome::on_inexact`]).
    pub(super) checked: Option<Checked>,
    /// Det sammenligningen er avgjort til når noe i den er tilnærmet, også for et navn.
    pub(super) settled: Option<bool>,
    /// Det tallet i svaret selv bygger på: en fordeling finnes bare som sifre.
    pub(super) own: Basis,
    pub(super) note: Option<Message>,
    /// Navnene som ble slått opp i dokumentets definisjoner (og målt mot objekter) for svaret.
    pub(super) used: Vec<String>,
    /// Det eksakte svaret bak `lines`, når de har desimaltall bare fordi eleven skrev det: motoren
    /// har ikke regnet noe av det tilnærmet.
    pub(super) exact: Option<Expr>,
    /// En figurrad viser desimaltall fordi raden er satt til det (dokumentets svarform eller
    /// byttet), og den eksakte formen finnes: svaret er ikke «bare desimaltall» (#94).
    pub(super) exact_behind: bool,
}

impl Outcome {
    /// Svaret `result` på en rad: `read` er svaret slik det leses, `output` teksten raden viser.
    fn answered(
        mode: CasMode,
        c: &Construction,
        read: &Expr,
        output: ValueDto,
        result: Expr,
    ) -> Self {
        Outcome {
            lines: result::row(mode, read, output.clone(), c.degrees()),
            decimal: None,
            long: false,
            output: Some(output),
            status: CasStatus::Ok,
            error: None,
            result: Some(result),
            boolean: None,
            checked: None,
            settled: None,
            own: Basis::Exact,
            approximate: false,
            note: None,
            used: Vec::new(),
            exact: None,
            exact_behind: false,
        }
    }

    /// Svaret når noe i sammenligningen er tilnærmet: sifrene bak det som vises, er da ikke til å
    /// stole på. `basis` sier hva navnene og radene et delutsagn leser, bygger på.
    pub(super) fn on_inexact(mut self, basis: &dyn Fn(&Leaf) -> (Basis, Option<bool>)) -> Self {
        let Some(checked) = &self.checked else { return self };
        let (truth, on) = checked.truth(basis);
        if on == Basis::Exact {
            return self;
        }
        self.settled = Some(truth);
        match self.boolean {
            None => self,
            Some(before) if before == truth => Outcome { approximate: true, ..self },
            Some(_) => {
                Outcome { boolean: Some(truth), approximate: true, ..truth_outcome(truth, self) }
            }
        }
    }

    pub(super) fn failed(error: Message) -> Self {
        Outcome {
            output: None,
            status: CasStatus::Error,
            error: Some(error.into()),
            result: None,
            lines: Vec::new(),
            decimal: None,
            long: false,
            boolean: None,
            checked: None,
            settled: None,
            own: Basis::Exact,
            approximate: false,
            note: None,
            used: Vec::new(),
            exact: None,
            exact_behind: false,
        }
    }

    fn engine(message: Message) -> Self {
        Outcome::failed(message)
    }

    /// En figurrad som er for stor til å skrives ut på nytt (en punktliste fra Python): raden
    /// står som den er, og senere rader kan vise til den.
    pub(super) fn echo(expr: Expr) -> Self {
        Outcome {
            output: None,
            status: CasStatus::Ok,
            error: None,
            result: Some(expr),
            lines: Vec::new(),
            decimal: None,
            long: false,
            boolean: None,
            checked: None,
            settled: None,
            own: Basis::Exact,
            approximate: false,
            note: None,
            used: Vec::new(),
            exact: None,
            exact_behind: false,
        }
    }
}

/// Raden ber selv om antall siffer: `Numerisk(1/3; 15)` og `Standardform(x; 4)`. Sifrene eleven ba
/// om, står uavhengig av dokumentets avrunding.
fn asks_for_digits(expr: &Expr) -> bool {
    matches!(expr, Expr::Call { args, .. } if args.len() >= 2)
        && (engine::calls(expr, CasOp::Numeric) || engine::calls(expr, CasOp::StandardForm))
}

pub(super) fn run(
    mode: CasMode,
    expr: Expr,
    c: &Construction,
    cas: &SymbolicCas,
    definitions: &Definitions,
) -> Outcome {
    let outcome = if asks_for_digits(&expr) {
        format::unrounded(|| run_rounded(mode, expr, c, cas, definitions))
    } else if engine::calls(&expr, CasOp::StandardForm) {
        // `Standardform(x)` er eksakt: mantissen beholder alle sifrene.
        format::keep_mantissas(|| run_rounded(mode, expr, c, cas, definitions))
    } else {
        run_rounded(mode, expr, c, cas, definitions)
    };
    match outcome.error.is_none() && outcome.result.as_ref().is_some_and(unequal_sides) {
        true => Outcome::failed(msg!("cas.vectorDimension")),
        false => outcome,
    }
}

/// Et svar som er kallet slik det ble skrevet, til en kommando i registeret som ingen motor
/// regnet ut, blir en feil: uten den sto kallet uregnet, som et svar med `=`. Med et antall
/// argumenter ingen av radene med navnet godtar (`Lengde(1, 2)`), er feilen `arity` (#81). Med
/// riktig antall, men argumenter ingen eier tok (`Vektor(1)`, `Radius(1)`, `Tekst(1, 2)`), er den
/// `cas.usage` med skrivemåten fra registeret (#99, D52). Det siste gjelder bare et kall av rene
/// tall og punkter: et navn i kallet går til glider-tilbudet eller «Ukjent navn». Det som ellers
/// avviser kallet (figuren, sannsynligheten, listene), har alt gitt sin feil, og en rad som kan
/// lage et objekt (`Retningsfelt(1)`, også skjult), har regnet (`made_object`). CAS-kommandoene og de innebygde funksjonene sjekker
/// argumentene selv, og et navn brukeren har definert, er ikke kommandoen.
pub(super) fn miscounted(
    outcome: Outcome,
    expr: &Expr,
    definitions: &Definitions,
    made_object: impl FnOnce() -> bool,
) -> Outcome {
    fn command<'e>(e: &'e Expr, definitions: &Definitions) -> Option<(&'e str, usize)> {
        if let Expr::Call { name, args } = e
            && !definitions.contains_key(name.as_str())
            && commands::named(name).next().is_some()
            && !setika_cas::is_command(name)
            && !setika_expr::is_builtin_function(name)
        {
            return Some((name, args.len()));
        }
        None
    }
    fn wrong<'e>(e: &'e Expr, definitions: &Definitions) -> Option<&'e str> {
        match command(e, definitions) {
            Some((name, count)) if !commands::accepts_count(name, count) => Some(name),
            _ => e.children().into_iter().find_map(|c| wrong(c, definitions)),
        }
    }
    /// Et kall til en kommando i registeret av bare tall og punkter, som står uregnet i svaret.
    /// En vektor (`Vektor((1, 2))`) er et svar, ikke et kall, og utsnittskommandoene
    /// (`ZoomInn(2)`) kjenner ingen motor.
    fn left<'e>(e: &'e Expr, definitions: &Definitions) -> Option<(&'e str, usize)> {
        if let Some(found) = command(e, definitions)
            && commands::named(found.0).any(|c| c.owner() != commands::Owner::View)
            && e.vector_items().is_none()
            && e.free_symbols().is_empty()
            // En sannsynlighet for nær 0 eller 1 til å skrives ut, er svaret ([`beside_whole`]).
            && setika_num::distribution_command(found.0).is_none_or(|d| !d.accepts(found.1))
        {
            return Some(found);
        }
        e.children().into_iter().find_map(|c| left(c, definitions))
    }
    // `y'(x) = 2y(x)`: `y(x)` er den ukjente funksjonen i differensiallikningen, ikke kommandoen `y`.
    let differential = matches!(expr, Expr::Equation { .. })
        && setika_cas::ode_names(std::slice::from_ref(expr)).is_ok();
    if outcome.error.is_some() || differential {
        return outcome;
    }
    let Some(result) = outcome.result.as_ref() else { return outcome };
    if let Some(name) =
        wrong(expr, definitions).filter(|name| setika_expr::sequence::calls(result, name))
    {
        return Outcome::failed(msg!("arity", name = name));
    }
    let failed = match left(result, definitions) {
        Some((name, count)) => commands::usage(name, count),
        None => match unknown_object(result, definitions) {
            Some(message) => message,
            None => return outcome,
        },
    };
    // Spørres sist: å prøve objektet koster.
    match made_object() {
        true => outcome,
        false => Outcome::failed(failed),
    }
}

/// Et uregnet kall med navn i, til en kommando som bare tar objekter (`Radius(c)`, `Lengde(u)`):
/// et navn ingen rad eller figuren definerer, gir «Ukjent navn», som i konstruksjonen (D360,
/// #8 f), og en variabel (`Radius(x)`) feil bruk. En plass der et tall kan stå, går til
/// glider-tilbudet (D364), så kommandoene som tar et tall et sted (`Tangentvektor(r, t)`), er ikke
/// med.
fn unknown_object(e: &Expr, definitions: &Definitions) -> Option<Message> {
    use setika_expr::commands::Owner;
    if let Expr::Call { name, args } = e
        && !definitions.contains_key(name.as_str())
        && commands::named(name).next().is_some()
        && commands::named(name).all(|c| {
            matches!(c.owner(), Owner::Measure | Owner::Vector | Owner::Text)
                && c.op != Op::Vector(commands::VectorOp::Tangent)
        })
        && e.vector_items().is_none()
    {
        let symbols = e.free_symbols();
        let unknown = symbols.iter().find(|s| {
            !definitions.contains_key(s.as_str()) && !matches!(s.as_str(), "x" | "y" | "z")
        });
        return Some(match unknown {
            Some(unknown) => msg!("unknownName", name = unknown),
            None => commands::usage(name, args.len()),
        });
    }
    e.children().into_iter().find_map(|c| unknown_object(c, definitions))
}

/// Klammen for svaret på `P(t)`, når `P` er en punktfunksjon og `t` dens egen parameter.
fn parameterized(expr: &Expr, own_call: Option<&Definition>, answer: &Expr) -> Option<String> {
    let (Expr::Call { name, args }, Some(definition)) = (expr, own_call) else { return None };
    let ([Expr::Symbol(param)], [piece]) = (args.as_slice(), definition.pieces.as_slice()) else {
        return None;
    };
    let (Expr::Tuple(_), Expr::Tuple(coordinates)) = (&piece.value, answer) else { return None };
    setika_expr::parametric_latex(name, param, coordinates, None)
}

/// `e` slik eleven leser det: radene regnes i radianer, og i gradmodus skrives svaret tilbake i
/// grader.
fn readable(e: &Expr, c: &Construction) -> Expr {
    if c.degrees() { angles::degree_form(e) } else { e.clone() }
}

/// `r(t)` etter `r(t) := …`: funksjonen med sine egne parametre. Et bundet argument (`t := 3`) gir
/// verdien, ikke funksjonen.
fn own_call<'a>(
    expr: &Expr,
    c: &Construction,
    definitions: &'a Definitions,
) -> Option<&'a Definition> {
    let Expr::Call { name, args } = expr else { return None };
    let free = |p: &str| !definitions.contains_key(p) && c.find(p).is_none();
    definitions.get(name).filter(|d| {
        d.params.as_ref().is_some_and(|params| {
            params.len() == args.len()
                && params
                    .iter()
                    .zip(args)
                    .all(|(p, a)| matches!(a, Expr::Symbol(s) if s == p) && free(p))
        })
    })
}

/// Raden er skrevet slik at det ikke finnes et svar på den: feil slag, form eller antall.
fn refused(expr: &Expr, c: &Construction, definitions: &Definitions) -> Option<Message> {
    if let Some(message) = measured_fault(expr, c, definitions) {
        return Some(message);
    }
    if let Some(name) = measures_solutions(expr, c, definitions) {
        return Some(msg!("cas.coordinateOfSolutions", name = name));
    }
    if bare_r_squared(expr, definitions) {
        return Some(msg!("fit.input"));
    }
    if wrong_list_arity(expr, definitions) {
        return Some(msg!("list.required"));
    }
    summary_on_interval(expr, definitions)
        .or_else(|| is_predicate(expr).then(|| predicate_on_points(expr))?)
}

/// `ErParallell([1, 0], [2, 0])`: avgjort her, så svaret blir 1 eller 0 som fra figuren. Kan det
/// ikke avgjøres eksakt, sier raden det. Linjer i figuren avgjøres likt når retningen er kjent
/// eksakt: `y = x/3` og `y = 0.3333333333*x` er ikke parallelle (#277). Ellers svarer figuren.
fn predicate_decided(
    expr: &Expr,
    c: &Construction,
    definitions: &Definitions,
) -> Result<Expr, Message> {
    let undecided = RefCell::new(None);
    let lines = |e: &Expr| {
        let Expr::Call { name, args } = e else { return None };
        let args = args.iter().map(|a| straight_direction(c, a)).collect::<Option<_>>()?;
        written_vectors_truth(&Expr::call(name.clone(), args), definitions)?.ok()
    };
    let truth = |e: &Expr| written_vectors_truth(e, definitions).or_else(|| lines(e).map(Ok));
    let expr = rewrite(expr, &|e| match truth(e)? {
        Ok(truth) => Some(Expr::int(i64::from(truth))),
        Err(name) => {
            undecided.replace(Some(name));
            None
        }
    });
    match undecided.take() {
        Some(name) => Err(msg!("geo.predicateUndecided", name = name)),
        None => Ok(expr),
    }
}

/// `expr` med målene i figuren satt inn, så motoren kan regne det ut.
fn with_measures(expr: &Expr, c: &Construction, definitions: &Definitions) -> (Expr, Measures) {
    let measures = RefCell::default();
    let expr = exact_points_inserted(expr, c, definitions, &measures);
    let expr = measured_from(&expr, c, definitions, &measures);
    let expr = regression_asked(&expr, c, &measures);
    // Vinkelenheten avgjøres her, når `$n`, navnene og målingene er satt inn: motoren gir
    // `Vinkel(…)` i radianer.
    let expr = match c.degrees() {
        true => angles::with_measured_angles(&expr, &|name| {
            let d = definitions.get(name).filter(|d| d.params.is_none() && d.sequence.is_none())?;
            Some(d.pieces.first()?.value.clone())
        }),
        false => expr,
    };
    (expr, measures.into_inner())
}

/// Én rad: først det som ikke trenger motoren, så motorens svar, og til slutt hvordan svaret leses,
/// hvilket tegn det får og hva radene under regner videre med.
fn run_rounded(
    mode: CasMode,
    expr: Expr,
    c: &Construction,
    cas: &SymbolicCas,
    definitions: &Definitions,
) -> Outcome {
    // Lest før målingene og linjekommandoene skrives om til uttrykk.
    let as_typed = typed() && mode == CasMode::Exact && plain_definition(&expr, definitions);
    if size(&expr) > MAX_NODES {
        return Outcome::failed(msg!("tooLarge"));
    }
    let own_call = own_call(&expr, c, definitions);
    if mode == CasMode::Exact
        && let Expr::Call { name, .. } = &expr
        && let Some(d) = own_call
        && d.pieces.iter().any(|p| p.condition.is_some())
    {
        let whole = |pieces| Expr::Assign { name: name.clone(), params: d.params.clone(), pieces };
        let result = whole(d.pieces.clone());
        // En derivert som mistet et krav, står som skrevet i definisjonen, men vises regnet ut.
        let result = match engine::loses_by_derivative(d, definitions) {
            true => match cas.evaluate(mode, &result, definitions) {
                Ok(Expr::Assign { pieces, .. }) => whole(pieces),
                _ => result,
            },
            false => result,
        };
        let read = readable(&result, c);
        let used = vec![name.clone()];
        return Outcome { used, ..Outcome::answered(mode, c, &read, shown(&read), result) };
    }
    if mode == CasMode::Keep {
        let read = readable(&without_marks(&expr), c);
        return Outcome::answered(mode, c, &read, shown(&read), expr);
    }
    if let Some(message) = refused(&expr, c, definitions) {
        return Outcome::failed(message);
    }
    let predicate = is_predicate(&expr);
    let expr = match predicate {
        true => match predicate_decided(&expr, c, definitions) {
            Ok(expr) => expr,
            Err(message) => return Outcome::failed(message),
        },
        false => expr,
    };
    let unmeasured = expr;
    let (expr, measures) = with_measures(&unmeasured, c, definitions);
    if let Some(result) = crate::probability::cas_value(mode, &expr, c) {
        let result = match result {
            Ok(result) => result,
            Err(message) => return Outcome::failed(message),
        };
        // Fordelingene regnes mot objektene, ikke av motoren.
        let used: Vec<String> =
            expr.free_symbols().into_iter().filter(|n| c.find(n).is_some()).collect();
        let note = crate::probability::fraction_note(&expr);
        if let Some(outcome) = beside_whole(mode, c, &result, &used) {
            return Outcome { note, ..outcome };
        }
        let read = readable(&result, c);
        let (output, lines) = distribution_lines(mode, &read, c.degrees());
        let answered = Outcome::answered(mode, c, &read, output, result);
        let digits = lines.iter().any(|line| line.sign == ResultSign::Approx);
        let own = if digits { Basis::Digits } else { Basis::Exact };
        return Outcome { used, lines, note, own, ..answered };
    }
    let engine::Tracked { answer, names: mut used, outside } =
        cas.evaluate_tracked(mode, &expr, definitions);
    let distributions = std::cell::Cell::new(false);
    let computed = |a: Expr| {
        let mut found = distributions.get();
        let computed = with_distributions(a, c, &mut found);
        distributions.set(found);
        computed
    };
    let answer = answer.and_then(computed);
    // Leses før neste kall til motoren nullstiller det (E20a, E20b).
    let approximate = setika_cas::was_approximated();
    let caveat = setika_cas::caveat();
    let rounded_by_command = setika_cas::approximation() == setika_cas::Approximation::Rounded;
    let written_decimals = origin::written_decimals(&expr, &used, definitions);
    used.extend(measures.names);
    let answer = match answer {
        Ok(answer) => answer,
        // Navnene motoren slo opp før den ga opp, følger med (Codex F1).
        Err(message) => return Outcome { used, ..Outcome::engine(unvalued_slider(message, c)) },
    };
    if let Some(outcome) = beside_whole(mode, c, &answer, &used) {
        return outcome;
    }
    let asked = engine::with_command(mode, &expr);
    let solve = crate::solve_note::operation(&asked);
    let carried = match mode {
        CasMode::Numeric => {
            cas.evaluate(CasMode::Exact, &expr, definitions).and_then(computed).ok()
        }
        _ => (approximate || matches!(solve, Some(CasOp::Solve | CasOp::ComplexSolve)))
            .then(|| answer.clone()),
    };
    // Det tallene i en sammenligning bygger på. I numerisk modus gjelder det eksakte svaret, og når
    // `Numerisk` står om hele spørsmålet, det den står om.
    let basis = match mode {
        CasMode::Numeric => basis_of(distributions.get()),
        _ if rounded_by_command => Basis::Rounded,
        _ if approximate => Basis::Computed,
        _ if distributions.get() => Basis::Digits,
        _ => Basis::Exact,
    };
    let origin = Origin {
        written_decimals,
        approximate,
        rounded_by_command,
        distributions: distributions.get(),
        from_figure: measures.from_figure,
    };
    let from_decimals = origin.builds_on_decimals(mode, &expr, &answer);
    let Written { result, exact: exact_answer } = origin.written(mode, &expr, answer);
    let precise = match mode {
        CasMode::Numeric => carried.as_ref(),
        _ => exact_answer.as_ref(),
    };
    // I gradmodus avrundes vinkelfunksjoner med ukjente av det eksakte svaret, mens `π/180` ennå
    // kan strykes (L4-C-2).
    let result = match precise {
        Some(exact) if c.degrees() && angles::has_free_angle(exact) => {
            let decimal = |e: &Expr| setika_cas::decimalize(e, engine::DIGITS);
            angles::decimal_in_degrees(exact, &decimal).unwrap_or(result)
        }
        _ => result,
    };
    // Motorens form (radianer) lagres og sammenlignes; gradformen bare til tilbakelesing.
    let inserted = engine::inserted(&asked, definitions);
    if let Some(message) =
        super::domain::outside_domain(&asked, &inserted, &result, outside, definitions)
    {
        return Outcome::failed(message);
    }
    // `Numerisk(x)` uten siffer viser `x` med dokumentets siffer; med siffer står de.
    let numeric_of = match &expr {
        Expr::Call { args, .. } if args.len() == 1 && engine::calls(&expr, CasOp::Numeric) => {
            cas.evaluate(CasMode::Exact, &args[0], definitions).and_then(computed).ok()
        }
        _ => None,
    };
    let more_digits = if rounded_by_command { numeric_of.as_ref() } else { precise };
    let solved =
        crate::solve_note::solved(&inserted).cloned().or_else(|| SOLVED.with_borrow(Clone::clone));
    let asked_for = angles::degree_form(solved.as_ref().unwrap_or(&inserted));
    let read = read_back(&asked_for, &result, precise, more_digits, c);
    // `Løs` på en ulikhet: intervallene er alternativer og skrives med ∨, som løsningene av en
    // likning, ikke med komma som kan leses som «og» (E140).
    let union = solved.is_some().then(|| setika_cas::interval_union(&read)).flatten();
    let read = union.unwrap_or(read);
    let note = crate::solve_note::empty_solution(&asked, &result, |complex| {
        cas.evaluate(CasMode::Exact, &complex, definitions).ok()
    });
    let read = if approximate { with_shown_digits(&read) } else { read };
    // `p := sqrt(2) == 1.414` vises med tallene som sammenlignes, ikke som `1.414 = 1.414` (#255).
    let named_comparison = !approximate
        && mode == CasMode::Exact
        && exact_answer.as_ref().and_then(named_value).is_some_and(|value| {
            matches!(value, Expr::Relation { .. } | Expr::Equation { .. })
                && setika_cas::decide(value).is_some()
        });
    let read = if named_comparison { inserted.clone() } else { read };
    // Raden med `$n` som plassholdere, når det er denne raden som regnes (#141).
    let referenced = REFERENCES.with_borrow(|r| {
        let (written, values) = r.as_ref()?;
        (super::references::filled(written, values) == expr)
            .then(|| (engine::with_command(mode, written), values.clone()))
    });
    let question = Question {
        asked: &asked,
        inserted: &inserted,
        referenced: referenced.as_ref(),
        c,
        cas,
        definitions,
    };
    let form = WrittenForm::new(&question, &result, exact_answer.as_ref());
    let (read, stands_as_written) = form.shown(read, as_typed);
    // E146: en vinkel i Grader overalt vises med gradtegn.
    let read = match c.degrees() && crate::cas::degree_answer::asked() {
        true => crate::cas::degree_answer::marked(read),
        false => read,
    };
    let value = match origin.distributions {
        // En fordeling er regnet ut med alle sifrene; visningen har ti (T2-G-1).
        true => shown(&format::short_expr(&format::small_in_powers(&read))),
        // Tallene eleven skrev, står med alle sifrene (#71).
        false if as_typed => format::unrounded(|| shown(&format::small_in_powers(&read))),
        false => shown(&format::small_in_powers(&format::rounded_expr(&read))),
    };
    // `P(t)` er parameterframstillingen til punktfunksjonen `P`, og vises som definisjonen.
    let value = match parameterized(&expr, own_call, &read) {
        Some(latex) => ValueDto { latex, ..value },
        None => value,
    };
    // Heltall fra 10^15 står med tierpotens i hele svaret (B18); `$n` bruker `result`.
    let value = match mode {
        CasMode::Exact | CasMode::Numeric => {
            format::large_whole_in_powers(&value, engine::DIGITS, mode == CasMode::Exact)
        }
        _ => value,
    };
    // Tallene som sammenlignes, er de eksakte, ikke de som er rundet av til visning: `sqrt(2)` er
    // verken 1.414 eller 1.4142135623730951 (#255).
    let compared = carried.as_ref().or(exact_answer.as_ref()).unwrap_or(&result);
    let compared = numeric_of.as_ref().unwrap_or(compared);
    let decided = match predicate {
        true => predicate_truth(&result),
        false => decided(mode, compared_question(&expr, definitions), compared),
    };
    // `u := t` er det samme utsagnet som `t`, og arver sannheten det alt har (#275).
    let named = named_value(&expr)
        .filter(|value| engine::is_statement(value) || matches!(value, Expr::Symbol(_)));
    let checked = (decided.is_some() && !predicate || named.is_some()).then(|| {
        let answer = asked_statement(compared).clone();
        let own = if numeric_of.is_some() { Basis::Exact } else { basis };
        let statement = Statement { expr: &unmeasured, c, cas, definitions };
        statement.checked(Computed { answer, own, used: used.clone() })
    });
    let checked = checked.flatten();
    let hides_exact =
        exact_answer.as_ref().is_some_and(|exact| !setika_cas::same_value(exact, &result));
    // Et vist desimalsvar som er avrundet, har alltid `≈`, også når raden under arver det eksakte
    // (`Løs`), og radene som bruker det, får det samme (runde 2: L2-C-4). En definisjon som vises
    // slik den er skrevet (`f(x) := 2.5x + 1/3`), er ikke avrundet (D374).
    let as_is = |exact: &Expr| stands_as_written && setika_cas::same_value(exact, &form.written);
    let rounded = hides_exact && !exact_answer.as_ref().is_some_and(as_is);
    let sign = match mode {
        CasMode::Exact => exact_answer.clone().map(Sign::OfDecimals),
        CasMode::Numeric => numeric_sign(origin, carried.as_ref(), &result),
        _ => None,
    };
    // Radene under regner videre med det eksakte svaret, merket som desimaltall så de også skriver
    // svaret slik (D45): `1.5/7` og så `$1*7` er nøyaktig 1.5 (eierens valg 2026-12-31). Bygger
    // svaret på et tilnærmet tall, følger 15 gjeldende siffer med, ikke bare de ti som vises
    // (E35 (1)). Har eleven skrevet et tall med flere siffer, følger alle med (#207): `f(x)` under
    // skal være den samme funksjonen som figuren tegner.
    let exact = exact_answer
        .clone()
        .filter(|e| !origin.computed() && !setika_cas::has_decimal(e) && short_enough(e));
    let behind = || {
        let answer = exact_answer.as_ref().filter(|_| hides_exact)?;
        let digits = || setika_cas::decimalize(answer, passed_digits(&form.written)).ok();
        exact.clone().or_else(digits)
    };
    let passed = carried.or_else(behind).unwrap_or(result);
    let passed = form.passed(if from_decimals { carried_decimals(&passed) } else { passed });
    let mut outcome = Outcome { note, used, ..Outcome::answered(mode, c, &read, value, passed) };
    // Sann og usann er ikke avrundet når tallene som ble sammenlignet, er eksakte.
    outcome.approximate = approximate
        || (decided.is_none() && (rounded_by_command || (rounded && !named_comparison)));
    outcome.exact = exact.filter(|_| decided.is_none());
    // Koeffisientene i `f := RegLin(…)` er avrundet også når alle sifrene vises.
    if rounded_by_command
        && read.assigned_value().is_some_and(|value| !value.free_symbols().is_empty())
        && let Some(line) = outcome.lines.first_mut()
    {
        result::approximate_name(line, &read);
    }
    // Navnet på en sammenligning (`t := Normalfordeling(…) > 0.5`) avgjøres i radene under.
    outcome.own = if decided.is_none() { basis } else { Basis::Exact };
    if let Some(note) = crate::solve_note::caveat(solve, caveat, approximate) {
        outcome.note = Some(note);
    }
    outcome.decimal = result::decimal_lines(mode, &read, &outcome.lines, c.degrees());
    outcome.decimal = outcome.decimal.filter(|_| !named_comparison);
    if named_comparison {
        outcome.lines.truncate(1);
    }
    outcome.long = outcome.decimal.is_some() && result::long(&read);
    if let (Some(sign), Some(line)) = (sign, outcome.lines.first_mut()) {
        sign.put_on(line);
    }
    match decided {
        Some(truth) => Outcome { boolean: Some(truth), checked, ..truth_outcome(truth, outcome) },
        None => Outcome { checked, ..outcome },
    }
}

/// Utsagnet raden spør om eller gir navn til, slik det er skrevet. Et navn alene står for det det
/// er definert som.
struct Statement<'a> {
    /// Raden før målene i figuren er satt inn.
    expr: &'a Expr,
    c: &'a Construction,
    cas: &'a SymbolicCas,
    definitions: &'a Definitions,
}

impl Statement<'_> {
    /// Utsagnet avgjort, delutsagn for delutsagn. `whole` er hele utsagnet regnet ut.
    fn checked(&self, whole: Computed) -> Option<Checked> {
        // Et navn alene står for det det er definert som, og kan alt være avgjort i raden sin.
        let question = asked_statement(self.expr);
        let name = matches!(question, Expr::Symbol(_)).then(|| question.clone());
        let written = name.or_else(|| {
            REFERENCES.with_borrow(|r| {
                let (written, values) = r.as_ref()?;
                (super::references::filled(written, values) == *self.expr).then(|| written.clone())
            })
        });
        let written = written.as_ref().map(asked_statement);
        let logic = matches!(question, Expr::Unary { .. } | Expr::Binary { .. });
        let parts = logic.then(|| Checked::new(question, written, &|e| self.computed(e))).flatten();
        let truth = setika_cas::decide(&whole.answer)?;
        parts
            .filter(|parts| parts.exact() == truth)
            .or_else(|| Checked::whole(question, written, whole))
    }

    /// Delutsagnet `part` regnet ut av motoren.
    fn computed(&self, part: &Expr) -> Option<Computed> {
        let (part, measures) = with_measures(part, self.c, self.definitions);
        let engine::Tracked { answer, names: mut used, .. } =
            self.cas.evaluate_tracked(CasMode::Exact, &part, self.definitions);
        used.extend(measures.names);
        let mut distributions = false;
        let answer = with_distributions(answer.ok()?, self.c, &mut distributions).ok()?;
        Some(Computed { answer, own: basis_of(distributions), used })
    }
}

/// `expr` med vilkårene i `Hvis` avgjort, og det de leste.
pub(super) struct Conditions {
    pub(super) expr: Expr,
    used: Vec<String>,
    /// Et vilkår er avgjort med sifrene som vises: tallene bak er ikke kjent som like.
    rounded: bool,
}

impl Conditions {
    /// Vilkårene i `Hvis` avgjort med samme regel som en sammenligning i en egen rad, så
    /// `Hvis(p == 0.84, 1, 2)` følger svaret på `p == 0.84`. `None` når tallene er eksakte: da er
    /// motorens svar det samme. `basis` er som i [`Outcome::on_inexact`].
    pub(super) fn of(
        expr: &Expr,
        c: &Construction,
        cas: &SymbolicCas,
        definitions: &Definitions,
        basis: &dyn Fn(&Leaf) -> (Basis, Option<bool>),
    ) -> Option<Conditions> {
        let found = RefCell::new((Vec::new(), false, false));
        let decided = |test: &Expr| {
            let statement = Statement { expr: test, c, cas, definitions };
            let checked = statement.checked(statement.computed(test)?)?;
            let (truth, on) = checked.truth(basis);
            let mut found = found.borrow_mut();
            checked.read(&mut found.0);
            found.1 |= on != Basis::Exact && (truth != checked.exact() || checked.meets());
            found.2 |= on != Basis::Exact;
            Some(truth)
        };
        let expr = has_condition(expr).then(|| decide_conditions(expr, &decided))?;
        let (used, rounded, inexact) = found.into_inner();
        inexact.then_some(Conditions { expr, used, rounded })
    }

    /// Svaret `outcome` på [`Self::expr`], med det vilkårene bygger på.
    pub(super) fn put_on(self, mut outcome: Outcome) -> Outcome {
        outcome.used.extend(self.used);
        outcome.approximate |= self.rounded && outcome.error.is_none();
        outcome
    }
}

/// Definisjonen `source` for figuren med vilkårene som leser en fordeling, avgjort som i raden, så
/// `Sirkel((0, 0), Hvis(p == 0.84, 1, 2))` tegner det raden svarer (#277). Figuren regner med
/// flyttall, og ville ellers svart på sin måte. Et vilkår som leser noe i figuren, står, så figuren
/// følger det.
pub(super) fn with_decided_conditions(source: Expr, c: &Construction) -> Expr {
    let distribution = |e: &Expr| super::figure_numbers::has_distribution(e);
    if !has_condition(&source) || !distribution(&source) {
        return source;
    }
    let (cas, definitions) = (SymbolicCas::default(), Definitions::default());
    decide_conditions(&source, &|test| {
        let own = names_in(test).iter().all(|name| c.find(name).is_none());
        if !own || !distribution(test) {
            return None;
        }
        let test = if c.degrees() { angles::radian_form(test) } else { test.clone() };
        let statement = Statement { expr: &test, c, cas: &cas, definitions: &definitions };
        let checked = statement.checked(statement.computed(&test)?)?;
        Some(checked.truth(&|_| (Basis::Exact, None)).0)
    })
}

/// `e` med vilkårene `decided` avgjør, byttet ut med et som er sant eller usant.
fn decide_conditions(e: &Expr, decided: &dyn Fn(&Expr) -> Option<bool>) -> Expr {
    let test = |test: &Expr| {
        let op = if decided(test)? { setika_expr::RelOp::Lt } else { setika_expr::RelOp::Gt };
        Some(Expr::relation(op, Expr::int(0), Expr::int(1)))
    };
    match e {
        Expr::Call { name, args } if name == "If" && args.len() >= 2 => {
            let tests = args.len() - args.len() % 2;
            let args = args.iter().enumerate().map(|(i, arg)| {
                let known = (i < tests && i % 2 == 0).then(|| test(arg)).flatten();
                known.unwrap_or_else(|| decide_conditions(arg, decided))
            });
            Expr::call(name.clone(), args.collect())
        }
        Expr::Assign { name, params, pieces } => {
            let pieces = pieces.iter().map(|p| setika_expr::Piece {
                value: decide_conditions(&p.value, decided),
                condition: p.condition.as_ref().map(|c| test(c).unwrap_or_else(|| c.clone())),
            });
            Expr::Assign { name: name.clone(), params: params.clone(), pieces: pieces.collect() }
        }
        e => e.map_children(|child| decide_conditions(child, decided)),
    }
}

/// Har `e` et vilkår i seg: `Hvis`, eller en delt definisjon?
fn has_condition(e: &Expr) -> bool {
    matches!(e, Expr::Call { name, .. } if name == "If")
        || matches!(e, Expr::Assign { pieces, .. } if pieces.iter().any(|p| p.condition.is_some()))
        || e.children().into_iter().any(has_condition)
}

/// Svaret når `result` har en sannsynlighet så nær 0 eller 1 at bare det kan vises
/// (`Normalfordeling(0, 1, -80)` er `≈ 0`). Radene under får kallet, ikke tallet som vises.
fn beside_whole(
    mode: CasMode,
    c: &Construction,
    result: &Expr,
    used: &[String],
) -> Option<Outcome> {
    let read = readable(&crate::probability::far_tail_shown(result, c)?, c);
    let (output, mut lines) = distribution_lines(mode, &read, c.degrees());
    for line in &mut lines {
        line.sign = ResultSign::Approx;
    }
    let answered = Outcome::answered(mode, c, &read, output, result.clone());
    Some(Outcome { used: used.to_vec(), lines, own: Basis::Digits, ..answered })
}

/// Utsagnet i raden: verdien i en definisjon, og det `Numerisk` står om.
fn asked_statement(expr: &Expr) -> &Expr {
    match expr {
        Expr::Assign { params: None, .. } => expr.assigned_value().unwrap_or(expr),
        _ => match engine::numeric_of(expr) {
            inner if inner == expr => expr,
            inner => asked_statement(inner),
        },
    }
}

/// Hva tallene i det motoren regnet ut sist, bygger på.
fn basis_of(distributions: bool) -> Basis {
    match (setika_cas::approximation(), distributions) {
        (setika_cas::Approximation::Exact, false) => Basis::Exact,
        (setika_cas::Approximation::Exact, true) => Basis::Digits,
        (setika_cas::Approximation::Numeric, _) => Basis::Computed,
        (setika_cas::Approximation::Rounded, _) => Basis::Rounded,
    }
}

/// Svaret `answer` med fordelingene motoren lot stå etter å ha satt inn variabler og funksjoner,
/// regnet ut som desimaltall (L4-C-3). `found` blir sann når det var noen.
fn with_distributions(answer: Expr, c: &Construction, found: &mut bool) -> Result<Expr, Message> {
    let answer = crate::probability::exact_in_comparison(answer);
    match crate::probability::computed_in_answer(&answer, c) {
        Some(computed) => {
            *found = true;
            computed
        }
        None => Ok(answer),
    }
}

/// Svaret `result` slik eleven leser det: vinklene i grader i gradmodus, og med dokumentets egen
/// avrunding rundet fra 15 siffer av `more_digits`.
///
/// E38 (29): sifrene rundes ikke fra de ti svaret alt er rundet til (`99949999999` med tre siffer
/// er `9.99*10^10`, ikke `1*10^11` via `9.995*10^10`). Bare når de 15 sifrene er det samme svaret.
/// Også i gradmodus (`12345678949/100` med 0 desimaler er `123456789`, ikke `123456790`; S18); et
/// svar regnet om til grader er ikke det samme svaret og beholder sitt.
fn read_back(
    question: &Expr,
    result: &Expr,
    exact: Option<&Expr>,
    more_digits: Option<&Expr>,
    c: &Construction,
) -> Expr {
    // Desimaltall i gradmodus regnes av det eksakte svaret, så vinklene blir lesbare. Også i en rad
    // med desimaltall (`Løs(cos(x) = 0.3; x)`), der `180/π` ellers står som desimaltall i svaret
    // (E146).
    if c.degrees()
        && let Some(exact) = exact
        && let Some(angles) = setika_cas::degree_solutions(question, exact)
        && let Ok(decimal) = engine::decimal_of(true, &angles)
    {
        return decimal;
    }
    let precise = more_digits
        .filter(|_| format::precision() != setika_expr::format::Precision::Standard)
        .and_then(|exact| setika_cas::decimalize(exact, PASSED_DIGITS).ok())
        .map(|e| long_wholes_in_powers(&e))
        .filter(|precise| agrees(precise, result));
    angles::read_back(c.degrees(), question, precise.as_ref().unwrap_or(result))
}

/// Tallene i et tilnærmet svar med like mange siffer som resten av motorens visning (E38 (16)).
fn with_shown_digits(read: &Expr) -> Expr {
    rewrite(read, &|e| {
        let Expr::Number(Number::Decimal { value, .. }) = e else {
            return None;
        };
        let rounded = setika_expr::format::round_significant(*value, engine::DIGITS);
        if rounded.fract() == 0.0 && value.fract() != 0.0 {
            return None;
        }
        Number::decimal(rounded).map(Expr::Number)
    })
}

/// Tegnet den første linjen får når det ikke er det [`result::row`] ga.
enum Sign {
    /// Et svar skrevet med desimaler, med det eksakte svaret motoren ga: `0.5` er eksakt det samme
    /// som `1/2`; bare et avrundet tall får `≈`.
    OfDecimals(Expr),
    /// `Numerisk` på en `Løs`-rad: svaret er tallene, mens det eksakte svaret går videre. Er tallene
    /// avrundet, får linjen `≈`, men raden under arver det eksakte.
    Rounded,
    /// D374: `Numerisk` på et eksakt tall som vises nøyaktig (`1/2` gir `0.5`), står med `=`.
    Precise,
}

/// Tegnet for `Numerisk`. Et svar som vises avrundet (`1/16` gir `0.063`), eller som motoren alt har
/// regnet med desimaltall (en regresjon), beholder `≈`.
fn numeric_sign(origin: Origin, exact: Option<&Expr>, result: &Expr) -> Option<Sign> {
    let exact = exact?;
    if !setika_cas::same_value(exact, result) {
        return Some(Sign::Rounded);
    }
    let precise = !origin.approximate
        && !origin.rounded_by_command
        && !setika_cas::has_decimal(exact)
        && !result::digits_lost(result);
    precise.then_some(Sign::Precise)
}

impl Sign {
    fn put_on(self, line: &mut ResultLine) {
        let text = &line.value.text;
        line.sign = match (self, line.sign) {
            (Sign::OfDecimals(exact), ResultSign::Equals)
                if *text != setika_cas::display_text(&exact)
                    && !result::same_value(&exact, text) =>
            {
                ResultSign::Approx
            }
            (Sign::Rounded, ResultSign::Gives) => ResultSign::Approx,
            (Sign::Precise, ResultSign::Approx) => ResultSign::Equals,
            (_, sign) => sign,
        };
    }
}

/// Linjene til et svar som bygger på et tilnærmet tall: `≈` foran, og hele tall som er avrundet, på
/// standardform.
pub(super) fn approximated(lines: &mut [ResultLine]) {
    for line in lines {
        // `f ≈ 1.235*x` har tegnet i svaret ([`result::approximate_name`]).
        if line.sign != ResultSign::Gives || !line.value.text.contains(" ≈ ") {
            line.sign = ResultSign::Approx;
        }
        let value = format::rounded_whole_in_powers(&line.value, engine::DIGITS);
        result::set_value(line, value);
    }
}

/// D1: en kommando som trenger tallverdier (`Ekstremalpunkt(f)`) kan ikke regne med en radglider,
/// for raden under står symbolsk. Punktet tegnes med gliderverdiene, og raden sier hva som mangler i
/// stedet for «Ukjent navn».
fn unvalued_slider(message: Message, c: &Construction) -> Message {
    use setika_expr::Param;
    let slider = |n: &str| super::Display::of(c).shows(n) && !FREE.with(|f| f.borrow().contains(n));
    let unknown = match message.params.get("reason") {
        Some(Param::Message(reason)) if message.is("cas.eval") && reason.is("unknownName") => {
            reason.text_param("name").map(str::to_string)
        }
        // Analysen med parametre sier hvilke som mangler; en glider er en av dem.
        _ if message.is("cas.parameterSign") || message.is("cas.parameterDomain") => message
            .text_param("names")
            .and_then(|names| names.split(", ").find(|n| slider(n)).map(str::to_string)),
        _ => None,
    };
    match unknown {
        Some(name) if slider(&name) => {
            msg!("cas.sliderNeedsValue", name = name)
        }
        _ => one_parameter(message, c),
    }
}

/// `cas.parameterSign` om ett navn sier det i entall, og sier at glideren ikke gjelder i raden
/// når navnet også er en glider på en rad over (D14, #163): meldingen nevner ellers en verdi
/// eleven ser rett over.
fn one_parameter(message: Message, c: &Construction) -> Message {
    if !message.is("cas.parameterSign") {
        return message;
    }
    match message.text_param("names") {
        Some(name) if !name.contains(", ") => {
            let name = name.to_string();
            if super::Display::of(c).shows(&name) {
                msg!("cas.parameterSignSlider", name = name)
            } else {
                msg!("cas.parameterSignOne", name = name)
            }
        }
        _ => message,
    }
}

/// La senere rader se følgen raden definerer eller føyer en startverdi til.
pub(super) fn define_sequence(
    row: &sequences::Row,
    outcome: Outcome,
    definitions: &mut Definitions,
) -> Outcome {
    if outcome.error.is_some() {
        definitions.remove(row.name());
        return outcome;
    }
    match sequences::define(row, definitions) {
        Ok(()) => outcome,
        Err(message) => Outcome::failed(message),
    }
}

/// Sammenligningen raden spør om: et navn alene gjentar svaret det står for, også når det var sann
/// eller usann, og `Numerisk` endrer ikke på det.
fn compared_question<'a>(expr: &'a Expr, definitions: &'a Definitions) -> &'a Expr {
    match expr {
        Expr::Call { args, .. } if args.len() == 1 && engine::calls(expr, CasOp::Numeric) => {
            compared_question(&args[0], definitions)
        }
        Expr::Symbol(name) => match definitions.get(name.as_str()) {
            Some(d) if d.params.is_none() => d.pieces.first().map_or(expr, |piece| &piece.value),
            _ => expr,
        },
        _ => expr,
    }
}

/// Er raden en sammenligning mellom tall (ingen ukjente) som kan avgjøres? En likning med ukjente,
/// `x = 2`, forblir en likning; kommandoer som `Løs(…)` berøres ikke.
pub(super) fn decided(mode: CasMode, question: &Expr, result: &Expr) -> Option<bool> {
    if !engine::is_statement(question) || !matches!(mode, CasMode::Exact | CasMode::Numeric) {
        return None;
    }
    setika_cas::decide(result)
}

/// Er raden et ja/nei-spørsmål til figuren (`ErVinkelrett(u, v)`, `p = ErParallell(g, h)`)?
/// Figuren svarer med 1 eller 0, som raden skriver «sann» eller «usann», slik objektet gjør.
fn is_predicate(expr: &Expr) -> bool {
    let value = match expr {
        Expr::Assign { params: None, .. } => expr.assigned_value().unwrap_or(expr),
        other => other,
    };
    let Expr::Call { name, .. } = value else { return false };
    commands::named(name)
        .any(|r| matches!(r.op, Op::Measure(MeasureOp::IsParallel | MeasureOp::IsPerpendicular)))
}

/// `Min(x^2, -1 <= x <= 2)`: et intervall som ulikhet i kallet. Uten melding sto raden uregnet
/// (E151); meldingen er den figuren gir for `Maks(x^2, -1, 3)`.
fn summary_on_interval(expr: &Expr, definitions: &Definitions) -> Option<Message> {
    use commands::ListOp;
    let Expr::Call { name, args } = expr else { return None };
    let extreme = !definitions.contains_key(name.as_str())
        && commands::named(name).any(|r| matches!(r.op, Op::List(ListOp::Min | ListOp::Max)));
    match args.as_slice() {
        [
            _,
            Expr::Relation { .. } | Expr::Binary { op: BinaryOp::And, .. } | Expr::Interval { .. },
        ] if extreme => Some(msg!("list.summaryInterval", name = name.clone())),
        _ => None,
    }
}

/// `(1, 2, 3) = (1, 2)` og `2v = [1, 2]`: to punkter eller vektorer med ulikt antall koordinater kan aldri være
/// like, så likningen er en skrivefeil og blir ikke stående (#258).
fn unequal_sides(expr: &Expr) -> bool {
    let value = match expr {
        Expr::Assign { params: None, .. } => expr.assigned_value().unwrap_or(expr),
        other => other,
    };
    let count = |e: &Expr| match e {
        Expr::Tuple(items) => Some(items.len()),
        other => other.vector_items().map(<[Expr]>::len),
    };
    match value {
        Expr::Equation { lhs, rhs } => {
            count(lhs).zip(count(rhs)).is_some_and(|(left, right)| left != right)
        }
        _ => false,
    }
}

/// `ErParallell((1, 2), (2, 4))`: et punkt skrevet rett inn har ingen retning, og raden sto uten
/// svar og melding (E151).
fn predicate_on_points(expr: &Expr) -> Option<Message> {
    let value = match expr {
        Expr::Assign { params: None, .. } => expr.assigned_value()?,
        other => other,
    };
    let Expr::Call { name, args } = value else { return None };
    args.iter().any(|a| matches!(a, Expr::Tuple(_))).then(|| {
        msg!(
            "geo.arguments",
            command = name.clone(),
            expected = msg!("expect.vectorsOrLines"),
            found = msg!("kind.point")
        )
    })
}

/// `ErParallell([1, 0], [2, 0])` med vektorene skrevet rett inn: motoren lar kallet stå, og
/// figuren har ikke noe objekt å svare med (E151). Avgjøres eksakt: parallelle når alle
/// 2×2-underdeterminantene er null, vinkelrette når skalarproduktet er null. `None` når svaret
/// avhenger av ukjente, og `Err` med kommandonavnet når et ledd verken forenkles til 0 eller er
/// klart ulik 0.
fn written_vectors_truth(value: &Expr, definitions: &Definitions) -> Option<Result<bool, String>> {
    let Expr::Call { name, args } = value else { return None };
    let op = commands::named(name).find_map(|r| match r.op {
        Op::Measure(op @ (MeasureOp::IsParallel | MeasureOp::IsPerpendicular)) => Some(op),
        _ => None,
    })?;
    let [a, b] = args.as_slice() else { return None };
    // `[1, 0]`, eller `Vektor((1, 0))` slik raden står når den ikke regnes ut (figurraden).
    let items = |e: &Expr| -> Option<Vec<Expr>> {
        // Et navn på en vektor (`w := Vektor((0, 1))`) står for verdien sin.
        let e = match e {
            Expr::Symbol(s) => match definitions.get(s.as_str()) {
                Some(d) if d.params.is_none() => &d.pieces.first()?.value,
                _ => return None,
            },
            other => other,
        };
        match e {
            Expr::Call { name, args }
                if commands::named(name)
                    .any(|r| r.op == Op::Vector(commands::VectorOp::Position)) =>
            {
                match args.as_slice() {
                    [Expr::Tuple(v)] => Some(v.clone()),
                    _ => None,
                }
            }
            other => other.vector_items().map(<[Expr]>::to_vec),
        }
    };
    let (a, b) = (items(a)?, items(b)?);
    if a.len() != b.len() || !(2..=3).contains(&a.len()) {
        return None;
    }
    let times = |x: &Expr, y: &Expr| Expr::binary(BinaryOp::Mul, x.clone(), y.clone());
    // Hvert ledd er en sum av produkter; produktene gir målestokken for avrundingsfeilen.
    let products: Vec<Vec<Expr>> = match op {
        MeasureOp::IsParallel => (0..a.len())
            .flat_map(|i| (i + 1..a.len()).map(move |j| (i, j)))
            .map(|(i, j)| vec![times(&a[i], &b[j]), times(&a[j], &b[i])])
            .collect(),
        _ => vec![a.iter().zip(&b).map(|(x, y)| times(x, y)).collect()],
    };
    let terms: Vec<(Expr, f64)> = products
        .into_iter()
        .map(|p| {
            let scale = p
                .iter()
                .map(|e| {
                    setika_expr::eval_f64(e, &setika_expr::EmptyEnv).map_or(f64::NAN, f64::abs)
                })
                .sum::<f64>();
            let term = match op {
                MeasureOp::IsParallel => Expr::binary(BinaryOp::Sub, p[0].clone(), p[1].clone()),
                _ => p.into_iter().reduce(|s, t| Expr::binary(BinaryOp::Add, s, t))?,
            };
            Some((term, scale))
        })
        .collect::<Option<_>>()?;
    // Et ledd er null når det forenkles til 0, og ulik null når det er et eksakt tall eller verdien
    // er klart unna 0, også målt mot produktene (avrundingen vokser med tallene).
    // `ln(2) + ln(3) - ln(6)` forenkles ikke, men er 0: uavgjort.
    let mut zero = true;
    for (term, scale) in terms {
        let value = setika_cas::simplify(&term).ok()?;
        if !value.free_symbols().is_empty() {
            return None;
        }
        if value == Expr::int(0) {
            continue;
        }
        let exact = super::measure::only_written_numbers(&value);
        let at = setika_expr::eval_f64(&value, &setika_expr::EmptyEnv).ok();
        let limit = 1e-6_f64.max(1e-9 * scale);
        if !exact && !at.is_some_and(|v| v.is_finite() && limit.is_finite() && v.abs() > limit) {
            return Some(Err(name.clone()));
        }
        zero = false;
    }
    Some(Ok(zero))
}

/// Svaret 1 eller 0 (også `p = 0`) på et ja/nei-spørsmål som sann eller usann.
#[expect(clippy::float_cmp, reason = "et sannhetssvar regnes ut til nøyaktig 1 eller 0")]
fn predicate_truth(result: &Expr) -> Option<bool> {
    let value = match result {
        Expr::Assign { params: None, .. } => result.assigned_value()?,
        other => other,
    };
    let v = setika_expr::eval_f64(value, &setika_expr::EmptyEnv).ok()?;
    if v == 1.0 {
        Some(true)
    } else if v == 0.0 {
        Some(false)
    } else {
        None
    }
}

/// Verdien i `navn := verdi`.
fn named_value(definition: &Expr) -> Option<&Expr> {
    match definition {
        Expr::Assign { params: None, .. } => definition.assigned_value(),
        _ => None,
    }
}

/// Raden med svaret «sann» eller «usann». Teksten er nøytral; grensesnittet bruker `boolean`.
pub(super) fn truth_outcome(truth: bool, outcome: Outcome) -> Outcome {
    let text = if truth { "true" } else { "false" };
    let value = ValueDto { text: text.to_owned(), latex: format!(r"\text{{{text}}}") };
    Outcome {
        lines: vec![result::line(ResultSign::Gives, value.clone())],
        decimal: None,
        output: Some(value),
        ..outcome
    }
}

/// La senere rader se det raden definerer. En rad uten svar skygger for navnet.
pub(super) fn define(name: &str, outcome: Outcome, definitions: &mut Definitions) -> Outcome {
    definitions.remove(name);
    let Some(Expr::Assign { params, pieces, .. }) = &outcome.result else { return outcome };
    let mut free = BTreeSet::new();
    for piece in pieces {
        free.extend(piece.value.free_symbols());
    }
    for p in params.iter().flatten() {
        free.remove(p);
    }
    if free.contains(name) {
        return Outcome::failed(msg!("circular", name = name));
    }
    let definition = Definition::pieces(params.clone(), pieces.clone());
    definitions.insert(name.to_owned(), definition);
    outcome
}

/// Heltall med flere sifre enn motoren viser, på standardform med alle sifrene i mantissen, så
/// visningen runder mantissen én gang til dokumentets siffer (E38 (29)).
fn long_wholes_in_powers(expr: &Expr) -> Expr {
    let whole = |e: &Expr| match e {
        Expr::Number(Number::Integer(text))
            if text.trim_start_matches('-').len() > usize::from(engine::DIGITS) =>
        {
            text.parse::<f64>().ok()
        }
        _ => None,
    };
    rewrite(expr, &|e| {
        // `-n` står som `-m*10^k`, slik motoren skriver det.
        let value = match e {
            Expr::Unary { op: UnaryOp::Neg, expr } => -whole(expr)?,
            other => whole(other)?,
        };
        setika_cas::standard_form(value, PASSED_DIGITS)
    })
}

/// Er `precise` det samme svaret som `result`, med flere siffer: samme form, og hvert tall likt
/// `result` sitt til ti gjeldende siffer.
fn agrees(precise: &Expr, result: &Expr) -> bool {
    let numbers = |e: &Expr| {
        let found = RefCell::new(Vec::new());
        let shape = rewrite(e, &|node| match node {
            Expr::Number(n) => {
                found.borrow_mut().push(n.to_f64());
                Some(Expr::int(0))
            }
            _ => None,
        });
        (shape, found.into_inner())
    };
    let ((shape, values), (wanted_shape, wanted)) = (numbers(precise), numbers(result));
    let close = |a: f64, b: f64| {
        let ten = |v| setika_expr::format::round_significant(v, engine::DIGITS);
        ten(a).to_bits() == ten(b).to_bits()
    };
    shape == wanted_shape
        && values.len() == wanted.len()
        && values.iter().zip(&wanted).all(|(a, b)| close(*a, *b))
}
