//! Uttrykket grafikken definerer en rads objekt med (`graphics_source`): inntastingen med referanser og
//! lokale definisjoner satt inn, og sjekken av om objektet følger teksten. Eier ikke synkroniseringen (`sync`).

use super::above::Above;
use super::conditions::with_decided_conditions;
use super::curve_points::{Seen, tangent_at_point};
use super::figure_numbers::{answer_without_demands, with_numbers};
use super::figure_refs::{map_places, own_names, with_names};
use super::locals::{Locals, advance, defines, is_number_value};
use super::parse::parse_row;
use super::reading::{name_taken, statement_of};
use super::references::{placeholder, referenced, rewrite, substitute};
use super::row::Row;
use super::surface::names_in;
use super::sync::complex_point;
use crate::cas::engine::{self, Definitions};
use crate::cas::sequences;
use setika_expr::commands::{self, Op};
use setika_expr::msg;
use setika_expr::{BinaryOp, Expr, Message};
use setika_geo::symbolic;
use setika_geo::{Construction, Dimension, GeoError, ObjectKind};
use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};

/// En definisjon fra en tidligere rad, satt inn i raden som vises.
#[derive(Default, Clone)]
struct Source {
    /// Det navnet alene står for.
    named: Option<Expr>,
    /// Det et kall står for.
    function: Option<Function>,
}

#[derive(Clone)]
struct Function {
    params: Vec<String>,
    value: Expr,
    /// Definisjonsmengden til en kurvefunksjon. Et kall utenfor den settes ikke inn, så raden ikke
    /// tegner noe der funksjonen ikke er definert.
    domain: Option<Expr>,
}

impl Function {
    /// Definisjonsmengden med argumentet satt inn.
    fn condition(&self, args: &[Expr]) -> Option<Expr> {
        let (Some(domain), [param], [argument]) = (&self.domain, self.params.as_slice(), args)
        else {
            return None;
        };
        setika_cas::substitute(domain, param, argument).ok()
    }
}

/// Koordinatene gjelder bare når `condition` holder, så et punkt med en glider som argument er
/// udefinert utenfor definisjonsmengden.
fn guarded(value: Expr, condition: &Expr) -> Expr {
    let Some(coordinates) = value.coordinates() else { return value };
    let coordinates =
        coordinates.iter().map(|c| Expr::call("If", vec![condition.clone(), c.clone()])).collect();
    match value {
        Expr::Tuple(_) => Expr::Tuple(coordinates),
        _ => Expr::vector(coordinates),
    }
}

/// Det definisjonen `full` gir radene under. `live`: raden viser objektet, så det som bygger på
/// navnet, følger objektet og ikke teksten. Kallene til en kurve (`r(3)`) settes likevel inn, så
/// de fortsatt gir et punkt eller en vektor, mens navnet `r` peker på kurven (B27).
fn source_of(full: &Expr, live: bool) -> Option<Source> {
    let Expr::Assign { params, pieces, .. } = full else { return None };
    let value = full.assigned_value()?;
    let named = (!live).then(|| value.clone());
    let function = if let Some(curve) = full.curve_function() {
        Some(Function {
            params: vec![curve.param.to_owned()],
            value: value.clone(),
            domain: curve.domain.cloned(),
        })
    } else if let Some((param, piece)) = value.kurve_piece() {
        Some(Function { params: vec![param], value: piece.value, domain: piece.condition })
    } else if let Some(params) = params.as_ref().filter(|_| value.coordinates().is_some()) {
        // En flate `P(s, t) := (s, t, s + t)` vises, men `P(1, 2)` er et punkt på den (E88).
        Some(Function { params: params.clone(), value: value.clone(), domain: None })
    } else {
        // Definisjonsmengden følger med, som i raden selv: `f(x) := x^2, x <= a` med en glider (#281).
        let domain = match pieces.as_slice() {
            [piece] if params.is_some() => piece.condition.as_ref(),
            _ => None,
        };
        let value = match domain {
            Some(domain) => Expr::call("If", vec![domain.clone(), value.clone()]),
            None => value.clone(),
        };
        let function = params.as_ref().map(|params| Function {
            params: params.clone(),
            value: value.clone(),
            domain: None,
        });
        return (!live).then_some(Source { named: Some(value), function });
    };
    (named.is_some() || function.is_some()).then_some(Source { named, function })
}

/// Differansen mellom to punkter fra kurvefunksjoner, `P(3) - P(1)`, er en vektor (B27).
fn point_value<'a>(e: &Expr, find: impl Fn(&str) -> Option<&'a Source>) -> bool {
    let Expr::Call { name, .. } = e else { return false };
    find(name)
        .and_then(|s| s.function.as_ref())
        .is_some_and(|f| matches!(&f.value, Expr::Tuple(v) if matches!(v.len(), 2 | 3)))
}

/// Er `name` kommandoen for en egen regresjonsmodell (`RegModell`)? Modellen står sist.
pub(super) fn custom_model(name: &str) -> bool {
    commands::find(commands::Owner::Regression, name)
        .is_some_and(|c| matches!(c.op, Op::Regression(commands::RegressionOp::Custom)))
}

