//! Kommandohjelp og autoforslag: ett register over alt som kan skrives inn, forslag mens brukeren
//! skriver, parameterhint, og hjelpetekster med kjørbare eksempler.
//!
//! Alle posisjoner i grensesnittet er i UTF-16-enheter, slik nettleseren teller dem.

use crate::wire::{arguments, reply};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use setika_doc::Language;
use setika_expr::Message;
use setika_expr::msg;

use crate::Session;

mod complete;
mod localize;
mod python;
mod registry;
#[cfg(test)]
mod tests;

pub(crate) use complete::rename as rename_words;
pub use complete::{
    CommandAt, Completion, CompletionContext, SignatureHint, Suggestion, SuggestionKind,
};

/// Konstruksjonsform: en skrivemåte som lager figurobjekter (`Sirkel(A, 3)`). CAS-radene har ikke
/// alltid en egen form for slike kommandoer; da gjelder denne der (se `Entry::forms_in`), og
/// hjelpen viser den som en CAS-form.
const CONSTRUCTION: u8 = 1;
/// CAS-radene.
const CAS: u8 = 2;
/// Kalkulatoren.
const CALCULATOR: u8 = 4;
/// Regnearket.
const SHEET: u8 = 8;

/// Feltet det skrives i.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Field {
    #[default]
    Cas,
    Calculator,
    Sheet,
}

impl Field {
    const EVERY: [Field; 3] = [Field::Cas, Field::Calculator, Field::Sheet];

    fn bit(self) -> u8 {
        match self {
            Field::Cas => CAS,
            Field::Calculator => CALCULATOR,
            Field::Sheet => SHEET,
        }
    }

    /// Bitene en kommando kan ha for at den virker i feltet: i CAS gjelder også konstruksjonsformene.
    fn accepts(self) -> u8 {
        match self {
            Field::Cas => CAS | CONSTRUCTION,
            other => other.bit(),
        }
    }

    fn in_mask(mask: u8) -> Vec<Field> {
        Self::EVERY.into_iter().filter(|f| mask & f.accepts() != 0).collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Category {
    Algebra,
    Functions,
    Geometry,
    Space,
    Statistics,
    Probability,
    Sheet,
    Cas,
    Lists,
    Text,
    /// Python-delappen. Oppføringene ligger utenfor registeret (se `python.rs`).
    Python,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Kommando med norsk navn og engelsk alias.
    Command,
    /// Innebygd matematisk funksjon.
    Function,
    Constant,
}

/// Én måte å skrive en kommando på.
struct Form {
    contexts: u8,
    /// Parameternavnene; `"…"` sist betyr at den kan ta flere.
    params: &'static [&'static str],
}

const MORE: &str = "…";

impl Form {
    fn variadic(&self) -> bool {
        self.params.last() == Some(&MORE)
    }

    fn named(&self) -> &'static [&'static str] {
        &self.params[..self.params.len() - usize::from(self.variadic())]
    }
}

struct Example {
    contexts: u8,
    /// Linjer som lager objektene eksempelet bruker, skrevet som rader i CAS.
    setup: &'static [&'static str],
    line: &'static str,
    /// Svaret i CAS, slik `tests/hjelp.rs` sjekker det: én linje per resultatlinje, med tegnet
    /// foran (`→`, `=`, `≈`, `≟`) og svaret som tekst. `None` når svaret ikke er lagret ennå.
    answer: Option<&'static str>,
}

impl Example {
    /// Eksempelet med lagret svar (se `answer`).
    const fn gives(mut self, answer: &'static str) -> Self {
        self.answer = Some(answer);
        self
    }
}

/// Kort fakta til kommandooppslaget i brukerhjelpen (`docs/hjelp.md`), bare på bokmål (D356).
/// Valgfritt: oppføringer uten fakta vises med beskrivelse, skrivemåter og eksempler.
struct Facts {
    /// Hva svaret er: type og form.
    answer: &'static str,
    /// Forutsetninger og grenser, én per linje. `kode` i baktikker vises som inndata.
    limits: &'static [&'static str],
    /// Beslektede oppføringer (navnet slik det står først i registeret) og hva som skiller dem.
    see_also: &'static [(&'static str, &'static str)],
}

