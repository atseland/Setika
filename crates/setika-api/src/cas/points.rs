//! Eksakte punkter for punktene en kommando lager: `Skjæring(a, b)`, `Nullpunkt(f)`,
//! `Ekstremalpunkt(f)` og `SkjæringYAkse(f)`.
//!
//! Grafikken finner punktene numerisk (`f64`) og endres ikke her. CAS-raden viser dem eksakt når
//! motoren kan det: likningene til kurvene settes opp fra definisjonene, motoren løser systemet
//! (`setika_cas::solve`), og de eksakte løsningene (uttrykk, ikke tekst) kobles til objektene ved
//! at koordinatene stemmer numerisk. Hver løsning vurderes for seg: en som ikke er eksakt, mangler
//! bare i svaret og punktet får ≈. Faller motoren ut, finnes ingen eksakt verdi. Står det
//! desimaltall i likningene, regner motoren dem som eksakte tall, og punktet skrives med desimaler,
//! som i andre CAS-rader: det er eksakt bare når desimalene ikke er avrundet.
//!
//! Kurver som får en likning: funksjoner (navngitte eller skrevet inn; en delt forskrift løses bit
//! for bit), likninger i `x` og `y`
//! (`y = 2x + 1`, `x^2 + y^2 = 4`), sirkler, linjer, og ellipser og hyperbler fra brennpunktene
//! (`Hyperbel(F, G, a)`, `Ellipse(F, G, P)`). Sirklene, linjene og punktene leses med de samme
//! funksjonene som radene som viser dem ([`rows::circle`], [`rows::exact_line`],
//! [`rows::plane_point`]), ikke fra flyttallene på objektet: har raden en eksakt likning, har
//! skjæringen den også. Alt annet gir ≈. I gradmodus leses alt som
//! er skrevet (likninger, koordinater, radius) i grader, slik funksjonsoppslaget gjør.
//!
//! Koblingen mellom løsning og punkt er forsiktig ([`link`]): to løsninger som ikke kan skilles som
//! `f64`, eller ligger for tett på hverandre eller på en numerisk løsning, gir ≈.
//!
//! Oppslaget for visningen har et kort tidsbudsjett ([`LOOKUP_LIMIT`]). Går det ut, står ≈ nå, og
//! oppslaget prøves på nytt først etter [`RETRY_AFTER`]: utløpet sier noe om maskinlasten, ikke om
//! likningene, så det huskes ikke som et endelig «ingen eksakt verdi».

use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Duration;
use web_time::Instant;

use setika_cas::{CasError, Solution};
use setika_expr::commands::{self, CasOp, Op};
use setika_expr::{BinaryOp, Expr, RelOp};
use setika_geo::symbolic::{self, Lookup};
use setika_geo::{Construction, GeoObject, ObjectId, ObjectKind, angles};

use crate::cas::{engine, rows};

/// Hvor lenge motoren får på ett oppslag for visningen. Svaret er pynt på det grafikken allerede
/// har funnet, så et tungt system gir heller ≈ enn en rad som henger.
const LOOKUP_LIMIT: Duration = Duration::from_millis(200);

/// Hvor lenge et utløp gjelder før oppslaget prøves på nytt. En lesing som prøver, venter høyst
/// [`LOOKUP_LIMIT`]; en rad som leses ofte, betaler det altså høyst én gang per periode. Tiden
/// (og ikke dokumentets revisjon) er valgt fordi likningene er nøkkelen: en ny revisjon som ikke
/// endrer dem, gir samme utløp, og en som endrer dem, gir en ny nøkkel uten utløp.
const RETRY_AFTER: Duration = Duration::from_secs(10);

/// Et eksakt punkt fra motoren, og hvor det ligger.
pub(crate) struct Exact {
    pub value: Expr,
    /// Likningene har desimaltall, så `value` står med desimaler.
    pub decimal: bool,
    pub at: (f64, f64),
}

/// De eksakte punktene en kommando gir, og hvilket objekt hvert av dem hører til.
#[derive(Default)]
pub(crate) struct Found {
    points: Vec<Exact>,
    linked: HashMap<ObjectId, usize>,
    /// Motoren løste ikke systemet, eller løsningene kom fra et numerisk søk: lista over punkter
    /// (grafikkens) er ikke vist komplett, og raden får `cas.searchedPoints` (U1, E20a). `false`
    /// når motoren ikke ble spurt (tiden gikk ut): da vet vi det ikke.
    pub searched: bool,
    /// Grafene møtes i en periodisk familie (`sin(x) = 0`): punktene er uendelig mange, og
    /// grafikken viser dem i utsnittet. Raden får `cas.periodicPoints` (E158).
    pub periodic: bool,
    /// Færre punkter enn løsninger, ved et sted figuren ikke kan skille dem eller fordi grafikken
    /// lager høyst [`setika_geo::MAX_SUGGESTED`] punkter: da er lista over punkter ikke komplett når
    /// raden ber om alle ([`asks_for_all`], #207).
    pub crowded: bool,
}

impl Found {
    /// `count` punkter står i raden. Er lista kuttet ved grensen grafikken lager punkter opp til,
    /// står ikke alle i utsnittet der: søkemerknaden i stedet for «uendelig mange» (K1).
    pub(crate) fn listed(self, count: usize) -> Found {
        match self.periodic && count >= setika_geo::MAX_SUGGESTED {
            true => Found { searched: true, periodic: false, ..self },
            false => self,
        }
    }

    /// Det eksakte punktet som hører til `o`, når koblingen er entydig.
    pub(crate) fn at(&self, o: &GeoObject) -> Option<&Exact> {
        self.points.get(*self.linked.get(&o.id)?)
    }

    /// Gi punktet `id` den eksakte verdien `value` fra svaret i raden (`point_answer.rs`).
    pub(crate) fn add(&mut self, id: ObjectId, value: Expr, at: (f64, f64)) {
        self.linked.insert(id, self.points.len());
        self.points.push(Exact { value, decimal: false, at });
    }
}

