//! Hva en rad leste og ga videre sist (`Trace`), og hvilke rader som kan spilles av i stedet for å regnes
//! ut igjen (`Reuse`, `Last`). Eier ikke utregningen (`compute`).

use super::above::Above;
use super::comparison::Basis;
use super::locals::Holds;
use super::memo::Stamp;
use super::row::Row;
use crate::CasRowDto;
use crate::cas::engine::{self, Definition, Definitions};
use crate::cas::names::Names;
use crate::cas::point_answer::PointAnswer;
use setika_expr::Expr;
use setika_geo::{Construction, ObjectId};
use std::collections::{BTreeSet, HashMap, HashSet};

/// Det en rad leste og ga radene under sist den ble regnet ut, så den kan spilles av i stedet
/// for å regnes ut igjen ([`Reuse`]).
#[derive(Clone)]
pub(super) struct Trace {
    /// Raden viser et avrundet eller tilnærmet svar.
    pub(super) approximate: bool,
    /// Verdien raden gir videre, er selv tilnærmet, så radene som bruker den, får `≈`. Et avrundet
    /// svar med en eksakt verdi (`1.5/7`) er ikke det.
    pub(super) inexact: bool,
    /// Det tallet i svaret bygger på, også gjennom navn og `$n`: radene som bruker det,
    /// sammenligner det etter samme regel som raden selv.
    pub(super) basis: Basis,
    /// Sammenligningen raden gir eller gir navn til (`t := p > 0.5`), avgjort.
    pub(super) truth: Option<bool>,
    /// Svaret er en vinkel i Grader overalt og vises med gradtegn (E146); `$n` og navnet raden
    /// definerer, er da også vinkler.
    pub(super) angle: bool,
    /// Raden viser svaret med desimaltall fordi den er satt til det (numerisk modus eller byttet
    /// til desimalform), ikke fordi svaret er langt (D81). `$n` til raden viser da også desimaltall
    /// (T5).
    pub(super) set_to_decimal: bool,
    /// Eleven har bedt om det eksakte svaret, også når det er langt. Gjelder `$n` alene også.
    pub(super) long_exact: bool,
    pub(super) saved: Row,
    /// Det `$n` til raden gir.
    pub(super) result: Option<Expr>,
    /// Løsningene i svaret som punkter, når raden er en kommando som finner punkter på en graf
    /// (D383). Navngivingen av raden leser dem, og radene under får de eksakte punktene (#205).
    pub(super) points: Option<std::sync::Arc<PointAnswer>>,
    /// Spørsmålet raden regnet, med `$n` satt inn (`Løs(x/(x - a) = 0; x)`).
    pub(super) question: Option<Expr>,
    /// `Løs`-kallet svaret kommer fra, også når raden bare gjentar det (`$1`, `m := $1`): det sier
    /// om løsningene er vinkler og at intervallene er alternativer. En liste eleven har skrevet,
    /// ser lik ut, men har ikke noe slikt kall.
    pub(super) solved: Option<Expr>,
    /// Svaret er løsninger (`Løs`, `Nullpunkt`), alene eller gjennom et navn eller `$n`: raden under
    /// leser dem som alternativer og ikke som et likningssett (#274).
    pub(super) solutions: bool,
    /// En sum med bokstav i grensen slik raden står skrevet (`Sum(2k; k, 1, n)`). `$n` setter inn
    /// denne i stedet for `result`, så `Løs($1 = 110)` kan lese antall ledd; `#n` kopierer `result`.
    pub(super) counted: Option<Expr>,
    /// Likningen eller likningssettet raden er skrevet som, når den er en linje (D402).
    pub(super) equation: Option<Expr>,
    /// Objektene i figuren svaret bygger på (`from_figure`), som radene som bruker den, arver.
    pub(super) marks: BTreeSet<String>,
    /// Navnet raden definerer for radene under, om det er en funksjon, om det er en følge og om
    /// det holder et uttrykk ([`holding`]).
    pub(super) passed: Option<(String, bool, bool, Holds)>,
    /// Punktet eller vektoren `$n` til raden er ([`super::locals::shape`]).
    pub(super) shape: Option<Holds>,
    /// #48: raden definerer et navn slik teksten står, uten merket `Row::refused`: ikke definert
    /// over (R-a) og ingen feil teksten alene gir. Feiler den i utregningen med en av
    /// `memo.rs::REFUSING`, avvises definisjonen.
    pub(super) candidate: bool,
    /// Definisjonen av `passed` radene under ser etter raden; `None` når navnet er tatt bort.
    pub(super) after: Option<Definition>,
    /// Definisjonen av `passed` med verdiene til radglidere over satt inn, og de skjulte navnene
    /// den hviler på ([`super::compute`], #124). Bare visningen av definisjonene under bruker den.
    pub(super) valued: Option<(Definition, BTreeSet<String>)>,
    /// Glidernavnene og de frie navnene svaret bærer (#154), for `$n` og navnet raden definerer.
    pub(super) carried: super::carried::Carried,
    /// Punktene raden er den første som nevner som nye (`new_points`).
    pub(super) listed: Vec<ObjectId>,
    /// Navnene raden leser: i teksten, i uttrykket, dem motoren slo opp og objektene svaret
    /// bygger på.
    pub(super) reads: BTreeSet<String>,
    /// Radene den viser til med `$n`.
    pub(super) refs: Vec<usize>,
    /// Gjetningen om at navnet holder et uttrykk, ble rettet med svaret.
    pub(super) corrected: bool,
    /// Glidertilbudet for en vist rad ble prøvd på en kopi av figuren (`wanted_sliders`). Prøven
    /// redigerer objektet raden viser og ser alt som bygger på det, også fra rader under, så raden
    /// regnes alltid ut på nytt.
    pub(super) tried: bool,
}

