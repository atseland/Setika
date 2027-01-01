//! Raden regnet ut ([`Walk::calculate`]): tolket, regnet av motoren eller figuren, og gitt videre
//! til radene under med navnet den definerer. Glidertallene står i `slider_answer`, og raden
//! figuren svarer for når motoren ikke kan, i `figure_fallback`.

use super::carried::{self, Carried};
use super::compute::{Walk, carries, given_by_row};
use super::conditions::Conditions;
use super::curve_points::{Seen, tangent_at_point};
use super::exact_input::defined;
use super::figure_answer::{
    FIGURE_ERRORS, answered_by_cas, figure_outcome, figure_row, name_error, unusable,
    unusable_name, without_area,
};
use super::figure_notes::{
    crossing_note, graphs_written, measure_usage, slider_of_curve_point, used_sliders,
};
use super::figure_numbers::with_numbers_inside;
use super::figure_refs::at_places;
use super::figure_trial::{fixed_argument, makes_object, refused_arguments, too_close};
use super::locals::{defines, fails_as_written, holding, unknown_command};
use super::measure::{bare_r_squared, regression_row_named};
use super::missing_names::Names;
use super::parameter_line::with_equations;
use super::parse::{Read, input_latex};
use super::present::Work;
use super::reading::{
    Statement, is_check, known_name, refusal, statement_of, unasked_name, unknown_function,
    unknown_number,
};
use super::references::{
    MAX_NODES, PLACEHOLDER, filled, placeholder, placeholders, reference_values, rewrite, size,
};
use super::reuse::{Trace, reads_cells};
use super::row::Row;
use super::run::{Outcome, as_typed, define, define_sequence, run, solutions_of, with_references};
use super::slider_values::owner_values;
use super::source::curve_above;
use super::surface::{can_move, is_space_row, names_in, room_error};
use super::written_form::{plain_definition, plain_expr};
use crate::CasMode;
use crate::ResultSign;
use crate::cas::engine::{self};
use crate::cas::engine::{Definition, Definitions};
use crate::cas::names::space_answer;
use crate::cas::sequences;
use setika_doc::AnswerForm;
use setika_expr::commands::CasOp;
use setika_expr::commands::{self, Op};
use setika_expr::msg;
use setika_expr::{BinaryOp, Expr};
use setika_geo::angles;
use setika_geo::{Construction, Dimension, ObjectId, ObjectKind};
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Det raden spør om, og det den regnes med.
pub(super) struct Asked<'a> {
    pub(super) row: usize,
    pub(super) saved: &'a Row,
    /// Med `$n` stående.
    pub(super) written: &'a Expr,
    /// Med navnene på figurene for `$n` ([`Question`]).
    pub(super) named: &'a Expr,
    /// Svarene `$n` står for.
    pub(super) values: &'a BTreeMap<String, Expr>,
    /// Med svarene satt inn.
    pub(super) full: &'a Expr,
    pub(super) definitions: &'a Definitions,
    /// De skjulte gliderne raden selv eier, etter navnet i raden.
    pub(super) own_hidden: &'a BTreeMap<String, String>,
    /// Navnene som ikke kan holdes atskilt fra en glider ([`carried::of_row`]).
    pub(super) apart: &'a BTreeSet<String>,
    /// Det eleven skrev, er en vinkel (E146).
    pub(super) angle: bool,
    /// Se [`super::reuse::Trace::solved`].
    pub(super) solved: Option<Expr>,
    /// Navnet eleven ikke har valgt lesning av ennå. En uklar rad står som uløst likning til
    /// eleven har valgt: den regnes ikke ut mot en tidligere definisjon av samme navn.
    pub(super) unasked: Option<&'a str>,
    /// Definisjonen står slik eleven skrev den ([`Walk::typed`]).
    pub(super) typed: bool,
}

/// Det motoren blir spurt om ([`Walk::asked`]).
struct Question {
    /// Uttrykket med `$n` stående.
    asked: Expr,
    /// Det samme med navnene på figurene, for det navnene bærer med seg.
    named: Expr,
    /// Verdien av figuren for hver `$n` som er en figur og står der raden regner med den.
    figures: BTreeMap<String, Expr>,
    /// Definisjonene når raden ikke skal se alle.
    without: Option<Definitions>,
}

