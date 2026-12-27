//! Punktene radene i en deloppgave finner (D341, Q24): finner de to eller flere, rammer figuren i
//! besvarelsen inn dem og skjæringen med y-aksen, med luft rundt. Finner de ett punkt eller ingen,
//! velger figuren utsnitt etter særpunktene på grafene (D119) og tar med punktet (#59, eierens valg
//! 2026-12-23, `Session::answer_figure`).
//!
//! Agentens valg (sporet `besvarelse`, 2026-12-18):
//! - Et punkt radene finner er et punkt raden viser (`A := (2, -1)`, `Ekstremalpunkt(f)`,
//!   `Nullpunkt(f)`, `Skjæring(f, g)`), en løsning av `Løs`/`Nullpunkt` lagt på grafene raden
//!   nevner (`Løs(f(x) = 0)` gir `(1, 0)` og `(3, 0)`; uten graf står løsningen på x-aksen), og
//!   tangeringspunktet i `Tangent(a, f)`. Punkter skrevet rett inn i `Linje((0, 200), (40, 900))`
//!   teller som punktene i `Linje(A, B)` (#59).
//! - Alt figuren viser som ikke er en graf eller en rett linje (punkter, linjestykker, mangekanter,
//!   sirkler, punktlister, diagrammer sendt fra regnearket) teller som funnet: en trekant eller et
//!   histogram rammes inn etter hjørnene sine.
//! - Løsningene leses fra radens eget svar (motorens tekstform), så figuren og raden er enige; ingen
//!   likning løses på nytt her.

use std::collections::BTreeSet;

use setika_expr::commands::{self, CasOp, Op};
use setika_expr::{BinaryOp, Expr};
use setika_geo::{Construction, ObjectId, Shape};

use super::answers::AnswerRow;
use crate::SurfaceKind;
use crate::render::view_fit::{SEARCH, anchors};

/// Hvor langt (i enheter, eller høyden punktene spenner når den er større) x-aksen kan ligge fra
/// punktene og likevel tas med i utsnittet.
const AXIS_REACH: f64 = 4.0;

/// Punktene `rows` finner i planet blant objektene `ids` figuren viser. Tom når radene ikke finner
/// noe.
pub(crate) fn found_points(
    c: &Construction,
    rows: &[AnswerRow],
    ids: &BTreeSet<ObjectId>,
) -> Vec<(f64, f64)> {
    let mut points = Vec::new();
    for &id in ids {
        shown_points(c, id, &mut points);
    }
    for row in rows.iter().filter(|r| r.included && r.surface == SurfaceKind::Plane) {
        let Some(op) = command_of(c, &row.row.input) else { continue };
        match op {
            Found::Solutions(call) => {
                // Punktene står på hver sin linje (D383), også et punkt en rad i en annen
                // deloppgave eier. De avrundede leses ikke: de er de samme punktene litt
                // forskjøvet, og ville talt som flere (`several`).
                let lines = row.row.result.iter().skip(1).filter(|l| !l.shown_approximate());
                let lines = lines.map(|l| &l.value);
                for answer in row.row.output.iter().chain(lines) {
                    solution_points(c, &call, &answer.text, &mut points);
                }
            }
            Found::Tangent(args) => tangent_point(c, &args, &mut points),
            Found::Written(args) => {
                let mut xs = Vec::new();
                args.iter().for_each(|a| collect(c, a, &mut xs, &mut points));
            }
        }
    }
    points.retain(|(x, y)| x.is_finite() && y.is_finite());
    points
}

/// Finner radene minst to ulike punkter (D341)? Ellers gjelder særpunktene på grafene (D119, #59).
pub(crate) fn several(points: &[(f64, f64)]) -> bool {
    let same = |a: (f64, f64), b: (f64, f64)| {
        let scale = a.0.abs().max(a.1.abs()).max(b.0.abs()).max(b.1.abs()).max(1.0);
        (a.0 - b.0).abs() <= 1e-9 * scale && (a.1 - b.1).abs() <= 1e-9 * scale
    };
    points.iter().any(|&p| !same(p, points[0]))
}

