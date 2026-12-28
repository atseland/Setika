//! Svaret fra et søk (`Answer`), flaggene det setter og delingen av søk mellom punkter som hører til samme graf.

use crate::ObjectId;
use crate::geom::Point2;
use setika_cas::{GraphPoint, GraphPoints, PointKind};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Punktene et søk fant, og det kallerne trenger å vite om svaret.
#[derive(Debug, Clone, Default)]
pub(crate) struct Answer {
    pub points: Vec<Point2>,
    /// Topp eller bunn; ett element per punkt, `None` for nullpunkter og skjæringer.
    pub kinds: Vec<Option<PointKind>>,
    /// Det numeriske søket kan ha oversett løsninger.
    pub incomplete: bool,
    /// Noen av punktene er funnet numerisk.
    pub approximate: bool,
    /// Området det er søkt numerisk i fordi hele tallinja ikke lot seg løse.
    pub searched: Option<(f64, f64)>,
    /// Motoren viste at differansen er null overalt: grafene faller sammen (L3-C-3).
    pub everywhere: bool,
    /// Motoren viste at differansen (eller funksjonen) er null på en hel strekning, blant annet
    /// fra–til (E34 (6)). Da er det ingen punkter å liste opp der.
    pub stretch: Option<(f64, f64)>,
    /// Bare det numeriske søket er gjort fordi en bevegelse pågår; det eksakte svaret kommer når
    /// den slippes (L3-C-4).
    pub coarse: bool,
}

impl Answer {
    pub(crate) fn of(points: Vec<Point2>) -> Self {
        let kinds = vec![None; points.len()];
        Answer { points, kinds, ..Answer::default() }
    }

    /// Svaret fra motoren; `y` er verdien til punktet ved `x`.
    pub(super) fn from_engine(found: &GraphPoints, y: impl Fn(&GraphPoint) -> f64) -> Self {
        Answer {
            points: found.points.iter().map(|p| Point2::new(p.x, y(p))).collect(),
            kinds: found.points.iter().map(|p| p.kind).collect(),
            // Uendelig mange punkter, eller et søk som venter på et utsnitt: punktene er ikke
            // listet opp, så et tomt svar er ikke et bevis for at det ikke finnes noen.
            incomplete: !found.complete || found.needs_view || !found.families.is_empty(),
            approximate: found.approximate,
            searched: found.searched,
            everywhere: found.everywhere,
            stretch: found.stretch,
            coarse: false,
        }
    }

    /// Punktene som oppfyller `keep`.
    pub(super) fn filtered(mut self, keep: impl Fn(&Point2) -> bool) -> Self {
        let (points, kinds): (Vec<_>, Vec<_>) =
            self.points.into_iter().zip(self.kinds).filter(|(p, _)| keep(p)).unzip();
        self.points = points;
        self.kinds = kinds;
        self
    }

    /// Ligger to punkter så tett at koeffisienter i flyttall ikke kan skille dem fra én berøring?
    /// Avrundingen i koeffisientene flytter en dobbel rot med omtrent kvadratroten av den.
    pub(super) fn blurred(&self) -> bool {
        self.points.windows(2).any(|p| near_touch(p[0], p[1]))
    }

    /// Punktene der to som ikke kan skilles ([`Answer::blurred`]), er ett, midt mellom dem.
    pub(super) fn unblurred(mut self) -> Self {
        let mut rows: Vec<(Point2, Option<PointKind>)> = Vec::new();
        for (p, kind) in self.points.into_iter().zip(self.kinds) {
            match rows.last_mut() {
                Some((last, _)) if near_touch(*last, p) => {
                    *last = Point2::new(last.x.midpoint(p.x), last.y.midpoint(p.y));
                }
                _ => rows.push((p, kind)),
            }
        }
        (self.points, self.kinds) = rows.into_iter().unzip();
        self
    }
}

/// Begge koordinatene må ligge tett: en bratt graf møter kurven to steder med nesten samme `x`.
fn near_touch(a: Point2, b: Point2) -> bool {
    let near = |p: f64, q: f64| (q - p).abs() <= 1e-6 * p.abs().max(1.0);
    near(a.x, b.x) && near(a.y, b.y)
}

/// Hva et søk så langt har sagt om svarene.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Flags {
    /// Et numerisk søk kunne ikke se alle løsningene.
    pub incomplete: bool,
    /// Noe er funnet numerisk.
    pub approximate: bool,
    /// Det eksakte søket er utsatt til bevegelsen slippes.
    pub coarse: bool,
}

/// Hvor mange søk så langt som ikke kunne se alle løsningene, som svarte tilnærmet, og som
/// utsatte det eksakte søket. Eies av tilstanden og deles med kladdene den lager, så søk dypt
/// inne i en utregning (i et uttrykk, i et skrevet argument, i et sted) telles der utregningen
/// leser tellerne. Ikke tråd-lokal: parallelle midtpunkter i et sted teller med.
#[derive(Debug, Clone, Default)]
pub(crate) struct Notes(Arc<[AtomicU64; 3]>);

