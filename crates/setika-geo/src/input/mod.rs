//! Inntasting: fra et tolket uttrykk til objekter, med automatiske glidere, forslag på grafer og
//! redigering av eksisterende objekter.

use setika_expr::msg;

use setika_expr::{Expr, UnaryOp, to_text};

use crate::command::Kind as GraphKind;
use crate::construction::{State, literal_value};
use crate::graph;
use crate::search::WHOLE_LINE;
use crate::{Definition, GeoError, ObjectId};

/// Flest punkter ett forslag eller en grafkommando lager; lista kan være avkortet her.
pub const MAX_SUGGESTED: usize = 50;

/// Noe man kan finne på en graf.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Suggestion {
    /// Nullpunkter.
    Roots,
    /// Ekstremalpunkter.
    Extrema,
    /// Skjæringen med y-aksen.
    YIntercept,
    /// Skjæringspunktene med de andre grafene.
    Intersections,
}

/// Hva en inntasting gjør med navn som ikke er definert (`a` i `f(x) = a x^2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sliders {
    /// Inntastingen avvises med feilen [`GeoError::UndefinedNames`], som navngir dem.
    #[default]
    Reject,
    /// Hvert navn blir en glider med verdien 1, i samme angresteg som objektet.
    Create,
}

/// Hva en definisjon på øverste nivå er.
enum Intent {
    /// `Farge`, `Vis`, `Skjul` og `SettVerdi`.
    Action,
    /// En grafkommando uten løsningsnummer: ett punkt per løsning.
    Graph(GraphKind, Vec<ObjectId>),
    /// En konstruksjonskommando, med definisjonen til hver løsning.
    Commands(Vec<Definition>),
    /// En romkommando som deles i ett uttrykk per løsning.
    Split(Vec<Expr>),
    /// Et vanlig uttrykk.
    Value,
}

/// Navnet en løsning uten navn får: `L`, `L_1`, …
#[expect(
    clippy::expect_used,
    reason = "søket går gjennom uendelig mange navn, og bare endelig mange er tatt"
)]
fn solution_name(taken: impl Fn(&str) -> bool) -> String {
    std::iter::once("L".to_owned())
        .chain((1..).map(|n| format!("L_{n}")))
        .find(|name| !taken(name))
        .expect("uendelig mange navn")
}

fn no_points() -> GeoError {
    GeoError::InvalidDefinition(msg!("geo.noPoints"))
}

/// `Skjæring(f, g, 3)` når kommandoen bare gir `count` løsninger: det er ikke «ingen punkter».
fn no_such_solution(index: usize, count: usize) -> GeoError {
    GeoError::InvalidDefinition(msg!("geo.noSuchSolution", index = index, count = count))
}

/// Feilen å melde når en grafkommando ikke fant noe; `None` når alle løsninger er prøvd og det
/// ikke finnes noen. Gjelder også kladden med skrevne argumenter (`Skjæring(x^2, y = -1)`, E34 (4)).
pub(crate) fn nothing_in_range(
    state: &State,
    kind: GraphKind,
    ids: &[ObjectId],
) -> Option<GeoError> {
    // To like grafer har skjæringspunkter overalt; å zoome ut hjelper ikke. Er de bare like
    // der begge er definert (`x` og `x²/x`, eller `g` med definisjonsmengde), sies det.
    if let (GraphKind::Intersections, [a, b]) = (kind, ids) {
        if graph::coincide(state, *a, *b) {
            return Some(GeoError::InvalidDefinition(msg!("geo.sameGraphs")));
        }
        if graph::overlap(state, *a, *b) {
            return Some(GeoError::InvalidDefinition(msg!("geo.graphsOverlap")));
        }
    }
    // En funksjon som er null på en hel strekning, har ingen nullpunkter å liste opp, men den
    // har nuller (E34 (6)).
    if let (GraphKind::Roots, [f]) = (kind, ids)
        && let Some((from, to)) = graph::zero_stretch(state, *f)
    {
        return Some(GeoError::InvalidDefinition(msg!("cas.zeroOnInterval", from = from, to = to)));
    }
    let definition = graph::definition(state, kind, ids, 0, WHOLE_LINE)?;
    let (from, to) = WHOLE_LINE;
    let (_, flags) = state.notes.watching(|| graph::definitions(state, kind, ids, from, to));
    // Bare et fullstendig søk over hele tallinja er et bevis for at det ikke finnes noe.
    let searched = graph::limited_search(state, &definition).is_some();
    (searched || flags.incomplete).then(|| none_in_range(kind, flags.incomplete))
}

/// Meldingen når et numerisk søk i det synlige utsnittet ikke fant noe.
fn none_in_range(kind: GraphKind, incomplete: bool) -> GeoError {
    let nothing = match kind {
        GraphKind::Roots => msg!("geo.noRoots"),
        GraphKind::Extrema(_) => msg!("geo.noExtrema"),
        GraphKind::Intersections => msg!("geo.noGraphIntersections"),
    };
    // Søket kunne kanskje ikke se alt.
    GeoError::InvalidDefinition(match incomplete {
        false => nothing,
        true => msg!("geo.incompleteSearch", result = nothing),
    })
}

/// Feilen når en redigering må si hvilken løsning den mener, med et eksempel.
fn several_solutions(expr: &Expr, count: usize) -> GeoError {
    let value = match expr {
        Expr::Assign { params: None, pieces, .. } => &pieces[0].value,
        other => other,
    };
    GeoError::InvalidExpression(match value {
        Expr::Call { name, args } => {
            let args = args.iter().cloned().chain([Expr::int(1)]).collect();
            let example = to_text(&Expr::call(name.clone(), args));
            msg!("geo.severalSolutionsExample", count = count, example = example)
        }
        _ => msg!("geo.severalSolutions", count = count),
    })
}

/// Feilen når en inntasting ville laget glidere og det ikke er bedt om.
fn undefined_unless_created(sliders: Sliders, made: Vec<String>) -> Result<(), GeoError> {
    match (sliders, made.is_empty()) {
        (Sliders::Reject, false) => Err(GeoError::UndefinedNames(made)),
        _ => Ok(()),
    }
}

/// En inntasting delt i navn og definisjon.
struct Parsed {
    name: Option<String>,
    expr: Expr,
}

/// Verdien av et uttrykk som er et tall skrevet rett ut (`3`, `-0.5`, `30°`).
fn written_number(expr: &Expr) -> Option<f64> {
    match expr {
        Expr::Unary { op: UnaryOp::Degree, expr } => literal_value(expr).map(f64::to_radians),
        other => literal_value(other),
    }
}

mod edit;
mod entry;
mod shape;
mod suggest;
