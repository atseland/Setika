//! Uttrykk som gir et sted: en vanlig definisjon (`Definition::Expression`) med typen
//! `ObjectKind::Locus` og verdien `GeoValue::Locus`, regnet ut i beregningssteget.
//!
//! Et sted som kommer fra et uttrykk, trenger ingen egen `Definition`-variant: lagring (`to_text`),
//! angring og navnebytte følger uttrykket, og alt som bygger på verdien (`PunktPå`, dra langs,
//! `Skjæring`, `Verdi`, `Punkter`, tegning) får banen uten mer kode, se [`crate::polyline`]. Verdien
//! regnes ut av foreldrene slik de står, ikke av det synlige utsnittet.
//!
//! **Ny kilde** (`NLøsODE` med sluttverdi er den andre; den har ingen egen rad, fordi kommandoen
//! allerede står i registeret som `Op::NumericOde` og bare typen avhenger av sluttverdien):
//! 1. en rad i registeret med `Op::Path(PathOp::…)` (`setika_expr::commands::COMMANDS`), om
//!    kommandoen ikke allerede finnes der;
//! 2. en variant i [`Source`], gjenkjent i [`source`] (den eneste som leser kallet);
//! 3. en gren i [`Source::check`] (foreldre og feil) og i [`Source::lines`] (grenene av punkter).
//!
//! Motoren (`engines.rs`) spør [`check`] og [`value`] for alle uttrykk, så resten er koblet på.
//! Argumenter til andre kommandoer (`Verdi`, `Punkter`) kan være navnet på et sted eller en slik
//! kilde skrevet rett inn.

use std::borrow::Cow;
use std::collections::BTreeSet;

use setika_expr::commands::{self, Op as Command, Owner, PathOp};
use setika_expr::{EvalError, Expr, Message, eval_f64, msg};
use setika_num::Effort;

use crate::construction::State;
use crate::expression::{self, Checked, GeoEnv};
use crate::geom::Point2;
use crate::polyline::{self, ValueError};
use crate::symbolic::{Lookup, StateLookup};
use crate::{GeoError, GeoValue, ObjectId, ObjectKind, lists, vectors};

type Lines = Vec<Vec<Point2>>;

/// En kilde til et sted.
enum Source<'a> {
    Plot(PathOp, &'a [Expr]),
    /// `Polylinje(liste)`: punktene i listen, med grener der et punkt er udefinert.
    Polyline(&'a Expr),
    /// `NLøsODE(y' = f(x, y); x0, y0, x1)`: løsningen gjennom startpunktet, regnet ut numerisk.
    Ode(&'a Expr),
}

/// Stedskommandoen med dette navnet som tar så mange argumenter, om brukeren ikke har gitt navnet
/// til noe annet.
fn claimed(state: &State, name: &str, args: &[Expr]) -> Option<PathOp> {
    let row = commands::find(Owner::Path, name)?;
    let Command::Path(op) = row.op else { return None };
    (row.arity.accepts(args.len()) && !StateLookup(state).defines(name)).then_some(op)
}

/// Kilden uttrykket er, om det er et kall av en stedskommando som lager et sted.
fn source<'a>(state: &State, expr: &'a Expr) -> Option<Source<'a>> {
    let Expr::Call { name, args } = expr else { return None };
    if crate::ode::ends(state, expr) {
        return Some(Source::Ode(expr));
    }
    match (claimed(state, name, args)?, args.as_slice()) {
        (op @ (PathOp::Histogram | PathOp::BoxPlot), _) => Some(Source::Plot(op, args)),
        (PathOp::Polyline, [list]) => Some(Source::Polyline(list)),
        _ => None,
    }
}

/// Er navnet kommandoen `Verdi`? Den regnes som en målefunksjon: også den symbolske motoren henter
/// verdien som et tall fra konstruksjonen.
pub(crate) fn is_value_command(name: &str) -> bool {
    commands::find(Owner::Path, name).is_some_and(|row| row.op == Command::Path(PathOp::ValueAt))
}