struct Entry {
    /// Det norske navnet først, så engelske og andre navn som foreslås og kan søkes på.
    names: &'static [&'static str],
    /// Skrivemåter motorene godtar, men som ikke foreslås.
    hidden: &'static [&'static str],
    category: Category,
    kind: Kind,
    forms: &'static [Form],
    /// Bokmål, nynorsk og engelsk.
    text: [&'static str; 3],
    examples: &'static [Example],
    /// Ord elever søker på som ikke står i navnet eller teksten («stykkevis» for `Hvis`).
    /// Bokmål, nynorsk og engelsk i én liste; bare hjelpesøket bruker dem.
    terms: &'static [&'static str],
    /// Grensesnittet utfører kommandoen i planet (`Owner::View`); ingen motor kjenner den. Den
    /// foreslås derfor ikke i 3D, og testene kjører ikke eksemplene mot en motor.
    interface: bool,
    /// Fakta til kommandooppslaget i brukerhjelpen.
    facts: Option<&'static Facts>,
}

impl Entry {
    const fn new(
        kind: Kind,
        category: Category,
        names: &'static [&'static str],
        forms: &'static [Form],
        text: [&'static str; 3],
        examples: &'static [Example],
    ) -> Self {
        Entry {
            names,
            hidden: &[],
            category,
            kind,
            forms,
            text,
            examples,
            terms: &[],
            interface: false,
            facts: None,
        }
    }

    const fn facts(mut self, facts: &'static Facts) -> Self {
        self.facts = Some(facts);
        self
    }

    const fn interface(mut self) -> Self {
        self.interface = true;
        self
    }

    const fn command(
        category: Category,
        names: &'static [&'static str],
        forms: &'static [Form],
        text: [&'static str; 3],
        examples: &'static [Example],
    ) -> Self {
        Self::new(Kind::Command, category, names, forms, text, examples)
    }

    const fn function(
        category: Category,
        names: &'static [&'static str],
        forms: &'static [Form],
        text: [&'static str; 3],
        examples: &'static [Example],
    ) -> Self {
        Self::new(Kind::Function, category, names, forms, text, examples)
    }

    const fn constant(
        category: Category,
        names: &'static [&'static str],
        forms: &'static [Form],
        text: [&'static str; 3],
        examples: &'static [Example],
    ) -> Self {
        Self::new(Kind::Constant, category, names, forms, text, examples)
    }

    const fn terms(mut self, terms: &'static [&'static str]) -> Self {
        self.terms = terms;
        self
    }

    const fn hidden(mut self, hidden: &'static [&'static str]) -> Self {
        self.hidden = hidden;
        self
    }

    fn name(&self) -> &'static str {
        self.names[0]
    }

    /// Navnet som settes inn for et grensesnitt på dette språket.
    fn preferred(&self, language: Language) -> &'static str {
        match (self.kind, language, self.names.get(1)) {
            // `Sum` heter det samme på engelsk; der er neste navn bare en annen skrivemåte.
            (Kind::Command, Language::En, Some(english))
                if !english.eq_ignore_ascii_case(self.name()) =>
            {
                english
            }
            _ => self.name(),
        }
    }

    fn description(&self, language: Language) -> &'static str {
        let text = self.text[language as usize];
        if text.is_empty() { self.text[0] } else { text }
    }

    #[cfg(test)]
    fn contexts(&self) -> u8 {
        self.forms.iter().fold(0, |mask, f| mask | f.contexts)
    }

    /// Skrivemåtene som foreslås og forklares i `field`. En kommando uten egen CAS-form (`Sirkel`,
    /// `Midtpunkt`) foreslås i CAS med konstruksjonsformene sine. Har kommandoen en CAS-form,
    /// gjelder bare den.
    fn forms_in(&self, field: Field) -> Vec<&Form> {
        let own: Vec<&Form> = self.forms.iter().filter(|f| f.contexts & field.bit() != 0).collect();
        if !own.is_empty() || field != Field::Cas {
            return own;
        }
        self.forms.iter().filter(|f| f.contexts & CONSTRUCTION != 0).collect()
    }

    fn all_names(&self) -> impl Iterator<Item = &'static str> {
        self.names.iter().chain(self.hidden).copied()
    }
}

/// Er navnet (skrevet med små bokstaver) en innebygd kommando, funksjon eller konstant?
pub(crate) fn is_registered(folded: &str) -> bool {
    registry::entries().any(|e| e.all_names().any(|n| n.to_lowercase() == folded))
}

