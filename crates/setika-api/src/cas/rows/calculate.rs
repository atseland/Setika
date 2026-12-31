//! Raden regnet ut ([`Walk::calculate`]): tolket, regnet av motoren eller figuren, og gitt videre
//! til radene under med navnet den definerer.

use super::carried::{self, Carried};
use super::compute::{Walk, carries};
use super::corners::undefined_figure;
use super::curve_points::{Seen, tangent_at_point};
use super::figure_answer::{
    FIGURE_ERRORS, answered_by_cas, builds_figure, defines_by_cases, figure_error, figure_outcome,
    figure_row, in_degrees, name_error, named_value, parameter_line_answer, point_expr,
    unusable_name, written_as_parameter_line,
};
use super::figure_notes::{
    crossing_note, existing_points, figure_refusal, graphs_written, intersection_call,
    left_as_written, measure_usage, results, slider_of_curve_point, unknown_in_echo, used_sliders,
};
use super::figure_trial::{fixed_argument, makes_object, refused_arguments};
use super::locals::{defines, fails_as_written, holding, unknown_command};
use super::measure::{bare_r_squared, regression_row_named};
use super::parameter_line::with_equations;
use super::parse::{Read, input_latex};
use super::present::Work;
use super::reading::{
    Statement, is_check, known_name, refusal, statement_of, unasked_name, unknown_function,
    unknown_number,
};
use super::references::{
    MAX_NODES, filled, placeholder, placeholders, reference_values, rewrite, size,
};
use super::reuse::{Trace, reads_cells};
use super::row::Row;
use super::row_points::{filled_in, numbered_point, root_point};
use super::run::{
    Outcome, as_typed, define, define_sequence, plain_definition, plain_expr, run, with_free_names,
    with_references,
};
use super::slider_values::{
    is_number, number_or_point, outside_substitutes, owner_values, shared_slider, valued_command,
    values_scope,
};
use super::source::curve_above;
use super::surface::{can_move, is_space_row, names_in, room_error};
use crate::ResultSign;
use crate::cas::engine::{self};
use crate::cas::engine::{Definition, Definitions};
use crate::cas::point_answer::PointAnswer;
use crate::cas::sequences;
use crate::{CasMode, CasStatus};
use setika_doc::AnswerForm;
use setika_expr::commands::CasOp;
use setika_expr::commands::{self, Op};
use setika_expr::msg;
use setika_expr::{Expr, Piece};
use setika_geo::angles;
use setika_geo::{Construction, Dimension, ObjectKind};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

