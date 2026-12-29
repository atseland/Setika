//! Målefunksjoner (`x(A)`, `Distance(A, B)`, `Areal`) regnet ut mot konstruksjonen før motoren ser raden,
//! og eksakt form for punkter og mangekanter. Eier ikke utregningen av raden (`run`).

use super::references::rewrite;
use crate::CasMode;
use crate::cas::engine::{self, shown};
use crate::cas::engine::{Definition, Definitions};
use crate::format;
use crate::result;
use crate::{ResultLine, ResultSign, ValueDto};
use setika_expr::commands::{self, MeasureOp, Op, SpaceOp};
use setika_expr::{Expr, is_builtin_function};
use setika_geo::{Construction, Definition as Built, ObjectId, ObjectKind};
use setika_geo::{angles, symbolic};
use std::cell::RefCell;

/// Målefunksjoner (`x(A)`, `Distance(A, B)`) regnes ut mot konstruksjonen før motoren får se
/// uttrykket.
pub(crate) fn measured(expr: &Expr, c: &Construction, definitions: &Definitions) -> Expr {
    measured_from(expr, c, definitions, &RefCell::default())
}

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
        self.c.find(name).and_then(|id| self.c.value(id)).and_then(setika_geo::GeoValue::as_number)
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

/// Hjørnet slik det ligger nå: et punkt i konstruksjonen, et navn definert som punkt, eller
/// `(x, y)` der navnene i uttrykkene er oppløst.
fn corner_point(
    corner: &Expr,
    c: &Construction,
    definitions: &Definitions,
    depth: u8,
) -> Option<setika_geo::geom::Point2> {
    let env = CornerEnv { c, definitions, depth };
    match corner {
        Expr::Call { args, .. } if corner.vector_items().is_some() => {
            corner_point(&args[0], c, definitions, depth)
        }
        Expr::Tuple(xy) if xy.len() == 2 => {
            let at = |e| setika_expr::eval_f64(e, &env).ok();
            Some(setika_geo::geom::Point2::new(at(&xy[0])?, at(&xy[1])?))
        }
        Expr::Symbol(name) => {
            if let Some(point) =
                c.find(name).and_then(|id| c.value(id)).and_then(setika_geo::GeoValue::as_point)
            {
                return Some(point);
            }
            let d = definitions.get(name)?;
            let plain = d.params.is_none() && d.sequence.is_none() && d.pieces.len() == 1;
            let depth = depth.checked_sub(1)?;
            plain.then(|| corner_point(&d.pieces[0].value, c, definitions, depth))?
        }
        // Punktregning (`(2,1)+(2,2)`, `2*(2,1.5)`), så et beregnet hjørne ikke slipper unna
        // kontrollen (L3-G-2).
        Expr::Binary { op, lhs, rhs } => {
            let point = |e| corner_point(e, c, definitions, depth);
            let number = |e| setika_expr::eval_f64(e, &env).ok();
            let scaled = |p: setika_geo::geom::Point2, k: f64| {
                setika_geo::geom::Point2::new(p.x * k, p.y * k)
            };
            use setika_expr::BinaryOp;
            match op {
                BinaryOp::Add => Some(point(lhs)? + point(rhs)?),
                BinaryOp::Sub => Some(point(lhs)? - point(rhs)?),
                BinaryOp::Mul => match (point(lhs), point(rhs)) {
                    (Some(p), None) => Some(scaled(p, number(rhs)?)),
                    (None, Some(p)) => Some(scaled(p, number(lhs)?)),
                    _ => None,
                },
                BinaryOp::Div => Some(scaled(point(lhs)?, 1.0 / number(rhs)?)),
                _ => None,
            }
        }
        Expr::Unary { op: setika_expr::UnaryOp::Neg, expr } => {
            let p = corner_point(expr, c, definitions, depth)?;
            Some(setika_geo::geom::Point2::new(-p.x, -p.y))
        }
        _ => None,
    }
}

/// Spør uttrykket etter arealet av en mangekant som krysser seg selv (L3-G-4)? Arealet er da ikke
/// entydig, og raden sier fra i stedet for å vise et tall som ser riktig ut. Hjørner skrevet med
/// navn (glidere og definisjoner) er oppløst før kontrollen.
pub(super) fn asks_area_of_crossing_polygon(
    expr: &Expr,
    c: &Construction,
    definitions: &Definitions,
) -> bool {
    let crossing = |arg: &Expr| match arg {
        Expr::Symbol(name) => c
            .find(name)
            .and_then(|id| c.value(id))
            .and_then(setika_geo::GeoValue::as_polygon)
            .is_some_and(setika_geo::geom::crosses_itself),
        // Mangekanten skrevet rett inn.
        Expr::Call { args: corners, .. } => {
            let points: Option<Vec<setika_geo::geom::Point2>> =
                corners.iter().map(|corner| corner_point(corner, c, definitions, 8)).collect();
            points.is_some_and(|p| setika_geo::geom::crosses_itself(&p))
        }
        _ => false,
    };
    let is_area =
        |name: &str| commands::named(name).any(|row| row.op == Op::Measure(MeasureOp::Area));
    match expr {
        Expr::Call { name, args } if is_area(name) && args.len() == 1 && crossing(&args[0]) => true,
        other => {
            other.children().into_iter().any(|e| asks_area_of_crossing_polygon(e, c, definitions))
        }
    }
}

/// Som [`measured`], og navnene på objektene som ble målt, legges i `used`.
pub(super) fn measured_from(
    expr: &Expr,
    c: &Construction,
    definitions: &Definitions,
    used: &RefCell<Vec<String>>,
) -> Expr {
    let items = setika_geo::item_variables(expr);
    rewrite(expr, &|e| {
        let Expr::Call { name, args } = e else { return None };
        if args.iter().any(|a| matches!(a, Expr::Symbol(s) if items.contains(s))) {
            return None;
        }
        // `x([1, 2])`: koordinaten til en vektor skrevet rett inn (KR12, G4). En funksjon eleven
        // har kalt `x`, går foran.
        if !definitions.contains_key(name)
            && let [v] = args.as_slice()
            && let Some(items) = v.vector_items()
            && let Some(i) = ["x", "y", "z"].iter().position(|n| n == name)
        {
            return items.get(i).cloned();
        }
        if let Some(midpoint) = symbolic_midpoint(name, args, c, definitions) {
            return Some(midpoint);
        }
        let object = |a: &Expr| matches!(a, Expr::Symbol(s) if c.find(s).is_some() && !for_solutions(s, c, definitions));
        // Avstanden fra et punkt til en sirkel skrevet rett inn regnes her (E64 (6)).
        let distance = commands::named(name).any(|r| r.op == Op::Measure(MeasureOp::Distance));
        // En linje eller sirkel i planet blant argumentene: et punkt skrevet som tallpar måles mot den.
        let plane = args.iter().any(|a| {
            matches!(a, Expr::Symbol(s) if c.find(s).and_then(|id| c.get(id)).is_some_and(|o| {
                matches!(o.kind, ObjectKind::Line | ObjectKind::Circle | ObjectKind::Conic)
            }))
        });
        // Linjer, plan og kuler skrevet rett inn i målet (`Avstand(A, Plan(z = 1))`) måles
        // sammen med objektene, og det samme gjør et punkt i rommet skrevet som tall
        // (`Avstand((1, 2, 3), g)` med `g` som et objekt uten definisjon i CAS-raden).
        let hook = !is_builtin_function(name)
            && !setika_cas::is_command(name)
            && !definitions.contains_key(name)
            && c.find(name).is_none()
            && !args.is_empty()
            && (args.iter().any(object)
                || (distance && args.iter().any(|a| written_circle(a) || written_sphere(a))))
            && args.iter().all(|a| {
                object(a)
                    || written_shape(a)
                    || written_space_point(a)
                    || ((plane || distance && args.iter().any(written_circle)) && written_pair(a))
                    || (distance && written_circle(a))
            });
        if !hook {
            if definitions.contains_key(name) || c.find(name).is_some() {
                return None;
            }
            let (named, figures) = written_figures_named(name, args, c, definitions)?;
            // Hjørner skrevet med tall (`(0, sqrt(2))`) trenger ikke figuren.
            if let Some(exact) = exact_measure(name, args, c) {
                return Some(exact);
            }
            let args = figures;
            let value = measured_value(name, &args, &named, definitions, used)?;
            // Motoren regner målet selv, slik det er skrevet.
            return (value != *e).then_some(value);
        }
        let value = measured_value(name, args, c, definitions, used)?;
        used.borrow_mut().extend(args.iter().filter_map(|a| match a {
            Expr::Symbol(s) => Some(s.clone()),
            _ => None,
        }));
        Some(value)
    })
}

/// Målet `name(args)` av objekter i `c`. Er alt objektene bygger på skrevet inn, regner motoren
/// målingen eksakt i navnene objektene er skrevet med; ellers er det tallet i figuren som måles.
fn measured_value(
    name: &str,
    args: &[Expr],
    c: &Construction,
    definitions: &Definitions,
    used: &RefCell<Vec<String>>,
) -> Option<Expr> {
    let Some(exact) = exact_measure(name, args, c) else {
        let call = Expr::call(name, args.to_vec());
        return symbolic::number(c.eval(&call).ok()?).ok();
    };
    // Koordinatene ble hentet etter at selve CAS-raden ble gjort om til radianer.
    let exact = if c.degrees() { angles::radian_form(&exact) } else { exact };
    // Figurens parametre tilhører konstruksjonen, også når en CAS-rad skygger for dem.
    // Behold frie glidere i Løs og la CAS regne røtter eksakt.
    use symbolic::{Binding, Lookup};
    let lookup = symbolic::lookup(c);
    let expanded = rewrite(&exact, &|node| {
        let Expr::Symbol(name) = node else { return None };
        let local = definitions.get(name)?;
        let Binding::Value(value) = lookup.binding(name)? else { return None };
        if *local == Definition::plain(None, value.clone()) {
            return None;
        }
        Some(value)
    });
    // Et mål av skrevne tallpar regner motoren selv.
    match &expanded {
        Expr::Call { name: n, args: a } if n == name && !a.iter().any(names_object(c)) => {
            Some(expanded)
        }
        _ => Some(measured_from(&expanded, c, definitions, used)),
    }
}

