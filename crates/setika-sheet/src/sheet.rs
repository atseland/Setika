//! Regnearkmodellen, avhengighetsgrafen og omregningen.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use setika_expr::format::Precision;
use setika_expr::{Env, ParseContext};

use crate::aggregate::Aggregates;
use crate::error::CellError;
use crate::format::{CellFormat, exchange_number, format_number};
use crate::formula::{Formula, compile, explain_missing_function};
use crate::functions::Scope;
use crate::number::{WrittenNumber, parse_number, parse_percent};
use crate::refs::{CellRange, CellRef, MAX_ROWS};
use crate::scan::{primes_after, with_renamed, with_upper_references};

/// Den utregnede verdien i en celle.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Value {
    #[default]
    Empty,
    /// Alltid et endelig tall.
    Number(f64),
    Text(String),
    Interval(String, f64, f64),
    Error(CellError),
}

impl Value {
    pub fn number(&self) -> Option<f64> {
        match self {
            Value::Number(v) => Some(*v),
            _ => None,
        }
    }
}

/// Innholdet deles mellom kopier av arket, så en kopi (angreloggen, omregning) er billig.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) enum Content {
    #[default]
    Blank,
    Number(f64),
    Text(Arc<str>),
    Formula(Arc<Formula>),
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Cell {
    pub input: Arc<str>,
    pub format: CellFormat,
    pub content: Content,
    pub value: Value,
}

/// Et regneark. Hver endring regner om cellene som berøres og returnerer dem.
#[derive(Debug, Clone, Default)]
pub struct Sheet {
    pub(crate) cells: BTreeMap<CellRef, Cell>,
    pub(crate) context: Arc<ParseContext>,
    /// Celle → formler som viser til den enkeltvis.
    dependents: Arc<HashMap<CellRef, BTreeSet<CellRef>>>,
    /// Radsegment i en kolonne → formler med et område som dekker segmentet.
    range_dependents: Arc<RangeDependents>,
    /// Eksternt navn → formler som bruker det.
    external_dependents: Arc<HashMap<String, BTreeSet<CellRef>>>,
}

/// Kolonne → radsegment → formler med et område som dekker segmentet.
///
/// Segmentene er nodene i et binærtre over radene (rota er 1, barna til `n` er `2n` og `2n+1`,
/// raden `r` er bladet `LEAVES + r`). Et område deles i høyst et titalls segmenter, og i grafen
/// er segmentene egne noder: en celle peker på nærmeste segment over seg, segmentet på det neste
/// og på formlene sine. Med en kant for hver celle i hvert område ville en kolonne med løpende
/// summer gitt kvadratisk mange kanter.
type RangeDependents = HashMap<u16, HashMap<u32, BTreeSet<CellRef>>>;

pub(crate) const LEAVES: u32 = (MAX_ROWS as u32).next_power_of_two();

/// Segmentene som sammen dekker radene `first..=last`.
pub(crate) fn segments(first: u16, last: u16) -> impl Iterator<Item = u32> {
    let (mut low, mut high) = (LEAVES + u32::from(first), LEAVES + u32::from(last) + 1);
    let mut out = Vec::new();
    while low < high {
        if low & 1 == 1 {
            out.push(low);
            low += 1;
        }
        if high & 1 == 1 {
            high -= 1;
            out.push(high);
        }
        low >>= 1;
        high >>= 1;
    }
    out.into_iter()
}

/// En node i avhengighetsgrafen, se [`Sheet::for_each_dependent`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GraphNode {
    Cell(CellRef),
    /// En samling formler med områder over de samme radene. Den har ingen verdi selv.
    Segment(Segment),
}

/// Et radsegment i en kolonne.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Segment {
    column: u16,
    index: u32,
}

/// Teksten med komma rett mellom to sifre skrevet som punktum: `0,5; 1` blir `0.5; 1`.
fn points_for_decimal_commas(s: &str) -> String {
    let b = s.as_bytes();
    s.char_indices()
        .map(|(i, c)| {
            let between =
                i > 0 && i + 1 < b.len() && b[i - 1].is_ascii_digit() && b[i + 1].is_ascii_digit();
            if c == ',' && between { '.' } else { c }
        })
        .collect()
}