/// De eksakte punktene kommandoen bak `main` gir, koblet til `objects`. Tomt når `main` ikke er
/// laget av en av kommandoene over, eller motoren ikke gir eksakte svar.
pub(crate) fn solutions(c: &Construction, main: &GeoObject, objects: &[&GeoObject]) -> Found {
    let Ok(definition) = c.definition_expr(main.id) else { return Found::default() };
    let Some(Expr::Call { name, args }) = rows::value_of(&definition, &main.name) else {
        return Found::default();
    };
    let Some(kind) = command_kind(name) else { return Found::default() };
    let lookup = symbolic::lookup(c);
    let cx = Ctx { c, lookup: &lookup };
    let Some(queries) = queries(&cx, kind, args) else { return Found::default() };
    let decimal = queries.iter().flat_map(|q| &q.equations).any(setika_cas::has_decimal);
    let Solved { branches, searched, periodic, unread, inside } =
        solve_all(&queries, c.degrees(), LOOKUP_LIMIT);
    // Merknaden om søket gjelder grafer, også med desimaltall (E158: `g(x) := 0.1x` hadde ingen
    // merknad). `Nullpunkt` og `Ekstremalpunkt` skriver familien selv i svaret («x = k·π (k ∈ ℤ)»).
    // Motoren løste systemet uten søk og uten en periodisk familie: lista er komplett (#7).
    let complete = !searched && !periodic;
    let marks = !decimal || queries.iter().any(|q| graphs_meet(q).is_some());
    let (searched, periodic) = (searched && marks, periodic && marks);
    let periodic = periodic && matches!(kind, Kind::Intersection);
    let mut points: Vec<Exact> = Vec::new();
    let mut others = Vec::new();
    for b in branches {
        let value = Expr::Tuple(vec![b.x, b.y]);
        // Et desimaltall er et eksakt tall, men punktet skrives med desimaler, som i andre
        // CAS-rader, og står eksakt bare når desimalene ikke er avrundet.
        let value = match (b.exact, decimal) {
            (false, _) => None,
            (true, false) => Some(value),
            (true, true) => rows::decimal_form(value),
        };
        match value {
            None => others.push(b.at),
            // Bare punkter på samme sted kan være like: den eksakte sammenligningen er dyr.
            Some(value)
                if !points.iter().any(|p| {
                    same_place(p.at, b.at) && setika_cas::same_value(&p.value, &value)
                }) =>
            {
                points.push(Exact { value, decimal, at: b.at });
            }
            Some(_) => {}
        }
    }
    let located = located(objects);
    let mut linked = link(&points, &others, &located, complete && !unread);
    if ill_conditioned_may_link(complete && !unread, &others) {
        link_ill_conditioned(&points, &located, &mut linked);
    }
    let solutions = || points.iter().map(|p| p.at).chain(others.iter().copied());
    let crowded = matches!(kind, Kind::Intersection | Kind::Roots)
        && (merged(solutions, &located) || (inside && points.len() > located.len()));
    Found { points, linked, searched, periodic, crowded }
}

/// Et punkt figuren har regnet ut dårlig betinget, nær asymptoten til en hyperbel (#7): flyttallet
/// kan avvike i tredje desimal (`70710.675` mot eksakt `70710.678`), langt utenfor avrundingen i
/// [`link`]. Har motoren løst systemet eksakt og komplett, uten numeriske grener, er punktet en av
/// løsningene; det kobles til den nærmeste når den ligger innenfor en milliontedel av størrelsen
/// og høyst en hundredel av avstanden til de andre løsningene. Da står den eksakte verdien, ikke
/// figurens sifre. Ellers står koblingen som i [`link`].
/// Kan [`link_ill_conditioned`] brukes? Bare når motoren har løst systemet komplett (`complete`:
/// uten søk og uten periodisk familie) og alle grenene er eksakte (`others` tom). Med en søkt,
/// periodisk eller numerisk gren kan punktet høre til en løsning lista ikke har.
fn ill_conditioned_may_link(complete: bool, others: &[(f64, f64)]) -> bool {
    complete && others.is_empty()
}

fn link_ill_conditioned(
    points: &[Exact],
    objects: &[(ObjectId, (f64, f64))],
    linked: &mut HashMap<ObjectId, usize>,
) {
    let distance = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1);
    for &(id, here) in objects {
        if linked.contains_key(&id) {
            continue;
        }
        let mut near: Vec<(usize, f64)> =
            points.iter().enumerate().map(|(i, e)| (i, distance(e.at, here))).collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        let Some(&(i, nearest)) = near.first() else { continue };
        let gap = points
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, e)| distance(e.at, points[i].at))
            .fold(f64::INFINITY, f64::min);
        let scale = 1.0 + here.0.abs().max(here.1.abs());
        if gap > 0.0
            && nearest <= 1e-6 * scale
            && nearest <= gap / 100.0
            && !linked.values().any(|&j| j == i)
        {
            linked.insert(id, i);
        }
    }
}

/// Er `main` laget av en av kommandoene over (`Skjæring`, `Nullpunkt`, `Ekstremalpunkt`,
/// `SkjæringYAkse`)? Da er et ≈-svar punktet grafikken fant, og raden kan skrive det fra objektet.
pub(crate) fn made_by_command(c: &Construction, main: &GeoObject) -> bool {
    c.definition_expr(main.id).is_ok_and(|definition| {
        matches!(rows::value_of(&definition, &main.name), Some(Expr::Call { name, .. })
            if command_kind(name).is_some())
    })
}

/// Kobler objektene til løsningene. Et objekt hører til den nærmeste eksakte løsningen når den
/// ligger innenfor avrundingen til `f64` pluss `1e-6` (ikke relativt til størrelsen, som ved
/// koordinater rundt `1e8` ville latt en feil verdi slippe gjennom), og høyst en fjerdedel av
/// avstanden til nærmeste andre gren, eksakt eller numerisk. Toleransen her er fortsatt ikke
/// relativ: uten mer kunnskap om systemet kunne en relativ toleranse koble et punkt til en gal
/// løsning. Unntaket er [`link_ill_conditioned`], som er trygt fordi det bare brukes når motoren
/// har alle løsningene eksakt ([`ill_conditioned_may_link`]), og bare kobler til en løsning som
/// ligger hundre ganger nærmere enn de andre. To grener som ikke kan skilles
/// (avstand null) gir ≈ for begge.
///
/// Hver løsning hører til høyst ett sted i figuren, det nærmeste (#209). Er lista ikke `complete` (et søk,
/// eller en familie `k·π` som ikke er ett punkt), kan nabopunktet høre til en løsning som ikke står
/// her, og da kobles bare punkter som er løsningen i flyttall.
fn link(
    points: &[Exact],
    others: &[(f64, f64)],
    objects: &[(ObjectId, (f64, f64))],
    complete: bool,
) -> HashMap<ObjectId, usize> {
    let points: Vec<(f64, f64)> = points.iter().map(|e| e.at).collect();
    link_positions(&points, others, objects, if complete { 1e-6 } else { 0.0 })
}

/// [`link`] for løsningene i svaret til raden, gitt med hvor de ligger (`point_answer.rs`).
pub(crate) fn link_at(
    solutions: &[(f64, f64)],
    objects: &[&GeoObject],
) -> HashMap<ObjectId, usize> {
    link_positions(solutions, &[], &located(objects), 1e-6)
}

/// Ligger det flere løsninger enn punkter ved et av punktene (#207)?
fn merged<I: Iterator<Item = (f64, f64)>>(
    solutions: impl Fn() -> I,
    located: &[(ObjectId, (f64, f64))],
) -> bool {
    located.iter().any(|(_, here)| {
        solutions().filter(|at| same_place(*here, *at)).count()
            > located.iter().filter(|(_, at)| same_place(*here, *at)).count()
    })
}

/// Er `at` på samme sted som `here` når flyttallene er rundet av?
fn same_place(here: (f64, f64), at: (f64, f64)) -> bool {
    let scale = 1.0 + here.0.abs().max(here.1.abs());
    (at.0 - here.0).hypot(at.1 - here.1) <= 1e-6 * scale
}

/// [`merged`] for løsningene i svaret til raden (`point_answer.rs`).
pub(crate) fn merged_at(solutions: &[(f64, f64)], objects: &[&GeoObject]) -> bool {
    merged(|| solutions.iter().copied(), &located(objects))
}