fn names_object(c: &Construction) -> impl Fn(&Expr) -> bool + '_ {
    |a| matches!(a, Expr::Symbol(s) if c.find(s).is_some())
}

/// Målet `name(args)` med figurer skrevet rett inn (`Lengde(Linjestykke(A, B))`,
/// `ErParallell(y = 2x, Linje(A, B))`): figurene får navn i en kopi av konstruksjonen, så de måles
/// som objekter med navn. Gir kopien og argumentene der. `None` når ingen figur er skrevet inn, når
/// motoren kan målet selv, og når figuren ikke kan lages.
pub(super) fn written_figures_named(
    name: &str,
    args: &[Expr],
    c: &Construction,
    definitions: &Definitions,
) -> Option<(Construction, Vec<Expr>)> {
    use commands::Owner;
    // Et hjørne som må konstrueres: et objekt radene ikke har verdien til, eller et kall som
    // `Midtpunkt(A, B)`. Arealet av en mangekant med andre hjørner regner motoren selv, eksakt.
    fn built(p: &Expr, object: &dyn Fn(&str) -> bool) -> bool {
        match p {
            Expr::Symbol(s) => object(s),
            Expr::Call { name, .. }
                if p.vector_items().is_none()
                    && commands::named(name).any(|r| r.owner() == Owner::Construction) =>
            {
                true
            }
            other => other.children().into_iter().any(|e| built(e, object)),
        }
    }
    let is = |op: MeasureOp| commands::named(name).any(|r| r.op == Op::Measure(op));
    let (perimeter, length) = (is(MeasureOp::Perimeter), is(MeasureOp::Length));
    let object = |s: &str| c.find(s).is_some() && !definitions.contains_key(s);
    let figure = |a: &Expr| match a {
        Expr::Equation { .. } => true,
        Expr::Call { name, args }
            if commands::named(name).any(|r| r.op == Op::Space(SpaceOp::Polygon)) =>
        {
            perimeter || args.iter().any(|p| built(p, &object))
        }
        // Lengden av en vektor mellom punkter regner motoren selv, eksakt.
        Expr::Call { name, .. } if a.vector_items().is_none() => {
            let owned = |owner| commands::named(name).any(|r| r.owner() == owner);
            match owned(Owner::Vector) {
                true => !length,
                false => owned(Owner::Construction) || owned(Owner::Space),
            }
        }
        _ => false,
    };
    let measures = commands::named(name).any(|r| matches!(r.op, Op::Measure(_)));
    if !measures
        || !args.iter().any(figure)
        || matches!(setika_cas::space_measure(name, args), Ok(Some(_)))
    {
        return None;
    }
    // `a := 2` finnes bare i radene, ikke i figuren.
    let from_rows = |a: &Expr| {
        rewrite(a, &|e| match e {
            Expr::Symbol(s) if c.find(s).is_none() && !matches!(s.as_str(), "x" | "y" | "z") => {
                definitions.get(s).and_then(super::run::number_definition).cloned()
            }
            _ => None,
        })
    };
    let mut copy = c.clone();
    let named = args
        .iter()
        .map(|a| {
            if !figure(a) {
                return Some(a.clone());
            }
            let ids = copy.input_with(from_rows(a), setika_geo::Sliders::Reject).ok()?;
            let object = copy.get(*ids.first()?)?;
            // En mangekant kommer med sidene sine. Flere punkter er ikke ett objekt å måle.
            let one =
                ids.len() == 1 || matches!(object.kind, ObjectKind::Polygon | ObjectKind::Polygon3);
            one.then(|| Expr::symbol(object.name.clone()))
        })
        .collect::<Option<Vec<_>>>()?;
    Some((copy, named))
}

/// Målene med punktene raden over ga eksakt (`E = (π/2, 1)` fra `Ekstremalpunkt`), satt inn for
/// punkter figuren bare har som flyttall: `x(E)` er `π/2`, ikke `1.5707963267949` (#205). Navnene
/// legges i `used`.
pub(super) fn exact_points_inserted(
    expr: &Expr,
    c: &Construction,
    definitions: &Definitions,
    used: &RefCell<Vec<String>>,
) -> Expr {
    // `Filtrer(l; x(Z) > 0, Z)`: `Z` er leddet, ikke punktet med samme navn.
    let items = setika_geo::item_variables(expr);
    let point = |name: &str| {
        let id = c.find(name).filter(|id| c.get(*id).is_some_and(|o| o.kind == ObjectKind::Point));
        let [piece] = definitions.get(name).filter(|d| d.params.is_none())?.pieces.as_slice()
        else {
            return None;
        };
        let Expr::Tuple(items) = &piece.value else { return None };
        let exact = items.len() == 2
            && piece.value.free_symbols().is_empty()
            && !setika_cas::has_decimal(&piece.value);
        (exact && exact_form(c, id?).is_none()).then(|| piece.value.clone())
    };
    rewrite(expr, &|e| {
        let Expr::Call { name, args } = e else { return None };
        if definitions.contains_key(name) {
            return None;
        }
        let coordinate = ["x", "y"].iter().position(|n| n == name);
        if coordinate.is_none() && !commands::named(name).any(|r| matches!(r.op, Op::Measure(_))) {
            return None;
        }
        let mut inserted = Vec::new();
        let args: Vec<Expr> = args
            .iter()
            .map(|a| {
                match a {
                    Expr::Symbol(s) if !items.contains(s) => {
                        point(s).inspect(|_| inserted.push(s.clone()))
                    }
                    _ => None,
                }
                .unwrap_or_else(|| a.clone())
            })
            .collect();
        if inserted.is_empty() {
            return None;
        }
        used.borrow_mut().extend(inserted);
        match (coordinate, args.as_slice()) {
            (Some(i), [Expr::Tuple(items)]) => items.get(i).cloned(),
            _ => Some(Expr::call(name, args)),
        }
    })
}

/// Står navnet på punktet `name` for løsningene raden ga (`N = Nullpunkt(sin)`, V1 i #174)? Da
/// måles ikke punktet i figuren: det er bare ett av dem, valgt av utsnittet (#176). `T =
/// Toppunkt(sin)` svarer med en familie av punkter, `Når((π/2 + k·2π, 1), Heltall(k))` (#200).
pub(super) fn for_solutions(name: &str, c: &Construction, definitions: &Definitions) -> bool {
    let family = |e: &Expr| {
        matches!(e, Expr::Call { name, args } if name == "Når"
            && matches!(args.first(), Some(Expr::Tuple(_))))
    };
    let solutions = |e: &Expr| {
        result::is_statement(e)
            || family(e)
            || matches!(e, Expr::List(items) if !items.is_empty() && items.iter().all(family))
    };
    c.find(name).and_then(|id| c.get(id)).is_some_and(|o| o.kind == ObjectKind::Point)
        && definitions.get(name).is_some_and(|d| {
            d.params.is_none() && matches!(d.pieces.as_slice(), [p] if solutions(&p.value))
        })
}

/// Navnet i det første målet (`Avstand(T, A)`, `Areal(Mangekant(T, A, B))`, `x(T)`) der et navn i
/// argumentene står for alle løsningene raden ga ([`for_solutions`]). Målet ville ellers regnet
/// med punktet utsnittet valgte, og raden sier fra som for `x(T)` (#200).
pub(super) fn measures_solutions(
    expr: &Expr,
    c: &Construction,
    definitions: &Definitions,
) -> Option<String> {
    if let Expr::Call { name, args } = expr
        && !definitions.contains_key(name)
        && commands::named(name).any(|r| matches!(r.op, Op::Measure(_)))
        && let Some(s) =
            args.iter().flat_map(Expr::free_symbols).find(|s| for_solutions(s, c, definitions))
    {
        return Some(s);
    }
    expr.children().into_iter().find_map(|e| measures_solutions(e, c, definitions))
}

/// Objektet som uttrykk motoren kan regne eksakt med: et punkt som tallpar og en mangekant som
/// `Mangekant(hjørner)`. Et fritt punkt står med koordinatene sine; et punkt skrevet som tallpar
/// beholder navnene (glidere) det er skrevet med, og et konstruert punkt står med formelen
/// ([`constructed_point`]). `None` når noe av det bygger på ikke har eksakt form.
pub(super) fn exact_form(c: &Construction, id: ObjectId) -> Option<Expr> {
    let object = c.get(id)?;
    if object.kind.is_space() {
        return None;
    }
    match &object.definition {
        Built::FreePoint { x, y } => {
            // Tallet står bare for koordinaten når det er det samme flyttallet: et punkt skrevet
            // `(2.4999999999996, 1)` er ikke `(2.5, 1)`, selv om tallet rundes til 12 siffer.
            #[expect(clippy::float_cmp, reason = "tallet skal være nøyaktig det samme flyttallet")]
            let number = |v: f64| {
                let n = symbolic::number(v).ok()?;
                let same = setika_expr::eval_f64(&n, &setika_expr::EmptyEnv).is_ok_and(|e| e == v);
                same.then_some(n)
            };
            Some(Expr::Tuple(vec![number(*x)?, number(*y)?]))
        }
        Built::Expression(pair @ Expr::Tuple(items))
            if items.len() == 2 && engine::written_all_the_way(c, object) =>
        {
            Some(pair.clone())
        }
        Built::Polygon { points } => {
            let corners = points.iter().map(|p| exact_form(c, *p)).collect::<Option<Vec<_>>>()?;
            Some(Expr::call(commands::norwegian(Op::Space(SpaceOp::Polygon)), corners))
        }
        Built::Inline(def) if def.tool() == "Polygon" => {
            let corners = super::figure_exact::corners(c, id)?;
            Some(Expr::call(commands::norwegian(Op::Space(SpaceOp::Polygon)), corners))
        }
        _ => plane_form(c, object).or_else(|| constructed_point(c, object)),
    }
}

