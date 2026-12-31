//! Arbeids- og størrelsesbudsjett for ett kall inn i motoren.
//!
//! De dyre løkkene melder forbruk med [`charge`]. Når budsjettet er brukt opp, svarer de
//! tidlig, og [`run`] erstatter hele resultatet med [`CasError::TooLarge`]. Et halvferdig svar
//! slipper dermed aldri ut, selv om en indre feil blir svelget underveis.

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};
static CANCELLED: AtomicU64 = AtomicU64::new(0);
thread_local! {static REQUEST:Cell<u64>=const{Cell::new(0)};}
/// En selvstendig utregning kan bare flyttes når den ikke arver en
/// avbrytbar jobb, et pågående budsjett eller en lokal søkegrense.
pub fn independent_calculations_allowed() -> bool {
    REQUEST.get() == 0 && STATE.get().is_none() && LIMIT.get().is_none() && !BEST_EFFORT.get()
}

/// Avbryt den angitte regnejobben på motortråden.
pub fn cancel_calculation(id: u64) {
    CANCELLED.store(id, Ordering::Release);
}
fn cancelled() -> bool {
    let id = REQUEST.get();
    id != 0 && cancelled_request() == id
}

/// I nettleseren (WebAssembly) går motoren i en Web Worker uten tråder, så ingen kan skrive i
/// `CANCELLED` mens den regner. Der spør den i stedet `probe`, som leser jobben siden har avbrutt
/// fra en SharedArrayBuffer (`setika-web`).
#[cfg(target_arch = "wasm32")]
static PROBE: std::sync::OnceLock<fn() -> u64> = std::sync::OnceLock::new();

/// Bruk `probe` til å se hvilken jobb som er avbrutt (bare i nettleseren).
#[cfg(target_arch = "wasm32")]
pub fn set_cancel_probe(probe: fn() -> u64) {
    let _ = PROBE.set(probe);
}

fn cancelled_request() -> u64 {
    #[cfg(target_arch = "wasm32")]
    if let Some(probe) = PROBE.get() {
        return probe();
    }
    CANCELLED.load(Ordering::Acquire)
}

/// Spør om avbrudd ved hver [`charge`]: på skrivebordet er det en atomisk lesing. I nettleseren
/// er det et kall ut til JavaScript, så der spørres det bare når tiden kontrolleres.
const CANCEL_EVERY_CHARGE: bool = cfg!(not(target_arch = "wasm32"));
/// Jobbene kommer i rekkefølge på den ene motortråden.
pub fn cancellable<T>(id: u64, job: impl FnOnce() -> T) -> Option<T> {
    struct Guard(u64);
    impl Drop for Guard {
        fn drop(&mut self) {
            REQUEST.set(self.0);
        }
    }
    let _guard = Guard(REQUEST.replace(id));
    if cancelled() {
        return None;
    }
    let value = job();
    (!cancelled()).then_some(value)
}
use std::time::Duration;
use web_time::Instant;

use setika_expr::{BinaryOp, Expr};

use crate::error::{CasError, Result};

/// Arbeidsenheter (omtrent én koeffisientoperasjon på små tall).
const UNITS: u64 = 20_000_000;
/// Sikkerhetsnett i tid, for arbeid som koster mer enn enhetene tilsier.
const TIME: Duration = Duration::from_secs(4);

/// Klokka [`TIME`] og [`with_time_limit`] måles med, også nødbremsen for geometriske steder
/// (`setika-geo`). Eleven venter på veggklokka, så appen,
/// webappen og e2e-serveren bruker den. Under nextest (`NEXTEST=1`, debug-bygg på Unix) måles i
/// stedet CPU-tiden tråden har brukt: på veggklokka gikk grensen ut for svar som tar 2 s
/// alene når maskinen var under last (pre-push mens agenter bygger, 7 s), og testene ble ustabile.
/// CPU-tiden gjelder tråden som spør, så start og slutt må leses på samme tråd.
pub fn clock() -> Duration {
    #[cfg(all(debug_assertions, unix))]
    {
        static UNDER_NEXTEST: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *UNDER_NEXTEST.get_or_init(|| std::env::var_os("NEXTEST").is_some_and(|v| v == "1")) {
            let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
            // SAFETY: `t` er en gyldig, skrivbar timespec, og klokka finnes på macOS og Linux.
            if unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) } == 0 {
                return Duration::new(t.tv_sec as u64, t.tv_nsec as u32);
            }
        }
    }
    static EPOCH: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    EPOCH.get_or_init(Instant::now).elapsed()
}
/// Dypeste uttrykkstre som godtas.
const MAX_DEPTH: usize = 600;
/// Tyngste gren (se [`weight`]) som regnes direkte på kallerens stakk. Motoren er rekursiv, så
/// dypere uttrykk får en egen tråd med stor stakk.
const INLINE_WEIGHT: usize = 100;
const LARGE_STACK: usize = 64 << 20;
/// Flest noder i et uttrykk.
const MAX_NODES: usize = 20_000;

