//! Inngangen til utregningen utenfra (`evaluate`) og hukommelsen mellom endringer (`Stamp`, `Memo`).
//! Eier ikke selve utregningen (`compute`) eller hva som kan spilles av (`reuse`).

use super::above::Above;
#[cfg(debug_assertions)]
use super::compute::Pass;
use super::compute::{compute, pass};
use super::reuse::{Last, Reuse};
use super::row::Row;
use super::start::Start;
use crate::CasRowDto;
use crate::cas::engine::SymbolicCas;
use crate::cas::names::Names;
use setika_doc::{AngleUnit, AnswerForm, Language, Rounding};
use setika_geo::{Construction, ObjectId, ObjectKind};

pub(crate) fn evaluate(
    rows: &[Row],
    c: &Construction,
    cas: &SymbolicCas,
    form: AnswerForm,
) -> Vec<CasRowDto> {
    compute(rows, c, cas, form).0
}

/// Radene fra en full utregning og det navngivingen trenger fra den, som [`Memo::get`] uten noe
/// husket.
#[cfg(test)]
pub(crate) fn evaluate_fresh(
    rows: &[Row],
    c: &Construction,
    cas: &SymbolicCas,
    form: AnswerForm,
) -> (Vec<std::sync::Arc<CasRowDto>>, Names) {
    let all = pass(rows, c, cas, form, None, &Start::new(rows, c))
        .expect("uten gjenbruk gir gjennomgangen svar");
    let mut names = Names::default();
    names.set_answers(all.traces.iter().map(|t| t.points.clone()).collect());
    (all.dtos, names)
}

/// #48: feilene som avviser en definisjon: verdien kan ikke regnes ut (`M = (A + C)/2` uten
/// punktet `C`, en funksjon med en definisjonsmengde som ikke kan føres videre). Feilene om navnet
/// selv (`cas.alreadyDefined`, `cas.nameTaken`), en rad som venter på et navn eller en glider, og
/// en funksjon under radglidere (#181) eier fortsatt navnet slik de gjorde.
pub(crate) const REFUSING: [&str; 13] = [
    "cas.notPoint",
    "cas.notVector",
    "cas.pointDifference",
    "cas.pointDifferenceGeneral",
    "cas.pointMidpoint",
    "cas.pointNeedsVector",
    "cas.pointNumber",
    "cas.pointOperation",
    "cas.pointProduct",
    "cas.pointSum",
    "fn.domainNotCarried",
    "fn.equationDomain",
    "geo.scalarPlusVector",
];

/// Et mål med et navn som står for alle løsningene (`Vinkel(T, A, B)` når `T = Toppunkt(sin)`,
/// D382). Raden avvises også uten navn: vinkelen den ellers laget, var målt fra punktet utsnittet
/// valgte.
const SOLUTIONS: &str = "cas.coordinateOfSolutions";

/// #275: en `Hvis` uten navn motoren ikke kan avgjøre: feilen sier at uttrykket må ha et navn for å
/// tegnes, så grafen figuren laget, går.
const DOUBTFUL: &str = "cas.ifUndecided";

/// Alt radsvarene regnes ut av.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Stamp {
    /// Hvilket dokument; nummeret på innholdet begynner på nytt i et nytt.
    pub generation: u64,
    /// Nummeret på innholdet i konstruksjonen ([`Construction::revision`]).
    pub revision: u64,
    /// Nummeret på det som er felles for flatene (oppgavene og valgene i dokumentet).
    pub frame: u64,
    /// Vinkelenheten i konstruksjonen. Den kan byttes uten at innholdet får nytt nummer.
    pub degrees: bool,
    /// Valgene svarene skrives etter.
    pub rounding: Rounding,
    pub answer_form: AnswerForm,
    pub angle_unit: AngleUnit,
    pub language: Language,
}