fn inline(expr: &Expr, sources: &HashMap<String, Source>, hidden: &dyn Fn(&str) -> bool) -> Expr {
    let find = |name: &str| if hidden(name) { None } else { sources.get(name) };
    rewrite(expr, &|e| match e {
        Expr::Symbol(name) => find(name).and_then(|s| s.named.clone()),
        Expr::Binary { op: BinaryOp::Sub, lhs, rhs }
            if point_value(lhs, find) && point_value(rhs, find) =>
        {
            let vector = |side: &Expr| {
                let side = inline(side, sources, hidden);
                side.coordinates().map(|v| Expr::vector(v.to_vec())).unwrap_or(side)
            };
            Some(Expr::binary(BinaryOp::Sub, vector(lhs), vector(rhs)))
        }
        // Zip binder navnene bare i uttrykket, ikke i listene.
        Expr::Call { name, args }
            if commands::find(commands::Owner::List, name).is_some_and(|cmd| {
                cmd.op == Op::List(commands::ListOp::Zip) && cmd.arity.accepts(args.len())
            }) =>
        {
            let local = |n: &str| {
                hidden(n)
                    || args
                        .iter()
                        .skip(1)
                        .step_by(2)
                        .any(|arg| matches!(arg, Expr::Symbol(s) if s == n))
            };
            let mut out = vec![inline(&args[0], sources, &local)];
            for pair in args[1..].chunks(2) {
                out.push(pair[0].clone());
                if let Some(list) = pair.get(1) {
                    out.push(inline(list, sources, hidden));
                }
            }
            Some(Expr::call(name, out))
        }
        // `n` i `Sum(n*x; n, 1, 3)` er løpevariabelen, ikke `n := 5` i raden over (#276). Grensene
        // etter den leser navnene som ellers.
        Expr::Call { name, args }
            if find(name).is_none()
                && own_names(name, args).iter().any(|(_, own)| find(own).is_some()) =>
        {
            let own = own_names(name, args);
            let put = |place: usize, arg: &Expr| {
                inline(arg, sources, &|n| {
                    hidden(n) || own.iter().any(|(at, name)| place <= *at && *name == n)
                })
            };
            Some(Expr::call(name, map_places(args, &put)))
        }
        // `RegModell(data; a x + b)`: navnene i modellen er variabelen og konstantene som
        // tilpasses, ikke definisjonene over raden (docs/regresjon.md).
        Expr::Call { name, args } if find(name).is_none() && custom_model(name) => {
            let (model, data) = args.split_last()?;
            let own = model.free_symbols();
            let mut args: Vec<Expr> = data.iter().map(|a| inline(a, sources, hidden)).collect();
            args.push(inline(model, sources, &|n| hidden(n) || own.contains(n)));
            Some(Expr::Call { name: name.clone(), args })
        }
        Expr::Call { name, args } if find(name).is_none() && is_tangent(name) => {
            let [Expr::Symbol(curve), at] = args.as_slice() else { return None };
            tangent_arrow(find(curve)?.function.as_ref()?, &inline(at, sources, hidden))
        }
        Expr::Call { name, args } => {
            let function =
                find(name)?.function.as_ref().filter(|f| f.params.len() == args.len())?;
            let args: Vec<Expr> = args.iter().map(|a| inline(a, sources, hidden)).collect();
            let condition = function.condition(&args);
            let holds = condition.as_ref().map(setika_cas::decide);
            if holds == Some(Some(false)) {
                return None;
            }
            let params = &function.params;
            let value = rewrite(&function.value, &|e| {
                let Expr::Symbol(s) = e else { return None };
                params.iter().position(|p| p == s).map(|i| args[i].clone())
            });
            Some(match condition {
                Some(condition) if holds == Some(None) => guarded(value, &condition),
                _ => value,
            })
        }
        _ => None,
    })
}

/// Er `name` `Tangentvektor`?
pub(super) fn is_tangent(name: &str) -> bool {
    commands::find(commands::Owner::Vector, name)
        .is_some_and(|cmd| cmd.op == Op::Vector(commands::VectorOp::Tangent))
}

/// `Tangentvektor(r, at)` i grafikken: pilen fra kurvepunktet `O + r(at)` til punktet pluss den
/// deriverte (B27, brukerens valg F). Vektoren selv er fri; det er bare tegningen som er festet i
/// kurvepunktet. `None` når `r` ikke er en kurve, eller `at` ligger utenfor definisjonsmengden.
fn tangent_arrow(curve: &Function, at: &Expr) -> Option<Expr> {
    let ([param], Some(coordinates)) = (curve.params.as_slice(), curve.value.coordinates()) else {
        return None;
    };
    let condition = curve.condition(std::slice::from_ref(at));
    let holds = condition.as_ref().map(setika_cas::decide);
    if holds == Some(Some(false)) {
        return None;
    }
    let put =
        |e: &Expr| rewrite(e, &|e| matches!(e, Expr::Symbol(s) if s == param).then(|| at.clone()));
    let mut from = Vec::new();
    let mut to = Vec::new();
    for coordinate in coordinates {
        let slope = setika_cas::derivative(coordinate, param, 1).ok()?;
        from.push(put(coordinate));
        to.push(Expr::binary(BinaryOp::Add, put(coordinate), put(&slope)));
    }
    let point = |coordinates| match condition.as_ref().filter(|_| holds == Some(None)) {
        Some(condition) => guarded(Expr::Tuple(coordinates), condition),
        None => Expr::Tuple(coordinates),
    };
    Some(Expr::call(
        commands::norwegian(Op::Vector(commands::VectorOp::Position)),
        vec![point(from), point(to)],
    ))
}