/// Definisjonen radene under ser for et objekt en rad eier uten å gi det videre: punktene fra en
/// rad som lager flere punkter (`Skjæring(k, y = x)` gir `A` og `B`). Et punkt med eksakt form
/// ([`exact_form`]) står med den, som punktet fra `P = Skjæring(k, y = x, 2)`; figurens flyttall
/// ville gjort `x(A)` og `A` til desimalsvar med ≈ (#7). Ellers definisjonen i figuren.
pub(crate) fn owned_definition(
    c: &Construction,
    name: &str,
    figure: &Definitions,
) -> Option<Definition> {
    let in_figure = figure.get(name)?;
    let exact = c
        .find(name)
        .filter(|id| c.get(*id).is_some_and(|o| o.kind == ObjectKind::Point))
        .and_then(|id| exact_form(c, id))
        .filter(|e| matches!(e, Expr::Tuple(items) if items.len() == 2));
    Some(match exact {
        Some(point) => Definition::plain(None, point),
        None => in_figure.clone(),
    })
}

/// Bygger objektet `id` på et punkt motoren bare har funnet numerisk (en skjæring eller et
/// nullpunkt uten eksakt form), uten at objektet selv har eksakt form ([`exact_form`])? Da er tallene
/// det står med, flyttall, og en rad som bruker det, er bare tilnærmet (#52).
pub(crate) fn found_numerically(c: &Construction, id: ObjectId) -> bool {
    let searched = |object: &setika_geo::GeoObject| {
        let search = match &object.definition {
            Built::GraphIntersection { .. } | Built::Root { .. } | Built::Extremum { .. } => true,
            Built::Inline(def) => def.searches_interval(),
            _ => false,
        };
        search && exact_form(c, object.id).is_none()
    };
    let mut seen = std::collections::HashSet::new();
    let mut todo = vec![id];
    while let Some(next) = todo.pop() {
        let Some(object) = c.get(next).filter(|_| seen.insert(next)) else { continue };
        if searched(object) {
            return exact_form(c, id).is_none();
        }
        todo.extend_from_slice(object.parents());
    }
    false
}

/// Bygger objektet på et uttrykk eleven skrev med desimaltall (`p(x) = 0.5x + 1`)? Da er et svar
/// med ≈ tilnærmet fordi tallene er det (D45), ikke fordi det bare finnes som desimaltall (#63).
pub(crate) fn built_on_decimals(c: &Construction, id: ObjectId) -> bool {
    let mut seen = std::collections::HashSet::new();
    let mut todo = vec![id];
    while let Some(next) = todo.pop() {
        let Some(object) = c.get(next).filter(|_| seen.insert(next)) else { continue };
        // Også en linje skrevet rett inn i kallet: `Skjæring(y = 0.5x + 1, y = 3 - 0.25x)`.
        let written = match &object.definition {
            Built::Inline(def) => Some(def.written()),
            other => other.expr(),
        };
        if written.is_some_and(setika_cas::has_decimal) {
            return true;
        }
        todo.extend_from_slice(object.parents());
    }
    false
}

/// Hvor mange konstruerte punkter på rad [`exact_form`] går gjennom. Grensen verner stakken; hvert
/// punkt regnes bare én gang per oppslag ([`Constructed`]), så en kjede som deler seg, blir ikke dyr.
const CONSTRUCTED_DEPTH: usize = 32;

/// Punktene [`constructed_point`] har regnet ut i det oppslaget som pågår, og hvor dypt det er.
#[derive(Default)]
struct Constructed {
    depth: usize,
    found: std::collections::HashMap<ObjectId, Option<Expr>>,
}

thread_local! {
    static CONSTRUCTED: RefCell<Constructed> = RefCell::default();
}

/// Et konstruert punkt i planet (speilet, rotert, tyngdepunkt, skjæringspunkt) som tallpar, når
/// det bygger på punkter skrevet med tall og formelen stemmer med punktet i figuren
/// ([`super::figure_exact::exact_part`], [`crate::cas::points::solutions`]). Et punkt eleven
/// konstruerer, kan da brukes videre med eksakt svar (`Midtpunkt(M, C)`).
fn constructed_point(c: &Construction, object: &setika_geo::GeoObject) -> Option<Expr> {
    /// Går ut av et ledd; det ytterste glemmer punktene, så neste oppslag regner med figuren slik
    /// den er da.
    struct Leave;
    impl Drop for Leave {
        fn drop(&mut self) {
            CONSTRUCTED.with_borrow_mut(|state| {
                state.depth -= 1;
                if state.depth == 0 {
                    state.found.clear();
                }
            });
        }
    }
    if object.kind != ObjectKind::Point {
        return None;
    }
    let known = CONSTRUCTED.with_borrow_mut(|state| {
        if let Some(found) = state.found.get(&object.id) {
            return Some(found.clone());
        }
        if state.depth >= CONSTRUCTED_DEPTH {
            return Some(None);
        }
        state.depth += 1;
        None
    });
    if let Some(found) = known {
        return found;
    }
    let _leave = Leave;
    let point = super::figure_exact::exact_part_written(c, object, &engine::SymbolicCas::default())
        .or_else(|| {
            let found = crate::cas::points::solutions(c, object, &[object]);
            found.at(object).map(|exact| (exact.value.clone(), exact.decimal))
        })
        .filter(|(point, _)| matches!(point, Expr::Tuple(items) if items.len() == 2))
        .map(|(point, decimal)| if decimal { from_decimals(&point) } else { point });
    CONSTRUCTED.with_borrow_mut(|state| state.found.insert(object.id, point.clone()));
    point
}

/// Punktet `point`, regnet ut fra desimaltall, med hele tall skrevet som desimaltall med samme
/// tekst (`7`): det står likt, men regelen om desimalsvar ([`in_written_form`]) følger det videre
/// i kjeden, så `Midtpunkt(M, A)` gir `(0.5, 3.5)` og ikke `(1/2, 7/2)`.
pub(super) fn from_decimals(point: &Expr) -> Expr {
    use setika_expr::Number;
    let written = |text: &String| match text.parse::<f64>() {
        Ok(value) => Expr::Number(Number::Decimal { value, text: text.clone() }),
        Err(_) => Expr::Number(Number::Integer(text.clone())),
    };
    match point {
        Expr::Number(Number::Integer(text)) => written(text),
        Expr::Number(Number::Rational { num, den }) => {
            Expr::binary(setika_expr::BinaryOp::Div, written(num), written(den))
        }
        other => other.map_children(from_decimals),
    }
}

/// Et punkt i planet som tallpar: et skrevet tallpar, eller et objekt som kan skrives slik.
pub(super) fn plane_point(c: &Construction, e: &Expr) -> Option<Expr> {
    match e {
        Expr::Tuple(items) if items.len() == 2 => Some(e.clone()),
        Expr::Symbol(s) => match exact_form(c, c.find(s)?)? {
            point @ Expr::Tuple(_) => Some(point),
            _ => None,
        },
        _ => None,
    }
}

/// `Midtpunkt(A, C)` med et punkt skrevet med en ukjent (`C = (t + 3, 2t + 1)` i CAS): figuren kan
/// ikke tegne punktet, men midtpunktet er tallparet av gjennomsnittene, som motoren regner med
/// videre (`x(M)`, #48). `None` når figuren kan lage punktet, eller et argument ikke er et tallpar.
fn symbolic_midpoint(
    name: &str,
    args: &[Expr],
    c: &Construction,
    definitions: &Definitions,
) -> Option<Expr> {
    let midpoint =
        commands::named(name).any(|r| matches!(r.op, Op::Construction { tag: "Midpoint", .. }));
    let [a, b] = args else { return None };
    if !midpoint {
        return None;
    }
    let pair = |e: &Expr| match e {
        Expr::Tuple(items) if items.len() == 2 => Some(e.clone()),
        Expr::Symbol(s) => match definitions.get(s) {
            Some(Definition { params: None, pieces, sequence: None }) => match pieces.as_slice() {
                [piece] if piece.condition.is_none() => match &piece.value {
                    pair @ Expr::Tuple(items) if items.len() == 2 => Some(pair.clone()),
                    _ => None,
                },
                _ => None,
            },
            Some(_) => None,
            None => plane_point(c, e),
        },
        _ => None,
    };
    let (p, q) = (pair(a)?, pair(b)?);
    let unknown = |e: &Expr| {
        e.free_symbols().iter().any(|n| c.find(n).is_none() && !definitions.contains_key(n))
    };
    (unknown(&p) || unknown(&q)).then(|| midpoint_form(&p, &q)).flatten()
}

/// Midtpunktet mellom to punkter med like mange koordinater, som tuppel.
fn midpoint_form(a: &Expr, b: &Expr) -> Option<Expr> {
    let (Expr::Tuple(a), Expr::Tuple(b)) = (a, b) else { return None };
    let half = |(x, y): (&Expr, &Expr)| {
        Expr::binary(
            setika_expr::BinaryOp::Div,
            Expr::binary(setika_expr::BinaryOp::Add, x.clone(), y.clone()),
            Expr::int(2),
        )
    };
    (a.len() == b.len()).then(|| Expr::Tuple(a.iter().zip(b).map(half).collect()))
}

/// Midtnormalen til `a` og `b` i planet som `Linje(M, M + (-dy, dx))`, der `M` er midtpunktet og
/// `(dx, dy) = b - a`.
fn bisector_form(a: &Expr, b: &Expr) -> Option<Expr> {
    use setika_expr::BinaryOp::{Add, Sub};
    let (Expr::Tuple(p), Expr::Tuple(q)) = (a, b) else { return None };
    let ([ax, ay], [bx, by]) = (p.as_slice(), q.as_slice()) else { return None };
    let Some(Expr::Tuple(m)) = midpoint_form(a, b) else { return None };
    let d = |u: &Expr, v: &Expr| Expr::binary(Sub, v.clone(), u.clone());
    let other = Expr::Tuple(vec![
        Expr::binary(Sub, m[0].clone(), d(ay, by)),
        Expr::binary(Add, m[1].clone(), d(ax, bx)),
    ]);
    Some(Expr::call(commands::norwegian(Op::Space(SpaceOp::Line)), vec![Expr::Tuple(m), other]))
}