/// Oppføringene som har dette navnet. Eksakt skrivemåte går foran; ellers ses det bort fra
/// store og små bokstaver.
fn find(name: &str) -> Vec<&'static Entry> {
    let mut exact: Vec<_> =
        registry::entries().filter(|e| e.all_names().any(|n| n == name)).collect();
    if !exact.is_empty() {
        // Oppføringen som heter det, går foran dem der navnet er et alias.
        exact.sort_by_key(|e| e.name() != name);
        return exact;
    }
    let lower = name.to_lowercase();
    registry::entries().filter(|e| e.all_names().any(|n| n.to_lowercase() == lower)).collect()
}

/// `Løs( <Likning>, <Variabel> )`, med plassen til hver parameter i UTF-16.
fn signature(name: &str, form: &Form, kind: Kind, language: Language) -> (String, Vec<[usize; 2]>) {
    if kind == Kind::Constant {
        return (name.to_owned(), Vec::new());
    }
    let mut label = format!("{name}( ");
    let mut places = Vec::new();
    let options = if form.variadic() {
        None
    } else {
        setika_expr::commands::options_after(name, form.params)
    };
    for (i, param) in form.params.iter().enumerate() {
        if options == Some(i) {
            label.push_str("; ");
        } else if i > 0 {
            label.push_str(", ");
        }
        let from = utf16(&label);
        if *param == MORE {
            label.push_str(MORE);
        } else {
            label.push('<');
            label.push_str(localize::param(param, language));
            label.push('>');
            places.push([from, utf16(&label)]);
        }
    }
    label.push_str(" )");
    (label, places)
}

fn utf16(text: &str) -> usize {
    text.encode_utf16().count()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SignatureDto {
    pub label: String,
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExampleDto {
    /// Nummeret til eksempelet i oppføringen.
    pub index: usize,
    pub line: String,
    /// Linjene (CAS-rader og kommandoer) som lager objektene eksempelet bruker.
    pub setup: Vec<String>,
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HelpDto {
    /// Det norske navnet; nøkkelen til oppføringen.
    pub id: String,
    /// Navnet på grensesnittets språk.
    pub name: String,
    pub aliases: Vec<String>,
    pub category: Category,
    pub description: String,
    pub signatures: Vec<SignatureDto>,
    pub examples: Vec<ExampleDto>,
}

/// En del av listen i hjelpen som står for seg, utenom kategoriene.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum HelpGroup {
    /// «Mye brukt», øverst i den fulle listen.
    Common,
    /// Konstantene, til slutt.
    Constants,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HelpItem {
    pub id: String,
    pub name: String,
    pub category: Category,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<HelpGroup>,
}

/// Et eksempel gjort klart til å settes inn.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreparedExample {
    pub line: String,
    pub field: Field,
    /// Linjene som ble lagt til i dokumentet.
    pub added: Vec<String>,
}

fn help_of(entry: &'static Entry, language: Language) -> HelpDto {
    let name = entry.preferred(language);
    HelpDto {
        id: entry.name().to_owned(),
        name: name.to_owned(),
        aliases: entry.names.iter().filter(|n| **n != name).map(|n| (*n).to_owned()).collect(),
        category: entry.category,
        description: entry.description(language).to_owned(),
        signatures: entry
            .forms
            .iter()
            .map(|form| SignatureDto {
                label: signature(name, form, entry.kind, language).0,
                fields: Field::in_mask(form.contexts),
            })
            .collect(),
        examples: entry
            .examples
            .iter()
            .enumerate()
            .map(|(index, e)| ExampleDto {
                index,
                line: localize::example(e.line, language).into_owned(),
                setup: e
                    .setup
                    .iter()
                    .map(|s| localize::example(s, language).into_owned())
                    .collect(),
                fields: Field::in_mask(e.contexts),
            })
            .collect(),
    }
}

/// Et eksempel i kommandooppslaget i brukerhjelpen.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceExample {
    #[serde(flatten)]
    pub example: ExampleDto,
    /// Det lagrede svaret i CAS (se `Example::answer`); `tests/hjelp.rs` sjekker det mot motoren.
    pub answer: Option<String>,
}

/// En beslektet oppføring og hva som skiller den fra denne.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeeAlso {
    pub id: String,
    pub why: String,
}

/// Fakta til kommandooppslaget, bare på bokmål (D356).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceFacts {
    pub answer: String,
    pub limits: Vec<String>,
    pub see_also: Vec<SeeAlso>,
}

