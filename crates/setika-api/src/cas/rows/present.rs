//! Raden slik den vises: det som samles om den mens den regnes ([`Work`]), linjene i den formen
//! eleven har valgt ([`Shown`]), og [`CasRowDto`] grensesnittet får.

use super::carried::Carried;
use super::compute::Walk;
use super::figure_answer::{conic_answer, named_conic};
use super::locals::{Holds, Locals, is_number_value};
use super::parse::edit_latex;
use super::reading::Statement;
use super::references::{only_sums, placeholder, placeholders};
use super::reuse::words;
use super::row::Row;
use super::run::Outcome;
use super::surface::offer_of;
use super::sync::is_plain_expression;
use crate::cas::engine::Definition;
use crate::cas::point_answer::PointAnswer;
use crate::format;
use crate::result;
use crate::{CasMode, CasRowDto, CasStatus};
use crate::{InterpretationDto, ResultLine, ValueDto};
use setika_doc::AnswerForm;
use setika_expr::Expr;
use setika_expr::msg;
use setika_geo::{Construction, Dimension, ObjectKind};
use std::collections::BTreeSet;
use std::sync::Arc;

/// Det som samles om én rad mens den regnes ([`Walk::calculate`]).
pub(super) struct Work {
    /// Det raden leser: navnene i teksten, i uttrykket, de motoren slo opp, og objektene svaret
    /// bygger på.
    pub(super) reads: BTreeSet<String>,
    /// Med navnene raden ser; også en rad som gir feil, kan redigeres som matte.
    pub(super) edit_latex: Option<String>,
    pub(super) latex: String,
    /// Formelen vises over svaret (et likningssett og en sjekk).
    pub(super) set: bool,
    pub(super) circle: Option<Expr>,
    /// Definisjonen radene under ser etter raden.
    pub(super) after: Option<Definition>,
    /// Definisjonen med glidertallene.
    pub(super) valued_after: Option<(Definition, BTreeSet<String>)>,
    /// Funksjonsdefinisjonen feilet med glidertallene, men gir dem videre (#181).
    pub(super) valued_failed: bool,
    /// #190: den symbolske definisjonen til en funksjon som feilet med glidertallene. Den står for
    /// radene under som bytter glideren (`Bytt(u(3); a = 2)`); de andre gir feilen.
    pub(super) symbolic_kept: Option<Outcome>,
    /// Det svaret bærer (#154).
    pub(super) row_carried: Carried,
    /// Raden er en funksjonsdefinisjon med glidernavn og frie navn slått sammen i det symbolske
    /// svaret (`g(x) := f(x) + a`): navnene bæres videre selv om svaret har mistet dem.
    pub(super) merged: bool,
    /// Raden gir videre det den viser med glidertallene: da bærer svaret ingen glider.
    pub(super) shown_values: bool,
    /// Visningen med glidertallene står (uten feil) i en funksjonsdefinisjon, et tall eller et punkt.
    pub(super) values_shown: bool,
    /// Navnet raden definerer.
    pub(super) defined: Option<String>,
    pub(super) equation: bool,
    pub(super) general_solution: bool,
    pub(super) interpretation: Option<InterpretationDto>,
    pub(super) missing_number: Option<setika_expr::Message>,
    pub(super) is_figure: bool,
    /// En definisjon motoren lot stå som skrevet (en rekursiv følge, en `Hvis`): `→`, og knappen
    /// står på ✓ uten å kunne byttes (F3, E155).
    pub(super) kept_definition: bool,
    /// Løsningene i svaret som punkter (D383).
    pub(super) points: Option<PointAnswer>,
    /// Navnene i figuren svaret bygger på.
    pub(super) figure: BTreeSet<String>,
    pub(super) sliders: Vec<u64>,
    /// Navnet er definert i en rad over (R-a), og raden det står i.
    pub(super) redefined: Option<(String, usize)>,
    pub(super) statement: Option<Statement>,
    pub(super) can_check: bool,
    /// Navnet raden definerer for radene under ([`Trace::passed`]).
    pub(super) passed: Option<(String, bool, bool, Holds)>,
    /// Punktet eller vektoren `$n` til raden er ([`super::locals::shape`]).
    pub(super) shape: Option<Holds>,
    /// #48: raden ville definert et navn uten merket `Row::refused` ([`Trace::candidate`]).
    pub(super) candidate: bool,
    /// Raden slik den er skrevet, når den har en rekke med bokstav i grensen (E33).
    pub(super) counted_form: Option<Expr>,
    pub(super) question: Option<Expr>,
    /// Se [`Trace::solved`].
    pub(super) solved: Option<Expr>,
    /// Se [`Trace::solutions`].
    pub(super) solutions: bool,
    /// Likningen raden er skrevet som, når den er en linje (D402).
    pub(super) row_equation: Option<Expr>,
    /// Radene `$n` i spørsmålet som er kjeglesnitt raden bare måler ([`Walk::decimal_conic`]).
    pub(super) only_measured: Vec<usize>,
    pub(super) angle: bool,
    /// Raden slik den er skrevet, til kjeglesnittets svar (T36).
    pub(super) row_expr: Option<Expr>,
    pub(super) movable: bool,
    pub(super) derivative: bool,
    /// Raden har ingen graf å slå på; grensesnittet viser ikke øyet (S2).
    pub(super) cannot_draw: bool,
}

