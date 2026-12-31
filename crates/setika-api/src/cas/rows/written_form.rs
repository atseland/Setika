//! En definisjon slik den er skrevet: når den vises og gis videre uten forenkling, med kjente verdier
//! og fortegn satt inn ([`WrittenForm`]). Eier hva som teller som et rent uttrykk, og hvilke krav
//! forenklingen tok bort, men ikke hvor tallene kommer fra (`origin`).

use super::origin::without_marks;
use super::references::rewrite;
use crate::cas::engine::{self, Definition, Definitions, SymbolicCas};
use crate::{CasMode, result};
use setika_expr::commands;
use setika_expr::{BinaryOp, Expr, Number, Piece, UnaryOp};
use setika_geo::Construction;
use setika_geo::angles;
use std::collections::BTreeMap;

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
    let statement = |e: &Expr| matches!(e, Expr::Equation { .. } | Expr::Relation { .. });
    match (question, result) {
        (Expr::Assign { params, pieces: written, .. }, Expr::Assign { pieces, .. })
            if written.len() == pieces.len() =>
        {
            // Et navn for en likning (`u := x^2/x = 0`) løses i radene under.
            let equation = |e: &Expr| params.is_none() && statement(e);
            let mut lost: Vec<Expr> = Vec::new();
            for (w, a) in written.iter().zip(pieces) {
                if rewritten(&w.value) && (answer(&a.value) || equation(&a.value)) {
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
        // Også en likning uten navn løses i radene under, med `$n` (#278).
        (q, r) if rewritten(q) && (answer(r) || statement(q) && statement(r)) => {
            setika_cas::lost_conditions(q, r, None)
        }
        _ => Vec::new(),
    }
}

/// Mistet en bit av definisjonen kravet om hele tall, som i `f(n) := nCr(n, 2) - nCr(n, 2) + n`?
fn loses_count(written: &Expr, result: &Expr) -> bool {
    match (written, result) {
        (Expr::Assign { pieces: w, .. }, Expr::Assign { pieces: r, .. }) if w.len() == r.len() => {
            w.iter().zip(r).any(|(w, r)| setika_cas::loses_count(&w.value, &r.value))
        }
        _ => false,
    }
}

/// Uttrykket en kommando bare skriver om (`Forenkle(x/x + x)`): det har samme verdi, og alle kravene
/// sine.
fn rewritten_of(e: &Expr) -> Option<&Expr> {
    let Expr::Call { args, .. } = e else { return None };
    let rewrites = REWRITES.iter().chain(&[commands::CasOp::ComplexFactor]);
    rewrites.into_iter().any(|op| engine::calls(e, *op)).then(|| args.first())?
}

/// `e` der hver kommando som bare skriver om, er byttet med uttrykket den skriver om, også inne i
/// et annet uttrykk: `Forenkle(x/x) + x` er `x/x + x`.
fn unrewritten(e: &Expr) -> Expr {
    rewrite(e, &|e| rewritten_of(e).or_else(|| side_of(e)).map(unrewritten))
}

/// Siden `Venstreside` og `Høyreside` henter ut av en likning som står i kallet.
fn side_of(e: &Expr) -> Option<&Expr> {
    let Expr::Call { args, .. } = e else { return None };
    let [Expr::Equation { lhs, rhs }] = args.as_slice() else { return None };
    match () {
        () if engine::calls(e, commands::CasOp::LeftSide) => Some(lhs),
        () if engine::calls(e, commands::CasOp::RightSide) => Some(rhs),
        () => None,
    }
}

/// Navn uten parameter med verdien sin satt inn. Variablene i `bound` er definisjonens egne.
fn known(e: &Expr, bound: &[String], definitions: &Definitions) -> Option<Expr> {
    match e {
        Expr::Symbol(n) if !bound.contains(n) => match definitions.get(n)? {
            Definition { params: None, sequence: None, pieces, .. } if pieces.len() == 1 => {
                Some(pieces[0].value.clone())
            }
            _ => None,
        },
        _ => None,
    }
}

/// Raden med det `Løs`, `Bytt` og de andre som spør hvor et uttrykk har en verdi, skal regne på: en
/// omskriving som mister et krav, er byttet med uttrykket den skriver om. `Løs(Forenkle(x^2/x) = 0)`
/// har ingen løsning, akkurat som `Løs(x^2/x = 0)` (#280).
pub(super) fn with_domains(e: &Expr, cas: &SymbolicCas, definitions: &Definitions) -> Expr {
    use commands::CasOp;
    const ASKS: [CasOp; 10] = [
        CasOp::Solve,
        CasOp::ComplexSolve,
        CasOp::Roots,
        CasOp::Substitute,
        CasOp::Extremum,
        CasOp::LocalMaximum,
        CasOp::LocalMinimum,
        CasOp::Inflection,
        CasOp::StationaryInflection,
        CasOp::Tangent,
    ];
    let loses = |e: &Expr, from: &Expr| {
        let written =
            rewrite(&engine::inserted(from, definitions), &|e| known(e, &[], definitions));
        cas.evaluate(CasMode::Exact, e, definitions)
            .is_ok_and(|answer| !setika_cas::lost_conditions(&written, &answer, None).is_empty())
    };
    let inside = |e: &Expr| {
        rewrite(e, &|e| {
            let from = unrewritten(rewritten_of(e)?);
            Some(if loses(e, &from) { from } else { e.clone() })
        })
    };
    rewrite(e, &|e| match e {
        Expr::Call { name, args } if ASKS.iter().any(|op| engine::calls(e, *op)) => {
            Some(Expr::call(name.clone(), args.iter().map(inside).collect()))
        }
        _ => None,
    })
}

/// Kan `e` være udefinert der delene i det er det, for noen verdier av variablene? Kommandoene i
/// `e` telles ikke med.
fn has_demands(e: &Expr) -> bool {
    let here = match e {
        Expr::Binary { op: BinaryOp::Div, rhs, .. } => !matches!(**rhs, Expr::Number(_)),
        Expr::Binary { op: BinaryOp::Pow, rhs, .. } => {
            !matches!(&**rhs, Expr::Number(Number::Integer(n)) if !n.starts_with('-'))
        }
        Expr::Call { name, .. } if setika_cas::command_op(name).is_some() => return false,
        Expr::Call { .. } => true,
        _ => false,
    };
    here || e.children().into_iter().any(has_demands)
}

/// Raden som er regnet ut, og det den slås opp i.
pub(super) struct Question<'a> {
    /// Raden med kommandoen valget over den gir (`Numerisk`).
    pub(super) asked: &'a Expr,
    /// `asked` med funksjonene fra definisjonene satt inn.
    pub(super) inserted: &'a Expr,
    /// Raden med `$n` som plassholdere, og svarene de står for (#141).
    pub(super) referenced: Option<&'a (Expr, BTreeMap<String, Expr>)>,
    pub(super) c: &'a Construction,
    pub(super) cas: &'a SymbolicCas,
    pub(super) definitions: &'a Definitions,
}

/// Definisjonen raden skriver, ved siden av det motoren forenklet den til.
pub(super) struct WrittenForm<'a> {
    question: &'a Question<'a>,
    /// Definisjonen med kjente verdier satt inn: `(a x + 3)/3` med `a := 3` er `(3x + 3)/3`. Kravene
    /// sjekkes på den, så `(x - a)/(x - a)` med `a := 2` ikke er definert i 2, slik den vises (K1).
    /// Motorens form (radianer), som regnes videre med.
    pub(super) written: Expr,
    /// Det samme slik det vises: i grader i gradmodus (K2), og med fortegnet trukket sammen (#125).
    displayed: Expr,
    /// Forenklingen tok bort et krav, så definisjonen vises slik den er skrevet.
    lost: bool,
    /// `written` slik radene under regner med det når et krav gikk tapt, også i en omskriving inne i
    /// uttrykket (`Forenkle(x/x) + x`, #280).
    demanding: Option<Expr>,
    /// Bitene som står uten forenkling når én skrevet bit ble regnet ut som flere.
    divided: Option<Vec<Option<Piece>>>,
    /// De samme bitene for radene under, som `demanding`.
    divided_demanding: Option<Vec<Option<Piece>>>,
    /// Bitene som har fått definisjonsmengden av funksjonene i dem.
    inherited: Vec<bool>,
    /// En av dem vises avrundet.
    rounded_domain: bool,
}