impl Notes {
    fn note(&self, answer: &Answer) {
        for (count, set) in
            self.0.iter().zip([answer.incomplete, answer.approximate, answer.coarse])
        {
            count.fetch_add(u64::from(set), Ordering::Relaxed);
        }
    }

    fn read(&self) -> [u64; 3] {
        [0, 1, 2].map(|i| self.0[i].load(Ordering::Relaxed))
    }

    /// Kjør `run`, og si hva søkene underveis meldte. Kan nøstes.
    pub(crate) fn watching<T>(&self, run: impl FnOnce() -> T) -> (T, Flags) {
        let before = self.read();
        let result = run();
        let after = self.read();
        let flags = Flags {
            incomplete: after[0] != before[0],
            approximate: after[1] != before[1],
            coarse: after[2] != before[2],
        };
        (result, flags)
    }
}

/// Et søk på en graf: slaget, grafene og intervallet.
type Search = (u8, ObjectId, Option<ObjectId>, u64, u64);

thread_local! {
    /// Svarene i den omregningen som pågår, ellers `None`.
    static FOUND: RefCell<Option<HashMap<Search, Answer>>> = const { RefCell::new(None) };
}

/// Mens denne lever, deler punktene på samme graf søket: `Ekstremalpunkt(f)` lager ett punkt per
/// løsning, og hvert av dem ville ellers spurt motoren om hele grafen. Gjelder bare én omregning
/// i avhengighetsrekkefølge, der en graf ikke endres etter at punktene på den er begynt.
pub(crate) struct SharedSearches {
    outermost: bool,
}

impl SharedSearches {
    pub fn begin() -> Self {
        let outermost = FOUND.with_borrow_mut(|f| {
            let first = f.is_none();
            f.get_or_insert_default();
            first
        });
        SharedSearches { outermost }
    }
}

impl Drop for SharedSearches {
    fn drop(&mut self) {
        if self.outermost {
            FOUND.set(None);
        }
    }
}

/// Mens denne lever, huskes ingen søk. Til kladder der samme objekt får nye verdier hele tiden.
pub(crate) struct Unshared(Option<HashMap<Search, Answer>>);

impl Unshared {
    pub fn begin() -> Self {
        Unshared(FOUND.take())
    }
}

impl Drop for Unshared {
    fn drop(&mut self) {
        FOUND.set(self.0.take());
    }
}

/// Svaret på `search`, delt med de andre punktene på grafen mens omregningen pågår. Svaret melder
/// seg til [`Notes::watching`] hver gang det brukes, også når det er husket.
pub(super) fn shared(notes: &Notes, search: Search, find: impl FnOnce() -> Answer) -> Answer {
    let known = FOUND.with_borrow(|f| f.as_ref().and_then(|f| f.get(&search).cloned()));
    let answer = known.unwrap_or_else(|| {
        // Lånet slippes mens det søkes.
        let answer = find();
        FOUND.with_borrow_mut(|f| {
            if let Some(f) = f {
                f.insert(search, answer.clone());
            }
        });
        answer
    });
    notes.note(&answer);
    answer
}

impl Answer {
    /// Svarene fra flere spørringer til ett, stigende etter `x`. Et punkt som to spørringer har
    /// funnet (skjøten mellom to biter), beholdes én gang. To punkter fra samme spørring er to
    /// ulike løsninger, også når de ligger tett (#209).
    pub(super) fn together(parts: impl IntoIterator<Item = Answer>) -> Self {
        let mut all = Answer::default();
        let mut rows: Vec<(Point2, Option<PointKind>)> = Vec::new();
        for part in parts {
            let earlier = rows.len();
            let mut taken = vec![false; earlier];
            for (p, kind) in part.points.iter().copied().zip(part.kinds.iter().copied()) {
                let distance = |i: usize| (rows[i].0.x - p.x).abs();
                let twin = (0..earlier)
                    .filter(|&i| !taken[i] && rows[i].1 == kind)
                    .min_by(|&i, &j| distance(i).total_cmp(&distance(j)))
                    .filter(|&i| distance(i) <= 1e-9 * p.x.abs().max(1.0));
                match twin {
                    Some(i) => taken[i] = true,
                    None => rows.push((p, kind)),
                }
            }
            all.incomplete |= part.incomplete;
            all.approximate |= part.approximate;
            all.everywhere |= part.everywhere;
            all.stretch = all.stretch.or(part.stretch);
            all.coarse |= part.coarse;
            all.searched = match (all.searched, part.searched) {
                (Some((a, b)), Some((c, d))) => Some((a.min(c), b.max(d))),
                (one, other) => one.or(other),
            };
        }
        rows.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
        // Løsninger som er like som flyttall, er ett punkt i figuren.
        rows.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1);
        (all.points, all.kinds) = rows.into_iter().unzip();
        all
    }

    /// Motoren ga ingen svar (feil i uttrykket): ingen punkter, og søket meldes som uferdig.
    pub(super) fn of_none() -> Self {
        Answer { incomplete: true, ..Answer::default() }
    }
}