impl Trace {
    pub(super) fn marker(saved: &Row) -> Trace {
        Trace {
            approximate: false,
            inexact: false,
            basis: Basis::Exact,
            truth: None,
            angle: false,
            set_to_decimal: false,
            long_exact: false,
            saved: saved.clone(),
            result: None,
            points: None,
            question: None,
            solved: None,
            solutions: false,
            counted: None,
            equation: None,
            marks: BTreeSet::new(),
            passed: None,
            shape: None,
            candidate: false,
            after: None,
            valued: None,
            carried: Default::default(),
            listed: Vec::new(),
            reads: BTreeSet::new(),
            refs: Vec::new(),
            corrected: false,
            tried: false,
        }
    }

    /// Gir raden `now` radene under det samme å lese som denne gjorde? Det er punktene den
    /// nevner, og når teksten er endret, navnene og radnumrene i den: andre rader leser teksten
    /// selv (`others_build_on`, `graphics_source`). Navnet den definerer og hva det betyr
    /// (funksjon, følge, holder et uttrykk), sjekkes for hver rad under (`dirty`): radene som
    /// leser det gamle eller det nye navnet, regnes ut på nytt. Om svaret er avrundet, en vinkel
    /// eller vises som desimaltall, leses bare gjennom navnet eller `$n`, så det får de radene med seg.
    pub(super) fn same_for_others(&self, now: &Trace) -> bool {
        self.listed == now.listed
            && (self.saved.input == now.saved.input
                || (words(&self.saved.input) == words(&now.saved.input) && self.refs == now.refs))
    }
}