/// `e` med `put` på verdien og vilkåret i hver bit, når det er en definisjon.
fn each_piece(e: &Expr, put: &dyn Fn(&Expr) -> Expr) -> Expr {
    let one = |w: &Piece| Piece { value: put(&w.value), condition: w.condition.as_ref().map(put) };
    with_pieces(e.clone(), |pieces| pieces.iter().map(one).collect())
}

/// Definisjonen `e` med andre biter; alt annet står.
fn with_pieces(e: Expr, change: impl FnOnce(Vec<Piece>) -> Vec<Piece>) -> Expr {
    match e {
        Expr::Assign { name, params, pieces } => {
            Expr::Assign { name, params, pieces: change(pieces) }
        }
        other => other,
    }
}

/// Bitene i `own` der de finnes, ellers de utregnede.
fn with_own(computed: Vec<Piece>, own: impl Iterator<Item = Option<Piece>>) -> Vec<Piece> {
    computed.into_iter().zip(own).map(|(c, o)| o.unwrap_or(c)).collect()
}

impl<'a> WrittenForm<'a> {
    /// `exact`: svaret bak `result` når tallene i det er skrevet som desimaltall.
    pub(super) fn new(question: &'a Question<'a>, result: &Expr, exact: Option<&Expr>) -> Self {
        let Question { asked, inserted, definitions, c, .. } = *question;
        let bound: &[String] = match inserted {
            Expr::Assign { params: Some(p), .. } => p,
            _ => &[],
        };
        let known = |e: &Expr| known(e, bound, definitions);
        let written = each_piece(inserted, &|e| rewrite(e, &known));
        let shown_from = match question.referenced {
            Some((written, values)) => {
                let from_rows = |e: &Expr| match e {
                    Expr::Symbol(n) => values.get(n).cloned(),
                    _ => None,
                };
                let folded = each_piece(written, &|e| with_signs(e, &from_rows));
                engine::inserted(&folded, definitions)
            }
            None => inserted.clone(),
        };
        let shown_from = match c.degrees() {
            true => angles::written_degree_form(&shown_from),
            false => shown_from,
        };
        let displayed = without_marks(&each_piece(&shown_from, &|e| with_signs(e, &known)));
        // Definisjonsmengden definisjonen har fått av funksjonene i den, hører med også når
        // uttrykket står som skrevet: `g(x) := f(x)^2` med `f(x) := sqrt(x), x > 1`. En grense som
        // bare er avrundet (`2.5x, x > 1/3`), er elevens egen og står.
        let same = |own: &Option<Expr>, computed: &Option<Expr>| match (own, computed) {
            (Some(own), Some(computed)) => setika_cas::same_value(own, computed),
            (own, computed) => own.is_none() && computed.is_none(),
        };
        let exact = exact.unwrap_or(result);
        let differs = |a: &Expr, b: &Expr| match (a, b) {
            (Expr::Assign { pieces: a, .. }, Expr::Assign { pieces: b, .. })
                if a.len() == b.len() =>
            {
                a.iter().zip(b).map(|(a, b)| !same(&a.condition, &b.condition)).collect()
            }
            _ => Vec::new(),
        };
        let inherited: Vec<bool> = differs(asked, exact);
        let rounded_domain = inherited.iter().zip(differs(exact, result)).any(|(i, r)| *i && r);
        let lost = question.loses_domain(&written, result);
        let plain = question.unrewritten(&written);
        let demanding = question.loses_domain(&plain, result).then_some(plain);
        let divided = question.divided(asked, &written, result);
        let divided_demanding = question.divided(&unrewritten(asked), &written, result);
        WrittenForm {
            question,
            written,
            displayed,
            lost,
            demanding,
            divided,
            divided_demanding,
            inherited,
            rounded_domain,
        }
    }