fn located(objects: &[&GeoObject]) -> Vec<(ObjectId, (f64, f64))> {
    objects.iter().filter_map(|o| o.value.as_point().map(|p| (o.id, (p.x, p.y)))).collect()
}

fn link_positions(
    points: &[(f64, f64)],
    others: &[(f64, f64)],
    objects: &[(ObjectId, (f64, f64))],
    slack: f64,
) -> HashMap<ObjectId, usize> {
    let distance = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1);
    // Løsningen, avstanden til det nærmeste objektet så langt, og objektene som ligger der. De er
    // flere bare når de står på nøyaktig samme sted (en tangent grafikken har to punkter for).
    type Place = (f64, (f64, f64), Vec<ObjectId>);
    let mut nearest_object: HashMap<usize, Place> = HashMap::new();
    for &(id, here) in objects {
        let Some((i, nearest)) = points
            .iter()
            .enumerate()
            .map(|(i, at)| (i, distance(*at, here)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            continue;
        };
        let gap = points
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, at)| *at)
            .chain(others.iter().copied())
            .map(|b| distance(b, points[i]))
            .fold(f64::INFINITY, f64::min);
        let scale = 1.0 + here.0.abs().max(here.1.abs());
        let rounding = slack + 8.0 * f64::EPSILON * scale;
        if gap > 0.0 && nearest <= rounding.min(gap / 4.0) {
            match nearest_object.get_mut(&i) {
                Some((_, place, ids)) if *place == here => ids.push(id),
                Some((taken, ..)) if *taken <= nearest => {}
                _ => {
                    nearest_object.insert(i, (nearest, here, vec![id]));
                }
            }
        }
    }
    nearest_object
        .into_iter()
        .flat_map(|(i, (_, _, ids))| ids.into_iter().map(move |id| (id, i)))
        .collect()
}

/// En løsning av systemet: koordinatene, hvor de ligger, og om de er eksakte uten desimaltall og
/// betingelser.
#[derive(Clone)]
struct Branch {
    x: Expr,
    y: Expr,
    at: (f64, f64),
    exact: bool,
}

/// Likningene i `x` og `y` som skal løses. Ekstremalpunktene har `f'(x) = 0` som andre likning
/// (vendepunktene `f''(x) = 0`, så tallet er ordenen); den deriveres først i oppslaget, så
/// derivasjonen også har tidsgrensen og bufferen.
#[derive(Debug, Default)]
struct Query {
    equations: Vec<Expr>,
    derive: Option<(Expr, u32)>,
    /// Definisjonsmengdene til grafene i en skjæring, som ulikheter i `x`.
    domains: Vec<Expr>,
    /// Der linjestykkene og strålene i en skjæring ligger, som ulikheter i `x`.
    reaches: Vec<Expr>,
}

/// En bit av kurven i en kommando: likningen i `x` og `y`, og mengden biten gjelder på (ulikheter i
/// `x`). En funksjon med delt forskrift har flere, alle andre kurver én.
struct Part {
    equation: Expr,
    domain: Option<Expr>,
    /// `x` kurven ligger for, når den har ender (`0 ≤ x ≤ 720` for et linjestykke).
    reach: Option<Expr>,
}

impl Part {
    fn whole(equation: Expr) -> Vec<Part> {
        vec![Part { equation, domain: None, reach: None }]
    }

    /// `x = 2` når biten bare gjelder i det ene punktet.
    fn only_at(&self) -> Option<Expr> {
        let bounds = setika_expr::domain::bounds(self.domain.as_ref()?, "x").ok()?;
        let (lower, upper) = (bounds.lower?, bounds.upper?);
        (lower == upper).then(|| Expr::equation(Expr::symbol("x"), lower.value))
    }
}

/// Det vi trenger fra konstruksjonen for å lese likninger.
struct Ctx<'a> {
    c: &'a Construction,
    lookup: &'a dyn Lookup,
}

#[derive(Clone, Copy)]
enum Kind {
    Intersection,
    Roots,
    /// Ekstremal-, topp-, bunn- og terrassepunkter: `f'(x) = 0`. Hvert punkt kobles til løsningen
    /// på samme sted ([`link`]), så løsningene av en annen type får ikke noe punkt.
    Extremum,
    /// Vendepunkter: `f''(x) = 0`. En løsning uten fortegnsskifte (`x^4` i 0) har ikke noe punkt.
    Inflection,
    YIntercept,
}

/// Raden ber om alle punktene (`Skjæring(f, g)`, `Nullpunkt(f)`, `Nullpunkt(f, 0, 7)`), ikke ett
/// med nummer eller i et valgt intervall (`GrafSkjæring(f, g, 1, -1, 1)`): bare da kan den vise
/// uendelig mange i utsnittet (R1), og bare da mangler et punkt figuren ikke kan skille ut (#207).
pub(crate) fn asks_for_all(input: &str) -> bool {
    setika_expr::parse(input).is_ok_and(|e| {
        let value = match &e {
            Expr::Assign { params: None, pieces, .. } if pieces.len() == 1 => &pieces[0].value,
            other => other,
        };
        let Expr::Call { name, args } = value else { return false };
        match command_kind(name) {
            Some(Kind::Roots) => args.len() != 2,
            _ => args.len() == 2,
        }
    })
}

fn command_kind(name: &str) -> Option<Kind> {
    commands::named(name).find_map(|r| match r.op {
        Op::Construction { tag: "Intersection" | "GraphIntersection", .. } => {
            Some(Kind::Intersection)
        }
        Op::Cas(CasOp::Roots) | Op::Construction { tag: "Root", .. } => Some(Kind::Roots),
        Op::Cas(
            CasOp::Extremum
            | CasOp::LocalMaximum
            | CasOp::LocalMinimum
            | CasOp::StationaryInflection,
        )
        | Op::Construction {
            tag: "Extremum" | "LocalMaximum" | "LocalMinimum" | "StationaryInflection",
            ..
        } => Some(Kind::Extremum),
        Op::Cas(CasOp::Inflection) | Op::Construction { tag: "Inflection", .. } => {
            Some(Kind::Inflection)
        }
        Op::Construction { tag: "YIntercept", .. } => Some(Kind::YIntercept),
        _ => None,
    })
}