/// Sentrum i sirkelen eller midtpunktet på linjestykket `id`, som uttrykk.
fn center_form(c: &Construction, id: ObjectId) -> Option<Expr> {
    let object = c.get(id)?;
    let named = |id: &ObjectId| exact_form(c, *id);
    match &object.definition {
        Built::CircleCenterPoint { center, .. } | Built::CircleCenterRadius { center, .. } => {
            named(center)
        }
        Built::Segment { a, b } => midpoint_form(&named(a)?, &named(b)?),
        Built::Inline(def) => {
            let Some(Expr::List(args)) = object.definition.expr() else { return None };
            match def.tool() {
                "CircleCenterPoint" | "CircleCenterRadius" => plane_point(c, args.first()?),
                "Segment" => {
                    midpoint_form(&plane_point(c, args.first()?)?, &plane_point(c, args.get(1)?)?)
                }
                _ => None,
            }
        }
        // En sirkel eller et kjeglesnitt skrevet som likning: motoren finner sentrum.
        Built::Expression(equation @ Expr::Equation { .. }) => {
            let center = commands::of(commands::Owner::Construction)
                .find(|r| matches!(r.op, Op::Construction { tag: "Center", .. }))?;
            setika_cas::space_measure(center.name(), std::slice::from_ref(equation)).ok().flatten()
        }
        _ => None,
    }
}

/// Punktet og linjen i planet som uttrykk motoren regner eksakt med: midtpunktet og sentrum som
/// tallpar, og en linje gjennom to punkter som `Linje(A, B)`. `None` når noe av det bygger på ikke
/// har eksakt form, eller objektet ikke er en av disse.
fn plane_form(c: &Construction, object: &setika_geo::GeoObject) -> Option<Expr> {
    let line = |a: &Expr, b: &Expr| {
        Some(Expr::call(commands::norwegian(Op::Space(SpaceOp::Line)), vec![a.clone(), b.clone()]))
    };
    match &object.definition {
        Built::Midpoint { a, b } => midpoint_form(&exact_form(c, *a)?, &exact_form(c, *b)?),
        Built::Center { object } => center_form(c, *object),
        Built::LineThrough { a, b } => line(&exact_form(c, *a)?, &exact_form(c, *b)?),
        Built::PerpendicularBisector { a, b } => {
            bisector_form(&exact_form(c, *a)?, &exact_form(c, *b)?)
        }
        Built::Inline(def) => {
            let Some(Expr::List(args)) = object.definition.expr() else { return None };
            let point = |i: usize| plane_point(c, args.get(i)?);
            match def.tool() {
                "Midpoint" => midpoint_form(&point(0)?, &point(1)?),
                "Center" => match args.first()? {
                    Expr::Symbol(s) => center_form(c, c.find(s)?),
                    _ => None,
                },
                "LineThrough" => line(&point(0)?, &point(1)?),
                "PerpendicularBisector" => bisector_form(&point(0)?, &point(1)?),
                _ => None,
            }
        }
        // `Midtpunkt(D, E)` i rommet er en vanlig rad; punktene er skrevet inn.
        Built::Expression(Expr::Call { name, args })
            if object.kind == ObjectKind::Point3
                && args.len() == 2
                && commands::named(name)
                    .any(|r| matches!(r.op, Op::Construction { tag: "Center", .. })) =>
        {
            let point = |e: &Expr| match space_form(c, e, 8)? {
                tuple @ Expr::Tuple(_) => Some(tuple),
                _ => None,
            };
            midpoint_form(&point(&args[0])?, &point(&args[1])?)
        }
        // `LinjestykkeMedLengde(A, 3)`: endepunktet ligger vannrett ut fra `A`. Vinkelen er lagret
        // som flyttall, så bare vinkelen 0 er eksakt; andre retninger står med tallene.
        Built::PointAtDistance { from, length, angle } if *angle == 0.0 => {
            let Expr::Tuple(start) = exact_form(c, *from)? else { return None };
            let [x, y] = start.as_slice() else { return None };
            let length = symbolic::expand(length, &symbolic::lookup(c)).ok()?;
            let x = Expr::binary(setika_expr::BinaryOp::Add, x.clone(), length);
            Some(Expr::Tuple(vec![x, y.clone()]))
        }
        // `B := A`: punktet er et annet punkt i planet.
        Built::Expression(Expr::Symbol(name)) if object.kind == ObjectKind::Point => {
            match exact_form(c, c.find(name)?)? {
                point @ Expr::Tuple(_) => Some(point),
                _ => None,
            }
        }
        // En linje eller et kjeglesnitt skrevet som likning i `x` og `y`.
        Built::Expression(equation @ Expr::Equation { .. })
            if matches!(object.kind, ObjectKind::Line | ObjectKind::Circle | ObjectKind::Conic)
                && equation.free_symbols().iter().all(|n| n == "x" || n == "y") =>
        {
            Some(equation.clone())
        }
        _ => None,
    }
}

/// Linjen gjennom et punkt parallell med eller vinkelrett på en linje (`Parallell(l, A)`,
/// `Vinkelrett(l, (1, 1))`), eksakt når linjen og punktet er skrevet med hele tall og brøker
/// (E121). Linjen kan være en likning i `x` og `y` eller gå gjennom to slike punkter.
fn beside_exact(c: &Construction, object: &setika_geo::GeoObject) -> Option<Expr> {
    let (line, point, perpendicular) = beside_form(c, object, &|o| plane_form(c, o))?;
    if !(numbers_in(&line, false) && only_whole_numbers(&point)) {
        return None;
    }
    setika_cas::plane_line_beside(&line, &point, perpendicular).ok().flatten()
}

/// Linjen og punktet en parallell eller vinkelrett linje er laget av, og om den er vinkelrett.
/// `of` gir formen til en linje som er et objekt.
fn beside_form(
    c: &Construction,
    object: &setika_geo::GeoObject,
    of: &dyn Fn(&setika_geo::GeoObject) -> Option<Expr>,
) -> Option<(Expr, Expr, bool)> {
    let of = |line: ObjectId| of(c.get(line)?);
    match &object.definition {
        Built::Parallel { line, point } => Some((of(*line)?, exact_form(c, *point)?, false)),
        Built::Perpendicular { line, point } => Some((of(*line)?, exact_form(c, *point)?, true)),
        Built::Inline(def) if matches!(def.tool(), "Parallel" | "Perpendicular") => {
            let Some(Expr::List(args)) = object.definition.expr() else { return None };
            let line = match args.first()? {
                Expr::Symbol(name) => of(c.find(name)?)?,
                // `Vinkelrett(Linje((0, 0), (1, 2)), (0, 1))`: linjen står i kallet (#12 (c)).
                inline => inline_line(c, inline)?,
            };
            Some((line, plane_point(c, args.get(1)?)?, def.tool() == "Perpendicular"))
        }
        _ => None,
    }
}

/// Hvor mange linjer på rad ([`exact_line`]) som følges (normalen på en normal). Grensen verner
/// stakken.
const LINE_DEPTH: usize = 16;

/// Den eksakte likningen til linjen `object`, også når den er laget av desimaltall (#197): et
/// skrevet desimaltall er et eksakt tall. Tallene i likningen er da merket som desimaltall
/// ([`from_decimals`]), så raden viser dem med desimaler og `≈` når siffer faller bort (D45), mens
/// radene under regner eksakt. `None` når noe av det linjen bygger på, ikke har eksakt form.
pub(super) fn exact_line(
    c: &Construction,
    object: &setika_geo::GeoObject,
    cas: &engine::SymbolicCas,
) -> Option<Expr> {
    exact_line_within(c, object, cas, LINE_DEPTH)
}

fn exact_line_within(
    c: &Construction,
    object: &setika_geo::GeoObject,
    cas: &engine::SymbolicCas,
    depth: usize,
) -> Option<Expr> {
    if object.kind != ObjectKind::Line || depth == 0 {
        return None;
    }
    if let Some(exact) = plane_exact_value(c, object, cas) {
        return Some(exact).filter(|e| matches!(e, Expr::Equation { .. }));
    }
    let of = |o: &setika_geo::GeoObject| {
        plane_form(c, o).or_else(|| exact_line_within(c, o, cas, depth - 1))
    };
    let (equation, decimal) =
        if let Some((line, point, perpendicular)) = beside_form(c, object, &of) {
            if !(numbers_in(&line, true) && only_written_numbers(&point)) {
                return None;
            }
            let equation = setika_cas::plane_line_beside(&line, &point, perpendicular).ok()??;
            (equation, setika_cas::has_decimal(&line) || setika_cas::has_decimal(&point))
        } else {
            let form = plane_form(c, object)?;
            let Expr::Call { args, .. } = &form else { return None };
            let [a, b] = args.as_slice() else { return None };
            if !written_numbers_or_roots(&form) {
                return None;
            }
            (setika_cas::plane_line(a, b).ok()??, setika_cas::has_decimal(&form))
        };
    Some(if decimal { from_decimals(&equation) } else { equation })
}

/// En linje skrevet rett inn i et kall: `Linje(A, B)` gjennom to punkter i planet, eller en
/// likning i `x` og `y`, som uttrykk motoren regner eksakt med.
fn inline_line(c: &Construction, e: &Expr) -> Option<Expr> {
    match e {
        Expr::Call { name, args }
            if args.len() == 2
                && commands::named(name)
                    .any(|r| matches!(r.op, Op::Construction { tag: "LineThrough", .. })) =>
        {
            let (a, b) = (plane_point(c, &args[0])?, plane_point(c, &args[1])?);
            Some(Expr::call(commands::norwegian(Op::Space(SpaceOp::Line)), vec![a, b]))
        }
        Expr::Equation { .. } if e.free_symbols().iter().all(|n| n == "x" || n == "y") => {
            Some(e.clone())
        }
        _ => None,
    }
}

/// Bare hele tall (og `x`, `y`) i uttrykket, også inne i kall og likninger. `decimals`: også
/// desimaltall, som er eksakte tall når de er skrevet inn.
fn numbers_in(e: &Expr, decimals: bool) -> bool {
    use setika_expr::Number;
    match e {
        Expr::Number(Number::Integer(_)) => true,
        Expr::Number(Number::Decimal { .. }) => decimals,
        Expr::Symbol(name) => name == "x" || name == "y",
        Expr::Call { args, .. } => args.iter().all(|a| numbers_in(a, decimals)),
        Expr::Tuple(_) | Expr::Unary { .. } | Expr::Binary { .. } | Expr::Equation { .. } => {
            e.children().into_iter().all(|child| numbers_in(child, decimals))
        }
        _ => false,
    }
}

/// Bare hele tall, regneartene og tupler, med kallet til `Linje` ytterst: ingen funksjoner av
/// tallene (`cos(90)`), som i gradmodus ville regnes som radianer av motoren.
pub(super) fn only_whole_numbers(e: &Expr) -> bool {
    only_numbers(e, false, false)
}