/// Uttrykket objektet for rad `row` (fra 1) skal defineres med: radens egen inntasting med
/// referanser og lokale definisjoner satt inn, så det følger glidere og andre objekter. Navn som
/// selv vises i grafikken, beholdes. Raden ser bare radene over seg (R-b, brukerens valg
/// 2026-12-09, Q10), akkurat som svaret ([`compute`]), og en rad som definerer et navn på nytt
/// (R-a), har ingen kilde.
pub(crate) fn graphics_source(
    rows: &[Row],
    row: usize,
    c: &Construction,
) -> Result<Expr, GeoError> {
    #[cfg(test)]
    FULL_WALKS.set(FULL_WALKS.get() + 1);
    full_source(rows, row, c)
}

/// [`graphics_source`] uten å telle, for sjekkene i debug-bygg.
fn full_source(rows: &[Row], row: usize, c: &Construction) -> Result<Expr, GeoError> {
    if row == 0 || row > rows.len() {
        return Err(GeoError::Symbolic(msg!("row.missing")));
    }
    let mut sources = collect_sources(rows, row..=row, c, Locals::start(rows, c), |_| {});
    sources.pop().unwrap_or_else(|| Err(GeoError::Symbolic(msg!("row.missing"))))
}

// Gangene alle radene over ble gått gjennom for kilden til én rad, så en test kan se at det
// huskede ble brukt.
#[cfg(test)]
thread_local!(pub(crate) static FULL_WALKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

// Gangene [`Walk::above`] startet en gjennomgang av radene over, så en test kan se at gliderne
// går gjennom radene én gang, ikke én gang per rad (ytelse.md, post 4).
#[cfg(test)]
thread_local!(pub(crate) static ABOVE_WALKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

/// Det radene over rad `row` gir, hentet fra [`Above`] mens det gjaldt: navnene og, når den er
/// bygget, gjennomgangen av dem.
#[derive(Clone, Copy)]
pub(crate) struct Known<'a> {
    pub(super) locals: &'a Locals,
    pub(super) above: &'a Above,
}

impl<'a> Known<'a> {
    pub(crate) fn of(
        above: Option<&'a Above>,
        rows: &[Row],
        row: usize,
        c: &Construction,
    ) -> Option<Known<'a>> {
        let above = above?;
        Some(Known { locals: above.locals(rows, row, c)?, above })
    }
}

/// [`graphics_source`] uten å gå gjennom radene over, når raden ikke leser noe av det de gir:
/// ingen `$n`, og ingen navn de definerer, bortsett fra objekter de viser ([`followed`]). Da
/// trengs bare navnene `above` husker. Ellers tas ett steg fra gjennomgangen `above` husker.
pub(crate) fn graphics_source_over(
    above: Option<&Above>,
    rows: &[Row],
    row: usize,
    c: &Construction,
) -> Result<Expr, GeoError> {
    graphics_source_with(Known::of(above, rows, row, c), rows, row, c)
}

/// [`graphics_source_over`] med det radene over gir, hentet fra [`Above`] før noe ble endret: en
/// rads egne glidere og objekt endrer ikke det radene over den gir, så det gjelder også etter at
/// raden har fått glidere (E10).
pub(crate) fn graphics_source_with(
    known: Option<Known<'_>>,
    rows: &[Row],
    row: usize,
    c: &Construction,
) -> Result<Expr, GeoError> {
    let Some(known) = known else { return graphics_source(rows, row, c) };
    let locals = known.locals;
    let alone = rows.get(row - 1).is_some_and(|saved| {
        parse_row(saved, row, c, locals).map_or(true, |(expr, refs)| {
            refs.is_empty()
                && names_in(&expr).iter().all(|n| match locals.contains_key(n) {
                    true => followed(rows, c, locals, n),
                    false => !unnamed_curve(rows, row, c, n),
                })
        })
    });
    let found = if alone {
        let (mut sources, _) = collect(rows, row..=row, c, locals.clone(), row - 1, |_| {});
        sources.pop().unwrap_or_else(|| Err(GeoError::Symbolic(msg!("row.missing"))))
    } else {
        match known.above.walk(rows, row, c) {
            Some(state) => {
                let mut walk = Walk::resumed(locals.clone(), state);
                walk.step(rows, c, true, &mut |_| {});
                walk.answers.pop().unwrap_or_else(|| Err(GeoError::Symbolic(msg!("row.missing"))))
            }
            None => return graphics_source(rows, row, c),
        }
    };
    debug_assert_eq!(found, full_source(rows, row, c), "kilden til rad {row} uten radene over");
    found
}

