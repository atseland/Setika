//! Leser DTO-ene i Rust-kildene og skriver dem som TypeScript, med de serde-reglene prosjektet
//! bruker. En regel generatoren ikke kjenner, feller testen i stedet for å gi en feil type.

use std::collections::BTreeMap;
use std::path::Path;

use syn::{Attribute, Fields, GenericArgument, Item, LitStr, PathArguments, Type};

/// En type som skal finnes i TypeScript.
pub struct Entry {
    /// Kildefilen, relativt til `crates/`.
    pub file: &'static str,
    pub rust: &'static str,
    pub ts: &'static str,
    /// Typen sendes bare fra grensesnittet, så felt med standardverdi kan utelates.
    pub input: bool,
    /// Navnet på en liste over verdiene, for enumer uten data.
    pub list: Option<&'static str>,
    /// Argumentene til en kommando: alle `Option`-felt kan utelates, og `null` er tillatt.
    pub args: bool,
}

pub const fn out(file: &'static str, rust: &'static str, ts: &'static str) -> Entry {
    Entry { file, rust, ts, input: false, list: None, args: false }
}

pub const fn input(file: &'static str, rust: &'static str, ts: &'static str) -> Entry {
    Entry { file, rust, ts, input: true, list: None, args: false }
}

pub const fn listed(
    file: &'static str,
    rust: &'static str,
    ts: &'static str,
    list: &'static str,
) -> Entry {
    Entry { file, rust, ts, input: false, list: Some(list), args: false }
}

#[derive(Default)]
struct Serde {
    rename: Option<String>,
    rename_all: Option<String>,
    rename_all_fields: Option<String>,
    tag: Option<String>,
    default: bool,
    skip: bool,
    optional: bool,
    flatten: bool,
    untagged: bool,
}

fn serde_of(attributes: &[Attribute], at: &str) -> Serde {
    let mut found = Serde::default();
    for attribute in attributes.iter().filter(|a| a.path().is_ident("serde")) {
        attribute
            .parse_nested_meta(|meta| {
                let key = meta.path.get_ident().map(ToString::to_string).unwrap_or_default();
                let text = if meta.input.peek(syn::Token![=]) {
                    Some(meta.value()?.parse::<LitStr>()?.value())
                } else {
                    None
                };
                match key.as_str() {
                    "rename" => found.rename = text,
                    "rename_all" => found.rename_all = text,
                    "rename_all_fields" => found.rename_all_fields = text,
                    "tag" => found.tag = text,
                    "default" => found.default = true,
                    "skip" | "skip_serializing" => found.skip = true,
                    "skip_serializing_if" => found.optional = true,
                    "flatten" => found.flatten = true,
                    "untagged" => found.untagged = true,
                    // Påvirker bare hvordan Rust leser feltet.
                    "deserialize_with" => {}
                    other => panic!("{at}: generatoren kjenner ikke serde-regelen «{other}»"),
                }
                Ok(())
            })
            .unwrap_or_else(|e| panic!("{at}: kan ikke lese serde-attributtet: {e}"));
    }
    found
}

fn docs(attributes: &[Attribute], indent: &str) -> String {
    let lines: Vec<String> = attributes
        .iter()
        .filter(|a| a.path().is_ident("doc"))
        .filter_map(|a| match &a.meta {
            syn::Meta::NameValue(pair) => match &pair.value {
                syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) => Some(s.value()),
                _ => None,
            },
            _ => None,
        })
        .map(|line| line.trim().replace("*/", "* /").replace("[`", "`").replace("`]", "`"))
        .collect();
    match lines.as_slice() {
        [] => String::new(),
        [one] => format!("{indent}/** {one} */\n"),
        many => {
            let body: String = many.iter().map(|l| format!("{indent} * {l}\n")).collect();
            format!("{indent}/**\n{body}{indent} */\n")
        }
    }
}