/// Systemene kommandoen spør om: ett for hver kombinasjon av biter i en skjæring, ellers ett. Punktene
/// til en delt forskrift i `Nullpunkt` og `Ekstremalpunkt` står eksakt i svaret (`point_answer.rs`).
fn queries(cx: &Ctx, kind: Kind, args: &[Expr]) -> Option<Vec<Query>> {
    let first = curve(cx, args.first()?)?;
    let y_is = |e: &Expr| Expr::equation(Expr::symbol("y"), e.clone());
    match kind {
        Kind::Intersection => {
            let second = curve(cx, args.get(1)?)?;
            let pairs = first.iter().flat_map(|a| second.iter().map(move |b| (a, b)));
            Some(
                pairs
                    .map(|(a, b)| {
                        let own = [&a.equation, &b.equation].into_iter().cloned();
                        let points = [a, b].into_iter().filter_map(Part::only_at);
                        Query {
                            equations: own.chain(points).collect(),
                            domains: [a, b].into_iter().filter_map(|p| p.domain.clone()).collect(),
                            reaches: [a, b].into_iter().filter_map(|p| p.reach.clone()).collect(),
                            ..Query::default()
                        }
                    })
                    .collect(),
            )
        }
        // Skjæringen med y-aksen har `x = 0` (E139).
        Kind::YIntercept => first
            .into_iter()
            .map(|part| {
                height(&part.equation)?;
                Some(Query {
                    equations: vec![part.equation, Expr::equation(Expr::symbol("x"), Expr::int(0))],
                    domains: part.domain.into_iter().collect(),
                    ..Query::default()
                })
            })
            .collect(),
        // Rotene har `y = 0`, og ekstremalpunktene `f'(x) = 0`.
        Kind::Roots | Kind::Extremum | Kind::Inflection => {
            let [Part { equation, .. }] = first.as_slice() else { return None };
            let body = height(equation)?;
            Some(vec![match kind {
                Kind::Roots => Query {
                    equations: vec![equation.clone(), y_is(&Expr::int(0))],
                    ..Query::default()
                },
                _ => {
                    let order = if matches!(kind, Kind::Inflection) { 2 } else { 1 };
                    Query {
                        derive: Some((body.clone(), order)),
                        equations: vec![equation.clone()],
                        ..Query::default()
                    }
                }
            }])
        }
    }
}

/// `f(x)` i `y = f(x)`, når likningen er grafen til en funksjon av `x`.
fn height(equation: &Expr) -> Option<&Expr> {
    let Expr::Equation { lhs, rhs } = equation else { return None };
    (matches!(&**lhs, Expr::Symbol(y) if y == "y") && rhs.free_symbols().iter().all(|s| s == "x"))
        .then_some(&**rhs)
}

/// Kurven `arg` står for, som likninger i `x` og `y`.
fn curve(cx: &Ctx, arg: &Expr) -> Option<Vec<Part>> {
    let object = match arg {
        Expr::Symbol(name) => Some(cx.c.get(cx.c.find(name)?)?),
        _ => None,
    };
    match (object, arg) {
        (Some(o), _) => object_curve(cx, o),
        // `Sirkel((0, 0), 2)` skrevet i raden er en kurve, ikke `y = Sirkel(…)`.
        (None, Expr::Call { name, args }) if is_construction(name) => bounded_line(cx, name, args)
            .or_else(|| {
                constructed_curve(cx, name, args)
                    .or_else(|| written_line(cx.c, arg))
                    .map(Part::whole)
            }),
        (None, _) => written_curve(cx, arg),
    }
}

/// Likningen til en linje skrevet rett inn (`Skjæring(Tangent(P, c, 1), c)`,
/// `Skjæring(Parallell(l, A), m)`), lest som linjen med navn: den lages på en kopi av figuren.
fn written_line(c: &Construction, call: &Expr) -> Option<Expr> {
    let mut scratch = c.clone();
    let made = scratch.input_with(call.clone(), setika_geo::Sliders::Reject).ok()?;
    let [line] = made.as_slice() else { return None };
    rows::exact_line(&scratch, scratch.get(*line)?, &engine::SymbolicCas::default())
}

/// Definisjonsmengden til funksjonen `name`, som ulikheter i `x`.
fn domain_of(cx: &Ctx, name: &str) -> Option<Expr> {
    let Expr::Assign { params: Some(params), pieces, .. } =
        cx.c.definition_expr(cx.c.find(name)?).ok()?
    else {
        return None;
    };
    let ([param], [piece]) = (params.as_slice(), pieces.as_slice()) else { return None };
    let domain = read(cx, piece.condition.as_ref()?)?;
    setika_cas::substitute(&domain, param, &Expr::symbol("x")).ok()
}

/// En målefunksjon gir et flyttall, også når den står inne i en annen definisjon: da er det ingen
/// eksakt likning.
struct ExactLookup<'a>(&'a dyn Lookup, std::cell::Cell<bool>);

impl Lookup for ExactLookup<'_> {
    fn binding(&self, name: &str) -> Option<symbolic::Binding> {
        self.0.binding(name)
    }
    fn hook(&self, name: &str, args: &[Expr]) -> Option<Expr> {
        let value = self.0.hook(name, args)?;
        self.1.set(true);
        Some(value)
    }
}

/// Det `f` leser med definisjonene i konstruksjonen, når ingen målefunksjon er med.
fn exactly<T>(cx: &Ctx, f: impl FnOnce(&dyn Lookup) -> Option<T>) -> Option<T> {
    let lookup = ExactLookup(cx.lookup, std::cell::Cell::new(false));
    let found = f(&lookup)?;
    (!lookup.1.get()).then_some(found)
}

/// Det som er skrevet i gradmodus, leses i grader (motoren regner i radianer, som for funksjoner).
fn in_radians(cx: &Ctx, e: &Expr) -> Expr {
    if cx.c.degrees() { angles::radian_form(e) } else { e.clone() }
}

/// Uttrykket slik motoren skal regne det, med definisjonene satt inn.
fn read(cx: &Ctx, e: &Expr) -> Option<Expr> {
    exactly(cx, |lookup| symbolic::expand(&in_radians(cx, e), lookup).ok())
}

/// En kurve skrevet som likning, eller som uttrykk i `x` (`y = uttrykk`).
fn written_curve(cx: &Ctx, e: &Expr) -> Option<Vec<Part>> {
    // `f + 1` er grafen til `f(x) + 1`, også når `f` er skrevet i en annen variabel.
    let e = in_radians(cx, &symbolic::named_functions_in("x", e, cx.lookup));
    let allowed =
        |e: &Expr, names: &[&str]| e.free_symbols().iter().all(|s| names.contains(&s.as_str()));
    exactly(cx, |lookup| {
        if let Expr::Equation { .. } = e {
            let equation = symbolic::expand(&e, lookup).ok()?;
            return allowed(&equation, &["x", "y"]).then(|| Part::whole(equation));
        }
        symbolic::pieces_in("x", &e, lookup)
            .into_iter()
            .map(|piece| {
                let height = symbolic::expand(&piece.value, lookup).ok()?;
                let domain = match &piece.condition {
                    Some(condition) => Some(symbolic::expand(condition, lookup).ok()?),
                    None => None,
                };
                // En uendelig sum svarer med vilkåret den gjelder for (`|x| < 1`).
                let (height, conditions) = setika_cas::split_conditions(&height);
                let domain = domain
                    .into_iter()
                    .chain(conditions)
                    .reduce(|a, b| Expr::binary(BinaryOp::And, a, b));
                (!matches!(height, Expr::Equation { .. }) && allowed(&height, &["x"])).then(|| {
                    Part {
                        equation: Expr::equation(Expr::symbol("y"), height),
                        domain,
                        reach: None,
                    }
                })
            })
            .collect()
    })
}