/// `points` med det figuren rammer inn rundt dem (D341): skjæringen med y-aksen for grafene blant
/// `ids`, også når den ligger langt unna (brukerens valg), topp- og bunnpunktene mellom punktene og
/// x-aksen når den ligger nær.
pub(crate) fn framed_points(
    c: &Construction,
    ids: &BTreeSet<ObjectId>,
    mut points: Vec<(f64, f64)>,
) -> Vec<(f64, f64)> {
    let graphs: Vec<ObjectId> = ids.iter().copied().collect();
    let frame = c.graph_frame(&graphs, SEARCH);
    let finite =
        |p: &setika_geo::Point2| (p.x.is_finite() && p.y.is_finite()).then_some((p.x, p.y));
    points.extend(frame.y_axis.iter().filter_map(finite));
    // Topp- og bunnpunktene grafene har mellom punktene, så kurven mellom dem har luft og ikke
    // går ut av kanten (`Løs(f(x) = 0)` viser bunnpunktet mellom nullpunktene).
    let (x0, x1) = points
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p.0), hi.max(p.0)));
    points.extend(frame.key.iter().filter_map(finite).filter(|p| (x0..=x1).contains(&p.0)));
    // Ligger x-aksen like utenfor eller like innenfor kanten, tas den med, så aksetallene får plass
    // og ikke kolliderer med kanten.
    let (y0, y1) = points
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p.1), hi.max(p.1)));
    let reach = (y1 - y0).max(AXIS_REACH);
    if (y0 - reach..=y1 + reach).contains(&0.0) {
        points.push((x0, 0.0));
    }
    points
}

/// Punktene et objekt figuren viser, gir: et punkt, punktene i en liste, og endene og hjørnene til
/// figurer, og knekkpunktene i stykkevise kurver som diagrammer. Grafer, kurver og rette linjer gir
/// ingenting selv; det er punktene på dem raden finner.
fn shown_points(c: &Construction, id: ObjectId, out: &mut Vec<(f64, f64)>) {
    if c.get(id).is_some_and(|o| o.kind.is_sampled()) {
        return;
    }
    for primitive in c.primitives_of(id) {
        match &primitive.shape {
            Shape::Line { .. } => {}
            shape => anchors(shape, out),
        }
    }
}

/// Hva en rad finner: løsninger (`Løs`, `Nullpunkt` uten vist punkt) eller et tangeringspunkt.
enum Found {
    /// Kallet raden gjør, for å finne grafene løsningene ligger på.
    Solutions(Expr),
    /// Argumentene til `Tangent`.
    Tangent(Vec<Expr>),
    /// Argumentene til `Linje`: punkter skrevet rett inn (`Linje((0, 200), (40, 900))`) er punkter
    /// raden viser, som `A` i `Linje(A, B)` (#59).
    Written(Vec<Expr>),
}

/// Kommandoen raden kjører, når den finner punkter.
fn command_of(c: &Construction, input: &str) -> Option<Found> {
    let parsed = c.parse(input).ok()?;
    let value = parsed.assigned_value().cloned().unwrap_or(parsed);
    let Expr::Call { name, args } = &value else { return None };
    if commands::named(name)
        .any(|command| matches!(command.op, Op::Construction { tag: "LineThrough", .. }))
    {
        return Some(Found::Written(args.clone()));
    }
    let op = commands::named(name).find_map(|command| match command.op {
        Op::Cas(op) => Some(op),
        _ => None,
    })?;
    match op {
        CasOp::Solve | CasOp::Roots => Some(Found::Solutions(value)),
        CasOp::Tangent => Some(Found::Tangent(args.clone())),
        _ => None,
    }
}