#[derive(Clone, Copy)]
struct State {
    used: u64,
    checked: u64,
    start: Duration,
    limit: Duration,
    exhausted: bool,
}

thread_local! {
    static STATE: Cell<Option<State>> = const { Cell::new(None) };
    /// Kortere tidsgrense enn [`TIME`] for kallene som kjører nå, satt av [`with_time_limit`].
    static LIMIT: Cell<Option<Duration>> = const { Cell::new(None) };
    /// Er svaret avrundet, eller en del av det regnet numerisk? Se [`Approximation`].
    static APPROXIMATED: Cell<Approximation> = const { Cell::new(Approximation::Exact) };
    /// Kunne det numeriske søket ikke se alle løsningene?
    static INCOMPLETE: Cell<bool> = const { Cell::new(false) };
    /// Forbeholdene ved svaret, se [`Caveat`].
    static CAVEAT: Cell<Caveat> = const { Cell::new(Caveat { searched: false, factor_unproven: false }) };
    /// Gir et søk som ikke ser alt, det det fant (merket [`mark_incomplete`]) i stedet for en feil?
    static BEST_EFFORT: Cell<bool> = const { Cell::new(false) };
}

/// Det numeriske søket så ikke alle løsningene (svingninger tettere enn oppløsningen).
pub(crate) fn mark_incomplete() {
    INCOMPLETE.with(|f| f.set(true));
}

/// Les merket og nullstill det.
pub(crate) fn take_incomplete() -> bool {
    INCOMPLETE.with(|f| f.replace(false))
}

/// Forbehold ved et svar som ellers er riktig: motoren kan ikke vise at det er hele svaret. Ulikt
/// [`mark_incomplete`], der søket selv vet at det så for lite, er dette svar søket står for, men
/// som ikke er bevist fullstendige (E20a, E20b).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Caveat {
    /// Røtter, punkter eller grenser kommer fra et numerisk søk på et rutenett: en rot uten
    /// fortegnsskifte eller en smal topp mellom prøvepunktene kan mangle. Polynomer og eksakte
    /// løsninger merkes ikke; der er lista bevist komplett.
    pub searched: bool,
    /// `Faktoriser` ga opp uten å vise at faktorene som står, ikke kan deles videre.
    pub factor_unproven: bool,
}

impl Caveat {
    pub(crate) fn or(self, other: Caveat) -> Caveat {
        Caveat {
            searched: self.searched || other.searched,
            factor_unproven: self.factor_unproven || other.factor_unproven,
        }
    }
}

/// Røttene i svaret er funnet ved søk, se [`Caveat::searched`].
pub(crate) fn mark_searched() {
    CAVEAT.with(|f| f.set(f.get().or(Caveat { searched: true, ..Caveat::default() })));
}

/// Faktoriseringen ga opp, se [`Caveat::factor_unproven`].
pub(crate) fn mark_factor_unproven() {
    CAVEAT.with(|f| f.set(f.get().or(Caveat { factor_unproven: true, ..Caveat::default() })));
}

/// Les forbeholdene.
pub(crate) fn peek_caveat() -> Caveat {
    CAVEAT.with(Cell::get)
}

/// Sett forbeholdene, brukt av kallere som husker et svar.
pub(crate) fn set_caveat(value: Caveat) {
    CAVEAT.with(|f| f.set(value));
}

/// Kjør `probe` uten at forbeholdene den setter, blir med i svaret: for søk som bare avgjør noe
/// underveis og ikke gir røttene videre.
pub(crate) fn unmarked<T>(probe: impl FnOnce() -> T) -> T {
    let before = peek_caveat();
    let out = probe();
    set_caveat(before);
    out
}

/// Svaret fra `job`, og om lista i det kom fra et søk. Forbeholdet blir med i svaret som ellers.
pub(crate) fn searching<T>(job: impl FnOnce() -> T) -> (T, bool) {
    let before = peek_caveat();
    set_caveat(Caveat::default());
    let out = job();
    let own = peek_caveat();
    set_caveat(before.or(own));
    (out, own.searched)
}

/// Gir søkene det de fant selv om de ikke ser alt, mens `job` kjører. For grafen, som viser punktene
/// og sier fra, i stedet for å gi en feil. Kommandoene gir fortsatt feilen.
pub(crate) fn best_effort<T>(job: impl FnOnce() -> T) -> T {
    let before = BEST_EFFORT.with(|f| f.replace(true));
    let out = job();
    BEST_EFFORT.with(|f| f.set(before));
    out
}

pub(crate) fn is_best_effort() -> bool {
    BEST_EFFORT.with(Cell::get)
}