/// Radene slik de sist ble regnet ut. Svaret på en endring, øyeblikksbildet etter den og
/// sikkerhetskopien spør alle om de samme radene. Etter en endring regnes bare radene som kan
/// være berørt, ut på nytt ([`Reuse`]).
#[derive(Default)]
pub(crate) struct Memo {
    last: Option<Last>,
    /// Ganger radene er gjennomgått.
    #[cfg(test)]
    pub computed: usize,
    /// Radene som ble regnet ut i siste gjennomgang.
    #[cfg(test)]
    pub redone: usize,
    /// Ganger starten fra forrige gjennomgang er brukt om igjen ([`same_start`]).
    #[cfg(test)]
    pub same_starts: usize,
}

impl Memo {
    /// Radene `rows` for innholdet `stamp`, regnet ut når de ikke huskes.
    #[expect(clippy::expect_used, reason = "pass uten gjenbruk (None) gir alltid Some")]
    pub(crate) fn get(
        &mut self,
        stamp: Stamp,
        rows: &[Row],
        c: &Construction,
        cas: &SymbolicCas,
        form: AnswerForm,
    ) -> Vec<std::sync::Arc<CasRowDto>> {
        // Et nytt søkeutsnitt gir ikke innholdet nytt nummer, men punkter på grafer kan ha flyttet
        // seg, og radene som leser dem, må regnes ut på nytt ([`Reuse::new`]).
        if let Some(last) = &self.last
            && last.stamp == stamp
            && last.view == c.search_view()
        {
            return last.dtos.clone();
        }
        // Radene sammenlignes med forrige gjennomgang før de stilles opp mot de nye (`realigned`).
        let rows_kept = self.last.as_ref().and_then(|last| kept_rows(last, rows));
        let mut previous = self.last.take().map(|last| last.realigned(rows, c));
        let last_above = previous.as_ref().and_then(|last| last.above.clone());
        // Definisjonene i figuren flyttes til gjenbruken, ikke kopieres (#5).
        let figure = previous.as_mut().map(|l| std::mem::take(&mut l.figure_definitions));
        let reuse = previous
            .as_ref()
            .zip(figure)
            .and_then(|(last, figure)| Reuse::new(last, figure, stamp, rows, c));
        let start = match (previous.as_ref(), reuse.as_ref()) {
            (Some(last), Some(r))
                if rows_kept.as_ref().is_some_and(|new_text| same_start(last, r, new_text, c)) =>
            {
                #[cfg(debug_assertions)]
                same_as_new(&last.start, rows, c);
                #[cfg(test)]
                {
                    self.same_starts += 1;
                }
                std::sync::Arc::clone(&last.start)
            }
            _ => std::sync::Arc::new(Start::new(rows, c)),
        };
        let reused = reuse.as_ref().and_then(|r| pass(rows, c, cas, form, Some(r), &start));
        let at = reuse.map(|r| r.at);
        let (all, objects, names, settled) =
            match (reused, previous, at) {
                (Some(all), Some(previous), Some(at)) => {
                    // Ingen gamle objekter er endret, og de gamle radene som ble regnet ut på nytt,
                    // ga det samme: gjennomgangen av radene over kan føres videre (`Above::carry`).
                    let settled =
                        at.is_empty()
                            && all.redone.iter().enumerate().take(previous.dtos.len()).all(
                                |(i, redone)| !redone || previous.dtos.get(i) == all.dtos.get(i),
                            );
                    // Bare objektene som er endret eller nye, kopieres på nytt, i rekkefølgen
                    // konstruksjonen har dem nå (angre setter et slettet objekt tilbake på plassen).
                    let mut before: std::collections::HashMap<_, _> =
                        previous.objects.into_iter().map(|o| (o.id, o)).collect();
                    let objects = c
                        .objects()
                        .map(|o| match before.remove(&o.id) {
                            Some(kept) if !at.contains(&o.id) => kept,
                            _ => o.clone(),
                        })
                        .collect();
                    #[cfg(debug_assertions)]
                    same_as_full(&all, rows, c, form);
                    let names = previous.names.kept(&all.redone);
                    (all, objects, names, settled)
                }
                _ => {
                    let all = pass(rows, c, cas, form, None, &start)
                        .expect("uten gjenbruk gir gjennomgangen svar");
                    (all, c.objects().cloned().collect(), Names::default(), false)
                }
            };
        let mut names = names;
        names.set_companions(all.companions);
        names.set_answers(all.traces.iter().map(|t| t.points.clone()).collect());
        names.set_start(std::sync::Arc::clone(&start));
        // Etter en rettet gjetning kan en rad under lese `navn(` annerledes enn gjennomgangen
        // (`Above::reads_differently`); de radene går navngivingen gjennom på vanlig måte.
        let corrected_from = all.seen.as_ref().and_then(|(_, _, from)| *from);
        names.set_seen_by(
            all.seen_by
                .into_iter()
                .filter(|(index, _)| corrected_from.is_none_or(|from| from > index + 1))
                .collect(),
        );
        let above = all.seen.map(|(before, end, corrected_from)| {
            let above = Above::new(rows, c, before, end, corrected_from);
            if let Some(last) = last_above.as_deref().filter(|_| settled) {
                above.carry(last, c);
            }
            std::sync::Arc::new(above)
        });
        #[cfg(test)]
        {
            self.computed += 1;
            self.redone = all.redone.iter().filter(|r| **r).count();
        }
        let dtos = all.dtos.clone();
        self.last = Some(Last {
            stamp,
            dtos: all.dtos,
            traces: all.traces,
            objects,
            figure_definitions: all.figure_definitions,
            owned: all.owned,
            start,
            view: c.search_view(),
            names,
            above,
            inserted: Default::default(),
            shown: all.shown,
            forced: Default::default(),
            gone: Default::default(),
        });
        dtos
    }