/// Løsningene i svaret `output` (`x = 1 ∨ x = 3`, `{x = 1, x = 3}`) som punkter på grafene `call`
/// nevner; uten graf på x-aksen.
fn solution_points(c: &Construction, call: &Expr, output: &str, out: &mut Vec<(f64, f64)>) {
    let Ok(answer) = c.parse(output) else { return };
    let mut xs = Vec::new();
    let mut tuples = Vec::new();
    collect(c, &answer, &mut xs, &mut tuples);
    out.extend(tuples);
    let mut graphs = BTreeSet::new();
    functions_in(c, call, &mut graphs);
    for x in xs {
        if graphs.is_empty() {
            out.push((x, 0.0));
        }
        for &graph in &graphs {
            if let Some(y) = c.eval_function(graph, &[x]).filter(|y| y.is_finite()) {
                out.push((x, y));
            }
        }
    }
}

/// Løsninger `v = tall` og punkter i et svar.
fn collect(c: &Construction, expr: &Expr, xs: &mut Vec<f64>, tuples: &mut Vec<(f64, f64)>) {
    match expr {
        Expr::Binary { op: BinaryOp::Or | BinaryOp::And, lhs, rhs } => {
            collect(c, lhs, xs, tuples);
            collect(c, rhs, xs, tuples);
        }
        Expr::List(items) => items.iter().for_each(|item| collect(c, item, xs, tuples)),
        Expr::Equation { lhs, rhs } => match (&**lhs, &**rhs) {
            (_, Expr::Tuple(_)) => collect(c, rhs, xs, tuples),
            (Expr::Symbol(_), value) => xs.extend(c.eval(value).ok()),
            _ => {}
        },
        Expr::Assign { pieces, .. } if pieces.len() == 1 => {
            collect(c, &pieces[0].value, xs, tuples);
        }
        Expr::Tuple(items) if items.len() == 2 => {
            if let (Ok(x), Ok(y)) = (c.eval(&items[0]), c.eval(&items[1])) {
                tuples.push((x, y));
            }
        }
        _ => {}
    }
}

/// Funksjonene et uttrykk kaller (`f` i `Løs(f(x) = g(x))`), eller nevner som argument
/// (`Nullpunkt(f)`).
fn functions_in(c: &Construction, expr: &Expr, out: &mut BTreeSet<ObjectId>) {
    let mut function = |name: &str| {
        if let Some(id) =
            c.find(name).filter(|id| c.get(*id).is_some_and(|o| o.kind.may_be_graph()))
        {
            out.insert(id);
        }
    };
    match expr {
        Expr::Symbol(name) => function(name),
        Expr::Call { name, args } => {
            function(name);
            args.iter().for_each(|a| functions_in(c, a, out));
        }
        Expr::Binary { lhs, rhs, .. }
        | Expr::Equation { lhs, rhs }
        | Expr::Relation { lhs, rhs, .. } => {
            functions_in(c, lhs, out);
            functions_in(c, rhs, out);
        }
        Expr::Unary { expr, .. } => functions_in(c, expr, out),
        Expr::List(items) | Expr::Tuple(items) => {
            items.iter().for_each(|a| functions_in(c, a, out));
        }
        _ => {}
    }
}

/// Tangeringspunktet i `Tangent(a, f)`: `(a, f(a))`, eller punktet når det er gitt som punkt.
fn tangent_point(c: &Construction, args: &[Expr], out: &mut Vec<(f64, f64)>) {
    let [at, graph, ..] = args else { return };
    let mut graphs = BTreeSet::new();
    functions_in(c, graph, &mut graphs);
    match at {
        Expr::Tuple(items) if items.len() == 2 => {
            if let (Ok(x), Ok(y)) = (c.eval(&items[0]), c.eval(&items[1])) {
                out.push((x, y));
            }
        }
        at => {
            let Ok(x) = c.eval(at) else { return };
            for graph in graphs {
                if let Some(y) = c.eval_function(graph, &[x]).filter(|y| y.is_finite()) {
                    out.push((x, y));
                }
            }
        }
    }
}