/// Står navnet for objektet raden som definerer det, viser? Da gir gjennomgangen det ingen kilde
/// ([`source_of`] med `live`), og radene under binder seg til objektet, så en rad som leser
/// det, trenger ikke radene over (E10). En kurve og en flate med koordinater (`P(s, t) := (s, t,
/// s + t)`) gir en kilde også da, som [`source_of`].
fn followed(rows: &[Row], c: &Construction, locals: &Locals, name: &str) -> bool {
    let at = locals.defined_at(name).and_then(|at| rows.get(at.checked_sub(1)?));
    let gives_calls = |o: &setika_geo::GeoObject| match o.kind {
        ObjectKind::Curve | ObjectKind::Curve3 => true,
        ObjectKind::Surface => o.definition.expr().is_some_and(|e| {
            matches!(e, Expr::Assign { params: Some(_), .. })
                && e.assigned_value().is_some_and(|v| v.coordinates().is_some())
        }),
        _ => false,
    };
    at.is_some_and(|r| r.shows(c, name))
        && c.find(name).and_then(|id| c.get(id)).is_some_and(|o| !gives_calls(o))
}

/// Er `name` kurven en navnløs `Kurve(…)` over rad `row` viser (`kurve1`)? Den gir radene under en
/// kilde under objektets navn (E88), så en rad som leser den, trenger radene over.
fn unnamed_curve(rows: &[Row], row: usize, c: &Construction, name: &str) -> bool {
    let curve = c
        .find(name)
        .and_then(|id| c.get(id))
        .is_some_and(|o| matches!(o.kind, ObjectKind::Curve | ObjectKind::Curve3));
    curve && rows.iter().take(row.saturating_sub(1)).any(|r| r.shows(c, name))
}

/// [`graphics_source`] for rad 1 til `last` (fra 1), i én gjennomgang: det en rad gir radene
/// under, er det samme hvilken rad som spørres. `locals` er [`Locals::start`] for radene.
pub(crate) fn graphics_sources(
    rows: &[Row],
    last: usize,
    c: &Construction,
    locals: Locals,
) -> Vec<Result<Expr, GeoError>> {
    collect_sources(rows, 1..=last, c, locals, |_| {})
}

// Synkronisering må trekke tilbake objektet ved navnekonflikt, men beholde
// det ved andre feil. Meld fra i samme gjennomgang som bygger kildene.
pub(super) fn collect_sources(
    rows: &[Row],
    wanted: std::ops::RangeInclusive<usize>,
    c: &Construction,
    locals: Locals,
    rejected: impl FnMut(usize),
) -> Vec<Result<Expr, GeoError>> {
    collect(rows, wanted, c, locals, 0, rejected).0
}

/// En kurvefunksjon (B27): parameteren, koordinatene og definisjonsmengden.
pub(super) struct Curve {
    pub param: String,
    pub value: Expr,
    pub domain: Option<Expr>,
}

/// Kurven en rad over `row` (fra 1) gir radene under under navnet `name`, om den gir en.
pub(super) fn curve_above(rows: &[Row], row: usize, c: &Construction, name: &str) -> Option<Curve> {
    Walk::above(rows, row, c).curve(name)
}

/// [`collect_sources`], med det radene gir radene under.
fn collect(
    rows: &[Row],
    wanted: std::ops::RangeInclusive<usize>,
    c: &Construction,
    locals: Locals,
    // Radene før denne (fra 0) hoppes over; `locals` er det de gir.
    first: usize,
    mut rejected: impl FnMut(usize),
) -> (Vec<Result<Expr, GeoError>>, HashMap<String, Source>) {
    let mut walk = Walk::new(locals, first);
    while walk.built.len() < rows.len().min(*wanted.end()) {
        let emit = wanted.contains(&(walk.built.len() + 1));
        walk.step(rows, c, emit, &mut rejected);
    }
    (walk.answers, walk.sources)
}

/// Gjennomgangen av radene ovenfra og ned. Den gjelder så lenge radene og konstruksjonen er
/// uendret, så den som trenger kildene til flere rader etter hverandre
/// ([`sync`](super::sync)), går gjennom radene over én gang.
pub(super) struct Walk {
    locals: Locals,
    sources: HashMap<String, Source>,
    /// Svaret hver gjennomgåtte rad ga, i rekkefølge.
    built: Vec<Option<Expr>>,
    /// Grafikksvarene til radene det ble bedt om.
    answers: Vec<Result<Expr, GeoError>>,
}

/// Det gjennomgangen har med seg etter radene over: kildene og svaret hver rad ga
/// ([`Above::walk`]).
#[derive(Clone)]
pub(crate) struct WalkState {
    sources: HashMap<String, Source>,
    built: Vec<Option<Expr>>,
}

impl WalkState {
    /// Gjennomgangen av rad 1 til `last` (fra 1), med navnene radene ser.
    pub(super) fn through(rows: &[Row], last: usize, c: &Construction) -> WalkState {
        #[cfg(test)]
        FULL_WALKS.set(FULL_WALKS.get() + 1);
        let mut walk = Walk::new(Locals::start(rows, c), 0);
        while walk.built.len() < last.min(rows.len()) {
            walk.step(rows, c, false, &mut |_| {});
        }
        walk.state()
    }

    /// Ett steg til: rad `built.len() + 1`, som ser `locals`.
    pub(super) fn next(&self, locals: Locals, rows: &[Row], c: &Construction) -> WalkState {
        let mut walk = Walk::resumed(locals, self);
        walk.step(rows, c, false, &mut |_| {});
        walk.state()
    }
}

impl Walk {
    pub(super) fn new(locals: Locals, first: usize) -> Walk {
        Walk { locals, sources: HashMap::new(), built: vec![None; first], answers: Vec::new() }
    }

