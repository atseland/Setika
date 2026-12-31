//! Alle radene regnet ut i rekkefølge (`compute`, `pass`), med deloppgavemerker og poster fra
//! sannsynlighetspanelet. Gjenbruk av forrige gjennomgang ligger i `reuse`, hukommelsen i `memo`.

use super::carried::Carried;
use super::comparison::{Basis, Leaf};
use super::figure_notes::{figure_message, wanted_sliders};
use super::give_rows::new_points;
use super::locals::{Holds, Locals};
use super::measure::owned_definition;
use super::parse::parse_row_read;
use super::present::{Work, marker_row};
use super::references::placeholder;
use super::reuse::{Reuse, Trace, words};
use super::row::Row;
use super::row_points::give_exact_points;
use super::run::Outcome;
use super::start::Start;
use crate::CasRowDto;
use crate::ErrorDto;
use crate::cas::engine::{self};
use crate::cas::engine::{Definition, Definitions, SymbolicCas};
use setika_doc::AnswerForm;
use setika_expr::Expr;
use setika_geo::{Construction, ObjectId, ObjectKind};
use std::cell::RefCell;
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

/// En gjennomgang av radene på vei nedover: det hver rad ser av radene over, og det den gir videre.
pub(super) struct Walk<'a> {
    pub(super) rows: &'a [Row],
    pub(super) c: &'a Construction,
    pub(super) cas: &'a SymbolicCas,
    pub(super) form: AnswerForm,
    reuse: Option<&'a Reuse<'a>>,
    pub(super) start: &'a Start,
    out: Vec<Arc<CasRowDto>>,
    /// Det hver rad over ga videre.
    pub(super) traces: Vec<Arc<Trace>>,
    redone: Vec<bool>,
    /// Det radene eier og lager, og det raden ser av navn.
    pub(super) locals: Locals,
    /// Det objektene i figuren er definert med.
    figure_definitions: Definitions,
    /// Navnene som kan bety noe annet enn sist: objekter som er endret, og navn radene som regnes
    /// ut på nytt, definerer (lagt til underveis).
    dirty: BTreeSet<String>,
    /// Definisjonene raden ser, i rekkefølge. Et objekt en rad eier, ses først av radene etter den
    /// (R-b).
    pub(super) sequential: Definitions,
    /// Hva et radlokalt navn henter fra figuren. Det hver rad henter (`Trace::marks`), arver en rad
    /// som viser til den med `$n`.
    pub(super) local_marks: BTreeMap<String, BTreeSet<String>>,
    /// Objekter radene selv har vist i grafikken; raden er kilden til dem.
    pub(super) shown_by_rows: BTreeSet<&'a str>,
    listed_points: BTreeSet<ObjectId>,
    /// #124, #142: funksjonene og tallene med verdiene til radglidere satt inn (D14-gliderne til en
    /// rad over), og de skjulte navnene de hviler på. Bare visningen av en funksjonsdefinisjon, et
    /// tall eller et punkt under bruker dem; det radene regner med, er symbolsk som før.
    pub(super) valued: BTreeMap<String, (Definition, BTreeSet<String>)>,
    /// Funksjonene under radglidere som gir en feil med glidertallene, med feilen (#181). Raden gir
    /// videre det den viser (D15): radene som leser navnet, gir feilen.
    pub(super) failed_values: BTreeMap<String, ErrorDto>,
    /// Objektene som leser en celle i regnearket uten et tall.
    pub(super) cell_errors: BTreeMap<String, setika_expr::Message>,
    /// #154: glidernavnene og de frie navnene hver definisjon bærer ([`Carried`]).
    pub(super) carried: BTreeMap<String, Carried>,
    /// Punktene radene over ga eksakt, av dem figuren bare har som flyttall (#205).
    exact_points: BTreeSet<String>,
    /// Kopien av figuren rader prøves på, laget første gang en rad trenger den.
    pub(super) trial: RefCell<Option<Construction>>,
    /// Første rad hver deloppgavebokstav står i, i denne loggen.
    markers: BTreeMap<char, usize>,
    /// Det den nederste raden ser.
    before_last: Option<Locals>,
    /// Den første raden der gjetningen ble rettet ([`Pass::seen`]).
    corrected_from: Option<usize>,
    seen_by: Vec<(usize, Locals)>,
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
    let mut walk = Walk::new(rows, c, cas, form, reuse, start)?;
    for (index, saved) in rows.iter().enumerate() {
        if index + 1 == rows.len() {
            walk.before_last = Some(walk.locals.clone());
        }
        // Et deloppgavemerke (`b)`) er en overskrift: det tolkes ikke og har ikke svar.
        if let Some(letter) = crate::assignments::subtasks::marker(&saved.input) {
            walk.mark(index, saved, letter);
        } else if !walk.replay(index, saved) {
            walk.work_out(index, saved)?;
        }
    }
    Some(walk.finish())
}

