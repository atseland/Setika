//! Raden prøvd på en kopi av figuren: om den kan lage et objekt, og feilen når figuren avviser
//! argumentene.

use super::row::Row;
use crate::cas::engine;
use setika_expr::commands::{self, CasOp, Op};
use setika_expr::{Expr, msg};
use setika_geo::{Construction, ObjectKind};

/// Kan rad `row` (fra 1) lage et objekt? Prøves på en kopi av figuren, så en skjult rad
/// (`Retningsfelt(1)` uten øye) er gyldig som en vist (#99).
pub(super) fn makes_object(rows: &[Row], row: usize, c: &Construction) -> bool {
    super::source::graphics_source(rows, row, c)
        .is_ok_and(|expr| c.clone().input_with(expr, setika_geo::Sliders::Reject).is_ok())
}

/// Feilen for en figurrad når figuren avviser argumentene: et tall der den trenger et punkt, eller
/// omvendt. Skrivemåten der registeret har den (D52), ellers figurens egen forklaring. Prøves på
/// en kopi av figuren. Et navn som mangler (glider, D364), og et kall figuren godtar, gir `None`.
pub(super) fn refused_arguments(
    expr: &Expr,
    rows: &[Row],
    row: usize,
    c: &Construction,
) -> Option<setika_expr::Message> {
    use setika_geo::GeoError as G;
    let call = match expr {
        Expr::Assign { params: None, .. } => expr.assigned_value().unwrap_or(expr),
        other => other,
    };
    let Expr::Call { name, args } = call else { return None };
    let source = super::source::graphics_source(rows, row, c).ok()?;
    let error = c.clone().input_with(source, setika_geo::Sliders::Reject).err()?;
    if !matches!(
        error,
        G::InvalidDefinition(_)
            | G::InvalidExpression(_)
            | G::WrongType { .. }
            | G::Arguments { .. }
            | G::UnknownFunction(_)
    ) {
        return None;
    }
    let usage = commands::usage(name, args.len());
    Some(match usage.is("cas.usageHelp") || is_fixed_argument(&error) {
        true => error.message(),
        false => usage,
    })
}

/// #185: et tall fra figuren (en glider) på en plass i en figurkommando som ikke kan følge det
/// (`Skjæring(f, g, n)`, `RegulærMangekant(A, B, n)`, nummeret på en tangent, grensene i et søk)
/// gir figurens feil, ikke et ekko fra CAS. Prøves bare når et argument nevner et tall i figuren.
pub(super) fn fixed_argument(
    expr: &Expr,
    rows: &[Row],
    row: usize,
    c: &Construction,
) -> Option<setika_expr::Message> {
    let call = match expr {
        Expr::Assign { params: None, .. } => expr.assigned_value().unwrap_or(expr),
        other => other,
    };
    let Expr::Call { name, args } = call else { return None };
    let number = |name: &String| {
        c.find(name)
            .and_then(|id| c.get(id))
            .is_some_and(|o| matches!(o.kind, ObjectKind::Number | ObjectKind::Angle))
    };
    // Bare en figurkommando med en fast tallplass der argumentet nevner et tall i figuren; ellers
    // kopieres ikke figuren (hver CAS-rad med en glider regnes på nytt mens den dras).
    use commands::Param;
    let fixed = |i: usize| {
        commands::named(name).filter(|r| r.arity.accepts(args.len())).any(|r| match r.op {
            Op::Construction { tag, params } => {
                matches!(params.get(i), Some(Param::Index | Param::Count | Param::Number))
                    && !commands::follows_number(tag, i)
            }
            _ => false,
        })
    };
    if !args.iter().enumerate().any(|(i, a)| fixed(i) && a.free_symbols().iter().any(number)) {
        return None;
    }
    // Motoren regner selv ut `Tangent((5, 5), c, n)`, med punktet skrevet inn, der figuren bare tar
    // et punkt som finnes: nummeret er like fast der (#197).
    if engine::calls(call, CasOp::Tangent) {
        return Some(setika_geo::GeoError::InvalidDefinition(msg!("geo.argumentFixed")).message());
    }
    let source = super::source::graphics_source(rows, row, c).ok()?;
    let error = c.clone().input_with(source, setika_geo::Sliders::Reject).err()?;
    is_fixed_argument(&error).then(|| error.message())
}

fn is_fixed_argument(error: &setika_geo::GeoError) -> bool {
    matches!(error, setika_geo::GeoError::InvalidDefinition(m) if m.is("geo.argumentFixed"))
}