/// Som [`only_whole_numbers`], men desimaltall er også med: et innskrevet desimaltall er et
/// eksakt tall. Svaret skrives da med desimaler ([`in_written_form`]).
pub(super) fn only_written_numbers(e: &Expr) -> bool {
    only_numbers(e, true, false)
}

/// Som [`only_written_numbers`], men røtter (`sqrt(2)`) er også med, for midtpunktet og linjen
/// gjennom to punkter: et punkt som er regnet ut, kan ha dem (`Nullpunkt(f)` gir `(-sqrt(2), 0)`).
/// Ikke for figurformlene i `figure_exact`, der røtter i hjørnene gir uttrykk motoren ikke
/// forenkler.
fn written_numbers_or_roots(e: &Expr) -> bool {
    only_numbers(e, true, true)
}

fn only_numbers(e: &Expr, decimals: bool, roots: bool) -> bool {
    let plain = |e: &Expr| plain_number(e, decimals, roots);
    match e {
        Expr::Call { name, .. } if roots && name == "sqrt" => plain(e),
        Expr::Call { args, .. } => args.iter().all(plain),
        other => plain(other),
    }
}

fn plain_number(e: &Expr, decimals: bool, roots: bool) -> bool {
    let plain = |e: &Expr| plain_number(e, decimals, roots);
    match e {
        Expr::Number(setika_expr::Number::Integer(_)) => true,
        Expr::Number(setika_expr::Number::Decimal { .. }) => decimals,
        Expr::Tuple(items) => items.iter().all(plain),
        Expr::Unary { expr, .. } => plain(expr),
        Expr::Binary { lhs, rhs, .. } => plain(lhs) && plain(rhs),
        Expr::Call { name, args } if roots && name == "sqrt" => args.iter().all(plain),
        _ => false,
    }
}

/// Det eksakte svaret `exact` på formen `form` slik raden viser det. Står et desimaltall i
/// formen, er det et eksakt tall, men svaret skrives med desimaler, som i en vanlig rad
/// (`docs/ARCHITECTURE.md`, «Desimaltall i en CAS-rad gir desimalsvar»): et punkt eller et tall
/// står eksakt bare når desimalene ikke er avrundet. Ellers `None`, og svaret står med ≈. En
/// linje med desimaltall står med tallene i figuren, som før.
pub(super) fn in_written_form(form: &Expr, exact: Expr) -> Option<Expr> {
    match setika_cas::has_decimal(form) {
        // Hele tall merkes som desimaltall ([`from_decimals`]), så regelen følger svaret videre.
        true => decimal_form(exact).map(|decimal| from_decimals(&decimal)),
        false => Some(exact),
    }
}

/// Det eksakte punktet eller tallet `exact` skrevet med desimaler, når ingen siffer er avrundet
/// bort. `None` for en linje, og når desimalene er avrundet.
pub(crate) fn decimal_form(exact: Expr) -> Option<Expr> {
    if matches!(exact, Expr::Equation { .. } | Expr::Call { .. }) {
        return None;
    }
    let decimal = setika_cas::decimalize(&exact, engine::DIGITS).ok()?;
    setika_cas::same_value(&exact, &decimal).then_some(decimal)
}

/// Likningen `exact` med desimaltall, når ingen siffer er avrundet bort (`y = 3x/2` gir
/// `y = 1.5x`); `None` ellers.
pub(crate) fn decimal_equation(exact: &Expr) -> Option<Expr> {
    let Expr::Equation { lhs, rhs } = exact else { return None };
    let side = |e: &Expr| decimal_form(e.clone());
    Some(Expr::equation(side(lhs)?, side(rhs)?))
}

/// Som [`only_whole_numbers`], men røtter av slike tall (`sqrt(2)`) er også eksakte: en kule med
/// radius `sqrt(2)` er skrevet inn hele veien (E61 (2)).
fn only_exact_numbers(e: &Expr) -> bool {
    fn plain(e: &Expr) -> bool {
        match e {
            Expr::Number(n) => matches!(n, setika_expr::Number::Integer(_)),
            Expr::Tuple(items) => items.iter().all(plain),
            Expr::Unary { expr, .. } => plain(expr),
            Expr::Binary { lhs, rhs, .. } => plain(lhs) && plain(rhs),
            Expr::Call { name, args } if name == "sqrt" => args.iter().all(plain),
            _ => false,
        }
    }
    let equation =
        |e: &Expr| matches!(e, Expr::Equation { lhs, rhs } if plain_side(lhs) && plain_side(rhs));
    match e {
        Expr::Call { name, args } if name != "sqrt" => args.iter().all(|a| plain(a) || equation(a)),
        other => plain(other) || equation(other),
    }
}

/// En side av en likning i rommet: tall, røtter og `x`, `y`, `z`.
fn plain_side(e: &Expr) -> bool {
    match e {
        Expr::Symbol(s) => matches!(s.as_str(), "x" | "y" | "z"),
        Expr::Number(n) => matches!(n, setika_expr::Number::Integer(_)),
        Expr::Unary { expr, .. } => plain_side(expr),
        Expr::Binary { lhs, rhs, .. } => plain_side(lhs) && plain_side(rhs),
        Expr::Call { name, args } if name == "sqrt" => args.iter().all(plain_side),
        _ => false,
    }
}

/// Sirkelen der et plan skjærer en kule, eksakt: sentrum og radius (E61 (2)). Sentrum er kulens
/// sentrum projisert på planet, og radien `sqrt(R² - d²)` med `d` avstanden fra sentrum til planet.
/// `None` når noe er desimaltall eller konstruert, eller svaret ikke stemmer med figuren.
pub(crate) fn space_circle_exact(
    c: &Construction,
    object: &setika_geo::GeoObject,
) -> Option<(Expr, Expr)> {
    use setika_expr::BinaryOp::{Add, Div, Mul, Pow, Sub};
    let setika_geo::GeoValue::Space(setika_geo::SpaceValue::Circle(target)) = &object.value else {
        return None;
    };
    let Built::Expression(Expr::Call { name, args }) = &object.definition else { return None };
    let intersect = commands::named(name).any(|r| {
        matches!(r.op, Op::Space(SpaceOp::Intersect) | Op::Construction { tag: "Intersection", .. })
    });
    let [a, b] = args.as_slice() else { return None };
    if !intersect {
        return None;
    }
    let (a, b) = (space_form(c, a, 8)?, space_form(c, b, 8)?);
    if !(only_exact_numbers(&a) && only_exact_numbers(&b)) {
        return None;
    }
    let ((center, radius), plane) = match (sphere_parts(&a), sphere_parts(&b)) {
        (Some(s), None) => (s, b),
        (None, Some(s)) => (s, a),
        _ => return None,
    };
    let equation = match &plane {
        Expr::Call { name, args }
            if commands::named(name).any(|r| r.op == Op::Space(SpaceOp::Plane)) =>
        {
            match args.as_slice() {
                [e @ Expr::Equation { .. }] => e.clone(),
                _ => return None,
            }
        }
        e @ Expr::Equation { .. } => e.clone(),
        _ => return None,
    };
    let Expr::Equation { lhs, rhs } = &equation else { return None };
    let Expr::Tuple(m) = &center else { return None };
    let bin = |op, x: Expr, y: Expr| Expr::binary(op, x, y);
    let f = bin(Sub, (**lhs).clone(), (**rhs).clone());
    let normal: Vec<Expr> = ["x", "y", "z"]
        .iter()
        .map(|v| setika_cas::derivative(&f, v, 1).ok())
        .collect::<Option<_>>()?;
    if normal.iter().any(|n| !n.free_symbols().is_empty()) {
        return None;
    }
    let at_center = rewrite(&f, &|node| match node {
        Expr::Symbol(s) => ["x", "y", "z"].iter().position(|v| v == s).map(|i| m[i].clone()),
        _ => None,
    });
    let length =
        normal.iter().map(|n| bin(Pow, n.clone(), Expr::int(2))).reduce(|a, b| bin(Add, a, b))?;
    let t = bin(Div, at_center.clone(), length.clone());
    let point: Vec<Expr> = m
        .iter()
        .zip(&normal)
        .map(|(m, n)| {
            setika_cas::simplify(&bin(Sub, m.clone(), bin(Mul, t.clone(), n.clone()))).ok()
        })
        .collect::<Option<_>>()?;
    let squared = bin(
        Sub,
        bin(Pow, radius, Expr::int(2)),
        bin(Div, bin(Pow, at_center, Expr::int(2)), length),
    );
    let r = setika_cas::simplify(&Expr::call("sqrt", vec![squared])).ok()?;
    let close = |e: &Expr, want: f64| {
        c.eval(e).is_ok_and(|got| (got - want).abs() <= 1e-9 * (1.0 + want.abs()))
    };
    let want = [target.center.x, target.center.y, target.center.z];
    (point.iter().zip(want).all(|(e, w)| close(e, w)) && close(&r, target.radius))
        .then_some((Expr::Tuple(point), r))
}

/// Det eksakte svaret for et punkt i planet (midtpunkt, sentrum) eller en linje gjennom to
/// punkter: tallparet, eller likningen `y = ax + b`. `None` når noe det bygger på, ikke har
/// eksakt form, eller når desimaltall gir et avrundet svar eller en linje (da står tallene i
/// figuren).
pub(crate) fn plane_exact_value(
    c: &Construction,
    object: &setika_geo::GeoObject,
    cas: &engine::SymbolicCas,
) -> Option<Expr> {
    if !matches!(object.kind, ObjectKind::Point | ObjectKind::Point3 | ObjectKind::Line) {
        return None;
    }
    if object.kind == ObjectKind::Point3
        && let Some(point) = sphere_crossing(c, object)
    {
        return cas.simplify(&point);
    }
    if let Some(exact) = beside_exact(c, object) {
        return Some(exact);
    }
    if let Some(exact) = super::figure_exact::exact_part(c, object, cas) {
        return Some(exact);
    }
    let form = plane_form(c, object)?;
    // Bare tall (hele tall, brøker skrevet som `a/b` og desimaltall) og røtter gir eksakt svar.
    if !form.free_symbols().is_empty() || !written_numbers_or_roots(&form) {
        return None;
    }
    let exact = match &form {
        Expr::Call { args, .. } => match args.as_slice() {
            [a, b] => setika_cas::plane_line(a, b).ok().flatten()?,
            _ => return None,
        },
        point => cas.simplify(point)?,
    };
    in_written_form(&form, exact)
}