/// Ordene i teksten som kan være navn: alt mellom tegn som ikke er bokstaver, sifre eller `_`.
/// Navn begynner ikke med et siffer, så sifrene foran et ord (`2x`) er en koeffisient og tas
/// bort; ellers ville `2x` og `3x` se ut som to ulike navn.
pub(super) fn words(text: &str) -> BTreeSet<String> {
    text.split(|ch: char| !(ch.is_alphanumeric() || ch == '_'))
        .map(|w| w.trim_start_matches(|ch: char| ch.is_ascii_digit()))
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Kan navnet være en celle i regnearket (`A1`, `BC12`)? Celler er ikke objekter, så en endring
/// i dem synes ikke i objektene en rad leser.
pub(crate) fn cell_like(name: &str) -> bool {
    let letters = name.bytes().take_while(u8::is_ascii_uppercase).count();
    letters > 0 && name.len() > letters && name.bytes().skip(letters).all(|b| b.is_ascii_digit())
}

/// Leser objektet et navn som kan være en celle i regnearket og ikke er et objekt?
pub(crate) fn reads_cells(o: &setika_geo::GeoObject) -> bool {
    let expressions = o.definition.expr().into_iter().chain(o.effective_expr());
    expressions.flat_map(Expr::free_symbols).any(|n| cell_like(&n))
}

/// Legg til alt som bygger på objektene i `ids` (`parents`, i flere ledd).
pub(crate) fn with_descendants(c: &Construction, ids: &mut HashSet<ObjectId>) {
    if ids.is_empty() {
        return;
    }
    let mut children: HashMap<ObjectId, Vec<ObjectId>> = HashMap::new();
    for o in c.objects() {
        for parent in o.parents() {
            children.entry(*parent).or_default().push(o.id);
        }
    }
    let mut queue: Vec<ObjectId> = ids.iter().copied().collect();
    while let Some(id) = queue.pop() {
        for child in children.get(&id).into_iter().flatten() {
            if ids.insert(*child) {
                queue.push(*child);
            }
        }
    }
}

/// Objektene som er endret siden `seen` (eller er nye), og alt som bygger på dem. `seen` blir
/// objektene slik de er nå. `None` når noen er kommet til eller borte: da kan et navn bety noe annet.
pub(crate) fn changed_since(
    seen: &mut HashMap<ObjectId, setika_geo::GeoObject>,
    c: &Construction,
) -> Option<HashSet<ObjectId>> {
    let mut changed = HashSet::new();
    let mut same_set = seen.len() == c.len();
    for o in c.objects() {
        match seen.get_mut(&o.id) {
            Some(before) if *before == *o => {}
            Some(before) => {
                *before = o.clone();
                changed.insert(o.id);
            }
            None => {
                seen.insert(o.id, o.clone());
                same_set = false;
            }
        }
    }
    if !same_set {
        seen.retain(|id, _| c.get(*id).is_some());
        return None;
    }
    with_descendants(c, &mut changed);
    Some(changed)
}

/// Forrige gjennomgang og det som er endret siden: radene som ikke leser noe av det, spilles av.
///
/// Gjenbruk krever at radene fra sist står på samme plass ([`Last::realigned`] flytter dem etter
/// sletting og innsetting), at objektene fra sist finnes med samme id, navn og slag, og at
/// valgene er de samme. Nye rader kan komme til nederst, og nye objekter etter de gamle. En endret rad regnes ut på nytt. Ellers regnes alt ut.
/// Velg heller å regne en rad for mye enn å spille av en som er feil.
pub(crate) struct Reuse<'a> {
    pub(super) last: &'a Last,
    /// Objektene som er endret siden sist, og alt som bygger på dem.
    changed: HashSet<ObjectId>,
    /// Navnene deres.
    changed_names: BTreeSet<String>,
    /// Objektene fra `last.objects` som er endret (uten det som bygger på dem).
    pub(super) at: HashSet<ObjectId>,
    /// Navnene på objektene som er kommet til siden sist.
    new_names: BTreeSet<String>,
    /// Definisjonene i figuren fra sist, flyttet fra `last` ([`Reuse::figure_definitions`]).
    figure: std::cell::Cell<Definitions>,
}

