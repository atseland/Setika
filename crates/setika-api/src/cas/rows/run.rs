//! Utregningen av én rad mot motoren (`run`) og svaret den gir (`Outcome`), med sann/usann, følger og
//! definisjoner. Eier ikke gjennomgangen av alle radene (`compute`) og ikke målingene mot figuren (`measure`).

use super::corners::measured_fault;
use super::measure::{
    Measures, bare_r_squared, distribution_lines, exact_points_inserted, measured_from,
    measures_solutions, regression_asked, wrong_list_arity,
};
use super::references::{MAX_NODES, rewrite, size};
use crate::cas::engine::{self, shown};
use crate::cas::engine::{Definition, Definitions, SymbolicCas};
use crate::cas::sequences;
use crate::format;
use crate::result;
use crate::{CasMode, CasStatus, ErrorDto};
use crate::{ResultLine, ResultSign, ValueDto};
use setika_expr::Message;
use setika_expr::commands::{self, MeasureOp, Op};
use setika_expr::msg;
use setika_expr::{BinaryOp, Expr, Number, Piece, UnaryOp};
use setika_geo::Construction;
use setika_geo::angles;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// Gjeldende siffer i verdien en avrundet rad gir videre til `$n` og definisjoner (E35 (1)).
const PASSED_DIGITS: u8 = 15;

/// [`PASSED_DIGITS`], eller så mange siffer som det lengste desimaltallet i `written` har.
fn passed_digits(written: &Expr) -> u8 {
    let own = match written {
        Expr::Number(Number::Decimal { text, .. }) => {
            let digits = text.trim_start_matches(['-', '0', '.']);
            u8::try_from(digits.bytes().filter(u8::is_ascii_digit).count()).unwrap_or(u8::MAX)
        }
        _ => 0,
    };
    written.children().into_iter().map(passed_digits).fold(own.max(PASSED_DIGITS), u8::max)
}

/// Lengste eksakte svar en rad med desimaltall gir videre, i tegn. En kjede av slike rader (en
/// iterasjon med desimaltall) dobler ellers sifrene for hver rad.
const LONGEST_PASSED: usize = 400;

fn short_enough(exact: &Expr) -> bool {
    setika_expr::to_text(exact).len() <= LONGEST_PASSED
}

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

/// Er `name` en kommando i noen skrivemåte, også med små bokstaver?
fn is_command(name: &str) -> bool {
    let name = name.to_lowercase();
    commands::COMMANDS
        .iter()
        .flat_map(commands::Command::spellings)
        .any(|n| n.to_lowercase() == name)
}

/// Er raden en funksjonsdefinisjon skrevet som et rent uttrykk (#71)? Bare tall, konstanter,
/// regneoperasjoner, innebygde funksjoner (`sqrt`, `sin`), navn uten definisjon i CAS (variabelen,
/// en glider) og navn definert som et tall (`a := 1.23456`, [`number_definition`]), og ulikheter i
/// vilkårene. Ingen kommando (`Deriver`, `RegPot`, `Linje`), ingen likning, liste eller punkt, og
/// ingen andre definisjoner som settes inn: de vises forenklet.
pub(super) fn plain_definition(expr: &Expr, definitions: &Definitions) -> bool {
    let Expr::Assign { params: Some(params), pieces, .. } = expr else { return false };
    pieces.iter().all(|w| {
        plain_expr(&w.value, false, params, definitions)
            && w.condition.as_ref().is_none_or(|c| plain_expr(c, true, params, definitions))
    })
}

/// Er `e` et rent uttrykk som i [`plain_definition`], med variablene `params`? `condition`: en
/// ulikhet er lov (vilkåret i en delt definisjon).
pub(super) fn plain_expr(
    e: &Expr,
    condition: bool,
    params: &[String],
    definitions: &Definitions,
) -> bool {
    let here = match e {
        Expr::Number(_) | Expr::Constant(_) | Expr::Unary { .. } | Expr::Binary { .. } => true,
        Expr::Relation { .. } => condition,
        Expr::Symbol(name) => {
            // `f'` er den deriverte av en funksjon som er definert, og settes inn.
            let base = name.trim_end_matches('\'');
            let derived = base.len() < name.len() && definitions.contains_key(base);
            params.contains(name)
                || !derived && definitions.get(name).is_none_or(|d| number_definition(d).is_some())
        }
        // `sum(x, 1)` er også en kommando (summen av en liste).
        Expr::Call { name, .. } => setika_expr::is_builtin_function(name) && !is_command(name),
        _ => false,
    };
    here && e.children().into_iter().all(|child| plain_expr(child, condition, params, definitions))
}

/// Tallet en definisjon står for, når den er et tall og ikke noe mer (`a := 1.23456`, `a := 1/3`,
/// `a := sqrt(2)`): en funksjonsdefinisjon som bruker navnet, vises med tallet slik det står, uten
/// avrunding (#71, eierens valg 2026-12-23). Et uttrykk med navn i, eller en kommando, er ikke et
/// tall her.
pub(super) fn number_definition(d: &Definition) -> Option<&Expr> {
    let [piece] = d.pieces.as_slice() else { return None };
    (d.params.is_none() && d.sequence.is_none() && piece.condition.is_none())
        .then_some(&piece.value)
        .filter(|v| v.free_symbols().is_empty() && plain_expr(v, false, &[], &Definitions::new()))
}

