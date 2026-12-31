//! Ett regnestykke utenfor radene, regnet ut og kontrollert som en CAS-rad: Kalkulator bruker det,
//! så de to flatene gir samme svar, tegn (`=`, `≈`) og feil. Eier ikke det som hører til dokumentet
//! (figuren, `$n`, glidere og navnene i radene over); det gjør `compute`.

use super::comparison::Basis;
use super::figure_answer::FIGURE_ERRORS;
use super::locals::{Locals, unknown_command};
use super::missing_names::Names;
use super::reading::{UNKNOWNS, known_name, single_equation, unknown_function};
use super::run::{Outcome, approximated, as_typed, miscounted, run};
use super::written_form::plain_definition;
use crate::cas::degree_answer;
use crate::cas::engine::{self, Definitions, SymbolicCas, shown};
use crate::{CasMode, ResultLine, ValueDto};
use setika_expr::commands::{self, CasOp, Owner};
use setika_expr::{Expr, Message, msg};
use setika_geo::{Construction, angles};

/// Regnestykket slik det er skrevet og lest.
pub(crate) struct Question<'a> {
    pub text: &'a str,
    /// Uttrykket slik eleven skrev det.
    pub written: &'a Expr,
    /// Det samme i motorens form (radianer).
    pub asked: &'a Expr,
    /// Det eleven skrev, er en vinkel i Grader overalt (E146).
    pub angle: bool,
}

/// Svaret på et regnestykke.
pub(crate) struct Alone {
    pub lines: Vec<ResultLine>,
    /// Linjene med desimaltall, når de er skrevet annerledes enn `lines`.
    pub decimal: Option<Vec<ResultLine>>,
    /// Det eksakte svaret er langt: `decimal` vises (D81).
    pub long: bool,
    /// Svaret slik det vises, eksakt når det finnes en eksakt form.
    pub shown: ValueDto,
    /// Svaret det regnes videre med, skrevet i dokumentets vinkelenhet.
    pub read: Expr,
    /// `read` er tilnærmet: det som bygger på det, får `≈`.
    pub approximate: bool,
    /// `read` er det eksakte svaret på et regnestykke med desimaltall: det som bygger på det,
    /// skrives også med desimaler (D45).
    pub from_decimals: bool,
    /// En sammenligning som er avgjort.
    pub boolean: Option<bool>,
    pub note: Option<Message>,
}