fn interval(raw: &str) -> Option<Value> {
    let text = raw.trim();
    let inner = text.strip_prefix(['[', '<', '⟨'])?.strip_suffix([']', '>', '⟩'])?;
    let parts: Vec<&str> = inner.split([',', ';']).collect();
    let numbers = parts.iter().all(|p| parse_number(p).is_some());
    match parts[..] {
        [a, b] if numbers => {
            let (a, b) = (parse_number(a)?, parse_number(b)?);
            (a < b).then(|| Value::Interval(raw.to_owned(), a, b))
        }
        // Et desimalkomma i en av grensene, som i [0,5, 1>, [1, 2,5> og [0,5; 1>: med punktum
        // er det to tall skilt med `, ` eller `;`. Det blir ikke stille tekst, men en melding om
        // å bruke punktum (E44 (2)). `[1,2,3]` er fortsatt tekst.
        _ if numbers => {
            let fixed = points_for_decimal_commas(inner);
            let bounds: Vec<&str> = fixed.split([',', ';']).collect();
            (fixed != inner
                && bounds.len() == 2
                && bounds.iter().all(|p| parse_number(p).is_some()))
            .then(|| Value::Error(CellError::Syntax(setika_expr::msg!("cell.interval"))))
        }
        _ => None,
    }
}

static EMPTY: Value = Value::Empty;

impl Sheet {
    pub fn new() -> Self {
        Self::default()
    }

    /// Råteksten i cellen (tom for tomme celler).
    pub fn input(&self, c: CellRef) -> &str {
        self.cells.get(&c).map_or("", |cell| &*cell.input)
    }

    /// Formelen i cellen, når den har en.
    pub(crate) fn formula(&self, c: CellRef) -> Option<&Formula> {
        match &self.cells.get(&c)?.content {
            Content::Formula(formula) => Some(formula),
            _ => None,
        }
    }

    pub fn value(&self, c: CellRef) -> &Value {
        self.cells.get(&c).map_or(&EMPTY, |cell| &cell.value)
    }

    pub fn format(&self, c: CellRef) -> CellFormat {
        self.cells.get(&c).map_or_else(CellFormat::default, |cell| cell.format)
    }

    /// Cellen som et tall for resten av appen: tomme celler og feil er udefinerte (NaN), og
    /// tekst er ikke et tall (`None`). Inne i en formel regnes en tom celle derimot som 0.
    pub fn reference_value(&self, c: CellRef) -> Option<f64> {
        match self.value(c) {
            Value::Number(v) => Some(*v),
            Value::Empty | Value::Error(_) => Some(f64::NAN),
            Value::Text(_) | Value::Interval(..) => None,
        }
    }

    /// Teksten cellen viser med standard nøyaktighet.
    pub fn display_text(&self, c: CellRef) -> String {
        self.display_with(c, Precision::Standard)
    }

    /// Teksten cellen viser når dokumentet har valgt `precision`.
    pub fn display_with(&self, c: CellRef, precision: Precision) -> String {
        let f = self.format(c);
        self.text_of(c, |v, decimals| {
            let mut text = format_number(if f.percent { v * 100. } else { v }, decimals, precision);
            if f.thousands && text.is_ascii() && !text.contains('e') {
                let end = text.find('.').unwrap_or(text.len());
                let start = usize::from(text.starts_with('-'));
                for at in (start + 1..end).rev().skip(2).step_by(3) {
                    text.insert(at, ' ');
                }
            }
            if f.percent {
                text.push('%');
            }
            text
        })
    }

    /// Skrivemåtene cellen kan vise tallet med når det ikke får plass, fra den lengste: bare for
    /// «Automatisk» desimaler (uten prosent og tusenskille) når dokumentet runder til desimaler
    /// (#67). Tom ellers; da viser cellen [`Sheet::display_with`] eller `###`.
    pub fn fitting_texts(&self, c: CellRef, precision: Precision) -> Vec<String> {
        let f = self.format(c);
        match (self.value(c), precision.decimals()) {
            (Value::Number(v), Some(digits))
                if f.decimals.is_none() && !f.percent && !f.thousands =>
            {
                crate::format::fitting_texts(*v, digits)
            }
            _ => Vec::new(),
        }
    }