/// `e` med kjente verdier satt inn (`known`), og fortegnet til et negativt tall som settes inn,
/// trukket sammen med tegnet foran (#125, eierens valg 2026-12-24): med `a := -2` står `x + a` som
/// `x - 2`, `x - a` som `x + 2` og `3a` som `-3 · 2`. Bare fortegnet endres; formen ellers er den
/// samme som for et positivt tall, og verdien er den samme. En potens beholder parentesen
/// (`a^2` er `(-2)^2`), og et minus eleven har skrevet selv, står.
pub(super) fn with_signs(e: &Expr, known: &dyn Fn(&Expr) -> Option<Expr>) -> Expr {
    let (negative, e) = signed(e, known);
    if negative { negated(e) } else { e }
}

/// `e` med minus foran, satt på første faktor slik eleven skriver det (`-3 · 2 x`, `-x/2`), så
/// teksten og LaTeX leses likt.
fn negated(e: Expr) -> Expr {
    // Et minus som står der fra før, går bort: `-3a` med `a := -2` er `3 · 2`.
    if let Some(rest) = without_minus(&e) {
        return rest;
    }
    match e {
        Expr::Binary { op: op @ (BinaryOp::Mul | BinaryOp::Div), lhs, rhs } => {
            Expr::binary(op, negated(*lhs), *rhs)
        }
        Expr::Number(n) => Expr::Number(match n {
            Number::Integer(s) => Number::Integer(format!("-{s}")),
            Number::Rational { num, den } => Number::Rational { num: format!("-{num}"), den },
            Number::Decimal { value, text } => {
                Number::Decimal { value: -value, text: format!("-{text}") }
            }
        }),
        other => Expr::negate(other),
    }
}

/// `e` med verdiene satt inn, som (minus?, resten): `true` når et innsatt fortegn står igjen.
fn signed(e: &Expr, known: &dyn Fn(&Expr) -> Option<Expr>) -> (bool, Expr) {
    if let Some(value) = known(e) {
        return match without_minus(&value) {
            Some(rest) => (true, rest),
            None => (false, value),
        };
    }
    match e {
        Expr::Binary { op: op @ (BinaryOp::Mul | BinaryOp::Div), lhs, rhs } => {
            let (left, lhs) = signed(lhs, known);
            let (right, rhs) = signed(rhs, known);
            (left != right, Expr::binary(*op, lhs, rhs))
        }
        Expr::Binary { op: op @ (BinaryOp::Add | BinaryOp::Sub), lhs, rhs } => {
            let lhs = with_signs(lhs, known);
            let (negative, rhs) = signed(rhs, known);
            let op = match (op, negative) {
                (BinaryOp::Add, true) => BinaryOp::Sub,
                (BinaryOp::Sub, true) => BinaryOp::Add,
                (op, _) => *op,
            };
            (false, Expr::binary(op, lhs, rhs))
        }
        // `-a` med `a := -2` er `2`; `-x` står.
        Expr::Unary { op: UnaryOp::Neg, expr } => match signed(expr, known) {
            (true, rest) => (false, rest),
            (false, rest) => (false, Expr::negate(rest)),
        },
        _ => (
            false,
            rewrite(e, &|child| (!std::ptr::eq(child, e)).then(|| with_signs(child, known))),
        ),
    }
}

/// Tallet uten minus foran, når `value` er et negativt tall (`-2`, `-1/3`, `-1.5`).
fn without_minus(value: &Expr) -> Option<Expr> {
    match value {
        Expr::Unary { op: UnaryOp::Neg, expr } => Some((**expr).clone()),
        // `-1/3`: minus på telleren.
        Expr::Binary { op: op @ (BinaryOp::Mul | BinaryOp::Div), lhs, rhs } => {
            without_minus(lhs).map(|lhs| Expr::binary(*op, lhs, (**rhs).clone()))
        }
        Expr::Number(n) if n.is_negative() => Some(Expr::Number(match n {
            Number::Integer(s) => Number::Integer(s.trim_start_matches('-').to_string()),
            Number::Rational { num, den } => Number::Rational {
                num: num.trim_start_matches('-').to_string(),
                den: den.trim_start_matches('-').to_string(),
            },
            Number::Decimal { value, text } => {
                Number::Decimal { value: -value, text: text.trim_start_matches('-').to_string() }
            }
        })),
        _ => None,
    }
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
        && (engine::calls(expr, commands::CasOp::Numeric)
            || engine::calls(expr, commands::CasOp::StandardForm))
}