/// Er det andre argumentet til `Histogram` en liste (grenser eller frekvenser), ikke et antall
/// klasser?
fn listed_second(state: &State, arg: &Expr) -> bool {
    lists::is_list(arg, &StateLookup(state))
}

fn invalid(message: Message) -> GeoError {
    GeoError::InvalidExpression(message)
}

/// Hvordan to lister i `Histogram(a; b)` leses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reading {
    /// `a` er rådata og `b` klassegrensene.
    Raw,
    /// `a` er klassegrensene og `b` én frekvens per klasse.
    Grouped,
}

/// Ordet i det tredje argumentet som sier hvordan listene leses: `rådata` (`data`) eller
/// `frekvenser` (`frekvensar`, `frequencies`). Ordet er et ord og ikke et tall, så det leses likt
/// uansett hva brukeren har kalt objektene sine (PLs valg 2026-12-16; `frekvenser` er forslag fra
/// geo-sporet, så feilmeldingen kan vise begge skrivemåtene).
const READING_WORDS: [(&str, Reading); 5] = [
    (HISTOGRAM_RAW, Reading::Raw),
    ("data", Reading::Raw),
    (HISTOGRAM_FREQUENCIES, Reading::Grouped),
    ("frekvensar", Reading::Grouped),
    ("frequencies", Reading::Grouped),
];

/// Ordet i `Histogram(data; grenser, rådata)` som sier at den første listen er rådata.
const HISTOGRAM_RAW: &str = "rådata";

/// Ordet i `Histogram(grenser; frekvenser, frekvenser)` som sier at den andre listen er
/// frekvenser. Kopien fra regnearket skriver det, så den aldri blir tvetydig.
pub const HISTOGRAM_FREQUENCIES: &str = "frekvenser";

/// Ordene i [`READING_WORDS`]; tolkeren skal lese dem som ett navn, ikke som et produkt.
pub(crate) fn reading_words() -> impl Iterator<Item = &'static str> {
    READING_WORDS.iter().map(|(word, _)| *word)
}

fn reading_word(arg: &Expr) -> Option<Reading> {
    let Expr::Symbol(word) = arg else { return None };
    READING_WORDS.iter().find(|(w, _)| *w == word.as_str()).map(|(_, r)| *r)
}

/// `Histogram(a; b, ord)` uten ordet, om uttrykket er et slikt kall; ordet er ikke et navn som
/// skal finnes blant objektene eller bli en glider.
pub(crate) fn without_reading_word(expr: &Expr) -> Option<Expr> {
    let Expr::Call { name, args } = expr else { return None };
    let [a, b, word] = args.as_slice() else { return None };
    (commands::find(Owner::Path, name).is_some_and(|r| r.op == Command::Path(PathOp::Histogram))
        && reading_word(word).is_some())
    .then(|| Expr::call(name.clone(), vec![a.clone(), b.clone()]))
}

/// Uttrykket med lesningsordet tatt ut av hvert `Histogram`-kall. Grafikken legger inn `rådata`
/// når eleven valgte rådata uten ord, så en CAS-rad uten ordet sammenlignes med objektet uten det.
pub fn without_reading_words(expr: &Expr) -> Expr {
    match without_reading_word(expr) {
        Some(call) => call,
        None => expr.map_children(without_reading_words),
    }
}

/// Hvorfor to lister ikke kan bli et histogram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refusal {
    /// Begge lesningene går; brukeren må si hvilken (PLs valg: aldri gjett).
    Ambiguous,
    /// Rådata med verdier utenfor klassegrensene; de ville falt bort uten at det synes.
    Outside,
    /// Grupperte data med grenser som ikke stiger eller en negativ frekvens.
    GroupedValues,
    /// Ingen av formene passer.
    Forms,
}