/// Én oppføring i kommandooppslaget i brukerhjelpen (`docs/hjelp.md`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reference {
    pub id: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub category: Category,
    pub description: String,
    pub signatures: Vec<SignatureDto>,
    pub examples: Vec<ReferenceExample>,
    pub facts: Option<ReferenceFacts>,
}

/// Registeret på bokmål, med lagrede svar og fakta, til brukerhjelpen. `tests/hjelp.rs` skriver
/// det til `ui/src/generated/hjelp.json`.
pub fn reference() -> Vec<Reference> {
    registry::entries()
        .map(|entry| {
            let help = help_of(entry, Language::Nb);
            Reference {
                id: help.id,
                name: help.name,
                aliases: help.aliases,
                category: help.category,
                description: help.description,
                signatures: help.signatures,
                examples: help
                    .examples
                    .into_iter()
                    .zip(entry.examples)
                    .map(|(example, source)| ReferenceExample {
                        example,
                        answer: source.answer.map(str::to_owned),
                    })
                    .collect(),
                facts: entry.facts.map(|f| ReferenceFacts {
                    answer: f.answer.to_owned(),
                    limits: f.limits.iter().map(|l| (*l).to_owned()).collect(),
                    see_also: f
                        .see_also
                        .iter()
                        .map(|(id, why)| SeeAlso { id: (*id).to_owned(), why: (*why).to_owned() })
                        .collect(),
                }),
            }
        })
        .collect()
}

/// Full hjelp for et navn (norsk, engelsk eller en annen godtatt skrivemåte). Noen navn har flere
/// betydninger, f.eks. `Normal`.
pub fn command_help(name: &str, language: Language) -> Vec<HelpDto> {
    if python::is_id(name) {
        return python::help(name, language);
    }
    find(name).into_iter().map(|e| help_of(e, language)).collect()
}

/// Gruppen en oppføring står i, og plassen i «Mye brukt».
type Place = (Option<HelpGroup>, usize);

/// Hvor oppføringen står uten søketekst; «Mye brukt» finnes bare i den fulle listen.
fn grouped(entry: &Entry, everything: bool) -> Place {
    let common = registry::COMMON.iter().position(|name| *name == entry.name());
    match common {
        Some(place) if everything => (Some(HelpGroup::Common), place),
        _ if entry.kind == Kind::Constant => (Some(HelpGroup::Constants), 0),
        _ => (None, 0),
    }
}