impl Work {
    pub(super) fn new(row: usize, saved: &Row, c: &Construction, locals: &Locals) -> Work {
        Work {
            reads: words(&saved.input),
            edit_latex: edit_latex(&super::references::written(&saved.input), &locals.context),
            derivative: saved.mode == CasMode::Derivative,
            // Et uttrykk uten navn (D344 K1: `(x+2)^2`) har ingen graf å slå på.
            cannot_draw: saved.object(c).is_none() && is_plain_expression(saved, row, c, locals),
            latex: String::new(),
            set: false,
            circle: None,
            after: None,
            valued_after: None,
            valued_failed: false,
            symbolic_kept: None,
            row_carried: Carried::default(),
            merged: false,
            shown_values: false,
            values_shown: false,
            defined: None,
            equation: false,
            general_solution: false,
            interpretation: None,
            missing_number: None,
            is_figure: false,
            kept_definition: false,
            points: None,
            figure: BTreeSet::new(),
            sliders: Vec::new(),
            redefined: None,
            statement: None,
            can_check: false,
            passed: None,
            shape: None,
            candidate: false,
            counted_form: None,
            question: None,
            solved: None,
            solutions: false,
            row_equation: None,
            only_measured: Vec::new(),
            angle: false,
            row_expr: None,
            movable: false,
        }
    }

    /// Gjetningen fra teksten rettes med svaret: et tall fra `$n` eller en kommando
    /// (`s := Sum(…)`) er et produkt i `s(2)`. Et punkt skrevet med koordinatene er lest riktig,
    /// også når raden er skjult og figuren ikke har det: `x(A)` er koordinaten. Ble den rettet?
    pub(super) fn correct_guess(&mut self) -> bool {
        if let Some((_, _, _, holds @ Holds::Expression)) = &mut self.passed
            && let Some(definition) = &self.after
            && definition.params.is_none()
            && let [piece] = definition.pieces.as_slice()
            && piece.condition.is_none()
            && is_number_value(&piece.value)
        {
            *holds = Holds::Value;
            return true;
        }
        false
    }
}

/// Svaret i den formen raden viser det, og det `$n` til raden gir.
pub(super) struct Shown {
    /// Det `$n` til raden gir.
    pub(super) result: Option<Expr>,
    /// Summen slik den står, eller uttrykket før det mistet et krav ([`Trace::counted`]).
    pub(super) counted: Option<Expr>,
    /// Radene den viser til med `$n`.
    pub(super) refs: Vec<usize>,
    pub(super) lines: Vec<ResultLine>,
    pub(super) output: Option<ValueDto>,
    alternate: bool,
    long: bool,
    pub(super) long_exact: bool,
    decimal_by_default: bool,
    /// Raden er satt til desimaltall ([`Trace::set_to_decimal`]).
    pub(super) set_to_decimal: bool,
    /// Raden viser desimaltall, også en figurrad med en eksakt form bak (#94).
    as_decimal: bool,
    /// Raden har ingen graf å vise; grensesnittet viser ikke øyet.
    no_graph: bool,
}