/// Lesningen av `Histogram(a; b)` eller `Histogram(a; b, ord)` med tallene `a` og `b`.
///
/// Uten ord leses listene som rådata når bare den lesningen går (lengdene passer ikke
/// grupperingsformen, eller `a` stiger ikke), og som grupperte data når bare den går (`b` stiger
/// ikke, eller noen tall i `a` ligger utenfor grensene `b`). Går begge, gis en feil som viser
/// begge skrivemåtene (PLs valg 2026-12-16). Rådata utenfor grensene er en lesning som ikke går,
/// ikke en tredje mulighet (geo-sporets valg).
fn reading(a: &[f64], b: &[f64], word: Option<Reading>) -> Result<Reading, Refusal> {
    let shaped = a.len() == b.len() + 1 && !b.is_empty();
    let grouped = shaped && setika_num::grouped_heights(a, b).is_some();
    // Rådata går bare når grensene stiger og alle verdiene ligger innenfor dem; ellers ville noen
    // verdier falt bort uten at det synes.
    let bins = setika_num::histogram(a, b);
    let raw =
        bins.as_ref().is_some_and(|bins| bins.iter().map(|b| b.count).sum::<usize>() == a.len());
    let refusal = |reading: Reading| match reading {
        Reading::Grouped if shaped => Refusal::GroupedValues,
        Reading::Raw if bins.is_some() => Refusal::Outside,
        _ => Refusal::Forms,
    };
    match word {
        Some(Reading::Grouped) | None if grouped => match (word, raw) {
            (None, true) => Err(Refusal::Ambiguous),
            _ => Ok(Reading::Grouped),
        },
        Some(Reading::Raw) | None if raw => Ok(Reading::Raw),
        Some(w) => Err(refusal(w)),
        None if shaped => Err(Refusal::GroupedValues),
        None => Err(refusal(Reading::Raw)),
    }
}

/// Tallene i en liste slik de står nå.
fn numbers_of(state: &State, list: &Expr) -> Option<Vec<f64>> {
    let src = lists::Objects(state);
    lists::numbers(&src, &lists::items(&src, list).ok()?).ok()
}

/// `Histogram(a; b)` eller `Histogram(a; b, ord)` ved ny inntasting. Lister som ikke kan bli et
/// histogram med tallene slik de står nå, avvises: to lister som kan leses på to måter, rådata
/// utenfor grensene, grenser som ikke stiger, negative frekvenser (L4-C-5) eller lister som ikke
/// passer noen form. Et histogram uten ord leses siden som grupperte data, som før E24; velges
/// rådata uten ord, legges `rådata` inn i definisjonen. Slik står lesningen fast når en glider
/// eller en liste senere endrer tallene eller lengden (G1, P1): passer listene ikke lenger, er
/// histogrammet udefinert. Gruppert inntasting står som skrevet, så en CAS-rad følger objektet.
pub(crate) fn histogram_input(state: &State, mut expr: Expr) -> Result<Expr, GeoError> {
    let call = match &mut expr {
        Expr::Assign { params: None, pieces, .. } if pieces.len() == 1 => &mut pieces[0].value,
        other => other,
    };
    let Expr::Call { name, args } = call else { return Ok(expr) };
    if !commands::find(Owner::Path, name).is_some_and(|r| r.op == Command::Path(PathOp::Histogram))
    {
        return Ok(expr);
    }
    let (first, second, word) = match args.as_slice() {
        [a, b] if listed_second(state, b) => (a, b, None),
        [a, b, w] => (a, b, Some(reading_word(w).ok_or_else(|| invalid(msg!("histogram.forms")))?)),
        _ => return Ok(expr),
    };
    let (Some(a), Some(b)) = (numbers_of(state, first), numbers_of(state, second)) else {
        return Ok(expr);
    };
    match reading(&a, &b, word) {
        Ok(chosen) => {
            if word.is_none() && chosen == Reading::Raw {
                args.push(Expr::symbol(HISTOGRAM_RAW));
            }
            Ok(expr)
        }
        Err(Refusal::Ambiguous) => {
            let (a, b) = (setika_expr::to_text(first), setika_expr::to_text(second));
            Err(invalid(msg!("geo.histogramAmbiguous", data = a, other = b)))
        }
        Err(Refusal::Outside) => {
            let low = b.first().copied().unwrap_or_default();
            let high = b.last().copied().unwrap_or_default();
            Err(invalid(msg!("geo.histogramOutside", low = low, high = high)))
        }
        Err(Refusal::GroupedValues) => Err(invalid(msg!("histogram.groupedValues"))),
        Err(Refusal::Forms) => Err(invalid(msg!("histogram.forms"))),
    }
}

