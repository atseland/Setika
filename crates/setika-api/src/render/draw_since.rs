//! Tegnelisten som endringer: `draw_list` med merket (`known`) til lista grensesnittet viser, får
//! bare det som er nytt siden den. Under draing i en stor fil er lista flere hundre kB, mens ett
//! steg endrer noen få objekter (docs/ytelse.md, «Trinnvis tegneliste»).
//!
//! Lista deles i biter: elementer etter hverandre med samme `object` (rutenett og akser har ingen).
//! En bit som er lik en bit med samme objekt i forrige liste, sendes som et område av den
//! ([`DrawPart::Keep`]); resten sendes ([`DrawPart::New`]). Grensesnittet setter lista sammen av
//! bitene i rekkefølge (`ui/src/graphics/drawChanges.ts`, [`apply`] her). Likheten er på
//! elementene selv, så svaret er riktig uansett hva som har endret seg siden: dokument, oppgave,
//! flate eller utsnitt.
//!
//! Motoren husker de siste listene den har sendt per visning, ikke bare den siste: Tauri-køen lar
//! en nyere tegning ta en eldre tegnings plass (`src-tauri/src/coalesce.rs`), så grensesnittet kan
//! spørre med et merke som er én liste eldre enn den motoren sendte sist.

use std::collections::{HashMap, VecDeque};
use std::ops::Range;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::dto::DrawItem;

/// En bit av den nye lista.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DrawPart {
    /// `len` elementer fra plass `start` i lista med merket `base`.
    Keep { start: usize, len: usize },
    /// De neste `len` elementene i `items` i svaret.
    New { len: usize },
}

/// Lister som er sendt, per visning: de nyeste sist.
#[derive(Debug, Default)]
pub(crate) struct SentDraws {
    lists: VecDeque<Sent>,
}

#[derive(Debug)]
struct Sent {
    view: String,
    stamp: String,
    items: Arc<Vec<DrawItem>>,
}

/// Så mange lister huskes per visning.
const KEPT: usize = 3;

/// Svaret til `draw_list`, før utsnittets desimaler legges til.
#[derive(Debug, Default)]
pub(crate) struct DrawReply {
    /// Hele lista, eller elementene [`DrawPart::New`] viser til.
    pub items: Vec<DrawItem>,
    pub stamp: String,
    /// Merket til lista bitene viser til; `None` når `items` er hele lista.
    pub base: Option<String>,
    pub parts: Option<Vec<DrawPart>>,
}

impl SentDraws {
    /// Svaret for `items` i visningen `view`, som endringer når lista med merket `known` huskes.
    pub(crate) fn reply(
        &mut self,
        view: &str,
        known: Option<&str>,
        items: Vec<DrawItem>,
    ) -> DrawReply {
        let stamp = crate::snapshot::new_stamp();
        let items = Arc::new(items);
        let base = known.and_then(|k| self.lists.iter().find(|s| s.view == view && s.stamp == k));
        let changes = base.and_then(|b| diff(&b.items, &items).map(|d| (b.stamp.clone(), d)));
        let reply = match changes {
            Some((base, (new, parts))) => {
                DrawReply { items: new, stamp: stamp.clone(), base: Some(base), parts: Some(parts) }
            }
            None => DrawReply {
                items: items.as_ref().clone(),
                stamp: stamp.clone(),
                base: None,
                parts: None,
            },
        };
        self.lists.push_back(Sent { view: view.to_owned(), stamp, items });
        if self.lists.iter().filter(|s| s.view == view).count() > KEPT {
            let oldest = self.lists.iter().position(|s| s.view == view).expect("finnes");
            self.lists.remove(oldest);
        }
        reply
    }
}

/// Bitene i lista: elementer etter hverandre med samme objekt.
fn runs(items: &[DrawItem]) -> Vec<(Option<u64>, Range<usize>)> {
    let mut out: Vec<(Option<u64>, Range<usize>)> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let key = object(item);
        match out.last_mut() {
            Some((last, range)) if *last == key => range.end = i + 1,
            _ => out.push((key, i..i + 1)),
        }
    }
    out
}

fn object(item: &DrawItem) -> Option<u64> {
    match item {
        DrawItem::Polyline { object, .. }
        | DrawItem::Point { object, .. }
        | DrawItem::Polygon { object, .. }
        | DrawItem::Circle { object, .. }
        | DrawItem::Marker { object, .. }
        | DrawItem::Region { object, .. } => *object,
        DrawItem::TextBox { object, .. }
        | DrawItem::Slider { object, .. }
        | DrawItem::Dots { object, .. }
        | DrawItem::Ghost { object, .. } => Some(*object),
        DrawItem::Text { .. } | DrawItem::Background { .. } => None,
    }
}

/// `next` som biter av `base` og nye elementer, eller `None` når ingenting kan gjenbrukes.
fn diff(base: &[DrawItem], next: &[DrawItem]) -> Option<(Vec<DrawItem>, Vec<DrawPart>)> {
    let mut old: HashMap<Option<u64>, VecDeque<Range<usize>>> = HashMap::new();
    for (key, range) in runs(base) {
        old.entry(key).or_default().push_back(range);
    }
    let mut new = Vec::new();
    let mut parts: Vec<DrawPart> = Vec::new();
    let mut kept = false;
    for (key, range) in runs(next) {
        let same = old
            .get_mut(&key)
            .and_then(VecDeque::pop_front)
            .filter(|o| base[o.clone()] == next[range.clone()]);
        match (same, parts.last_mut()) {
            (Some(o), Some(DrawPart::Keep { start, len })) if *start + *len == o.start => {
                *len += o.len();
                kept = true;
            }
            (Some(o), _) => {
                parts.push(DrawPart::Keep { start: o.start, len: o.len() });
                kept = true;
            }
            (None, Some(DrawPart::New { len })) => {
                *len += range.len();
                new.extend_from_slice(&next[range]);
            }
            (None, _) => {
                parts.push(DrawPart::New { len: range.len() });
                new.extend_from_slice(&next[range]);
            }
        }
    }
    kept.then_some((new, parts))
}

/// Lista grensesnittet setter sammen av `base` og svaret; `None` når bitene ikke passer.
#[cfg(test)]
pub(crate) fn apply(
    base: &[DrawItem],
    items: &[DrawItem],
    parts: &[DrawPart],
) -> Option<Vec<DrawItem>> {
    let mut out = Vec::new();
    let mut at = 0;
    for part in parts {
        match *part {
            DrawPart::Keep { start, len } => out.extend_from_slice(base.get(start..start + len)?),
            DrawPart::New { len } => {
                out.extend_from_slice(items.get(at..at + len)?);
                at += len;
            }
        }
    }
    (at == items.len()).then_some(out)
}

#[cfg(test)]
mod tests;
