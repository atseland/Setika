//! Hjørnene i en mangekant et mål spør etter: ligger de i ett plan, og krysser sidene hverandre?
//! Da finnes det ikke noe areal (eller volum over grunnflaten), og raden sier hvorfor. Hjørnene
//! leses slik de ligger nå, også når de er skrevet med navn. Eier ikke regelen for kryssing
//! ([`setika_geo::geom::crosses_itself`]) eller felles plan ([`setika_geo::corner_fault`]).

use crate::cas::engine::Definitions;
use setika_expr::commands::{self, MeasureOp, Op, SpaceOp};
use setika_expr::{Expr, Message, msg};
use setika_geo::{Construction, GeoValue, Point2, SpaceValue};

/// Navn oppløst til tall for kontrollen av mangekanter: enkle definisjoner (`t = 4`) og tall i
/// konstruksjonen (glidere).
struct CornerEnv<'a> {
    c: &'a Construction,
    definitions: &'a Definitions,
    depth: u8,
}

impl setika_expr::Env for CornerEnv<'_> {
    fn var(&self, name: &str) -> Option<f64> {
        if let Some(d) = self.definitions.get(name) {
            let plain = d.params.is_none() && d.sequence.is_none() && d.pieces.len() == 1;
            let deeper = CornerEnv { depth: self.depth.checked_sub(1)?, ..*self };
            return plain.then(|| setika_expr::eval_f64(&d.pieces[0].value, &deeper).ok())?;
        }
        self.c.find(name).and_then(|id| self.c.value(id)).and_then(GeoValue::as_number)
    }

    /// Funksjonskall i et hjørne (`(f(2), 3)`), så en kryssende mangekant ikke slipper unna
    /// kontrollen (E22): en definisjon med én parameter, med biten der argumentet ligger, eller
    /// en funksjon i konstruksjonen.
    fn call(&self, name: &str, args: &[f64]) -> Option<f64> {
        if let Some(d) = self.definitions.get(name) {
            let ([param], [x], None) = (d.params.as_deref()?, args, &d.sequence) else {
                return None;
            };
            let deeper = CornerEnv { depth: self.depth.checked_sub(1)?, ..*self };
            let at = setika_expr::BindVar { name: param, value: *x, parent: &deeper };
            let piece = setika_expr::pieces::index_at(&d.pieces, param, *x, &at)?;
            return setika_expr::eval_f64(&d.pieces[piece].value, &at).ok();
        }
        self.c.find(name).and_then(|id| self.c.eval_function(id, args))
    }
}

/// Koordinatene til hjørnet slik det ligger nå: et punkt i konstruksjonen, et navn definert som
/// punkt, eller `(x, y)` og `(x, y, z)` der navnene i uttrykkene er oppløst.
fn corner_point(
    corner: &Expr,
    c: &Construction,
    definitions: &Definitions,
    depth: u8,
) -> Option<Vec<f64>> {
    let env = CornerEnv { c, definitions, depth };
    let point = |e| corner_point(e, c, definitions, depth);
    match corner {
        Expr::Call { args, .. } if corner.vector_items().is_some() => point(&args[0]),
        Expr::Tuple(items) if (2..=3).contains(&items.len()) => {
            items.iter().map(|e| setika_expr::eval_f64(e, &env).ok()).collect()
        }
        Expr::Symbol(name) => {
            match c.find(name).and_then(|id| c.value(id)) {
                Some(GeoValue::Point(p)) => return Some(vec![p.x, p.y]),
                Some(GeoValue::Space(SpaceValue::Point(p))) => return Some(vec![p.x, p.y, p.z]),
                _ => {}
            }
            let d = definitions.get(name)?;
            let plain = d.params.is_none() && d.sequence.is_none() && d.pieces.len() == 1;
            let depth = depth.checked_sub(1)?;
            plain.then(|| corner_point(&d.pieces[0].value, c, definitions, depth))?
        }
        // Punktregning (`(2,1)+(2,2)`, `2*(2,1.5)`), så et beregnet hjørne ikke slipper unna
        // kontrollen (L3-G-2).
        Expr::Binary { op, lhs, rhs } => {
            let number = |e| setika_expr::eval_f64(e, &env).ok();
            let scaled = |p: Vec<f64>, k: f64| Some(p.into_iter().map(|v| v * k).collect());
            let sum = |p: Vec<f64>, q: Vec<f64>, k: f64| {
                (p.len() == q.len()).then(|| p.iter().zip(q).map(|(a, b)| a + k * b).collect())
            };
            use setika_expr::BinaryOp;
            match op {
                BinaryOp::Add => sum(point(lhs)?, point(rhs)?, 1.0),
                BinaryOp::Sub => sum(point(lhs)?, point(rhs)?, -1.0),
                BinaryOp::Mul => match (point(lhs), point(rhs)) {
                    (Some(p), None) => scaled(p, number(rhs)?),
                    (None, Some(p)) => scaled(p, number(lhs)?),
                    _ => None,
                },
                BinaryOp::Div => scaled(point(lhs)?, 1.0 / number(rhs)?),
                _ => None,
            }
        }
        Expr::Unary { op: setika_expr::UnaryOp::Neg, expr } => {
            Some(point(expr)?.into_iter().map(|v| -v).collect())
        }
        _ => None,
    }
}