impl Source<'_> {
    fn check(&self, state: &State, parents: &mut BTreeSet<ObjectId>) -> Result<(), GeoError> {
        match self {
            Source::Plot(_, args) => {
                lists::check_list(state, &args[0], parents)?;
                // `Histogram(a; b)` og `Histogram(a; b, ord)`: to lister, lest som rådata og
                // klassegrenser eller som klassegrenser og frekvenser (se [`reading`]).
                if let Some(second) = args.get(1).filter(|a| listed_second(state, a)) {
                    lists::check_list(state, second, parents)?;
                    if args.get(2).is_some_and(|w| reading_word(w).is_none()) {
                        return Err(invalid(msg!("histogram.forms")));
                    }
                    return Ok(());
                }
                if args.len() == 3 {
                    return Err(invalid(msg!("histogram.forms")));
                }
                if let Some(n) = args.get(1) {
                    expression::walk(state, n, &[], parents)?;
                }
                Ok(())
            }
            // Samme sjekk som for kurven; bare typen er en annen.
            Source::Ode(expr) => {
                parents.extend(crate::ode::check(state, expr)?.parents);
                Ok(())
            }
            Source::Polyline(list) => {
                lists::check_list(state, list, parents)?;
                // Bare punkter: tall og blandede lister kan ikke bli en kurve.
                match lists::item_kind(state, list, None, 0) {
                    ObjectKind::Point => Ok(()),
                    _ => Err(invalid(msg!("locus.needsPoints"))),
                }
            }
        }
    }

    /// Grenene av punkter; `None` når kilden ikke har noen verdi nå.
    /// `level` er boksplottets plass blant boksplottene (se [`box_plot_level`]); de andre kildene
    /// bruker den ikke.
    fn lines(&self, state: &State, effort: Effort, level: usize) -> Option<Lines> {
        match self {
            Source::Plot(op, args) => {
                let src = lists::Objects(state);
                let data = lists::numbers(&src, &lists::items(&src, &args[0]).ok()?).ok()?;
                let p = Point2::new;
                if *op == PathOp::BoxPlot {
                    let q = setika_num::quartiles(&data)?;
                    // Midt i høyde 1, 3, 5 …: én boks og ett tomt felt per boksplott.
                    let mid = 1. + 2. * level as f64;
                    let (low, high) = (mid - 0.5, mid + 0.5);
                    let bar = |x| vec![p(x, low), p(x, high)];
                    return Some(vec![
                        bar(q.min),
                        bar(q.max),
                        bar(q.median),
                        vec![p(q.min, mid), p(q.q1, mid)],
                        vec![p(q.q3, mid), p(q.max, mid)],
                        vec![
                            p(q.q1, low),
                            p(q.q3, low),
                            p(q.q3, high),
                            p(q.q1, high),
                            p(q.q1, low),
                        ],
                    ]);
                }
                if let Some(second) = args.get(1).filter(|a| listed_second(state, a)) {
                    let other = numbers_of(state, second)?;
                    let word = match args.get(2) {
                        Some(w) => reading_word(w)?,
                        None => Reading::Grouped,
                    };
                    let (edges, heights) = match reading(&data, &other, Some(word)).ok()? {
                        Reading::Grouped => {
                            let heights = setika_num::grouped_heights(&data, &other)?;
                            (data, heights)
                        }
                        Reading::Raw => {
                            let counts: Vec<f64> = setika_num::histogram(&data, &other)?
                                .iter()
                                .map(|b| b.count as f64)
                                .collect();
                            let heights = setika_num::grouped_heights(&other, &counts)?;
                            (other, heights)
                        }
                    };
                    return Some(
                        edges
                            .windows(2)
                            .zip(heights)
                            .map(|(w, h)| {
                                vec![p(w[0], 0.), p(w[0], h), p(w[1], h), p(w[1], 0.), p(w[0], 0.)]
                            })
                            .collect(),
                    );
                }
                let n = match args.get(1) {
                    Some(e) => eval_f64(e, &GeoEnv::new(state)).ok()?,
                    None => (data.len() as f64).sqrt().ceil(),
                };
                if !(1.0..=1000.0).contains(&n) || n.fract() != 0.0 {
                    return None;
                }
                Some(
                    setika_num::histogram_equal_width(&data, n as usize)?
                        .iter()
                        .map(|b| {
                            let h = b.count as f64;
                            vec![
                                p(b.start, 0.),
                                p(b.start, h),
                                p(b.end, h),
                                p(b.end, 0.),
                                p(b.start, 0.),
                            ]
                        })
                        .collect(),
                )
            }
            Source::Ode(expr) => crate::ode::path(state, expr, effort),
            Source::Polyline(list) => {
                let items = lists::items(&lists::Objects(state), list).ok()?;
                let mut branches = Vec::new();
                let mut current = Vec::new();
                for item in &items {
                    match lists::item_value(state, item) {
                        GeoValue::Point(p) => current.push(p),
                        // Et udefinert punkt deler kurven.
                        _ if !current.is_empty() => branches.push(std::mem::take(&mut current)),
                        _ => {}
                    }
                }
                if !current.is_empty() {
                    branches.push(current);
                }
                (!branches.is_empty()).then_some(branches)
            }
        }
    }
}

