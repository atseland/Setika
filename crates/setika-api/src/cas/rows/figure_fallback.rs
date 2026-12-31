//! Raden motoren ikke svarte på, men figuren kan: objektet raden har laget, punktene som finnes fra
//! før, eller hvorfor figuren ikke kan lage noe ([`Walk::or_by_figure`]).

use super::calculate::{Asked, as_definition};
use super::compute::Walk;
use super::corners::undefined_figure;
use super::figure_answer::{
    builds_figure, defines_by_cases, figure_error, figure_outcome, in_degrees, named_value,
    parameter_line_answer, point_expr, written_as_parameter_line,
};
use super::figure_notes::{
    builds, conditional_echo, existing_points, figure_refusal, intersection_call, left_as_written,
    results, unknown_in_echo,
};
use super::parameter_line::ParameterLine;
use super::present::Work;
use super::reading::{known_name, slider_places};
use super::row::Row;
use super::row_points::{filled_in, numbered_point, root_point};
use super::run::{Outcome, run};
use crate::ResultLine;
use crate::ResultSign;
use crate::cas::engine::shown;
use crate::cas::point_answer::PointAnswer;
use crate::result;
use crate::{CasMode, CasStatus};
use setika_expr::Expr;
use setika_expr::msg;
use setika_geo::ObjectId;

/// Linjene, desimaltallene og merknaden til punkter som finnes fra før.
type ExistingLines = (Vec<ResultLine>, Option<Vec<ResultLine>>, Option<setika_expr::Message>);

