//! En definisjon eller en likning slik den er skrevet: når den vises og gis videre uten forenkling,
//! med kjente verdier og fortegn satt inn ([`WrittenForm`]). Eier hva som teller som et rent uttrykk, og hvilke krav
//! forenklingen tok bort, men ikke hvor tallene kommer fra (`origin`).

use super::conditions::bound_in;
use super::exact_input::as_read;
use super::figure_refs::map_places;
use super::origin::without_marks;
use super::references::rewrite;
use crate::cas::engine::{self, Definition, Definitions, SymbolicCas};
use crate::{CasMode, result};
use setika_expr::commands;
use setika_expr::{BinaryOp, Expr, Number, Piece, UnaryOp};
use setika_geo::Construction;
use setika_geo::angles;
use std::cell::Cell;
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

/// Er `e` et kall av en kommando som bare skriver om uttrykket?
fn rewrites(e: &Expr) -> bool {
    matches!(e, Expr::Call { name, .. } if setika_cas::rewrites(name))
}

/// Er `e` et kall av en kommando som regner noe nytt ut av argumentene (`Deriver`, `Integral`)?
fn computes(e: &Expr) -> bool {
    matches!(e, Expr::Call { name, .. } if setika_cas::command_op(name).is_some()) && !rewrites(e)
}

/// Står det en slik kommando i `e`?
fn has_computation(e: &Expr) -> bool {
    computes(e) || e.children().into_iter().any(has_computation)
}