/// Navnet slik serde skriver det. `variant` skiller `PascalCase`-navn fra `snake_case`-felt.
fn renamed(name: &str, rule: Option<&str>, variant: bool, at: &str) -> String {
    match rule {
        None => name.to_owned(),
        Some("camelCase") if variant => {
            let mut chars = name.chars();
            chars.next().map(|c| c.to_ascii_lowercase()).into_iter().chain(chars).collect()
        }
        Some("camelCase") => {
            let mut parts = name.split('_');
            let first = parts.next().unwrap_or_default().to_owned();
            parts.fold(first, |mut all, part| {
                let mut chars = part.chars();
                all.extend(chars.next().map(|c| c.to_ascii_uppercase()));
                all.extend(chars);
                all
            })
        }
        Some("lowercase") => name.to_ascii_lowercase(),
        Some(other) => panic!("{at}: generatoren kjenner ikke rename_all = «{other}»"),
    }
}

struct Source<'a> {
    entries: &'a [Entry],
    overrides: BTreeMap<&'static str, &'static str>,
    used: std::cell::RefCell<Vec<String>>,
    files: BTreeMap<&'static str, Vec<Item>>,
}

fn is_unknown_fields(ty: &Type) -> bool {
    matches!(ty, Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "UnknownFields"))
}

/// Alle elementene i filen, også dem i moduler. Typer deklarert inne i funksjoner (argumentene til
/// en kommando som står i grenen sin) kommer til slutt, så en type på øverste nivå med samme navn
/// går foran.
pub fn flatten(items: Vec<Item>, into: &mut Vec<Item>) {
    let mut local = Vec::new();
    flatten_into(items, into, &mut local);
    into.extend(local);
}

fn flatten_into(items: Vec<Item>, into: &mut Vec<Item>, local: &mut Vec<Item>) {
    for item in items {
        match item {
            Item::Mod(module) => {
                if let Some((_, inner)) = module.content {
                    flatten_into(inner, into, local);
                }
            }
            Item::Fn(function) => local_items(&function.block, local),
            other => into.push(other),
        }
    }
}

/// Elementene som står i blokken, og i blokkene under den (grener i en `match`).
fn local_items(block: &syn::Block, into: &mut Vec<Item>) {
    use syn::visit::Visit;
    struct Collect<'a>(&'a mut Vec<Item>);
    impl<'ast> Visit<'ast> for Collect<'_> {
        fn visit_item(&mut self, item: &'ast Item) {
            self.0.push(item.clone());
        }
    }
    Collect(into).visit_block(block);
}