    /// #48 (D379): for hver rad fra siste gjennomgang, om utregningen
    /// avviste definisjonen ([`REFUSING`]). Avhenger ikke av merket `Row::refused`, så det samme
    /// svaret kommer når merket er satt: radene som skal ha det, og radene som skal miste det.
    /// `None` før radene er regnet ut i dokument `generation`.
    pub(crate) fn refusals(&self, generation: u64) -> Option<Vec<bool>> {
        let last = self.last.as_ref().filter(|l| l.stamp.generation == generation)?;
        Some(
            last.traces
                .iter()
                .zip(&last.dtos)
                .map(|(trace, dto)| {
                    dto.error.as_ref().is_some_and(|e| {
                        let code = e.code.as_str();
                        code == SOLUTIONS
                            || code == super::figure_trial::TOO_CLOSE
                            || (trace.candidate && REFUSING.contains(&code))
                            // Objektet som hviler etter at raden er avvist, står fortsatt i raden,
                            // så svaret er det samme etter at merket er satt.
                            || (code == DOUBTFUL && trace.saved.graphics.is_some())
                    })
                })
                .collect(),
        )
    }

    /// Merknaden under en rad som regner med navnet på en celle med innhold: CAS leser ikke
    /// cellene (D116), så `B3` er en bokstav der. Settes hver gang, for cellene endres uten at
    /// radene regnes ut på nytt. En rad som har en feil eller en annen merknad, står. En rad med et
    /// objekt (`f(x) := A1*x`) sier at grafikken bruker verdien: raden viser bokstaven, mens
    /// objektet og radene under følger cellen. En liste laget fra regnearket viser cellene sine
    /// selv og får ingen merknad.
    pub(crate) fn tell_cells(&self, dtos: &mut [std::sync::Arc<CasRowDto>], c: &Construction) {
        let Some(last) = self.last.as_ref().filter(|_| c.sheet().used_range().is_some()) else {
            return;
        };
        for (dto, trace) in dtos.iter_mut().zip(&last.traces) {
            if dto.error.is_some() || dto.note.is_some() {
                continue;
            }
            let object = dto.object.and_then(|id| c.get(ObjectId(id)));
            if let Some(object) = object {
                let cell = (object.kind != ObjectKind::List)
                    .then(|| c.definition_expr(object.id).ok())
                    .flatten()
                    .and_then(|e| e.free_symbols().into_iter().find(|n| c.is_filled_cell(n)));
                if let Some(name) = cell {
                    std::sync::Arc::make_mut(dto).note =
                        Some(setika_expr::msg!("cas.cellLinked", name = name).into());
                }
                continue;
            }
            let Some(result) = &trace.result else { continue };
            let shown = |name: &str| {
                dto.result.iter().any(|l| {
                    l.value
                        .text
                        .split(|c: char| !c.is_alphanumeric() && c != '_')
                        .any(|w| w.trim_start_matches(|c: char| c.is_ascii_digit()) == name)
                })
            };
            let cell = result
                .free_symbols()
                .into_iter()
                .find(|n| c.is_filled_cell(n) && !solved_for(result, n) && shown(n));
            if let Some(name) = cell {
                std::sync::Arc::make_mut(dto).note =
                    Some(setika_expr::msg!("cas.cellName", name = name).into());
            }
        }
    }