/// Hvor langt svaret er fra eksakt. Nivåene er ordnet: det sterkeste merket gjelder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Approximation {
    /// Eksakt.
    #[default]
    Exact,
    /// Et tall er avrundet til sifrene som ble bedt om (`Numerisk(1/3; 15)`): svaret er ikke
    /// eksakt, men sifrene står som de ble bedt om og rundes ikke av på nytt (rettingsrunde 1).
    Rounded,
    /// Motoren falt tilbake til numerikk midt i regningen (et integral uten elementær
    /// antiderivert); svaret er bare tilnærmet.
    Numeric,
}

/// Motoren falt tilbake til numerikk midt i regningen; svaret er derfor bare tilnærmet.
pub(crate) fn mark_approximated() {
    raise_approximated(Approximation::Numeric);
}

/// Et tall er avrundet til sifrene som ble bedt om (`Numerisk`).
pub(crate) fn mark_rounded() {
    raise_approximated(Approximation::Rounded);
}

/// Sett merket til minst `level`.
pub(crate) fn raise_approximated(level: Approximation) {
    APPROXIMATED.with(|f| f.set(f.get().max(level)));
}

/// Les merket.
pub(crate) fn peek_approximated() -> Approximation {
    APPROXIMATED.with(Cell::get)
}

/// Les merket og nullstill det.
pub(crate) fn take_approximated() -> Approximation {
    APPROXIMATED.with(|f| f.replace(Approximation::Exact))
}

/// Sett merket, brukt av kallere som husker et svar.
pub(crate) fn set_approximated(value: Approximation) {
    APPROXIMATED.with(|f| f.set(value));
}

/// Kjør `job` med en kortere tidsgrense enn vanlig for hvert kall inn i motoren. Brukes til oppslag
/// som bare pynter på visningen: tar de lang tid, kastes svaret og kallet gir [`CasError::TooLarge`].
pub fn with_time_limit<T>(limit: Duration, job: impl FnOnce() -> T) -> T {
    /// Setter grensen tilbake, også når `job` går i panic.
    struct Restore(Option<Duration>);
    impl Drop for Restore {
        fn drop(&mut self) {
            LIMIT.with(|l| l.set(self.0));
        }
    }
    let before = LIMIT.with(Cell::get);
    // Nøstede grenser: den korteste gjelder.
    let _restore = Restore(before);
    LIMIT.with(|l| l.set(Some(before.map_or(limit, |b| b.min(limit)))));
    job()
}

/// Grensen [`with_time_limit`] har satt for kallene som kjører nå. Med kortere tid kan motoren gi
/// opp der den ellers hadde svart, så en feil som huskes, gjelder bare for samme grense.
pub fn time_limit() -> Option<Duration> {
    LIMIT.with(Cell::get)
}

/// Er jobben som kjører nå, avbrutt ([`cancel_calculation`])? Da svarer motoren
/// [`CasError::TooLarge`] på det den ellers hadde regnet ut, så ingenting fra jobben skal huskes.
pub fn calculation_cancelled() -> bool {
    cancelled()
}

/// Kjør `job` utenfor budsjettet som gjelder nå, så et kall inn i motoren i den får et eget (og
/// kanskje kortere, se [`with_time_limit`]). Det ytre budsjettet er urørt når `job` er ferdig, og
/// tiden `job` brukte teller ikke mot det.
pub(crate) fn outside<T>(job: impl FnOnce() -> T) -> T {
    /// Setter det ytre budsjettet tilbake, også når `job` går i panic.
    struct Restore(Option<State>, Duration);
    impl Drop for Restore {
        fn drop(&mut self) {
            let spent = clock().saturating_sub(self.1);
            STATE.with(|cell| {
                cell.set(self.0.map(|s| State { start: s.start + spent, ..s }));
            });
        }
    }
    let _restore = Restore(STATE.with(Cell::take), clock());
    job()
}

/// Meld forbruk. `true` betyr at budsjettet er brukt opp og løkken skal avslutte.
pub(crate) fn charge(units: u64) -> bool {
    STATE.with(|cell| {
        let Some(mut s) = cell.get() else { return false };
        s.used = s.used.saturating_add(units);
        if s.used - s.checked > 200 {
            s.checked = s.used;
            s.exhausted |=
                clock().saturating_sub(s.start) > s.limit || (!CANCEL_EVERY_CHARGE && cancelled());
        }
        s.exhausted |= s.used > UNITS || (CANCEL_EVERY_CHARGE && cancelled());
        cell.set(Some(s));
        s.exhausted
    })
}

