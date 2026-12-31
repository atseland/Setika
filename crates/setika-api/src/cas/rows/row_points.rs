//! Punktet et navn i en rad står for (`N = Nullpunkt(f)`), og de eksakte punktene raden gir
//! radene under.

use super::reuse::Trace;
use super::row::Row;
use super::run::{Outcome, run};
use crate::cas::engine::{Definition, Definitions, SymbolicCas};
use crate::cas::point_answer::{as_calculated, point_command, solution_points};
use setika_expr::Expr;
use setika_geo::{Construction, ObjectKind};

/// #174 (D382): `N = Nullpunkt(f)` viser løsningene som raden uten navn
/// (`x = -1 ∨ x = 2`), og `N` er punktet raden eier, ikke lista: radene under får punktet, og
/// `names.rs` skriver `N = (-1, 0)` på egen linje. Det samme for `E = Ekstremalpunkt(f)` og
/// `T = Toppunkt(f)` (også `Bunnpunkt`, `Terrassepunkt` og `Vendepunkt`, #200). Bare når
/// hver løsning er et tall (`x = c`) eller et punkt: en familie (`x = k·π`) eller ingen løsning
/// binder ikke navnet til et punkt utsnittet har valgt.
pub(super) fn root_point(
    saved: &Row,
    full: &Expr,
    outcome: Outcome,
    c: &Construction,
    cas: &SymbolicCas,
    definitions: &Definitions,
) -> Outcome {
    let (Expr::Assign { name, params: None, .. }, Some(call @ Expr::Call { name: command, args })) =
        (full, full.assigned_value())
    else {
        return outcome;
    };
    let Some(op) = point_command(command) else { return outcome };
    // Et skjult punkt (Egenskaper) står ikke i raden (`names.rs::shown_by`): navnet får svaret
    // slik raden viser det, som når raden er skjult.
    let Some(main) = saved.object(c).filter(|o| o.style.visible) else { return outcome };
    let Some(at) = main.value.as_point() else { return outcome };
    if args.len() != 1 || outcome.error.is_some() {
        return outcome;
    }
    let Some(Expr::List(solutions)) = outcome.result.as_ref().and_then(Expr::assigned_value) else {
        return outcome;
    };
    let points = solution_points(op, &as_calculated(solutions));
    let near = |e: &Expr, to: f64| {
        setika_expr::eval_f64(e, &setika_expr::EmptyEnv)
            .is_ok_and(|v| (v - to).abs() <= 1e-6 * (1.0 + to.abs()))
    };
    let close = |p: &Expr| matches!(p, Expr::Tuple(parts) if near(&parts[0], at.x) && near(&parts[1], at.y));
    let Some(point) = points.and_then(|points| points.into_iter().find(|p| close(p))) else {
        return outcome;
    };
    let shown = run(saved.mode, call.clone(), c, cas, definitions);
    if shown.error.is_some() || shown.lines.is_empty() {
        return outcome;
    }
    Outcome {
        result: Some(Expr::assign(name.clone(), None, point)),
        lines: shown.lines,
        decimal: shown.decimal,
        long: shown.long,
        output: shown.output,
        ..outcome
    }
}

/// `N = Nullpunkt(f, 1)` og `E = Ekstremalpunkt(f, 1)` (også `Toppunkt` og de andre tre): punktet
/// med nummer er et objekt i figuren,
/// og raden viser det (`names.rs`). Motoren regner ikke ut kallet, så `N` under er figurens punkt.
pub(super) fn numbered_point(full: &Expr, saved: &Row, c: &Construction) -> bool {
    let (Expr::Assign { params: None, .. }, Some(Expr::Call { name, args })) =
        (full, full.assigned_value())
    else {
        return false;
    };
    point_command(name).is_some()
        && args.len() == 2
        // Også skjult i Egenskaper står punktet i raden, så `N` er det.
        && saved.object(c).is_some_and(|o| o.value.as_point().is_some())
}

/// E132, E138 (g): raden lager et punkt med verdi, og motoren lot kallet stå med verdien av et
/// figurobjekt i stedet for navnet: lengden av et linjestykke (siden `c` i en mangekant, så
/// `PunktPå(c, 1)` blir `PunktPå(4, 1)`) eller uttrykket til en funksjon (`PunktPå(f, 1)` blir
/// `PunktPå(x^2, 1)`), også i rommet (`Skjæring(s, t)` blir `Skjæring(6.9, 6.9)`, #281). Punktet i figuren er svaret. Grafpunktene (`Skjæring(f, g, 1)`) har sin
/// egen vei i navngivingen.
pub(super) fn filled_in(saved: &Row, full: &Expr, result: Option<&Expr>, c: &Construction) -> bool {
    let call = |e: &Expr| match e.assigned_value().unwrap_or(e) {
        Expr::Call { name, args } => Some((name.clone(), args.clone())),
        _ => None,
    };
    let (Some((written, before)), Some((answered, after))) = (call(full), result.and_then(call))
    else {
        return false;
    };
    let replaced = before.len() == after.len()
        && before.iter().zip(&after).any(|(b, a)| match b {
            Expr::Symbol(name) if a != b => {
                c.find(name).and_then(|id| c.get(id)).is_some_and(|o| {
                    matches!(
                        o.kind,
                        ObjectKind::Segment
                            | ObjectKind::Segment3
                            | ObjectKind::Arc
                            | ObjectKind::Function
                    )
                })
            }
            _ => false,
        });
    written == answered
        && replaced
        && saved.object(c).is_some_and(|o| {
            matches!(o.kind, ObjectKind::Point | ObjectKind::Point3)
                && o.value.is_defined()
                && c.graph_point_siblings(o.id).is_empty()
        })
}

/// Gi radene under de eksakte punktene raden viste for objektene den eier (`owned`), i stedet for
/// figurens flyttall, og si hvilke navn det gjelder (#205). Navnet raden selv definerer, har punktet
/// fra før ([`root_point`]).
pub(super) fn give_exact_points(
    c: &Construction,
    owned: &[String],
    trace: &Trace,
    sequential: &mut Definitions,
) -> Vec<String> {
    let Some(answer) = &trace.points else { return Vec::new() };
    let objects: Vec<_> = owned.iter().filter_map(|n| c.get(c.find(n)?)).collect();
    let mut names = Vec::new();
    for (id, point) in answer.exact_points(&objects) {
        let Some(object) = c.get(id) else { continue };
        let definition = Definition::plain(None, point);
        let own = trace.passed.as_ref().is_some_and(|(name, ..)| *name == object.name);
        if own {
            // Viser ikke raden punktet (det er skjult), står navnet for hele svaret.
            if sequential.get(&object.name) != Some(&definition) {
                continue;
            }
        } else {
            sequential.insert(object.name.clone(), definition);
        }
        names.push(object.name.clone());
    }
    names
}