/// Likningen til linjen `call` står for, når motoren regner den ut eksakt fra definisjonene, og om noe
/// av det den bygger på er skrevet med desimaltall. Merket for et tilnærmet svar gjelder bare denne
/// utregningen.
pub(crate) fn exact_graph_line(c: &Construction, call: &Expr) -> Option<(Expr, bool)> {
    let lookup = symbolic::lookup(c);
    let cx = Ctx { c, lookup: &lookup };
    let outside = (setika_cas::approximation(), setika_cas::caveat());
    setika_cas::clear_approximation();
    let line = read(&cx, call);
    let exact = setika_cas::approximation() == setika_cas::Approximation::Exact
        && !setika_cas::caveat().searched;
    setika_cas::set_approximation(outside.0);
    setika_cas::set_caveat(outside.1);
    let line = line.filter(|line| exact && matches!(line, Expr::Equation { .. }))?;
    let decimals = |arg: &Expr| match arg {
        Expr::Symbol(f) if c.find(f).and_then(|id| c.get(id)).is_some_and(is_function) => {
            let graph = written_curve(&cx, &Expr::call(f.clone(), vec![Expr::symbol("x")]));
            graph.is_none_or(|parts| parts.iter().any(|p| setika_cas::has_decimal(&p.equation)))
        }
        arg => read(&cx, arg).is_none_or(|arg| setika_cas::has_decimal(&arg)),
    };
    let decimal = call.children().into_iter().any(decimals);
    Some((line, decimal))
}

fn is_function(o: &GeoObject) -> bool {
    o.kind == ObjectKind::Function
}

fn object_curve(cx: &Ctx, o: &GeoObject) -> Option<Vec<Part>> {
    let x = Expr::symbol("x");
    if is_function(o) {
        let mut parts = written_curve(cx, &Expr::call(o.name.clone(), vec![x]))?;
        if let [Part { domain: domain @ None, .. }] = parts.as_mut_slice() {
            *domain = domain_of(cx, &o.name);
        }
        return Some(parts);
    }
    if let Some(circle) = rows::circle::of_object(cx.c, o) {
        return circle_equation(cx, &circle).map(Part::whole);
    }
    let definition = cx.c.definition_expr(o.id).ok()?;
    let value = rows::value_of(&definition, &o.name).unwrap_or(&definition);
    match value {
        Expr::Equation { .. } => written_curve(cx, value),
        Expr::Call { name, args } => bounded_line(cx, name, args).or_else(|| {
            constructed_curve(cx, name, args)
                .or_else(|| rows::exact_line(cx.c, o, &engine::SymbolicCas::default()))
                .map(Part::whole)
        }),
        _ => None,
    }
}

fn is_construction(name: &str) -> bool {
    commands::named(name).any(|r| matches!(r.op, Op::Construction { .. }))
}

/// Linjestykket eller strålen `name(P, Q)` som likning, og `x` den ligger for. `None` når den er loddrett.
fn bounded_line(cx: &Ctx, name: &str, args: &[Expr]) -> Option<Vec<Part>> {
    let is = |wanted: &str| {
        commands::named(name).any(|r| matches!(r.op, Op::Construction { tag, .. } if tag == wanted))
    };
    let (segment, ray) = (is("Segment"), is("Ray"));
    let ([p, q], true) = (args, segment || ray) else { return None };
    let ((from, start), (to, stop)) = (point(cx, p)?, point(cx, q)?);
    let (first, last) = (number(&from)?, number(&to)?);
    let turned = match first.partial_cmp(&last)? {
        Ordering::Equal => return None,
        order => order == Ordering::Greater,
    };
    let (low, high) = if turned { (&to, &from) } else { (&from, &to) };
    let x = || Expr::symbol("x");
    let after = Expr::relation(RelOp::Ge, x(), low.clone());
    let before = Expr::relation(RelOp::Le, x(), high.clone());
    let reach = match (segment, turned) {
        (true, _) => Expr::binary(BinaryOp::And, after, before),
        (false, false) => after,
        (false, true) => before,
    };
    // `y = a·x + b`, så skjæringen med en graf er én likning i `x`, som for en linje.
    let slope = Expr::binary(
        BinaryOp::Div,
        Expr::binary(BinaryOp::Sub, stop, start.clone()),
        Expr::binary(BinaryOp::Sub, to, from.clone()),
    );
    let away = Expr::binary(BinaryOp::Sub, x(), from);
    let height = Expr::binary(BinaryOp::Add, Expr::binary(BinaryOp::Mul, slope, away), start);
    let equation = Expr::equation(Expr::symbol("y"), simplified(&height)?);
    Some(vec![Part { equation, domain: None, reach: Some(reach) }])
}

/// Likningen til en sirkel, `Linje(P, Q)`, og en ellipse eller hyperbel fra brennpunktene.
fn constructed_curve(cx: &Ctx, name: &str, args: &[Expr]) -> Option<Expr> {
    if let Some(circle) = rows::circle::of_call(cx.c, name, args) {
        return circle_equation(cx, &circle);
    }
    // `Ellipse` er flere konstruksjoner; den som passer argumentene, gir likningen.
    commands::named(name)
        .filter_map(|r| match r.op {
            Op::Construction { tag, .. } => Some(tag),
            _ => None,
        })
        .find_map(|tag| curve_of(cx, tag, args))
}

/// Koordinatene til et punkt i planet, slik radene ellers leser det
/// ([`rows::plane_point`]): et skrevet par `(a, b)`, eller et punkt med eksakt form, også et
/// konstruert (`Midtpunkt(A, B)`). `None` når punktet bare er kjent som flyttall.
fn point(cx: &Ctx, e: &Expr) -> Option<(Expr, Expr)> {
    let Expr::Tuple(parts) = rows::plane_point(cx.c, e)? else { return None };
    let [x, y] = &parts[..] else { return None };
    Some((read(cx, x)?, read(cx, y)?))
}

/// `e` regnet ut. Desimaltall eleven skrev, merkes i svaret (D45), også når de blir borte her (`0.5^2`).
fn simplified(e: &Expr) -> Option<Expr> {
    let simple = setika_cas::simplify(e).ok()?;
    Some(if setika_cas::has_decimal(e) { rows::from_decimals(&simple) } else { simple })
}

/// Likningen til en sirkel laget med en kommando, med samme sentrum og radius som raden viser.
fn circle_equation(cx: &Ctx, circle: &rows::circle::Circle) -> Option<Expr> {
    // Radien kan være et mål (`Sirkel(A, Avstand(B, C))`), som er eksakt når punktene er det.
    let squared = circle.radius_squared()?;
    let squared =
        read(cx, &squared).or_else(|| rows::exact_input(cx.c, &in_radians(cx, &squared)))?;
    // `(0 - 1)^2 + (0 - 1)^2` er 2: med tallet regnet ut løser motoren systemet eksakt.
    let squared = simplified(&squared)?;
    let (mx, my) = point(cx, &circle.center)?;
    let (mx, my) = (simplified(&mx)?, simplified(&my)?);
    let square = |name: &str, at: Expr| {
        let away = Expr::binary(BinaryOp::Sub, Expr::symbol(name), at);
        Expr::binary(BinaryOp::Pow, away, Expr::int(2))
    };
    Some(Expr::equation(Expr::binary(BinaryOp::Add, square("x", mx), square("y", my)), squared))
}