    /// Verdien som tekst til utklippstavlen: kan limes inn og leses igjen, uavhengig av avrundingen i
    /// dokumentet. En prosentcelle gir tallet, med de samme sifrene som i prosenten (`26%` er 0.26).
    pub fn exchange_text(&self, c: CellRef) -> String {
        let extra = if self.format(c).percent { 2 } else { 0 };
        self.text_of(c, |v, decimals| exchange_number(v, decimals.map(|d| d.saturating_add(extra))))
    }

    fn text_of(&self, c: CellRef, number: impl Fn(f64, Option<u8>) -> String) -> String {
        match self.value(c) {
            Value::Empty => String::new(),
            Value::Number(v) => number(*v, self.format(c).decimals),
            Value::Text(t) | Value::Interval(t, ..) => t.clone(),
            Value::Error(e) => e.code().to_owned(),
        }
    }

    /// Alle celler med innhold eller formatering, radvis.
    pub fn cells(&self) -> impl Iterator<Item = CellRef> {
        self.cells.keys().copied()
    }

    /// Minste område fra `A1` som dekker alt innhold.
    pub fn used_range(&self) -> Option<CellRange> {
        let filled = || self.cells.iter().filter(|(_, c)| !c.input.is_empty()).map(|(r, _)| *r);
        let col = filled().map(CellRef::col).max()?;
        let row = filled().map(CellRef::row).max()?;
        Some(CellRange::new(CellRef::new(0, 0)?, CellRef::new(col, row)?))
    }

    /// Sett råteksten i en celle. Tom tekst tømmer cellen (formateringen beholdes).
    pub fn set(&mut self, c: CellRef, input: &str, external: &dyn Env) -> Vec<CellRef> {
        self.set_many([(c, input)], external)
    }

    /// Sett mange celler slik de er skrevet eller limt inn, med én felles omregning. Tall med
    /// mellomrom, prosenter og celler med små bokstaver gjøres om til formen arket lagrer.
    pub fn set_many<S: AsRef<str>>(
        &mut self,
        inputs: impl IntoIterator<Item = (CellRef, S)>,
        external: &dyn Env,
    ) -> Vec<CellRef> {
        let mut changed = Vec::new();
        for (c, typed) in inputs {
            let input = typed.as_ref();
            // `1 234` lagres som `1234`, så alt som leser råteksten, leser det samme tallet.
            let plain = match WrittenNumber::read(input) {
                Some(WrittenNumber::Plain(number)) if parse_percent(input).is_none() => {
                    Some(number)
                }
                _ => None,
            };
            let formula = input.trim_start().strip_prefix('=');
            let upper = formula
                .and_then(|body| with_upper_references(body, &self.context))
                .map(|body| format!("={body}"));
            let input = plain.or(upper);
            let input = input.as_deref().unwrap_or(typed.as_ref());
            if self.format(c).percent && parse_number(input).is_some_and(|n| n.abs() >= 1.) {
                self.store(c, &format!("{}%", input.trim_end()));
            } else {
                self.store(c, input);
            }
            if input.trim_end().ends_with('%')
                && let Some(cell) = self.cells.get_mut(&c)
                && matches!(cell.content, Content::Number(_))
            {
                cell.format.percent = true;
            }
            changed.push(c);
        }
        self.recalculate_from(changed, external)
    }

    /// Legg inn råtekst fra et lagret ark, uendret.
    pub fn restore<S: AsRef<str>>(
        &mut self,
        inputs: impl IntoIterator<Item = (CellRef, S)>,
        external: &dyn Env,
    ) {
        let mut changed = Vec::new();
        for (c, input) in inputs {
            self.store(c, input.as_ref());
            changed.push(c);
        }
        self.recalculate_from(changed, external);
    }

    /// Tøm innholdet i et område.
    pub fn clear(&mut self, range: CellRange, external: &dyn Env) -> Vec<CellRef> {
        let cells: Vec<CellRef> =
            self.cells.keys().copied().filter(|c| range.contains(*c)).collect();
        self.set_many(cells.into_iter().map(|c| (c, "")), external)
    }