impl Walk<'_> {
    /// Svaret på raden `read`, og det radene under får av den.
    pub(super) fn calculate(
        &mut self,
        row: usize,
        saved: &Row,
        read: Read,
        work: &mut Work,
    ) -> Outcome {
        let (rows, c, cas) = (self.rows, self.c, self.cas);
        let owns = &self.start.owns[row - 1];
        let Read { expr, refs, choice, written, parameter, note: read_note } = read;
        // `l(x) := Linje(A, B)` regnes som funksjonen linjen er grafen til (E120).
        let line_function =
            written.clone().filter(|w| matches!(w, Expr::Assign { params: Some(_), .. }));
        work.interpretation = choice;
        self.describe(saved, &expr, written.as_ref().unwrap_or(&expr), &refs, work);
        let Question { asked, named, figures, without } = self.asked(row, &expr, work);
        let asked = self.with_stated_solutions(asked, false);
        let definitions = without.as_ref().unwrap_or(&self.sequential);
        // `$n` får summen slik den står (`Trace::counted`), ellers svaret.
        let values = reference_values(&asked, |i| {
            #[cfg(test)]
            super::compute::ANSWERS_READ.with(|n| n.set(n.get() + 1));
            self.traces.get(i).and_then(|t| t.counted.as_ref().or(t.result.as_ref()))
        })
        .map(|mut values| {
            values.extend(figures.iter().map(|(row, value)| (row.clone(), value.clone())));
            values
        });
        let full = values
            .as_ref()
            .map(|v| with_numbers_inside(graphs_written(&filled(&asked, v), c, definitions), c));
        let own_hidden: BTreeMap<String, String> = saved
            .sliders
            .iter()
            .filter_map(|s| Some((s.name.clone(), c.get(s.id)?.name.clone())))
            .collect();
        let (now_carried, apart) = self.carried_by(&named, saved, &own_hidden, definitions);
        work.row_carried = now_carried;
        work.counted_form = full.clone().filter(|e| !setika_cas::counted_names(e).is_empty());
        // En likning som løses, lagres med funksjonene satt inn (uforkortet), så `Bytt` i
        // svaret kan sette verdier inn i likningen igjen (E38 (20)).
        work.question = full
            .as_ref()
            .filter(|e| {
                [CasOp::Solve, CasOp::ComplexSolve].into_iter().any(|op| engine::calls(e, op))
            })
            .map(|e| engine::inserted(e, definitions));
        work.solutions = full.as_ref().is_some_and(crate::solve_note::gives_solutions)
            || crate::solve_note::repeated(&asked)
                .and_then(|name| self.above(name))
                .is_some_and(|above| above.solutions);
        work.solved = match full.as_ref().and_then(crate::solve_note::solved) {
            Some(call) => Some(engine::inserted(call, definitions)),
            None => crate::solve_note::repeated(&asked)
                .and_then(|name| self.above(name)?.solved.clone()),
        };
        // Navnene `$n` setter inn, leses også.
        work.reads.extend(full.iter().flat_map(Expr::free_symbols));
        // En del av en følgedefinisjon vises som den er; leddene regnes ut når de brukes.
        let sequence = full.as_ref().and_then(|e| sequences::classify(&saved.input, saved.mode, e));
        // En ukjent kommando (`Nullpunkter(f)`) regnes heller ikke ut: den ville stått
        // som et ekko med `=` (T2-C-5).
        let already = work
            .redefined
            .as_ref()
            .map(|(name, at)| super::groups::already_defined(c, rows, name, *at))
            .or_else(|| {
                let own = work.passed.as_ref().map(|(name, ..)| name.as_str());
                unknown_command(&expr, &self.locals, own)
                    .or_else(|| {
                        let known = |n: &str| known_name(n, c, &self.locals);
                        unknown_function(&expr, saved.mode, c, &self.locals, &known)
                    })
                    .or_else(|| self.names(definitions, |n| n.tangent_curve(&expr)))
            })
            .or_else(|| fixed_argument(&expr, rows, row, c));
        // Raden hører til det andre rommet: den regnes ikke ut, men står med tilbudet om å
        // flytte eller skrive den om (`offer`).
        let wrong_room = room_error(c, saved, &expr, &self.locals, definitions).or_else(|| {
            super::references::loses_domain(&asked, |i| {
                self.traces.get(i).and_then(|t| t.result.as_ref())
            })
            .then(|| msg!("fn.domainNotCarried"))
        });
        if let Some(message) = &wrong_room {
            // Raden regnes ikke ut, så det er ikke noe valg å ta.
            work.interpretation = None;
            work.movable = is_space_row(&message.code)
                && can_move(saved, row, &expr, rows, c, &self.locals, !refs.is_empty());
        }
        let outcome = match (&wrong_room, &already, full.as_ref().zip(values.as_ref()), &sequence) {
            (Some(message), ..) => Outcome::failed(message.clone()),
            // Ett navn har én definisjon (R-a): raden regnes ikke ut.
            (_, Some(message), _, _) => Outcome::failed(message.clone()),
            (_, _, Some((full, _)), None) if bare_r_squared(full, definitions) => {
                Outcome::failed(msg!("fit.input"))
            }
            (_, _, _, Some(row)) => {
                work.kept_definition = true;
                as_definition(run(CasMode::Keep, row.echo(), c, cas, definitions))
            }
            (_, _, Some((full, _)), None)
                if figure_row(saved, &asked, full, c)
                    && !(answered_by_cas(saved, full, c)
                        && run(saved.mode, full.clone(), c, cas, definitions).error.is_none()) =>
            {
                work.is_figure = true;
                let kept = match size(full) > MAX_NODES {
                    true => Outcome::echo(full.clone()),
                    false => run(CasMode::Keep, full.clone(), c, cas, definitions),
                };
                let decimal = self.shows_decimals(saved);
                figure_outcome(saved, full, kept, c, cas, definitions, &mut work.circle, decimal)
            }
            (_, _, Some((full, values)), None) => {
                let q = Asked {
                    row,
                    saved,
                    written: &asked,
                    named: &named,
                    values,
                    full,
                    definitions,
                    own_hidden: &own_hidden,
                    apart: &apart,
                    angle: work.angle,
                    solved: work.solved.clone(),
                    unasked: unasked_name(&work.interpretation, full),
                    typed: self.typed(saved, &asked, full, &figures, definitions),
                };
                let outcome = self.answer_with_sliders(&q, work);
                self.or_by_figure(&q, parameter.as_deref(), outcome, work)
            }
            (_, _, None, _) => Outcome::failed(missing_row(&saved.input, rows)),
        };
        let outcome = match &line_function {
            Some(written) => vertical_line_function(outcome, written, c),
            None => outcome,
        };
        // En rad eleven beholder uregnet (✓, D337), står som skrevet med vilje. En rad som
        // kan lage et objekt, har regnet, også når den er skjult.
        // En figurrad uten objekt der figuren avviste argumentene (`PunktPå((1, 2), (1, 2))`)
        // gir skrivemåten (#99, D52). En skjult rad og en som venter på et navn, står.
        let outcome = match work.is_figure
            && outcome.error.is_none()
            && saved.mode != CasMode::Keep
            && saved.object(c).is_none()
        {
            true => match refused_arguments(&expr, rows, row, c) {
                Some(message) => Outcome::failed(message),
                None => outcome,
            },
            false => outcome,
        };
        let outcome = match too_close(&expr, rows, row, c) {
            Some(message) => Outcome::failed(message),
            None => outcome,
        };
        let outcome = self.with_missing_number(full.as_ref(), definitions, outcome, work);
        let outcome = match work.is_figure || work.kept_definition {
            true => outcome,
            false => super::run::miscounted(outcome, &expr, definitions, || {
                saved.mode == CasMode::Keep
                    || saved.object(c).is_some()
                    || makes_object(rows, row, c)
            }),
        };
        // #12: `m(x) := x = 3`, en linje i rommet og `Parallell(f, P)` er ingen funksjon av x.
        let outcome = match super::parse::not_a_function(&expr, &saved.input, c) {
            Some(message) => Outcome::failed(message),
            None => outcome,
        };
        // `=` svarer aldri sann eller usann (Q13): raden nektes, og eleven kan sjekke i stedet.
        let refused = match (work.is_figure, &sequence) {
            (false, None) => refusal(saved, &expr, &work.statement, &outcome),
            _ => None,
        };
        // «Sjekk i stedet» bare når regningen gikk: ellers ville sjekken gitt samme feil.
        // `a: 5` har ikke noe `=` knappen kan bytte.
        work.can_check = refused.is_some()
            && outcome.error.is_none()
            && setika_expr::as_check(&saved.input).is_some();
        let mut outcome = outcome;
        // Verdien av en figur er lest med `$n`, som om navnet sto der.
        let valued: Vec<usize> = figures.keys().filter_map(|row| placeholder(row)).collect();
        outcome.used.extend(self.figure_names(&valued));
        work.reads.extend(outcome.used.iter().cloned());
        let outcome = match refused {
            Some(message) => Outcome::failed(message),
            None => match slider_of_curve_point(&expr, rows, row, c, &self.locals) {
                Some(message) if outcome.error.is_none() => Outcome::failed(message),
                _ => outcome,
            },
        };
        if outcome.error.is_none() {
            for name in &outcome.used {
                match self.local_marks.get(name) {
                    Some(inherited) => work.figure.extend(inherited.iter().cloned()),
                    None if !self.shown_by_rows.contains(name.as_str()) => {
                        work.figure.insert(name.clone());
                    }
                    None => {}
                }
            }
            for n in &refs {
                let inherited = n.checked_sub(1).and_then(|i| self.traces.get(i)).map(|t| &t.marks);
                work.figure.extend(inherited.into_iter().flatten().cloned());
            }
        }
        // Det radene under får: med glidertallene bærer svaret ingen glider.
        if work.shown_values {
            work.row_carried.clear_sliders();
        }
        // En blandet funksjon står symbolsk med navnene slått sammen: `r(x) := f(x) - a x`
        // gir `0` symbolsk ved `f(x) := a x`, så svaret sier ikke hva den bærer (#158).
        if let Some(result) = outcome.result.as_ref().filter(|_| !work.merged) {
            work.row_carried.keep_in(result);
        }
        let outcome = self.pass_on(saved, sequence.as_ref(), outcome, work);
        let outcome = self.line_in_space(saved, &expr, outcome);
        let outcome = self.late_errors(&expr, &asked, outcome, work);
        // `f(x) = 2` med f definert over raden er en likning i x; raden sier hvor f er
        // definert. (`a = 5` med a definert er nektet og alt en feil.)
        let outcome = match (&work.statement, outcome.error.is_none()) {
            (Some(Statement { name, row: at, .. }), true) => {
                Outcome { note: Some(msg!("cas.definedAbove", name = name, row = *at)), ..outcome }
            }
            _ => outcome,
        };
        let outcome = match &full {
            Some(full) if outcome.error.is_none() && outcome.note.is_none() => {
                match crossing_note(c, full, owns, work.is_figure) {
                    Some(note) => Outcome { note: Some(note), ..outcome },
                    None => outcome,
                }
            }
            _ => outcome,
        };
        let outcome = match read_note {
            Some(note) if outcome.error.is_none() && outcome.note.is_none() => {
                Outcome { note: Some(note), ..outcome }
            }
            _ => outcome,
        };
        work.row_equation = parameter.and_then(|p| p.equation);
        // En sjekk som er avgjort (`a == 3` gir usann), er ingen likning å løse: ingen lapp.
        work.equation = outcome.error.is_none()
            && outcome.boolean.is_none()
            && crate::solve_note::unsolved(saved.mode, &expr);
        // Den generelle løsningen av en differensiallikning har konstantene `C_1`, `C_2`
        // og ingen graf: raden får ikke øye, og merknaden ber om en startverdi (E40 (9),
        // PLs valg). Konstantene får ikke glidere.
        work.general_solution = outcome.error.is_none()
            && crate::solve_note::operation(&expr) == Some(CasOp::Ode)
            && outcome.result.as_ref().is_some_and(has_integration_constant);
        match work.general_solution && outcome.note.is_none() {
            true => Outcome { note: Some(msg!("cas.ode.general")), ..outcome },
            false => outcome,
        }
    }

    /// Raden over som ga navnet eller `$n`.
    fn above(&self, name: &str) -> Option<&Trace> {
        match placeholder(name) {
            Some(n) => self.traces.get(n.checked_sub(1)?).map(AsRef::as_ref),
            None => given_by_row(&self.traces, name),
        }
    }

    /// `expr` der `$n` står for løsningene fra en rad over og leses som et utsagn (i `Løs`, og ved
    /// siden av `og` og `eller`), med løsningene skrevet slik (`x = -2 eller x = 2`). Et navn gjør
    /// motoren det samme med ([`Definition::of_solutions`]). `stated` sier at `expr` står slik.
    fn with_stated_solutions(&self, expr: Expr, stated: bool) -> Expr {
        let inner = |e: &Expr, stated| self.with_stated_solutions(e.clone(), stated);
        match &expr {
            Expr::Symbol(name) if stated && placeholder(name).is_some() => self
                .above(name)
                .filter(|above| above.solutions)
                .and_then(|above| match above.result.as_ref()? {
                    given @ Expr::Assign { params: None, .. } => given.assigned_value(),
                    other => Some(other),
                })
                .and_then(setika_cas::solutions_as_statement)
                .unwrap_or(expr),
            Expr::Call { .. } => {
                let solves = crate::solve_note::solved(&expr).is_some();
                expr.map_children(|e| inner(e, solves))
            }
            Expr::Binary { op: BinaryOp::And | BinaryOp::Or, .. } => {
                expr.map_children(|e| inner(e, true))
            }
            Expr::List(_) => expr.map_children(|e| inner(e, stated)),
            _ => expr.map_children(|e| inner(e, false)),
        }
    }

    /// Det raden er og leser, før den regnes.
    fn describe(&self, saved: &Row, expr: &Expr, written: &Expr, refs: &[usize], work: &mut Work) {
        let c = self.c;
        if let Expr::Call { name, .. } = expr {
            work.derivative |=
                commands::named(name).any(|r| matches!(r.op, Op::Cas(CasOp::Derivative)));
            // Løsningene av en `Løs`-rad uten navn tegnes ikke: øyet ville lage en liste
            // uten noe i grafikkfeltet, så raden får ikke øye (D344 K1).
            work.cannot_draw |= saved.object(c).is_none()
                && commands::named(name)
                    .any(|r| matches!(r.op, Op::Cas(CasOp::Solve | CasOp::ComplexSolve)));
        }
        work.reads.extend(names_in(expr));
        work.row_expr = Some(expr.clone());
        work.statement = statement_of(saved, expr, &self.locals);
        work.redefined = self.locals.redefinition(saved, expr);
        work.candidate = work.redefined.is_none()
            && defines(&saved.input, saved.mode, expr).is_some()
            && super::parse::not_a_function(expr, &saved.input, c).is_none();
        work.passed = defines(&saved.input, saved.mode, expr)
            .filter(|_| work.redefined.is_none() && !fails_as_written(saved, expr, c))
            .map(|(name, function)| {
                let sequence = sequences::classify(&saved.input, saved.mode, expr);
                let holds = holding(expr, &self.locals);
                (name.to_owned(), function, sequence.is_some(), holds)
            });
        work.shape = super::locals::shape(saved, expr, &self.locals)
            .filter(|_| work.redefined.is_none() && !fails_as_written(saved, expr, c));
        work.sliders = used_sliders(saved, expr, c, &self.locals);
        // Et produkt av to vektorer står med gangetegn: skalarproduktet (T10).
        let vectors = expr
            .free_symbols()
            .into_iter()
            .filter(|name| is_vector_name(name, &self.sequential, c))
            .collect();
        work.latex =
            setika_expr::with_vectors(vectors, || input_latex(&saved.input, written, refs));
        // Et likningssett og en sjekk (`a == 3`, med ≟) vises som formel over svaret.
        work.set = setika_expr::is_equation_set(written)
            || (is_check(saved) && matches!(expr, Expr::Equation { .. }));
    }

    /// Uttrykket slik motoren skal regne det, med `$n` stående, og definisjonene når raden ikke
    /// skal se alle: `Tangentvektor(r, A)` i et punkt på kurven regnes med punktets parameter, som
    /// står fri i svaret (B27).
    fn asked(&self, row: usize, expr: &Expr, work: &mut Work) -> Question {
        let (rows, c) = (self.rows, self.c);
        let seen = Seen { locals: &self.locals, curve: &|name| curve_above(rows, row, c, name) };
        let at_point = tangent_at_point(expr, rows, row, c, false, &seen);
        let (written_as, without) = match at_point {
            Some((written, free)) => {
                let mut without = self.sequential.clone();
                without.retain(|name, _| !free.contains(name));
                (Cow::Owned(written), Some(without))
            }
            None => (Cow::Borrowed(expr), None),
        };
        let definitions = without.as_ref().unwrap_or(&self.sequential);
        // Vinkelen mellom navngitte vektorer regner motoren eksakt når verdiene står i
        // kallet, i begge vinkelmodi (N3, E113); i gradmodus regnes den så om.
        let written = angles::with_written_vectors(&written_as, &|name| {
            let d = definitions.get(name)?;
            let plain = d.params.is_none() && d.sequence.is_none();
            plain.then(|| d.pieces.first().map(|p| p.value.clone()))?
        });
        // Før svar fra tidligere rader settes inn; de er alt på radianform.
        // E146: er det eleven skrev, en vinkel, får svaret gradtegn i Grader overalt.
        work.angle = c.degrees()
            && crate::cas::degree_answer::is_angle(&written, &|name| {
                known_angle(name, &self.traces, definitions)
            });
        let asked = if c.degrees() { angles::radian_form(&written) } else { written };
        let asked = regression_row_named(asked, |n| {
            let trace = self.traces.get(n.checked_sub(1)?)?;
            // `RegLin(L)` uten navn får navnet til funksjonen raden laget.
            let made = || trace.saved.object(c).map(|o| o.name.clone());
            trace.passed.as_ref().map(|(name, ..)| name.clone()).or_else(made)
        });
        // Likningen en linje over er skrevet som, for navnet og `$n` (D402).
        let asked = with_equations(&asked, c.dimension() == Dimension::Space, &|name| {
            let named = |t: &&Arc<Trace>| t.passed.as_ref().is_some_and(|p| p.0 == name);
            let trace = match placeholder(name) {
                Some(n) => self.traces.get(n.checked_sub(1)?)?,
                None => self.traces.iter().rev().find(named)?,
            };
            trace.equation.clone()
        });
        let conics: Vec<String> =
            asked.free_symbols().into_iter().filter(|n| self.decimal_conic(n).is_some()).collect();
        let mut question = self.with_figures(asked, without);
        let left = question.asked.free_symbols();
        work.only_measured =
            conics.iter().filter(|n| !left.contains(*n)).filter_map(|n| placeholder(n)).collect();
        let definitions = question.without.as_ref().unwrap_or(&self.sequential);
        // Med en ukjent bokstav i punktet eller kurven tegnes ingen tangent: raden viser alle.
        let drawn = c.dimension() == Dimension::Plane
            && self.names(definitions, |n| n.all_known(&question.named));
        if drawn {
            question.asked = one_tangent(question.asked);
        }
        question
    }

    /// Raden `$n` når svaret er en figur laget med en kommando (`Linjestykke(A, B)`).
    fn figure_above(&self, name: &str) -> Option<&Arc<Trace>> {
        let trace = self.traces.get(placeholder(name)?.checked_sub(1)?)?;
        let made = trace.result.as_ref()?;
        draws(made.assigned_value().unwrap_or(made)).then_some(trace)
    }

    /// Navnet på figuren rad `$n` viser, og verdien navnet har for motoren: lengden av linjestykket,
    /// likningen til planet. `None` når navnet ikke gir noen verdi (en stråle).
    pub(super) fn figure_value(
        &self,
        row: &str,
        definitions: &Definitions,
    ) -> Option<(String, Expr)> {
        let object = self.figure_above(row)?.saved.object(self.c)?;
        // `Skjæring(l, c)` med to punkter: navnet er bare det ene. Sidene og hjørnene til en
        // mangekant er deler av den.
        let companions = self.start.companions.get(placeholder(row)?.checked_sub(1)?)?;
        let another = |id: &ObjectId| self.c.get(*id).is_none_or(|o| o.kind == object.kind);
        if companions.iter().any(another) {
            return None;
        }
        let [piece] = definitions.get(&object.name)?.pieces.as_slice() else { return None };
        (!draws(&piece.value)).then(|| (object.name.clone(), piece.value.clone()))
    }

    /// Navnene på figurene `$n` i `refs` står for når raden regner med verdien av dem.
    pub(super) fn figure_names(&self, refs: &[usize]) -> Vec<String> {
        let row = |n: &usize| format!("{PLACEHOLDER}_{n}");
        refs.iter().filter_map(|n| Some(self.figure_value(&row(n), &self.sequential)?.0)).collect()
    }

    /// Spørsmålet i `asked`, med verdien av figuren for hver `$n` motoren skal regne med, så `$n` er
    /// det samme som navnet (#275). Den blir stående som `$n` med verdien ved siden av, aldri som
    /// navnet: da kan en parameter eller en ukjent med samme navn ikke ta den (#276).
    fn with_figures(&self, asked: Expr, without: Option<Definitions>) -> Question {
        let definitions = without.as_ref().unwrap_or(&self.sequential);
        let figures = RefCell::new(BTreeMap::new());
        let named = at_places(
            &asked,
            &|row| {
                let (name, value) = self.figure_value(row, definitions)?;
                figures.borrow_mut().insert(row.to_owned(), value);
                Some(Expr::symbol(name))
            },
            &|_| None,
        );
        let figures = figures.into_inner();
        let itself = |row: &str| {
            if let Some(conic) = self.decimal_conic(row) {
                return Some(conic);
            }
            if let Some(size) = self.named_size(row) {
                return Some(size);
            }
            let made = self.figure_above(row).filter(|_| figures.contains_key(row))?;
            let made = made.result.as_ref()?;
            Some(made.assigned_value().unwrap_or(made).clone())
        };
        let asked = at_places(&asked, &|_| None, &itself);
        Question { asked, named, figures, without }
    }

    /// Kjeglesnittet med navn rad `$n` lager, slik det er skrevet, når likningen bare finnes med
    /// desimaltall: `Areal($1)` måler figuren og er like eksakt som `Areal(k)` (#276).
    pub(super) fn decimal_conic(&self, row: &str) -> Option<Expr> {
        let trace = self.traces.get(placeholder(row)?.checked_sub(1)?).filter(|t| t.inexact)?;
        let object = trace.saved.object(self.c).filter(|o| o.kind == ObjectKind::Conic)?;
        let written = self.c.definition_expr(object.id).ok()?;
        Some(defined(self.c, written.assigned_value().unwrap_or(&written)))
    }

    /// Kallet som laget figuren på rad `$n`, når raden ga den et navn og viser tallet den måler
    /// (`T = Mangekant(A, B, C)` viser `T = 6`): `Areal($1)` måler figuren, som `Areal(T)`.
    fn named_size(&self, row: &str) -> Option<Expr> {
        let trace = self.traces.get(placeholder(row)?.checked_sub(1)?)?;
        let object = trace.saved.object(self.c).filter(|o| o.kind.has_size())?;
        let made = self.c.definition_expr(object.id).ok()?;
        let made = made.assigned_value().unwrap_or(&made);
        draws(made).then(|| defined(self.c, made))
    }

    /// Raden `$n` i `asked` når den er en figur motoren ikke kan regne med (`$4 + 1` for en
    /// stråle). Uten feilen ville `$4` alene stått uten svar (#275, D376).
    fn unusable_row(&self, asked: &Expr) -> Option<setika_expr::Message> {
        let found = Cell::new(None);
        let look = |row: &str| {
            let unusable = || {
                self.figure_above(row).is_some()
                    && self.figure_value(row, &self.sequential).is_none()
            };
            if found.get().is_none() && unusable() {
                found.set(placeholder(row));
            }
            None
        };
        at_places(asked, &look, &|_| None);
        let row = found.get()?;
        let object = self.traces.get(row.checked_sub(1)?).and_then(|t| t.saved.object(self.c));
        Some(unusable(object, &format!("${row}")))
    }

    /// Glidernavnene uttrykket bærer, og navnene som ikke kan holdes atskilt ([`carried::of_row`]).
    pub(super) fn carried_by(
        &self,
        expr: &Expr,
        saved: &Row,
        own_hidden: &BTreeMap<String, String>,
        definitions: &Definitions,
    ) -> (Carried, BTreeSet<String>) {
        let referred =
            |n: usize| n.checked_sub(1).and_then(|i| self.traces.get(i)).map(|t| t.carried.clone());
        carried::of_row(expr, saved, own_hidden, definitions, &self.carried, &referred, &|n| {
            self.valued.contains_key(n)
        })
    }

    /// Viser raden desimaltallet først?
    pub(super) fn shows_decimals(&self, saved: &Row) -> bool {
        saved.mode == CasMode::Numeric || (self.form == AnswerForm::Decimal) != saved.flipped
    }

    /// Er raden en definisjon slik eleven skrev den, før linjekommandoer og `$n` er skrevet om til
    /// uttrykk (#71)? En `$n` som står for et tall eller et rent uttrykk, er som et navn definert
    /// som et tall: verdien står slik raden over har den (`k(x) := $1`). Er den avrundet (raden
    /// over er tilnærmet), vises definisjonen avrundet som før, med ≈.
    fn typed(
        &self,
        saved: &Row,
        asked: &Expr,
        full: &Expr,
        figures: &BTreeMap<String, Expr>,
        definitions: &Definitions,
    ) -> bool {
        let refs = placeholders(&saved.input).1;
        let plain_refs = || {
            let params = parameters(full);
            refs.iter().all(|n| {
                n.checked_sub(1).and_then(|i| self.traces.get(i)).is_some_and(|t| {
                    let figure = figures.get(&format!("{PLACEHOLDER}_{n}"));
                    let value = figure.or(t.counted.as_ref()).or(t.result.as_ref());
                    let value = value.map(|r| match r {
                        Expr::Assign { pieces, .. } => match pieces.as_slice() {
                            [only] if only.condition.is_none() => Some(&only.value),
                            _ => None,
                        },
                        other => Some(other),
                    });
                    !t.approximate
                        && value
                            .flatten()
                            .is_some_and(|v| plain_expr(v, false, params, definitions))
                })
            })
        };
        let rounded_name = |name: &String| {
            self.traces
                .iter()
                .rev()
                .find(|t| t.passed.as_ref().is_some_and(|(s, ..)| s == name))
                .is_some_and(|t| t.approximate)
        };
        (asked == full || plain_refs())
            && setika_expr::parse(&placeholders(&saved.input).0).is_ok_and(|e| {
                plain_definition(&e, definitions) && !e.free_symbols().iter().any(rounded_name)
            })
    }

    /// `expr`, som er raden eller raden skrevet om, regnet med `definitions`: med svarene `$n` står
    /// for, så visningen kan trekke sammen fortegnet (#141), og gradtegnet når raden er en vinkel.
    pub(super) fn run_asked(
        &self,
        q: &Asked,
        expr: &Expr,
        typed: bool,
        definitions: &Definitions,
    ) -> Outcome {
        let refs = placeholders(&q.saved.input).1;
        let conditions = Conditions::of(
            expr,
            self.c,
            self.cas,
            definitions,
            &|leaf| self.basis(&refs, leaf),
            &|functions| self.built_on(&[], functions),
        );
        let decided = conditions.as_ref().map_or(expr, |c| &c.expr).clone();
        let answer = || {
            crate::cas::degree_answer::asking(q.angle, || {
                as_typed(typed, || {
                    solutions_of(q.solved.as_ref(), || {
                        run(q.saved.mode, decided.clone(), self.c, self.cas, definitions)
                    })
                })
            })
        };
        let outcome = match q.values.is_empty() {
            true => answer(),
            false => with_references(q.written, q.values, answer),
        };
        match conditions {
            Some(conditions) => conditions.put_on(outcome),
            None => outcome,
        }
    }

    /// Svaret med glidernavnene stående, som for alle verdier av gliderne.
    pub(super) fn symbolic(&self, q: &Asked) -> Outcome {
        let outcome = match q.unasked {
            Some(name) => {
                let mut without = q.definitions.clone();
                without.remove(name);
                self.run_asked(q, q.full, q.typed, &without)
            }
            None => self.run_asked(q, q.full, q.typed, q.definitions),
        };
        // E38 (20): `Bytt($n; a = 0)` utenfor vilkårene i en løsning løser
        // likningen på nytt med verdien satt inn: `x/(x - a) = 0` med a = 0 gir
        // `{}`, og `k x = 0` med k = 0 gir alle x. Løsningen viser ikke selv hva
        // som gjelder da.
        match solved_again(q.written, &self.traces) {
            Some(solve)
                if outcome.error.as_ref().is_some_and(|e| e.code == "cas.formulaNotValid") =>
            {
                let again = run(q.saved.mode, solve, self.c, self.cas, q.definitions);
                if again.error.is_none() { again } else { outcome }
            }
            _ => outcome,
        }
    }

    /// Tallet som mangler i figuren raden skal lage (`Areal(Sirkel(M, r))` uten `r`): motorens feil
    /// sier det ikke.
    /// Det `read` finner i navnene slik raden ser dem ([`Names`]).
    pub(super) fn names<T>(&self, definitions: &Definitions, read: impl Fn(&Names) -> T) -> T {
        let known = |n: &str| known_name(n, self.c, &self.locals);
        read(&Names { known: &known, definitions, c: self.c })
    }

    fn with_missing_number(
        &self,
        full: Option<&Expr>,
        definitions: &Definitions,
        outcome: Outcome,
        work: &mut Work,
    ) -> Outcome {
        let c = self.c;
        if let Some(full) = full.filter(|_| outcome.error.is_some())
            && let Some(message) = self.names(definitions, |n| n.failed(full))
        {
            return Outcome::failed(message);
        }
        let unclear = outcome
            .error
            .as_ref()
            .is_some_and(|e| FIGURE_ERRORS.contains(&e.code.as_str()) || e.code == "geo.arguments");
        if let Some(full) = full.filter(|_| unclear || work.is_figure) {
            let missing = |e: &Expr| unknown_number(e, &|n| known_name(n, c, &self.locals), c);
            // `Areal(c)` der `c := Sirkel(M, r)` venter på `r`.
            let waits =
                |n: &String| definitions.get(n).and_then(|d| missing(&d.pieces.first()?.value));
            work.missing_number = missing(full)
                .or_else(|| full.free_symbols().iter().find_map(waits))
                .or_else(|| self.names(definitions, |n| n.missing(full)))
                .or_else(|| measure_usage(full, c).filter(|_| work.is_figure));
        }
        match work.missing_number.clone().filter(|_| unclear) {
            Some(message) => Outcome::failed(message),
            None => outcome,
        }
    }

    /// Gir navnet raden definerer, videre til radene under.
    fn pass_on(
        &mut self,
        saved: &Row,
        sequence: Option<&sequences::Row>,
        outcome: Outcome,
        work: &mut Work,
    ) -> Outcome {
        let c = self.c;
        let Some((name, ..)) = &work.passed else { return outcome };
        self.local_marks.insert(name.clone(), work.figure.clone());
        let outcome = match sequence {
            Some(row) => define_sequence(row, outcome, &mut self.sequential),
            None => {
                let outcome = define(name, outcome, &mut self.sequential);
                if let Some(kept) = work.symbolic_kept.take() {
                    define(name, kept, &mut self.sequential);
                }
                if work.solutions
                    && let Some(definition) = self.sequential.remove(name)
                {
                    self.sequential.insert(name.clone(), definition.of_solutions(true));
                }
                outcome
            }
        };
        // `S(n) := Sum(2k; k, 1, n)` huskes som skrevet, så `Løs(S(n) = 110)`
        // kan lese at `n` er et antall ledd (E33). Svaret er det samme.
        if outcome.error.is_none()
            && sequence.is_none()
            && let Some(Expr::Assign { params: Some(params), pieces, .. }) = &work.counted_form
        {
            self.sequential
                .insert(name.clone(), Definition::pieces(Some(params.clone()), pieces.clone()));
        }
        // Figuren leser cellene (`liste := {B2, B3}`, `f(x) := B3*x`), så radene
        // under får tallene i dem.
        if c.find(name).and_then(|id| c.get(id)).is_some_and(reads_cells)
            && let Some(definition) = self.sequential.remove(name)
            && let Some(definition) = engine::with_cells(definition, c)
        {
            self.sequential.insert(name.clone(), definition);
        }
        work.after = self.sequential.get(name).cloned();
        match carries(outcome.error.as_ref()) {
            true => self.carried.insert(name.clone(), work.row_carried.clone()),
            false => self.carried.remove(name),
        };
        match work.valued_after.take().or_else(|| {
            // Bygger raden selv på en funksjon med radglidere over
            // (`g(x) := f(x) + a` med hver sin `a`), står begge a-ene med
            // samme navn i definisjonen: svaret under står symbolsk (review F5).
            let chained = work
                .reads
                .iter()
                .any(|n| n != name && self.valued.contains_key(n.trim_end_matches('\'')));
            (!chained).then(|| owner_values(saved, work.after.as_ref(), c)).flatten()
        }) {
            Some(v) if outcome.error.is_none() || work.valued_failed => {
                self.valued.insert(name.clone(), v)
            }
            _ => self.valued.remove(name),
        };
        match (work.valued_failed, &outcome.error) {
            (true, Some(error)) => self.failed_values.insert(name.clone(), error.clone()),
            _ => self.failed_values.remove(name),
        };
        work.defined = outcome.error.is_none().then(|| name.clone());
        outcome
    }

    /// En rad som bare er navnet på en linje i rommet (`l`, `$1`): motoren regner ikke med den, og
    /// raden viser den som raden over gjør (#272), slik `l` i planet er likningen. En sirkel i rommet
    /// har ikke én likning.
    fn line_in_space(&self, saved: &Row, expr: &Expr, outcome: Outcome) -> Outcome {
        let Expr::Symbol(name) = expr else { return outcome };
        let id = match placeholder(name) {
            Some(n) => n.checked_sub(1).and_then(|i| {
                let above = || match self.traces.get(i)?.result.as_ref()? {
                    Expr::Symbol(name) => self.c.find(name),
                    _ => None,
                };
                self.rows.get(i)?.shown_id().or_else(above)
            }),
            None => self.c.find(name),
        };
        let object = id
            .and_then(|id| self.c.get(id))
            .filter(|o| o.kind == ObjectKind::Line3 && o.value.is_defined());
        let line =
            object.and_then(|o| Some((o, space_answer(self.c, o, self.shows_decimals(saved))?)));
        match line {
            Some((o, line)) => {
                let output = Some(line.value.clone());
                let approximate = line.sign == ResultSign::Approx;
                let result = Expr::symbol(o.name.clone());
                Outcome { lines: vec![line], output, approximate, ..Outcome::echo(result) }
            }
            None => outcome,
        }
    }

    /// Feilene som først er kjent når raden er regnet og navnet er gitt videre.
    fn late_errors(&self, expr: &Expr, asked: &Expr, outcome: Outcome, work: &Work) -> Outcome {
        let c = self.c;
        // En celle uten et tall går foran motorens feil, som bare kjenner navnet på listen.
        let without_number = names_in(expr)
            .iter()
            .filter(|n| work.passed.as_ref().is_none_or(|(p, ..)| p != *n))
            .find_map(|n| self.cell_errors.get(n.trim_end_matches('\'')).cloned());
        let outcome = match without_number.filter(|_| !work.is_figure) {
            Some(message) => Outcome::failed(message),
            None => outcome,
        };
        // #176: et navn som står for noe motoren ikke regner med (`m = Mangekant(…)`,
        // `x(N)` med `N` for alle løsningene): motorens feil sier ikke hva som er galt.
        let unusable = match &outcome.error {
            Some(e) => !work.is_figure && FIGURE_AS_VALUE.contains(&e.code.as_str()),
            // `$4` alene: motoren gjentar kallet, og raden ville stått uten svar.
            // I en funksjon (`f(x) := $4*x`) ville kallet stått i forskriften.
            None => match asked {
                Expr::Symbol(_) => outcome.result.as_ref().is_some_and(draws),
                Expr::Assign { params, .. } => params.is_some(),
                _ => false,
            },
        };
        if unusable && let Some(message) = self.unusable_row(asked) {
            return Outcome::failed(message);
        }
        if outcome.error.is_none()
            && let Some(message) = outcome.result.as_ref().and_then(|r| without_area(r, c))
        {
            return Outcome::failed(message);
        }
        match (&outcome.error, work.is_figure) {
            (Some(error), false) => match name_error(expr, error, &self.sequential, c) {
                Some(message) => Outcome::failed(message),
                None => outcome,
            },
            (None, false) => match unusable_name(expr, &self.sequential, c) {
                Some(message) => Outcome::failed(message),
                None => outcome,
            },
            _ => outcome,
        }
    }
}