impl Walk<'_> {
    /// Navnet på figuren raden viser når den bare er `$n`: figuren til rad n, eller den rad n selv
    /// viser med navnet eller et nytt `$n`.
    fn figure_shown(&self, input: &str) -> Option<String> {
        let (marked, _) = placeholders(input);
        let above = self.traces.get(placeholder(marked.trim())?.checked_sub(1)?)?;
        let row = &above.saved;
        match row.object(self.c).or_else(|| self.c.get(self.c.find(row.input.trim())?)) {
            Some(figure) => Some(figure.name.clone()),
            None => self.figure_shown(&row.input),
        }
    }

    /// Svaret `outcome` i formen raden viser det. Motoren har regnet eksakt; svarformen avgjør bare
    /// hvilke linjer som vises.
    pub(super) fn shown(&self, saved: &Row, work: &mut Work, outcome: &mut Outcome) -> Shown {
        let (c, cas, form) = (self.c, self.cas, self.form);
        // Et objekt raden har, også skjult, står med øyet; en skjult funksjon kan vises som en
        // vannrett graf.
        let has_object =
            saved.object(c).is_some_and(|o| o.style.visible || o.kind != ObjectKind::Function);
        // En konstant derivert kan vises som en vannrett graf i planet.
        let number_only = !(work.derivative && c.dimension() == Dimension::Plane)
            && outcome.error.is_none()
            && outcome.boolean.is_none()
            && work.defined.is_none()
            && !has_object
            && !work.is_figure
            && outcome.result.as_ref().is_some_and(|r| {
                !result::is_statement(r)
                    && r.free_symbols().is_empty()
                    && setika_expr::eval_f64(r, &setika_expr::EmptyEnv).is_ok()
            });
        let no_graph = number_only || (outcome.error.is_none() && work.cannot_draw);
        // `c` etter `c := Sirkel(…)` eller `c: (x - 1)^2 + (y - 2)^2 = 9` viser den samme likningen,
        // og `$n` gjør det også (T5).
        let figure = self.figure_shown(&saved.input).or_else(|| match &work.row_expr {
            Some(Expr::Symbol(name)) => Some(name.clone()),
            _ => None,
        });
        let named = match figure {
            Some(name)
                if saved.mode == CasMode::Exact
                    && !work.is_figure
                    && outcome.error.is_none()
                    && matches!(outcome.result, Some(Expr::Equation { .. })) =>
            {
                let decimal = (form == AnswerForm::Decimal) != saved.flipped;
                named_conic(&name, c, cas, &self.sequential, decimal)
            }
            _ => None,
        };
        let named = named.map(|(equation, sign, expr)| {
            work.circle = expr;
            // Motoren har skrevet likningen om, og avrundingen der gjelder ikke den som vises.
            outcome.approximate = sign == crate::ResultSign::Approx;
            (equation, sign)
        });
        // Navnet beholder konstruksjonen, mens $n og #n får likningen.
        let result = work.circle.take().or(outcome.result.take());
        // `$1` etter `Sum(2k; k, 1, n)` gir summen slik den står, så `Løs($1 = 110)` kan lese
        // at `n` er et antall ledd (E33). Bare i vanlig utregning, der svaret er summens verdi;
        // et verktøy som `Deriver` har endret verdien. `#n` kopierer fortsatt svaret (`result`).
        let counted = match &work.counted_form {
            Some(written)
                if saved.mode == CasMode::Exact
                    && work.passed.is_none()
                    && outcome.error.is_none()
                    && result.is_some()
                    && only_sums(written) =>
            {
                Some(written.clone())
            }
            _ => outcome
                .fetched
                .take()
                .filter(|(answer, _)| outcome.error.is_none() && result.as_ref() == Some(answer))
                .map(|(_, written)| written),
        };
        let conic = match outcome.error {
            None => named.or_else(|| {
                work.row_expr.as_ref().and_then(|e| conic_answer(saved, e, c, work.is_figure))
            }),
            Some(_) => None,
        };
        // Motoren har regnet eksakt; svarformen avgjør bare hvilke linjer som vises.
        let alternate = outcome.decimal.is_some() && conic.is_none();
        let (marked, refs) = placeholders(&saved.input);
        // `$n` alene viser svaret i samme form som rad n viser det, begge veier (T5). `$n` i et
        // uttrykk til en rad som er satt til desimaltall, viser også desimaltall. Bare visningen;
        // `result` er fortsatt det eksakte svaret.
        let above = |n: usize| n.checked_sub(1).and_then(|i| self.traces.get(i)).map(Arc::as_ref);
        let source = placeholder(marked.trim()).and_then(above);
        let decimal_by_default = match source {
            Some(source) => source.set_to_decimal,
            None => {
                form == AnswerForm::Decimal
                    || refs.iter().filter_map(|&n| above(n)).any(|t| t.set_to_decimal)
            }
        };
        // Et langt svar står som desimaltall til eleven ber om det eksakte (D81). Lengden telles i
        // hver rad for seg, så en rad som bygger på et langt svar, ikke bytter form av det.
        let long = alternate && outcome.long;
        let long_exact = saved.long_exact || source.is_some_and(|t| t.long_exact);
        let set_to_decimal = alternate && decimal_by_default != saved.flipped;
        let showing_decimal = set_to_decimal || long && !long_exact;
        // En figurrad med eksakt form som viser desimaltall, viser dem som valgt (#94). Bare for
        // begrunnelsen på knappen; `$n` følger formen som før.
        let shown_as_decimal = showing_decimal || (work.is_figure && outcome.exact_behind);
        let mut lines = std::mem::take(&mut outcome.lines);
        let mut output = outcome.output.take();
        if let Some(decimal) = outcome.decimal.take()
            && showing_decimal
        {
            // Opplesing, lagret svar og eksport følger formen raden står i. `$n` og definisjoner
            // bruker fortsatt det eksakte uttrykket (`result`).
            output = decimal.first().map(|l| l.value.clone()).or(output);
            lines = decimal;
        }
        if let Some((mut equation, sign)) = conic {
            // En likningsrad med navn (`c: (x - 2)^2 + (y + 1)^2 = 9`) beholder navnet foran.
            if let Some(shown) = &output
                && let Some(object) = saved.object(c)
                && shown.text.starts_with(&format!("{}: ", object.name))
                && let Some(at) = shown.latex.find(r"\colon\ ")
            {
                equation = ValueDto {
                    text: format!("{}: {}", object.name, equation.text),
                    latex: format!("{}{}", &shown.latex[..at + r"\colon\ ".len()], equation.latex),
                };
            }
            // Bare det som vises; `$n` bruker fortsatt det motoren regnet (`result`).
            lines = vec![result::line(sign, equation.clone())];
            output = Some(equation);
        }
        // Punktene i en rad uten eget svar i to former (`Skjæring(f, g)`) bytter form i
        // navngivingen, og `$n` følger dem (T5).
        let points_as_decimals = !alternate
            && saved.mode != CasMode::Keep
            && saved.object(c).is_some_and(|o| o.value.as_point().is_some())
            && (form == AnswerForm::Decimal) != saved.flipped;
        Shown {
            result,
            counted,
            refs,
            lines,
            output,
            alternate,
            long,
            long_exact,
            decimal_by_default,
            set_to_decimal: saved.mode == CasMode::Numeric || set_to_decimal || points_as_decimals,
            as_decimal: shown_as_decimal,
            no_graph,
        }
    }

    /// Raden til grensesnittet. Det raden får av figuren og radene rundt (`from_figure`,
    /// `new_points`, `undefined_names`, `owns`), settes av [`Walk::work_out`].
    pub(super) fn row_dto(
        &self,
        row: usize,
        saved: &Row,
        work: &mut Work,
        shown: &mut Shown,
        outcome: Outcome,
        approximate: bool,
    ) -> CasRowDto {
        let c = self.c;
        // Raden er vist når objektet er synlig. Et objekt andre bygger på, står skjult og hører
        // til raden når eleven skjuler den (#126), som en funksjon.
        let visible = saved.object(c).is_some_and(|o| o.style.visible);
        let offer = offer_of(outcome.error.as_ref(), work.movable);
        let defined_in =
            work.redefined.as_ref().map(|(_, at)| *at).or(work.statement.as_ref().map(|s| s.row));
        let (decimal_suggestion, pair_decimal) = outcome
            .error
            .as_ref()
            .is_none_or(|error| {
                matches!(
                    error.code.as_str(),
                    "cas.pointProduct"
                        | "cas.pointSum"
                        | "cas.notPoint"
                        | "cas.notVector"
                        | "geo.scalarPlusVector"
                        | "cas.pointOperation"
                        | "cas.pointDifference"
                        | "cas.pointDifferenceGeneral"
                        | "cas.pointMidpoint"
                        | "cas.solveInterval"
                        // `Normal(0,1,1,96)`: et tall der `kumulativ` står, kan være desimalkomma.
                        | "dist.flagNumber"
                        | "dist.flagInterval"
                        | "dist.flagTruth"
                )
            })
            .then(|| setika_expr::decimal_suggestion(&saved.input))
            .flatten()
            .unzip();
        let mut dto = CasRowDto {
            row,
            input: super::references::written(&saved.input),
            mode: saved.mode,
            input_display: work.set.then(|| work.latex.clone()),
            input_latex: work.edit_latex.take(),
            input_view_latex: std::mem::take(&mut work.latex),
            output: shown.output.take(),
            result: std::mem::take(&mut shown.lines),
            alternate: shown.alternate,
            showing_decimal: shown.as_decimal,
            long: shown.long,
            decimal_by_default: shown.decimal_by_default,
            form: None,
            boolean: outcome.boolean,
            status: outcome.status,
            shown: visible,
            no_graph: shown.no_graph,
            general_solution: work.general_solution,
            defines: work.defined.take(),
            equation: work.equation,
            interpretation: work.interpretation.take(),
            decimal_suggestion,
            pair_decimal: pair_decimal.flatten(),
            scientific_note: format::scientific_note(&saved.input),
            correction: outcome
                .error
                .as_ref()
                .and_then(|e| super::parse::correction(&saved.input, e)),
            error: outcome.error,
            note: outcome.note.map(Into::into),
            from_figure: None,
            new_points: None,
            figure: work.is_figure,
            object: saved.object(c).map(|o| o.id.0),
            owns: Vec::new(),
            sliders: std::mem::take(&mut work.sliders),
            row_sliders: Vec::new(),
            undefined_names: Vec::new(),
            defined_in,
            can_check: work.can_check,
            offer,
            subtask: None,
        };
        dto.form = match work.kept_definition && dto.error.is_none() {
            true => Some(super::form::kept_by_engine()),
            false => super::form::of_row(&dto, approximate),
        };
        dto
    }
}