pub(super) fn run(
    mode: CasMode,
    expr: Expr,
    c: &Construction,
    cas: &SymbolicCas,
    definitions: &Definitions,
) -> Outcome {
    if asks_for_digits(&expr) {
        return format::unrounded(|| run_rounded(mode, expr, c, cas, definitions));
    }
    // `Standardform(x)` er eksakt: mantissen beholder alle sifrene.
    if engine::calls(&expr, commands::CasOp::StandardForm) {
        return format::keep_mantissas(|| run_rounded(mode, expr, c, cas, definitions));
    }
    run_rounded(mode, expr, c, cas, definitions)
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
    // `read` er svaret slik det leses, `output` teksten raden viser.
    let ok = |read: &Expr, output: ValueDto, result| Outcome {
        lines: result::row(mode, read, output.clone(), c.degrees()),
        decimal: None,
        long: false,
        output: Some(output),
        status: CasStatus::Ok,
        error: None,
        result: Some(result),
        boolean: None,
        approximate: false,
        note: None,
        used: Vec::new(),
        exact: None,
        exact_behind: false,
    };
    // Radene regnes i radianer; i gradmodus skrives svaret tilbake i grader.
    let readable = |e: &Expr| if c.degrees() { angles::degree_form(e) } else { e.clone() };
    // `r(t)` etter `r(t) := …`: funksjonen med sine egne parametre.
    let own_call = match &expr {
        Expr::Call { name, args } => definitions.get(name).filter(|d| {
            // Et bundet argument (`t := 3`) gir verdien, ikke funksjonen.
            let free = |p: &str| !definitions.contains_key(p) && c.find(p).is_none();
            d.params.as_ref().is_some_and(|params| {
                params.len() == args.len()
                    && params
                        .iter()
                        .zip(args)
                        .all(|(p, a)| matches!(a,Expr::Symbol(s) if s==p) && free(p))
            })
        }),
        _ => None,
    };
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
        let read = readable(&result);
        return Outcome { used: vec![name.clone()], ..ok(&read, shown(&read), result) };
    }
    if mode == CasMode::Keep {
        let read = readable(&expr);
        return ok(&read, shown(&read), expr);
    }
    if let Some(message) = measured_fault(&expr, c, definitions) {
        return Outcome::failed(message);
    }
    if let Some(name) = measures_solutions(&expr, c, definitions) {
        return Outcome::failed(msg!("cas.coordinateOfSolutions", name = name));
    }
    if bare_r_squared(&expr, definitions) {
        return Outcome::failed(msg!("fit.input"));
    }
    if wrong_list_arity(&expr, definitions) {
        return Outcome::failed(msg!("list.required"));
    }
    if let Some(message) = summary_on_interval(&expr, definitions) {
        return Outcome::failed(message);
    }
    let predicate = is_predicate(&expr);
    if predicate && let Some(message) = predicate_on_points(&expr) {
        return Outcome::failed(message);
    }
    // `ErParallell([1, 0], [2, 0])`: avgjort her, så svaret blir 1 eller 0 som fra figuren. Kan det
    // ikke avgjøres eksakt, sier raden det.
    let undecided = RefCell::new(None);
    let expr = match predicate {
        true => rewrite(&expr, &|e| match written_vectors_truth(e, definitions)? {
            Ok(truth) => Some(Expr::int(i64::from(truth))),
            Err(name) => {
                undecided.replace(Some(name));
                None
            }
        }),
        false => expr,
    };
    if let Some(name) = undecided.take() {
        return Outcome::failed(msg!("geo.predicateUndecided", name = name));
    }
    let measures = RefCell::default();
    let expr = exact_points_inserted(&expr, c, definitions, &measures);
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
    let Measures { names: measured_names, from_figure } = measures.into_inner();
    if let Some(result) = crate::probability::cas_value(mode, &expr, c) {
        let result = match result {
            Ok(result) => result,
            Err(message) => return Outcome::failed(message),
        };
        // Fordelingene regnes mot objektene, ikke av motoren.
        let used = expr.free_symbols().into_iter().filter(|n| c.find(n).is_some()).collect();
        let read = readable(&result);
        let (shown_result, lines) = distribution_lines(mode, &read, c.degrees());
        let note = crate::probability::fraction_note(&expr);
        return Outcome { used, lines, note, ..ok(&read, shown_result, result) };
    }
    let engine::Tracked { answer, names: mut used, outside } =
        cas.evaluate_tracked(mode, &expr, definitions);
    // Fordelingene motoren lot stå etter å ha satt inn variabler og funksjoner, regnet ut som
    // desimaltall (L4-C-3).
    let distributions = std::cell::Cell::new(false);
    let computed = |a: Expr| match crate::probability::computed_in_answer(&a, c) {
        Some(found) => {
            distributions.set(true);
            found
        }
        None => Ok(a),
    };
    let answer = answer.and_then(computed);
    // `approximate`: motoren regnet numerisk, og svaret rundes og skrives med desimaler.
    // `rounded_by_command`: `Numerisk` avrundet et tall; sifrene står, men svaret og radene som
    // bruker det, får `≈` (rettingsrunde 1).
    let approximate = setika_cas::was_approximated();
    // Leses før neste kall til motoren nullstiller det (E20a, E20b).
    let caveat = setika_cas::caveat();
    let rounded_by_command = setika_cas::approximation() == setika_cas::Approximation::Rounded;
    let asked = engine::with_command(mode, &expr);
    // Raden med `$n` som plassholdere, når det er denne raden som regnes (#141).
    let referenced = REFERENCES.with_borrow(|r| {
        let (written, values) = r.as_ref()?;
        (super::references::filled(written, values) == expr)
            .then(|| (engine::with_command(mode, written), values.clone()))
    });
    let solve = crate::solve_note::operation(&asked);
    use commands::CasOp;
    let carried = if mode == CasMode::Numeric && answer.is_ok() {
        cas.evaluate(CasMode::Exact, &expr, definitions).and_then(computed).ok()
    } else {
        answer
            .as_ref()
            .ok()
            .filter(|_| approximate || matches!(solve, Some(CasOp::Solve | CasOp::ComplexSolve)))
            .cloned()
    };
    // Et mål står i `expr` med tallene det er regnet av, desimaltall bare når de er det.
    let by_value = used.clone();
    used.extend(measured_names);
    // Brukerens valg 2026-12-07: en rad med desimaltall, direkte eller via en definisjon, har
    // praktiske tall som svaret skal skrives med desimaler. Det samme gjelder når motoren selv
    // har regnet en del numerisk, så en desimalbrøk aldri står som eksakt.
    // Fordelinger regnet ut i svaret er desimaltall i begge modusene (L4-C-3).
    //
    // Desimaltallene leses av raden og av verdiene den slår opp, før svaret er forenklet: `4.0/2`
    // er 2, men bygger på et desimaltall. Merket følger tallene ([`carried_decimals`]) til radene
    // under.
    let written_decimals = setika_cas::has_decimal(&expr)
        || by_value.iter().any(|n| {
            definitions
                .get(n)
                .is_some_and(|d| d.pieces.iter().any(|p| setika_cas::has_decimal(&p.value)))
        });
    let decimal_row = distributions.get()
        || mode != CasMode::Numeric
            && !engine::calls(&expr, CasOp::StandardForm)
            && (approximate
                || written_decimals
                // E148: motoren regnet selv ut et desimaltall av eksakte inndata (forklaringsgraden,
                // en lang sum); en avrundet visning av det får `≈`. `Numerisk` har egne siffer.
                || !engine::calls(&expr, CasOp::Numeric)
                    && answer.as_ref().is_ok_and(setika_cas::has_decimal)
                // E162: et tall avrundet av `Numerisk` og regnet videre (`Numerisk(1/3; 15) + 1`)
                // er blitt en brøk; den skrives med desimaler som tallet den kom fra.
                || rounded_by_command && answer.as_ref().is_ok_and(|a| !setika_cas::has_decimal(a)));
    // Svaret før det ble skrevet med desimaler; en avrundet verdi får `≈`.
    let mut exact_text = None;
    let mut exact_answer = None;
    // `Faktoriser(0.5*24)` er `2^2*3`: der er faktorene svaret, ikke tallet 12.
    let factors = |e: &Expr| {
        engine::calls(&expr, CasOp::Factor)
            && setika_expr::eval_f64(e, &setika_expr::EmptyEnv).is_ok_and(|v| v.fract() == 0.0)
    };
    let answer = answer.map(|result| match decimal_row && !factors(&result) {
        // Lar motoren svaret eksakt stå når det ikke lar seg skrive som desimaltall.
        true => match setika_cas::decimalize(&result, engine::DIGITS) {
            Ok(decimal) => {
                exact_text = Some(setika_cas::display_text(&result));
                exact_answer = Some(result.clone());
                decimal
            }
            Err(_) => result,
        },
        false => result,
    });
    // I gradmodus avrundes vinkelfunksjoner med ukjente av det eksakte svaret, mens `π/180` ennå
    // kan strykes (L4-C-2).
    let degree_source = match mode {
        CasMode::Numeric => carried.as_ref(),
        _ => exact_answer.as_ref(),
    };
    let answer = match degree_source {
        Some(exact) if c.degrees() && angles::has_free_angle(exact) => answer.map(|result| {
            let decimal = |e: &Expr| setika_cas::decimalize(e, engine::DIGITS);
            angles::decimal_in_degrees(exact, &decimal).unwrap_or(result)
        }),
        _ => answer,
    };
    match answer {
        Ok(result) => {
            // Motorens form (radianer) lagres og sammenlignes; gradformen bare til tilbakelesing.
            let inserted = engine::inserted(&asked, definitions);
            if let Some(message) =
                super::domain::outside_domain(&asked, &inserted, &result, outside, definitions)
            {
                return Outcome::failed(message);
            }
            let question = angles::degree_form(&inserted);
            // E38 (29): med dokumentets egen avrunding rundes visningen fra 15 siffer, ikke fra de
            // ti svaret alt er rundet til (`99949999999` med tre siffer er `9.99*10^10`, ikke
            // `1*10^11` via `9.995*10^10`). Bare når de 15 sifrene er det samme svaret. Også i
            // gradmodus (`12345678949/100` med 0 desimaler er `123456789`, ikke `123456790`; S18);
            // et svar regnet om til grader er ikke det samme svaret og beholder sitt.
            // `Numerisk(x)` uten siffer viser `x` med dokumentets siffer; med siffer står de.
            let numeric_of = match &expr {
                Expr::Call { args, .. }
                    if args.len() == 1 && engine::calls(&expr, CasOp::Numeric) =>
                {
                    cas.evaluate(CasMode::Exact, &args[0], definitions).ok()
                }
                _ => None,
            };
            let source = match rounded_by_command {
                true => numeric_of.as_ref(),
                false => degree_source,
            };
            let precise = source
                .filter(|_| format::precision() != setika_expr::format::Precision::Standard)
                .and_then(|exact| setika_cas::decimalize(exact, PASSED_DIGITS).ok())
                .map(|e| long_wholes_in_powers(&e))
                .filter(|precise| agrees(precise, &result));
            let mut read =
                angles::read_back(c.degrees(), &question, precise.as_ref().unwrap_or(&result));
            // Desimaltall i gradmodus regnes av det eksakte svaret, så vinklene blir lesbare. Også
            // i en rad med desimaltall (`Løs(cos(x) = 0.3; x)`), der `180/π` ellers står som
            // desimaltall i svaret (E146).
            if c.degrees()
                && let Some(exact) = degree_source
                && let Some(angles) = setika_cas::degree_solutions(&question, exact)
                && let Ok(decimal) = engine::decimal_of(true, &angles)
            {
                read = decimal;
            }
            // `Løs` på en ulikhet: intervallene er alternativer og skrives med ∨, som løsningene av
            // en likning, ikke med komma som kan leses som «og» (E140).
            if matches!(solve, Some(CasOp::Solve))
                && let Some(union) = interval_union(&read)
            {
                read = union;
            }
            let note = crate::solve_note::empty_solution(&asked, &result, |complex| {
                cas.evaluate(CasMode::Exact, &complex, definitions).ok()
            });
            if approximate {
                read = rewrite(&read, &|e| {
                    let Expr::Number(Number::Decimal { value, .. }) = e else {
                        return None;
                    };
                    // Like mange siffer som resten av motorens visning (E38 (16)).
                    let rounded = setika_expr::format::round_significant(*value, engine::DIGITS);
                    if rounded.fract() == 0.0 && value.fract() != 0.0 {
                        return None;
                    }
                    Number::decimal(rounded).map(Expr::Number)
                });
            }
            // Definisjonen slik den er skrevet, med kjente verdier satt inn: `(a x + 3)/3` med
            // `a := 3` er `(3x + 3)/3`. Kravene sjekkes på den, så `(x - a)/(x - a)` med `a := 2`
            // ikke er definert i 2, slik den vises (K1). `written` er motorens form (radianer) og
            // regnes videre med; `displayed` er gradformen i gradmodus (K2).
            let bound: &[String] = match &inserted {
                Expr::Assign { params: Some(p), .. } => p,
                _ => &[],
            };
            let known = |e: &Expr| match e {
                Expr::Symbol(n) if !bound.contains(n) => match definitions.get(n)? {
                    Definition { params: None, sequence: None, pieces } if pieces.len() == 1 => {
                        Some(pieces[0].value.clone())
                    }
                    _ => None,
                },
                _ => None,
            };
            let with_values = |e: &Expr, put: &dyn Fn(&Expr) -> Expr| match e {
                Expr::Assign { name, params, pieces } => Expr::Assign {
                    name: name.clone(),
                    params: params.clone(),
                    pieces: pieces
                        .iter()
                        .map(|w| Piece {
                            value: put(&w.value),
                            condition: w.condition.as_ref().map(put),
                        })
                        .collect(),
                },
                other => other.clone(),
            };
            let written = with_values(&inserted, &|e| rewrite(e, &known));
            // Visningen trekker sammen fortegnet til et negativt tall som settes inn (#125), også
            // for et svar fra en rad over (`$n`, #141).
            let signed = |e: &Expr| with_signs(e, &known);
            let shown_from = match &referenced {
                Some((written, values)) => {
                    let from_rows = |e: &Expr| match e {
                        Expr::Symbol(n) => values.get(n).cloned(),
                        _ => None,
                    };
                    let folded = with_values(written, &|e| with_signs(e, &from_rows));
                    engine::inserted(&folded, definitions)
                }
                None => inserted.clone(),
            };
            let displayed = super::measure::without_marks(&match c.degrees() {
                true => with_values(&angles::written_degree_form(&shown_from), &signed),
                false => with_values(&shown_from, &signed),
            });
            // Et navn med en verdi uten definisjon her (en glider i figuren) er ingen ukjent.
            let lost_in = |written: &Expr, result: &Expr| -> Vec<Expr> {
                let unknown = |l: &Expr| {
                    l.free_symbols()
                        .iter()
                        .all(|n| !definitions.contains_key(n) && c.find(n).is_none())
                };
                lost_domain(written, result).into_iter().filter(unknown).collect()
            };
            let lost = lost_in(&written, &result);
            // `f(x) := Hvis(x < 5, x/x, 7)` og `g(x) := f(x)` med en delt `f` er skrevet som én bit,
            // men regnes ut som flere. En bit som mistet et krav, står uten forenkling.
            let divided = match (&written, &result) {
                (
                    Expr::Assign { pieces: written, .. },
                    Expr::Assign { name, params: params @ Some(_), pieces },
                ) if written.len() != pieces.len() => engine::divided(&asked, definitions)
                    .filter(|own| {
                        own.len() == pieces.len()
                            && own.iter().zip(pieces).all(|(o, r)| o.condition == r.condition)
                    })
                    .map(|own| {
                        let one = |p: &Piece| Expr::Assign {
                            name: name.clone(),
                            params: params.clone(),
                            pieces: vec![p.clone()],
                        };
                        let kept = own.into_iter().zip(pieces);
                        kept.map(|(o, r)| (!lost_in(&one(&o), &one(r)).is_empty()).then_some(o))
                            .collect::<Vec<_>>()
                    })
                    .filter(|kept| kept.iter().any(Option::is_some)),
                _ => None,
            };
            let with_own = |computed: Vec<Piece>, own: Vec<Option<Piece>>| -> Vec<Piece> {
                computed.into_iter().zip(own).map(|(c, o)| o.unwrap_or(c)).collect()
            };
            if let (Some(own), Expr::Assign { name, params, pieces }) = (&divided, &read) {
                let own = own.iter().map(|o| {
                    o.as_ref().map(|p| Piece::new(readable(&p.value), p.condition.clone()))
                });
                read = Expr::Assign {
                    name: name.clone(),
                    params: params.clone(),
                    pieces: with_own(pieces.clone(), own.collect()),
                };
            }
            // D345 H1: tok forenklingen bort et krav (en forkorting), vises definisjonen slik den
            // er skrevet: `f(x) := (x + 1)/(x^2 - 1)` svarer `f(x) = (x + 1)/(x^2 - 1)`, ikke
            // `1/(x - 1)`. Det samme når en brøk ble forkortet uten at et krav forsvant:
            // `(2x + 4)/2` og `(x^2 + 1)/(x^2 + 1)` står (R4). Kjente verdier er satt inn i begge.
            // Ellers vises den forenklet som før (agentens forslag).
            let cancelled = |w: &Piece, r: &Piece| {
                let Expr::Binary { op: BinaryOp::Div, rhs: below, .. } = &w.value else {
                    return false;
                };
                let r = match &r.value {
                    Expr::Unary { op: UnaryOp::Neg, expr } => expr,
                    other => other,
                };
                let Expr::Binary { op: BinaryOp::Div, rhs: kept, .. } = r else { return true };
                let gap = Expr::binary(BinaryOp::Sub, (**below).clone(), (**kept).clone());
                cas.evaluate(CasMode::Exact, &gap, definitions)
                    .ok()
                    .is_none_or(|d| setika_expr::to_text(&d) != "0")
            };
            // Definisjonsmengden definisjonen har fått av funksjonene i den, hører med også når
            // uttrykket står som skrevet: `g(x) := f(x)^2` med `f(x) := sqrt(x), x > 1`.
            let inherited: Vec<bool> = match (&asked, &result) {
                (Expr::Assign { pieces: own, .. }, Expr::Assign { pieces, .. })
                    if own.len() == pieces.len() =>
                {
                    own.iter().zip(pieces).map(|(o, r)| o.condition != r.condition).collect()
                }
                _ => Vec::new(),
            };
            let as_written = |written: &[Piece], computed: &[Piece]| -> Vec<Piece> {
                let own = written.iter().zip(computed).enumerate();
                own.map(|(i, (w, r))| match inherited.get(i) {
                    Some(true) => Piece::new(w.value.clone(), r.condition.clone()),
                    _ => w.clone(),
                })
                .collect()
            };
            let mut stands_as_written = as_typed;
            if let (Expr::Assign { pieces: written, .. }, Expr::Assign { name, params, pieces }) =
                (&written, &read)
                && let Expr::Assign { pieces: displayed, .. } = &displayed
                && params.is_some()
                && written.len() == pieces.len()
                && displayed.len() == pieces.len()
                && (!lost.is_empty() || written.iter().zip(pieces).any(|(w, r)| cancelled(w, r)))
            {
                read = Expr::Assign {
                    name: name.clone(),
                    params: params.clone(),
                    pieces: as_written(displayed, pieces),
                };
                stands_as_written |= !result::digits_lost(&read);
            }
            // #71 (D345): en funksjonsdefinisjon eleven har skrevet som et rent uttrykk, vises slik
            // den er skrevet, med tallene eleven skrev og uten at leddene slås sammen.
            if as_typed
                && let Expr::Assign { pieces: typed, .. } = &displayed
                && let Expr::Assign { name, params, pieces } = &read
                && params.is_some()
                && typed.len() == pieces.len()
            {
                read = Expr::Assign {
                    name: name.clone(),
                    params: params.clone(),
                    pieces: as_written(typed, pieces),
                };
            }
            // E146: en vinkel i Grader overalt vises med gradtegn.
            let read = match c.degrees() && crate::cas::degree_answer::asked() {
                true => crate::cas::degree_answer::marked(read),
                false => read,
            };
            // En fordeling er regnet ut med alle sifrene; visningen har ti (T2-G-1).
            let value = match distributions.get() {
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
            let decided = match predicate {
                true => predicate_truth(&result),
                false => decided(mode, &expr, &result),
            };
            // Svaret radene under får, er det avrundede desimalsvaret: da er det tilnærmet, og
            // radene som bruker det, får `≈` (runde 2: L2-C-4).
            // Også når raden under arver det eksakte svaret (`Løs`): et vist desimalsvar som er
            // avrundet, har alltid `≈`.
            let hides_exact =
                exact_answer.as_ref().is_some_and(|exact| !setika_cas::same_value(exact, &result));
            // En definisjon som vises slik den er skrevet (`f(x) := 2.5x + 1/3`), er ikke avrundet
            // (D374).
            let rounded = hides_exact
                && !(stands_as_written
                    && exact_answer
                        .as_ref()
                        .is_some_and(|exact| setika_cas::same_value(exact, &written)));
            let numeric_rounded = mode == CasMode::Numeric
                && carried.as_ref().is_some_and(|exact| !setika_cas::same_value(exact, &result));
            // D374: `Numerisk` på et eksakt tall som vises nøyaktig (`1/2` gir `0.5`), står med
            // `=`. Et svar som vises avrundet (`1/16` gir `0.063`), eller som motoren alt har regnet med desimaltall (en regresjon), beholder `≈`.
            let numeric_exact = mode == CasMode::Numeric
                && !approximate
                && !rounded_by_command
                && carried.as_ref().is_some_and(|exact| {
                    !setika_cas::has_decimal(exact) && setika_cas::same_value(exact, &result)
                })
                && !result::digits_lost(&result);
            // Radene under regner videre med det eksakte svaret, merket som desimaltall så de også
            // skriver svaret slik (D45): `1.5/7` og så `$1*7` er nøyaktig 1.5 (eierens valg
            // 2026-12-31). Bygger svaret på et tilnærmet tall, følger 15 gjeldende siffer med, ikke
            // bare de ti som vises (E35 (1)). Har eleven skrevet et tall med flere siffer, følger
            // alle med (#207): `f(x)` under skal være den samme funksjonen som figuren tegner.
            let computed = approximate || rounded_by_command || distributions.get() || from_figure;
            let exact = exact_answer
                .clone()
                .filter(|e| !computed && !setika_cas::has_decimal(e) && short_enough(e));
            let passed = carried
                .or_else(|| exact.clone().filter(|_| hides_exact))
                .or_else(|| {
                    let exact = exact_answer.as_ref().filter(|_| hides_exact)?;
                    setika_cas::decimalize(exact, passed_digits(&written)).ok()
                })
                .unwrap_or(result);
            let passed = match decimal_row || written_decimals {
                true => super::measure::carried_decimals(&passed),
                false => passed,
            };
            // E85 (1): når forenklingen tok bort et krav, regner en definisjon videre med uttrykket
            // slik det er skrevet (`g(x) := sqrt(x)^2`, så `g(-1)` er ikke -1). Merknaden om kravet
            // er fjernet (D345 B1).
            // Det samme når en derivert i definisjonen mistet et krav: `g(x) := f'(x)` med
            // `f(x) := ln(x)` vises som `1/x`, men `g(-1)` er ikke definert.
            let passed = match (divided, passed) {
                (Some(own), Expr::Assign { name, params, pieces }) => {
                    Expr::Assign { name, params, pieces: with_own(pieces, own) }
                }
                (_, passed) => passed,
            };
            let passed = match (&written, passed) {
                (Expr::Assign { pieces: written, .. }, Expr::Assign { name, params, pieces })
                    if written.len() == pieces.len()
                        && (params.is_some() && !lost.is_empty()
                            || engine::derivative_loses_domain(
                                params.as_deref(),
                                written,
                                &pieces,
                                definitions,
                            )) =>
                {
                    let pieces = as_written(written, &pieces);
                    Expr::Assign { name, params, pieces }
                }
                (_, passed) => passed,
            };
            let mut outcome = Outcome { note, used, ..ok(&read, value, passed) };
            outcome.approximate = approximate || rounded || rounded_by_command;
            outcome.exact = exact;
            if let Some(note) = crate::solve_note::caveat(solve, caveat, approximate) {
                outcome.note = Some(note);
            }
            outcome.decimal = result::decimal_lines(mode, &read, &outcome.lines, c.degrees());
            outcome.long = outcome.decimal.is_some() && result::long(&read);
            if mode == CasMode::Exact
                && let Some(before) = exact_text
                && let Some(line) = outcome.lines.first_mut()
                && line.sign == ResultSign::Equals
                && line.value.text != before
                // `0.5` er eksakt det samme som `1/2`; bare et avrundet tall får `≈`.
                && !exact_answer.as_ref().is_some_and(|e| result::same_value(e, &line.value.text))
            {
                line.sign = ResultSign::Approx;
            }
            // `Numerisk` på en `Løs`-rad: svaret er tallene, mens det eksakte svaret går videre
            // (`carried`). Er tallene avrundet, får linjen `≈`, men raden under arver det eksakte.
            if numeric_rounded
                && let Some(line) = outcome.lines.first_mut()
                && line.sign == ResultSign::Gives
            {
                line.sign = ResultSign::Approx;
            }
            if numeric_exact
                && let Some(line) = outcome.lines.first_mut()
                && line.sign == ResultSign::Approx
            {
                line.sign = ResultSign::Equals;
            }
            match decided {
                Some(truth) => Outcome { boolean: Some(truth), ..truth_outcome(truth, outcome) },
                None => outcome,
            }
        }
        // Navnene motoren slo opp før den ga opp, følger med (Codex F1).
        Err(message) => Outcome { used, ..Outcome::engine(unvalued_slider(message, c)) },
    }
}