/// Typesjekk av et uttrykk som er en stedskilde; `None` for alt annet.
pub(crate) fn check(state: &State, expr: &Expr) -> Option<Result<Checked, GeoError>> {
    let source = source(state, expr)?;
    let mut parents = BTreeSet::new();
    Some(
        source
            .check(state, &mut parents)
            .map(|()| Checked { kind: ObjectKind::Locus, parents: parents.into_iter().collect() }),
    )
}

/// Verdien av et stedsuttrykk: `None` når uttrykket ikke er en kilde, `Some(Undefined)` når det er
/// det, men ikke har en verdi nå.
pub(crate) fn value(state: &State, expr: &Expr) -> Option<GeoValue> {
    let source = source(state, expr)?;
    Some(source.lines(state, effort(state), 0).map_or(GeoValue::Undefined, GeoValue::Locus))
}

/// Verdien av boksplottet `object`, tegnet i høyden etter plassen sin (se [`box_plot_level`]).
pub(crate) fn box_plot_value(state: &State, object: &crate::GeoObject) -> Option<GeoValue> {
    let source = source(state, object.effective_expr()?)?;
    let level = box_plot_level(state, object.id);
    Some(source.lines(state, effort(state), level).map_or(GeoValue::Undefined, GeoValue::Locus))
}

/// Er objektet et boksplott (`Boksplott(liste)` som sted)?
pub(crate) fn is_box_plot(state: &State, object: &crate::GeoObject) -> bool {
    object.kind == ObjectKind::Locus
        && object
            .definition
            .expr()
            .and_then(|e| source(state, e))
            .is_some_and(|s| matches!(s, Source::Plot(PathOp::BoxPlot, _)))
}

/// Boksplottene i konstruksjonsrekkefølge (etter id). Skjulte boksplott teller med, så et
/// boksplott ikke flytter seg når et annet skjules.
fn box_plots(state: &State) -> Vec<ObjectId> {
    state.objects.values().filter(|o| is_box_plot(state, o)).map(|o| o.id).collect()
}

/// Plassen til boksplottet `id` blant boksplottene: det første tegnes nederst, det neste over
/// det, og så videre (#73). Ingen egen lagret høyde: slettes et, flytter de over seg ned.
fn box_plot_level(state: &State, id: ObjectId) -> usize {
    state.objects.values().take_while(|o| o.id < id).filter(|o| is_box_plot(state, o)).count()
}