impl Walk<'_> {
    /// Svaret fra motoren, eller figurens når motoren lot raden stå.
    pub(super) fn or_by_figure(
        &self,
        q: &Asked,
        parameter: Option<&ParameterLine>,
        outcome: Outcome,
        work: &mut Work,
    ) -> Outcome {
        let (rows, c, cas) = (self.rows, self.c, self.cas);
        let Asked { row, saved, full, definitions, .. } = *q;
        // `SkjæringYAkse(Sum(x^k; k, 0, ∞))`: vilkåret `|x| < 1` hører til argumentet, og kallet står
        // uregnet. Raden har da kallet uten vilkåret, og figuren svarer som ellers (#248).
        let outcome = match outcome.result.as_ref().and_then(|e| conditional_echo(e, full)) {
            Some(call) if outcome.error.is_none() => {
                let value = shown(&call);
                Outcome {
                    lines: vec![result::line(ResultSign::Equals, value.clone())],
                    output: Some(value),
                    result: Some(call),
                    decimal: None,
                    ..outcome
                }
            }
            _ => outcome,
        };
        let owns = &self.start.owns[row - 1];
        let unanswered = outcome.error.as_ref().is_some_and(|e| figure_error(&e.code, full, c))
            || (outcome.error.is_none() && left_as_written(outcome.result.as_ref(), full));
        let unbuilt = unanswered && saved.object(c).is_none();
        // E165: motoren lot `P := Skjæring(f, g)` stå uregnet, men figuren har
        // punktet: raden svarer med figurens objekt, som når motoren nekter kallet.
        // Det samme gjelder de andre punktene figuren lager (`Q := SkjæringYAkse(x^2 + 1)`), så `Q` er
        // punktet i radene under også (#248).
        let point = saved
            .object(c)
            .is_some_and(|o| o.kind == setika_geo::ObjectKind::Point && o.value.is_defined());
        let named = matches!(full, Expr::Assign { params: None, .. })
            && (intersection_call(full) || (point && builds(full)));
        let named_echo = named
            && outcome.error.is_none()
            && left_as_written(outcome.result.as_ref(), full)
            && saved.object(c).is_some();
        // E161: raden eier punkter som ikke har noen verdi nå (grafen er endret, og
        // de skjærer ikke lenger). Raden står uten feil, så punktene kommer tilbake
        // når grafen endres igjen, men sier hvorfor, som en figurrad (E34 (4)).
        let emptied = unanswered
            && !owns.is_empty()
            && results(c, owns).iter().all(|o| !o.value.is_defined() && !c.is_pending(o.id));
        let filled = outcome.error.is_none() && filled_in(saved, full, outcome.result.as_ref(), c);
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
                let object = results(c, owns).first().map(|o| o.id);
                (!intersection_call(full))
                    .then(|| undefined_figure(full, object, c, &self.sequential))
            }),
            false => None,
        };
        if let Some(message) = empty_note {
            Outcome { note: Some(message), ..Outcome::echo(full.clone()) }
        } else if let Some(message) = refused.filter(|_| !emptied) {
            Outcome::failed(message)
        } else if let Some((lines, decimal, note)) = self.existing_lines(saved, &existing) {
            // Punktene følger grafene og utsnittet: raden regnes ut på nytt når de endres, som
            // raden som eier dem.
            work.reads.extend(existing.iter().filter_map(|id| c.get(*id)).map(|o| o.name.clone()));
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
            || builds_figure(saved, full, parameter, &outcome, c, &self.locals)
            || named_echo
        {
            work.is_figure = true;
            self.figure_answer(q, filled, named, work)
        } else if unbuilt
            && !written_as_parameter_line(parameter, &outcome)
            && let Some(name) = unknown_in_echo(full, &outcome, &|n| known_name(n, c, &self.locals))
        {
            Outcome::failed(msg!("unknownName", name = name))
        } else if unbuilt
            && outcome.error.is_none()
            && !written_as_parameter_line(parameter, &outcome)
            && !self.waits_for_number(full)
            && let Some(message) = self.names(definitions, |n| n.missing(full))
        {
            Outcome::failed(message)
        } else if defines_by_cases(full, &outcome) {
            work.kept_definition = true;
            as_definition(run(CasMode::Keep, full.clone(), c, cas, definitions))
        } else {
            let outcome = in_degrees(saved, parameter_line_answer(saved, parameter, outcome, c), c);
            work.points = PointAnswer::read(full, outcome.result.as_ref(), c.degrees());
            root_point(saved, full, outcome, c, cas, definitions)
        }
    }

    /// Mangler kallet bare et tall som kan bli en glider (`Kurve(t, t^2, t, 0, s)`, D364)?
    fn waits_for_number(&self, full: &Expr) -> bool {
        let value = full.assigned_value().unwrap_or(full);
        !slider_places(value, &|n| known_name(n, self.c, &self.locals), self.c).is_empty()
    }

    /// Linjene for punktene som finnes fra før, med desimaltallene knappen bytter til, som i raden
    /// som eier dem (D383).
    fn existing_lines(&self, saved: &Row, existing: &[ObjectId]) -> Option<ExistingLines> {
        let lines = |decimal: bool| {
            crate::cas::names::existing_point_lines(
                self.c,
                self.cas,
                &saved.input,
                existing,
                decimal,
            )
        };
        let given = matches!(saved.mode, CasMode::Numeric | CasMode::Keep);
        let (shown, note) = lines(given && self.shows_decimals(saved))?;
        let decimal =
            (!given).then(|| lines(true)).flatten().map(|(d, _)| d).filter(|d| *d != shown);
        Some((shown, decimal, note))
    }

    /// Svaret til raden figuren har laget objektet for, med punktet radene under regner med.
    fn figure_answer(&self, q: &Asked, filled: bool, named: bool, work: &mut Work) -> Outcome {
        let (c, cas) = (self.c, self.cas);
        let Asked { saved, full, definitions, .. } = *q;
        let kept = run(CasMode::Keep, full.clone(), c, cas, definitions);
        let approximate = kept.approximate;
        let decimal = self.shows_decimals(saved);
        let mut out =
            figure_outcome(saved, full, kept, c, cas, definitions, &mut work.circle, decimal);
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
    }
}