fn curve_of(cx: &Ctx, tag: &str, args: &[Expr]) -> Option<Expr> {
    let (x, y) = (Expr::symbol("x"), Expr::symbol("y"));
    let sub = |a: Expr, b: Expr| Expr::binary(BinaryOp::Sub, a, b);
    let mul = |a: Expr, b: Expr| Expr::binary(BinaryOp::Mul, a, b);
    match (tag, args) {
        // Punktene figuren fant, ligger på linjestykket, strålen og buen; likningen gjelder hele
        // linjen og hele sirkelen.
        ("LineThrough" | "Segment" | "Ray", [p, q]) => {
            let ((x1, y1), (x2, y2)) = (point(cx, p)?, point(cx, q)?);
            let lhs = mul(sub(y, y1.clone()), sub(x2, x1.clone()));
            Some(Expr::equation(lhs, mul(sub(x, x1), sub(y2, y1))))
        }
        ("Arc", [_, _, _]) | ("ArcThrough", [_, _, _]) => {
            let (tag, given) = if tag == "Arc" {
                ("CircleCenterPoint", &args[..2])
            } else {
                ("CircleThreePoints", args)
            };
            circle_equation(cx, &rows::circle::made_by(cx.c, tag, given)?)
        }
        // Vinkelen i en halvsirkel er rett (Tales).
        ("Semicircle", [p, q]) => {
            let ((x1, y1), (x2, y2)) = (point(cx, p)?, point(cx, q)?);
            let along = |v: Expr, a: Expr, b: Expr| mul(sub(v.clone(), a), sub(v, b));
            let sum = Expr::binary(BinaryOp::Add, along(x, x1, x2), along(y, y1, y2));
            Some(Expr::equation(sum, Expr::int(0)))
        }
        (
            "EllipseRadius" | "HyperbolaRadius" | "EllipsePoint" | "HyperbolaPoint",
            [f1, f2, third],
        ) => {
            let ellipse = matches!(tag, "EllipseRadius" | "EllipsePoint");
            focal_curve(cx, ellipse, tag.ends_with("Point"), [f1, f2, third])
        }
        _ => None,
    }
}

/// Ellipsen eller hyperbelen fra brennpunktene `F₁` og `F₂` og `a` (skrevet, eller fra et punkt
/// på kurven) som `(D₁ − D₂)² − 8a²(D₁ + D₂) + 16a⁴ = 0`, der `Dᵢ` er kvadratet av avstanden til
/// `Fᵢ` (#7). Likningen er produktet av `±d₁ ± d₂ = 2a`, og bare `d₁ + d₂ = 2a` (ellipsen) eller
/// `|d₁ − d₂| = 2a` (hyperbelen) har løsninger når `0 < a` og `a` er større enn (ellipsen) eller
/// mindre enn (hyperbelen) halve avstanden mellom brennpunktene. Ellers er kjeglesnittet ikke
/// definert, og det gis ingen likning. Samme likning bygger grafikken
/// (`setika_geo::graph::intersect`).
fn focal_curve(
    cx: &Ctx,
    ellipse: bool,
    through: bool,
    [f1, f2, third]: [&Expr; 3],
) -> Option<Expr> {
    let (x, y) = (Expr::symbol("x"), Expr::symbol("y"));
    let (add, sub, mul) = (
        |a, b| Expr::binary(BinaryOp::Add, a, b),
        |a, b| Expr::binary(BinaryOp::Sub, a, b),
        |a, b| Expr::binary(BinaryOp::Mul, a, b),
    );
    let square = |a: Expr| Expr::binary(BinaryOp::Pow, a, Expr::int(2));
    let apart = |(px, py): (Expr, Expr), (qx, qy): &(Expr, Expr)| {
        add(square(sub(px, qx.clone())), square(sub(py, qy.clone())))
    };
    let (f1, f2) = (point(cx, f1)?, point(cx, f2)?);
    let a_squared = if through {
        let p = point(cx, third)?;
        let distance = |f| Expr::call("sqrt", vec![apart(p.clone(), f)]);
        let (d1, d2) = (distance(&f1), distance(&f2));
        let both = if ellipse { add(d1, d2) } else { sub(d1, d2) };
        Expr::binary(BinaryOp::Div, square(both), Expr::int(4))
    } else {
        let a = read(cx, third)?;
        if !a.free_symbols().is_empty()
            || setika_expr::eval_f64(&a, &setika_expr::EmptyEnv).ok()? <= 0.0
        {
            return None;
        }
        square(a)
    };
    let number =
        |e: &Expr| setika_expr::eval_f64(e, &setika_expr::EmptyEnv).ok().filter(|v| v.is_finite());
    let (a2, c2) = (number(&a_squared)?, number(&apart(f1.clone(), &f2))? / 4.0);
    let margin = 1e-9 * c2.max(a2);
    let defined = if ellipse { a2 > c2 + margin } else { a2 > margin && a2 < c2 - margin };
    if !defined {
        return None;
    }
    let (d1, d2) = (apart((x.clone(), y.clone()), &f1), apart((x, y), &f2));
    let terms = [
        square(sub(d1.clone(), d2.clone())),
        Expr::negate(mul(mul(Expr::int(8), a_squared.clone()), add(d1, d2))),
        mul(Expr::int(16), square(a_squared)),
    ];
    Some(Expr::equation(terms.into_iter().reduce(add)?, Expr::int(0)))
}

/// Det som er husket om et oppslag.
enum Entry {
    Done(Solved),
    /// Tiden gikk ut (eller regnestykket var for stort) ved dette tidspunktet.
    Expired(Instant),
}

#[derive(Default)]
struct Cache(Mutex<HashMap<String, Entry>>);

fn cache() -> &'static Cache {
    static CACHE: OnceLock<Cache> = OnceLock::new();
    CACHE.get_or_init(Cache::default)
}

/// Løsningene av alle systemene, hver i mengden der bitene gjelder. De deler tidsgrensen.
fn solve_all(queries: &[Query], degrees: bool, limit: Duration) -> Solved {
    let start = Instant::now();
    let mut all = Solved::default();
    let mut complete = true;
    for query in queries {
        let left = limit.saturating_sub(start.elapsed());
        let solved = lookup_cached(cache(), query, degrees, left, Instant::now());
        complete &= solved.inside || !(solved.searched || solved.periodic || solved.unread);
        all.searched |= solved.searched;
        all.periodic |= solved.periodic;
        all.unread |= solved.unread;
        all.inside |= solved.inside;
        all.branches.extend(solved.branches.into_iter().filter(|b| within(query, b.at.0)));
    }
    all.inside &= complete;
    all
}

/// Ligger `x` i mengdene bitene i spørsmålet gjelder på? En grense motoren ikke kan lese, stenger
/// ikke ute.
fn within(query: &Query, x: f64) -> bool {
    query.domains.iter().all(|domain| {
        setika_expr::domain::bounds(domain, "x")
            .ok()
            .and_then(|b| b.admits(x, &setika_expr::EmptyEnv))
            .unwrap_or(true)
    })
}