impl<'a> Reuse<'a> {
    pub(super) fn new(
        last: &'a Last,
        figure: Definitions,
        stamp: Stamp,
        rows: &[Row],
        c: &Construction,
    ) -> Option<Reuse<'a>> {
        if (Stamp { revision: last.stamp.revision, ..stamp }) != last.stamp {
            return None;
        }
        let same_place = |now: &Row, before: &Row| {
            now.graphics == before.graphics
                && now.mode == before.mode
                && now.interpretation == before.interpretation
                && now.flipped == before.flipped
                && now.long_exact == before.long_exact
                && now.included == before.included
                && now.is_marker() == before.is_marker()
        };
        if rows.len() < last.traces.len()
            || rows.iter().zip(&last.traces).any(|(now, t)| !same_place(now, &t.saved))
            || c.len() < last.objects.len()
        {
            return None;
        }
        // Et nytt søkeutsnitt (etter åpning og hver panorering) gir ikke full utregning: radene
        // ser det bare gjennom punktene på grafer, og et punkt som har flyttet seg, er endret
        // under (E10).
        let mut at = HashSet::new();
        let mut changed = HashSet::new();
        // Objektene kjennes igjen på id: angre setter et slettet objekt tilbake på plassen sin.
        let before: HashMap<ObjectId, &setika_geo::GeoObject> =
            last.objects.iter().map(|o| (o.id, o)).collect();
        let mut found = 0;
        let mut new_names = BTreeSet::new();
        for now in c.objects() {
            match before.get(&now.id) {
                Some(before) => {
                    found += 1;
                    if now.name != before.name || now.kind != before.kind {
                        return None;
                    }
                    if now != *before {
                        at.insert(now.id);
                        changed.insert(now.id);
                    }
                }
                None => {
                    changed.insert(now.id);
                    new_names.insert(now.name.clone());
                }
            }
            // Et objekt som leser celler i regnearket, kan regne annerledes med samme definisjon
            // og verdi (`f(x) = A1 x`), og cellene er ingen foreldre: det regnes alltid som endret
            // (Codex F2).
            if reads_cells(now) {
                changed.insert(now.id);
            }
        }
        if found != last.objects.len() {
            return None;
        }
        with_descendants(c, &mut changed);
        let changed_names =
            c.objects().filter(|o| changed.contains(&o.id)).map(|o| o.name.clone()).collect();
        Some(Reuse {
            last,
            changed,
            changed_names,
            at,
            new_names,
            figure: std::cell::Cell::new(figure),
        })
    }

    /// Eier radene andre objekter enn sist? Da ser radene andre navn over seg. En ny rad kan bare
    /// eie nye objekter, eller objekter radene fra sist alt eide.
    pub(super) fn owns_other(&self, owned: &[Vec<String>]) -> bool {
        let before = &self.last.owned;
        if owned.len() < before.len() {
            return true;
        }
        let was_owned = |name: &String| before.iter().any(|names| names.contains(name));
        // En rad som er satt inn siden sist ([`Last::realigned`]), er som en ny rad nederst.
        owned.iter().enumerate().any(|(i, names)| match before.get(i) {
            Some(old) if !self.last.inserted.contains(&i) => names != old,
            _ => !names.iter().all(|n| self.new_names.contains(n) || was_owned(n)),
        })
    }

    /// Definisjonene i figuren ([`engine::definitions`]) og navnene som kan bety noe annet enn
    /// sist. Definisjonene er de fra sist (flyttet hit, ikke kopiert), med de endrede objektene
    /// (og alt som bygger på dem) regnet på nytt. Et objekt som ikke er endret, har samme
    /// definisjon; debug-bygg sammenligner med alle regnet på nytt (E10). Navnene er de endrede
    /// objektene, navnene radene som er tatt bort, ga, og objektene som er borte. Kalles én gang.
    pub(super) fn figure_definitions(&self, c: &Construction) -> (Definitions, BTreeSet<String>) {
        let mut definitions = self.figure.take();
        let mut dirty = self.changed_names.clone();
        dirty.extend(self.last.gone.iter().cloned());
        // Objektene radene som er tatt bort, eide, er borte ([`Last::realigned`]).
        definitions.retain(|name, _| {
            let keep = !self.changed_names.contains(name) && c.find(name).is_some();
            if !keep {
                dirty.insert(name.clone());
            }
            keep
        });
        definitions.extend(engine::definitions_of(
            c,
            c.objects().filter(|o| self.changed.contains(&o.id)),
        ));
        #[cfg(debug_assertions)]
        {
            // Som tekst: et tall som ikke er definert (NaN), er ikke lik seg selv.
            let all = engine::definitions(c);
            assert_eq!(
                format!("{definitions:?}"),
                format!("{all:?}"),
                "definisjonene i figuren fra sist er ikke de samme som regnet på nytt"
            );
        }
        (definitions, dirty)
    }

    /// Kan rad `index` (fra 0) spilles av? Den er den samme, eier de samme objektene, og leser
    /// ingen navn som kan være endret, ingen celler og ingen rad som er regnet ut på nytt.
    pub(super) fn clean(
        &self,
        index: usize,
        saved: &Row,
        owns: &[u64],
        redone: &[bool],
        dirty: &BTreeSet<String>,
    ) -> bool {
        let trace = &self.last.traces[index];
        let changed = |id: ObjectId| self.changed.contains(&id);
        // En rad med feil har kanskje ikke fått sett alt den leser (motoren ga opp underveis), så
        // den regnes alltid ut på nytt (Codex F1).
        !self.last.forced.contains(&index)
            && trace.saved == *saved
            && !trace.tried
            // Et navn på flere tegn som er nytt, borte eller endret, kan endre hvordan teksten
            // deles opp (`2ab`, `axy` med og uten `ax`, `fg(2)`). `reads` har bare delene slik
            // teksten ble delt sist, så navnet letes etter i teksten.
            && !self
                .new_names
                .iter()
                .chain(dirty)
                .any(|n| n.chars().nth(1).is_some() && saved.input.contains(n.as_str()))
            && self.last.dtos[index].error.is_none()
            && self.last.dtos[index].owns == owns
            && !saved.graphics.is_some_and(changed)
            && !owns.iter().any(|id| changed(ObjectId(*id)))
            && !trace
                .refs
                .iter()
                .any(|n| n.checked_sub(1).and_then(|k| redone.get(k)).copied().unwrap_or(false))
            && !trace.reads.iter().any(|n| dirty.contains(n) || cell_like(n))
    }
}