    /// Gjennomgangen av radene over rad `row` (fra 1), uten svar: bare kildene og navnene.
    pub(super) fn above(rows: &[Row], row: usize, c: &Construction) -> Walk {
        #[cfg(test)]
        ABOVE_WALKS.set(ABOVE_WALKS.get() + 1);
        let mut walk = Walk::new(Locals::start(rows, c), 0);
        walk.reach(rows, row, c);
        walk
    }

    /// Gå videre til radene over rad `row` (fra 1) er gjennomgått. Radene tas i stigende rekkefølge,
    /// så den som trenger flere rader etter hverandre, går gjennom radene én gang.
    pub(super) fn reach(&mut self, rows: &[Row], row: usize, c: &Construction) {
        while self.built.len() < row.saturating_sub(1).min(rows.len()) {
            self.step(rows, c, false, &mut |_| {});
        }
    }

    /// Raden `saved` (rad `row`, fra 1) tolket slik CAS-raden tolkes etter radene over. En
    /// funksjon en rad over definerer, er en funksjon også når raden er skjult og ikke er noe
    /// objekt (D357).
    pub(super) fn parse(&self, saved: &Row, row: usize, c: &Construction) -> Result<Expr, Message> {
        parse_row(saved, row, c, &self.locals).map(|(expr, _)| expr).map_err(|e| e.error)
    }

    /// Navnene radene gjennomgangen har tatt, gir.
    pub(super) fn locals(&self) -> &Locals {
        &self.locals
    }

    /// Kurven radene over gir under navnet `name`, om de gir en.
    pub(super) fn curve(&self, name: &str) -> Option<Curve> {
        let function = self.sources.get(name)?.function.clone()?;
        let [param] = function.params.as_slice() else { return None };
        matches!(function.value.coordinates().map(<[Expr]>::len), Some(2 | 3)).then(|| Curve {
            param: param.clone(),
            value: function.value,
            domain: function.domain,
        })
    }

    /// Gjennomgangen videre fra `state`, med navnene `locals` radene over ser.
    fn resumed(locals: Locals, state: &WalkState) -> Walk {
        Walk {
            locals,
            sources: state.sources.clone(),
            built: state.built.clone(),
            answers: Vec::new(),
        }
    }

    fn state(self) -> WalkState {
        WalkState { sources: self.sources, built: self.built }
    }

    /// Kilden til rad `row` (fra 1) etter radene over, og om raden definerer et navn på nytt. Som
    /// [`collect_sources`] for den ene raden. Radene tas i stigende rekkefølge.
    pub(super) fn source(
        &mut self,
        rows: &[Row],
        row: usize,
        c: &Construction,
    ) -> (Option<Result<Expr, GeoError>>, bool) {
        while self.built.len() + 1 < row {
            self.step(rows, c, false, &mut |_| {});
        }
        let mut redefines = false;
        self.step(rows, c, true, &mut |at| redefines |= at == row);
        (self.answers.pop(), redefines)
    }

