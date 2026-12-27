//! Søket etter nullpunkter, ekstremalpunkter og skjæringer. Det er `setika-cas` som eier
//! matematikken: geometrien stiller samme spørsmål som CAS-visningen (`Nullpunkt(f)`,
//! `Ekstremalpunkt(f)`), og får svaret som tall, sammen med om det er tilnærmet og om søket så alt.

use setika_cas::{GraphPoints, Wanted, Where};
use setika_expr::commands::{self, CasOp, Op};
use setika_expr::{Expr, Message, msg};

use crate::angles;
use crate::construction::State;
use crate::memo;
use crate::symbolic::{self, StateLookup};

/// Intervallet til et søk uten valgte grenser.
pub const WHOLE_LINE: (f64, f64) = (f64::NEG_INFINITY, f64::INFINITY);

pub(crate) fn is_whole(from: f64, to: f64) -> bool {
    (from, to) == WHOLE_LINE
}

/// Punktene motoren finner for `target` (navnet på en funksjon, så definisjonsmengden følger med,
/// eller et uttrykk i `x`), husket til noe svaret bygger på endres. `None` når motoren ikke kan
/// svare i det hele tallinja. Kan ikke svaret gis for hele tallinja og funksjonen har ingen
/// definisjonsmengde, letes det i utsnittet ([`State::view`]), og det svaret huskes for seg: å
/// panorere gir ikke et nytt forsøk på å løse likningen eksakt. Har likningen en generell løsning
/// med heltallsparameter (`sin(x) = 0`), er punktene eksakte, og utsnittet velger bare hvilke av
/// dem som vises; numerisk søk i utsnittet er for likninger uten eksakt form.
pub(crate) fn points(
    state: &State,
    wanted: Wanted,
    target: Expr,
    range: Option<(f64, f64)>,
) -> Option<GraphPoints> {
    let at = range.map_or(Where::Whole, |(a, b)| Where::Range(a, b));
    let found = ask(state, wanted, &target, at)?;
    match state.view {
        // En generell løsning er løst én gang og husket; utsnittet velger bare hvilke av punktene
        // som vises. Panorering setter inn andre heltall uten å løse likningen på nytt.
        // Ingen av dem i utsnittet er ikke det samme som ingen i det hele tatt (E34 (4)): svaret
        // gjelder bare utsnittet.
        Some(view) if !found.families.is_empty() => {
            let mut shown = found.in_view(view);
            if shown.points.is_empty() {
                shown.searched = Some(view);
            }
            Some(shown)
        }
        Some((a, b)) if found.needs_view => ask(state, wanted, &target, Where::View(a, b)),
        _ => Some(found),
    }
}

/// Skjøtepunktene i en delt forskrift `target`, med feilen som et uferdig svar (`None`): en skjøt
/// motoren ikke kan avgjøre, skal ikke se ut som et svar uten punktet.
pub(crate) fn seams(
    state: &State,
    wanted: Wanted,
    target: Expr,
    range: Option<(f64, f64)>,
) -> Option<GraphPoints> {
    let at = range.map_or(Where::Whole, |(a, b)| Where::Range(a, b));
    answer(state, wanted, &target, at).ok()
}

fn ask(state: &State, wanted: Wanted, target: &Expr, at: Where) -> Option<GraphPoints> {
    match answer(state, wanted, target, at) {
        Ok(found) => Some(found),
        // For stort er et uferdig svar; andre feil betyr at det ikke finnes noe å søke etter.
        Err(m) if is_too_large(&m) => None,
        Err(_) => Some(GraphPoints { complete: true, ..GraphPoints::default() }),
    }
}

/// Nullpunktene motoren finner for uttrykket `target` i `x` på hele tallinja, med feilen
/// (også «for stort») som `Err`: et `Ok` med en tom, fullstendig og eksakt liste sier at det ikke
/// finnes noen, en feil sier ingenting. Husket som [`points`].
pub(crate) fn roots_or_error(state: &State, target: &Expr) -> Result<GraphPoints, Message> {
    answer(state, Wanted::Roots, target, Where::Whole)
}

fn answer(state: &State, wanted: Wanted, target: &Expr, at: Where) -> Result<GraphPoints, Message> {
    let command = match wanted {
        Wanted::Roots => CasOp::Roots,
        Wanted::Extrema => CasOp::Extremum,
        Wanted::Terraces => CasOp::StationaryInflection,
        Wanted::Inflections => CasOp::Inflection,
    };
    let ask = Expr::call(commands::norwegian(Op::Cas(command)), vec![target.clone()]);
    let lookup = StateLookup(state);
    let key = format!("{}|{at:?}", memo::key(&ask, &lookup, state.degrees));
    memo::get_points(&key).unwrap_or_else(|| {
        let start = web_time::Instant::now();
        let ready = if state.degrees { angles::radian_form(&ask) } else { ask };
        let answer = symbolic::graph_points(&ready, &lookup, at);
        memo::put_points(key, &answer, start.elapsed());
        answer
    })
}

fn is_too_large(m: &Message) -> bool {
    m.code == msg!("cas.tooLarge").code
}