impl Source<'_> {
    fn item(&self, entry: &Entry) -> &Item {
        self.files[entry.file]
            .iter()
            .find(|item| match item {
                Item::Struct(s) => s.ident == entry.rust,
                Item::Enum(e) => e.ident == entry.rust,
                Item::Type(t) => t.ident == entry.rust,
                _ => false,
            })
            .unwrap_or_else(|| panic!("fant ikke {} i {}", entry.rust, entry.file))
    }

    /// TypeScript-navnet til en Rust-type brukt i `file`.
    fn named(&self, rust: &str, file: &str, at: &str) -> &'static str {
        let mut found: Vec<&Entry> = self.entries.iter().filter(|e| e.rust == rust).collect();
        if found.len() > 1 {
            found.retain(|e| e.file == file);
        }
        match found.as_slice() {
            [one] => one.ts,
            // Et alias i Rust (`crate::ProtocolFormat`) har navnet grensesnittet bruker.
            [] => match (
                self.entries.iter().find(|e| e.ts == rust),
                CONTRACT_TYPES.iter().find(|(name, _)| *name == rust),
            ) {
                (Some(entry), _) => entry.ts,
                (None, Some((_, ts))) => ts,
                (None, None) => panic!("{at}: typen {rust} står ikke i listen over typer"),
            },
            _ => panic!("{at}: {rust} finnes flere steder; legg inn en overstyring"),
        }
    }

    fn ts(&self, ty: &Type, file: &str, generics: &[String], at: &str) -> String {
        let inner = |t: &Type| self.ts(t, file, generics, at);
        match ty {
            Type::Reference(r) => inner(&r.elem),
            Type::Slice(s) => array(&inner(&s.elem)),
            Type::Array(a) => {
                let length = match &a.len {
                    syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Int(n), .. }) => {
                        n.base10_parse::<usize>().expect("lengde")
                    }
                    _ => panic!("{at}: lengden på tabellen må være et tall"),
                };
                format!("[{}]", vec![inner(&a.elem); length].join(", "))
            }
            Type::Tuple(t) => {
                format!("[{}]", t.elems.iter().map(inner).collect::<Vec<_>>().join(", "))
            }
            Type::Path(p) => {
                let last = p.path.segments.last().expect("sti");
                let name = last.ident.to_string();
                let arguments: Vec<&Type> = match &last.arguments {
                    PathArguments::AngleBracketed(a) => a
                        .args
                        .iter()
                        .filter_map(|a| match a {
                            GenericArgument::Type(t) => Some(t),
                            _ => None,
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                match name.as_str() {
                    "String" | "str" | "char" | "PathBuf" => "string".to_owned(),
                    "bool" => "boolean".to_owned(),
                    "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64"
                    | "isize" | "f32" | "f64" => "number".to_owned(),
                    "Vec" => array(&inner(arguments[0])),
                    "Option" => format!("{} | null", inner(arguments[0])),
                    "Box" | "Cow" => inner(arguments[0]),
                    "BTreeMap" | "HashMap" => {
                        format!("Record<{}, {}>", inner(arguments[0]), inner(arguments[1]))
                    }
                    _ if generics.contains(&name) => name,
                    _ => {
                        let ts = self.named(&name, file, at);
                        if arguments.is_empty() {
                            ts.to_owned()
                        } else {
                            let all: Vec<String> = arguments.into_iter().map(inner).collect();
                            format!("{ts}<{}>", all.join(", "))
                        }
                    }
                }
            }
            _ => panic!("{at}: generatoren kjenner ikke denne typeformen"),
        }
    }

    /// Feltene i en struct eller variant, og typene som er flatet inn.
    fn fields(
        &self,
        fields: &Fields,
        entry: &Entry,
        owner: &str,
        rule: Option<&str>,
        container_default: bool,
        generics: &[String],
    ) -> (Vec<(String, String)>, Vec<String>) {
        let (mut lines, mut flat) = (Vec::new(), Vec::new());
        let Fields::Named(named) = fields else {
            panic!("{owner}: ventet navngitte felt");
        };
        for field in &named.named {
            let own = field.ident.as_ref().expect("navn").to_string();
            let at = format!("{owner}.{own}");
            let serde = serde_of(&field.attrs, &at);
            if serde.skip {
                continue;
            }
            if serde.flatten {
                // Felt fra nyere filformater er ikke en del av kontrakten med grensesnittet.
                if is_unknown_fields(&field.ty) {
                    continue;
                }
                flat.push(self.ts(&field.ty, entry.file, generics, &at));
                continue;
            }
            let name = serde.rename.clone().unwrap_or_else(|| renamed(&own, rule, false, &at));
            let key = format!("{owner}.{name}");
            let option = option_of(&field.ty);
            // Serde leser et manglende `Option`-felt som `None`, og grensesnittet sender `null`.
            let optional = if entry.input {
                container_default || serde.default || (entry.args && option.is_some())
            } else {
                serde.optional
            };
            // Et felt som kan utelates, sender aldri `null` (utenom i kommandoargumenter).
            let ty = match option.filter(|_| optional && !entry.args) {
                Some(inner) => inner,
                None => &field.ty,
            };
            let ts = match self.overrides.get(key.as_str()) {
                Some(given) => {
                    self.used.borrow_mut().push(key.clone());
                    let nullable = option.is_some() && (!optional || entry.args);
                    if nullable { format!("{given} | null") } else { (*given).to_owned() }
                }
                None => self.ts(ty, entry.file, generics, &at),
            };
            let mark = if optional { "?" } else { "" };
            lines.push((docs(&field.attrs, ""), format!("{name}{mark}: {ts}")));
        }
        (lines, flat)
    }

    fn declaration(&self, entry: &Entry) -> String {
        let at = entry.ts;
        match self.item(entry) {
            Item::Type(alias) => {
                let ts = self.ts(&alias.ty, entry.file, &[], at);
                format!("{}export type {at} = {ts};\n", docs(&alias.attrs, ""))
            }
            Item::Struct(s) => {
                let serde = serde_of(&s.attrs, at);
                let generics: Vec<String> =
                    s.generics.type_params().map(|p| p.ident.to_string()).collect();
                let (fields, flat) = self.fields(
                    &s.fields,
                    entry,
                    at,
                    serde.rename_all.as_deref(),
                    serde.default,
                    &generics,
                );
                let extends = if flat.is_empty() {
                    String::new()
                } else {
                    format!(" extends {}", flat.join(", "))
                };
                let parameters = parameters(&generics);
                let body: String = fields
                    .iter()
                    .map(|(doc, line)| format!("{}  {line};\n", indented(doc, "  ")))
                    .collect();
                format!(
                    "{}export interface {at}{parameters}{extends} {{\n{body}}}\n",
                    docs(&s.attrs, "")
                )
            }
            Item::Enum(e) => {
                let serde = serde_of(&e.attrs, at);
                let generics: Vec<String> =
                    e.generics.type_params().map(|p| p.ident.to_string()).collect();
                let name = |v: &syn::Variant| {
                    let own = v.ident.to_string();
                    serde_of(&v.attrs, at)
                        .rename
                        .unwrap_or_else(|| renamed(&own, serde.rename_all.as_deref(), true, at))
                };
                let plain = e.variants.iter().all(|v| matches!(v.fields, Fields::Unit));
                let doc = docs(&e.attrs, "");
                if serde.untagged {
                    let values: Vec<String> = e
                        .variants
                        .iter()
                        .map(|v| match &v.fields {
                            Fields::Unnamed(one) if one.unnamed.len() == 1 => {
                                self.ts(&one.unnamed[0].ty, entry.file, &generics, at)
                            }
                            _ => panic!("{at}: uten `tag` må hver variant ha én verdi"),
                        })
                        .collect();
                    return format!("{doc}export type {at} = {};\n", values.join(" | "));
                }
                if serde.tag.is_none() {
                    assert!(plain, "{at}: enumer med data må ha `tag`");
                    let values: Vec<String> =
                        e.variants.iter().map(|v| format!("\"{}\"", name(v))).collect();
                    return match entry.list {
                        Some(list) => format!(
                            "export const {list} = [{}] as const;\n{doc}export type {at} = \
                             (typeof {list})[number];\n",
                            values.join(", ")
                        ),
                        None => format!("{doc}export type {at} = {};\n", values.join(" | ")),
                    };
                }
                let tag = serde.tag.clone().expect("tag");
                let variants: Vec<String> = e
                    .variants
                    .iter()
                    .map(|v| {
                        let mark = format!("{tag}: \"{}\"", name(v));
                        match &v.fields {
                            Fields::Unit => format!("{{ {mark} }}"),
                            Fields::Unnamed(one) => {
                                assert!(one.unnamed.len() == 1, "{at}: bare én verdi per variant");
                                let inner = self.ts(&one.unnamed[0].ty, entry.file, &generics, at);
                                format!("({{ {mark} }} & {inner})")
                            }
                            fields => {
                                let own = serde_of(&v.attrs, at);
                                let rule = own
                                    .rename_all
                                    .as_deref()
                                    .or(serde.rename_all_fields.as_deref());
                                let owner = format!("{at}.{}", name(v));
                                let (fields, flat) =
                                    self.fields(fields, entry, &owner, rule, false, &generics);
                                let body: String =
                                    fields.iter().map(|(_, line)| format!("; {line}")).collect();
                                if flat.is_empty() {
                                    format!("{{ {mark}{body} }}")
                                } else {
                                    format!("({{ {mark}{body} }} & {})", flat.join(" & "))
                                }
                            }
                        }
                    })
                    .collect();
                let body: String = variants.iter().map(|v| format!("\n  | {v}")).collect();
                format!("{doc}export type {at}{} ={body};\n", parameters(&generics))
            }
            _ => unreachable!("bare struct, enum og type slås opp"),
        }
    }
}