    /// Svaret `read` slik det vises, og om det er definisjonen slik den er skrevet, uten avrunding.
    /// `as_typed`: eleven har skrevet den som et rent uttrykk ([`plain_definition`]).
    pub(super) fn shown(&self, mut read: Expr, as_typed: bool) -> (Expr, bool) {
        if let Some(own) = &self.divided {
            let readable = |e: &Expr| match self.question.c.degrees() {
                true => angles::degree_form(e),
                false => e.clone(),
            };
            let own = own
                .iter()
                .map(|o| o.as_ref().map(|p| Piece::new(readable(&p.value), p.condition.clone())));
            read = with_pieces(read, |pieces| with_own(pieces, own));
        }
        let mut stands = as_typed;
        if let (Expr::Assign { pieces: written, .. }, Expr::Assign { params, pieces, .. }) =
            (&self.written, &read)
            && let Expr::Assign { pieces: displayed, .. } = &self.displayed
            && written.len() == pieces.len()
            && displayed.len() == pieces.len()
        {
            // D345 H1: tok forenklingen bort et krav (en forkorting), vises definisjonen slik den
            // er skrevet: `f(x) := (x + 1)/(x^2 - 1)` svarer `f(x) = (x + 1)/(x^2 - 1)`, ikke
            // `1/(x - 1)`. Det samme når en brøk ble forkortet uten at et krav forsvant:
            // `(2x + 4)/2` og `(x^2 + 1)/(x^2 + 1)` står (R4). Kjente verdier er satt inn i begge.
            // Ellers vises den forenklet som før (agentens forslag). Et navn uten parameter
            // (`u := x/x + x`) står som skrevet bare når et krav forsvant (#277).
            let cancelled = || {
                params.is_some()
                    && written.iter().zip(pieces).any(|(w, r)| self.question.cancelled(w, r))
            };
            // #71 (D345): en funksjonsdefinisjon eleven har skrevet som et rent uttrykk, vises slik
            // den er skrevet, med tallene eleven skrev og uten at leddene slås sammen.
            if as_typed || self.lost || cancelled() {
                read = with_pieces(read, |pieces| self.as_written(displayed, &pieces));
                stands |= !result::digits_lost(&read);
            }
        }
        (read, stands && !self.rounded_domain)
    }