/// Et skjæringspunkt mellom en linje og en kule som er skrevet inn med hele tall og brøker, som
/// uttrykk motoren regner eksakt med (E61 (2)): `P + t·v` der `t` løser `|P + t·v - M|² = r²`.
/// Av de to røttene velges den som gir punktet i figuren.
fn sphere_crossing(c: &Construction, object: &setika_geo::GeoObject) -> Option<Expr> {
    use setika_expr::BinaryOp::{Add, Div, Mul, Sub};
    let Built::Expression(Expr::Call { name, args }) = &object.definition else { return None };
    let intersect = commands::named(name).any(|r| {
        matches!(r.op, Op::Space(SpaceOp::Intersect) | Op::Construction { tag: "Intersection", .. })
    });
    let (a, b) = match args.as_slice() {
        [a, b] | [a, b, _] if intersect => (space_form(c, a, 8)?, space_form(c, b, 8)?),
        _ => return None,
    };
    if !(only_exact_numbers(&a) && only_exact_numbers(&b)) {
        return None;
    }
    let line = |e: &Expr| match e {
        Expr::Call { name, args }
            if commands::named(name).any(|r| r.op == Op::Space(SpaceOp::Line)) =>
        {
            match args.as_slice() {
                [Expr::Tuple(p), Expr::Tuple(q)] if p.len() == 3 && q.len() == 3 => Some((
                    p.clone(),
                    p.iter()
                        .zip(q)
                        .map(|(p, q)| Expr::binary(Sub, q.clone(), p.clone()))
                        .collect::<Vec<_>>(),
                )),
                _ => None,
            }
        }
        _ => None,
    };
    let ((Some(l), Some(s), _, _) | (_, _, Some(l), Some(s))) =
        (line(&a), sphere_parts(&b), line(&b), sphere_parts(&a))
    else {
        return None;
    };
    let ((p, v), (center, radius)) = (l, s);
    let Expr::Tuple(m) = center else { return None };
    let bin = |op, x: Expr, y: Expr| Expr::binary(op, x, y);
    let dot = |x: &[Expr], y: &[Expr]| {
        x.iter().zip(y).map(|(x, y)| bin(Mul, x.clone(), y.clone())).reduce(|s, t| bin(Add, s, t))
    };
    let w: Vec<Expr> = p.iter().zip(&m).map(|(p, m)| bin(Sub, p.clone(), m.clone())).collect();
    let qa = dot(&v, &v)?;
    let qb = bin(Mul, Expr::int(2), dot(&v, &w)?);
    let qc = bin(Sub, dot(&w, &w)?, bin(Mul, radius.clone(), radius));
    let disc = bin(
        Sub,
        bin(Mul, qb.clone(), qb.clone()),
        bin(Mul, Expr::int(4), bin(Mul, qa.clone(), qc)),
    );
    let root = Expr::call("sqrt", vec![disc]);
    let neg_b = Expr::unary(setika_expr::UnaryOp::Neg, qb);
    let setika_geo::GeoValue::Space(setika_geo::SpaceValue::Point(target)) = &object.value else {
        return None;
    };
    // Begge røttene kan passe med tallene når punktene ligger tett i forhold til koordinatene; da
    // må de være samme punkt.
    super::figure_exact::only_one(
        [bin(Sub, neg_b.clone(), root.clone()), bin(Add, neg_b, root)].into_iter().filter_map(
            |top| {
                let t = bin(Div, top, bin(Mul, Expr::int(2), qa.clone()));
                let point: Vec<Expr> = p
                    .iter()
                    .zip(&v)
                    .map(|(p, v)| bin(Add, p.clone(), bin(Mul, t.clone(), v.clone())))
                    .collect();
                let near = point.iter().zip([target.x, target.y, target.z]).all(|(e, want)| {
                    c.eval(e).is_ok_and(|got| (got - want).abs() <= 1e-9 * (1.0 + want.abs()))
                });
                near.then_some(Expr::Tuple(point))
            },
        ),
    )
}

fn written_space_point(arg: &Expr) -> bool {
    matches!(arg, Expr::Tuple(items) if items.len() == 3)
}

/// Et punkt i planet skrevet som tallpar.
fn written_pair(arg: &Expr) -> bool {
    matches!(arg, Expr::Tuple(items) if items.len() == 2)
}

/// En linje, et plan eller en kule i rommet skrevet rett inn som argument: en likning, eller et
/// kall av `Linje`, `Plan` eller `Kule`.
fn written_shape(arg: &Expr) -> bool {
    match arg {
        Expr::Equation { .. } => true,
        Expr::Call { name, .. } => commands::named(name).any(|row| {
            matches!(row.op, Op::Space(SpaceOp::Line | SpaceOp::Plane | SpaceOp::Sphere))
        }),
        _ => false,
    }
}

/// Argumentet som uttrykk i rommet, der navn på objekter er byttet ut med det de er skrevet som:
/// `l = Linje((1, 0, 1), (3, 1, 0))` gir den linjen, og et punkt gir tallene. `None` når noe
/// er konstruert eller et navn ikke er et romobjekt; da måles tallene i figuren i stedet.
pub(super) fn space_form(c: &Construction, arg: &Expr, depth: u8) -> Option<Expr> {
    let depth = depth.checked_sub(1)?;
    let failed = std::cell::Cell::new(false);
    let form = rewrite(arg, &|node| {
        let Expr::Symbol(name) = node else { return None };
        let id = c.find(name)?;
        let object = c.get(id)?;
        let written = match &object.definition {
            // Midtpunktet av to rompunkter er et tuppel av brøker.
            Built::Expression(e) if object.kind.is_space() => {
                plane_form(c, object).or_else(|| space_form(c, e, depth))
            }
            // Punkter, linjer og sirkler i planet står som tallpar og likninger; motoren regner dem
            // i rommet med `z = 0`.
            _ if !object.kind.is_space() => exact_form(c, id),
            _ => None,
        };
        if written.is_none() {
            failed.set(true);
        }
        written
    });
    (!failed.get()).then_some(form)
}

/// `Vektor(P, Q)` mellom to skrevne punkter som vektoren med koordinatene sine.
fn vector_between(form: Expr) -> Expr {
    use setika_expr::commands::{Op, VectorOp};
    match &form {
        Expr::Call { name, args }
            if commands::named(name).any(|r| r.op == Op::Vector(VectorOp::Position)) =>
        {
            match args.as_slice() {
                [Expr::Tuple(p), Expr::Tuple(q)] if p.len() == q.len() => Expr::vector(
                    p.iter()
                        .zip(q)
                        .map(|(p, q)| {
                            Expr::binary(setika_expr::BinaryOp::Sub, q.clone(), p.clone())
                        })
                        .collect(),
                ),
                _ => form,
            }
        }
        _ => form,
    }
}

/// `Sirkel(M, r)` eller `Sirkel(M, P)` skrevet rett inn.
fn written_circle(arg: &Expr) -> bool {
    matches!(arg, Expr::Call { name, args } if args.len() == 2 && commands::named(name).any(|r| {
        matches!(r.op, Op::Construction { tag: "CircleCenterRadius" | "CircleCenterPoint", .. })
    }))
}

/// Sentrum og radius til en sirkel som uttrykk motoren regner eksakt med. `None` når noe av det
/// sirkelen bygger på, er konstruert.
pub(super) fn circle_parts(c: &Construction, arg: &Expr, distance: &str) -> Option<(Expr, Expr)> {
    let of_equation = |equation: &Expr| {
        let eq = std::slice::from_ref(equation);
        let center = commands::of(commands::Owner::Construction)
            .find(|r| matches!(r.op, Op::Construction { tag: "Center", .. }))?;
        let radius = commands::norwegian(Op::Measure(MeasureOp::Radius));
        Some((
            setika_cas::space_measure(center.name(), eq).ok().flatten()?,
            setika_cas::space_measure(radius, eq).ok().flatten()?,
        ))
    };
    let from_args = |center: Expr, other: &Expr| {
        let radius = match plane_point(c, other) {
            Some(through) => Expr::call(distance, vec![center.clone(), through]),
            None => other.clone(),
        };
        Some((center, radius))
    };
    match arg {
        Expr::Call { args, .. } if written_circle(arg) => {
            from_args(plane_point(c, &args[0])?, &args[1])
        }
        Expr::Equation { .. } => of_equation(arg),
        Expr::Symbol(name) => {
            let object = c.get(c.find(name)?)?;
            if !matches!(object.kind, ObjectKind::Circle | ObjectKind::Conic) {
                return None;
            }
            match &object.definition {
                Built::CircleCenterRadius { center, radius } => {
                    Some((exact_form(c, *center)?, radius.clone()))
                }
                Built::CircleCenterPoint { center, through } => {
                    let center = exact_form(c, *center)?;
                    let through = exact_form(c, *through)?;
                    Some((center.clone(), Expr::call(distance, vec![center, through])))
                }
                Built::Inline(def)
                    if matches!(def.tool(), "CircleCenterRadius" | "CircleCenterPoint") =>
                {
                    let Some(Expr::List(args)) = object.definition.expr() else { return None };
                    from_args(plane_point(c, args.first()?)?, args.get(1)?)
                }
                Built::Expression(equation @ Expr::Equation { .. }) => of_equation(equation),
                _ => None,
            }
        }
        _ => None,
    }
}

/// `Kule(M, r)` skrevet rett inn.
fn written_sphere(arg: &Expr) -> bool {
    matches!(arg, Expr::Call { name, .. }
        if commands::named(name).any(|r| r.op == Op::Space(SpaceOp::Sphere)))
}

/// Sentrum og radius til en kule i rommet, skrevet som `Kule(M, r)` eller som likning i `x`, `y`
/// og `z`.
fn sphere_parts(form: &Expr) -> Option<(Expr, Expr)> {
    let sphere = written_sphere(form)
        || matches!(form, Expr::Equation { .. } if form.free_symbols().iter().any(|n| n == "z"));
    if !sphere {
        return None;
    }
    let center = commands::of(commands::Owner::Construction)
        .find(|r| matches!(r.op, Op::Construction { tag: "Center", .. }))?;
    let radius = commands::norwegian(Op::Measure(MeasureOp::Radius));
    let one = std::slice::from_ref(form);
    Some((
        setika_cas::space_measure(center.name(), one).ok().flatten()?,
        setika_cas::space_measure(radius, one).ok().flatten()?,
    ))
}