    /// Det en ny rad nederst i dokument `generation` ser, fra siste gjennomgang.
    pub(crate) fn above(&self, generation: u64) -> Option<std::sync::Arc<Above>> {
        let last = self.last.as_ref().filter(|l| l.stamp.generation == generation)?;
        last.above.clone()
    }

    /// Det navnene i radene regnes av, for radene [`Memo::get`] sist ga.
    #[expect(clippy::expect_used, reason = "kalles bare etter Memo::get, som setter last")]
    pub(crate) fn names(&mut self) -> &mut Names {
        &mut self.last.as_mut().expect("radene er regnet ut").names
    }
}

/// Er `name` den ukjente i svaret (`A1 = 2`)? Da har eleven valgt bokstaven selv.
fn solved_for(result: &setika_expr::Expr, name: &str) -> bool {
    use setika_expr::Expr;
    match result {
        Expr::Equation { lhs, .. } | Expr::Relation { lhs, .. } => {
            matches!(&**lhs, Expr::Symbol(s) if s == name)
        }
        Expr::List(items) => items.iter().any(|e| solved_for(e, name)),
        _ => false,
    }
}

/// Radene som er spilt av, er de samme som en ny utregning av alt gir (bare i debug-bygg, så
/// testene og e2e prøver gjenbruken). Utregningen bruker en egen motor uten hukommelse, så et
/// husket svar ikke kan skjule en feil.
#[cfg(debug_assertions)]
#[expect(clippy::expect_used, reason = "pass uten gjenbruk (None) gir alltid Some")]
fn same_as_full(reused: &Pass, rows: &[Row], c: &Construction, form: AnswerForm) {
    let fresh = SymbolicCas::default();
    // Sjekken tolker radene på nytt; det teller ikke som gjennomgangens lesing.
    #[cfg(test)]
    let reads = (
        super::above::FULL_READS.get(),
        super::compute::ANSWERS_READ.get(),
        super::compute::FULL_ROWS.get(),
    );
    let full = pass(rows, c, &fresh, form, None, &Start::new(rows, c))
        .expect("uten gjenbruk gir gjennomgangen svar");
    #[cfg(test)]
    {
        super::above::FULL_READS.set(reads.0);
        super::compute::ANSWERS_READ.set(reads.1);
        super::compute::FULL_ROWS.set(reads.2);
    }
    for (i, (a, b)) in reused.dtos.iter().zip(&full.dtos).enumerate() {
        assert_eq!(a, b, "rad {} brukt om igjen er ikke den samme som utregnet", i + 1);
    }
    assert_eq!(reused.dtos.len(), full.dtos.len());
    let results = |pass: &Pass| pass.traces.iter().map(|t| t.result.clone()).collect::<Vec<_>>();
    assert_eq!(results(reused), results(&full), "svarene radene gir videre (`$n`)");
}

