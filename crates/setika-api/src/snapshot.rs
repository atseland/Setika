//! Alt grensesnittet viser av innholdet etter en endring, i ett svar.
//!
//! Objektene og CAS-radene sendes som endringer (K1 i docs/ytelse.md). Spørreren oppgir merket på
//! listene den har (`Known`), og svaret har bare det som er nytt, endret eller borte siden. Et
//! merke er et løpenummer som aldri gis to ganger, heller ikke etter en omstart av motoren, og
//! motoren husker listene den sendte med det siste ([`Sent`]). Hele lista sendes når merket ikke
//! er det siste motoren ga, og når dokumentet, oppgaven, flaten eller innholdet på flaten er
//! byttet ut, eller noe er angret eller gjort om siden ([`Scope`]). Et objekt eller en rad er
//! endret når JSON-en er en annen enn den som ble sendt, byte for byte.
//!
//! Slik flettes endringene inn (likt i [`apply_objects`], [`apply_rows`] og
//! `ui/src/state/listChanges.ts`):
//! - Objektene: ta bort id-ene i `removed`, bytt ut objektene i `changed` som fantes der de står,
//!   og legg de nye sist, i rekkefølgen de har i `changed`. Står `order` der, er det alle id-ene i
//!   riktig rekkefølge; den sendes bare når reglene over gir en annen.
//! - Radene: kort av eller forleng lista til `len`, og sett hver rad i `changed` på plassen
//!   `index`. Radene har ingen id; plassen er radnummeret.
//!
//! Deloppgavene (K2) og verktøyene sendes bare når de er andre enn dem med merket spørreren oppgir.

use crate::wire::{arguments, reply};
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use setika_expr::Message;

use crate::errors::Reason;

use crate::{
    CasRowDto, DocumentState, ErrorDto, Host, ObjectDto, Subtasks, SurfaceKind, TaskList,
    ToolShelves,
};

/// Merkene på listene spørreren har fra før; tom tekst betyr ingen.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Known {
    pub objects: String,
    pub cas_rows: String,
    pub subtasks: String,
    pub tools: String,
}

/// Objektene: hele lista, eller det som er endret siden merket spørreren oppga.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ObjectList {
    /// Hele lista, i rekkefølge.
    All { items: Vec<ObjectDto> },
    /// Endringene; se modulen for hvordan de flettes inn.
    Changes {
        /// Objektene som er nye eller endret, i rekkefølgen de står i lista.
        changed: Vec<ObjectDto>,
        /// Id-ene til objektene som er borte.
        removed: Vec<u64>,
        /// Alle id-ene i rekkefølge, når den ikke følger av forrige liste.
        order: Option<Vec<u64>>,
    },
}

/// CAS-radene: hele lista, eller det som er endret siden merket spørreren oppga.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RowList {
    /// Hele lista, i rekkefølge.
    All { items: Vec<CasRowDto> },
    /// Endringene; se modulen for hvordan de flettes inn.
    Changes {
        /// Antall rader.
        len: usize,
        /// Radene som er nye eller endret, med plassen de står på (fra 0).
        changed: Vec<RowAt>,
    },
}

/// En rad og plassen den står på i lista, fra 0.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RowAt {
    pub index: usize,
    pub row: CasRowDto,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub objects: ObjectList,
    pub objects_stamp: String,
    pub document: DocumentState,
    /// Oppgavene i dokumentet, til fanene.
    pub tasks: TaskList,
    pub cas_rows: RowList,
    pub cas_stamp: String,
    /// Deloppgavene i den valgte oppgaven og neste ledige merke (P3), eller ingenting når
    /// spørreren har dem.
    pub subtasks: Option<Subtasks>,
    pub subtasks_stamp: String,
    /// Verktøyene brukeren har laget, eller ingenting når spørreren har dem.
    pub tools: Option<ToolShelves>,
    pub tools_stamp: String,
}

/// Det en liste hører til. Er det et annet enn da lista sist ble sendt, sendes hele lista.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Scope {
    document: u64,
    task: u64,
    surface: SurfaceKind,
    /// Innholdet på flaten; nytt etter «Ny», «Åpne» og gjenoppretting.
    generation: u64,
    /// Angre og gjøre om på flaten.
    history: u64,
}