/// Regn ut `question` med `definitions`; `inexact` sier om navnet står for et tilnærmet tall, og
/// `digits_only` om det står for et tall som bare finnes som sifre (en fordeling).
pub(crate) fn alone(
    question: &Question,
    c: &Construction,
    cas: &SymbolicCas,
    definitions: &Definitions,
    inexact: &dyn Fn(&str) -> bool,
    digits_only: &dyn Fn(&str) -> bool,
) -> Result<Alone, Message> {
    let Question { text, written, asked, angle } = *question;
    let locals = Locals::start(&[], c);
    if let Some(message) = unknown_command(written, &locals, None) {
        return Err(message);
    }
    let known = |n: &str| definitions.contains_key(n) || known_name(n, c, &locals);
    let names = Names { known: &known, definitions, c };
    if let Some(message) = unknown_function(written, CasMode::Exact, c, &locals, &known)
        .or_else(|| names.tangent_curve(written))
    {
        return Err(message);
    }
    let typed = plain_definition(written, definitions)
        && !written.free_symbols().iter().any(|name| inexact(name));
    let outcome = degree_answer::asking(angle, || {
        as_typed(typed, || run(CasMode::Exact, asked.clone(), c, cas, definitions))
    });
    let outcome = miscounted(outcome, written, definitions, || false);
    let built_on_inexact = outcome.used.iter().any(|name| inexact(name));
    let mut outcome = outcome.on_inexact(&|leaf| {
        let basis = match leaf.used() {
            used if used.iter().any(|name| inexact(name)) => Basis::Rounded,
            used if used.iter().any(|name| digits_only(name)) => Basis::Digits,
            _ => Basis::Exact,
        };
        (basis, None)
    });
    if let Some(message) = figure_command(written, &outcome, definitions) {
        return Err(message);
    }
    if let Some(error) = outcome.error {
        return Err(error.into());
    }
    if outcome.boolean.is_some() && single_equation(text, CasMode::Exact, written) {
        return Err(msg!("cas.equalsIsNotACheck"));
    }
    let Some(result) = outcome.result else { return Err(msg!("cas.undefined")) };
    // Et svar med desimaltall eleven skrev (`1.5/7`), har en eksakt verdi. Den regnes videre med, så
    // sifrene som ikke vises, ikke går tapt.
    let exact = outcome.exact.filter(|_| !built_on_inexact);
    let approximate = exact.is_none() && (outcome.approximate || built_on_inexact);
    if approximate {
        approximated(&mut outcome.lines);
        approximated(outcome.decimal.as_deref_mut().unwrap_or_default());
    }
    let first = outcome.lines.first().map(|l| l.value.clone());
    let output = outcome.output.or(first).unwrap_or_else(|| shown(&result));
    let question = engine::with_functions(asked, definitions);
    let read = angles::read_back(c.degrees(), &question, exact.as_ref().unwrap_or(&result));
    let read = if angle { degree_answer::marked(read) } else { read };
    // Løsningen av en ulikhet regnes videre med slik den vises: intervaller med ∨ mellom.
    let solved = matches!(crate::solve_note::operation(asked), Some(CasOp::Solve));
    let read = setika_cas::interval_union(&read).filter(|_| solved).unwrap_or(read);
    let from_decimals = exact.is_some();
    let shown = if from_decimals { shown(&read) } else { output };
    Ok(Alone {
        lines: outcome.lines,
        decimal: outcome.decimal,
        long: outcome.long,
        shown,
        read,
        approximate,
        from_decimals,
        boolean: outcome.boolean,
        note: outcome.note,
    })
}

/// En kommando for figuren som motoren ikke regnet ut (`Avstand(A, B)`, `Skjæring(x^2, x + 2)`). En
/// CAS-rad svarer da med objektet i figuren; her finnes ingen, så svaret er hva som mangler: navnet,
/// eller en rad å skrive kommandoen i.
fn figure_command(written: &Expr, outcome: &Outcome, definitions: &Definitions) -> Option<Message> {
    let call = match (&outcome.error, &outcome.result) {
        (Some(error), _) if !FIGURE_ERRORS.contains(&&*error.code) => return None,
        (Some(_), _) => figure_call(written)?,
        (None, result) => figure_call(result.as_ref()?)?,
    };
    let unknown = call.free_symbols().into_iter().find(|n| {
        !UNKNOWNS.contains(&n.as_str()) && n != "t" && !definitions.contains_key(n.as_str())
    });
    if let Some(name) = unknown {
        return Some(msg!("unknownName", name = name));
    }
    let Expr::Call { name, .. } = call else { return None };
    // Et mål med argumenter det ikke tar (`Avstand((0, 2), x > 1)`), er en feil også i CAS.
    let measure = commands::named(name).any(|c| c.owner() == Owner::Measure);
    (!measure || outcome.error.is_none()).then(|| msg!("calc.figureCommand", name = name.as_str()))
}

/// Det første kallet i `e` til en kommando som lager eller måler et objekt i figuren.
fn figure_call(e: &Expr) -> Option<&Expr> {
    let figure = |owner| {
        use Owner::{Action, Construction, Curve, Measure, Path, Space, Surface, Text, Vector};
        matches!(
            owner,
            Action | Construction | Curve | Measure | Path | Space | Surface | Text | Vector
        )
    };
    match e {
        Expr::Call { name, .. }
            if e.vector_items().is_none()
                && commands::named(name).any(|c| figure(c.owner()))
                && !commands::named(name).any(|c| c.owner() == Owner::Cas) =>
        {
            Some(e)
        }
        _ => e.children().into_iter().find_map(figure_call),
    }
}