/// Raden for deloppgavemerket `letter` på rad `row`; `first` er raden bokstaven først står i
/// loggen. Står den alt over, får raden en melding (P3), men den er ingen feilrad.
pub(super) fn marker_row(row: usize, saved: &Row, letter: char, first: usize) -> CasRowDto {
    let letter = letter.to_string();
    let again =
        (first != row).then(|| msg!("cas.subtaskAgain", letter = letter.clone(), row = first));
    CasRowDto {
        row,
        input: super::references::written(&saved.input),
        mode: saved.mode,
        input_latex: None,
        input_view_latex: String::new(),
        input_display: None,
        output: None,
        result: Vec::new(),
        alternate: false,
        showing_decimal: false,
        long: false,
        decimal_by_default: false,
        form: None,
        status: CasStatus::Ok,
        error: None,
        boolean: None,
        shown: false,
        no_graph: false,
        general_solution: false,
        defines: None,
        equation: false,
        interpretation: None,
        decimal_suggestion: None,
        pair_decimal: None,
        correction: None,
        scientific_note: None,
        note: again.map(Into::into),
        from_figure: None,
        new_points: None,
        figure: false,
        object: None,
        owns: Vec::new(),
        sliders: Vec::new(),
        row_sliders: Vec::new(),
        undefined_names: Vec::new(),
        defined_in: None,
        can_check: false,
        offer: None,
        subtask: Some(letter),
    }
}