/// En liste slik den sist ble sendt: merket, hva den hørte til, og JSON-en til hvert element.
#[derive(Debug, Clone)]
struct Base<K> {
    stamp: String,
    scope: Scope,
    items: Vec<(K, Json)>,
}

/// JSON-en til et element, delt med neste [`Base`] når elementet er det samme.
type Json = Arc<[u8]>;

/// Et objekt som sendt: id-en og DTO-en. Samme `Arc` som sist betyr samme objekt
/// ([`crate::Session::shown_objects`]), så JSON-en trenger ikke lages på nytt.
#[derive(Debug, Clone)]
struct SentObject {
    id: u64,
    dto: Arc<ObjectDto>,
}

/// Objektene og radene som sist ble sendt med `ui_snapshot`.
#[derive(Debug, Clone, Default)]
pub(crate) struct Sent {
    objects: Option<Base<SentObject>>,
    /// Radene som sendt. Samme `Arc` som sist betyr samme rad ([`crate::Session::shared_cas_rows`]).
    rows: Option<Base<Arc<CasRowDto>>>,
}

/// Et merke ingen liste har hatt før, heller ikke før en omstart: tiden motoren startet og et
/// løpenummer.
fn new_stamp() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    static RUN: OnceLock<String> = OnceLock::new();
    let run = RUN.get_or_init(|| {
        let nanos = web_time::SystemTime::now()
            .duration_since(web_time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        // I nettleseren finnes ingen prosess-id (`process::id` gir panic der); tiden skiller da
        // en omstartet motor fra den forrige.
        #[cfg(target_arch = "wasm32")]
        let process = 0;
        #[cfg(not(target_arch = "wasm32"))]
        let process = std::process::id();
        format!("{nanos:x}-{process:x}")
    });
    format!("{run}.{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

/// Forrige liste, når spørreren har den: samme merke og det samme den hørte til.
fn usable<'a, K>(base: Option<&'a Base<K>>, known: &str, scope: Scope) -> Option<&'a Base<K>> {
    base.filter(|b| !known.is_empty() && b.stamp == known && b.scope == scope)
}

/// Merket for en liste: det samme når ingenting er endret, ellers et nytt.
fn stamp_for<K>(before: Option<&Base<K>>, unchanged: bool) -> String {
    match before {
        Some(base) if unchanged => base.stamp.clone(),
        _ => new_stamp(),
    }
}

fn encode<T: Serialize>(item: &T) -> Result<Json, Message> {
    serde_json::to_vec(item).map(Into::into).map_err(Reason::reason)
}

/// Objektene `items` som endringer siden `base`, når spørreren har den lista. Et objekt med samme
/// `Arc` som i `base` har samme JSON, som da gjenbrukes.
fn objects_since(
    base: Option<&Base<SentObject>>,
    known: &str,
    scope: Scope,
    items: Vec<Arc<ObjectDto>>,
) -> Result<(ObjectList, Base<SentObject>), Message> {
    let mut sent: HashMap<u64, (&Arc<ObjectDto>, &Json)> = HashMap::new();
    let mut at = 0;
    let previous = base.map_or(&[][..], |b| b.items.as_slice());
    let encoded = items
        .iter()
        .map(|o| {
            let id = o.id;
            // Vanligvis står objektet på samme plass som sist; ellers slås det opp på id.
            let same_place = previous.get(at).filter(|(s, _)| s.id == id);
            at += 1;
            let found = match same_place {
                Some((s, json)) => Some((&s.dto, json)),
                None => {
                    if sent.is_empty() {
                        sent = previous.iter().map(|(s, json)| (s.id, (&s.dto, json))).collect();
                    }
                    sent.get(&id).copied()
                }
            };
            let json = match found {
                Some((dto, json)) if Arc::ptr_eq(dto, o) => Arc::clone(json),
                _ => encode(&**o)?,
            };
            Ok((SentObject { id, dto: Arc::clone(o) }, json))
        })
        .collect::<Result<Vec<_>, Message>>()?;
    let owned = |o: &Arc<ObjectDto>| (**o).clone();
    let before = usable(base, known, scope);
    let list = match before {
        None => ObjectList::All { items: items.iter().map(owned).collect() },
        // Ved drag står ID-ene vanligvis i samme rekkefølge.
        Some(base) if base.items.iter().map(|x| x.0.id).eq(encoded.iter().map(|x| x.0.id)) => {
            let changed = items
                .iter()
                .zip(&encoded)
                .zip(&base.items)
                .filter_map(|((item, now), was)| {
                    (!Arc::ptr_eq(&now.1, &was.1) && now.1 != was.1).then(|| owned(item))
                })
                .collect();
            ObjectList::Changes { changed, removed: Vec::new(), order: None }
        }
        Some(base) => {
            let was: HashMap<u64, &[u8]> =
                base.items.iter().map(|(s, json)| (s.id, &**json)).collect();
            let now: HashSet<u64> = encoded.iter().map(|(s, _)| s.id).collect();
            debug_assert_eq!(now.len(), encoded.len(), "to objekter med samme id");
            let removed: Vec<u64> =
                base.items.iter().map(|(s, _)| s.id).filter(|id| !now.contains(id)).collect();
            let changed: Vec<ObjectDto> = items
                .iter()
                .zip(&encoded)
                .filter(|(_, (s, json))| was.get(&s.id) != Some(&&**json))
                .map(|(o, _)| owned(o))
                .collect();
            // Rekkefølgen reglene gir: de som står igjen, så de nye.
            let kept = base.items.iter().map(|(s, _)| s.id).filter(|id| now.contains(id));
            let added = encoded.iter().map(|(s, _)| s.id).filter(|id| !was.contains_key(id));
            let follows = kept.chain(added).eq(encoded.iter().map(|(s, _)| s.id));
            let order = (!follows).then(|| encoded.iter().map(|(s, _)| s.id).collect());
            ObjectList::Changes { changed, removed, order }
        }
    };
    let unchanged = matches!(&list, ObjectList::Changes { changed, removed, order }
        if changed.is_empty() && removed.is_empty() && order.is_none());
    let stamp = stamp_for(before, unchanged);
    Ok((list, Base { stamp, scope, items: encoded }))
}

