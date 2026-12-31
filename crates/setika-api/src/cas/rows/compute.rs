//! Alle radene regnet ut i rekkefølge (`compute`, `pass`), med deloppgavemerker og poster fra
//! sannsynlighetspanelet. Gjenbruk av forrige gjennomgang ligger i `reuse`, hukommelsen i `memo`.

use super::carried::{self, Carried};
use super::corners::undefined_figure;
use super::curve_points::{Seen, tangent_at_point};
use super::figure_answer::{
    FIGURE_ERRORS, answered_by_cas, builds_figure, conic_answer, defines_by_cases, figure_error,
    figure_outcome, figure_row, in_degrees, name_error, named_conic, named_value,
    parameter_line_answer, point_expr, unusable_name, written_as_parameter_line,
};
use super::figure_notes::{
    crossing_note, existing_points, figure_message, figure_refusal, graphs_written,
    intersection_call, left_as_written, measure_usage, results, slider_of_curve_point,
    unknown_in_echo, used_sliders, wanted_sliders,
};
use super::give_rows::new_points;
use super::locals::{Locals, defines, fails_as_written, holding, is_number_value, unknown_command};
use super::measure::{bare_r_squared, owned_definition, regression_row_named};
use super::parameter_line::with_equations;
use super::parse::{Read, edit_latex, input_latex, parse_row_read};
use super::reading::{
    Statement, is_check, known_name, refusal, statement_of, unasked_name, unknown_function,
    unknown_number,
};
use super::references::{
    MAX_NODES, filled, only_sums, placeholder, placeholders, reference_values, rewrite, size,
};
use super::reuse::{Reuse, Trace, reads_cells, words};
use super::row::Row;
use super::run::{
    Outcome, as_typed, define, define_sequence, plain_definition, plain_expr, run, with_free_names,
    with_references,
};
use super::source::curve_above;
use super::start::Start;
use super::surface::{can_move, is_space_row, names_in, offer_of, room_error};
use super::sync::is_plain_expression;
use crate::ErrorDto;
use crate::ResultSign;
use crate::cas::engine::{self};
use crate::cas::engine::{Definition, Definitions, SymbolicCas};
use crate::cas::point_answer::{PointAnswer, as_calculated, point_command, solution_points};
use crate::cas::sequences;
use crate::format;
use crate::result;
use crate::{CasMode, CasRowDto, CasStatus};
use setika_doc::AnswerForm;
use setika_expr::commands::CasOp;
use setika_expr::commands::{self, Op};
use setika_expr::msg;
use setika_expr::{Expr, Piece};
use setika_geo::angles;
use setika_geo::{Construction, Dimension, ObjectId, ObjectKind};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Alle radene regnet ut i rekkefølge mot dokumentet slik det er nå, med resultatet hver rad gir
/// videre. En rad ser bare oppover (R-b, brukerens valg 2026-12-09, Q10): et navn som ikke er
/// definert over raden, er et fritt symbol i den, selv om det defineres lenger ned. Hvert navn
/// har én definisjon (R-a); en rad som definerer det på nytt, gir feil.
#[expect(clippy::expect_used, reason = "pass uten gjenbruk (None) gir alltid Some")]
pub(super) fn compute(
    rows: &[Row],
    c: &Construction,
    cas: &SymbolicCas,
    form: AnswerForm,
) -> (Vec<CasRowDto>, Vec<Option<Expr>>) {
    let start = Start::new(rows, c);
    let all = pass(rows, c, cas, form, None, &start)
        .expect("uten gjenbruk gir gjennomgangen alltid svar");
    let results = all.traces.iter().map(|t| t.result.clone()).collect();
    (all.dtos.into_iter().map(Arc::unwrap_or_clone).collect(), results)
}

/// Det én gjennomgang av radene ga: svarene, det hver rad gir radene under, og det neste
/// gjennomgang trenger for å bruke radene om igjen ([`Reuse`]).
pub(super) struct Pass {
    /// Radene; en rad som er spilt av, er den samme `Arc` som sist.
    pub(super) dtos: Vec<Arc<CasRowDto>>,
    /// Det hver rad gir radene under (svaret til `$n`, hva den henter fra figuren).
    pub(super) traces: Vec<Arc<Trace>>,
    pub(super) figure_definitions: Definitions,
    pub(super) owned: Arc<Vec<Vec<String>>>,
    /// Hvilke rader som ble regnet ut (ikke spilt av).
    pub(super) redone: Vec<bool>,
    /// Det [`Above`](super::above::Above) husker: det den siste raden og en ny rad under ser,
    /// og den første raden der gjetningen om en `holding`-definisjon ble rettet med svaret (fra
    /// den raden kan `locals_before` lese `navn(` annerledes enn gjennomgangen).
    pub(super) seen: Option<(Locals, Locals, Option<usize>)>,
    /// Følgeobjektene til objektet hver rad viser (`Groups::of`).
    pub(super) companions: Vec<Vec<ObjectId>>,
    /// Navnene radene viser objektet til. En rad som leser et av dem, har det ikke fra figuren.
    pub(super) shown: BTreeSet<String>,
    /// Det noen av radene som ble regnet ut på nytt og viser et objekt, så av radene over, når
    /// gjennomgangen brukte de andre om igjen ([`SEEN_BY_ROWS`]). Navnene i raden
    /// (`names::name_rows`) slipper da å gå gjennom alle radene over den for å finne kilden.
    pub(super) seen_by: Vec<(usize, Locals)>,
}

/// Høyst så mange rader får det de så, med i [`Pass::seen_by`]: hver kopi koster, og når mange
/// rader er regnet ut, går navngivingen gjennom radene likevel.
const SEEN_BY_ROWS: usize = 16;

