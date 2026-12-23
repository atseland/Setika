//! Visningsrekkefølgen til symboler: rekkefølgen de først står i elevens inndata for raden.
//!
//! Bare visning. [`Node`](crate::node::Node) og sammenligning av dem er uendret; `convert` leser
//! rekkefølgen når faktorer og ledd skrives ut. Rekkefølgen er et merke på tråden, som
//! [`budget`](crate::budget)s merker, satt av kalleren rundt ett spørsmål.

use std::cell::RefCell;

use setika_expr::Expr;

thread_local! {
    static ORDER: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static VARIABLES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Koordinatene, som er variabler i hver rad.
const COORDINATES: [&str; 3] = ["x", "y", "z"];

/// Parameterne i en definisjon (`q(x) := …`).
fn parameters(expr: &Expr) -> Vec<String> {
    match expr {
        Expr::Assign { params: Some(params), .. } => params.clone(),
        _ => Vec::new(),
    }
}

/// Symbolene i `expr` i den rekkefølgen de først dukker opp, fra venstre mot høyre.
fn symbols_in_order(expr: &Expr, out: &mut Vec<String>) {
    match expr {
        Expr::Symbol(name) => {
            if !out.contains(name) {
                out.push(name.clone());
            }
        }
        _ => {
            for child in expr.children() {
                symbols_in_order(child, out);
            }
        }
    }
}

/// Kjør `f` med visningsrekkefølgen hentet fra `question` (inndata til en rad). Gjenoppretter
/// forrige rekkefølge etterpå, så kall kan nøstes.
pub fn with_display_order<R>(question: &Expr, f: impl FnOnce() -> R) -> R {
    let mut order = Vec::new();
    symbols_in_order(question, &mut order);
    let previous = ORDER.with(|o| o.replace(order));
    let previous_variables = VARIABLES.with(|v| v.replace(parameters(question)));
    struct Restore(Vec<String>, Vec<String>);
    impl Drop for Restore {
        fn drop(&mut self) {
            ORDER.with(|o| *o.borrow_mut() = std::mem::take(&mut self.0));
            VARIABLES.with(|v| *v.borrow_mut() = std::mem::take(&mut self.1));
        }
    }
    let _restore = Restore(previous, previous_variables);
    f()
}

/// Er `name` en variabel i raden: en parameter i definisjonen eller en koordinat? I et produkt
/// står variablene bak bokstavkoeffisientene (`b x²`, ikke `x² b`; #96).
pub(crate) fn is_variable(name: &str) -> bool {
    COORDINATES.contains(&name) || VARIABLES.with(|v| v.borrow().iter().any(|p| p == name))
}

/// Plassen til `name` i inndata; symboler som ikke står der kommer etter alle som gjør det.
pub(crate) fn rank(name: &str) -> usize {
    ORDER.with(|o| o.borrow().iter().position(|s| s == name).unwrap_or(usize::MAX))
}
