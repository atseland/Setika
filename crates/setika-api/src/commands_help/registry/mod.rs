//! Registeret over kommandoer, innebygde funksjoner og konstanter, med egne hjelpetekster.
//!
//! Testene i `tests.rs` holder registeret i takt med motorene: hvert navn motorene tolker må stå
//! her, hvert navn her må tolkes av en motor, og hvert eksempel må kunne kjøres.
//!
//! Hver seksjon har sin egen fil og settes sammen i `SECTIONS` i denne rekkefølgen: algebra, cas,
//! functions, lists, statistics, sheet, probability, geometry, space, view, triangle, text.

mod algebra;
mod cas;
mod functions;
mod geometry;
mod lists;
mod probability;
mod sheet;
mod space;
mod statistics;
mod text;
mod triangle;
mod view;

use super::{CALCULATOR, CAS, CONSTRUCTION, Category, Entry, Example, Form, MORE, SHEET};
// Parameternavnene CAS skriver i brukstekstene sine.
use setika_expr::commands::signature;

/// Konstruksjonsform: lager figurobjekter; i CAS når kommandoen ikke har en egen CAS-form.
const KF: u8 = CONSTRUCTION;
/// CAS-radene.
const C: u8 = CAS;
/// Kalkulatoren.
const K: u8 = CALCULATOR;
/// Regnearket.
const S: u8 = SHEET;
/// Overalt.
const ALL: u8 = KF | C | K | S;
/// Der symbolske svar kan vises.
const SYM: u8 = KF | C | K;
/// Fordelinger og målinger: kalkulatoren regner dem ikke ut.
const M: u8 = KF | C | S;

const fn f(contexts: u8, params: &'static [&'static str]) -> Form {
    Form { contexts, params }
}

const fn ex(contexts: u8, line: &'static str) -> Example {
    Example { contexts, setup: &[], line, answer: None }
}

/// Et eksempel som trenger objekter laget på forhånd.
const fn with(setup: &'static [&'static str], line: &'static str) -> Example {
    Example { contexts: KF, setup, line, answer: None }
}

/// Et CAS-eksempel som trenger en funksjon laget på forhånd.
const fn cas_with(setup: &'static [&'static str], line: &'static str) -> Example {
    Example { contexts: C, setup, line, answer: None }
}

/// En måling av objekter laget på forhånd.
const fn measure(setup: &'static [&'static str], line: &'static str) -> Example {
    Example { contexts: M, setup, line, answer: None }
}

const fn command(
    category: Category,
    names: &'static [&'static str],
    forms: &'static [Form],
    text: [&'static str; 3],
    examples: &'static [Example],
) -> Entry {
    Entry::command(category, names, forms, text, examples)
}

const fn function(
    category: Category,
    names: &'static [&'static str],
    forms: &'static [Form],
    text: [&'static str; 3],
    examples: &'static [Example],
) -> Entry {
    Entry::function(category, names, forms, text, examples)
}

const fn constant(
    names: &'static [&'static str],
    forms: &'static [Form],
    text: [&'static str; 3],
    examples: &'static [Example],
) -> Entry {
    Entry::constant(Category::Algebra, names, forms, text, examples)
}

const CONSTANT: &[Form] = &[f(ALL, &[])];
const SYMBOLIC_CONSTANT: &[Form] = &[f(SYM, &[])];
const IMAGINARY: &[Form] = &[f(C | K, &[])];

/// En funksjon av ett tall.
const ANGLE: &[Form] = &[f(ALL, &["Vinkel"])];
const NUMBER: &[Form] = &[f(ALL, &["Tall"])];

const AB: &[&str] = &["A = (0, 0)", "B = (4, 2)"];
const ABC: &[&str] = &["A = (0, 0)", "B = (4, 0)", "C = (1, 3)"];
const TRIANGLE: &[&str] = &["A = (0, 0)", "B = (4, 0)", "C = (1, 3)", "poly := Mangekant(A, B, C)"];
const TWO_GRAPHS: &[&str] = &["f(x) = x^2 - 4", "g(x) = x + 2"];
const SPACE3: &[&str] = &["A = (0, 0, 0)", "B = (3, 0, 0)", "C = (0, 3, 0)", "D = (0, 0, 3)"];
const POLE: &[&str] = &["F = (-3, 0)", "G = (3, 0)", "k = Ellipse(F, G, 5)", "P = (8, 2)"];

/// Det elever oftest slår opp, i rekkefølgen den fulle listen viser det under «Mye brukt».
pub(super) const COMMON: &[&str] = &[
    "Løs",
    "Forenkle",
    "Utvid",
    "Faktoriser",
    "Nullpunkt",
    "Ekstremalpunkt",
    "Skjæring",
    "Deriver",
    "Integral",
    "Tangent",
    "Linje",
    "Mangekant",
    "RegLin",
    "Normalfordeling",
    "Binomisk",
];

/// Seksjonene i den rekkefølgen oppføringene vises.
static SECTIONS: &[&[Entry]] = &[
    algebra::ENTRIES,
    cas::ENTRIES,
    functions::ENTRIES,
    lists::ENTRIES,
    statistics::ENTRIES,
    sheet::ENTRIES,
    probability::ENTRIES,
    geometry::ENTRIES,
    space::ENTRIES,
    view::ENTRIES,
    triangle::ENTRIES,
    text::ENTRIES,
];

/// Alle oppføringene, seksjon for seksjon.
pub(super) fn entries() -> impl Iterator<Item = &'static Entry> {
    SECTIONS.iter().flat_map(|section| section.iter())
}