/// Linjene til et svar som bygger på et tilnærmet tall: `≈` foran, og hele tall som er avrundet, på
/// standardform.
pub(super) fn approximated(lines: &mut [ResultLine]) {
    for line in lines {
        line.sign = ResultSign::Approx;
        let value = format::rounded_whole_in_powers(&line.value, engine::DIGITS);
        result::set_value(line, value);
    }
}

/// Løsningene av en ulikhet (`{x <= -2, x >= 2}`, `{-2 < x ∧ x < 2}`) som ett utsagn med ∨ mellom
/// intervallene; `None` for alt annet.
pub(super) fn interval_union(read: &Expr) -> Option<Expr> {
    let Expr::List(items) = read else { return None };
    let relation = |e: &Expr| matches!(e, Expr::Relation { .. });
    let interval = |e: &Expr| match e {
        Expr::Binary { op: BinaryOp::And, lhs, rhs } => relation(lhs) && relation(rhs),
        other => relation(other),
    };
    if !items.iter().all(interval) {
        return None;
    }
    items.iter().cloned().reduce(|a, b| Expr::binary(BinaryOp::Or, a, b))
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
/// Kommandoene som skriver om et uttrykk uten å regne noe nytt ut av det.
const REWRITES: [commands::CasOp; 4] = [
    commands::CasOp::Simplify,
    commands::CasOp::Expand,
    commands::CasOp::Factor,
    commands::CasOp::PartialFractions,
];

/// Kravene `question` stiller slik raden er skrevet, som svaret `result` ikke viser (E85 (1)).
/// Bare for vanlig utregning og kommandoene som skriver om (`REWRITES`); `Løs`, `Deriver` og de
/// andre har egne regler for definisjonsmengden. En definisjon sammenlignes bit for bit, med
/// definisjonsmengden som er oppgitt.
fn lost_domain(question: &Expr, result: &Expr) -> Vec<Expr> {
    fn has_command(e: &Expr) -> bool {
        matches!(e, Expr::Call { name, .. } if setika_cas::command_op(name).is_some())
            || e.children().into_iter().any(has_command)
    }
    let rewritten = |e: &Expr| {
        let call = REWRITES.iter().any(|op| engine::calls(e, *op));
        let inside = match e {
            Expr::Call { args, .. } if call => args.iter().any(has_command),
            other => has_command(other),
        };
        !inside
    };
    let answer = |e: &Expr| {
        !matches!(e, Expr::Equation { .. } | Expr::Relation { .. } | Expr::Text(_))
            && !setika_cas::has_conditions(e)
    };
    match (question, result) {
        (Expr::Assign { pieces: written, .. }, Expr::Assign { pieces, .. })
            if written.len() == pieces.len() =>
        {
            let mut lost: Vec<Expr> = Vec::new();
            for (w, a) in written.iter().zip(pieces) {
                if rewritten(&w.value) && answer(&a.value) {
                    for c in setika_cas::lost_conditions(&w.value, &a.value, w.condition.as_ref()) {
                        if !lost.contains(&c) {
                            lost.push(c);
                        }
                    }
                }
            }
            lost
        }
        (Expr::Assign { .. }, _) | (_, Expr::Assign { .. }) => Vec::new(),
        (q, r) if rewritten(q) && answer(r) => setika_cas::lost_conditions(q, r, None),
        _ => Vec::new(),
    }
}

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

/// Er raden en sammenligning mellom tall (ingen ukjente) som kan avgjøres? En likning med ukjente,
/// `x = 2`, forblir en likning; kommandoer som `Løs(…)` berøres ikke.
pub(super) fn decided(mode: CasMode, question: &Expr, result: &Expr) -> Option<bool> {
    let logic = matches!(
        question,
        Expr::Relation { .. }
            | Expr::Equation { .. }
            | Expr::Unary { op: UnaryOp::Not, .. }
            | Expr::Binary { op: BinaryOp::And | BinaryOp::Or, .. }
    );
    if !logic || !matches!(mode, CasMode::Exact | CasMode::Numeric) {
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
        let exact = matches!(value, Expr::Number(_));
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