    /// Neste rad. `emit` gir også grafikksvaret; det radene under får, er det samme uansett.
    fn step(
        &mut self,
        rows: &[Row],
        c: &Construction,
        emit: bool,
        rejected: &mut dyn FnMut(usize),
    ) {
        let index = self.built.len();
        let saved = &rows[index];
        // Objektene raden selv og radene under eier, er ikke definert over raden (M1): det som er
        // under nå, og det raden eier som er under før den er gjennomgått.
        let own_below: Vec<String> = self
            .locals
            .owned_by(index + 1)
            .iter()
            .filter(|n| emit && self.locals.is_below(n))
            .cloned()
            .collect();
        let parsed = parse_row(saved, index + 1, c, &self.locals);
        let (expr, _) = match parsed {
            Ok(found) => found,
            Err(e) => {
                if emit {
                    self.answers.push(Err(GeoError::Symbolic(e.error)));
                }
                advance(&mut self.locals, saved, index + 1, None, c);
                self.built.push(None);
                return;
            }
        };
        // En nektet rad (`a = 3` med a definert over, Q13) tegnes ikke og gir ikke radene under
        // noe: som i svaret ([`compute`]) har den ingen kilde.
        let statement = statement_of(saved, &expr, &self.locals);
        // #48: en rad teksten gjør til en feil (`m(x) := x = 3`), eller som utregningen avviste
        // (`Row::refused`), gir heller ikke radene under noe.
        let failed = match saved.refused {
            true => Some(msg!("row.noAnswer")),
            false => super::parse::not_a_function(&expr, &saved.input, c),
        };
        if let Some(message) = failed.or_else(|| name_taken(saved, &expr, &statement)) {
            rejected(index + 1);
            if emit {
                self.answers.push(Err(GeoError::Symbolic(message)));
            }
            advance(&mut self.locals, saved, index + 1, Some(&expr), c);
            self.built.push(None);
            return;
        }
        if let Some((name, at)) = advance(&mut self.locals, saved, index + 1, Some(&expr), c) {
            rejected(index + 1);
            if emit {
                self.answers.push(Err(GeoError::Symbolic(super::groups::already_defined(
                    c, rows, &name, at,
                ))));
            }
            self.built.push(None);
            return;
        }
        let definition = defines(&saved.input, saved.mode, &expr).map(|(n, _)| n.to_owned());
        // `Tangentvektor(r, A)` i et punkt på kurven bruker punktets parameter (B27).
        let seen = Seen { locals: &self.locals, curve: &|name| self.curve(name) };
        let at_point = tangent_at_point(&expr, rows, index + 1, c, true, &seen);
        let asked = at_point.as_ref().map_or(&expr, |(written, _)| written);
        let asked = sizes_by_name(asked, rows, c);
        let answers: HashMap<usize, Expr> = referenced(&asked)
            .into_iter()
            .filter_map(|(_, n)| {
                let i = n.checked_sub(1)?;
                Some((i, answer_without_demands(c, self.built.get(i)?.as_ref()?)?))
            })
            .collect();
        let above = |i: usize| answers.get(&i).or_else(|| self.built.get(i)?.as_ref());
        let full = substitute(&asked, above).map(|full| match full {
            Expr::Assign { name, params, pieces } => {
                // Parametrene skygger for definisjoner med samme navn.
                let hidden = |n: &str| params.iter().flatten().any(|p| p == n);
                let mut pieces: Vec<setika_expr::Piece> = pieces
                    .into_iter()
                    .map(|p| {
                        setika_expr::Piece::new(
                            inline(&p.value, &self.sources, &hidden),
                            p.condition.map(|c| inline(&c, &self.sources, &hidden)),
                        )
                    })
                    .collect();
                // En kurve skrevet som regnestykke (`(1, 2) + t*[3, 1]`) får koordinatene sine,
                // så den tegnes og brukes som andre kurvefunksjoner (B27).
                if let (Some([param]), [only]) = (params.as_deref(), pieces.as_slice())
                    && engine::command_of(saved.mode).is_none()
                    && let Some(value) = c.curve_coordinates(&only.value, param)
                {
                    pieces = vec![setika_expr::Piece::new(value, only.condition.clone())];
                }
                if let [only] = pieces.as_slice()
                    && engine::command_of(saved.mode).is_none()
                    && only.value.kurve_piece().is_some()
                {
                    return Expr::assign(name, None, only.value.clone());
                }
                match (engine::command_of(saved.mode), pieces.as_slice()) {
                    (Some(_), [only]) => engine::with_command(saved.mode, &only.value),
                    _ => Expr::Assign { name, params, pieces },
                }
            }
            other => engine::with_command(saved.mode, &inline(&other, &self.sources, &|_| false)),
        });
        if emit {
            let mut answer = full.clone().ok_or_else(|| GeoError::Symbolic(msg!("row.noAnswer")));
            // Grafen binder ikke navn til objekter under raden; svaret har dem som frie symboler.
            if let Ok(shown) = &answer {
                let own = defines(&saved.input, saved.mode, &expr).map(|(n, _)| n.to_owned());
                let params: BTreeSet<String> = match shown {
                    Expr::Assign { params: Some(p), .. } => p.iter().cloned().collect(),
                    _ => BTreeSet::new(),
                };
                let blocked = |n: &String| {
                    (self.locals.is_below(n) || own_below.contains(n))
                        && !saved.sliders.iter().any(|s| s.name == *n)
                };
                let mut below: Vec<String> = shown
                    .free_symbols()
                    .into_iter()
                    .filter(|n| blocked(n) && !params.contains(n) && Some(n) != own.as_ref())
                    .collect();
                // `f(1)` med `f` under er en feil alt når raden leses; `f'(1)` er et kall.
                below.extend(
                    names_in(shown).into_iter().filter(|n| self.locals.is_derivative_of_below(n)),
                );
                if !below.is_empty() {
                    answer = Err(GeoError::UndefinedNames(below));
                }
            }
            if c.dimension() != Dimension::Space
                && let Ok(e) = &answer
                && let Some(point) = complex_point(e)
            {
                answer = Ok(point);
            }
            answer = answer.map(|e| with_numbers(with_decided_conditions(e, c), c));
            // Bare grafen følger raden sine glidere; svaret og radene under har `a` fritt (G1).
            if let Ok(shown) = &answer {
                answer =
                    Ok(with_foreign_keys(&with_own_sliders(shown, saved, c), &rows[..index], c));
            }
            self.answers.push(answer);
        }
        if let Some(name) = definition {
            // Gjetningen fra teksten rettes med verdien, som i [`pass`].
            if self.locals.context().is_holding(&name)
                && let Some(value) = full.as_ref().and_then(Expr::assigned_value)
                && symbolic::evaluate(value, &symbolic::lookup(c))
                    .is_ok_and(|v| is_number_value(&v))
            {
                self.locals.context.define_variable(name.clone());
            }
            // Viser raden objektet, følger det som bygger på navnet, objektet og ikke teksten.
            let live = saved.shows(c, &name);
            // En følge regnes av motoren, ikke av innsetting av formelen.
            let sequence = sequences::classify(&saved.input, saved.mode, &expr).is_some();
            if !sequence && let Some(source) = full.as_ref().and_then(|full| source_of(full, live))
            {
                self.sources.insert(name, source);
            }
        } else if let Some(name) = saved.shown_name(c)
            && let Some((param, piece)) = full.as_ref().and_then(Expr::kurve_piece)
        {
            // En navnløs `Kurve(…)` heter det objektet heter (`kurve1`), og `kurve1(a)` er et punkt
            // på den, som for en kurve med navn (E88).
            let function =
                Function { params: vec![param], value: piece.value, domain: piece.condition };
            self.sources.insert(name.to_owned(), Source { named: None, function: Some(function) });
        }
        self.built.push(full);
    }
}