/// Radene slik de sist ble regnet ut, med det som trengs for å bruke dem om igjen.
pub(crate) struct Last {
    pub(super) stamp: Stamp,
    pub(super) dtos: Vec<std::sync::Arc<CasRowDto>>,
    pub(super) traces: Vec<std::sync::Arc<Trace>>,
    /// Objektene i konstruksjonen, i rekkefølgen [`Construction::objects`] gir dem.
    pub(super) objects: Vec<setika_geo::GeoObject>,
    pub(super) figure_definitions: Definitions,
    pub(super) owned: std::sync::Arc<Vec<Vec<String>>>,
    /// Starten gjennomgangen gikk ut fra; brukes om igjen når den ikke kan være endret
    /// (`memo::same_start`).
    pub(super) start: std::sync::Arc<super::start::Start>,
    /// Søkeutsnittet ([`Construction::search_view`]); figurrader kan lete i det.
    pub(super) view: Option<(f64, f64)>,
    pub(super) names: Names,
    pub(super) above: Option<std::sync::Arc<Above>>,
    /// Radene (fra 0) som er satt inn siden sist ([`Last::realigned`]): de har ingen gjennomgang
    /// fra sist, og regnes ut som en ny rad.
    pub(super) inserted: BTreeSet<usize>,
    /// Navnene radene viste objektet til ([`super::compute::Pass::shown`]).
    pub(super) shown: BTreeSet<String>,
    /// Radene (fra 0) som må regnes ut på nytt fordi de er flyttet: de satt inn, og de som
    /// viser til et radnummer.
    pub(super) forced: BTreeSet<usize>,
    /// Navnene radene som er tatt bort, definerte eller skrev: radene som leser dem, regnes ut
    /// på nytt.
    pub(super) gone: BTreeSet<String>,
}