/// Motorens feil når en figur står der den trenger en verdi.
const FIGURE_AS_VALUE: &[&str] =
    &["cas.notPoint", "cas.notList", "cas.notVector", "cas.notRelation"];

/// Et kall som tegner noe, og som motoren lar stå (`Mangekant(A, B, C)`, `Polylinje(A, B)`).
fn draws(e: &Expr) -> bool {
    use commands::Owner::{Construction, Curve, Path, Space, Surface, Text};
    let Expr::Call { name, .. } = e else { return false };
    e.vector_items().is_none()
        && commands::named(name).any(|r| {
            matches!(r.owner(), Construction | Curve | Path | Space | Surface | Text)
                || matches!(r.op, Op::Cas(CasOp::Tangent))
        })
}

/// Parametrene til en funksjonsdefinisjon; tom for andre rader.
pub(super) fn parameters(full: &Expr) -> &[String] {
    match full {
        Expr::Assign { params: Some(p), .. } => p,
        _ => &[],
    }
}

/// Feilen når en `$n` på raden ikke har noe svar å gi: et deloppgavemerke (`a)`) har ingen verdi
/// (T34); ellers finnes ikke raden.
fn missing_row(input: &str, rows: &[Row]) -> setika_expr::Message {
    let (_, refs) = placeholders(input);
    let marker = refs.into_iter().find_map(|n| {
        let letter = crate::assignments::subtasks::marker(&rows.get(n.checked_sub(1)?)?.input)?;
        Some((n, letter))
    });
    match marker {
        Some((row, letter)) => {
            msg!("cas.rowIsSubtaskMarker", row = row, marker = format!("{letter})"))
        }
        None => msg!("cas.unknownRowUnnamed"),
    }
}