/// Grenene til systemet, fra bufferen når de er regnet ut. Et utløp gir ingen grener (≈) nå, og
/// prøves ikke på nytt før [`RETRY_AFTER`] er gått. Løsningen avhenger bare av likningene, og
/// raden leses mange ganger.
fn lookup_cached(
    cache: &Cache,
    query: &Query,
    degrees: bool,
    limit: Duration,
    now: Instant,
) -> Solved {
    let key = format!("{degrees}{query:?}");
    match cache.0.lock().unwrap_or_else(PoisonError::into_inner).get(&key) {
        Some(Entry::Done(branches)) => return branches.clone(),
        Some(Entry::Expired(at)) if now.saturating_duration_since(*at) < RETRY_AFTER => {
            return Solved::default();
        }
        _ => {}
    }
    let (entry, branches) = match run(query, limit) {
        Ok(solved) => (Entry::Done(solved.clone()), solved),
        Err(Expired) => (Entry::Expired(now), Solved::default()),
    };
    let mut map = cache.0.lock().unwrap_or_else(PoisonError::into_inner);
    if map.len() >= 256 {
        map.clear();
    }
    map.insert(key, entry);
    branches
}

/// Tiden gikk ut, eller regnestykket var for stort.
struct Expired;

/// Løsningene av systemet, og om lista ikke er vist komplett (se [`Found::searched`]).
#[derive(Clone, Default)]
struct Solved {
    branches: Vec<Branch>,
    searched: bool,
    periodic: bool,
    /// Motoren ga løsninger som ikke er ett punkt (en familie `k·π`), så `branches` mangler dem.
    unread: bool,
    /// `branches` er alle løsningene i definisjonsmengdene ([`inside_domains`]).
    inside: bool,
}

fn run(query: &Query, limit: Duration) -> Result<Solved, Expired> {
    // Merket hører til dette oppslaget, ikke til raden som kanskje er i gang.
    let outer = setika_cas::caveat();
    setika_cas::set_caveat(setika_cas::Caveat::default());
    let solved = solve(query, limit);
    let mut searched = setika_cas::caveat().searched;
    let mut periodic = false;
    // Grafer (`y = f`, `y = g`, eller `f' = 0`): systemløseren lister en periodisk familie med
    // søket, men likningen i `x` gir familien eksakt, og da er grafikkens liste i utsnittet komplett.
    if let (Ok(_), Some(single)) = (&solved, graphs_meet(query)) {
        setika_cas::set_caveat(setika_cas::Caveat::default());
        let answer =
            setika_cas::with_time_limit(limit, || setika_cas::solve(&single, &["x".to_owned()]));
        // Gikk tiden ut, vet vi ikke, og merknaden står ikke.
        searched = match answer {
            Ok(found) => {
                // En familie har en heltallsparameter som ikke står i likningen (`x = π·n`).
                let own = single.free_symbols();
                periodic = found.iter().any(|s| match s {
                    Solution::Values { values, .. } => values
                        .iter()
                        .any(|(_, v)| v.free_symbols().iter().any(|n| !own.contains(n))),
                    _ => false,
                });
                setika_cas::caveat().searched
            }
            Err(CasError::TooLarge) => false,
            Err(_) => true,
        };
    }
    // Med en definisjonsmengde med to ender er det endelig mange av dem, og de finnes eksakt.
    // En kurve som ikke er en graf (`sin(x*y) = 1/2` og `y = x`): familien står i svaret på systemet.
    if graphs_meet(query).is_none() {
        periodic = solved.as_ref().is_ok_and(|found| found.family);
    }
    let inside = if periodic { inside_domains(query, limit) } else { None };
    if let Some(list) = &inside {
        (searched, periodic) = (list.is_empty(), false);
    }
    setika_cas::set_caveat(outer);
    solved.map(|Answered { branches, answered, unread, .. }| Solved {
        unread: unread && inside.is_none(),
        searched: searched || (!answered && graphs_meet(query).is_none()),
        periodic,
        inside: inside.is_some(),
        branches: inside.unwrap_or(branches),
    })
}

/// Skjæringspunktene mellom to grafer som møtes i en periodisk familie, når definisjonsmengdene
/// avgrenser den: `sin(x) = cos(x)` med `0 ≤ x ≤ 2π` har to. `None` når lista ikke er endelig og
/// eksakt.
fn inside_domains(query: &Query, limit: Duration) -> Option<Vec<Branch>> {
    let limits = [query.domains.as_slice(), &query.reaches].concat();
    if limits.is_empty() {
        return None;
    }
    let single = graphs_meet(query)?;
    let Expr::Equation { lhs: height, .. } = &single else { return None };
    let question = Expr::List([vec![single.clone()], limits].concat());
    setika_cas::set_caveat(setika_cas::Caveat::default());
    let found =
        setika_cas::with_time_limit(limit, || setika_cas::solve(&question, &["x".to_owned()]))
            .ok()?;
    if setika_cas::caveat().searched {
        return None;
    }
    found
        .into_iter()
        .map(|solution| {
            let Solution::Values { mut values, exact, conditions } = solution else { return None };
            let (_, x) = values.first()?.clone();
            let y = setika_cas::substitute(height, "x", &x).ok()?;
            values.push(("y".to_owned(), y));
            branch(&Solution::Values { values, exact, conditions })
        })
        .collect()
}

/// `f(x) = g(x)` når spørsmålet er skjæringen mellom grafene `y = f(x)` og `y = g(x)` (også
/// nullpunktene, med `y = 0`), og `f'(x) = 0` for ekstremalpunktene.
fn graphs_meet(query: &Query) -> Option<Expr> {
    let graph = |e: &Expr| match e {
        Expr::Equation { lhs, rhs }
            if matches!(&**lhs, Expr::Symbol(y) if y == "y")
                && !rhs.free_symbols().contains("y") =>
        {
            Some((**rhs).clone())
        }
        _ => None,
    };
    match (query.derive.as_ref(), query.equations.as_slice()) {
        (None, [a, b]) => Some(Expr::equation(graph(a)?, graph(b)?)),
        // Ekstremalpunktene: `f'(x) = 0`; vendepunktene `f''(x) = 0`.
        (Some((body, order)), [_]) => {
            Some(Expr::equation(setika_cas::derivative(body, "x", *order).ok()?, Expr::int(0)))
        }
        _ => None,
    }
}

/// Det motoren svarte på systemet.
#[derive(Default)]
struct Answered {
    branches: Vec<Branch>,
    /// `false` når motoren ikke fant noe å stå for.
    answered: bool,
    /// Se [`Solved::unread`].
    unread: bool,
    /// Noen av løsningene er en familie (`x = π·n`).
    family: bool,
}

fn solve(query: &Query, limit: Duration) -> Result<Answered, Expired> {
    setika_cas::with_time_limit(limit, || {
        let mut equations = query.equations.clone();
        if let Some((body, order)) = &query.derive {
            match setika_cas::derivative(body, "x", *order) {
                Ok(d) => equations.push(Expr::equation(d, Expr::int(0))),
                Err(CasError::TooLarge) => return Err(Expired),
                Err(_) => return Ok(Answered::default()),
            }
        }
        let vars = ["x".to_owned(), "y".to_owned()];
        match setika_cas::solve(&Expr::List(equations), &vars) {
            Ok(solutions) => {
                let branches: Vec<Branch> = solutions.iter().filter_map(branch).collect();
                let unread = branches.len() < solutions.len();
                let family = solutions.iter().any(|s| match s {
                    Solution::Values { values, .. } => values
                        .iter()
                        .any(|(_, v)| v.free_symbols().iter().any(|n| !vars.contains(n))),
                    _ => false,
                });
                Ok(Answered { branches, answered: true, unread, family })
            }
            Err(CasError::TooLarge) => Err(Expired),
            // Finner motoren ingenting, er det ingen eksakte punkter, og grafikkens liste er
            // ikke vist komplett.
            Err(_) => Ok(Answered::default()),
        }
    })
}