/// Regn ut på nytt boksplottene som har fått en annen plass enn i `before` (et boksplott under er
/// slettet eller definert om), og med `before = None` alle.
pub(crate) fn restack(before: Option<&State>, state: &mut State) {
    let old = before.map(box_plots);
    let moved: Vec<ObjectId> = box_plots(state)
        .into_iter()
        .enumerate()
        .filter(|(level, id)| {
            old.as_ref().is_none_or(|old| old.iter().position(|o| o == id) != Some(*level))
        })
        .map(|(_, id)| id)
        .collect();
    if !moved.is_empty() {
        state.recompute(&moved);
    }
}

/// Hvor nøye en kilde regnes ut for objektet selv: grovt under en bevegelse (objektet merkes da
/// ventende av [`refresh`]), ellers fint.
fn effort(state: &State) -> Effort {
    if state.deferred.active.is_some() { Effort::Coarse } else { Effort::Fine }
}

/// Merker et sted fra en numerisk differensiallikning ventende mens en bevegelse pågår, og gjør
/// det ikke ventende ellers. Kalles etter at verdien er regnet ut (`State::refresh`); den grove
/// kurven byttes mot den fine når bevegelsen slippes (`catch_up` regner ut de ventende).
pub(crate) fn mark_pending(state: &mut State, id: ObjectId) {
    let numeric = state.objects.get(&id).is_some_and(|o| {
        o.kind == ObjectKind::Locus
            && o.definition.expr().is_some_and(|e| crate::ode::ends(state, e))
    });
    if !numeric {
        return;
    }
    if state.deferred.active.is_some() {
        state.deferred.pending.insert(id);
    } else {
        state.deferred.pending.remove(&id);
    }
}

// Steder som argumenter.

/// Står uttrykket for et sted: navnet på et, eller en kilde skrevet rett inn?
pub(crate) fn is_locus(state: &State, expr: &Expr) -> bool {
    match expr {
        Expr::Symbol(name) => state.by_name(name).is_ok_and(|o| o.kind == ObjectKind::Locus),
        other => source(state, other).is_some(),
    }
}

/// Sjekk et argument som skal være et sted, og samle foreldrene.
pub(crate) fn check_locus(
    state: &State,
    arg: &Expr,
    parents: &mut BTreeSet<ObjectId>,
) -> Result<(), GeoError> {
    match arg {
        Expr::Symbol(name) => {
            let object = state.by_name(name)?;
            if object.kind != ObjectKind::Locus {
                return Err(GeoError::WrongType { name: name.clone(), found: object.kind });
            }
            parents.insert(object.id);
            Ok(())
        }
        other => match source(state, other) {
            Some(source) => source.check(state, parents),
            None => Err(invalid(msg!("locus.required"))),
        },
    }
}

/// Grenene av punkter i stedet uttrykket står for. Lånt fra objektet når det er et navn.
pub(crate) fn lines<'a>(state: &'a State, arg: &Expr) -> Option<Cow<'a, [Vec<Point2>]>> {
    match arg {
        Expr::Symbol(name) => match &state.by_name(name).ok()?.value {
            GeoValue::Locus(lines) => Some(Cow::Borrowed(lines)),
            _ => None,
        },
        // Skrevet rett inn som argument: alltid fint, så det som leser det ikke blir stående grovt.
        other => source(state, other)?.lines(state, Effort::Fine, 0).map(Cow::Owned),
    }
}

// `Verdi(sted, x)`.