    /// Endre formateringen i alle cellene i et område.
    pub fn update_format(&mut self, range: CellRange, change: impl Fn(&mut CellFormat)) {
        for c in range.cells() {
            let mut format = self.format(c);
            change(&mut format);
            self.set_format(c, format);
        }
    }

    pub fn set_format(&mut self, c: CellRef, format: CellFormat) {
        if format.is_default() && !self.cells.contains_key(&c) {
            return;
        }
        self.cells.entry(c).or_default().format = format;
        self.prune(c);
    }

    /// Navnene appen har definert, så formler tolker f.eks. `x(A)` og brukerfunksjoner riktig.
    /// Bare formlene som kan lese navn ([`Formula::reads_names`]), tolkes og regnes på nytt, med
    /// det som bygger på dem; resten tolkes likt med alle navnesett. Et nytt objekt i en stor fil
    /// tolket ellers alle formlene (E10).
    pub fn set_parse_context(&mut self, context: ParseContext, external: &dyn Env) -> Vec<CellRef> {
        self.context = Arc::new(context);
        let named: Vec<CellRef> = self
            .cells
            .iter()
            .filter(|(_, x)| matches!(&x.content, Content::Formula(f) if f.reads_names()))
            .map(|(c, _)| *c)
            .collect();
        for &c in &named {
            self.unlink(c);
            let content = self.classify(&self.cells[&c].input);
            // En formel som tolkes likt, beholder den delte utgaven (se `rebuild`).
            if let Some(cell) = self.cells.get_mut(&c)
                && cell.content != content
            {
                cell.content = content;
            }
            self.link(c);
        }
        let changed = self.recalculate_from(named, external);
        #[cfg(debug_assertions)]
        if self.cells.len() <= 200 {
            let mut full = self.clone();
            full.rebuild(external);
            debug_assert!(self.same_as(&full), "arket tolket ikke alle formlene som leser navn");
        }
        changed
    }

    /// Regn om alle celler.
    pub fn recalculate(&mut self, external: &dyn Env) -> Vec<CellRef> {
        let all: Vec<CellRef> = self.cells.keys().copied().collect();
        self.recalculate_from(all, external)
    }