/// Som [`compute`]. Med `reuse` spilles radene som ikke kan være endret, av fra forrige
/// gjennomgang i stedet for å regnes ut; `None` når det likevel ikke går, og alt må regnes ut.
pub(super) fn pass(
    rows: &[Row],
    c: &Construction,
    cas: &SymbolicCas,
    form: AnswerForm,
    reuse: Option<&Reuse>,
    start: &Start,
) -> Option<Pass> {
    #[cfg(test)]
    if reuse.is_none() {
        FULL_ROWS.set(FULL_ROWS.get() + rows.len());
    }
    cas.make_room(rows.len());
    let mut out = Vec::new();
    let mut traces: Vec<Arc<Trace>> = Vec::new();
    let mut redone: Vec<bool> = Vec::new();
    // Det radene eier og lager, og det første raden ser.
    let mut locals = start.locals.clone();
    if reuse.is_some_and(|r| r.owns_other(&locals.owned)) {
        return None;
    }
    // Det objektene i figuren er definert med, og det raden ser: definisjonene i rekkefølge. Et
    // objekt en rad eier, ses først av radene etter den (R-b).
    // Navnene som kan bety noe annet enn sist: objekter som er endret, og navn radene som regnes
    // ut på nytt, definerer (lagt til underveis).
    let (figure_definitions, mut dirty) = match reuse {
        Some(r) => r.figure_definitions(c),
        None => (engine::definitions(c), BTreeSet::new()),
    };
    let mut sequential: Definitions = figure_definitions
        .iter()
        .filter(|(name, _)| !locals.is_below(name))
        .map(|(name, d)| (name.clone(), d.clone()))
        .collect();
    // Hva et radlokalt navn henter fra figuren. Det hver rad henter (`Trace::marks`), arver en rad
    // som viser til den med `$n`.
    let mut local_marks: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // Objekter radene selv har vist i grafikken; raden er kilden til dem.
    let shown_by_rows: BTreeSet<&str> = rows.iter().filter_map(|r| r.shown_name(c)).collect();
    let shown: BTreeSet<String> = shown_by_rows.iter().map(|n| (*n).to_owned()).collect();
    // Et navn en rad har sluttet eller begynt å vise, er et annet «fra figuren» for radene som
    // leser det.
    if let Some(r) = reuse {
        dirty.extend(r.last.shown.symmetric_difference(&shown).cloned());
    }
    let mut listed_points = BTreeSet::new();
    // #124, #142: funksjonene og tallene med verdiene til radglidere satt inn (D14-gliderne til en
    // rad over), og de skjulte navnene de hviler på. Bare visningen av en funksjonsdefinisjon, et
    // tall eller et punkt under bruker dem; det radene regner med, er symbolsk som før.
    let mut valued: BTreeMap<String, (Definition, BTreeSet<String>)> = BTreeMap::new();
    // Funksjonene under radglidere som gir en feil med glidertallene, med feilen (#181). Raden gir
    // videre det den viser (D15): radene som leser navnet, gir feilen.
    let mut failed_values: BTreeMap<String, ErrorDto> = BTreeMap::new();
    // Objektene som leser en celle i regnearket uten et tall.
    let cell_errors = engine::cells_without_numbers(c);
    // #154: glidernavnene og de frie navnene hver definisjon bærer ([`Carried`]).
    let mut carried: BTreeMap<String, Carried> = BTreeMap::new();
    // Punktene radene over ga eksakt, av dem figuren bare har som flyttall (#205).
    let mut exact_points: BTreeSet<String> = BTreeSet::new();
    let mut trial = None;
    // Første rad hver deloppgavebokstav står i, i denne loggen.
    let mut markers: BTreeMap<char, usize> = BTreeMap::new();
    let mut before_last = None;
    // Den første raden der gjetningen ble rettet ([`Pass::seen`]).
    let mut corrected_from = None;
    let mut seen_by = Vec::new();
    for (index, saved) in rows.iter().enumerate() {
        let row = index + 1;
        if row == rows.len() {
            before_last = Some(locals.clone());
        }
        // Et deloppgavemerke (`b)`) er en overskrift: det tolkes ikke og har ikke svar.
        if let Some(letter) = crate::assignments::subtasks::marker(&saved.input) {
            let first = *markers.entry(letter).or_insert(row);
            locals.pass(row, None);
            out.push(Arc::new(marker_row(row, saved, letter, first)));
            traces.push(Arc::new(Trace::marker(saved)));
            redone.push(false);
            continue;
        }
        let owns: Vec<u64> = start.owns[index].clone();
        if let Some(r) = reuse
            && index < r.last.traces.len()
            && r.clean(index, saved, &owns, &redone, &dirty)
        {
            // Raden leser ingenting som er endret: svaret og det den gir radene under, er det
            // samme som sist.
            let trace = &r.last.traces[index];
            if trace.corrected {
                corrected_from.get_or_insert(row);
            }
            if let Some((name, ..)) = &trace.passed {
                local_marks.insert(name.clone(), trace.marks.clone());
                // Raden er uendret: det den ga sist, gjelder.
                match trace.valued.clone() {
                    Some(v) => valued.insert(name.clone(), v),
                    None => valued.remove(name),
                };
                // Som i utregningen under: glidertall og en feil er en funksjon som feilet med dem.
                match (&trace.valued, &r.last.dtos[index].error) {
                    (Some(_), Some(error)) => failed_values.insert(name.clone(), error.clone()),
                    _ => failed_values.remove(name),
                };
                // Som i utregningen under ([`carries`]).
                match carries(r.last.dtos[index].error.as_ref()) {
                    true => carried.insert(name.clone(), trace.carried.clone()),
                    false => carried.remove(name),
                };
                match &trace.after {
                    Some(definition) => sequential.insert(name.clone(), definition.clone()),
                    None => sequential.remove(name),
                };
            }
            locals.pass(row, trace.passed.as_ref().map(|(n, f, s, h)| (n.as_str(), *f, *s, *h)));
            for name in locals.owned_by(row) {
                if !sequential.contains_key(name)
                    && let Some(d) = owned_definition(c, name, &figure_definitions)
                {
                    sequential.insert(name.clone(), d);
                }
            }
            exact_points.extend(give_exact_points(c, locals.owned_by(row), trace, &mut sequential));
            listed_points.extend(trace.listed.iter().copied());
            out.push(Arc::clone(&r.last.dtos[index]));
            traces.push(Arc::clone(trace));
            redone.push(false);
            continue;
        }
        if reuse.is_some() && saved.shown_id().is_some() && seen_by.len() < SEEN_BY_ROWS {
            seen_by.push((index, locals.clone()));
        }
        // Det raden leser: navnene i teksten, i uttrykket, de motoren slo opp, og objektene
        // svaret bygger på.
        let mut reads = words(&saved.input);
        // Alle navnene motoren slår opp for raden, også i utregninger som ikke blir svaret og
        // navn som ikke var definert: får et av dem en definisjon, kan svaret bli et annet
        // (Codex F4).
        let seen = engine::Seen::start();
        let mut circle = None;
        let mut after = None;
        let mut valued_after = None;
        // Funksjonsdefinisjonen feilet med glidertallene, men gir dem videre (#181).
        let mut valued_failed = false;
        // #190: den symbolske definisjonen til en funksjon som feilet med glidertallene. Den
        // står for radene under som bytter glideren (`Bytt(u(3); a = 2)`); de andre gir feilen.
        let mut symbolic_kept = None;
        // Det svaret bærer (#154), og om raden gir videre det den viser med glidertallene: da bærer
        // svaret ingen glider.
        let mut row_carried = Carried::default();
        // Raden er en funksjonsdefinisjon med glidernavn og frie navn slått sammen i det symbolske
        // svaret (`g(x) := f(x) + a`): navnene bæres videre selv om svaret har mistet dem.
        let mut merged = false;
        let mut shown_values = false;
        // Visningen med glidertallene står (uten feil) i en funksjonsdefinisjon, et tall eller et punkt.
        let mut values_shown = false;
        let mut defined = None;
        let mut equation = false;
        let mut general_solution = false;
        let mut interpretation = None;
        let mut missing_number = None;
        let mut is_figure = false;
        // En definisjon motoren lot stå som skrevet (en rekursiv følge, en `Hvis`): `→`, og knappen
        // står på ✓ uten å kunne byttes (F3, E155).
        let mut kept_definition = false;
        // Løsningene i svaret som punkter (D383).
        let mut points: Option<PointAnswer> = None;
        let mut figure = BTreeSet::new();
        let mut sliders = Vec::new();
        let mut redefined = None;
        let mut statement = None;
        let mut can_check = false;
        let mut passed = None;
        // #48: raden ville definert et navn uten merket `Row::refused` ([`Trace::candidate`]).
        let mut candidate = false;
        // Raden slik den er skrevet, når den har en rekke med bokstav i grensen (E33).
        let mut counted_form: Option<Expr> = None;
        let mut question: Option<Expr> = None;
        // Likningen raden er skrevet som, når den er en linje (D402).
        let mut row_equation: Option<Expr> = None;
        let mut angle = false;
        // Raden slik den er skrevet, til kjeglesnittets svar (T36).
        let mut row_expr: Option<Expr> = None;
        let mut movable = false;
        let definitions = &sequential;
        // Med navnene raden ser; også en rad som gir feil, kan redigeres som matte.
        let edit_latex = edit_latex(&super::references::written(&saved.input), &locals.context);
        let mut derivative = saved.mode == CasMode::Derivative;
        // Et uttrykk uten navn (D344 K1: `(x+2)^2`) har ingen graf å slå på; grensesnittet viser
        // ikke øyet (S2).
        let mut cannot_draw =
            saved.object(c).is_none() && is_plain_expression(saved, row, c, &locals);
        let (latex, set, outcome) = match parse_row_read(saved, row, c, &locals) {
            Ok(Read { expr, refs, choice, written, parameter, note: read_note }) => {
                // `l(x) := Linje(A, B)` regnes som funksjonen linjen er grafen til (E120).
                let line_function =
                    written.clone().filter(|w| matches!(w, Expr::Assign { params: Some(_), .. }));
                if let Expr::Call { name, .. } = &expr {
                    derivative |=
                        commands::named(name).any(|r| matches!(r.op, Op::Cas(CasOp::Derivative)));
                    // Løsningene av en `Løs`-rad uten navn tegnes ikke: øyet ville lage en liste
                    // uten noe i grafikkfeltet, så raden får ikke øye (D344 K1).
                    cannot_draw |= saved.object(c).is_none()
                        && commands::named(name)
                            .any(|r| matches!(r.op, Op::Cas(CasOp::Solve | CasOp::ComplexSolve)));
                }
                reads.extend(names_in(&expr));
                row_expr = Some(expr.clone());
                interpretation = choice;
                let references_rows = !refs.is_empty();
                statement = statement_of(saved, &expr, &locals);
                redefined = locals.redefinition(saved, &expr);
                candidate = redefined.is_none()
                    && defines(&saved.input, saved.mode, &expr).is_some()
                    && super::parse::not_a_function(&expr, &saved.input, c).is_none();
                passed = defines(&saved.input, saved.mode, &expr)
                    .filter(|_| redefined.is_none() && !fails_as_written(saved, &expr, c))
                    .map(|(name, function)| {
                        let sequence = sequences::classify(&saved.input, saved.mode, &expr);
                        let holds = holding(&expr, &locals);
                        (name.to_owned(), function, sequence.is_some(), holds)
                    });
                sliders = used_sliders(saved, &expr, c, &locals);
                // Et produkt av to vektorer står med gangetegn: skalarproduktet (T10).
                let vectors = expr
                    .free_symbols()
                    .into_iter()
                    .filter(|name| is_vector_name(name, definitions, c))
                    .collect();
                let latex = setika_expr::with_vectors(vectors, || {
                    input_latex(&saved.input, written.as_ref().unwrap_or(&expr), &refs)
                });
                // Et likningssett og en sjekk (`a == 3`, med ≟) vises som formel over svaret.
                let set = setika_expr::is_equation_set(written.as_ref().unwrap_or(&expr))
                    || (is_check(saved) && matches!(expr, Expr::Equation { .. }));
                // Før svar fra tidligere rader settes inn; de er alt på radianform.
                // `Tangentvektor(r, A)` i et punkt på kurven regnes med punktets parameter, som
                // står fri i svaret (B27).
                let seen = Seen { locals: &locals, curve: &|name| curve_above(rows, row, c, name) };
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
                angle = c.degrees()
                    && crate::cas::degree_answer::is_angle(&written, &|name| {
                        known_angle(name, &traces, definitions)
                    });
                let asked = if c.degrees() { angles::radian_form(&written) } else { written };
                let asked = regression_row_named(asked, |n| {
                    let trace = traces.get(n.checked_sub(1)?)?;
                    // `RegLin(L)` uten navn får navnet til funksjonen raden laget.
                    let made = || trace.saved.object(c).map(|o| o.name.clone());
                    trace.passed.as_ref().map(|(name, ..)| name.clone()).or_else(made)
                });
                // Likningen en linje over er skrevet som, for navnet og `$n` (D402).
                let asked = with_equations(&asked, c.dimension() == Dimension::Space, &|name| {
                    let named = |t: &&Arc<Trace>| t.passed.as_ref().is_some_and(|p| p.0 == name);
                    let trace = match placeholder(name) {
                        Some(n) => traces.get(n.checked_sub(1)?)?,
                        None => traces.iter().rev().find(named)?,
                    };
                    trace.equation.clone()
                });
                // `$n` får summen slik den står (`Trace::counted`), ellers svaret.
                let values = reference_values(&asked, |i| {
                    #[cfg(test)]
                    ANSWERS_READ.set(ANSWERS_READ.get() + 1);
                    traces.get(i).and_then(|t| t.counted.as_ref().or(t.result.as_ref()))
                });
                let full =
                    values.as_ref().map(|v| graphs_written(&filled(&asked, v), c, definitions));
                let referred = |n: usize| {
                    n.checked_sub(1).and_then(|i| traces.get(i)).map(|t| t.carried.clone())
                };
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
                    &carried,
                    &referred,
                    &|n| valued.contains_key(n),
                );
                row_carried = now_carried;
                counted_form = full.clone().filter(|e| !setika_cas::counted_names(e).is_empty());
                // En likning som løses, lagres med funksjonene satt inn (uforkortet), så `Bytt` i
                // svaret kan sette verdier inn i likningen igjen (E38 (20)).
                question = full
                    .as_ref()
                    .filter(|e| {
                        [CasOp::Solve, CasOp::ComplexSolve]
                            .into_iter()
                            .any(|op| engine::calls(e, op))
                    })
                    .map(|e| engine::inserted(e, definitions));
                // Navnene `$n` setter inn, leses også.
                reads.extend(full.iter().flat_map(Expr::free_symbols));
                // En del av en følgedefinisjon vises som den er; leddene regnes ut når de brukes.
                let sequence =
                    full.as_ref().and_then(|e| sequences::classify(&saved.input, saved.mode, e));
                // En ukjent kommando (`Nullpunkter(f)`) regnes heller ikke ut: den ville stått
                // som et ekko med `=` (T2-C-5).
                let already = redefined
                    .as_ref()
                    .map(|(name, at)| msg!("cas.alreadyDefined", name = name, row = *at))
                    .or_else(|| {
                        let own = passed.as_ref().map(|(name, ..)| name.as_str());
                        unknown_command(&expr, &locals, own)
                            .or_else(|| unknown_function(&expr, saved.mode, c, &locals))
                    })
                    .or_else(|| fixed_argument(&expr, rows, row, c));
                // Raden hører til det andre rommet: den regnes ikke ut, men står med tilbudet om å
                // flytte eller skrive den om (`offer`).
                let wrong_room = room_error(c, saved, &expr, &locals, definitions).or_else(|| {
                    super::references::loses_domain(&asked, |i| {
                        traces.get(i).and_then(|t| t.result.as_ref())
                    })
                    .then(|| msg!("fn.domainNotCarried"))
                });
                if let Some(message) = &wrong_room {
                    // Raden regnes ikke ut, så det er ikke noe valg å ta.
                    interpretation = None;
                    movable = is_space_row(&message.code)
                        && can_move(saved, row, &expr, rows, c, &locals, references_rows);
                }
                let outcome = match (&wrong_room, &already, &full, &sequence) {
                    (Some(message), ..) => Outcome::failed(message.clone()),
                    // Ett navn har én definisjon (R-a): raden regnes ikke ut.
                    (_, Some(message), _, _) => Outcome::failed(message.clone()),
                    (_, _, Some(full), None) if bare_r_squared(full, definitions) => {
                        Outcome::failed(msg!("fit.input"))
                    }
                    (_, _, _, Some(row)) => {
                        kept_definition = true;
                        as_definition(run(CasMode::Keep, row.echo(), c, cas, definitions))
                    }
                    (_, _, Some(full), None)
                        if figure_row(saved, &asked, full, c)
                            && !(answered_by_cas(saved, full, c)
                                && run(saved.mode, full.clone(), c, cas, definitions)
                                    .error
                                    .is_none()) =>
                    {
                        is_figure = true;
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
                            &mut circle,
                            saved.mode == CasMode::Numeric
                                || (form == AnswerForm::Decimal) != saved.flipped,
                        )
                    }
                    (_, _, Some(full), None) => {
                        // En uklar rad står som uløst likning til eleven har valgt: den regnes ikke
                        // ut mot en tidligere definisjon av samme navn.
                        let unasked = unasked_name(&interpretation, full);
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
                                n.checked_sub(1).and_then(|i| traces.get(i)).is_some_and(|t| {
                                    let value = t.counted.as_ref().or(t.result.as_ref());
                                    let value = value.map(|r| match r {
                                        Expr::Assign { pieces, .. } => match pieces.as_slice() {
                                            [only] if only.condition.is_none() => Some(&only.value),
                                            _ => None,
                                        },
                                        other => Some(other),
                                    });
                                    !t.approximate
                                        && value.flatten().is_some_and(|v| {
                                            plain_expr(v, false, params, definitions)
                                        })
                                })
                            })
                        };
                        let rounded_name = |name: &String| {
                            traces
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
                            Some(values) if !values.is_empty() => {
                                with_references(&asked, values, f)
                            }
                            _ => f(),
                        };
                        let symbolic = || {
                            let outcome = referenced(&|| {
                                crate::cas::degree_answer::asking(angle, || {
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
                            match solved_again(&asked, &traces) {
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
                        let mixed = carried::mixed(saved, &row_carried, definitions);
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
                        let scope = values_scope(full, saved, definitions, &valued)
                            .filter(|_| unasked.is_none());
                        let scoped = scope.is_some();
                        let by_values = match &scope {
                            Some((over, hidden)) if command || mixed_number => {
                                shown_values = true;
                                reads.extend(hidden.iter().cloned());
                                // Raden gir videre det den viser, ikke summen slik den er skrevet
                                // (`Sum(f(n); n, 1, m)`, review S20 F1).
                                counted_form = None;
                                // Den frie a-en er ikke glideren (#160).
                                let display = referenced(&|| {
                                    crate::cas::degree_answer::asking(angle, || {
                                        as_typed(typed, || {
                                            with_free_names(&mixed, || {
                                                run(saved.mode, full.clone(), c, cas, over)
                                            })
                                        })
                                    })
                                });
                                Some(match &passed {
                                    Some((name, ..)) if display.error.is_none() => {
                                        let mut scope = over.clone();
                                        let display = define(name, display, &mut scope);
                                        valued_after =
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
                        let values_ran = by_values_ran
                            || (scoped && (number || (function && outcome.error.is_none())));
                        let outcome = match scope {
                            Some((over, hidden))
                                if !by_values_ran
                                    && (number || (function && outcome.error.is_none())) =>
                            {
                                // Raden regnes på nytt når en glider dras, også når visningen ikke
                                // kan bruke tallene nå.
                                reads.extend(hidden.iter().cloned());
                                let display = referenced(&|| {
                                    crate::cas::degree_answer::asking(angle, || {
                                        as_typed(typed, || {
                                            run(saved.mode, full.clone(), c, cas, &over)
                                        })
                                    })
                                });
                                // Bygger tallet på to eiere eller flere, kan det symbolske svaret ha
                                // slått sammen gliderne (`f(1) - g(1)` blir 0): raden gir da videre
                                // det den viser, og `$n` og navnet under følger tallet (review
                                // S19b F1). Med én eier står a bare for den, og svaret er symbolsk.
                                let owners: BTreeSet<&str> = names_in(full)
                                    .iter()
                                    .map(|n| n.trim_end_matches('\''))
                                    .filter_map(|n| {
                                        valued.get_key_value(n).map(|(k, _)| k.as_str())
                                    })
                                    .collect();
                                let symbolic = outcome.error.is_none() && owners.len() < 2;
                                let shows = display.error.is_none()
                                    && (function
                                        || display.result.as_ref().is_some_and(|r| {
                                            number_or_point(r, &|_| true, &|_| false, false)
                                        }));
                                shown_values = shows && !symbolic;
                                values_shown = shows;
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
                                match (&passed, shows) {
                                    // #181, D15: gir glidertallene en feil (`f(1)/f(1) + t` ved
                                    // a = 0), viser også en funksjonsdefinisjon feilen. Radene
                                    // under regner funksjonen med glidertallene, som med en global
                                    // glider, ikke med den symbolske, der `a/a` er blitt 1.
                                    // En a eleven skriver selv, gir feilen fra #154 under.
                                    (Some(_), false)
                                        if function
                                            && display.error.is_some()
                                            && mixed.is_empty()
                                            && carried::captured(full, &mixed, definitions)
                                                .is_none() =>
                                    {
                                        if let Expr::Assign { params, pieces, .. } = full {
                                            let written =
                                                Definition::pieces(params.clone(), pieces.clone());
                                            valued_after = Some((written, hidden));
                                            valued_failed = true;
                                        }
                                        display
                                    }
                                    (_, false) if number && display.error.is_some() => display,
                                    (Some((name, ..)), true) => {
                                        let mut scope = over;
                                        let display = define(name, display, &mut scope);
                                        valued_after =
                                            scope.get(name).cloned().map(|d| (d, hidden));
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
                                    valued.values().flat_map(|(_, h)| h.iter().cloned()).collect();
                                let mut bases: BTreeSet<&str> = all
                                    .iter()
                                    .map(|h| h.rsplit_once("_r").map_or(h.as_str(), |(b, _)| b))
                                    .collect();
                                bases.extend(row_carried.hidden.keys().map(String::as_str));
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
                                let scope = match params.iter().any(|p| definitions.contains_key(p))
                                {
                                    true => {
                                        let mut d = definitions.clone();
                                        d.retain(|n, _| !params.contains(n));
                                        unshadowed = d;
                                        &unshadowed
                                    }
                                    false => definitions,
                                };
                                let value = |e: &Expr| {
                                    let e =
                                        values.as_ref().map_or_else(|| e.clone(), |v| filled(e, v));
                                    let answer = cas.evaluate(CasMode::Exact, &e, scope).ok()?;
                                    // Gliderne selve byttet bærer, ikke hele raden (review S37 F3).
                                    let (own, _) = carried::of_row(
                                        &e,
                                        saved,
                                        &own_hidden,
                                        definitions,
                                        &carried,
                                        &referred,
                                        &|n| valued.contains_key(n),
                                    );
                                    let answer = hide(&answer, &own);
                                    // Bare et uttrykk av tall og navn: en likning, liste eller
                                    // kommando står ikke inne i en regning.
                                    let plain = self::number(&answer, &|_| true, &|_| false, false);
                                    let free = answer.free_symbols();
                                    (plain && !free.iter().any(|n| bases.contains(n.as_str())))
                                        .then_some(answer)
                                };
                                // Bytt-ene regnes i raden slik den er skrevet, før `$n` er satt
                                // inn, så hver `$n` utenfor får sin egen glider.
                                let (e, to) =
                                    match outside_substitutes(&asked, &all, definitions, &value) {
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
                                                    .and_then(|i| traces.get(i));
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
                                    .filter(|n| !valued.contains_key(*n))
                                    .filter_map(|n| {
                                        let d = definitions.get(n).filter(|d| {
                                            d.params.is_none() && d.sequence.is_none()
                                        })?;
                                        let from = carried.get(n)?;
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
                                match values_scope(&e, saved, definitions, &valued) {
                                    Some((mut over, mut hidden)) => {
                                        over.extend(held);
                                        hidden.extend(extra);
                                        Some((e, to, (over, hidden)))
                                    }
                                    None if !extra.is_empty() && saved.sliders.is_empty() => {
                                        let mut over = definitions.clone();
                                        for (name, (d, _)) in &valued {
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
                                reads.extend(hidden.iter().cloned());
                                let display = referenced(&|| {
                                    crate::cas::degree_answer::asking(angle, || {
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
                                        if passed.is_some()
                                            && let Expr::Assign { params: Some(p), pieces, .. } =
                                                full
                                        {
                                            let written =
                                                Definition::pieces(Some(p.clone()), pieces.clone());
                                            valued_after = Some((written, hidden));
                                            valued_failed = true;
                                            symbolic_kept = Some(outcome);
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
                        let shared =
                            match !(command || values_ran || function) && outcome.error.is_none() {
                                true => shared_slider(&asked, &valued, &carried, &traces),
                                false => Vec::new(),
                            };
                        let shared: Vec<_> = shared
                            .into_iter()
                            .filter(|(name, ..)| {
                                outcome
                                    .result
                                    .as_ref()
                                    .is_some_and(|r| !r.free_symbols().contains(name))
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
                        let hidden: BTreeSet<&String> =
                            shared.iter().flat_map(|(_, _, h)| h).collect();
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
                                            Piece::new(
                                                apart(&p.value),
                                                p.condition.as_ref().map(apart),
                                            )
                                        })
                                        .collect();
                                    Definition::pieces(d.params.clone(), pieces)
                                };
                                let mut over = definitions.clone();
                                for (n, (d, _)) in &valued {
                                    if definitions.contains_key(n) {
                                        over.insert(n.clone(), apart_definition(d));
                                    }
                                }
                                for (n, d) in held {
                                    over.insert(n.clone(), apart_definition(d));
                                }
                                let separated: BTreeSet<String> =
                                    hidden.iter().map(|h| free(h)).collect();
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
                        let failed = match failed_values.is_empty() || outcome.error.is_some() {
                            true => None,
                            false => names_in(full)
                                .iter()
                                .filter(|n| passed.as_ref().is_none_or(|(p, ..)| p != *n))
                                // `Bytt(u(3); a = 2)` regnes med verdien eleven valgte (review
                                // S33 F2), men en `u` utenfor byttet gir feilen (#190).
                                .filter(|n| {
                                    valued.get(n.trim_end_matches('\'')).is_none_or(
                                        |(_, hidden)| {
                                            outside_substitutes(full, hidden, definitions, &|_| {
                                                None
                                            })
                                            .is_none_or(|(e, _)| names_in(&e).contains(*n))
                                        },
                                    )
                                })
                                .map(|n| n.trim_end_matches('\''))
                                .find_map(|n| failed_values.get(n)),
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
                        row_carried.merged.extend(captured.cloned());
                        let apart_shown = (mixed_number
                            || (function && separable && values_shown && captured.is_none()))
                            && scoped;
                        merged = function && apart_shown && !mixed.is_empty();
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
                        let named = matches!(full, Expr::Assign { params: None, .. })
                            && intersection_call(full);
                        let named_echo = named
                            && outcome.error.is_none()
                            && left_as_written(outcome.result.as_ref(), full)
                            && saved.object(c).is_some();
                        // E161: raden eier punkter som ikke har noen verdi nå (grafen er endret, og
                        // de skjærer ikke lenger). Raden står uten feil, så punktene kommer tilbake
                        // når grafen endres igjen, men sier hvorfor, som en figurrad (E34 (4)).
                        let emptied = unanswered
                            && !owns.is_empty()
                            && results(c, &owns)
                                .iter()
                                .all(|o| !o.value.is_defined() && !c.is_pending(o.id));
                        let filled = outcome.error.is_none()
                            && filled_in(saved, full, outcome.result.as_ref(), c);
                        // E157: punktene finnes fra før (`GrafSkjæring(f, g)` over): raden viser dem.
                        // E164: også når motoren svarte (`Nullpunkt(f)` to ganger), tegner raden
                        // som eier punktene, dem; et øye her kunne ikke lage noen.
                        let existing = match saved.object(c).is_none() {
                            true => existing_points(c, rows, row, full),
                            false => Vec::new(),
                        };
                        cannot_draw |= !existing.is_empty();
                        let existing = match unbuilt {
                            true => existing,
                            false => Vec::new(),
                        };
                        // En handling prøves alltid i figuren: motoren kan ha regnet kallet ut som et
                        // ekko (`SettVerdi(α, (1, 2))` på en glider), så figurens nei må med (E138 (b)).
                        let action = super::sync::is_action(full);
                        let refused = match (unbuilt && existing.is_empty()) || emptied || action {
                            true => figure_refusal(c, rows, row, full, &mut trial),
                            false => None,
                        };
                        // E138 (c): figuren godtar kallet, men objektet har ingen verdi
                        // (`Hjørne(poly, 5)` i en trekant): raden sier det, ikke et stille ekko.
                        // Skjæringene får sin merknad under (`crossing_note`).
                        let empty_note = match emptied {
                            true => refused.clone().or_else(|| {
                                (!intersection_call(full))
                                    .then(|| undefined_figure(full, c, &sequential))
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
                            reads.extend(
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
                            || builds_figure(
                                saved,
                                full,
                                parameter.as_deref(),
                                &outcome,
                                c,
                                &locals,
                            )
                            || named_echo
                        {
                            is_figure = true;
                            let kept = run(CasMode::Keep, full.clone(), c, cas, definitions);
                            let approximate = kept.approximate;
                            let mut out = figure_outcome(
                                saved,
                                full,
                                kept,
                                c,
                                cas,
                                definitions,
                                &mut circle,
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
                                && let Some(point) =
                                    saved.object(c).and_then(|o| point_expr(&o.value))
                            {
                                out.approximate |=
                                    out.lines.iter().any(|l| l.sign == ResultSign::Approx);
                                out.exact = None;
                                out.result = Some(named_value(full, point));
                            }
                            out
                        } else if unbuilt
                            && !written_as_parameter_line(parameter.as_deref(), &outcome)
                            && let Some(name) =
                                unknown_in_echo(full, &outcome, &|n| known_name(n, c, &locals))
                        {
                            Outcome::failed(msg!("unknownName", name = name))
                        } else if defines_by_cases(full, &outcome) {
                            kept_definition = true;
                            as_definition(run(CasMode::Keep, full.clone(), c, cas, definitions))
                        } else {
                            let outcome = in_degrees(
                                saved,
                                parameter_line_answer(saved, parameter.as_deref(), outcome, c),
                                c,
                            );
                            points = PointAnswer::read(full, outcome.result.as_ref(), c.degrees());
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
                let outcome = match is_figure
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
                let unclear = outcome
                    .error
                    .as_ref()
                    .is_some_and(|e| FIGURE_ERRORS.contains(&e.code.as_str()));
                if let Some(full) = full.as_ref().filter(|_| unclear || is_figure) {
                    let missing = |e: &Expr| unknown_number(e, &|n| known_name(n, c, &locals), c);
                    // `Areal(c)` der `c := Sirkel(M, r)` venter på `r`.
                    let waits = |n: &String| {
                        definitions.get(n).and_then(|d| missing(&d.pieces.first()?.value))
                    };
                    missing_number = missing(full)
                        .or_else(|| full.free_symbols().iter().find_map(waits))
                        .or_else(|| measure_usage(full, c).filter(|_| is_figure));
                }
                let outcome = match missing_number.clone().filter(|_| unclear) {
                    Some(message) => Outcome::failed(message),
                    None => outcome,
                };
                let outcome = match is_figure || kept_definition {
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
                let refused = match (is_figure, &sequence) {
                    (false, None) => refusal(saved, &expr, &statement, &outcome),
                    _ => None,
                };
                // «Sjekk i stedet» bare når regningen gikk: ellers ville sjekken gitt samme feil.
                // `a: 5` har ikke noe `=` knappen kan bytte.
                can_check = refused.is_some()
                    && outcome.error.is_none()
                    && setika_expr::as_check(&saved.input).is_some();
                reads.extend(outcome.used.iter().cloned());
                let outcome = match refused {
                    Some(message) => Outcome::failed(message),
                    None => match slider_of_curve_point(&expr, rows, row, c, &locals) {
                        Some(message) if outcome.error.is_none() => Outcome::failed(message),
                        _ => outcome,
                    },
                };
                if outcome.error.is_none() {
                    for name in &outcome.used {
                        match local_marks.get(name) {
                            Some(inherited) => figure.extend(inherited.iter().cloned()),
                            None if !shown_by_rows.contains(name.as_str()) => {
                                figure.insert(name.clone());
                            }
                            None => {}
                        }
                    }
                    for n in &refs {
                        let inherited =
                            n.checked_sub(1).and_then(|i| traces.get(i)).map(|t| &t.marks);
                        figure.extend(inherited.into_iter().flatten().cloned());
                    }
                }
                // Det radene under får: med glidertallene bærer svaret ingen glider.
                if shown_values {
                    row_carried.clear_sliders();
                }
                // En blandet funksjon står symbolsk med navnene slått sammen: `r(x) := f(x) - a x`
                // gir `0` symbolsk ved `f(x) := a x`, så svaret sier ikke hva den bærer (#158).
                if let Some(result) = outcome.result.as_ref().filter(|_| !merged) {
                    row_carried.keep_in(result);
                }
                let outcome = match &passed {
                    Some((name, ..)) => {
                        local_marks.insert(name.clone(), figure.clone());
                        let outcome = match &sequence {
                            Some(row) => define_sequence(row, outcome, &mut sequential),
                            None => {
                                let outcome = define(name, outcome, &mut sequential);
                                if let Some(kept) = symbolic_kept.take() {
                                    define(name, kept, &mut sequential);
                                }
                                outcome
                            }
                        };
                        // `S(n) := Sum(2k; k, 1, n)` huskes som skrevet, så `Løs(S(n) = 110)`
                        // kan lese at `n` er et antall ledd (E33). Svaret er det samme.
                        if outcome.error.is_none()
                            && sequence.is_none()
                            && let Some(Expr::Assign { params: Some(params), pieces, .. }) =
                                &counted_form
                        {
                            sequential.insert(
                                name.clone(),
                                Definition::pieces(Some(params.clone()), pieces.clone()),
                            );
                        }
                        // Figuren leser cellene (`liste := {B2, B3}`, `f(x) := B3*x`), så radene
                        // under får tallene i dem.
                        if c.find(name).and_then(|id| c.get(id)).is_some_and(reads_cells)
                            && let Some(definition) = sequential.remove(name)
                            && let Some(definition) = engine::with_cells(definition, c)
                        {
                            sequential.insert(name.clone(), definition);
                        }
                        after = sequential.get(name).cloned();
                        match carries(outcome.error.as_ref()) {
                            true => carried.insert(name.clone(), row_carried.clone()),
                            false => carried.remove(name),
                        };
                        match valued_after.take().or_else(|| {
                            // Bygger raden selv på en funksjon med radglidere over
                            // (`g(x) := f(x) + a` med hver sin `a`), står begge a-ene med
                            // samme navn i definisjonen: svaret under står symbolsk (review F5).
                            let chained = reads.iter().any(|n| {
                                n != name && valued.contains_key(n.trim_end_matches('\''))
                            });
                            (!chained).then(|| owner_values(saved, after.as_ref(), c)).flatten()
                        }) {
                            Some(v) if outcome.error.is_none() || valued_failed => {
                                valued.insert(name.clone(), v)
                            }
                            _ => valued.remove(name),
                        };
                        match (valued_failed, &outcome.error) {
                            (true, Some(error)) => {
                                failed_values.insert(name.clone(), error.clone())
                            }
                            _ => failed_values.remove(name),
                        };
                        defined = outcome.error.is_none().then(|| name.clone());
                        outcome
                    }
                    None => outcome,
                };
                // En celle uten et tall går foran motorens feil, som bare kjenner navnet på listen.
                let without_number = names_in(&expr)
                    .iter()
                    .filter(|n| passed.as_ref().is_none_or(|(p, ..)| p != *n))
                    .find_map(|n| cell_errors.get(n.trim_end_matches('\'')).cloned());
                let outcome = match without_number.filter(|_| !is_figure) {
                    Some(message) => Outcome::failed(message),
                    None => outcome,
                };
                // #176: et navn som står for noe motoren ikke regner med (`m = Mangekant(…)`,
                // `x(N)` med `N` for alle løsningene): motorens feil sier ikke hva som er galt.
                let outcome = match (&outcome.error, is_figure) {
                    (Some(error), false) => match name_error(&expr, error, &sequential, c) {
                        Some(message) => Outcome::failed(message),
                        None => outcome,
                    },
                    (None, false) => match unusable_name(&expr, &sequential, c) {
                        Some(message) => Outcome::failed(message),
                        None => outcome,
                    },
                    _ => outcome,
                };
                // `f(x) = 2` med f definert over raden er en likning i x; raden sier hvor f er
                // definert. (`a = 5` med a definert er nektet og alt en feil.)
                let outcome = match (&statement, outcome.error.is_none()) {
                    (Some(Statement { name, row: at, .. }), true) => Outcome {
                        note: Some(msg!("cas.definedAbove", name = name, row = *at)),
                        ..outcome
                    },
                    _ => outcome,
                };
                let outcome = match &full {
                    Some(full) if outcome.error.is_none() && outcome.note.is_none() => {
                        match crossing_note(c, full, &owns, is_figure) {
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
                row_equation = parameter.and_then(|p| p.equation);
                // En sjekk som er avgjort (`a == 3` gir usann), er ingen likning å løse: ingen lapp.
                equation = outcome.error.is_none()
                    && outcome.boolean.is_none()
                    && crate::solve_note::unsolved(saved.mode, &expr);
                // Den generelle løsningen av en differensiallikning har konstantene `C_1`, `C_2`
                // og ingen graf: raden får ikke øye, og merknaden ber om en startverdi (E40 (9),
                // PLs valg). Konstantene får ikke glidere.
                general_solution = outcome.error.is_none()
                    && crate::solve_note::operation(&expr) == Some(CasOp::Ode)
                    && outcome.result.as_ref().is_some_and(has_integration_constant);
                let outcome = match general_solution && outcome.note.is_none() {
                    true => Outcome { note: Some(msg!("cas.ode.general")), ..outcome },
                    false => outcome,
                };
                (latex, set, outcome)
            }
            Err(e) => (String::new(), false, Outcome::failed(e.error)),
        };
        // Gjetningen fra teksten rettes med svaret: et tall fra `$n` eller en kommando
        // (`s := Sum(…)`) er et produkt i `s(2)`, som på main.
        let mut row_corrected = false;
        if let Some((_, _, _, holds)) = &mut passed
            && let Some(definition) = &after
            && definition.params.is_none()
            && let [piece] = definition.pieces.as_slice()
            && piece.condition.is_none()
            && is_number_value(&piece.value)
        {
            row_corrected = *holds;
            *holds = false;
        }
        if row_corrected {
            corrected_from.get_or_insert(row);
        }
        locals.pass(
            row,
            passed
                .as_ref()
                .map(|(name, function, seq, holds)| (name.as_str(), *function, *seq, *holds)),
        );
        // Objektene raden eier, ses av radene under (R-b).
        for name in locals.owned_by(row) {
            if !sequential.contains_key(name)
                && let Some(d) = owned_definition(c, name, &figure_definitions)
            {
                sequential.insert(name.clone(), d);
            }
        }
        let tried = match outcome.error.is_none() {
            true => {
                // Nederste rad: det den ser av radene over, er kjent, så prøven tolker dem ikke
                // på nytt.
                let above = before_last
                    .as_ref()
                    .filter(|_| row == rows.len())
                    .map(|before: &Locals| (before, &locals, corrected_from));
                wanted_sliders(c, rows, row, &locals, above, &mut trial)
            }
            false => None,
        };
        // For en vist rad prøves tilbudet ved å redigere objektet hennes (`Trace::tried`).
        let trial_run = tried.is_some() && saved.object(c).is_some();
        let undefined_names = tried.unwrap_or_default();
        // En figurrad uten svar der gliderne ikke hjelper (`2A` med ukjent `A`), sier hva som mangler.
        let silent = is_figure
            && undefined_names.is_empty()
            && outcome.error.is_none()
            && outcome.note.is_none()
            && outcome.lines.is_empty()
            && saved.object(c).is_none();
        let outcome = match missing_number.filter(|_| silent) {
            Some(message) => Outcome::failed(message),
            None => outcome,
        };
        // Raden er vist når objektet er synlig. Et objekt andre bygger på, står skjult og hører
        // til raden når eleven skjuler den (#126), som en funksjon.
        let shown = saved.object(c).is_some_and(|o| o.style.visible);
        // Et objekt raden har, også skjult, står med øyet; en skjult funksjon kan vises som en
        // vannrett graf.
        let has_object =
            saved.object(c).is_some_and(|o| o.style.visible || o.kind != ObjectKind::Function);
        // En konstant derivert kan vises som en vannrett graf i planet.
        let number_only = !(derivative && c.dimension() == Dimension::Plane)
            && outcome.error.is_none()
            && outcome.boolean.is_none()
            && defined.is_none()
            && !has_object
            && !is_figure
            && outcome.result.as_ref().is_some_and(|r| {
                !result::is_statement(r)
                    && r.free_symbols().is_empty()
                    && setika_expr::eval_f64(r, &setika_expr::EmptyEnv).is_ok()
            });
        let no_graph = number_only || (outcome.error.is_none() && cannot_draw);
        // `c` etter `c := Sirkel(…)` eller `c: (x - 1)^2 + (y - 2)^2 = 9` viser den samme likningen.
        let named = match &row_expr {
            Some(Expr::Symbol(name))
                if saved.mode == CasMode::Exact
                    && !is_figure
                    && outcome.error.is_none()
                    && matches!(outcome.result, Some(Expr::Equation { .. })) =>
            {
                let decimal = (form == AnswerForm::Decimal) != saved.flipped;
                named_conic(name, c, cas, &sequential, decimal)
            }
            _ => None,
        };
        let named = named.map(|(equation, sign, expr)| {
            circle = expr;
            (equation, sign)
        });
        // Navnet beholder konstruksjonen, mens $n og #n får likningen.
        let result = circle.or(outcome.result);
        // `$1` etter `Sum(2k; k, 1, n)` gir summen slik den står, så `Løs($1 = 110)` kan lese
        // at `n` er et antall ledd (E33). Bare i vanlig utregning, der svaret er summens verdi;
        // et verktøy som `Deriver` har endret verdien. `#n` kopierer fortsatt svaret (`result`).
        let counted = match &counted_form {
            Some(written)
                if saved.mode == CasMode::Exact
                    && passed.is_none()
                    && outcome.error.is_none()
                    && result.is_some()
                    && only_sums(written) =>
            {
                Some(written.clone())
            }
            _ => None,
        };
        let conic = match outcome.error {
            None => named
                .or_else(|| row_expr.as_ref().and_then(|e| conic_answer(saved, e, c, is_figure))),
            Some(_) => None,
        };
        // Motoren har regnet eksakt; svarformen avgjør bare hvilke linjer som vises.
        let alternate = outcome.decimal.is_some() && conic.is_none();
        let (marked, refs) = placeholders(&saved.input);
        // `$n` alene viser svaret i samme form som rad n viser det, begge veier (T5). `$n` i et
        // uttrykk til en rad som er satt til desimaltall, viser også desimaltall. Bare visningen;
        // `result` er fortsatt det eksakte svaret.
        let above = |n: usize| n.checked_sub(1).and_then(|i| traces.get(i)).map(Arc::as_ref);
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
        let shown_as_decimal = showing_decimal || (is_figure && outcome.exact_behind);
        let mut lines = outcome.lines;
        let mut output = outcome.output;
        if let Some(decimal) = outcome.decimal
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
                equation = crate::ValueDto {
                    text: format!("{}: {}", object.name, equation.text),
                    latex: format!("{}{}", &shown.latex[..at + r"\colon\ ".len()], equation.latex),
                };
            }
            // Bare det som vises; `$n` bruker fortsatt det motoren regnet (`result`).
            lines = vec![result::line(sign, equation.clone())];
            output = Some(equation);
        }
        let from_figure = figure_message(c, cas, &figure);
        let offer = offer_of(outcome.error.as_ref(), movable);
        let mut listed = Vec::new();
        let new_points = new_points(c, saved, &shown_by_rows, &mut listed_points, &mut listed);
        reads.extend(figure.iter().cloned());
        reads.extend(seen.finish());

        let built_on_inexact = refs
            .iter()
            .any(|n| n.checked_sub(1).and_then(|i| traces.get(i)).is_some_and(|t| t.inexact))
            || outcome
                .used
                .iter()
                .any(|name| given_by_row(&traces, name).is_some_and(|t| t.inexact))
            || outcome.used.iter().filter(|name| !exact_points.contains(*name)).any(|name| {
                c.find(name).is_some_and(|id| super::measure::found_numerically(c, id))
                    // Et figurnavn med tilnærmet lengde eller likning (#176). En linje en rad har
                    // gitt videre, er merket i raden (`t = Tangent(1, f)` er eksakt).
                    || super::name_is_approximate(c, name, given_by_row(&traces, name).is_some())
            });
        let approximate = outcome.approximate || built_on_inexact;
        let inexact = built_on_inexact || outcome.approximate && outcome.exact.is_none();
        // Numerisk modus gir det eksakte svaret videre og merkes ikke; der er et heltall eksakt.
        if approximate {
            super::run::approximated(&mut lines);
        }
        // Løsningene til navngivingen, som setter punktene i stedet for svarlinja (D383).
        let points = points.filter(|_| outcome.error.is_none()).map(|answer| {
            let searched = outcome.note.as_ref().is_some_and(|n| n.code == "cas.searchedPoints");
            Arc::new(answer.found(approximate, searched))
        });
        // Punktene i en rad uten eget svar i to former (`Skjæring(f, g)`) bytter form i
        // navngivingen, og `$n` følger dem (T5).
        let points_as_decimals = !alternate
            && saved.mode != CasMode::Keep
            && saved.object(c).is_some_and(|o| o.value.as_point().is_some())
            && (form == AnswerForm::Decimal) != saved.flipped;
        let trace = Trace {
            approximate,
            inexact,
            angle,
            set_to_decimal: saved.mode == CasMode::Numeric || set_to_decimal || points_as_decimals,
            long_exact,
            saved: saved.clone(),
            result,
            points,
            question,
            counted,
            equation: row_equation,
            marks: figure,
            valued: passed.as_ref().and_then(|(name, ..)| valued.get(name)).cloned(),
            carried: row_carried,
            passed: passed.clone(),
            candidate,
            after,
            listed,
            reads,
            refs,
            corrected: row_corrected,
            tried: trial_run,
        };
        if let Some(r) = reuse {
            // Raden er regnet ut på nytt. Gir den radene under noe annet enn navnene, numrene og
            // punktene den ga sist, kan de ikke brukes om igjen.
            // Under den nederste raden er det ingen.
            if r.last.inserted.contains(&index) {
                // En rad som er satt inn, gir radene under det den skriver og definerer; punktene
                // den nevner først, ville flyttet dem fra radene under.
                if !trace.listed.is_empty() {
                    return None;
                }
                // Ordene som er navn: et kommandonavn (`Strekning`) betyr det samme som før.
                dirty.extend(
                    words(&saved.input)
                        .into_iter()
                        .filter(|w| locals.contains_key(w) || c.find(w).is_some()),
                );
            } else if index + 1 < rows.len()
                && r.last.traces.get(index).is_some_and(|before| !before.same_for_others(&trace))
            {
                return None;
            }
            if let Some((name, ..)) = &passed {
                dirty.insert(name.clone());
            }
            // Punktene raden eier, kan ha blitt eksakte eller sluttet å være det uten å flytte seg.
            if r.last.traces.get(index).is_none_or(|before| before.points != trace.points) {
                dirty.extend(locals.owned_by(row).iter().cloned());
            }
            if let Some((name, ..)) = r.last.traces.get(index).and_then(|t| t.passed.as_ref()) {
                dirty.insert(name.clone());
            }
        }
        exact_points.extend(give_exact_points(c, locals.owned_by(row), &trace, &mut sequential));
        traces.push(Arc::new(trace));
        redone.push(true);
        let defined_in =
            redefined.as_ref().map(|(_, at)| *at).or(statement.as_ref().map(|s| s.row));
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
            input_display: set.then(|| latex.clone()),
            input_latex: edit_latex,
            input_view_latex: latex,
            output,
            result: lines,
            alternate,
            showing_decimal: shown_as_decimal,
            long,
            decimal_by_default,
            form: None,
            boolean: outcome.boolean,
            status: outcome.status,
            shown,
            no_graph,
            general_solution,
            defines: defined,
            equation,
            interpretation,
            decimal_suggestion,
            pair_decimal: pair_decimal.flatten(),
            scientific_note: format::scientific_note(&saved.input),
            correction: outcome
                .error
                .as_ref()
                .and_then(|e| super::parse::correction(&saved.input, e)),
            error: outcome.error,
            note: outcome.note.map(Into::into),
            from_figure,
            new_points,
            figure: is_figure,
            object: saved.object(c).map(|o| o.id.0),
            owns,
            sliders,
            row_sliders: Vec::new(),
            undefined_names,
            defined_in,
            can_check,
            offer,
            subtask: None,
        };
        dto.form = match kept_definition && dto.error.is_none() {
            true => Some(super::form::kept_by_engine()),
            false => super::form::of_row(&dto, approximate),
        };
        out.push(Arc::new(dto));
    }
    let owned = locals.owned.clone();
    let seen = before_last.map(|before| (before, locals, corrected_from));
    let companions = start.companions.clone();
    Some(Pass {
        seen,
        companions,
        shown,
        dtos: out,
        figure_definitions,
        owned,
        redone,
        traces,
        seen_by,
    })
}

/// Raden for deloppgavemerket `letter` på rad `row`; `first` er raden bokstaven først står i
/// loggen. Står den alt over, får raden en melding (P3), men den er ingen feilrad.
fn marker_row(row: usize, saved: &Row, letter: char, first: usize) -> CasRowDto {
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

// Svarene radene over slo opp for `$n`, så en test kan se at en rad ikke kopierer alle svarene
// over seg (ytelse.md, post 1).
#[cfg(test)]
thread_local!(pub(crate) static ANSWERS_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

// Radene som ble regnet ut i gjennomganger uten gjenbruk, så en test kan se at en endring ikke
// regner ut alle.
#[cfg(test)]
thread_local!(pub(crate) static FULL_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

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

/// E132, E138 (g): raden lager et punkt med verdi, og motoren lot kallet stå med verdien av et
/// figurobjekt i stedet for navnet: lengden av et linjestykke (siden `c` i en mangekant, så
/// `PunktPå(c, 1)` blir `PunktPå(4, 1)`) eller uttrykket til en funksjon (`PunktPå(f, 1)` blir
/// `PunktPå(x^2, 1)`). Punktet i figuren er svaret. Grafpunktene (`Skjæring(f, g, 1)`) har sin
/// egen vei i navngivingen.
fn filled_in(saved: &Row, full: &Expr, result: Option<&Expr>, c: &Construction) -> bool {
    let call = |e: &Expr| match e.assigned_value().unwrap_or(e) {
        Expr::Call { name, args } => Some((name.clone(), args.clone())),
        _ => None,
    };
    let (Some((written, before)), Some((answered, after))) = (call(full), result.and_then(call))
    else {
        return false;
    };
    let replaced = before.len() == after.len()
        && before.iter().zip(&after).any(|(b, a)| match b {
            Expr::Symbol(name) if a != b => {
                c.find(name).and_then(|id| c.get(id)).is_some_and(|o| {
                    matches!(o.kind, ObjectKind::Segment | ObjectKind::Arc | ObjectKind::Function)
                })
            }
            _ => false,
        });
    written == answered
        && replaced
        && saved.object(c).is_some_and(|o| {
            matches!(o.kind, ObjectKind::Point | ObjectKind::Point3)
                && o.value.is_defined()
                && c.graph_point_siblings(o.id).is_empty()
        })
}

/// Gi radene under de eksakte punktene raden viste for objektene den eier (`owned`), i stedet for
/// figurens flyttall, og si hvilke navn det gjelder (#205). Navnet raden selv definerer, har punktet
/// fra før ([`root_point`]).
fn give_exact_points(
    c: &Construction,
    owned: &[String],
    trace: &Trace,
    sequential: &mut Definitions,
) -> Vec<String> {
    let Some(answer) = &trace.points else { return Vec::new() };
    let objects: Vec<_> = owned.iter().filter_map(|n| c.get(c.find(n)?)).collect();
    let mut names = Vec::new();
    for (id, point) in answer.exact_points(&objects) {
        let Some(object) = c.get(id) else { continue };
        let definition = Definition::plain(None, point);
        let own = trace.passed.as_ref().is_some_and(|(name, ..)| *name == object.name);
        if own {
            // Viser ikke raden punktet (det er skjult), står navnet for hele svaret.
            if sequential.get(&object.name) != Some(&definition) {
                continue;
            }
        } else {
            sequential.insert(object.name.clone(), definition);
        }
        names.push(object.name.clone());
    }
    names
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

/// Den siste raden over som gir navnet `name` videre.
fn given_by_row<'t>(traces: &'t [Arc<Trace>], name: &str) -> Option<&'t Trace> {
    traces
        .iter()
        .rev()
        .map(AsRef::as_ref)
        .find(|t| t.passed.as_ref().is_some_and(|(given, ..)| given == name))
}

/// Kan rad `row` (fra 1) lage et objekt? Prøves på en kopi av figuren, så en skjult rad
/// (`Retningsfelt(1)` uten øye) er gyldig som en vist (#99).
/// Feilen for en figurrad når figuren avviser argumentene: et tall der den trenger et punkt, eller
/// omvendt. Skrivemåten der registeret har den (D52), ellers figurens egen forklaring. Prøves på
/// en kopi av figuren. Et navn som mangler (glider, D364), og et kall figuren godtar, gir `None`.
fn refused_arguments(
    expr: &Expr,
    rows: &[Row],
    row: usize,
    c: &Construction,
) -> Option<setika_expr::Message> {
    use setika_geo::GeoError as G;
    let call = match expr {
        Expr::Assign { params: None, .. } => expr.assigned_value().unwrap_or(expr),
        other => other,
    };
    let Expr::Call { name, args } = call else { return None };
    let source = super::source::graphics_source(rows, row, c).ok()?;
    let error = c.clone().input_with(source, setika_geo::Sliders::Reject).err()?;
    if !matches!(
        error,
        G::InvalidDefinition(_)
            | G::InvalidExpression(_)
            | G::WrongType { .. }
            | G::Arguments { .. }
            | G::UnknownFunction(_)
    ) {
        return None;
    }
    let usage = commands::usage(name, args.len());
    Some(match usage.is("cas.usageHelp") || is_fixed_argument(&error) {
        true => error.message(),
        false => usage,
    })
}

/// #185: et tall fra figuren (en glider) på en plass i en figurkommando som ikke kan følge det
/// (`Skjæring(f, g, n)`, `RegulærMangekant(A, B, n)`, nummeret på en tangent, grensene i et søk)
/// gir figurens feil, ikke et ekko fra CAS. Prøves bare når et argument nevner et tall i figuren.
fn fixed_argument(
    expr: &Expr,
    rows: &[Row],
    row: usize,
    c: &Construction,
) -> Option<setika_expr::Message> {
    let call = match expr {
        Expr::Assign { params: None, .. } => expr.assigned_value().unwrap_or(expr),
        other => other,
    };
    let Expr::Call { name, args } = call else { return None };
    let number = |name: &String| {
        c.find(name)
            .and_then(|id| c.get(id))
            .is_some_and(|o| matches!(o.kind, ObjectKind::Number | ObjectKind::Angle))
    };
    // Bare en figurkommando med en fast tallplass der argumentet nevner et tall i figuren; ellers
    // kopieres ikke figuren (hver CAS-rad med en glider regnes på nytt mens den dras).
    use commands::Param;
    let fixed = |i: usize| {
        commands::named(name).filter(|r| r.arity.accepts(args.len())).any(|r| match r.op {
            Op::Construction { tag, params } => {
                matches!(params.get(i), Some(Param::Index | Param::Count | Param::Number))
                    && !commands::follows_number(tag, i)
            }
            _ => false,
        })
    };
    if !args.iter().enumerate().any(|(i, a)| fixed(i) && a.free_symbols().iter().any(number)) {
        return None;
    }
    // Motoren regner selv ut `Tangent((5, 5), c, n)`, med punktet skrevet inn, der figuren bare tar
    // et punkt som finnes: nummeret er like fast der (#197).
    if engine::calls(call, CasOp::Tangent) {
        return Some(setika_geo::GeoError::InvalidDefinition(msg!("geo.argumentFixed")).message());
    }
    let source = super::source::graphics_source(rows, row, c).ok()?;
    let error = c.clone().input_with(source, setika_geo::Sliders::Reject).err()?;
    is_fixed_argument(&error).then(|| error.message())
}

fn is_fixed_argument(error: &setika_geo::GeoError) -> bool {
    matches!(error, setika_geo::GeoError::InvalidDefinition(m) if m.is("geo.argumentFixed"))
}

fn makes_object(rows: &[Row], row: usize, c: &Construction) -> bool {
    super::source::graphics_source(rows, row, c)
        .is_ok_and(|expr| c.clone().input_with(expr, setika_geo::Sliders::Reject).is_ok())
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

/// Funksjonen rad `saved` definerer med egne glidere (D14), med de skjulte glidernavnene satt inn
/// for navnene raden skriver, så motoren slår opp verdiene (#124), og de skjulte navnene. Bygget
/// på det raden definerer nå (`after`), ikke på figuren: grafen kan stå igjen med en eldre
/// definisjon mens raden venter på en ny glider, eller være borte når raden er skjult (review F1,
/// F2).
/// Bærer navnet en rad definerer, noe videre etter feilen `error`? Et navn raden ikke definerer,
/// bærer ingenting. Men gir raden `cas.sliderNameFree` (`h(a) := f(a) + a`, #158), ser radene under
/// fortsatt objektet raden eier, med navnene slått sammen: de bærer glideren og det frie navnet, så
/// hver rad som leser navnet, gir samme feil.
fn carries(error: Option<&ErrorDto>) -> bool {
    error.is_none_or(|e| e.code == "cas.sliderNameFree")
}

fn owner_values(
    saved: &Row,
    after: Option<&Definition>,
    c: &Construction,
) -> Option<(Definition, BTreeSet<String>)> {
    let definition = after.filter(|d| d.params.is_some() && d.sequence.is_none())?;
    let params = definition.params.as_deref().unwrap_or_default();
    let named: BTreeMap<&str, &str> = saved
        .sliders
        .iter()
        .filter(|s| !params.contains(&s.name))
        .filter_map(|s| Some((s.name.as_str(), c.get(s.id)?.name.as_str())))
        .collect();
    if named.is_empty() {
        return None;
    }
    let hidden = |e: &Expr| {
        rewrite(e, &|e| match e {
            Expr::Symbol(name) => named.get(name.as_str()).map(|h| Expr::symbol((*h).to_owned())),
            _ => None,
        })
    };
    let pieces = definition
        .pieces
        .iter()
        .map(|p| Piece::new(hidden(&p.value), p.condition.as_ref().map(hidden)))
        .collect();
    let values = Definition::pieces(definition.params.clone(), pieces);
    Some((values, named.values().map(|h| (*h).to_owned()).collect()))
}

/// Bytter et `Bytt` i `full` en av gliderne `hidden` (`a_r1`, eleven skriver `a`)? Et bytte som
/// ikke er på formen navn = verdi, kan bytte hva som helst og regnes som et bytte av gliderne.
fn substitutes_a_slider(full: &Expr, hidden: &BTreeSet<String>) -> bool {
    fn walk(e: &Expr, hidden: &BTreeSet<String>) -> bool {
        slider_substitute(e, hidden) || e.children().into_iter().any(|child| walk(child, hidden))
    }
    walk(full, hidden)
}

/// Er `e` selv et `Bytt` av en av gliderne `hidden` ([`substitutes_a_slider`])?
fn slider_substitute(e: &Expr, hidden: &BTreeSet<String>) -> bool {
    let Expr::Call { name, args } = e else { return false };
    if !super::source::is_substitute(name) {
        return false;
    }
    let bases: BTreeSet<&str> =
        hidden.iter().map(|h| h.rsplit_once("_r").map_or(h.as_str(), |(base, _)| base)).collect();
    let values = args.get(1..).unwrap_or_default();
    let values = match values {
        [only] => match only.as_options().unwrap_or(values) {
            [Expr::List(items)] => items.as_slice(),
            other => other,
        },
        _ => values,
    };
    values.is_empty()
        || values.iter().any(|v| match v {
            Expr::Equation { lhs, .. } => match &**lhs {
                Expr::Symbol(n) => bases.contains(n.replace('_', "").as_str()),
                _ => true,
            },
            _ => true,
        })
}

/// `full` med hvert `Bytt` av en av gliderne `hidden` byttet ut med verdien `value` gir det (et
/// tall, eller et uttrykk med de skjulte glidernavnene, #192), og ellers med et eget nytt navn som
/// verken raden eller `definitions` har (#190):
/// det som står utenfor byttet, kan da regnes med glidertallene, og hvert bytte beholder sin
/// verdi (review S36 F1). `None` når raden ikke har et slikt `Bytt`. Den andre verdien er de nye
/// navnene.
fn outside_substitutes(
    full: &Expr,
    hidden: &BTreeSet<String>,
    definitions: &Definitions,
    value: &dyn Fn(&Expr) -> Option<Expr>,
) -> Option<(Expr, Vec<String>)> {
    struct Walk<'a> {
        hidden: &'a BTreeSet<String>,
        value: &'a dyn Fn(&Expr) -> Option<Expr>,
        fresh: Box<dyn FnMut() -> String + 'a>,
        names: Vec<String>,
    }
    impl Walk<'_> {
        fn walk(&mut self, e: &Expr) -> Expr {
            if !slider_substitute(e, self.hidden) {
                return e.map_children(|child| self.walk(child));
            }
            match (self.value)(e) {
                Some(value) => value,
                None => {
                    let name = (self.fresh)();
                    self.names.push(name.clone());
                    Expr::symbol(name)
                }
            }
        }
    }
    if !substitutes_a_slider(full, hidden) {
        return None;
    }
    let used = names_in(full);
    let mut next = 0;
    let fresh = Box::new(move || {
        loop {
            next += 1;
            let name = format!("bytt_{next}");
            if !used.contains(&name) && !definitions.contains_key(&name) {
                return name;
            }
        }
    });
    let mut walk = Walk { hidden, value, fresh, names: Vec::new() };
    let out = walk.walk(full);
    Some((out, walk.names))
}

/// Definisjonene visningen av raden `full` regnes mot når den bygger på en funksjon med radglidere
/// over (`valued`), og de skjulte navnene den da leser (#124, #142). `None` for andre rader, for en
/// rad med egne glidere (eierraden viser navnene), og for `Bytt`, der grafen bytter de skjulte
/// navnene selv (`with_foreign_keys`).
fn values_scope(
    full: &Expr,
    saved: &Row,
    definitions: &Definitions,
    valued: &BTreeMap<String, (Definition, BTreeSet<String>)>,
) -> Option<(Definitions, BTreeSet<String>)> {
    if valued.is_empty() || !saved.sliders.is_empty() {
        return None;
    }
    let names = names_in(full);
    // `f'(x)` leser `f`.
    let hidden: BTreeSet<String> = names
        .iter()
        .filter_map(|n| valued.get(n.trim_end_matches('\'')))
        .flat_map(|(_, h)| h.iter().cloned())
        .collect();
    if hidden.is_empty() {
        return None;
    }
    // Et `Bytt` av en glider regnes med verdien eleven valgte; et `Bytt` av et annet navn
    // (`Bytt(b; b = 1)`) slår ikke av glidertallene (review S33 F1).
    if substitutes_a_slider(full, &hidden) {
        return None;
    }
    let mut over = definitions.clone();
    for (name, (d, _)) in valued {
        if definitions.contains_key(name) {
            over.insert(name.clone(), d.clone());
        }
    }
    Some((over, hidden))
}

/// Er `e` et tall eller et punkt (#142): bare tall, konstanter, regning, innebygde funksjoner, navn
/// `name` godtar og funksjoner `call` godtar, og høyst en definisjon og et punkt ytterst. Ingen
/// mengde, likning eller ukjent (`f(x)`): de står med navnene, også når en verdi av glideren
/// tilfeldigvis gjør svaret til et tall. Med `commands` også kommandoene [`command_number`] godtar
/// (#149); ellers ingen kommando.
fn number_or_point(
    e: &Expr,
    name: &dyn Fn(&str) -> bool,
    call: &dyn Fn(&str) -> bool,
    commands: bool,
) -> bool {
    let value = match e {
        Expr::Assign { params: None, pieces, .. } => match pieces.as_slice() {
            [only] if only.condition.is_none() => &only.value,
            _ => return false,
        },
        other => other,
    };
    match value {
        Expr::Tuple(coordinates) => coordinates.iter().all(|c| number(c, name, call, commands)),
        other => number(other, name, call, commands),
    }
}

fn number(
    e: &Expr,
    name: &dyn Fn(&str) -> bool,
    call: &dyn Fn(&str) -> bool,
    commands: bool,
) -> bool {
    match e {
        Expr::Number(_) | Expr::Constant(_) => true,
        Expr::Symbol(n) => name(n),
        Expr::Unary { expr, .. } => number(expr, name, call, commands),
        Expr::Binary { lhs, rhs, .. } => {
            number(lhs, name, call, commands) && number(rhs, name, call, commands)
        }
        Expr::Call { name: n, args } if setika_expr::is_builtin_function(n) || call(n) => {
            args.iter().all(|a| number(a, name, call, commands))
        }
        Expr::Call { name: n, args } if commands => command_number(n, args, name, call),
        _ => false,
    }
}

/// Glidernavnene som to eller flere ulike glidere bak raden `asked` har (`f(x) := a x` og
/// `g(x) := a x^2` med hver sin), alle (review S20 F2, S38 F1): gjennom funksjoner med
/// glidertall (`valued`), navn som bærer glidere (`carried`, `k := f(x)`) og `$n` (`traces`, #193).
/// To funksjoner med samme glider (`g(x) := f(x) + 1`) teller som én (review S20b F1). Inne i et
/// `Bytt` teller ikke gliderne byttet setter tall for (review S20b F2, #194), og et bytte som ikke
/// er på formen navn = verdi, kan bytte hva som helst og teller ikke. Den andre verdien sier om
/// gliderne ikke kan skilles: ett navn eller én `$n` alene bærer begge, eller en av dem står inne
/// i et `Bytt` (review S38 F2). Den tredje er de skjulte gliderne med navnet.
fn shared_slider(
    asked: &Expr,
    valued: &BTreeMap<String, (Definition, BTreeSet<String>)>,
    carried: &BTreeMap<String, Carried>,
    traces: &[Arc<Trace>],
) -> Vec<(String, bool, BTreeSet<String>)> {
    fn base(h: &str) -> &str {
        h.rsplit_once("_r").map_or(h, |(base, _)| base)
    }
    struct Walk<'a> {
        valued: &'a BTreeMap<String, (Definition, BTreeSet<String>)>,
        carried: &'a BTreeMap<String, Carried>,
        traces: &'a [Arc<Trace>],
        /// De skjulte gliderne hver kilde bærer, og om kilden står inne i et `Bytt`.
        sources: Vec<(BTreeSet<&'a str>, bool)>,
    }
    impl<'a> Walk<'a> {
        fn add(&mut self, hidden: impl Iterator<Item = &'a String>, swapped: &BTreeSet<String>) {
            let kept: BTreeSet<&str> =
                hidden.map(String::as_str).filter(|h| !swapped.contains(base(h))).collect();
            if !kept.is_empty() {
                self.sources.push((kept, !swapped.is_empty()));
            }
        }
        fn name(&mut self, n: &str, swapped: &BTreeSet<String>) {
            let n = n.trim_end_matches('\'');
            if let Some((_, h)) = self.valued.get(n) {
                self.add(h.iter(), swapped);
            } else if let Some(c) = self.carried.get(n) {
                self.add(c.hidden.values().flatten(), swapped);
            }
        }
        fn walk(&mut self, e: &Expr, swapped: &BTreeSet<String>) {
            match e {
                Expr::Symbol(n) => match placeholder(n) {
                    Some(row) => {
                        let traces = self.traces;
                        if let Some(t) = row.checked_sub(1).and_then(|i| traces.get(i)) {
                            self.add(t.carried.hidden.values().flatten(), swapped);
                        }
                    }
                    None => self.name(n, swapped),
                },
                Expr::Call { name, args } if super::source::is_substitute(name) => {
                    if slider_substitute(e, &BTreeSet::new()) {
                        return;
                    }
                    let mut inner = swapped.clone();
                    inner.extend(carried::substituted(args).iter().map(|n| n.replace('_', "")));
                    if let Some((first, rest)) = args.split_first() {
                        self.walk(first, &inner);
                        rest.iter().for_each(|a| self.walk(a, swapped));
                    }
                }
                Expr::Call { name, args } => {
                    self.name(name, swapped);
                    args.iter().for_each(|a| self.walk(a, swapped));
                }
                other => other.children().into_iter().for_each(|c| self.walk(c, swapped)),
            }
        }
    }
    let mut walk = Walk { valued, carried, traces, sources: Vec::new() };
    walk.walk(asked, &BTreeSet::new());
    let mut seen: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for h in walk.sources.iter().flat_map(|(s, _)| s) {
        seen.entry(base(h)).or_default().insert(h);
    }
    seen.into_iter()
        .filter(|(_, h)| h.len() > 1)
        .map(|(name, hidden)| {
            let inseparable = walk.sources.iter().any(|(s, inside)| {
                let here = s.iter().filter(|h| base(h) == name).count();
                here > 1 || (*inside && here > 0)
            });
            (name.to_owned(), inseparable, hidden.into_iter().map(str::to_owned).collect())
        })
        .collect()
}

/// Er raden `full` en kommando som gir et tall eller et punkt og bygger på en funksjon med
/// radglidere over (#149): den regnes bare med glidertallene ([`values_scope`]).
fn valued_command(full: &Expr, definitions: &Definitions) -> bool {
    let defined = |n: &str| definitions.contains_key(n);
    let called = |n: &str| definitions.contains_key(n.trim_end_matches('\''));
    !matches!(full, Expr::Assign { params: Some(_), .. })
        && !number_or_point(full, &defined, &called, false)
        && number_or_point(full, &defined, &called, true)
}

/// Gir kommandokallet `command(args)` et tall, et punkt eller en liste av dem for alle verdier av
/// navnene (#149): `Integral(f(x); 0, 1)`, `Ekstremalpunkt(f)`, `Nullpunkt(f(x))`. Funksjonen er et
/// navn `name` godtar eller et uttrykk der variabelen er det eneste ukjente navnet (to funksjoner i
/// `IntegralMellom`), og grensene er tall. Ubestemt `Integral(f)`, `Deriver(f)`, `Løs` og
/// `Tangent` gir et uttrykk, en likning eller en linje og godtas ikke; heller ikke
/// `Integral(f(x); 0, b)` med b ukjent.
fn command_number(
    command: &str,
    args: &[Expr],
    name: &dyn Fn(&str) -> bool,
    call: &dyn Fn(&str) -> bool,
) -> bool {
    let numbers =
        |e: &Expr, var: Option<&str>| number(e, &|n| name(n) || Some(n) == var, call, false);
    let op = setika_cas::command_op(command);
    // Hvor mange funksjoner kommandoen tar, og hvor mange tall etter dem den trenger for å gi et
    // tall: grensene.
    let (functions, bounds) = match op {
        Some(
            CasOp::Roots
            | CasOp::Extremum
            | CasOp::LocalMaximum
            | CasOp::LocalMinimum
            | CasOp::StationaryInflection
            | CasOp::Inflection,
        ) => (1, 0),
        Some(CasOp::Limit) => (1, 1),
        Some(CasOp::Integral | CasOp::Sum | CasOp::Product) => (1, 2),
        Some(CasOp::IntegralBetween) => (2, 2),
        Some(CasOp::LowerSum | CasOp::UpperSum | CasOp::TrapezoidRule) => (1, 3),
        _ => return false,
    };
    // `Sum(2, 4, 9)` og `Sum({2, 4, 9})` summerer tall, ikke en rekke (review S20 F2).
    if matches!(op, Some(CasOp::Sum | CasOp::Product)) && commands::series_arguments(args).is_none()
    {
        let plain = |e: &Expr| numbers(e, None);
        return !args.is_empty()
            && args.iter().all(|a| match a {
                Expr::List(items) => !items.is_empty() && items.iter().all(plain),
                other => plain(other),
            });
    }
    // Valgene etter `;` er argumenter som de andre (`Sum(f(n); n, 1, 3)`).
    let (main, options) = Expr::call_groups(command, args);
    let args: Vec<&Expr> = main.iter().chain(options.into_iter().flatten()).collect();
    if args.len() < functions {
        return false;
    }
    let (functions, rest) = args.split_at(functions);
    // Variabelen: skrevet som eget argument (`Integral(f(x), x, 0, 1)`), eller det eneste ukjente
    // navnet i funksjonen.
    let written: BTreeSet<&str> = rest
        .iter()
        .filter_map(|a| match *a {
            Expr::Symbol(n) if !name(n) => Some(n.as_str()),
            _ => None,
        })
        .collect();
    let unknown: BTreeSet<String> =
        functions.iter().flat_map(|f| f.free_symbols()).filter(|n| !name(n)).collect();
    let var = match (written.len(), unknown.len()) {
        (0, 0) => None,
        (0, 1) => unknown.first().map(String::as_str),
        (1, _) if unknown.iter().all(|n| written.contains(n.as_str())) => written.first().copied(),
        _ => return false,
    };
    let is_var = |a: &Expr| matches!(a, Expr::Symbol(n) if Some(n.as_str()) == var);
    // Retningen i en ensidig grense (`Grense(f(x); x, 2, +)`) er tekst (review S20 F3).
    let side = |a: &Expr| {
        matches!(op, Some(CasOp::Limit)) && matches!(a, Expr::Text(t) if t == "+" || t == "-")
    };
    let bounds_given = rest.iter().filter(|a| !is_var(a) && !side(a)).count();
    functions.iter().all(|f| numbers(f, var))
        && rest.iter().all(|a| is_var(a) || side(a) || numbers(a, None))
        && bounds_given >= bounds
}

/// #174 (D382): `N = Nullpunkt(f)` viser løsningene som raden uten navn
/// (`x = -1 ∨ x = 2`), og `N` er punktet raden eier, ikke lista: radene under får punktet, og
/// `names.rs` skriver `N = (-1, 0)` på egen linje. Det samme for `E = Ekstremalpunkt(f)` og
/// `T = Toppunkt(f)` (også `Bunnpunkt`, `Terrassepunkt` og `Vendepunkt`, #200). Bare når
/// hver løsning er et tall (`x = c`) eller et punkt: en familie (`x = k·π`) eller ingen løsning
/// binder ikke navnet til et punkt utsnittet har valgt.
fn root_point(
    saved: &Row,
    full: &Expr,
    outcome: Outcome,
    c: &Construction,
    cas: &SymbolicCas,
    definitions: &Definitions,
) -> Outcome {
    let (Expr::Assign { name, params: None, .. }, Some(call @ Expr::Call { name: command, args })) =
        (full, full.assigned_value())
    else {
        return outcome;
    };
    let Some(op) = point_command(command) else { return outcome };
    // Et skjult punkt (Egenskaper) står ikke i raden (`names.rs::shown_by`): navnet får svaret
    // slik raden viser det, som når raden er skjult.
    let Some(main) = saved.object(c).filter(|o| o.style.visible) else { return outcome };
    let Some(at) = main.value.as_point() else { return outcome };
    if args.len() != 1 || outcome.error.is_some() {
        return outcome;
    }
    let Some(Expr::List(solutions)) = outcome.result.as_ref().and_then(Expr::assigned_value) else {
        return outcome;
    };
    let points = solution_points(op, &as_calculated(solutions));
    let near = |e: &Expr, to: f64| {
        setika_expr::eval_f64(e, &setika_expr::EmptyEnv)
            .is_ok_and(|v| (v - to).abs() <= 1e-6 * (1.0 + to.abs()))
    };
    let close = |p: &Expr| matches!(p, Expr::Tuple(parts) if near(&parts[0], at.x) && near(&parts[1], at.y));
    let Some(point) = points.and_then(|points| points.into_iter().find(|p| close(p))) else {
        return outcome;
    };
    let shown = run(saved.mode, call.clone(), c, cas, definitions);
    if shown.error.is_some() || shown.lines.is_empty() {
        return outcome;
    }
    Outcome {
        result: Some(Expr::assign(name.clone(), None, point)),
        lines: shown.lines,
        decimal: shown.decimal,
        long: shown.long,
        output: shown.output,
        ..outcome
    }
}

/// `N = Nullpunkt(f, 1)` og `E = Ekstremalpunkt(f, 1)` (også `Toppunkt` og de andre tre): punktet
/// med nummer er et objekt i figuren,
/// og raden viser det (`names.rs`). Motoren regner ikke ut kallet, så `N` under er figurens punkt.
fn numbered_point(full: &Expr, saved: &Row, c: &Construction) -> bool {
    let (Expr::Assign { params: None, .. }, Some(Expr::Call { name, args })) =
        (full, full.assigned_value())
    else {
        return false;
    };
    point_command(name).is_some()
        && args.len() == 2
        // Også skjult i Egenskaper står punktet i raden, så `N` er det.
        && saved.object(c).is_some_and(|o| o.value.as_point().is_some())
}