/// Gjennomgang av `Verdi(sted, x)` i et tallutrykk. `true` når uttrykket er kallet.
pub(crate) fn walk(
    state: &State,
    expr: &Expr,
    bound: &[String],
    parents: &mut BTreeSet<ObjectId>,
) -> Result<bool, GeoError> {
    let Expr::Call { name, args } = expr else { return Ok(false) };
    if claimed(state, name, args) != Some(PathOp::ValueAt) {
        return Ok(false);
    }
    if let Expr::Symbol(s) = &args[0]
        && bound.contains(s)
    {
        return Err(invalid(msg!("geo.boundVariable", name = name, variable = s)));
    }
    check_locus(state, &args[0], parents)?;
    expression::walk(state, &args[1], bound, parents)?;
    Ok(true)
}

/// Verdien av `Verdi(sted, x)`; udefinert (NaN) når stedet ikke er en graf eller ikke har noen
/// punkter ved `x`.
pub(crate) fn call_value(
    env: &GeoEnv<'_>,
    name: &str,
    args: &[Expr],
) -> Option<Result<f64, EvalError>> {
    let state = env.state();
    if claimed(state, name, args) != Some(PathOp::ValueAt) {
        return None;
    }
    let x = match eval_f64(&vectors::scalar(state, &args[1]), env) {
        Ok(x) => x,
        Err(e) => return Some(Err(e)),
    };
    let found = lines(state, &args[0]).and_then(|lines| polyline::value_at(&lines, x).ok());
    Some(Ok(found.unwrap_or(f64::NAN)))
}

/// Hvorfor en `Verdi(…)` i uttrykket er udefinert nå: stedet er ikke en graf, eller har ingen
/// punkter ved `x`. Brukes bare når noe skrives inn eller endres; en fil som åpnes får udefinert
/// verdi i stedet, siden et sted kan ha blitt dratt til en kurve som ikke er en graf.
pub(crate) fn undefined_reason(state: &State, expr: &Expr) -> Option<Message> {
    if let Expr::Call { name, args } = expr
        && claimed(state, name, args) == Some(PathOp::ValueAt)
    {
        let x = eval_f64(&vectors::scalar(state, &args[1]), &GeoEnv::new(state)).ok()?;
        let lines = lines(state, &args[0])?;
        return match polyline::value_at(&lines, x) {
            Ok(_) => None,
            Err(ValueError::NotGraph) => Some(msg!("locus.notGraph")),
            Err(ValueError::NoValue) => Some(msg!("locus.noValue", x = x.to_string())),
        };
    }
    expr.children().into_iter().find_map(|child| undefined_reason(state, child))
}

// `Punkter(sted)`.

/// Punktene til et sted, alle grener etter hverandre, som uttrykk. `None` når argumentet ikke er
/// et sted (da er det en liste).
pub(crate) fn point_items(state: &State, arg: &Expr) -> Option<Result<Vec<Expr>, Message>> {
    if !is_locus(state, arg) {
        return None;
    }
    Some(match lines(state, arg) {
        None => Err(msg!("locus.undefined")),
        Some(lines) => tuples(&lines),
    })
}

/// Punktene alle grenene som tallpar, etter hverandre.
fn tuples(lines: &[Vec<Point2>]) -> Result<Vec<Expr>, Message> {
    let number = crate::symbolic::number;
    lines
        .iter()
        .flatten()
        .filter(|p| p.is_finite())
        .map(|p| Ok(Expr::Tuple(vec![number(p.x)?, number(p.y)?])))
        .collect()
}

/// Et sted slik den symbolske motoren ser det: listen av punktene (`RegLin(Punkter(sted))`).
pub(crate) fn point_list(value: &GeoValue) -> Option<Expr> {
    match value {
        GeoValue::Locus(lines) => tuples(lines).ok().map(Expr::List),
        _ => None,
    }
}

/// Navn i et kall som står der et sted skal stå: de blir aldri glidere.
pub(crate) fn never_sliders(expr: &Expr, out: &mut BTreeSet<String>) {
    if let Expr::Call { name, args } = expr
        && let Some(row) = commands::find(Owner::Path, name)
        && row.arity.accepts(args.len())
        && let Some(Expr::Symbol(s)) = args.first()
    {
        out.insert(s.clone());
    }
    for child in expr.children() {
        never_sliders(child, out);
    }
}