    /// Det radene under regner videre med. E85 (1): når forenklingen tok bort et krav, er det
    /// uttrykket slik det er skrevet (`g(x) := sqrt(x)^2`, så `g(-1)` er ikke -1). Merknaden om
    /// kravet er fjernet (D345 B1). Det samme når en derivert i definisjonen mistet et krav:
    /// `g(x) := f'(x)` med `f(x) := ln(x)` vises som `1/x`, men `g(-1)` er ikke definert.
    pub(super) fn passed(&self, passed: Expr) -> Expr {
        let passed = match &self.divided_demanding {
            Some(own) => with_pieces(passed, |pieces| with_own(pieces, own.iter().cloned())),
            None => passed,
        };
        let plain = each_piece(&self.written, &unrewritten);
        let (Expr::Assign { pieces: written, .. }, Expr::Assign { params, pieces, .. }) =
            (&plain, &passed)
        else {
            return passed;
        };
        if written.len() != pieces.len() {
            return passed;
        }
        let definitions = self.question.definitions;
        let derived =
            engine::derivative_loses_domain(params.as_deref(), written, pieces, definitions);
        // Den deriverte står i definisjonen, så kravet følger med; ellers er den regnet ut.
        let own = match derived {
            true => Some(plain),
            false => self.demanding.clone(),
        };
        match own {
            Some(Expr::Assign { pieces: own, .. }) => {
                with_pieces(passed, |pieces| self.as_written(&own, &pieces))
            }
            _ => passed,
        }
    }

    /// Det `$n` står for når svaret på en rad uten navn har mistet et krav (#278): uttrykket slik det
    /// er skrevet, så `Løs($1 = 1)` under `x/x + x` ikke gir `x = 0`. Et punkt og en vektor står med
    /// koordinatene figuren har.
    pub(super) fn fetched(&self, answer: &Expr) -> Option<Expr> {
        let unnamed =
            ![&self.written, answer].into_iter().any(|e| matches!(e, Expr::Assign { .. }));
        if !unnamed || answer.coordinates().is_some() {
            return None;
        }
        // Den deriverte står i raden, så kravet følger med, som i [`Self::passed`] (#281).
        let written = unrewritten(&self.written);
        let pieces = [&written, answer].map(|e| [Piece::plain(e.clone())]);
        let definitions = self.question.definitions;
        match engine::derivative_loses_domain(None, &pieces[0], &pieces[1], definitions) {
            true => Some(written),
            false => self.demanding.clone(),
        }
    }