/// Radene `items` som endringer siden `base`, når spørreren har den lista. En rad med samme `Arc`
/// som på samme plass i `base` har samme JSON, som da gjenbrukes.
fn rows_since(
    base: Option<&Base<Arc<CasRowDto>>>,
    known: &str,
    scope: Scope,
    items: Vec<Arc<CasRowDto>>,
) -> Result<(RowList, Base<Arc<CasRowDto>>), Message> {
    let previous = base.map_or(&[][..], |b| b.items.as_slice());
    let encoded = items
        .into_iter()
        .enumerate()
        .map(|(index, row)| {
            let json = match previous.get(index) {
                Some((was, json)) if Arc::ptr_eq(was, &row) => Arc::clone(json),
                _ => encode(&*row)?,
            };
            Ok((row, json))
        })
        .collect::<Result<Vec<_>, Message>>()?;
    let before = usable(base, known, scope);
    let list = match before {
        None => RowList::All { items: encoded.iter().map(|(row, _)| (**row).clone()).collect() },
        Some(base) => {
            let changed: Vec<RowAt> = encoded
                .iter()
                .enumerate()
                .filter(|(index, (_, json))| {
                    base.items
                        .get(*index)
                        .is_none_or(|(_, was)| !Arc::ptr_eq(was, json) && was != json)
                })
                .map(|(index, (row, _))| RowAt { index, row: (**row).clone() })
                .collect();
            RowList::Changes { len: encoded.len(), changed }
        }
    };
    let unchanged = matches!((&list, before), (RowList::Changes { len, changed }, Some(base))
        if changed.is_empty() && *len == base.items.len());
    let stamp = stamp_for(before, unchanged);
    Ok((list, Base { stamp, scope, items: encoded }))
}

/// Verdien når den er en annen enn den med merket `known`, og merket den har nå.
fn unless_known<T: Serialize>(value: T, known: &str) -> Result<(Option<T>, String), Message> {
    let mut hasher = DefaultHasher::new();
    serde_json::to_string(&value).map_err(Reason::reason)?.hash(&mut hasher);
    let stamp = format!("{:016x}", hasher.finish());
    Ok(((stamp != known).then_some(value), stamp))
}