impl Walk<'_> {
    /// Svaret på raden `read`, og det radene under får av den.
    pub(super) fn calculate(
        &mut self,
        row: usize,
        saved: &Row,
        read: Read,
        work: &mut Work,
    ) -> Outcome {
        let (rows, c, cas, form) = (self.rows, self.c, self.cas, self.form);
        let owns = &self.start.owns[row - 1];
        let definitions = &self.sequential;
        let Read { expr, refs, choice, written, parameter, note: read_note } = read;
        // `l(x) := Linje(A, B)` regnes som funksjonen linjen er grafen til (E120).
        let line_function =
            written.clone().filter(|w| matches!(w, Expr::Assign { params: Some(_), .. }));
        if let Expr::Call { name, .. } = &expr {
            work.derivative |=
                commands::named(name).any(|r| matches!(r.op, Op::Cas(CasOp::Derivative)));
            // Løsningene av en `Løs`-rad uten navn tegnes ikke: øyet ville lage en liste
            // uten noe i grafikkfeltet, så raden får ikke øye (D344 K1).
            work.cannot_draw |= saved.object(c).is_none()
                && commands::named(name)
                    .any(|r| matches!(r.op, Op::Cas(CasOp::Solve | CasOp::ComplexSolve)));
        }
        work.reads.extend(names_in(&expr));
        work.row_expr = Some(expr.clone());
        work.interpretation = choice;
        let references_rows = !refs.is_empty();
        work.statement = statement_of(saved, &expr, &self.locals);
        work.redefined = self.locals.redefinition(saved, &expr);
        work.candidate = work.redefined.is_none()
            && defines(&saved.input, saved.mode, &expr).is_some()
            && super::parse::not_a_function(&expr, &saved.input, c).is_none();
        work.passed = defines(&saved.input, saved.mode, &expr)
            .filter(|_| work.redefined.is_none() && !fails_as_written(saved, &expr, c))
            .map(|(name, function)| {
                let sequence = sequences::classify(&saved.input, saved.mode, &expr);
                let holds = holding(&expr, &self.locals);
                (name.to_owned(), function, sequence.is_some(), holds)
            });
        work.sliders = used_sliders(saved, &expr, c, &self.locals);
        // Et produkt av to vektorer står med gangetegn: skalarproduktet (T10).
        let vectors = expr
            .free_symbols()
            .into_iter()
            .filter(|name| is_vector_name(name, definitions, c))
            .collect();
        work.latex = setika_expr::with_vectors(vectors, || {
            input_latex(&saved.input, written.as_ref().unwrap_or(&expr), &refs)
        });
        // Et likningssett og en sjekk (`a == 3`, med ≟) vises som formel over svaret.
        work.set = setika_expr::is_equation_set(written.as_ref().unwrap_or(&expr))
            || (is_check(saved) && matches!(expr, Expr::Equation { .. }));
        // Før svar fra tidligere rader settes inn; de er alt på radianform.
        // `Tangentvektor(r, A)` i et punkt på kurven regnes med punktets parameter, som
        // står fri i svaret (B27).
        let seen = Seen { locals: &self.locals, curve: &|name| curve_above(rows, row, c, name) };
        let at_point = tangent_at_point(&expr, rows, row, c, false, &seen);
        let written_as = at_point.as_ref().map_or(&expr, |(written, _)| written);
        let without;
        let definitions = match &at_point {
            Some((_, free)) => {
                let mut all = definitions.clone();
                all.retain(|name, _| !free.contains(name));
                without = all;
                &without
            }
            None => definitions,
        };
        // Vinkelen mellom navngitte vektorer regner motoren eksakt når verdiene står i
        // kallet, i begge vinkelmodi (N3, E113); i gradmodus regnes den så om.
        let written = angles::with_written_vectors(written_as, &|name| {
            let d = definitions.get(name)?;
            let plain = d.params.is_none() && d.sequence.is_none();
            plain.then(|| d.pieces.first().map(|p| p.value.clone()))?
        });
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
        // `$n` får summen slik den står (`Trace::counted`), ellers svaret.
        let values = reference_values(&asked, |i| {
            #[cfg(test)]
            super::compute::ANSWERS_READ.with(|n| n.set(n.get() + 1));
            self.traces.get(i).and_then(|t| t.counted.as_ref().or(t.result.as_ref()))
        });
        let full = values.as_ref().map(|v| graphs_written(&filled(&asked, v), c, definitions));
        let referred =
            |n: usize| n.checked_sub(1).and_then(|i| self.traces.get(i)).map(|t| t.carried.clone());
        let own_hidden: BTreeMap<String, String> = saved
            .sliders
            .iter()
            .filter_map(|s| Some((s.name.clone(), c.get(s.id)?.name.clone())))
            .collect();
        let (now_carried, apart) = carried::of_row(
            &asked,
            saved,
            &own_hidden,
            definitions,
            &self.carried,
            &referred,
            &|n| self.valued.contains_key(n),
        );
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
        // Navnene `$n` setter inn, leses også.
        work.reads.extend(full.iter().flat_map(Expr::free_symbols));
        // En del av en følgedefinisjon vises som den er; leddene regnes ut når de brukes.
        let sequence = full.as_ref().and_then(|e| sequences::classify(&saved.input, saved.mode, e));
        // En ukjent kommando (`Nullpunkter(f)`) regnes heller ikke ut: den ville stått
        // som et ekko med `=` (T2-C-5).
        let already = work
            .redefined
            .as_ref()
            .map(|(name, at)| msg!("cas.alreadyDefined", name = name, row = *at))
            .or_else(|| {
                let own = work.passed.as_ref().map(|(name, ..)| name.as_str());
                unknown_command(&expr, &self.locals, own)
                    .or_else(|| unknown_function(&expr, saved.mode, c, &self.locals))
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
                && can_move(saved, row, &expr, rows, c, &self.locals, references_rows);
        }
        let outcome = match (&wrong_room, &already, &full, &sequence) {
            (Some(message), ..) => Outcome::failed(message.clone()),
            // Ett navn har én definisjon (R-a): raden regnes ikke ut.
            (_, Some(message), _, _) => Outcome::failed(message.clone()),
            (_, _, Some(full), None) if bare_r_squared(full, definitions) => {
                Outcome::failed(msg!("fit.input"))
            }
            (_, _, _, Some(row)) => {
                work.kept_definition = true;
                as_definition(run(CasMode::Keep, row.echo(), c, cas, definitions))
            }
            (_, _, Some(full), None)
                if figure_row(saved, &asked, full, c)
                    && !(answered_by_cas(saved, full, c)
                        && run(saved.mode, full.clone(), c, cas, definitions).error.is_none()) =>
            {
                work.is_figure = true;
                let kept = match size(full) > MAX_NODES {
                    true => Outcome::echo(full.clone()),
                    false => run(CasMode::Keep, full.clone(), c, cas, definitions),
                };
                figure_outcome(
                    saved,
                    full,
                    kept,
                    c,
                    cas,
                    definitions,
                    &mut work.circle,
                    saved.mode == CasMode::Numeric
                        || (form == AnswerForm::Decimal) != saved.flipped,
                )
            }
            (_, _, Some(full), None) => {
                // En uklar rad står som uløst likning til eleven har valgt: den regnes ikke
                // ut mot en tidligere definisjon av samme navn.
                let unasked = unasked_name(&work.interpretation, full);
                // Raden slik eleven skrev den, før linjekommandoer og `$n` er skrevet om
                // til uttrykk (#71). En `$n` som står for et tall eller et rent uttrykk,
                // er som et navn definert som et tall: verdien står slik raden over har
                // den (`k(x) := $1`). Er den avrundet (raden over er tilnærmet), vises
                // definisjonen avrundet som før, med ≈.
                let plain_refs = || {
                    let params: &[String] = match full {
                        Expr::Assign { params: Some(p), .. } => p,
                        _ => &[],
                    };
                    refs.iter().all(|n| {
                        n.checked_sub(1).and_then(|i| self.traces.get(i)).is_some_and(|t| {
                            let value = t.counted.as_ref().or(t.result.as_ref());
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
                let typed = (asked == *full || plain_refs())
                    && setika_expr::parse(&placeholders(&saved.input).0).is_ok_and(|e| {
                        plain_definition(&e, definitions)
                            && !e.free_symbols().iter().any(rounded_name)
                    });
                // `$n` med svarene, så visningen kan trekke sammen fortegnet (#141).
                let referenced = |f: &dyn Fn() -> Outcome| match &values {
                    Some(values) if !values.is_empty() => with_references(&asked, values, f),
                    _ => f(),
                };
                let symbolic = || {
                    let outcome = referenced(&|| {
                        crate::cas::degree_answer::asking(work.angle, || {
                            as_typed(typed, || match unasked {
                                Some(name) => {
                                    let mut without = definitions.clone();
                                    without.remove(name);
                                    run(saved.mode, full.clone(), c, cas, &without)
                                }
                                None => run(saved.mode, full.clone(), c, cas, definitions),
                            })
                        })
                    });
                    // E38 (20): `Bytt($n; a = 0)` utenfor vilkårene i en løsning løser
                    // likningen på nytt med verdien satt inn: `x/(x - a) = 0` med a = 0 gir
                    // `{}`, og `k x = 0` med k = 0 gir alle x. Løsningen viser ikke selv hva
                    // som gjelder da.
                    match solved_again(&asked, &self.traces) {
                        Some(solve)
                            if outcome
                                .error
                                .as_ref()
                                .is_some_and(|e| e.code == "cas.formulaNotValid") =>
                        {
                            let again = run(saved.mode, solve, c, cas, definitions);
                            if again.error.is_none() { again } else { outcome }
                        }
                        _ => outcome,
                    }
                };
                // #124 (eierens valg 2026-12-24): en funksjonsdefinisjon som bygger på en
                // funksjon med radglidere over (D14), viser glidertallene, som med en global
                // glider (D15). Det samme gjør et tall eller et punkt som bygger på den
                // (#142, eierens valg 2026-12-24): `b := f(2)`, `f(2)`, `P := (1, f(1))`.
                // Bare visningen: det raden gir videre, er symbolsk.
                // En rad som ikke er en funksjonsdefinisjon, viser tallene bare når den er
                // et tall eller et punkt av definerte navn, og svaret også er det:
                // `Løs(f(x) = 0)`, `f(x)` og `f(2) + a` (a er et fritt navn, D14) står med
                // navnene for alle verdier av gliderne, og regnes ikke en gang til.
                let function = matches!(full, Expr::Assign { params: Some(_), .. });
                let number = !function
                    && number_or_point(
                        full,
                        &|n| definitions.contains_key(n),
                        &|n| definitions.contains_key(n.trim_end_matches('\'')),
                        false,
                    );
                // #149 (eierens valg 2026-12-24): en kommando som gir et tall eller et punkt
                // (`Integral(f(x); 0, 1)`, `Ekstremalpunkt(f)`), regnes bare med
                // glidertallene. Det symbolske svaret gjelder bare for de fleste verdier
                // (`x = -k/a`), og kommandoen regnes én gang per dragning. Raden viser og
                // gir videre svaret med glidertallene, eller feilen fra det.
                let command = valued_command(full, definitions);
                // #154: a er både glideren i en rad over og et fritt navn her
                // (`f(1) - a`). Er raden et tall eller et punkt med a som navn, og kommer
                // glideren bare fra funksjoner med glidertall, holdes de atskilt ved å regne
                // med tallene: `2 - a`. Ellers gir raden en feil under.
                let mixed = carried::mixed(saved, &work.row_carried, definitions);
                let separable = mixed.is_disjoint(&apart);
                let mixed_number = !mixed.is_empty()
                    && separable
                    && !function
                    && number_or_point(
                        full,
                        &|n| definitions.contains_key(n) || mixed.contains(n),
                        &|n| definitions.contains_key(n.trim_end_matches('\'')),
                        true,
                    );
                // Gliderne i to eierrader kan ha samme navn (`f(x) := a x`, `g(x) := a x^2`):
                // det symbolske svaret slår dem sammen, så `f(1) - g(1)` blir 0 der tallene
                // gir -1 (review S19 F1, F2). Et tall eller et punkt følger derfor regningen
                // med glidertallene: feiler den, viser raden feilen, og feiler bare den
                // symbolske, viser raden tallet. Det raden gir videre, er da tallet. En
                // funksjonsdefinisjon som gir en feil med tallene (`1/f(x)` med a = 0),
                // viser feilen og gir definisjonen videre med glidertallene (D15, #181).
                let scope = values_scope(full, saved, definitions, &self.valued)
                    .filter(|_| unasked.is_none());
                let scoped = scope.is_some();
                let by_values = match &scope {
                    Some((over, hidden)) if command || mixed_number => {
                        work.shown_values = true;
                        work.reads.extend(hidden.iter().cloned());
                        // Raden gir videre det den viser, ikke summen slik den er skrevet
                        // (`Sum(f(n); n, 1, m)`, review S20 F1).
                        work.counted_form = None;
                        // Den frie a-en er ikke glideren (#160).
                        let display = referenced(&|| {
                            crate::cas::degree_answer::asking(work.angle, || {
                                as_typed(typed, || {
                                    with_free_names(&mixed, || {
                                        run(saved.mode, full.clone(), c, cas, over)
                                    })
                                })
                            })
                        });
                        Some(match &work.passed {
                            Some((name, ..)) if display.error.is_none() => {
                                let mut scope = over.clone();
                                let display = define(name, display, &mut scope);
                                work.valued_after =
                                    scope.get(name).cloned().map(|d| (d, hidden.clone()));
                                display
                            }
                            _ => display,
                        })
                    }
                    _ => None,
                };
                // Er raden alt regnet med glidertallene, står det svaret (review S21 F1).
                let by_values_ran = by_values.is_some();
                let outcome = by_values.unwrap_or_else(symbolic);
                // Regnes raden med glidertallene under (et tall, eller en definisjon som
                // står)? Ellers ser kontrollen fra #189 etter om den er udefinert med dem.
                let values_ran =
                    by_values_ran || (scoped && (number || (function && outcome.error.is_none())));
                let outcome = match scope {
                    Some((over, hidden))
                        if !by_values_ran && (number || (function && outcome.error.is_none())) =>
                    {
                        // Raden regnes på nytt når en glider dras, også når visningen ikke
                        // kan bruke tallene nå.
                        work.reads.extend(hidden.iter().cloned());
                        let display = referenced(&|| {
                            crate::cas::degree_answer::asking(work.angle, || {
                                as_typed(typed, || run(saved.mode, full.clone(), c, cas, &over))
                            })
                        });
                        // Bygger tallet på to eiere eller flere, kan det symbolske svaret ha
                        // slått sammen gliderne (`f(1) - g(1)` blir 0): raden gir da videre
                        // det den viser, og `$n` og navnet under følger tallet (review
                        // S19b F1). Med én eier står a bare for den, og svaret er symbolsk.
                        let owners: BTreeSet<&str> = names_in(full)
                            .iter()
                            .map(|n| n.trim_end_matches('\''))
                            .filter_map(|n| self.valued.get_key_value(n).map(|(k, _)| k.as_str()))
                            .collect();
                        let symbolic = outcome.error.is_none() && owners.len() < 2;
                        let shows = display.error.is_none()
                            && (function
                                || display.result.as_ref().is_some_and(|r| {
                                    number_or_point(r, &|_| true, &|_| false, false)
                                }));
                        work.shown_values = shows && !symbolic;
                        work.values_shown = shows;
                        let shown = |display: Outcome, outcome: Outcome| match symbolic {
                            true => Outcome {
                                output: display.output,
                                lines: display.lines,
                                decimal: display.decimal,
                                long: display.long,
                                approximate: display.approximate,
                                exact_behind: display.exact_behind,
                                ..outcome
                            },
                            false => display,
                        };
                        match (&work.passed, shows) {
                            // #181, D15: gir glidertallene en feil (`f(1)/f(1) + t` ved
                            // a = 0), viser også en funksjonsdefinisjon feilen. Radene
                            // under regner funksjonen med glidertallene, som med en global
                            // glider, ikke med den symbolske, der `a/a` er blitt 1.
                            // En a eleven skriver selv, gir feilen fra #154 under.
                            (Some(_), false)
                                if function
                                    && display.error.is_some()
                                    && mixed.is_empty()
                                    && carried::captured(full, &mixed, definitions).is_none() =>
                            {
                                if let Expr::Assign { params, pieces, .. } = full {
                                    let written =
                                        Definition::pieces(params.clone(), pieces.clone());
                                    work.valued_after = Some((written, hidden));
                                    work.valued_failed = true;
                                }
                                display
                            }
                            (_, false) if number && display.error.is_some() => display,
                            (Some((name, ..)), true) => {
                                let mut scope = over;
                                let display = define(name, display, &mut scope);
                                work.valued_after = scope.get(name).cloned().map(|d| (d, hidden));
                                shown(display, outcome)
                            }
                            (None, true) => shown(display, outcome),
                            _ => outcome,
                        }
                    }
                    _ => outcome,
                };
                // #189 (eierens valg 2026-12-25), #190: en rad som står med navnene (D14,
                // D15), er udefinert når glidertallene gjør den udefinert: `f(x)/f(x)` ved
                // a = 0 er 0/0, ikke 1. Et `Bytt` av glideren regnes med verdien eleven
                // valgte, så bare det som står utenfor byttet, regnes med tallene. Bare
                // «ikke definert» gjelder; `f(x)/x` ved a = 0 gir svaret som før, og en
                // annen feil med tallene endrer ikke svaret.
                // Raden med hver glider skrevet som sin skjulte glider, og navnene som
                // holder et uttrykk med glideren (#195).
                let mut distinct: Option<(Expr, Vec<(String, Definition)>)> = None;
                let checked = match outcome.error.is_none()
                    && !values_ran
                    && unasked.is_none()
                    && mixed.is_empty()
                {
                    true => {
                        let all: BTreeSet<String> =
                            self.valued.values().flat_map(|(_, h)| h.iter().cloned()).collect();
                        let mut bases: BTreeSet<&str> = all
                            .iter()
                            .map(|h| h.rsplit_once("_r").map_or(h.as_str(), |(b, _)| b))
                            .collect();
                        bases.extend(work.row_carried.hidden.keys().map(String::as_str));
                        // #193: hvert glidernavn skrives som den skjulte glideren det kom
                        // fra ([`Carried::hidden`]); i `$n` den glideren rad `n` bar.
                        let extra = std::cell::RefCell::new(BTreeSet::new());
                        let hide = |e: &Expr, from: &Carried| {
                            let named = from.unique_hidden();
                            rewrite(e, &|e| match e {
                                Expr::Symbol(name) => named.get(name.as_str()).map(|h| {
                                    extra.borrow_mut().insert((*h).to_owned());
                                    Expr::symbol((*h).to_owned())
                                }),
                                _ => None,
                            })
                        };
                        // #192: et `Bytt` av glideren regnes med svaret sitt, med gliderne
                        // det fortsatt har skrevet som de skjulte. Står det igjen et
                        // glidernavn uten én skjult glider, får byttet et eget navn.
                        // Parametrene til en definisjon skygger for navnene over (#188).
                        let params: &[String] = match full {
                            Expr::Assign { params: Some(p), .. } => p,
                            _ => &[],
                        };
                        let unshadowed;
                        let scope = match params.iter().any(|p| definitions.contains_key(p)) {
                            true => {
                                let mut d = definitions.clone();
                                d.retain(|n, _| !params.contains(n));
                                unshadowed = d;
                                &unshadowed
                            }
                            false => definitions,
                        };
                        let value = |e: &Expr| {
                            let e = values.as_ref().map_or_else(|| e.clone(), |v| filled(e, v));
                            let answer = cas.evaluate(CasMode::Exact, &e, scope).ok()?;
                            // Gliderne selve byttet bærer, ikke hele raden (review S37 F3).
                            let (own, _) = carried::of_row(
                                &e,
                                saved,
                                &own_hidden,
                                definitions,
                                &self.carried,
                                &referred,
                                &|n| self.valued.contains_key(n),
                            );
                            let answer = hide(&answer, &own);
                            // Bare et uttrykk av tall og navn: en likning, liste eller
                            // kommando står ikke inne i en regning.
                            let plain = is_number(&answer, &|_| true, &|_| false, false);
                            let free = answer.free_symbols();
                            (plain && !free.iter().any(|n| bases.contains(n.as_str())))
                                .then_some(answer)
                        };
                        // Bytt-ene regnes i raden slik den er skrevet, før `$n` er satt
                        // inn, så hver `$n` utenfor får sin egen glider.
                        let (e, to) = match outside_substitutes(&asked, &all, definitions, &value) {
                            Some((e, to)) => (e, to),
                            None => (asked.clone(), Vec::new()),
                        };
                        // Review S36 F2: `$2/$2` under `f(x)` har svaret fra rad 2 satt
                        // inn (`a x`), med glidernavnet. Det rad 2 bærer, sier hvilken
                        // glider a er, så den får det skjulte navnet og glidertallet.
                        let e = match &values {
                            Some(v) => {
                                let v: BTreeMap<String, Expr> = v
                                    .iter()
                                    .map(|(k, value)| {
                                        let from = placeholder(k)
                                            .and_then(|n| n.checked_sub(1))
                                            .and_then(|i| self.traces.get(i));
                                        let value = match from {
                                            Some(t) => hide(value, &t.carried),
                                            None => value.clone(),
                                        };
                                        (k.clone(), value)
                                    })
                                    .collect();
                                filled(&e, &v)
                            }
                            None => e,
                        };
                        // Et navn som holder et uttrykk med glideren (`k := f(x)`, så
                        // `k/k`), regnes også med glideren det bærer.
                        let held: Vec<(String, Definition)> = names_in(&e)
                            .iter()
                            .filter(|n| !self.valued.contains_key(*n))
                            .filter_map(|n| {
                                let d = definitions
                                    .get(n)
                                    .filter(|d| d.params.is_none() && d.sequence.is_none())?;
                                let from = self.carried.get(n)?;
                                if from.unique_hidden().is_empty() {
                                    return None;
                                }
                                let pieces = d
                                    .pieces
                                    .iter()
                                    .map(|p| {
                                        Piece::new(
                                            hide(&p.value, from),
                                            p.condition.as_ref().map(|c| hide(c, from)),
                                        )
                                    })
                                    .collect();
                                Some((n.clone(), Definition::pieces(None, pieces)))
                            })
                            .collect();
                        let extra = extra.into_inner();
                        distinct = Some((e.clone(), held.clone()));
                        match values_scope(&e, saved, definitions, &self.valued) {
                            Some((mut over, mut hidden)) => {
                                over.extend(held);
                                hidden.extend(extra);
                                Some((e, to, (over, hidden)))
                            }
                            None if !extra.is_empty() && saved.sliders.is_empty() => {
                                let mut over = definitions.clone();
                                for (name, (d, _)) in &self.valued {
                                    if definitions.contains_key(name) {
                                        over.insert(name.clone(), d.clone());
                                    }
                                }
                                over.extend(held);
                                Some((e, to, (over, extra)))
                            }
                            None => None,
                        }
                    }
                    false => None,
                };
                let outcome = match checked {
                    Some((e, to, (over, hidden))) => {
                        work.reads.extend(hidden.iter().cloned());
                        let display = referenced(&|| {
                            crate::cas::degree_answer::asking(work.angle, || {
                                run(saved.mode, e.clone(), c, cas, &over)
                            })
                        });
                        match display.error {
                            Some(error)
                                if matches!(
                                    error.code.as_str(),
                                    "cas.undefined" | "cas.undefinedAt"
                                ) =>
                            {
                                // Navnet for byttet hører ikke hjemme i feilen.
                                let params = format!("{:?}", error.params);
                                let error: setika_expr::Message =
                                    match to.iter().any(|n| params.contains(n)) {
                                        true => msg!("cas.undefined"),
                                        false => error.into(),
                                    };
                                // Som i #181: radene under som leser funksjonen, gir
                                // feilen.
                                if work.passed.is_some()
                                    && let Expr::Assign { params: Some(p), pieces, .. } = full
                                {
                                    let written =
                                        Definition::pieces(Some(p.clone()), pieces.clone());
                                    work.valued_after = Some((written, hidden));
                                    work.valued_failed = true;
                                    work.symbolic_kept = Some(outcome);
                                }
                                Outcome::failed(error)
                            }
                            _ => outcome,
                        }
                    }
                    None => outcome,
                };
                // Review S20 F2: to eierrader har en glider med samme navn, og raden kan
                // ikke regnes med glidertallene (`Løs(f(1) - g(1) = x)`). Det symbolske
                // svaret slår dem sammen; står navnet ikke igjen i svaret, er tallet ikke
                // sikkert, og raden gir en feil. Et svar med navnet står som før.
                // #193: også når gliderne kommer med `$n` (`$3/$5` under `f(x)` og
                // `g(x)`) eller et navn som holder et uttrykk (`k/m` under `k := f(x)` og
                // `m := g(x)`, review S37 F1). Bare en rad som faktisk er regnet med
                // glidertallene, er sikker.
                let shared = match !(command || values_ran || function) && outcome.error.is_none() {
                    true => shared_slider(&asked, &self.valued, &self.carried, &self.traces),
                    false => Vec::new(),
                };
                let shared: Vec<_> = shared
                    .into_iter()
                    .filter(|(name, ..)| {
                        outcome.result.as_ref().is_some_and(|r| !r.free_symbols().contains(name))
                    })
                    .collect();
                // #195: hver del bruker bare én av gliderne (`$3/$3 + $4/$4`). Regnet med
                // de skjulte gliderne hver for seg står ingen av dem igjen, og svaret er
                // det samme. Bærer én `$n` eller ett navn begge (`f(x) + g(x)`), kan de
                // ikke skilles.
                // Motoren slår opp glidertallene for de skjulte navnene, så de regnes med
                // egne frie navn her, alle navnene som kolliderer på én gang (review S38
                // F1). Inne i et `Bytt` er gliderne alt regnet ut med navnene (review S38
                // F2), så der kan de ikke skilles.
                let hidden: BTreeSet<&String> = shared.iter().flat_map(|(_, _, h)| h).collect();
                let apart_ok = !shared.is_empty()
                    && !shared.iter().any(|(_, inseparable, _)| *inseparable)
                    && distinct.as_ref().is_some_and(|(e, held)| {
                        let free = |n: &str| format!("{n}_skilt");
                        let apart = |e: &Expr| {
                            rewrite(e, &|e| match e {
                                Expr::Symbol(n) if hidden.contains(n) => {
                                    Some(Expr::symbol(free(n)))
                                }
                                _ => None,
                            })
                        };
                        let apart_definition = |d: &Definition| {
                            let pieces = d
                                .pieces
                                .iter()
                                .map(|p| {
                                    Piece::new(apart(&p.value), p.condition.as_ref().map(apart))
                                })
                                .collect();
                            Definition::pieces(d.params.clone(), pieces)
                        };
                        let mut over = definitions.clone();
                        for (n, (d, _)) in &self.valued {
                            if definitions.contains_key(n) {
                                over.insert(n.clone(), apart_definition(d));
                            }
                        }
                        for (n, d) in held {
                            over.insert(n.clone(), apart_definition(d));
                        }
                        let separated: BTreeSet<String> = hidden.iter().map(|h| free(h)).collect();
                        cas.evaluate(CasMode::Exact, &apart(e), &over)
                            .ok()
                            .is_some_and(|r| r.free_symbols().is_disjoint(&separated))
                    });
                let outcome = match shared.first() {
                    Some((name, ..)) if !apart_ok => {
                        Outcome::failed(msg!("cas.sliderNameTwice", name = name))
                    }
                    _ => outcome,
                };
                // #181: raden leser en funksjon som gir en feil med glidertallene
                // (`u(t)`, `Løs(u(x) = 4)` under `u(t) := f(1)/f(1) + t` ved a = 0). Det
                // symbolske svaret har forkortet bort det som er udefinert; raden gir
                // feilen, som med en global glider. Et tall regnes med tallene over.
                let failed = match self.failed_values.is_empty() || outcome.error.is_some() {
                    true => None,
                    false => names_in(full)
                        .iter()
                        .filter(|n| work.passed.as_ref().is_none_or(|(p, ..)| p != *n))
                        // `Bytt(u(3); a = 2)` regnes med verdien eleven valgte (review
                        // S33 F2), men en `u` utenfor byttet gir feilen (#190).
                        .filter(|n| {
                            self.valued.get(n.trim_end_matches('\'')).is_none_or(|(_, hidden)| {
                                outside_substitutes(full, hidden, definitions, &|_| None)
                                    .is_none_or(|(e, _)| names_in(&e).contains(*n))
                            })
                        })
                        .map(|n| n.trim_end_matches('\''))
                        .find_map(|n| self.failed_values.get(n)),
                };
                let outcome = match failed {
                    Some(error) => Outcome::failed(error.clone().into()),
                    _ => outcome,
                };
                // #154: a kan ikke holdes atskilt fra glideren a. En funksjonsdefinisjon
                // (`g(x) := f(x) + a`) står når den viser glidertallene; gir tallene en feil
                // (`a x/f(1)` ved a = 0), ville det symbolske svaret slått a-ene sammen.
                // Radene under som ikke kan regnes med tallene, gir feilen.
                // #158, #159: en parameter eller en definisjon med glidernavnet er alt satt
                // inn for glideren i den symbolske definisjonen, så funksjonen kan ikke stå.
                let captured = carried::captured(full, &mixed, definitions);
                work.row_carried.merged.extend(captured.cloned());
                let apart_shown = (mixed_number
                    || (function && separable && work.values_shown && captured.is_none()))
                    && scoped;
                work.merged = function && apart_shown && !mixed.is_empty();
                let outcome = match captured.or(mixed.first()) {
                    Some(name) if !apart_shown && outcome.error.is_none() => {
                        Outcome::failed(msg!("cas.sliderNameFree", name = name))
                    }
                    _ => outcome,
                };
                let unanswered =
                    outcome.error.as_ref().is_some_and(|e| figure_error(&e.code, full, c))
                        || (outcome.error.is_none()
                            && left_as_written(outcome.result.as_ref(), full));
                let unbuilt = unanswered && saved.object(c).is_none();
                // E165: motoren lot `P := Skjæring(f, g)` stå uregnet, men figuren har
                // punktet: raden svarer med figurens objekt, som når motoren nekter kallet.
                let named =
                    matches!(full, Expr::Assign { params: None, .. }) && intersection_call(full);
                let named_echo = named
                    && outcome.error.is_none()
                    && left_as_written(outcome.result.as_ref(), full)
                    && saved.object(c).is_some();
                // E161: raden eier punkter som ikke har noen verdi nå (grafen er endret, og
                // de skjærer ikke lenger). Raden står uten feil, så punktene kommer tilbake
                // når grafen endres igjen, men sier hvorfor, som en figurrad (E34 (4)).
                let emptied = unanswered
                    && !owns.is_empty()
                    && results(c, owns)
                        .iter()
                        .all(|o| !o.value.is_defined() && !c.is_pending(o.id));
                let filled =
                    outcome.error.is_none() && filled_in(saved, full, outcome.result.as_ref(), c);
                // E157: punktene finnes fra før (`GrafSkjæring(f, g)` over): raden viser dem.
                // E164: også når motoren svarte (`Nullpunkt(f)` to ganger), tegner raden
                // som eier punktene, dem; et øye her kunne ikke lage noen.
                let existing = match saved.object(c).is_none() {
                    true => existing_points(c, rows, row, full),
                    false => Vec::new(),
                };
                work.cannot_draw |= !existing.is_empty();
                let existing = match unbuilt {
                    true => existing,
                    false => Vec::new(),
                };
                // En handling prøves alltid i figuren: motoren kan ha regnet kallet ut som et
                // ekko (`SettVerdi(α, (1, 2))` på en glider), så figurens nei må med (E138 (b)).
                let action = super::sync::is_action(full);
                let refused = match (unbuilt && existing.is_empty()) || emptied || action {
                    true => figure_refusal(c, rows, row, full, &mut self.trial.borrow_mut()),
                    false => None,
                };
                // E138 (c): figuren godtar kallet, men objektet har ingen verdi
                // (`Hjørne(poly, 5)` i en trekant): raden sier det, ikke et stille ekko.
                // Skjæringene får sin merknad under (`crossing_note`).
                let empty_note = match emptied {
                    true => refused.clone().or_else(|| {
                        (!intersection_call(full))
                            .then(|| undefined_figure(full, c, &self.sequential))
                    }),
                    false => None,
                };
                if let Some(message) = empty_note {
                    Outcome { note: Some(message), ..Outcome::echo(full.clone()) }
                } else if let Some(message) = refused.filter(|_| !emptied) {
                    Outcome::failed(message)
                } else if let Some((lines, note)) = crate::cas::names::existing_point_lines(
                    c,
                    cas,
                    &saved.input,
                    &existing,
                    match saved.mode {
                        CasMode::Numeric => true,
                        CasMode::Keep => (form == AnswerForm::Decimal) != saved.flipped,
                        _ => false,
                    },
                ) {
                    // Knappen bytter punktene som i raden som eier dem (D383).
                    let decimal = Some(saved.mode)
                        .filter(|m| !matches!(m, CasMode::Numeric | CasMode::Keep))
                        .and_then(|_| {
                            crate::cas::names::existing_point_lines(
                                c,
                                cas,
                                &saved.input,
                                &existing,
                                true,
                            )
                        })
                        .map(|(decimal, _)| decimal)
                        .filter(|decimal| *decimal != lines);
                    // Punktene følger grafene og utsnittet: raden regnes ut på nytt når de
                    // endres, som raden som eier dem.
                    work.reads.extend(
                        existing.iter().filter_map(|id| c.get(*id)).map(|o| o.name.clone()),
                    );
                    Outcome {
                        output: lines.first().map(|l| l.value.clone()),
                        status: CasStatus::Ok,
                        error: None,
                        lines,
                        decimal,
                        note,
                        ..outcome
                    }
                } else if filled
                    || builds_figure(saved, full, parameter.as_deref(), &outcome, c, &self.locals)
                    || named_echo
                {
                    work.is_figure = true;
                    let kept = run(CasMode::Keep, full.clone(), c, cas, definitions);
                    let approximate = kept.approximate;
                    let mut out = figure_outcome(
                        saved,
                        full,
                        kept,
                        c,
                        cas,
                        definitions,
                        &mut work.circle,
                        saved.mode == CasMode::Numeric
                            || (form == AnswerForm::Decimal) != saved.flipped,
                    );
                    // E132, E138 (g): motoren kunne ikke bruke kallet (`PunktPå(x^2, 1)`):
                    // radene under regner med punktet i figuren (`Tangent(A, f)`). E165:
                    // `P := Skjæring(f, g)` likeså (`P` under er punktet, ikke kallet).
                    // Det eksakte punktet når motoren har gitt hele lista. Ellers punktet i
                    // figuren, med ≈ (#105, [`super::name_value`]): flytter søket det, er
                    // objektet endret, og radene som leser navnet, regnes ut på nytt (E10).
                    // R3 (#174): `N = Nullpunkt(f, 1)` likeså; motoren regner ikke ut
                    // kallet med nummer.
                    let named = named || numbered_point(full, saved, c);
                    let exact = saved.object(c).filter(|_| named).and_then(|o| {
                        let found = crate::cas::points::solutions(c, o, &[o]);
                        let complete = !found.searched && !found.periodic;
                        Some(found.at(o).filter(|_| complete)?.value.clone())
                    });
                    if let Some(point) = exact {
                        out.result = Some(named_value(full, point));
                        out.approximate = approximate;
                    } else if filled
                        && !matches!(full, Expr::Assign { .. })
                        && let Some(point) = saved.object(c).and_then(|o| point_expr(&o.value))
                    {
                        out.approximate |= out.lines.iter().any(|l| l.sign == ResultSign::Approx);
                        out.exact = None;
                        out.result = Some(named_value(full, point));
                    }
                    out
                } else if unbuilt
                    && !written_as_parameter_line(parameter.as_deref(), &outcome)
                    && let Some(name) =
                        unknown_in_echo(full, &outcome, &|n| known_name(n, c, &self.locals))
                {
                    Outcome::failed(msg!("unknownName", name = name))
                } else if defines_by_cases(full, &outcome) {
                    work.kept_definition = true;
                    as_definition(run(CasMode::Keep, full.clone(), c, cas, definitions))
                } else {
                    let outcome = in_degrees(
                        saved,
                        parameter_line_answer(saved, parameter.as_deref(), outcome, c),
                        c,
                    );
                    work.points = PointAnswer::read(full, outcome.result.as_ref(), c.degrees());
                    root_point(saved, full, outcome, c, cas, definitions)
                }
            }
            (_, _, None, None) => Outcome::failed(missing_row(&saved.input, rows)),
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
        // Motorens feil sier ikke at `r` mangler i `Areal(Sirkel(M, r))`.
        let unclear =
            outcome.error.as_ref().is_some_and(|e| FIGURE_ERRORS.contains(&e.code.as_str()));
        if let Some(full) = full.as_ref().filter(|_| unclear || work.is_figure) {
            let missing = |e: &Expr| unknown_number(e, &|n| known_name(n, c, &self.locals), c);
            // `Areal(c)` der `c := Sirkel(M, r)` venter på `r`.
            let waits =
                |n: &String| definitions.get(n).and_then(|d| missing(&d.pieces.first()?.value));
            work.missing_number = missing(full)
                .or_else(|| full.free_symbols().iter().find_map(waits))
                .or_else(|| measure_usage(full, c).filter(|_| work.is_figure));
        }
        let outcome = match work.missing_number.clone().filter(|_| unclear) {
            Some(message) => Outcome::failed(message),
            None => outcome,
        };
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
        let outcome = match &work.passed {
            Some((name, ..)) => {
                self.local_marks.insert(name.clone(), work.figure.clone());
                let outcome = match &sequence {
                    Some(row) => define_sequence(row, outcome, &mut self.sequential),
                    None => {
                        let outcome = define(name, outcome, &mut self.sequential);
                        if let Some(kept) = work.symbolic_kept.take() {
                            define(name, kept, &mut self.sequential);
                        }
                        outcome
                    }
                };
                // `S(n) := Sum(2k; k, 1, n)` huskes som skrevet, så `Løs(S(n) = 110)`
                // kan lese at `n` er et antall ledd (E33). Svaret er det samme.
                if outcome.error.is_none()
                    && sequence.is_none()
                    && let Some(Expr::Assign { params: Some(params), pieces, .. }) =
                        &work.counted_form
                {
                    self.sequential.insert(
                        name.clone(),
                        Definition::pieces(Some(params.clone()), pieces.clone()),
                    );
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
            None => outcome,
        };
        // En celle uten et tall går foran motorens feil, som bare kjenner navnet på listen.
        let without_number = names_in(&expr)
            .iter()
            .filter(|n| work.passed.as_ref().is_none_or(|(p, ..)| p != *n))
            .find_map(|n| self.cell_errors.get(n.trim_end_matches('\'')).cloned());
        let outcome = match without_number.filter(|_| !work.is_figure) {
            Some(message) => Outcome::failed(message),
            None => outcome,
        };
        // #176: et navn som står for noe motoren ikke regner med (`m = Mangekant(…)`,
        // `x(N)` med `N` for alle løsningene): motorens feil sier ikke hva som er galt.
        let outcome = match (&outcome.error, work.is_figure) {
            (Some(error), false) => match name_error(&expr, error, &self.sequential, c) {
                Some(message) => Outcome::failed(message),
                None => outcome,
            },
            (None, false) => match unusable_name(&expr, &self.sequential, c) {
                Some(message) => Outcome::failed(message),
                None => outcome,
            },
            _ => outcome,
        };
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

/// Linjene til en definisjon som står som skrevet: `→` som andre definisjoner, ikke `≟` (E155).
fn as_definition(mut outcome: Outcome) -> Outcome {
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
