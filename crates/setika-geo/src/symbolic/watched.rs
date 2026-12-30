//! Kontrollen av tallene en utregning setter inn: `f(-4)` med `f(x) := sqrt(x)^2`, `sqrt(a)^2` med
//! `a := -4` og leddet `k = -3` i `Sum(sqrt(k)^2; k, -3, -1)`. Forenklingen tar bort kravet, så
//! uttrykket må leses når tallet er satt inn og før motoren regner. Evaluatoren noterer det første
//! bruddet her; den som ba om svaret, avgjør om det er en feil (en rad med komplekse tall har svar
//! utenfor de reelle). Uten [`watched`] rundt koster kontrollen ingenting.

use std::cell::RefCell;

use super::*;

thread_local! {
    /// `None`: ingen ser etter. Ellers det første bruddet som er funnet.
    static WATCH: RefCell<Option<Option<Message>>> = const { RefCell::new(None) };
}

/// Det `run` gir, og feilen for det første tallet den satte inn utenfor en definisjonsmengde.
pub fn watched<T>(run: impl FnOnce() -> T) -> (T, Option<Message>) {
    let restore = Restore(WATCH.with(|w| w.replace(Some(None))));
    let out = run();
    let found = WATCH.with(|w| w.borrow_mut().take()).flatten();
    drop(restore);
    (out, found)
}

/// Setter tilbake det en ytre [`watched`] hadde, også når utregningen avbrytes.
struct Restore(Option<Option<Message>>);

impl Drop for Restore {
    fn drop(&mut self) {
        WATCH.with(|w| *w.borrow_mut() = self.0.take());
    }
}

/// Det `run` gir, med bruddene i den for seg: kalleren avgjør med [`found`] om de gjelder.
pub(super) fn aside<T>(run: impl FnOnce() -> T) -> (T, Option<Message>) {
    if active() { watched(run) } else { (run(), None) }
}

pub(super) fn active() -> bool {
    WATCH.with(|w| w.borrow().is_some())
}

fn looking() -> bool {
    WATCH.with(|w| matches!(*w.borrow(), Some(None)))
}

/// Noterer bruddet, hvis det er det første.
pub(super) fn found(message: Option<Message>) {
    if message.is_some() && looking() {
        WATCH.with(|w| *w.borrow_mut() = Some(message));
    }
}

/// Kontrollerer det ytterste i `expr`; delene kontrolleres når de settes inn.
pub(super) fn check_here(expr: &Expr) {
    if looking() {
        found(cas::undefined_here(expr).map(|at| outside_domain(&at)));
    }
}

/// Kontrollerer formelen `body` med tallene `values` satt inn. En liste er ett tall om gangen.
/// Med flere variabler sier feilen hvilken som er utenfor, eller alle når de må leses sammen. En
/// ukjent (`f(-4, t)`) hindrer ikke kontrollen av tallene.
pub(super) fn check_at(body: &Expr, values: &[(String, Expr)]) {
    if !looking() {
        return;
    }
    let check = |values: &[(String, Expr)]| {
        let numbers: Vec<(String, Expr)> =
            values.iter().filter(|(_, v)| v.free_symbols().is_empty()).cloned().collect();
        if numbers.is_empty() {
            return None;
        }
        cas::undefined_part(&substitute(body, values))?;
        let one = cas::undefined_where(body, &numbers, false);
        cas::undefined_message(if one.is_empty() { &numbers } else { &one })
    };
    found(match values {
        [(param, Expr::List(items))] => {
            items.iter().find_map(|i| check(&[(param.clone(), i.clone())]))
        }
        _ => check(values),
    });
}

/// Er feilen at et tall ligger utenfor en definisjonsmengde?
pub(super) fn is_outside(message: &Message) -> bool {
    matches!(message.code.as_ref(), "cas.undefinedAt" | "cas.outsideDomain" | "cas.undefined")
}

/// Feilen for et tall uten reell verdi som ikke er satt inn for en variabel.
pub fn outside_domain(at: &Expr) -> Message {
    msg!("cas.outsideDomain", expr = setika_expr::display_text(at))
}