/// Søk i hjelpen, med de beste treffene først. Uten søketekst listes alt: i den fulle listen
/// «Mye brukt», så resten etter kategori og navn, og konstantene til slutt.
pub fn command_list(query: &str, category: Option<Category>, language: Language) -> Vec<HelpItem> {
    // Python-oppføringene vises bare når kategorien velges, aldri i den fulle listen.
    if category == Some(Category::Python) {
        return python::list(query, language);
    }
    let query = complete::fold(query.trim());
    let mut found: Vec<(u32, Place, &'static Entry)> = registry::entries()
        .filter(|e| category.is_none_or(|c| e.category == c))
        .filter_map(|e| {
            let score = complete::search_score(e, &query, language)?;
            let place = match query.is_empty() {
                true => grouped(e, category.is_none()),
                false => (None, 0),
            };
            Some((score, place, e))
        })
        .collect();
    let order = |group: Option<HelpGroup>| match group {
        Some(HelpGroup::Common) => 0,
        None => 1,
        Some(HelpGroup::Constants) => 2,
    };
    found.sort_by(|(a, (g, i), x), (b, (h, j), y)| {
        b.cmp(a)
            .then_with(|| (order(*g), i).cmp(&(order(*h), j)))
            .then_with(|| x.category.cmp(&y.category))
            .then_with(|| complete::fold(x.name()).cmp(&complete::fold(y.name())))
    });
    found
        .into_iter()
        .map(|(_, (group, _), e)| HelpItem {
            id: e.name().to_owned(),
            name: e.preferred(language).to_owned(),
            category: e.category,
            description: e.description(language).to_owned(),
            group,
        })
        .collect()
}

impl Session {
    /// Forslag og parameterhint for teksten i et felt, med markøren etter `caret` UTF-16-enheter.
    pub fn complete(&self, text: &str, caret: usize, context: &CompletionContext) -> Completion {
        complete::complete(self, text, caret, context)
    }

    /// Gjør et eksempel klart: objektene det bruker lages (uten å røre dem brukeren har), og linjen
    /// som skal settes inn returneres.
    pub fn prepare_example(
        &mut self,
        id: &str,
        index: usize,
        field: Field,
        language: Language,
        from_last_row: bool,
    ) -> Result<PreparedExample, Message> {
        let example = registry::entries()
            .find(|e| e.name() == id)
            .and_then(|e| e.examples.get(index))
            .ok_or_else(|| msg!("help.unknownExample", name = id))?;
        // Eksempelet settes inn i feltet det ble hentet fra når det virker der.
        let field = if example.contexts & field.accepts() != 0 {
            field
        } else {
            *Field::in_mask(example.contexts).first().ok_or_else(|| msg!("help.exampleUnusable"))?
        };
        let setup: Vec<_> = example.setup.iter().map(|s| localize::example(s, language)).collect();
        let setup: Vec<&str> = setup.iter().map(AsRef::as_ref).collect();
        let line = localize::example(example.line, language);
        // Oppsettet blir nye rader nederst; en eldre rad ser dem ikke, og raden nederst kan være
        // et utkast. Da skrives ingenting.
        if !setup.is_empty() && field == Field::Cas && !from_last_row {
            return Err(msg!("help.exampleNeedsLastRow"));
        }
        let (setup, line) = complete::rename_taken(self, &setup, &line);
        let mut added = Vec::new();
        for input in setup {
            // Oppsettet skrives som rader nederst i loggen, som om eleven skrev det selv.
            let at = self.cas_rows().len() + 1;
            let failed = match self.cas_eval(at, &input, crate::CasMode::Exact) {
                crate::CasResult::Error { error, .. } => Some(error),
                // Eksempelet bruker objektene, så oppsettet vises i figuren som når eleven
                // trykker på øyet.
                crate::CasResult::Ok { row } if row.error.is_none() && row.object.is_none() => {
                    match self.cas_show(at, true) {
                        crate::CasResult::Error { error, .. } => Some(error),
                        crate::CasResult::Ok { row } => row.error,
                    }
                }
                crate::CasResult::Ok { row } => row.error,
            };
            if let Some(error) = failed {
                self.cas_delete(at);
                return Err(error.into());
            }
            added.push(input);
        }
        Ok(PreparedExample { line, field, added })
    }
}

#[derive(Deserialize)]
struct CompleteArgs {
    text: String,
    caret: usize,
    #[serde(default)]
    context: CompletionContext,
}

#[derive(Deserialize)]
struct Named {
    name: String,
    #[serde(default)]
    language: Language,
}

#[derive(Deserialize)]
struct ListArgs {
    #[serde(default)]
    query: String,
    category: Option<Category>,
    #[serde(default)]
    language: Language,
}

#[derive(Deserialize)]
struct AtArgs {
    text: String,
    caret: usize,
}

#[derive(Deserialize)]
struct ExampleArgs {
    id: String,
    index: usize,
    #[serde(default)]
    field: Field,
    #[serde(default)]
    language: Language,
    /// Hjelpen ble åpnet fra den nederste raden (eller ikke fra en rad). Uten det avvises et
    /// eksempel med oppsett: oppsettet blir nye rader nederst, som en eldre rad ikke ser.
    #[serde(default = "yes")]
    from_last_row: bool,
}

fn yes() -> bool {
    true
}

/// Er kommandoen en av modulens?
/// `help_*`-kommandoene fra grensesnittet.
pub(crate) fn rpc(session: &mut Session, command: &str, args: Value) -> Result<Value, Message> {
    match command {
        "help_complete" => {
            let a: CompleteArgs = arguments(args)?;
            reply(session.complete(&a.text, a.caret, &a.context))
        }
        "help_command" => {
            let a: Named = arguments(args)?;
            reply(command_help(&a.name, a.language))
        }
        "help_list" => {
            let a: ListArgs = arguments(args)?;
            reply(command_list(&a.query, a.category, a.language))
        }
        "help_command_at" => {
            let a: AtArgs = arguments(args)?;
            reply(complete::command_at(&a.text, a.caret))
        }
        "help_example" => {
            let a: ExampleArgs = arguments(args)?;
            reply(session.prepare_example(&a.id, a.index, a.field, a.language, a.from_last_row)?)
        }
        other => Err(msg!("rpc.unknownCommand", name = other)),
    }
}