fn parameters(generics: &[String]) -> String {
    if generics.is_empty() { String::new() } else { format!("<{}>", generics.join(", ")) }
}

fn indented(doc: &str, indent: &str) -> String {
    doc.lines().map(|l| format!("{indent}{l}\n")).collect()
}

fn array(inner: &str) -> String {
    if inner.contains(" | ") { format!("({inner})[]") } else { format!("{inner}[]") }
}

fn option_of(ty: &Type) -> Option<&Type> {
    let Type::Path(p) = ty else { return None };
    let last = p.path.segments.last()?;
    if last.ident != "Option" {
        return None;
    }
    match &last.arguments {
        PathArguments::AngleBracketed(a) => match a.args.first()? {
            GenericArgument::Type(t) => Some(t),
            _ => None,
        },
        _ => None,
    }
}

/// TypeScript for alle typene i `entries`. `overrides` gir felt (`Type.felt`) en annen type der
/// Rust bruker en tekst for noe grensesnittet kjenner verdiene til.
pub fn declarations(
    crates: &Path,
    entries: &[Entry],
    overrides: &[(&'static str, &'static str)],
) -> String {
    let mut files = BTreeMap::new();
    for entry in entries {
        files.entry(entry.file).or_insert_with(|| {
            let path = crates.join(entry.file);
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let parsed = syn::parse_file(&text).unwrap_or_else(|e| panic!("{}: {e}", entry.file));
            let mut items = Vec::new();
            flatten(parsed.items, &mut items);
            items
        });
    }
    let source = Source {
        entries,
        overrides: overrides.iter().copied().collect(),
        used: Default::default(),
        files,
    };
    let all: Vec<String> = entries.iter().map(|e| source.declaration(e)).collect();
    let used = source.used.borrow();
    for (key, _) in overrides {
        assert!(used.iter().any(|u| u == key), "overstyringen «{key}» treffer ikke noe felt");
    }
    all.join("\n")
}