#[test]
fn cancel_during_calculation() {
    let id = 999_991;
    let value = cancellable(id, || {
        budgeted(|| {
            assert!(!charge(1));
            std::thread::spawn(move || cancel_calculation(id)).join().unwrap();
            assert!(charge(1));
            Ok(())
        })
    });
    assert!(value.is_none());
    assert_eq!(cancellable(id + 1, || 42), Some(42));
}

/// Avbryt hele kallet: resultatet ville blitt urimelig stort.
pub(crate) fn exhaust() {
    charge(UNITS + 1);
}

pub(crate) fn exhausted() -> bool {
    STATE.with(|cell| cell.get().is_some_and(|s| s.exhausted))
}

/// Omtrent hvor mye stakk ett nivå av denne noden bruker, målt i ledd av en sum.
fn weight(e: &Expr) -> usize {
    match e {
        Expr::Call { .. } | Expr::Binary { op: BinaryOp::Pow, .. } => 4,
        Expr::Binary { op: BinaryOp::Div, .. } => 2,
        _ => 1,
    }
}

/// Er treet lite og grunt nok? Går gjennom det uten rekursjon. Gir vekten til tyngste gren.
fn check(expr: &Expr) -> Result<usize> {
    let mut stack = vec![(expr, 1usize, weight(expr))];
    let mut nodes = 0;
    let mut heaviest = 0;
    while let Some((e, depth, total)) = stack.pop() {
        nodes += 1;
        if depth > MAX_DEPTH || nodes > MAX_NODES {
            return Err(CasError::TooLarge);
        }
        heaviest = heaviest.max(total);
        stack.extend(e.children().into_iter().map(|c| (c, depth + 1, total + weight(c))));
    }
    Ok(heaviest)
}

struct Reset;

impl Drop for Reset {
    fn drop(&mut self) {
        STATE.with(|cell| cell.set(None));
    }
}

/// Kjør ett offentlig kall med vakt for størrelsen på `inputs` og et felles budsjett.
pub(crate) fn run<T: Send>(inputs: &[&Expr], job: impl FnOnce() -> Result<T> + Send) -> Result<T> {
    // Nøstede kall deler budsjettet til det ytterste.
    if STATE.with(|cell| cell.get().is_some()) {
        return job();
    }
    let mut heaviest = 0;
    for e in inputs {
        heaviest = heaviest.max(check(e)?);
    }
    // I nettleseren (WebAssembly) finnes ingen tråder; stakken er satt stor nok ved lenkingen
    // (`.cargo/config.toml`), så alt regnes direkte.
    if heaviest <= INLINE_WEIGHT || cfg!(target_arch = "wasm32") {
        return budgeted(job);
    }
    // Merket hører til tråden; bring det med tilbake fra stakktråden.
    let request = REQUEST.get();
    let effort = is_best_effort();
    let limit = LIMIT.with(Cell::get);
    let (result, approximated, incomplete, caveat) = std::thread::scope(|scope| {
        let thread = std::thread::Builder::new()
            .stack_size(LARGE_STACK)
            .spawn_scoped(scope, || {
                REQUEST.set(request);
                LIMIT.with(|l| l.set(limit));
                let result = best_effort_if(effort, || budgeted(job));
                (result, take_approximated(), take_incomplete(), peek_caveat())
            })
            .map_err(|_| CasError::TooLarge)?;
        Ok::<_, CasError>(thread.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
    })?;
    raise_approximated(approximated);
    set_caveat(peek_caveat().or(caveat));
    if incomplete {
        mark_incomplete();
    }
    result
}

fn best_effort_if<T>(on: bool, job: impl FnOnce() -> T) -> T {
    if on { best_effort(job) } else { job() }
}

fn budgeted<T>(job: impl FnOnce() -> Result<T>) -> Result<T> {
    if cancelled() {
        return Err(CasError::TooLarge);
    }
    let limit = LIMIT.with(Cell::get).map_or(TIME, |l| l.min(TIME));
    let state = State { used: 0, checked: 0, start: clock(), limit, exhausted: false };
    STATE.with(|cell| cell.set(Some(state)));
    let _reset = Reset;
    let result = job();
    if exhausted() { Err(CasError::TooLarge) } else { result }
}

#[cfg(test)]
mod clock_tests {
    use super::*;

    /// Under nextest teller bare tid motortråden regner (`clock`): å vente (som når maskinen er
    /// travel og tråden ikke får kjøre) bruker ikke av budsjettet. Med veggklokka gikk det ut.
    #[test]
    fn waiting_does_not_use_the_budget_under_nextest() {
        if std::env::var_os("NEXTEST").is_none_or(|v| v != "1") || !cfg!(unix) {
            return;
        }
        let result = with_time_limit(Duration::from_millis(50), || {
            budgeted(|| {
                std::thread::sleep(Duration::from_millis(200));
                Ok(charge(1_000))
            })
        });
        assert_eq!(result, Ok(false), "ventetid ble regnet som arbeid");
    }
}