/// `Bytt($n; a = 0)` der rad `n` løste en likning: den samme løsningen av likningen med verdiene
/// satt rett inn, uten forenkling, så nevnerne står (`x^2/(x - 0) = 0` har ingen løsning, men
/// `Bytt` ville forkortet den til `x = 0`). `None` for andre rader.
fn solved_again(asked: &Expr, traces: &[Arc<Trace>]) -> Option<Expr> {
    let Expr::Call { args, .. } = asked else { return None };
    if !engine::calls(asked, CasOp::Substitute) {
        return None;
    }
    let (Expr::Symbol(first), values) = args.split_first()? else { return None };
    // `Bytt($1; a = 0)`, `Bytt($1; a = 0, b = 0)` og `Bytt($1; {a = 0, b = 0})`.
    let values = match values {
        [only] => match only.as_options().unwrap_or(values) {
            [Expr::List(items)] => items.as_slice(),
            other => other,
        },
        _ => values,
    };
    let values = values
        .iter()
        .map(|v| match v {
            Expr::Equation { lhs, rhs } => match &**lhs {
                Expr::Symbol(name) => Some((name.as_str(), &**rhs)),
                _ => None,
            },
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    let n = placeholder(first)?;
    let question = traces.get(n.checked_sub(1)?)?.question.as_ref()?;
    if ![CasOp::Solve, CasOp::ComplexSolve].into_iter().any(|op| engine::calls(question, op)) {
        return None;
    }
    let Expr::Call { name: solve, args: solve_args } = question else { return None };
    let (equation, rest) = solve_args.split_first()?;
    let inserted = rewrite(equation, &|e| match e {
        Expr::Symbol(s) => values.iter().find(|(name, _)| name == s).map(|(_, v)| (*v).clone()),
        _ => None,
    });
    Some(Expr::call(solve.clone(), std::iter::once(inserted).chain(rest.iter().cloned()).collect()))
}

/// Er navnet en vektor: et vektorobjekt i figuren eller en definisjon med en vektor som verdi?
fn is_vector_name(name: &str, definitions: &Definitions, c: &Construction) -> bool {
    match definitions.get(name) {
        Some(d) => {
            d.params.is_none()
                && matches!(d.pieces.as_slice(), [p] if p.value.vector_items().is_some())
        }
        None => c
            .find(name)
            .and_then(|id| c.get(id))
            .is_some_and(|o| matches!(o.kind, ObjectKind::Vector | ObjectKind::Vector3)),
    }
}

/// `t := Tangent(P, c)` er den første tangenten. Et navn er én linje, som i figuren, der de andre
/// får hvert sitt navn; ellers ville `t` vært begge i motoren og én av dem i `Stigning(t)` (#251).
/// Går det bare én tangent, er den nummer 1. En funksjon (`t(x) := Tangent(P, f)`) tegnes ikke når
/// tangentene er flere, så raden viser alle.
fn one_tangent(asked: Expr) -> Expr {
    let first = |value: &Expr| match value {
        Expr::Call { name, args } if args.len() == 2 && engine::calls(value, CasOp::Tangent) => {
            let args = args.iter().cloned().chain([Expr::int(1)]).collect();
            Some(Expr::Call { name: name.clone(), args })
        }
        _ => None,
    };
    match asked {
        Expr::Assign { params: None, mut pieces, name } => {
            if let [piece] = pieces.as_mut_slice()
                && let Some(value) = first(&piece.value)
            {
                piece.value = value;
            }
            Expr::Assign { params: None, pieces, name }
        }
        other => other,
    }
}

/// Linjene til en definisjon som står som skrevet: `→` som andre definisjoner, ikke `≟` (E155).
pub(super) fn as_definition(mut outcome: Outcome) -> Outcome {
    for line in &mut outcome.lines {
        if line.sign == ResultSign::Check {
            line.sign = ResultSign::Gives;
        }
    }
    outcome
}

/// Står en integrasjonskonstant fra `LøsODE` (`C_1`, `C_2`, …) i svaret?
fn has_integration_constant(result: &Expr) -> bool {
    result.free_symbols().iter().any(|name| {
        name.strip_prefix("C_")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    })
}

/// Står navnet eller `$n` for en vinkel eller et tall, ut fra radene over?
fn known_angle(name: &str, traces: &[Arc<Trace>], definitions: &Definitions) -> Option<bool> {
    let constant = |e: &Expr| e.free_symbols().is_empty();
    if let Some(n) = placeholder(name) {
        let trace = traces.get(n.checked_sub(1)?)?;
        let value = match trace.result.as_ref()? {
            Expr::Assign { pieces, .. } => &pieces.first()?.value,
            other => other,
        };
        return constant(value).then_some(trace.angle);
    }
    let definition = definitions.get(name)?;
    let plain = definition.params.is_none()
        && definition.sequence.is_none()
        && definition.pieces.len() == 1
        && constant(&definition.pieces[0].value);
    if !plain {
        return None;
    }
    let row = traces.iter().rev().find(|t| t.passed.as_ref().is_some_and(|(s, ..)| s == name));
    Some(row.is_some_and(|t| t.angle))
}

/// `l(x) := Linje(A, C)` med en loddrett linje, eller `Vinkelrett` på en vannrett linje: linjen
/// er ingen funksjon av x. Formen fra `parse::line_function` gir da `cas.slopeVertical` (eller
/// `cas.undefined` for en deling på null), som ikke sier hva eleven skrev (E120). Står de to
/// punktene linjen går gjennom på samme sted, er det ingen linje (`space.linePoints`).
fn vertical_line_function(outcome: Outcome, written: &Expr, c: &Construction) -> Outcome {
    let failed = outcome
        .error
        .as_ref()
        .is_some_and(|e| e.code == "cas.slopeVertical" || e.code == "cas.undefined");
    if !failed {
        return outcome;
    }
    let at = |e: &Expr| -> Option<(f64, f64)> {
        let number = |e: &Expr| match setika_cas::numeric(e, 15).ok()? {
            Expr::Number(n) => Some(n.to_f64()),
            _ => None,
        };
        match e {
            Expr::Tuple(v) if v.len() == 2 => Some((number(&v[0])?, number(&v[1])?)),
            Expr::Symbol(s) => c.get(c.find(s)?)?.value.as_point().map(|p| (p.x, p.y)),
            _ => None,
        }
    };
    let same = super::parse::line_function_points(written, c)
        .into_iter()
        .any(|(a, b)| a == b || at(a).is_some_and(|p| at(b) == Some(p)));
    Outcome::failed(match same {
        true => msg!("space.linePoints"),
        false => msg!("row.verticalLine"),
    })
}