    /// Regn om formlene som bruker noen av de eksterne navnene, og alt som bygger på dem.
    pub fn recalculate_external<'n>(
        &mut self,
        names: impl IntoIterator<Item = &'n str>,
        external: &dyn Env,
    ) -> Vec<CellRef> {
        let seeds: Vec<CellRef> = names.into_iter().flat_map(|n| self.users_of(n)).collect();
        self.recalculate_from(seeds, external)
    }

    /// Formlene som bruker navnet utenfor regnearket.
    pub fn users_of(&self, name: &str) -> impl Iterator<Item = CellRef> {
        self.external_dependents.get(name).into_iter().flatten().copied()
    }

    /// Formlene som bruker `old` eller `old'`, med navnet byttet til `new`.
    pub fn with_new_name(&self, old: &str, new: &str) -> Vec<(CellRef, String)> {
        self.external_dependents
            .iter()
            .filter(|(name, _)| primes_after(name, old).is_some())
            .flat_map(|(_, users)| users.iter().copied())
            .collect::<BTreeSet<CellRef>>()
            .into_iter()
            .filter_map(|c| {
                let input = self.input(c);
                let body = input.trim_start().strip_prefix('=')?;
                Some((c, format!("={}", with_renamed(body, old, new, &self.context)?)))
            })
            .collect()
    }

    /// Navnene utenfor regnearket som formlene bruker.
    pub fn external_names(&self) -> BTreeSet<&str> {
        self.external_dependents.keys().map(String::as_str).collect()
    }

    /// Har arkene samme råtekst og formatering? Verdiene sammenlignes ikke.
    pub fn same_content(&self, other: &Sheet) -> bool {
        self.cells.len() == other.cells.len()
            && self
                .cells
                .iter()
                .zip(&other.cells)
                .all(|((a, x), (b, y))| a == b && x.input == y.input && x.format == y.format)
    }

    /// Tallene i et område, radvis. Annet innhold hoppes over.
    pub fn column_values(&self, range: CellRange) -> Vec<f64> {
        let mut out = Vec::new();
        self.for_each_value(range, |v| out.extend(v.number()));
        out
    }

    /// Verdiene i de utfylte cellene i et område, radvis.
    pub(crate) fn for_each_value(&self, range: CellRange, mut f: impl FnMut(&Value)) {
        self.for_each_cell(range, |_, v| f(v));
    }

    /// Den siste raden med en lagret celle.
    pub(crate) fn last_row(&self) -> Option<u16> {
        self.cells.last_key_value().map(|(at, _)| at.row())
    }

    /// De utfylte cellene i et område med verdiene sine, radvis.
    pub(crate) fn for_each_cell(&self, range: CellRange, mut f: impl FnMut(CellRef, &Value)) {
        let Some((last, _)) = self.cells.last_key_value() else {
            return;
        };
        let (start, end) = (range.start(), range.end());
        let bottom = end.row().min(last.row());
        let Some(last) = CellRef::new(end.col(), bottom) else {
            return;
        };
        // Cellene ligger radvis. Ett gjennomløp er mye billigere enn ett oppslag per rad, men
        // lange strekk utenfor kolonnene hoppes over med et nytt oppslag.
        let mut from = start;
        'seek: while start.row() <= bottom && from <= last {
            let mut outside = 0;
            for (at, cell) in self.cells.range(from..=last) {
                if (start.col()..=end.col()).contains(&at.col()) {
                    outside = 0;
                    f(*at, &cell.value);
                    continue;
                }
                outside += 1;
                if outside > 8 {
                    let row = at.row() + u16::from(at.col() > end.col());
                    let Some(next) = CellRef::new(start.col(), row) else { break };
                    from = next;
                    continue 'seek;
                }
            }
            break;
        }
    }

    /// Lagre råteksten og oppdater grafen, uten å regne om.
    pub(crate) fn store(&mut self, c: CellRef, input: &str) {
        let content = self.classify(input);
        self.unlink(c);
        let cell = self.cells.entry(c).or_default();
        cell.input = match content {
            Content::Blank => Arc::default(),
            _ => input.into(),
        };

        cell.content = content;
        self.link(c);
        self.prune(c);
    }

    fn prune(&mut self, c: CellRef) {
        if self.cells.get(&c).is_some_and(|x| x.input.is_empty() && x.format.is_default()) {
            self.cells.remove(&c);
        }
    }

    fn classify(&self, input: &str) -> Content {
        if input.trim().is_empty() {
            Content::Blank
        } else if let Some(body) = input.trim_start().strip_prefix('=') {
            Content::Formula(Arc::new(compile(body, &self.context)))
        } else if let Some(text) = input.strip_prefix('\'') {
            Content::Text(text.into())
        } else if let Some(v) = parse_percent(input) {
            Content::Number(v)
        } else {
            Content::Text(input.into())
        }
    }

    pub(crate) fn link(&mut self, c: CellRef) {
        let Some(Content::Formula(f)) = self.cells.get(&c).map(|x| &x.content) else {
            return;
        };
        // Grafen deles med kopier til den faktisk endres.
        if !f.cells.is_empty() {
            let dependents = Arc::make_mut(&mut self.dependents);
            for p in &f.cells {
                dependents.entry(*p).or_default().insert(c);
            }
        }
        if !f.ranges.is_empty() {
            let ranges = Arc::make_mut(&mut self.range_dependents);
            for r in &f.ranges {
                for col in r.start().col()..=r.end().col() {
                    let column = ranges.entry(col).or_default();
                    for segment in segments(r.start().row(), r.end().row()) {
                        column.entry(segment).or_default().insert(c);
                    }
                }
            }
        }
        if !f.external.is_empty() {
            let external = Arc::make_mut(&mut self.external_dependents);
            for name in &f.external {
                external.entry(name.clone()).or_default().insert(c);
            }
        }
    }

    pub(crate) fn unlink(&mut self, c: CellRef) {
        let Some(Content::Formula(f)) = self.cells.get(&c).map(|x| &x.content) else {
            return;
        };
        if !f.cells.is_empty() {
            let dependents = Arc::make_mut(&mut self.dependents);
            for p in &f.cells {
                if let Some(set) = dependents.get_mut(p) {
                    set.remove(&c);
                    if set.is_empty() {
                        dependents.remove(p);
                    }
                }
            }
        }
        if !f.ranges.is_empty() {
            let ranges = Arc::make_mut(&mut self.range_dependents);
            for r in &f.ranges {
                for col in r.start().col()..=r.end().col() {
                    let Some(column) = ranges.get_mut(&col) else { continue };
                    for segment in segments(r.start().row(), r.end().row()) {
                        if let Some(set) = column.get_mut(&segment) {
                            set.remove(&c);
                            if set.is_empty() {
                                column.remove(&segment);
                            }
                        }
                    }
                    if column.is_empty() {
                        ranges.remove(&col);
                    }
                }
            }
        }
        if !f.external.is_empty() {
            let external = Arc::make_mut(&mut self.external_dependents);
            for name in &f.external {
                if let Some(set) = external.get_mut(name) {
                    set.remove(&c);
                    if set.is_empty() {
                        external.remove(name);
                    }
                }
            }
        }
    }

    /// Det som bygger direkte på noden, innad i arket. Veien fra en celle til formlene som bruker
    /// den i et område, går gjennom segmentnoder, så grafen vokser lineært med formlene.
    pub fn for_each_dependent(&self, node: GraphNode, mut f: impl FnMut(GraphNode)) {
        // Nærmeste segment med formler, fra `segment` og oppover.
        let covering = |col: u16, mut segment: u32| {
            let column = self.range_dependents.get(&col)?;
            while segment > 0 {
                if column.contains_key(&segment) {
                    return Some(GraphNode::Segment(Segment { column: col, index: segment }));
                }
                segment >>= 1;
            }
            None
        };
        match node {
            GraphNode::Cell(c) => {
                if let Some(set) = self.dependents.get(&c) {
                    set.iter().for_each(|&d| f(GraphNode::Cell(d)));
                }
                covering(c.col(), LEAVES + u32::from(c.row())).into_iter().for_each(f);
            }
            GraphNode::Segment(Segment { column, index }) => {
                let set = self.range_dependents.get(&column).and_then(|c| c.get(&index));
                set.into_iter().flatten().for_each(|&d| f(GraphNode::Cell(d)));
                covering(column, index >> 1).into_iter().for_each(f);
            }
        }
    }

    /// Samme innhold, verdier og graf som `other`: det en full [`Sheet::rebuild`] ville gitt.
    #[cfg(any(test, debug_assertions))]
    pub(crate) fn same_as(&self, other: &Sheet) -> bool {
        let cells = |s: &Sheet| -> Vec<(CellRef, Content, String)> {
            s.cells.iter().map(|(c, x)| (*c, x.content.clone(), format!("{:?}", x.value))).collect()
        };
        cells(self) == cells(other)
            && self.dependents == other.dependents
            && self.range_dependents == other.range_dependents
            && self.external_dependents == other.external_dependents
    }

    /// Bygg grafen på nytt (etter endringer i oppsettet) og regn om alt.
    pub(crate) fn rebuild(&mut self, external: &dyn Env) -> Vec<CellRef> {
        self.dependents = Arc::default();
        self.range_dependents = Arc::default();
        self.external_dependents = Arc::default();
        let all: Vec<CellRef> = self.cells.keys().copied().collect();
        for &c in &all {
            let input = self.cells[&c].input.clone();
            let content = self.classify(&input);
            // En formel som tolkes likt, beholder den delte utgaven, så angreloggen ikke får en
            // kopi av den.
            if let Some(cell) = self.cells.get_mut(&c)
                && cell.content != content
            {
                cell.content = content;
            }
            self.link(c);
        }
        self.recalculate_from(all, external)
    }

    /// Regn om `seeds` og alt som avhenger av dem, i avhengighetsrekkefølge. Celler i en sirkel
    /// får [`CellError::Cycle`]; celler som bygger på dem arver feilen.
    pub(crate) fn recalculate_from(
        &mut self,
        seeds: Vec<CellRef>,
        external: &dyn Env,
    ) -> Vec<CellRef> {
        let (nodes, edges) = self.affected(seeds);

        // Det formlene har lest av områder, deles resten av omregningen.
        let shared = RefCell::default();
        // Komponentene kommer med de avhengige først, så vi går baklengs.
        for component in strongly_connected(&edges).iter().rev() {
            let cyclic = component.len() > 1 || edges[component[0]].contains(&component[0]);
            for &n in component {
                let GraphNode::Cell(c) = nodes[n] else { continue };
                let value = if cyclic {
                    Value::Error(CellError::Cycle)
                } else {
                    self.compute(c, external, &shared)
                };
                if let Some(cell) = self.cells.get_mut(&c) {
                    cell.value = value;
                }
            }
        }
        let mut cells: Vec<CellRef> = nodes
            .into_iter()
            .filter_map(|n| match n {
                GraphNode::Cell(c) => Some(c),
                GraphNode::Segment(_) => None,
            })
            .collect();
        cells.sort_unstable();
        cells
    }

    /// Grafen over `seeds` og alt som avhenger av dem: nodene, og kantene fra hver av dem.
    fn affected(&self, seeds: Vec<CellRef>) -> (Vec<GraphNode>, Vec<Vec<usize>>) {
        let mut nodes = Vec::new();
        let mut index = HashMap::new();
        for c in seeds.into_iter().map(GraphNode::Cell) {
            index.entry(c).or_insert_with(|| {
                nodes.push(c);
                nodes.len() - 1
            });
        }
        let mut edges: Vec<Vec<usize>> = Vec::new();
        while edges.len() < nodes.len() {
            let mut out = Vec::new();
            self.for_each_dependent(nodes[edges.len()], |d| {
                out.push(*index.entry(d).or_insert_with(|| {
                    nodes.push(d);
                    nodes.len() - 1
                }));
            });
            edges.push(out);
        }
        (nodes, edges)
    }

    fn compute(&self, c: CellRef, external: &dyn Env, shared: &RefCell<Aggregates>) -> Value {
        match self.cells.get(&c).map(|x| &x.content) {
            None | Some(Content::Blank) => Value::Empty,
            Some(Content::Number(v)) => Value::Number(*v),
            Some(Content::Text(t)) if !self.input(c).starts_with('\'') => {
                interval(t).unwrap_or_else(|| Value::Text(t.to_string()))
            }
            Some(Content::Text(t)) => Value::Text(t.to_string()),
            Some(Content::Formula(f)) => match &f.expr {
                Ok(expr) => {
                    let value = Scope::new(self, external).sharing(shared).value(expr);
                    explain_missing_function(f, value)
                }
                Err(e) => Value::Error(e.clone()),
            },
        }
    }
}