fn branch(solution: &Solution) -> Option<Branch> {
    let Solution::Values { values, exact, conditions } = solution else { return None };
    let find = |name: &str| values.iter().find(|(v, _)| v == name).map(|(_, e)| e.clone());
    let (x, y) = (find("x")?, find("y")?);
    let at = (number(&x)?, number(&y)?);
    let plain = *exact
        && conditions.is_empty()
        && !setika_cas::has_decimal(&x)
        && !setika_cas::has_decimal(&y);
    Some(Branch { x, y, at, exact: plain })
}

fn number(e: &Expr) -> Option<f64> {
    setika_expr::eval_f64(e, &setika_expr::EmptyEnv).ok().filter(|v| v.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exact(x: f64, y: f64) -> Exact {
        Exact { value: Expr::Tuple(vec![Expr::int(0), Expr::int(0)]), decimal: false, at: (x, y) }
    }

    /// F2: løsninger som ikke kan skilles som `f64` gir ingen kobling.
    #[test]
    fn solutions_equal_in_f64_are_not_linked() {
        let points = [exact(1e14, 0.0), exact(1e14, 0.0)];
        let objects = [(ObjectId(1), (1e14, 0.0)), (ObjectId(2), (1e14, 0.0))];
        assert!(link(&points, &[], &objects, true).is_empty());
    }

    /// F2: en numerisk løsning teller med når avstanden til nærmeste gren regnes.
    #[test]
    fn a_numeric_branch_close_by_makes_the_link_ambiguous() {
        let points = [exact(0.0, 0.0)];
        let objects = [(ObjectId(1), (3e-8, 0.0))];
        assert_eq!(link(&points, &[], &objects, true).len(), 1);
        assert!(link(&points, &[(6e-8, 0.0)], &objects, true).is_empty());
    }

    /// F11: toleransen følger ikke størrelsen på koordinatene (ca. 100 ved `1e8`).
    #[test]
    fn the_tolerance_does_not_grow_with_the_coordinates() {
        let points = [exact(1e8, 0.0)];
        assert_eq!(link(&points, &[], &[(ObjectId(1), (1e8 + 1e-7, 0.0))], true).len(), 1);
        assert!(link(&points, &[], &[(ObjectId(1), (1e8 + 1.0, 0.0))], true).is_empty());
    }

    /// #209: to punkter får aldri den samme løsningen, og et punkt får ikke naboens løsning når
    /// dens egen (et medlem av en familie) mangler i lista.
    #[test]
    fn a_solution_belongs_to_one_object_and_never_to_the_neighbour() {
        let points = [exact(1e-7, 0.0)];
        let (zero, own) = ((ObjectId(1), (0.0, 0.0)), (ObjectId(2), (1e-7, 0.0)));
        let only_own = HashMap::from([(ObjectId(2), 0)]);
        assert_eq!(link(&points, &[], &[zero, own], true), only_own);
        assert_eq!(link(&points, &[], &[own, zero], true), only_own);
        assert_eq!(link(&points, &[], &[zero, own], false), only_own);
        assert!(link(&points, &[], &[zero], false).is_empty());
    }

    /// #7: med en komplett eksakt løsning kobles et dårlig betinget punkt til den, men bare til en
    /// løsning som ligger langt fra de andre, og aldri utenfor en milliontedel av størrelsen.
    #[test]
    fn an_ill_conditioned_point_is_linked_only_to_a_lone_complete_solution() {
        let ill = |points: &[Exact], here: (f64, f64)| {
            let mut linked = HashMap::new();
            link_ill_conditioned(points, &[(ObjectId(1), here)], &mut linked);
            linked.get(&ObjectId(1)).copied()
        };
        let hyperbola = [exact(70710.678, 70710.678), exact(-70710.678, -70710.678)];
        assert_eq!(ill(&hyperbola, (70710.675, 70710.675)), Some(0));
        assert_eq!(ill(&hyperbola, (70710.0, 70710.0)), None);
        // To løsninger tett sammen: ingen kobling.
        let close = [exact(1e8, 0.0), exact(1e8 + 50.0, 0.0)];
        assert_eq!(ill(&close, (1e8 + 1.0, 0.0)), None);
        // To løsninger som er like som f64: ingen kobling.
        let same = [exact(1e14, 0.0), exact(1e14, 0.0)];
        assert_eq!(ill(&same, (1e14, 0.0)), None);
    }

    /// #7 (D380): med en søkt eller periodisk gren, eller en numerisk
    /// gren ved siden av de eksakte, brukes ikke koblingen av dårlig betingede punkter.
    #[test]
    fn an_ill_conditioned_point_is_not_linked_with_a_searched_or_periodic_branch() {
        assert!(ill_conditioned_may_link(true, &[]));
        assert!(!ill_conditioned_may_link(false, &[]));
        assert!(!ill_conditioned_may_link(true, &[(70710.675, 70710.675)]));
    }

    /// F9: et utløp huskes ikke som endelig. Det gir ≈ nå, venter ut perioden og prøves så på nytt.
    #[test]
    fn an_expiry_is_retried_after_a_while_and_not_before() {
        let cache = Cache::default();
        let system = parse_system("{x^2 + y^2 = 4, y = x}");
        let t0 = Instant::now();
        // Grensen null: tiden går ut.
        assert!(lookup_cached(&cache, &system, false, Duration::ZERO, t0).branches.is_empty());
        // Før perioden er gått, prøves det ikke igjen, selv med rikelig tid.
        let soon = t0 + RETRY_AFTER / 2;
        assert!(
            lookup_cached(&cache, &system, false, Duration::from_secs(5), soon).branches.is_empty()
        );
        // Etterpå prøves det, og svaret huskes.
        let later = t0 + RETRY_AFTER + Duration::from_secs(1);
        let found = lookup_cached(&cache, &system, false, Duration::from_secs(5), later);
        assert_eq!(found.branches.len(), 2);
        assert!(lookup_cached(&cache, &system, false, Duration::ZERO, later).branches.len() == 2);
    }

    /// F6: derivasjonen til `Ekstremalpunkt` hører til oppslaget (grensen og bufferen).
    #[test]
    fn the_derivative_is_part_of_the_lookup() {
        let cache = Cache::default();
        let body = setika_expr::parse("x^3 - 3*x").unwrap();
        let system = Query {
            equations: vec![Expr::equation(Expr::symbol("y"), body.clone())],
            derive: Some((body, 1)),
            ..Query::default()
        };
        let found = lookup_cached(&cache, &system, false, Duration::from_secs(5), Instant::now());
        assert_eq!(found.branches.iter().filter(|b| b.exact).count(), 2);
    }

    fn parse_system(text: &str) -> Query {
        let Expr::List(equations) = setika_expr::parse(text).unwrap() else { panic!("{text}") };
        Query { equations, ..Query::default() }
    }
}