impl<'a> Walk<'a> {
    fn new(
        rows: &'a [Row],
        c: &'a Construction,
        cas: &'a SymbolicCas,
        form: AnswerForm,
        reuse: Option<&'a Reuse<'a>>,
        start: &'a Start,
    ) -> Option<Walk<'a>> {
        let locals = start.locals.clone();
        if reuse.is_some_and(|r| r.owns_other(&locals.owned)) {
            return None;
        }
        let (figure_definitions, mut dirty) = match reuse {
            Some(r) => r.figure_definitions(c),
            None => (engine::definitions(c), BTreeSet::new()),
        };
        let sequential = figure_definitions
            .iter()
            .filter(|(name, _)| !locals.is_below(name))
            .map(|(name, d)| (name.clone(), d.clone()))
            .collect();
        let shown_by_rows: BTreeSet<&str> = rows.iter().filter_map(|r| r.shown_name(c)).collect();
        // Et navn en rad har sluttet eller begynt å vise, er et annet «fra figuren» for radene som
        // leser det.
        if let Some(r) = reuse {
            let before: BTreeSet<&str> = r.last.shown.iter().map(String::as_str).collect();
            dirty.extend(before.symmetric_difference(&shown_by_rows).map(|n| (*n).to_owned()));
        }
        Some(Walk {
            rows,
            c,
            cas,
            form,
            reuse,
            start,
            out: Vec::new(),
            traces: Vec::new(),
            redone: Vec::new(),
            locals,
            figure_definitions,
            dirty,
            sequential,
            local_marks: BTreeMap::new(),
            shown_by_rows,
            listed_points: BTreeSet::new(),
            valued: BTreeMap::new(),
            failed_values: BTreeMap::new(),
            cell_errors: engine::cells_without_numbers(c),
            carried: BTreeMap::new(),
            exact_points: BTreeSet::new(),
            trial: RefCell::new(None),
            markers: BTreeMap::new(),
            before_last: None,
            corrected_from: None,
            seen_by: Vec::new(),
        })
    }

    fn finish(self) -> Pass {
        let owned = self.locals.owned.clone();
        let (locals, corrected_from) = (self.locals, self.corrected_from);
        Pass {
            seen: self.before_last.map(|before| (before, locals, corrected_from)),
            companions: self.start.companions.clone(),
            shown: self.shown_by_rows.iter().map(|n| (*n).to_owned()).collect(),
            dtos: self.out,
            figure_definitions: self.figure_definitions,
            owned,
            redone: self.redone,
            traces: self.traces,
            seen_by: self.seen_by,
        }
    }

    /// Deloppgavemerket `letter` på raden.
    fn mark(&mut self, index: usize, saved: &Row, letter: char) {
        let row = index + 1;
        let first = *self.markers.entry(letter).or_insert(row);
        self.locals.pass(row, None, None);
        self.out.push(Arc::new(marker_row(row, saved, letter, first)));
        self.traces.push(Arc::new(Trace::marker(saved)));
        self.redone.push(false);
    }

    /// Spiller av raden når den ikke leser noe som er endret: svaret og det den gir radene under,
    /// er det samme som sist.
    fn replay(&mut self, index: usize, saved: &Row) -> bool {
        let owns = &self.start.owns[index];
        let Some(r) = self.reuse.filter(|r| {
            index < r.last.traces.len() && r.clean(index, saved, owns, &self.redone, &self.dirty)
        }) else {
            return false;
        };
        let row = index + 1;
        let (trace, dto) = (&r.last.traces[index], &r.last.dtos[index]);
        if trace.corrected {
            self.corrected_from.get_or_insert(row);
        }
        if let Some((name, ..)) = &trace.passed {
            self.local_marks.insert(name.clone(), trace.marks.clone());
            // Raden er uendret: det den ga sist, gjelder.
            match trace.valued.clone() {
                Some(v) => self.valued.insert(name.clone(), v),
                None => self.valued.remove(name),
            };
            // Som i utregningen: glidertall og en feil er en funksjon som feilet med dem.
            match (&trace.valued, &dto.error) {
                (Some(_), Some(error)) => self.failed_values.insert(name.clone(), error.clone()),
                _ => self.failed_values.remove(name),
            };
            // Som i utregningen ([`carries`]).
            match carries(dto.error.as_ref()) {
                true => self.carried.insert(name.clone(), trace.carried.clone()),
                false => self.carried.remove(name),
            };
            match &trace.after {
                Some(definition) => self.sequential.insert(name.clone(), definition.clone()),
                None => self.sequential.remove(name),
            };
        }
        self.pass_names(row, trace.passed.as_ref(), trace.shape);
        self.pass_points(row, trace);
        self.listed_points.extend(trace.listed.iter().copied());
        self.out.push(Arc::clone(dto));
        self.traces.push(Arc::clone(trace));
        self.redone.push(false);
        true
    }

    /// Radene under ser navnet raden definerer, og objektene den eier (R-b).
    fn pass_names(
        &mut self,
        row: usize,
        passed: Option<&(String, bool, bool, Holds)>,
        shape: Option<Holds>,
    ) {
        self.locals.pass(row, passed.map(|(name, f, s, h)| (name.as_str(), *f, *s, *h)), shape);
        for name in self.locals.owned_by(row) {
            if !self.sequential.contains_key(name)
                && let Some(d) = owned_definition(self.c, name, &self.figure_definitions)
            {
                self.sequential.insert(name.clone(), d);
            }
        }
    }

    /// Radene under får de eksakte punktene raden viste.
    fn pass_points(&mut self, row: usize, trace: &Trace) {
        let owned = self.locals.owned_by(row);
        self.exact_points.extend(give_exact_points(self.c, owned, trace, &mut self.sequential));
    }

    /// Regner ut raden og legger den til. `None` når radene under likevel ikke kan spilles av.
    fn work_out(&mut self, index: usize, saved: &Row) -> Option<()> {
        let (rows, c, row) = (self.rows, self.c, index + 1);
        if self.reuse.is_some() && saved.shown_id().is_some() && self.seen_by.len() < SEEN_BY_ROWS {
            self.seen_by.push((index, self.locals.clone()));
        }
        // Alle navnene motoren slår opp for raden, også i utregninger som ikke blir svaret og
        // navn som ikke var definert: får et av dem en definisjon, kan svaret bli et annet
        // (Codex F4).
        let seen = engine::Seen::start();
        let mut work = Work::new(row, saved, c, &self.locals);
        let outcome = match parse_row_read(saved, row, c, &self.locals) {
            Ok(read) => self.calculate(row, saved, read, &mut work),
            Err(e) => Outcome::failed(e.error),
        };
        let corrected = work.correct_guess();
        if corrected {
            self.corrected_from.get_or_insert(row);
        }
        self.pass_names(row, work.passed.as_ref(), work.shape);
        let tried = match outcome.error.is_none() {
            true => {
                // Nederste rad: det den ser av radene over, er kjent, så prøven tolker dem ikke
                // på nytt.
                let above = self
                    .before_last
                    .as_ref()
                    .filter(|_| row == rows.len())
                    .map(|before: &Locals| (before, &self.locals, self.corrected_from));
                wanted_sliders(c, rows, row, &self.locals, above, self.trial.get_mut())
            }
            false => None,
        };
        // For en vist rad prøves tilbudet ved å redigere objektet hennes (`Trace::tried`).
        let trial_run = tried.is_some() && saved.object(c).is_some();
        let undefined_names = tried.unwrap_or_default();
        // En figurrad uten svar der gliderne ikke hjelper (`2A` med ukjent `A`), sier hva som mangler.
        let silent = work.is_figure
            && undefined_names.is_empty()
            && outcome.error.is_none()
            && outcome.note.is_none()
            && outcome.lines.is_empty()
            && saved.object(c).is_none();
        let mut outcome = match work.missing_number.take().filter(|_| silent) {
            Some(message) => Outcome::failed(message),
            None => outcome,
        };
        let (_, mut refs) = super::references::placeholders(&saved.input);
        refs.retain(|n| !work.only_measured.contains(n));
        let built_on_inexact = self.built_on_inexact(&refs, &outcome.used);
        outcome = outcome.on_inexact(&|leaf| self.basis(&refs, leaf));
        let mut shown = self.shown(saved, &mut work, &mut outcome);
        let from_figure = figure_message(c, self.cas, &work.figure);
        let mut listed = Vec::new();
        let new_points =
            new_points(c, saved, &self.shown_by_rows, &mut self.listed_points, &mut listed);
        work.reads.extend(work.figure.iter().cloned());
        work.reads.extend(seen.finish());
        let approximate = outcome.approximate || built_on_inexact;
        let truth = outcome.settled.or(outcome.boolean);
        let basis = match outcome.boolean {
            Some(_) => outcome.own,
            None => outcome.own.max(self.built_on(&refs, &outcome.used)),
        };
        let inexact = built_on_inexact || outcome.approximate && outcome.exact.is_none();
        // Numerisk modus gir det eksakte svaret videre og merkes ikke; der er et heltall eksakt.
        if approximate {
            super::run::approximated(&mut shown.lines);
        }
        // Løsningene til navngivingen, som setter punktene i stedet for svarlinja (D383).
        let points = work.points.take().filter(|_| outcome.error.is_none()).map(|answer| {
            let searched = outcome.note.as_ref().is_some_and(|n| n.code == "cas.searchedPoints");
            Arc::new(answer.found(approximate, searched))
        });
        let dto = CasRowDto {
            from_figure,
            new_points,
            undefined_names,
            owns: self.start.owns[index].clone(),
            ..self.row_dto(row, saved, &mut work, &mut shown, outcome, approximate)
        };
        let trace = Trace {
            approximate,
            inexact,
            basis,
            truth,
            angle: work.angle,
            set_to_decimal: shown.set_to_decimal,
            long_exact: shown.long_exact,
            saved: saved.clone(),
            result: shown.result,
            points,
            question: work.question,
            solved: work.solved,
            solutions: work.solutions,
            counted: shown.counted,
            equation: work.row_equation,
            marks: work.figure,
            valued: work.passed.as_ref().and_then(|(name, ..)| self.valued.get(name)).cloned(),
            carried: work.row_carried,
            passed: work.passed,
            shape: work.shape,
            candidate: work.candidate,
            after: work.after,
            listed,
            reads: work.reads,
            refs: shown.refs,
            corrected,
            tried: trial_run,
        };
        self.mark_changed(index, saved, &trace)?;
        self.pass_points(row, &trace);
        self.traces.push(Arc::new(trace));
        self.redone.push(true);
        self.out.push(Arc::new(dto));
        Some(())
    }

    /// Gjelder `rule` en av radene svaret bygger på?
    fn uses(&self, refs: &[usize], used: &[String], rule: impl Fn(&Trace) -> bool) -> bool {
        refs.iter()
            .any(|n| n.checked_sub(1).and_then(|i| self.traces.get(i)).is_some_and(|t| rule(t)))
            || used
                .iter()
                .filter(|name| !self.only_measured(name))
                .any(|name| given_by_row(&self.traces, name).is_some_and(&rule))
    }

    /// Er kjeglesnittet `name` bare målt i raden (`Areal(k)`), uten at motoren har lest likningen?
    /// Målet regnes av det kjeglesnittet er skrevet med, og er like eksakt om likningen bare finnes
    /// med desimaltall (#276).
    fn only_measured(&self, name: &str) -> bool {
        let object = self.c.find(name).and_then(|id| self.c.get(id));
        object.is_some_and(|o| o.kind == ObjectKind::Conic) && !engine::looked_up(name)
    }

    /// Det et delutsagn i en sammenligning bygger på, og sannheten når det er et navn eller `$n` som
    /// alt er avgjort i raden sin. `refs` er alle radene raden viser til.
    pub(super) fn basis(&self, refs: &[usize], leaf: &Leaf) -> (Basis, Option<bool>) {
        let refs: Vec<usize> =
            leaf.refs(refs).iter().filter(|n| refs.contains(n)).copied().collect();
        let used = [leaf.used(), &self.figure_names(&refs)].concat();
        let basis = self.built_on(&refs, &used);
        let row = leaf.name().and_then(|name| match placeholder(name) {
            Some(n) => self.traces.get(n.checked_sub(1)?).map(AsRef::as_ref),
            None => given_by_row(&self.traces, name),
        });
        (basis, row.and_then(|t| t.truth))
    }

    /// Det svakeste av det radene `refs` og navnene `used` står for, bygger på.
    pub(super) fn built_on(&self, refs: &[usize], used: &[String]) -> Basis {
        let below = [Basis::Rounded, Basis::Computed, Basis::Digits];
        let row = below.into_iter().find(|b| self.uses(refs, used, |t| t.basis == *b));
        let row = row.unwrap_or_default();
        // Et mål i figuren, og en verdi raden har rundet av, er bare sifrene som vises.
        if row < Basis::Computed && self.built_on_inexact(refs, used) {
            return Basis::Rounded;
        }
        row
    }

    /// Bygger svaret på en verdi som selv er tilnærmet, fra en rad over eller fra figuren?
    fn built_on_inexact(&self, refs: &[usize], used: &[String]) -> bool {
        let c = self.c;
        self.uses(refs, used, |t| t.inexact)
            || used.iter().filter(|name| !self.exact_points.contains(*name)).any(|name| {
                c.find(name).is_some_and(|id| super::measure::found_numerically(c, id))
                    // Et figurnavn med tilnærmet lengde eller likning (#176). En linje en rad har
                    // gitt videre, er merket i raden (`t = Tangent(1, f)` er eksakt).
                    || !self.only_measured(name)
                        && super::name_is_approximate(
                            c,
                            name,
                            given_by_row(&self.traces, name).is_some(),
                        )
            })
    }

    /// Raden er regnet ut på nytt: navnene den definerer og punktene den eier, kan bety noe annet
    /// for radene under. `None` når den gir dem noe annet enn navnene, numrene og punktene den ga
    /// sist: da kan de ikke brukes om igjen. Under den nederste raden er det ingen.
    fn mark_changed(&mut self, index: usize, saved: &Row, trace: &Trace) -> Option<()> {
        let Some(r) = self.reuse else { return Some(()) };
        let before = r.last.traces.get(index);
        if r.last.inserted.contains(&index) {
            // En rad som er satt inn, gir radene under det den skriver og definerer; punktene
            // den nevner først, ville flyttet dem fra radene under.
            if !trace.listed.is_empty() {
                return None;
            }
            // Ordene som er navn: et kommandonavn (`Strekning`) betyr det samme som før.
            self.dirty.extend(
                words(&saved.input)
                    .into_iter()
                    .filter(|w| self.locals.contains_key(w) || self.c.find(w).is_some()),
            );
        } else if index + 1 < self.rows.len()
            && before.is_some_and(|before| !before.same_for_others(trace))
        {
            return None;
        }
        if let Some((name, ..)) = &trace.passed {
            self.dirty.insert(name.clone());
        }
        // Punktene raden eier, kan ha blitt eksakte eller sluttet å være det uten å flytte seg.
        if before.is_none_or(|before| before.points != trace.points) {
            self.dirty.extend(self.locals.owned_by(index + 1).iter().cloned());
        }
        if let Some((name, ..)) = before.and_then(|t| t.passed.as_ref()) {
            self.dirty.insert(name.clone());
        }
        Some(())
    }
}