/// De sterkt sammenhengende komponentene i en graf gitt ved kantene fra hver node, med dem det
/// går kanter til, før dem det går kanter fra. Tarjans algoritme uten rekursjon (formelkjeder kan
/// være tusenvis av celler lange).
pub fn strongly_connected(edges: &[Vec<usize>]) -> Vec<Vec<usize>> {
    const UNSEEN: usize = usize::MAX;
    let n = edges.len();
    let mut order = vec![UNSEEN; n];
    let mut low = vec![0; n];
    let mut on_stack = vec![false; n];
    let mut stack = Vec::new();
    let mut components = Vec::new();
    let mut next = 0;
    for root in 0..n {
        if order[root] != UNSEEN {
            continue;
        }
        // (node, neste kant)
        let mut path = vec![(root, 0)];
        while let Some(&mut (v, ref mut edge)) = path.last_mut() {
            if *edge == 0 && order[v] == UNSEEN {
                order[v] = next;
                low[v] = next;
                next += 1;
                stack.push(v);
                on_stack[v] = true;
            }
            if let Some(&w) = edges[v].get(*edge) {
                *edge += 1;
                if order[w] == UNSEEN {
                    path.push((w, 0));
                } else if on_stack[w] {
                    low[v] = low[v].min(order[w]);
                }
                continue;
            }
            path.pop();
            if let Some(&(parent, _)) = path.last() {
                low[parent] = low[parent].min(low[v]);
            }
            if low[v] == order[v] {
                let mut component = Vec::new();
                while let Some(w) = stack.pop() {
                    on_stack[w] = false;
                    component.push(w);
                    if w == v {
                        break;
                    }
                }
                components.push(component);
            }
        }
    }
    components
}