/// `asked` med navnet på figuren for `$n` når den er et tall (D376), så grafen til `f(x) := $4*x` og
/// `Sirkel(A, $4)` følger tallet som når navnet står der (#275), også når raden bruker det samme
/// navnet selv ([`with_names`]).
fn sizes_by_name<'e>(asked: &'e Expr, rows: &[Row], c: &Construction) -> Cow<'e, Expr> {
    let size = |name: &str| {
        let row = rows.get(placeholder(name)?.checked_sub(1)?)?;
        let object = c.get(row.shown_id()?)?;
        object.kind.has_size().then(|| object.name.clone())
    };
    let refers = asked.free_symbols().iter().any(|n| placeholder(n).is_some());
    match refers {
        true => {
            // Et navn bare en rad kjenner (`n := 7`), er også i bruk (#279).
            let defined = super::object_rows::defined_names(rows);
            let taken = |name: &str| c.find(name).is_some() || defined.contains(name);
            Cow::Owned(with_names(asked, &size, &taken))
        }
        false => Cow::Borrowed(asked),
    }
}

/// `expr` med navnene raden eier glidere for (`a`), byttet ut med gliderne (G1, brukerens valg
/// 2026-12-14). Det er den eneste veien fra radens `a` til objektet: grafen følger gliderne,
/// mens svaret og alle andre rader har `a` som et fritt navn. Parametrene til en funksjon
/// skygger for gliderne.
pub(super) fn with_own_sliders(expr: &Expr, saved: &Row, c: &Construction) -> Expr {
    let hidden: HashMap<&str, &str> = saved
        .sliders
        .iter()
        .filter_map(|s| Some((s.name.as_str(), c.get(s.id)?.name.as_str())))
        .collect();
    if hidden.is_empty() {
        return expr.clone();
    }
    let params: BTreeSet<&String> = match expr {
        Expr::Assign { params: Some(p), .. } => p.iter().collect(),
        _ => BTreeSet::new(),
    };
    rewrite(expr, &|e| match e {
        Expr::Symbol(name) if !params.contains(name) => {
            hidden.get(name.as_str()).map(|h| Expr::symbol((*h).to_owned()))
        }
        _ => None,
    })
}

/// `Bytt(f(x); a = 3)` på en funksjon en rad over har glidere for: grafen bygger på objektet `f`,
/// som er definert med det skjulte navnet, så nøkkelen `a` må bli det skjulte navnet for at byttet
/// skal treffe (ellers følger `g` glideren til `f`). Det gjelder alle glidere med navnet `a` som
/// grafen avhenger av, også indirekte via andre funksjoner (`h(x) := Bytt(g(x); a = 3)` med
/// `g(x) := f(x) + 1`), og hver får sin egen likning. Svaret beholder `a`, for det regner med
/// radens tekst.
fn with_foreign_keys(expr: &Expr, above: &[Row], c: &Construction) -> Expr {
    if above.iter().all(|r| r.sliders.is_empty()) {
        return expr.clone();
    }
    rewrite(expr, &|e| match e {
        Expr::Call { name, args } if is_substitute(name) && args.len() > 1 => {
            let used = std::cell::RefCell::new(BTreeSet::new());
            rewrite(&args[0], &|inner| {
                if let Expr::Symbol(n) | Expr::Call { name: n, .. } = inner
                    && let Some(id) = c.find(n)
                {
                    used.borrow_mut().insert(id);
                }
                None
            });
            let used = used.into_inner();
            // Gliderne grafen hviler på: noe den bruker, bygger på glideren.
            let hidden = |key: &str| -> Vec<String> {
                above
                    .iter()
                    .flat_map(|r| &r.sliders)
                    .filter(|s| s.name == key)
                    .filter(|s| c.deletion_set(&[s.id]).iter().any(|id| used.contains(id)))
                    .filter_map(|s| Some(c.get(s.id)?.name.clone()))
                    .collect()
            };
            let mut rest = args.clone();
            let keys = rest.split_off(1);
            for arg in keys {
                let found = match &arg {
                    Expr::Equation { lhs, .. } => match &**lhs {
                        Expr::Symbol(key) => hidden(key),
                        _ => Vec::new(),
                    },
                    _ => Vec::new(),
                };
                match (&arg, found.is_empty()) {
                    (Expr::Equation { rhs, .. }, false) => {
                        for new in found {
                            rest.push(Expr::Equation {
                                lhs: Box::new(Expr::symbol(new)),
                                rhs: rhs.clone(),
                            });
                        }
                    }
                    _ => rest.push(arg),
                }
            }
            Some(Expr::Call { name: name.clone(), args: rest })
        }
        _ => None,
    })
}

pub(super) fn is_substitute(name: &str) -> bool {
    commands::find(commands::Owner::Cas, name)
        .is_some_and(|cmd| cmd.op == Op::Cas(commands::CasOp::Substitute))
}