/// `shown` med objektene i `next` flettet inn, eller `None` når endringene ikke passer.
/// Grensesnittet gjør det samme i `ui/src/state/listChanges.ts`; differensialtesten bruker denne.
#[cfg(test)]
pub(crate) fn apply_objects(shown: &[ObjectDto], next: &ObjectList) -> Option<Vec<ObjectDto>> {
    let ObjectList::Changes { changed, removed, order } = next else {
        let ObjectList::All { items } = next else { unreachable!() };
        return Some(items.clone());
    };
    let had: HashSet<u64> = shown.iter().map(|o| o.id).collect();
    if removed.iter().any(|id| !had.contains(id)) {
        return None;
    }
    let replaced: HashMap<u64, &ObjectDto> = changed.iter().map(|o| (o.id, o)).collect();
    let mut out: Vec<ObjectDto> = shown
        .iter()
        .filter(|o| !removed.contains(&o.id))
        .map(|o| (*replaced.get(&o.id).unwrap_or(&o)).clone())
        .collect();
    out.extend(changed.iter().filter(|o| !had.contains(&o.id)).cloned());
    let Some(order) = order else { return Some(out) };
    if order.len() != out.len() {
        return None;
    }
    let by_id: HashMap<u64, &ObjectDto> = out.iter().map(|o| (o.id, o)).collect();
    order.iter().map(|id| by_id.get(id).map(|o| (*o).clone())).collect()
}

/// Som [`apply_objects`], for radene.
#[cfg(test)]
pub(crate) fn apply_rows(shown: &[CasRowDto], next: &RowList) -> Option<Vec<CasRowDto>> {
    let RowList::Changes { len, changed } = next else {
        let RowList::All { items } = next else { unreachable!() };
        return Some(items.clone());
    };
    let mut out: Vec<Option<CasRowDto>> = shown
        .iter()
        .take(*len)
        .cloned()
        .map(Some)
        .chain(std::iter::repeat(None))
        .take(*len)
        .collect();
    for RowAt { index, row } in changed {
        *out.get_mut(*index)? = Some(row.clone());
    }
    out.into_iter().collect()
}

impl Host {
    /// Det listene i øyeblikksbildet hører til nå.
    fn scope(&self) -> Scope {
        let surface = &self.session.surface;
        Scope {
            document: self.session.document_generation,
            task: self.active_task_id(),
            surface: self.session.selected_surface(),
            generation: surface.generation,
            history: surface.history_moves,
        }
    }

    /// Innholdet slik det vises nå, med objektene og radene som endringer siden merkene i
    /// `known`. Endrer ikke dokumentet, bare hva motoren husker at den har sendt.
    pub fn snapshot(&mut self, known: &Known) -> Result<Snapshot, ErrorDto> {
        let __t0 = std::time::Instant::now();
        let scope = self.scope();
        let __objs = self.session.shown_objects();
        let __t1 = std::time::Instant::now();
        let (objects, objects_base) =
            objects_since(self.sent.objects.as_ref(), &known.objects, scope, __objs)?;
        let __t2 = std::time::Instant::now();
        let __rows = self.session.shared_cas_rows();
        let __t3 = std::time::Instant::now();
        let (cas_rows, rows_base) =
            rows_since(self.sent.rows.as_ref(), &known.cas_rows, scope, __rows)?;
        if std::env::var_os("SETIKA_TID").is_some() {
            eprintln!(
                "snapshot: objects {:?} objekt-diff {:?} rader {:?} rad-diff {:?}",
                __t1 - __t0,
                __t2 - __t1,
                __t3 - __t2,
                __t3.elapsed()
            );
        }
        let (subtasks, subtasks_stamp) = unless_known(self.session.subtasks(), &known.subtasks)?;
        let (tools, tools_stamp) = unless_known(self.custom_tools(), &known.tools)?;
        let snapshot = Snapshot {
            objects_stamp: objects_base.stamp.clone(),
            objects,
            document: self.document_state(),
            tasks: self.task_list(),
            cas_stamp: rows_base.stamp.clone(),
            cas_rows,
            subtasks,
            subtasks_stamp,
            tools,
            tools_stamp,
        };
        // Først når alt er regnet ut: feiler noe over, gjelder det forrige merket fortsatt.
        self.sent = Sent { objects: Some(objects_base), rows: Some(rows_base) };
        Ok(snapshot)
    }
}

#[cfg(test)]
mod differential;

#[derive(Deserialize)]
struct Arguments {
    #[serde(default)]
    known: Known,
}

pub(crate) fn rpc(host: &mut Host, args: Value) -> Result<Value, Message> {
    let a: Arguments = arguments(args)?;
    reply(host.snapshot(&a.known)?)
}