/// Kravene `question` stiller slik raden er skrevet, som svaret `result` ikke viser (E85 (1)).
/// Bare for vanlig utregning og kommandoene som skriver om ([`setika_cas::rewrites`]); `Løs`, `Deriver` og de
/// andre har egne regler for definisjonsmengden. Står de ved siden av noe annet, er de regnet ut i
/// `question` ([`Question::computed`]). En definisjon sammenlignes bit for bit, med
/// definisjonsmengden som er oppgitt. En likning eller ulikhet, med eller uten navn
/// (`u := x^2/x = 0`), løses i radene under og teller med.
fn lost_domain(question: &Expr, result: &Expr) -> Vec<Expr> {
    let answer = |e: &Expr, statement: bool| {
        (statement || !matches!(e, Expr::Equation { .. } | Expr::Relation { .. }))
            && !matches!(e, Expr::Text(_))
            && !setika_cas::has_conditions(e)
    };
    match (question, result) {
        (Expr::Assign { params, pieces: written, .. }, Expr::Assign { pieces, .. })
            if written.len() == pieces.len() =>
        {
            let mut lost: Vec<Expr> = Vec::new();
            for (w, a) in written.iter().zip(pieces) {
                if !has_computation(&w.value) && answer(&a.value, params.is_none()) {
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
        (q, r) if !has_computation(q) && answer(r, true) => setika_cas::lost_conditions(q, r, None),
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
    /// `written` med kommandoene ved siden av noe annet regnet ut, når et krav forsvant:
    /// `x^2/x + Deriver(x^2)` er `x^2/x + 2x` (#285).
    computed: Option<Expr>,
    /// Det samme slik det vises: i grader i gradmodus (K2), og med fortegnet trukket sammen (#125).
    displayed: Expr,
    /// Forenklingen tok bort et krav.
    lost: bool,
    /// Bitene som står uten forenkling når én skrevet bit ble regnet ut som flere.
    divided: Option<Vec<Option<Piece>>>,
    /// Bitene som har fått definisjonsmengden av funksjonene i dem.
    inherited: Vec<bool>,
    /// En av dem vises avrundet.
    rounded_domain: bool,
}

/// Er `e` en likning, en ulikhet eller flere av dem (`{x^2/x = y, y = 0}`, `x^2/x = 4 og x > 0`)?
fn states(e: &Expr) -> bool {
    match e {
        Expr::List(items) => !items.is_empty() && items.iter().all(states),
        other => engine::is_statement(other),
    }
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

/// Verdien `e` har fra radene over når det er et navn (`value_of`), utenom `own`: parametrene i
/// definisjonen og navnene en kommando binder selv. En slik kommando (`Sum(x^k; k, 1, 3)` med
/// `k := 2` over) kommer tilbake med verdiene satt inn der navnet ikke er dens eget.
fn known_in(e: &Expr, value_of: &dyn Fn(&str) -> Option<Expr>, own: &[String]) -> Option<Expr> {
    match e {
        Expr::Symbol(n) if !own.contains(n) => value_of(n),
        Expr::Call { name, args } => {
            let bound = bound_in(name, args);
            let put = |place: usize, arg: &Expr| {
                let here = bound.iter().filter(|(last, _)| place <= *last).map(|(_, n)| n);
                let own: Vec<String> = own.iter().chain(here).cloned().collect();
                rewrite(arg, &|e| known_in(e, value_of, &own))
            };
            (!bound.is_empty()).then(|| Expr::call(name.clone(), map_places(args, &put)))
        }
        _ => None,
    }
}

impl<'a> WrittenForm<'a> {
    /// `exact`: svaret bak `result` når tallene i det er skrevet som desimaltall.
    pub(super) fn new(question: &'a Question<'a>, result: &Expr, exact: Option<&Expr>) -> Self {
        let Question { asked, inserted, definitions, c, .. } = *question;
        let bound: &[String] = match inserted {
            Expr::Assign { params: Some(p), .. } => p,
            _ => &[],
        };
        let value_of = |n: &str| match definitions.get(n)? {
            Definition { params: None, sequence: None, pieces, .. } if pieces.len() == 1 => {
                Some(pieces[0].value.clone())
            }
            _ => None,
        };
        let known = |e: &Expr| known_in(e, &value_of, bound);
        // En likning er hele raden, også når raden er skrevet `$1`.
        let statement = states(inserted);
        let each = |e: &Expr, put: &dyn Fn(&Expr) -> Expr| match statement {
            true => put(e),
            false => each_piece(e, put),
        };
        let written = each(inserted, &|e| rewrite(e, &known));
        // Kommandoene regnes ut med navnene eleven skrev: i `Integral(t; t, 0, 1)` er `t` ikke
        // verdien fra raden over.
        let computed = question.computed(inserted).map(|own| each(&own, &|e| rewrite(e, &known)));
        let lost = question.loses_domain(computed.as_ref().unwrap_or(&written), result);
        let computed = computed.filter(|_| lost);
        let shown_from = match question.referenced {
            _ if let Some(computed) = &computed => computed.clone(),
            Some((written, values)) => {
                let from_rows = |e: &Expr| match e {
                    Expr::Symbol(n) => values.get(n).cloned(),
                    _ => None,
                };
                let folded = each(written, &|e| with_signs(e, &from_rows));
                engine::inserted(&folded, definitions)
            }
            None => inserted.clone(),
        };
        let shown_from = match c.degrees() {
            true => angles::written_degree_form(&shown_from),
            false => shown_from,
        };
        // Verdiene fra radene over er i motorens form, og skrives som resten.
        let read_value = |n: &str| value_of(n).map(|v| as_read(c, &v).into_owned());
        let known = |e: &Expr| known_in(e, &read_value, bound);
        let displayed = without_marks(&each(&shown_from, &|e| with_signs(e, &known)));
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
        let divided = question.divided(&written, result);
        WrittenForm {
            question,
            written,
            computed,
            displayed,
            lost,
            divided,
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
                .map(|o| o.as_ref().filter(|p| !has_computation(&p.value)))
                .map(|o| o.map(|p| Piece::new(readable(&p.value), p.condition.clone())));
            read = with_pieces(read, |pieces| with_own(pieces, own));
        }
        let mut stands = as_typed;
        // En likning uten navn står som skrevet når forkortingen tok bort et krav, som med navn:
        // `x^2/x = 0` er ikke `x = 0` (eierens valg 2027-01-01, D345).
        if self.lost && states(&self.written) {
            read = self.displayed.clone();
            stands |= !result::digits_lost(&read);
        }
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
        let computed = self.computed.as_ref().unwrap_or(&self.written);
        if self.lost && states(&self.written) {
            return computed.clone();
        }
        let passed = match &self.divided {
            Some(own) => with_pieces(passed, |pieces| with_own(pieces, own.iter().cloned())),
            None => passed,
        };
        let (Expr::Assign { pieces: written, .. }, Expr::Assign { params, pieces, .. }) =
            (&self.written, &passed)
        else {
            return passed;
        };
        let definitions = self.question.definitions;
        if written.len() != pieces.len() {
            return passed;
        }
        // Den deriverte står da som kommando: kravet hører til funksjonen den er derivert av.
        let own = match computed {
            _ if engine::command_loses_domain(params.as_deref(), written, pieces, definitions) => {
                written
            }
            Expr::Assign { pieces: own, .. } if self.lost => own,
            _ => return passed,
        };
        with_pieces(passed, |pieces| self.as_written(own, &pieces))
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
    /// `written` med kommandoene som regner noe nytt ut ([`computes`]), regnet ut og resten som
    /// skrevet, så kravene i resten kan leses. `None` når det ikke er noen, når hele verdien er en
    /// kommando (den har sin egen regel), og når raden ikke er en definisjon eller en likning.
    fn computed(&self, written: &Expr) -> Option<Expr> {
        let within =
            |e: &Expr, call: &dyn Fn(Expr) -> Expr, value: &dyn Fn(Expr) -> Option<Expr>| {
                let free = || !e.free_symbols().is_empty();
                if computes(e) || !has_computation(e) || !free() {
                    return None;
                }
                let failed = Cell::new(false);
                let computed = rewrite(e, &|e| {
                    let asked = computes(e).then(|| call(e.clone()))?;
                    let found = engine::expanded(&asked, self.definitions).and_then(value);
                    failed.set(failed.get() || found.is_none());
                    found
                });
                (!failed.get()).then_some(computed)
            };
        match written {
            Expr::Assign { name, params, pieces } => {
                let call = |e| Expr::assign(name.clone(), params.clone(), e);
                let value = |e: Expr| e.assigned_value().cloned();
                let computed: Vec<_> =
                    pieces.iter().map(|p| within(&p.value, &call, &value)).collect();
                let own = pieces.iter().zip(&computed).map(|(p, c)| {
                    Piece::new(c.as_ref().unwrap_or(&p.value).clone(), p.condition.clone())
                });
                computed.iter().any(Option::is_some).then(|| Expr::Assign {
                    name: name.clone(),
                    params: params.clone(),
                    pieces: own.collect(),
                })
            }
            e if states(e) => within(e, &|e| e, &Some),
            _ => None,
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
    fn divided(&self, written: &Expr, result: &Expr) -> Option<Vec<Option<Piece>>> {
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
        let own = engine::divided(self.asked, self.definitions).filter(|own| {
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
            .map(|(o, r)| {
                let by_command = || {
                    let own = std::slice::from_ref(&o);
                    engine::command_loses_domain(params.as_deref(), own, own, self.definitions)
                };
                (self.loses_domain(&one(&o), &one(r)) || by_command()).then_some(o)
            })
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