/// Er objektet rad `row` (fra 1) viser, det raden sier nå? Skrives en vist rad om til noe
/// grafikken avviser (`g(x) := a x^2` uten glider a), står det gamle objektet igjen ([`sync`]).
/// `source` er [`graphics_source`] for raden.
pub(crate) fn follows_text(
    c: &Construction,
    rows: &[Row],
    row: usize,
    source: &Result<Expr, GeoError>,
) -> bool {
    let Some(object) = rows.get(row.wrapping_sub(1)).and_then(|r| r.object(c)) else {
        return false;
    };
    let (Ok(own), Ok(now)) = (source, c.definition_expr(object.id)) else {
        return false;
    };
    // Navnet og `navn =` regnes ikke med; en delt forskrift står som en definisjon uten navn.
    // `f'(x)` lagres som `Deriver(f)` i objektet `f'` (D335).
    let derivative = symbolic::derivative_form(own.assigned_value().unwrap_or(own))
        .filter(|(name, _)| *name == object.name)
        .map(|(_, call)| call);
    let own = derivative.as_ref().unwrap_or(own);
    // `Skjæring(f, x)` er lagret som `Skjæring(f, y = x)`, og `Tangent(2, f')` som den er skrevet:
    // begge leses likt.
    let graphs = |e: &Expr| super::figure_notes::graphs_written(e, c, &Definitions::default());
    let (own, now) = (&graphs(own), graphs(&now));
    let bare = |e: &Expr| match e {
        Expr::Assign { .. } => e.assigned_value().unwrap_or(e).clone(),
        Expr::Equation { lhs, rhs } if matches!(&**lhs, Expr::Symbol(n) if *n == object.name) => {
            (**rhs).clone()
        }
        other => other.clone(),
    };
    let unnamed = |e: &Expr| match e {
        Expr::Assign { params, pieces, .. } => {
            Expr::Assign { name: String::new(), params: params.clone(), pieces: pieces.clone() }
        }
        other => other.clone(),
    };
    // `rådata` legges inn av grafikken når raden valgte rådata uten ord (P1).
    let plain = setika_geo::without_reading_words(&now);
    [&now, &plain]
        .into_iter()
        .any(|now| same_expr(&bare(own), &bare(now)) || same_expr(&unnamed(own), &unnamed(now)))
}

/// Er `a` og `b` det samme uttrykket slik grafikken lagrer det? Tall som er skrevet ulikt
/// (`1.0`, `1/1`, `2 - 1`) er like når verdien er det, en kommando er lagret under navnet til
/// operasjonen den er (`Skjæring(f, l)` som `GrafSkjæring(f, l, 1, -10, 10)`), og løsningsnummer og
/// søkevindu kommer som tall til slutt. Et annet kommandonavn er en annen rad.
fn same_expr(a: &Expr, b: &Expr) -> bool {
    let closed = |e: &Expr| e.free_symbols().is_empty();
    let value = |e: &Expr| setika_expr::eval_f64(e, &setika_expr::EmptyEnv).ok();
    if closed(a)
        && closed(b)
        && let (Some(x), Some(y)) = (value(a), value(b))
    {
        // `∞ - ∞` er ikke et tall, og avstanden til `∞` er innenfor enhver slingring.
        if x.is_infinite() || y.is_infinite() {
            return x.is_infinite()
                && y.is_infinite()
                && x.is_sign_positive() == y.is_sign_positive();
        }
        return (x - y).abs() <= 1e-12 * (1.0 + x.abs().max(y.abs()));
    }
    if let (Expr::Call { name: n1, args: a1 }, Expr::Call { name: n2, args: a2 }) = (a, b) {
        let extra =
            a2.len() > a1.len() && a2[a1.len()..].iter().all(|e| matches!(e, Expr::Number(_)));
        let same = |a1: &[Expr]| a1.iter().zip(a2).all(|(x, y)| same_expr(x, y));
        // Grafikken setter funksjonen først: `Skjæring(k, f)` er lagret som `GrafSkjæring(f, k)`.
        let swapped = || match a1.as_slice() {
            [x, y, rest @ ..] if super::figure_notes::intersection_call(a) => {
                same(&[&[y.clone(), x.clone()], rest].concat())
            }
            _ => false,
        };
        return same_command(n1, n2) && (a1.len() == a2.len() || extra) && (same(a1) || swapped());
    }
    let shell = |e: &Expr| e.map_children(|_| Expr::int(0));
    let (ca, cb) = (a.children(), b.children());
    shell(a) == shell(b) && ca.len() == cb.len() && ca.iter().zip(cb).all(|(x, y)| same_expr(x, y))
}

/// Er `a` og `b` samme kommando, skrevet på norsk eller engelsk, eller en kommando og operasjonen
/// grafikken lagrer den som (`Skjæring` og `GrafSkjæring`)?
pub(crate) fn same_command(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let tag = |op: &Op| match op {
        // Samme operasjon i grafen og i planet.
        Op::Construction { tag: "GraphIntersection", .. } => Some("Intersection"),
        Op::Construction { tag, .. } => Some(*tag),
        _ => None,
    };
    commands::named(a).any(|x| {
        commands::named(b).any(|y| x.op == y.op || tag(&x.op).is_some() && tag(&x.op) == tag(&y.op))
    })
}