/// Avstanden fra en kuleflate til et plan eller en annen kuleflate (E61 (1)): 0 når de møtes,
/// ellers avstanden mellom sentrene eller fra sentrum til planet, minus radiene. Hvilket tilfelle
/// det er, avgjøres av tallene i figuren; svaret regnes eksakt.
fn sphere_gap(name: &str, args: &[Expr], c: &Construction) -> Option<Expr> {
    use setika_expr::BinaryOp::{Add, Pow, Sub};
    let [a, b] = args else { return None };
    let value = |e: &Expr| c.eval(e).ok().filter(|v| v.is_finite());
    let gap = value(&Expr::call(name, args.to_vec()))?;
    let (a, b) = (space_form(c, a, 8)?, space_form(c, b, 8)?);
    let (sphere, other) = match (sphere_parts(&a), sphere_parts(&b)) {
        (Some(s), _) => (s, b),
        (_, Some(s)) => (s, a),
        _ => return None,
    };
    let sub = |x: Expr, y: Expr| Expr::binary(Sub, x, y);
    let (center, radius) = sphere;
    let candidates = if let Some((center2, radius2)) = sphere_parts(&other) {
        let d = Expr::call(name, vec![center, center2]);
        // Utenfor hverandre, eller den ene inni den andre.
        vec![
            sub(sub(d.clone(), radius.clone()), radius2.clone()),
            sub(Expr::call("abs", vec![sub(radius, radius2)]), d),
        ]
    } else if matches!(other, Expr::Tuple(_)) {
        return None;
    } else {
        vec![sub(Expr::call(name, vec![center, other]), radius)]
    };
    let matching = |e: &Expr| value(e).is_some_and(|v| (v - gap).abs() <= 1e-9 * (1.0 + gap));
    if gap <= 1e-12 {
        // Flyttallene skiller ikke kontakt fra en liten avstand (`Plan(z = 1 + 1/10^13)` mot
        // enhetskulen): et tilfelle som er eksakt positivt, er avstanden; ellers møtes de (G3).
        let exact = |e: &Expr| {
            rewrite(e, &|node| match node {
                Expr::Call { name: n, args } if n == name => match args.as_slice() {
                    // Mellom to sentre: roten av kvadratsummen.
                    [Expr::Tuple(p), Expr::Tuple(q)] if p.len() == q.len() => {
                        let square = |(x, y): (&Expr, &Expr)| {
                            Expr::binary(Pow, sub(x.clone(), y.clone()), Expr::int(2))
                        };
                        let sum =
                            p.iter().zip(q).map(square).reduce(|a, b| Expr::binary(Add, a, b));
                        Some(Expr::call("sqrt", vec![sum?]))
                    }
                    _ => setika_cas::space_measure(name, args).ok().flatten(),
                },
                _ => None,
            })
        };
        let positive = |e: &Expr| {
            let above = Expr::relation(setika_expr::RelOp::Gt, exact(e), Expr::int(0));
            setika_cas::decide(&above) == Some(true)
        };
        return Some(
            candidates.into_iter().find(|e| matching(e) && positive(e)).unwrap_or(Expr::int(0)),
        );
    }
    super::figure_exact::only_one(candidates.into_iter().filter(matching))
}

/// `Avstand(P, k)` fra et punkt til en sirkel: `|PM - r|` (E64 (6)).
fn point_to_circle(name: &str, args: &[Expr], c: &Construction) -> Option<Expr> {
    let [a, b] = args else { return None };
    let point = |e: &Expr| match e {
        Expr::Symbol(s) => {
            exact_form(c, c.find(s)?).filter(|p| matches!(p, Expr::Tuple(v) if v.len() == 2))
        }
        Expr::Tuple(items) if items.len() == 2 => Some(e.clone()),
        _ => None,
    };
    let (p, (center, radius)) = match (point(a), point(b)) {
        (Some(p), _) => (p, circle_parts(c, b, name)?),
        (_, Some(p)) => (p, circle_parts(c, a, name)?),
        _ => return None,
    };
    let to_center = Expr::call(name, vec![p, center]);
    Some(Expr::call("abs", vec![Expr::binary(setika_expr::BinaryOp::Sub, to_center, radius)]))
}