// Svarene radene over slo opp for `$n`, så en test kan se at en rad ikke kopierer alle svarene
// over seg (ytelse.md, post 1).
#[cfg(test)]
thread_local!(pub(crate) static ANSWERS_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

// Radene som ble regnet ut i gjennomganger uten gjenbruk, så en test kan se at en endring ikke
// regner ut alle.
#[cfg(test)]
thread_local!(pub(crate) static FULL_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

/// Den siste raden over som gir navnet `name` videre.
pub(super) fn given_by_row<'t>(traces: &'t [Arc<Trace>], name: &str) -> Option<&'t Trace> {
    traces
        .iter()
        .rev()
        .map(AsRef::as_ref)
        .find(|t| t.passed.as_ref().is_some_and(|(given, ..)| given == name))
}

/// Bærer navnet en rad definerer, noe videre etter feilen `error`? Et navn raden ikke definerer,
/// bærer ingenting. Men gir raden `cas.sliderNameFree` (`h(a) := f(a) + a`, #158), ser radene under
/// fortsatt objektet raden eier, med navnene slått sammen: de bærer glideren og det frie navnet, så
/// hver rad som leser navnet, gir samme feil.
pub(super) fn carries(error: Option<&ErrorDto>) -> bool {
    error.is_none_or(|e| e.code == "cas.sliderNameFree")
}