/// Radene står som i forrige gjennomgang: like mange, med samme objekt, og ingen er blitt eller
/// sluttet å være et deloppgavemerke. Svaret er objektene til radene med ny tekst.
fn kept_rows(last: &Last, rows: &[Row]) -> Option<Vec<Option<ObjectId>>> {
    if last.traces.len() != rows.len() || last.start.owns.len() != rows.len() {
        return None;
    }
    let mut new_text = Vec::new();
    for (now, trace) in rows.iter().zip(&last.traces) {
        let before = &trace.saved;
        if now.graphics != before.graphics {
            return None;
        }
        if now.input != before.input {
            if now.is_marker() || before.is_marker() {
                return None;
            }
            new_text.push(now.graphics);
        }
    }
    Some(new_text)
}

/// Kan starten fra forrige gjennomgang brukes om igjen? [`Start`] leser navnet, slaget,
/// foreldrene og definisjonen til objektene og hvilket objekt hver rad viser, ikke verdiene. Den
/// brukes om igjen bare når radene står som sist ([`kept_rows`]), objektene er de samme, og hvert
/// objekt som er endret, har samme navn, slag og foreldre og enten samme definisjon (bare verdien
/// er ny) eller er et fritt punkt eller et tall før og etter: det
/// som endres under draing av et punkt og med en glider. Teksten kan bare være ny i en rad som
/// viser et slikt objekt slik det er nå (`new_text`). Alt annet bygger starten på nytt (#5).
fn same_start(last: &Last, reuse: &Reuse, new_text: &[Option<ObjectId>], c: &Construction) -> bool {
    use setika_expr::{Expr, UnaryOp};
    use setika_geo::Definition as Built;
    let number = |e: &Expr| match e {
        Expr::Number(_) => true,
        Expr::Unary { op: UnaryOp::Neg, expr } => matches!(**expr, Expr::Number(_)),
        _ => false,
    };
    let plain = |d: &Built| match d {
        Built::Expression(e) if number(e.assigned_value().unwrap_or(e)) => true,
        d => d.free_point().is_some(),
    };
    // Objektene står i samme rekkefølge som sist ([`Last::objects`]).
    c.len() == last.objects.len()
        && last.inserted.is_empty()
        && last.forced.is_empty()
        && last.gone.is_empty()
        && new_text.iter().all(|id| {
            id.is_some_and(|id| {
                reuse.at.contains(&id) && c.get(id).is_some_and(|o| plain(&o.definition))
            })
        })
        && c.objects().zip(&last.objects).all(|(now, before)| {
            now.id == before.id
                && (!reuse.at.contains(&now.id)
                    || (before.name == now.name
                        && before.kind == now.kind
                        && before.parents() == now.parents()
                        && (before.definition == now.definition
                            || (plain(&before.definition)
                                && plain(&now.definition)
                                && std::mem::discriminant(&before.definition)
                                    == std::mem::discriminant(&now.definition)))))
        })
}

/// Den gjenbrukte starten er den samme som en ny (bare i debug-bygg).
#[cfg(debug_assertions)]
fn same_as_new(last: &Start, rows: &[Row], c: &Construction) {
    let fresh = Start::new(rows, c);
    assert_eq!(last.companions, fresh.companions, "følgeobjektene i den gjenbrukte starten");
    assert_eq!(last.owns, fresh.owns, "det radene eier i den gjenbrukte starten");
    assert_eq!(
        last.locals.owned, fresh.locals.owned,
        "navnene radene eier i den gjenbrukte starten"
    );
    assert!(
        last.locals.sees_the_same(&fresh.locals),
        "det første raden ser i den gjenbrukte starten"
    );
}