/// `Avstand(A, B)`, `Areal(T)` og `Omkrets(T)` skrevet med [`exact_form`], så motoren regner dem
/// eksakt. `None` for andre målinger og objekter som ikke er skrevet inn hele veien.
pub(super) fn exact_measure(name: &str, args: &[Expr], c: &Construction) -> Option<Expr> {
    let is = |op: MeasureOp| commands::named(name).any(|row| row.op == Op::Measure(op));
    // `x(D)`: koordinaten i punktets eksakte form, ikke flyttallet i figuren (#52). En koordinat
    // med navn (en glider, en celle som `A1`) står med tallet i figuren som før.
    if let Some(i) = ["x", "y", "z"].iter().position(|n| *n == name)
        && let [Expr::Symbol(s)] = args
        && let Some(Expr::Tuple(items)) = c.find(s).and_then(|id| exact_form(c, id))
        && let Some(item) = items.get(i).filter(|e| e.free_symbols().is_empty())
    {
        return Some(item.clone());
    }
    if is(MeasureOp::Distance)
        && let Some(exact) = point_to_circle(name, args, c).or_else(|| sphere_gap(name, args, c))
    {
        return Some(exact);
    }
    if let Some(forms) =
        args.iter().map(|a| space_form(c, a, 8).map(vector_between)).collect::<Option<Vec<_>>>()
    {
        if let Ok(Some(exact)) = setika_cas::space_measure(name, &forms) {
            return Some(exact);
        }
        if let [form] = forms.as_slice()
            && let Some(exact) = polygon_measure(name, form)
        {
            return Some(exact);
        }
        // Vinkelen mellom to vektorer regner motoren selv.
        let vector = |f: &Expr| f.vector_items().is_some_and(|v| v.len() == 3);
        if is(MeasureOp::Angle) && forms.iter().all(vector) {
            return Some(Expr::call(name, forms));
        }
    }
    if let [arg] = args
        && let Some(exact) = round_measure(name, arg, c)
    {
        return Some(exact);
    }
    // `Lengde(s)` av et linjestykke mellom to skrevne punkter er avstanden mellom dem (#8 (d)).
    if is(MeasureOp::Length)
        && let [Expr::Symbol(s)] = args
        && let Some(segment) = c.find(s).and_then(|id| c.get(id))
        && matches!(segment.kind, ObjectKind::Segment | ObjectKind::Segment3)
    {
        if let Built::Segment { a, b } = &segment.definition
            && let (Some(a), Some(b)) = (exact_form(c, *a), exact_form(c, *b))
        {
            let distance = commands::norwegian(Op::Measure(MeasureOp::Distance));
            return Some(Expr::call(distance, vec![a, b]));
        }
        return super::figure_exact::exact_number(c, segment, &engine::SymbolicCas::default());
    }
    if is(MeasureOp::Angle)
        && let [a, b] = args
        // Uten en hel linje kan den spisse vinkelen være feil hjørne (T4-C-2); figuren sier nei.
        && c.eval(&Expr::call(name, args.to_vec())).is_ok()
        && let Some(exact) = super::figure_exact::plane_directions(c, a, b)
    {
        return Some(Expr::call(name, exact.to_vec()));
    }
    let forms = args
        .iter()
        .map(|a| match a {
            Expr::Symbol(s) => {
                let id = c.find(s)?;
                // Et punkt i rommet er tallene det er skrevet med.
                exact_form(c, id).or_else(|| match space_form(c, a, 8)? {
                    point @ Expr::Tuple(_) => Some(point),
                    _ => None,
                })
            }
            pair @ Expr::Tuple(items) if items.len() == 2 => Some(pair.clone()),
            // `Omkrets(Mangekant((0, 0), (1, 0), (0, 1)))`: hjørnene er skrevet inn (#106).
            Expr::Call { name, args }
                if commands::named(name).any(|r| r.op == Op::Space(SpaceOp::Polygon))
                    && args.iter().all(written_pair) =>
            {
                let corners = commands::norwegian(Op::Space(SpaceOp::Polygon));
                Some(Expr::call(corners, args.clone()))
            }
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    match forms.as_slice() {
        [Expr::Tuple(_), Expr::Tuple(_)] if is(MeasureOp::Distance) => {
            Some(Expr::call(name, forms))
        }
        // `Vinkel(Q, O, P)` mellom punkter skrevet med tall regnes eksakt fra punktene, som
        // vinkelen mellom skrevne tallpar: et helt antall grader i figurens flyttall er ikke et
        // bevis (`atan2` gir 90° også for en vinkel litt under, K1).
        [Expr::Tuple(_), Expr::Tuple(_), Expr::Tuple(_)]
            if is(MeasureOp::Angle) && forms.iter().all(|f| f.free_symbols().is_empty()) =>
        {
            Some(Expr::call(name, forms))
        }
        [polygon] => polygon_measure(name, polygon),
        _ => None,
    }
}

/// Arealet av en mangekant skrevet med hjørnene, som motoren regner selv, og omkretsen som summen
/// av sidene.
fn polygon_measure(name: &str, polygon: &Expr) -> Option<Expr> {
    let is = |op: MeasureOp| commands::named(name).any(|row| row.op == Op::Measure(op));
    let Expr::Call { name: shape, args: corners } = polygon else { return None };
    let point = |e: &Expr| matches!(e, Expr::Tuple(_));
    if !commands::named(shape).any(|r| r.op == Op::Space(SpaceOp::Polygon))
        || !corners.iter().all(point)
    {
        return None;
    }
    if is(MeasureOp::Area) {
        return Some(Expr::call(name, vec![polygon.clone()]));
    }
    if !is(MeasureOp::Perimeter) {
        return None;
    }
    let distance = commands::norwegian(Op::Measure(MeasureOp::Distance));
    let sides = corners
        .iter()
        .zip(corners.iter().cycle().skip(1))
        .map(|(p, q)| Expr::call(distance, vec![p.clone(), q.clone()]));
    sides.reduce(|sum, side| Expr::binary(setika_expr::BinaryOp::Add, sum, side))
}

/// Volumet av legemet `object` med π, som `Volum(object)` gir det (#8 (d)). `None` for andre
/// objekter og legemer uten en slik form.
pub(super) fn exact_volume(c: &Construction, object: &setika_geo::GeoObject) -> Option<Expr> {
    let volume = commands::norwegian(Op::Measure(MeasureOp::Volume));
    round_measure(volume, &Expr::symbol(object.name.clone()), c)
}

/// Areal og omkrets av en sirkel, og volum og overflate av en kule, sylinder eller kjegle, eksakt
/// med π (#8 (d)): `π·r²`, `2π·r`, `4/3·π·r³` og så videre. Svaret gjelder bare når det stemmer med
/// tallet figuren måler, så et legeme formelen ikke passer for, står med tallet og ≈.
fn round_measure(name: &str, arg: &Expr, c: &Construction) -> Option<Expr> {
    use setika_expr::BinaryOp::{Add, Div, Mul, Pow, Sub};
    let is = |op: MeasureOp| commands::named(name).any(|row| row.op == Op::Measure(op));
    let target = c.eval(&Expr::call(name, vec![arg.clone()])).ok().filter(|v| v.is_finite())?;
    let bin = |op, a: Expr, b: Expr| Expr::binary(op, a, b);
    let pi = || Expr::Constant(setika_expr::Constant::Pi);
    let power = |e: &Expr, n: i64| bin(Pow, e.clone(), Expr::int(n));
    let times = |k: Expr, e: Expr| bin(Mul, k, e);
    let candidate = if is(MeasureOp::Area) || is(MeasureOp::Perimeter) || is(MeasureOp::Radius) {
        let id = match arg {
            Expr::Symbol(s) => c.find(s),
            _ => None,
        };
        let round = id
            .and_then(|id| c.get(id))
            .is_some_and(|o| matches!(o.kind, ObjectKind::Circle | ObjectKind::Conic));
        if !(round || written_circle(arg)) {
            return None;
        }
        let distance = commands::norwegian(Op::Measure(MeasureOp::Distance));
        let Some((_, r)) = circle_parts(c, arg, distance) else {
            // Arealet av en ellipse er π·a·b.
            let area = is(MeasureOp::Area).then(|| super::figure_exact::ellipse_axes(c, id?));
            let (a, b) = area??;
            return Some(times(times(pi(), a), b)).filter(|e| {
                c.eval(e).is_ok_and(|v| (v - target).abs() <= 1e-9 * (1.0 + target.abs()))
            });
        };
        if is(MeasureOp::Radius) {
            r
        } else if is(MeasureOp::Area) {
            times(pi(), power(&r, 2))
        } else {
            times(times(Expr::int(2), pi()), r)
        }
    } else if is(MeasureOp::Volume) || is(MeasureOp::SurfaceArea) {
        let form = space_form(c, arg, 8)?;
        if !only_exact_numbers(&form) {
            return None;
        }
        let volume = is(MeasureOp::Volume);
        if let Some((_, r)) = sphere_parts(&form) {
            if volume {
                times(bin(Div, times(Expr::int(4), pi()), Expr::int(3)), power(&r, 3))
            } else {
                times(times(Expr::int(4), pi()), power(&r, 2))
            }
        } else {
            let Expr::Call { name: solid, args } = &form else { return None };
            // `Kube(M, 2)`: siden er skrevet inn.
            if volume
                && commands::named(solid).any(|r| r.op == Op::Space(SpaceOp::Cube))
                && let [Expr::Tuple(_), side] = args.as_slice()
            {
                let candidate = power(side, 3);
                return c
                    .eval(&candidate)
                    .is_ok_and(|v| (v - target).abs() <= 1e-9 * (1.0 + target.abs()))
                    .then_some(candidate);
            }
            let [Expr::Tuple(a), Expr::Tuple(b), r] = args.as_slice() else { return None };
            if a.len() != 3 || b.len() != 3 {
                return None;
            }
            let cylinder = commands::named(solid).any(|r| r.op == Op::Space(SpaceOp::Cylinder));
            let cone = commands::named(solid).any(|r| r.op == Op::Space(SpaceOp::Cone));
            let squares = a.iter().zip(b).map(|(p, q)| power(&bin(Sub, q.clone(), p.clone()), 2));
            let h = Expr::call("sqrt", vec![squares.reduce(|x, y| bin(Add, x, y))?]);
            let base = times(pi(), power(r, 2));
            match (cylinder, cone, volume) {
                (true, _, true) => times(base, h),
                (true, _, false) => bin(
                    Add,
                    times(Expr::int(2), base),
                    times(times(times(Expr::int(2), pi()), r.clone()), h),
                ),
                (_, true, true) => bin(Div, times(base, h), Expr::int(3)),
                (_, true, false) => {
                    let side = Expr::call("sqrt", vec![bin(Add, power(r, 2), power(&h, 2))]);
                    bin(Add, base, times(times(pi(), r.clone()), side))
                }
                _ => return None,
            }
        }
    } else {
        return None;
    };
    c.eval(&candidate)
        .is_ok_and(|v| (v - target).abs() <= 1e-9 * (1.0 + target.abs()))
        .then_some(candidate)
}

/// `Forklaringsgrad($1)` der rad 1 definerer regresjonen `f`: spørsmålet gjelder `f`. `$1` alene
/// ville satt inn formelen, som ikke har dataene med seg.
pub(super) fn regression_row_named(expr: Expr, name_of: impl Fn(usize) -> Option<String>) -> Expr {
    let asks = |name: &str| {
        commands::find(commands::Owner::Regression, name)
            .is_some_and(|row| row.op == Op::Regression(commands::RegressionOp::RSquared))
    };
    rewrite(&expr, &|e| {
        let Expr::Call { name, args } = e else { return None };
        let [Expr::Symbol(s)] = args.as_slice() else { return None };
        let row = super::references::placeholder(s).filter(|_| asks(name))?;
        Some(Expr::call(name, vec![Expr::Symbol(name_of(row)?)]))
    })
}

/// `Forklaringsgrad(f)` med `f` en regresjon i figuren (`f := RegLin(l)`): forklaringsgraden mot
/// dataene modellen ble laget av, regnet som `Forklaringsgrad(RegLin(l))`. Uten dette sto raden
/// uten svar, som en figurrad (E50). Navnene på regresjonene legges i `used`.
pub(super) fn regression_asked(expr: &Expr, c: &Construction, used: &RefCell<Vec<String>>) -> Expr {
    rewrite(expr, &|e| {
        let Expr::Call { name, args } = e else { return None };
        let [Expr::Symbol(s)] = args.as_slice() else { return None };
        commands::find(commands::Owner::Regression, name)
            .filter(|row| row.op == Op::Regression(commands::RegressionOp::RSquared))?;
        let id = c.find(s)?;
        c.regression_r_squared(id)?;
        let definition = c.get(id)?.definition.expr()?;
        let model = definition.assigned_value().unwrap_or(definition).clone();
        used.borrow_mut().push(s.clone());
        Some(Expr::call(name, vec![model]))
    })
}

/// `R2(punkter)` uten modell: bare en regresjon (`R2(RegLin(punkter))`) eller en funksjon
/// (`R2(punkter; f)`) gir en forklaringsgrad. Uten melding sto raden uregnet (L4-C-5). Det samme
/// gjelder et navn som står for en liste, `pk:={…}` (L4-C-4).
pub(super) fn bare_r_squared(expr: &Expr, definitions: &Definitions) -> bool {
    let Expr::Call { name, args } = expr else { return false };
    let list = |e: &Expr| match e {
        Expr::List(_) => true,
        Expr::Symbol(s) => definitions.get(s.as_str()).is_some_and(|d| {
            d.params.is_none()
                && d.sequence.is_none()
                && matches!(d.pieces.as_slice(), [p] if matches!(p.value, Expr::List(_)))
        }),
        _ => false,
    };
    matches!(args.as_slice(), [a] if list(a))
        && commands::find(commands::Owner::Regression, name)
            .is_some_and(|row| row.op == Op::Regression(commands::RegressionOp::RSquared))
}

/// Et kall av en listekommando med antall argumenter den ikke har (`Sorter(3, 1, 2)`,
/// `Histogram(1, 2, 3, 4)`). Uten melding sto kallet uregnet (A6). Et navn brukeren har
/// definert selv, er ikke kommandoen.
pub(super) fn wrong_list_arity(expr: &Expr, definitions: &Definitions) -> bool {
    use commands::{ListOp, PathOp};
    let listy = |op: Op| {
        matches!(
            op,
            Op::List(
                ListOp::Element
                    | ListOp::Sort
                    | ListOp::Reverse
                    | ListOp::Unique
                    | ListOp::Mode
                    | ListOp::Filter
                    | ListOp::Take
                    | ListOp::Join
                    | ListOp::Points
            ) | Op::Path(PathOp::Histogram | PathOp::BoxPlot)
        )
    };
    if let Expr::Call { name, args } = expr
        && !definitions.contains_key(name.as_str())
    {
        let mut rows = commands::named(name).peekable();
        if rows.peek().is_some() && rows.all(|r| listy(r.op) && !r.arity.accepts(args.len())) {
            return true;
        }
    }
    expr.children().into_iter().any(|e| wrong_list_arity(e, definitions))
}

/// Svaret på en fordeling, `read` med alle sifrene: visningen har ti, og et avrundet tall får `≈`
/// (T2-G-1). Postene fra sannsynlighetspanelet (B20) skrives med samme regel.
pub(crate) fn distribution_lines(
    mode: CasMode,
    read: &Expr,
    degrees: bool,
) -> (ValueDto, Vec<ResultLine>) {
    let output = shown(&format::short_expr(&format::small_in_powers(read)));
    // Et helt tall som `7.0` er det samme som `7`: avrundet er bare et svar der siffer er falt bort (E149).
    let rounded = output.text != shown(read).text && !result::same_value(read, &output.text);
    let mut lines = result::row(mode, read, output.clone(), degrees);
    if rounded && let Some(line) = lines.first_mut() {
        line.sign = ResultSign::Approx;
    }
    (output, lines)
}