/// Typer som `contract.ts` eier (listene fra Rust), så de ikke deklareres en gang til i `dto.ts`.
pub const CONTRACT_TYPES: &[(&str, &str)] = &[("Language", "Language"), ("ViewId", "ViewId")];

/// Hva en kommando tar inn.
pub enum Args {
    /// Ingen argumenter (eller de leses ikke).
    None,
    /// En struct i Rust-kilden (også en som står inne i en funksjon), skrevet ut feltene sine.
    Rust(&'static str, &'static str),
    /// Skrevet for hånd i tabellen: skallets kommandoer har ingen struct i `setika-api`.
    Raw(&'static str),
}

/// Argumentene og svaret til én kommando.
pub struct Signature {
    pub command: &'static str,
    pub args: Args,
    /// En Rust-type (`Vec<ObjectDto>`, `Option<PickDto>`, `()`), eller `ts:` foran TypeScript som
    /// er skrevet for hånd (svar uten navngitt type i Rust).
    pub reply: &'static str,
}

/// Navn fra `known` som står i `text`, sortert, for importlinjen.
fn names_in(text: &str, known: &[&str]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut word = String::new();
    for c in text.chars().chain(std::iter::once(' ')) {
        if c.is_alphanumeric() || c == '_' {
            word.push(c);
        } else {
            if known.contains(&word.as_str()) && !found.contains(&word) {
                found.push(word.clone());
            }
            word.clear();
        }
    }
    found.sort();
    found
}

/// `Commands`-kartet: argumenter og svar per kommando, med typene fra `dto.ts`. Argumentene
/// skrives ut felt for felt, siden structene er private og navnene deres er like på tvers av
/// moduler (`Id`, `Range`, `Save`).
pub fn commands(
    crates: &Path,
    types: &[Entry],
    overrides: &[(&'static str, &'static str)],
    signatures: &[Signature],
) -> String {
    let mut files = BTreeMap::new();
    let load = |files: &mut BTreeMap<&'static str, Vec<Item>>, file: &'static str| {
        files.entry(file).or_insert_with(|| {
            let path = crates.join(file);
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let parsed = syn::parse_file(&text).unwrap_or_else(|e| panic!("{file}: {e}"));
            let mut items = Vec::new();
            flatten(parsed.items, &mut items);
            items
        });
    };
    for entry in types {
        load(&mut files, entry.file);
    }
    for signature in signatures {
        if let Args::Rust(file, _) = signature.args {
            load(&mut files, file);
        }
    }
    let source = Source {
        entries: types,
        overrides: overrides.iter().copied().collect(),
        used: Default::default(),
        files,
    };
    let mut body = String::new();
    let mut text = String::new();
    for signature in signatures {
        let at = signature.command;
        let args = match signature.args {
            Args::None => "object".to_owned(),
            Args::Raw(ts) => ts.to_owned(),
            Args::Rust(file, rust) => {
                let entry = Entry { file, rust, ts: rust, input: true, list: None, args: true };
                source.inline_struct(&entry)
            }
        };
        let reply = match signature.reply.strip_prefix("ts:") {
            Some(ts) => ts.trim().to_owned(),
            None if signature.reply == "()" => "null".to_owned(),
            None => {
                let ty: Type = syn::parse_str(signature.reply)
                    .unwrap_or_else(|e| panic!("{at}: svartypen «{}»: {e}", signature.reply));
                source.ts(&ty, "", &[], at)
            }
        };
        body.push_str(&format!("  {at}: {{\n    args: {args};\n    reply: {reply};\n  }};\n"));
        text.push_str(&format!("{args} {reply} "));
    }
    let contract: Vec<&str> = CONTRACT_TYPES.iter().map(|(_, ts)| *ts).collect();
    let from_contract = names_in(&text, &contract);
    let all: Vec<&str> = types.iter().map(|e| e.ts).collect();
    let from_dto = names_in(&text, &all);
    let mut imports = String::new();
    if !from_contract.is_empty() {
        imports.push_str(&format!(
            "import type {{ {} }} from \"./contract\";\n",
            from_contract.join(", ")
        ));
    }
    imports.push_str(&format!("import type {{ {} }} from \"./dto\";\n", from_dto.join(", ")));
    format!("{imports}\nexport interface Commands {{\n{body}}}\n")
}

impl Source<'_> {
    /// Feltene i argumentstructen som `{ felt: type; … }`; felt som er flatet inn, legges til som
    /// `X & {…}`.
    fn inline_struct(&self, entry: &Entry) -> String {
        let Item::Struct(s) = self.item(entry) else {
            panic!("{}: argumentene må være en struct", entry.rust);
        };
        let serde = serde_of(&s.attrs, entry.rust);
        let (fields, flat) = self.fields(
            &s.fields,
            entry,
            entry.rust,
            serde.rename_all.as_deref(),
            serde.default,
            &[],
        );
        let own = if fields.is_empty() {
            String::new()
        } else {
            let lines: Vec<String> = fields.into_iter().map(|(_, line)| line).collect();
            format!("{{ {} }}", lines.join("; "))
        };
        let all: Vec<String> = flat.into_iter().chain((!own.is_empty()).then_some(own)).collect();
        if all.is_empty() { "object".to_owned() } else { all.join(" & ") }
    }
}