    fn as_written(&self, written: &[Piece], computed: &[Piece]) -> Vec<Piece> {
        let own = written.iter().zip(computed).enumerate();
        own.map(|(i, (w, r))| match self.inherited.get(i) {
            Some(true) => Piece::new(w.value.clone(), r.condition.clone()),
            _ => w.clone(),
        })
        .collect()
    }
}

impl Question<'_> {
    /// Raden uten omskrivingene ([`unrewritten`]), og med de andre kommandoene i uttrykket regnet ut
    /// når resten stiller krav: `Deriver(x^3) + x/x` er `3x^2 + x/x`. En rad som selv er en
    /// kommando (`Løs`, `Deriver`), har egne regler og står.
    fn unrewritten(&self, written: &Expr) -> Expr {
        let command = |e: &Expr| matches!(e, Expr::Call { name, .. } if setika_cas::command_op(name).is_some());
        let put = |e: &Expr| {
            let e = unrewritten(e);
            if command(&e) || !has_demands(&e) {
                return e;
            }
            rewrite(&e, &|e| {
                let answer = command(e)
                    .then(|| self.cas.evaluate(CasMode::Exact, e, self.definitions).ok())??;
                plain_expr(&answer, false, &[], &Definitions::new()).then_some(answer)
            })
        };
        match written {
            Expr::Assign { .. } => each_piece(written, &put),
            // En rad uten navn har ikke fått verdiene satt inn ennå (`Forenkle(u) + 1`).
            other => put(&rewrite(other, &|e| known(e, &[], self.definitions))),
        }
    }

    /// Viser `result` ikke alle kravene i `written`? Et navn med en verdi uten definisjon her (en
    /// glider i figuren) er ingen ukjent, så et krav om det teller ikke.
    fn loses_domain(&self, written: &Expr, result: &Expr) -> bool {
        let unknown = |l: &Expr| {
            l.free_symbols()
                .iter()
                .all(|n| !self.definitions.contains_key(n) && self.c.find(n).is_none())
        };
        lost_domain(written, result).iter().any(unknown) || loses_count(written, result)
    }

    /// `f(x) := Hvis(x < 5, x/x, 7)` og `g(x) := f(x)` med en delt `f` er skrevet som én bit, men
    /// regnes ut som flere. En bit som mistet et krav, står uten forenkling.
    fn divided(&self, asked: &Expr, written: &Expr, result: &Expr) -> Option<Vec<Option<Piece>>> {
        let (
            Expr::Assign { pieces: written, .. },
            Expr::Assign { name, params: params @ Some(_), pieces },
        ) = (written, result)
        else {
            return None;
        };
        if written.len() == pieces.len() {
            return None;
        }
        let own = engine::divided(asked, self.definitions).filter(|own| {
            own.len() == pieces.len()
                && own.iter().zip(pieces).all(|(o, r)| o.condition == r.condition)
        })?;
        let one = |p: &Piece| Expr::Assign {
            name: name.clone(),
            params: params.clone(),
            pieces: vec![p.clone()],
        };
        let kept: Vec<_> = own
            .into_iter()
            .zip(pieces)
            .map(|(o, r)| self.loses_domain(&one(&o), &one(r)).then_some(o))
            .collect();
        kept.iter().any(Option::is_some).then_some(kept)
    }

    /// Er brøken `w` forkortet i svaret `r`?
    fn cancelled(&self, w: &Piece, r: &Piece) -> bool {
        let Expr::Binary { op: BinaryOp::Div, rhs: below, .. } = &w.value else {
            return false;
        };
        let r = match &r.value {
            Expr::Unary { op: UnaryOp::Neg, expr } => expr,
            other => other,
        };
        let Expr::Binary { op: BinaryOp::Div, rhs: kept, .. } = r else { return true };
        let gap = Expr::binary(BinaryOp::Sub, (**below).clone(), (**kept).clone());
        self.cas
            .evaluate(CasMode::Exact, &gap, self.definitions)
            .ok()
            .is_none_or(|d| setika_expr::to_text(&d) != "0")
    }
}