/// Feilen i hjørnene, i planet eller i rommet. `None` når de avgrenser en flate, og når et av dem
/// ikke har en plass ennå (`(1, 1, k)`).
fn fault_of(corners: &[Expr], c: &Construction, definitions: &Definitions) -> Option<Message> {
    let points: Vec<Vec<f64>> =
        corners.iter().map(|p| corner_point(p, c, definitions, 8)).collect::<Option<_>>()?;
    if points.iter().all(|p| p.len() == 2) {
        let flat: Vec<Point2> = points.iter().map(|p| Point2::new(p[0], p[1])).collect();
        return setika_geo::geom::crosses_itself(&flat).then(|| msg!("geo.polygonCrosses"));
    }
    let lifted: Vec<setika_space::Point3> = points
        .iter()
        .map(|p| setika_space::Point3::new(p[0], p[1], p.get(2).copied().unwrap_or(0.0)))
        .collect();
    setika_geo::corner_fault(&lifted)
}

/// Feilen i figuren `figure`, en mangekant eller et legeme med en mangekant som grunnflate, skrevet
/// i kallet eller som et navn.
fn figure_fault(figure: &Expr, c: &Construction, definitions: &Definitions) -> Option<Message> {
    match figure {
        Expr::Symbol(name) => {
            let written = |value: &Expr| match value {
                Expr::Symbol(_) => None,
                value => figure_fault(value, c, definitions),
            };
            let Some(id) = c.find(name) else {
                return written(&definitions.get(name)?.pieces.first()?.value);
            };
            match c.value(id)? {
                GeoValue::Polygon(points) => {
                    setika_geo::geom::crosses_itself(points).then(|| msg!("geo.polygonCrosses"))
                }
                GeoValue::Space(SpaceValue::Polygon(points)) => setika_geo::corner_fault(points),
                // Et objekt uten verdi sier hvorfor i definisjonen sin.
                GeoValue::Undefined => {
                    written(super::value_of(&c.definition_expr(id).ok()?, name)?)
                }
                _ => None,
            }
        }
        Expr::Call { name, args } => {
            let is = |op| commands::named(name).any(|r| r.op == Op::Space(op));
            if is(SpaceOp::Polygon) {
                return fault_of(args, c, definitions);
            }
            if !is(SpaceOp::Prism) && !is(SpaceOp::Pyramid) {
                return None;
            }
            match args.as_slice() {
                [base, _] => figure_fault(base, c, definitions),
                [corners @ .., _] => fault_of(corners, c, definitions),
                [] => None,
            }
        }
        _ => None,
    }
}

/// Merknaden for figuren `object` uten verdi: hvorfor hjørnene ikke gir noen flate, eller at
/// løsningen ikke finnes ([`Construction::missing_answer`]), ellers at den ikke er definert.
pub(super) fn undefined_figure(
    row: &Expr,
    object: Option<setika_geo::ObjectId>,
    c: &Construction,
    definitions: &Definitions,
) -> Message {
    let figure = row.assigned_value().unwrap_or(row);
    figure_fault(figure, c, definitions)
        .or_else(|| c.missing_answer(object?))
        .unwrap_or_else(|| msg!("cas.undefined"))
}

/// Feilen når uttrykket spør etter et mål figuren ikke har: arealet av en mangekant som krysser seg
/// selv (L3-G-4), volumet over en slik grunnflate, og et mål av hjørner som ikke ligger i ett plan.
/// Omkretsen er summen av sidene, også når de krysser.
pub(super) fn measured_fault(
    expr: &Expr,
    c: &Construction,
    definitions: &Definitions,
) -> Option<Message> {
    if let Expr::Call { name, args } = expr
        && let [figure] = args.as_slice()
    {
        let is = |op| commands::named(name).any(|r| r.op == Op::Measure(op));
        let perimeter = is(MeasureOp::Perimeter);
        let measures =
            perimeter || is(MeasureOp::Area) || is(MeasureOp::Volume) || is(MeasureOp::SurfaceArea);
        if measures
            && let Some(fault) = figure_fault(figure, c, definitions)
            && !(perimeter && fault.code == "geo.polygonCrosses")
        {
            return Some(fault);
        }
    }
    expr.children().into_iter().find_map(|e| measured_fault(e, c, definitions))
}