#[cfg(test)]
mod tests {
    use setika_expr::EmptyEnv;

    use super::*;

    /// KJ-13: løpende summer skal ikke gi én kant for hvert par av celle og område.
    #[test]
    fn range_dependencies_grow_linearly() {
        const ROWS: u16 = 3000;
        let cell = |col, row| CellRef::new(col, row).unwrap();
        let mut sheet = Sheet::new();
        // Kolonne A: A(n) = Sum(A1:A(n−1)). Kolonne B: B(n) = Sum(A1:A(n)).
        let mut inputs = vec![(cell(0, 0), "1".to_owned())];
        for row in 1..ROWS {
            inputs.push((cell(0, row), format!("=Sum(A$1:A{row})")));
        }
        for row in 0..ROWS {
            inputs.push((cell(1, row), format!("=Sum(A$1:A{})", row + 1)));
        }
        sheet.set_many(inputs.iter().map(|(c, s)| (*c, s.as_str())), &EmptyEnv);
        assert_eq!(sheet.value(cell(0, 11)), &Value::Number(1024.0));
        assert_eq!(sheet.value(cell(1, 11)), &Value::Number(2048.0));
        let (nodes, edges) = sheet.affected(vec![cell(0, 0)]);
        let total: usize = edges.iter().map(Vec::len).sum();
        assert!(nodes.len() >= 2 * usize::from(ROWS));
        assert!(total < 40 * usize::from(ROWS), "{total} kanter for {} noder", nodes.len());
        // Endringen når helt fram.
        sheet.set(cell(0, 0), "2", &EmptyEnv);
        assert_eq!(sheet.value(cell(1, 11)), &Value::Number(4096.0));
    }