impl Last {
    /// Forrige gjennomgang lagt over `rows` når rader er tatt bort eller satt inn (slette en rad
    /// og objektene som bygger på den, angre slettingen): radene som står som sist, får nye
    /// numre og kan spilles av (E10). Det som er borte, regnes som skrevet om: navnene radene
    /// som er tatt bort, ga eller skrev, er endret, og radene som er satt inn, regnes ut som nye.
    /// Radene som viser til et radnummer, regnes ut på nytt. Med like mange rader som sist,
    /// eller bare nye rader nederst, er gjennomgangen som den var.
    pub(super) fn realigned(mut self, rows: &[Row], c: &Construction) -> Last {
        let old = self.traces.len();
        let new = rows.len();
        let prefix = rows.iter().zip(&self.traces).take_while(|(r, t)| t.saved == **r).count();
        if new == old || prefix == old || old == 0 {
            return self;
        }
        // Radene stilles opp i rekkefølge: en rad som ikke er lik den neste fra sist, er tatt bort
        // når det er flere rader igjen fra sist, ellers satt inn (eller skrevet om).
        let mut from: Vec<Option<usize>> = vec![None; new];
        let mut to: Vec<Option<usize>> = vec![None; old];
        let (mut i, mut j) = (0, 0);
        while i < old && j < new {
            if self.traces[i].saved == rows[j] {
                from[j] = Some(i);
                to[i] = Some(j);
                i += 1;
                j += 1;
            } else if old - i > new - j {
                i += 1;
            } else {
                j += 1;
            }
        }
        let gone: Vec<&Trace> =
            self.traces.iter().zip(&to).filter(|(_, at)| at.is_none()).map(|(t, _)| &**t).collect();
        // Punktene en rad nevner først, står under en annen rad når raden er borte.
        if from.iter().all(Option::is_none) || gone.iter().any(|t| !t.listed.is_empty()) {
            return self;
        }
        // Ordene i radene som er borte, som er navn radene eller figuren har: et kommandonavn
        // (`Strekning`) betyr det samme etterpå.
        let names: HashSet<&str> = self
            .traces
            .iter()
            .filter_map(|t| t.passed.as_ref().map(|(name, ..)| name.as_str()))
            .chain(self.objects.iter().map(|o| o.name.as_str()))
            .collect();
        let mut gone_names = BTreeSet::new();
        for trace in gone {
            gone_names.extend(
                words(&trace.saved.input).into_iter().filter(|w| names.contains(w.as_str())),
            );
            gone_names.extend(trace.passed.as_ref().map(|(name, ..)| name.clone()));
        }
        self.gone = gone_names;
        let mut traces = Vec::with_capacity(new);
        let mut dtos = Vec::with_capacity(new);
        let mut owned = Vec::with_capacity(new);
        for (index, at) in from.iter().enumerate() {
            let Some(at) = *at else {
                // Satt inn: regnes ut som en ny rad. Plassen fylles med et svar som ikke brukes.
                traces.push(std::sync::Arc::new(Trace::marker(&rows[index])));
                dtos.push(self.dtos[0].clone());
                owned.push(Vec::new());
                self.inserted.insert(index);
                self.forced.insert(index);
                continue;
            };
            let trace = self.traces[at].clone();
            let mut dto = std::sync::Arc::clone(&self.dtos[at]);
            // `$n` med samme tekst viser nå til en annen rad når raden den viste til, er borte
            // eller har fått nytt nummer.
            if trace.refs.iter().any(|n| {
                n.checked_sub(1).and_then(|k| to.get(k).copied().flatten()) != n.checked_sub(1)
            }) {
                self.forced.insert(index);
            }
            // Raden et navn er definert i, og lesingen av `a = 3`, har radnumre.
            if at != index && (dto.defined_in.is_some() || dto.interpretation.is_some()) {
                self.forced.insert(index);
            }
            if dto.row != index + 1 {
                std::sync::Arc::make_mut(&mut dto).row = index + 1;
            }
            traces.push(trace);
            dtos.push(dto);
            owned.push(self.owned[at].clone());
        }
        self.traces = traces;
        self.dtos = dtos;
        self.owned = std::sync::Arc::new(owned);
        // Objektene radene som er tatt bort, eide, er borte, også de uten navn i teksten (`A` for
        // `(1, 2)`, sidene i en mangekant): radene som leser dem, regnes ut på nytt.
        let ids: HashSet<ObjectId> = c.objects().map(|o| o.id).collect();
        self.gone
            .extend(self.objects.iter().filter(|o| !ids.contains(&o.id)).map(|o| o.name.clone()));
        self.objects.retain(|o| ids.contains(&o.id));
        self.names = Names::default();
        self.above = None;
        self
    }
}