    struct Names;

    impl Env for Names {
        fn var(&self, name: &str) -> Option<f64> {
            match name {
                "ab" => Some(10.0),
                "a" => Some(1.0),
                "b" => Some(3.0),
                "α" => Some(0.5),
                "P_1" => Some(7.0),
                _ => None,
            }
        }
        fn call(&self, name: &str, args: &[f64]) -> Option<f64> {
            (name == "f" || name == "A1").then(|| args[0] * 100.0)
        }
    }

    /// E10: et nytt navn tolker bare formlene som kan lese navn på nytt, og arket blir det samme
    /// som når alle formlene tolkes på nytt: verdier, feil og graf.
    #[test]
    fn a_new_name_gives_the_same_sheet_as_a_full_rebuild() {
        let at = |s: &str| s.parse::<CellRef>().unwrap();
        let mut sheet = Sheet::new();
        sheet.set_many(
            [
                ("A1", "2"),
                ("B1", "=ab*A1"),
                ("B2", "=f(A1)"),
                ("B3", "=A1+1"),
                ("B4", "=B1+B3"),
                ("B5", "=Sum(A1:A3)"),
                ("B6", "=α*2"),
                ("B7", "=A1(2)"),
                ("B8", "=P_1+1"),
                ("B9", "=q*2"),
                ("C1", "=B3*2"),
            ]
            .map(|(c, s)| (at(c), s)),
            &Names,
        );
        // Før navnene finnes: `ab` er `a·b`, og `q` er et ukjent navn.
        assert_eq!(sheet.value(at("B1")), &Value::Number(6.0));
        assert!(matches!(sheet.value(at("B9")), Value::Error(_)));
        let mut context = ParseContext::new();
        for name in ["ab", "α", "P_1", "q"] {
            context.define_variable(name);
        }
        context.define_function("f");
        context.define_function("A1");
        let mut full = sheet.clone();
        full.context = Arc::new(context.clone());
        full.rebuild(&Names);
        let changed = sheet.set_parse_context(context, &Names);
        assert!(sheet.same_as(&full));
        // `ab` er nå navnet, og `q` en variabel uten verdi i appen.
        assert_eq!(sheet.value(at("B1")), &Value::Number(20.0));
        assert_eq!(sheet.value(at("B4")), &Value::Number(23.0));
        assert_eq!(sheet.value(at("B9")), full.value(at("B9")));
        // Formlene uten navn (og det som bare bygger på dem) ble ikke regnet om.
        assert!(!changed.contains(&at("B3")) && !changed.contains(&at("C1")), "{changed:?}");
        assert!(changed.contains(&at("B1")) && changed.contains(&at("B4")));
    }
}
