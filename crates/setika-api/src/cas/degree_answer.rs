//! Gradtegnet på et tallsvar i **Grader overalt** (E146, D360 Q2): er det eleven skrev, en vinkel,
//! vises svaret med `°`. Bare visningen merkes; svaret radene under regner med, er tallet.
//!
//! Regelen (agentens forslag): en vinkelfunksjon (`asin`, `Vinkel` av skrevne vektorer o.l.) og et
//! uttrykk med gradtegn er vinkler, uansett hva som står inni (`(sqrt(900))°`, D360). Det ytterste
//! kallet avgjør (`asin(sin(asin(1/2)))` er en vinkel). En sum er en vinkel når alle ledd er det; en
//! sum av vinkel og tall (`asin(1/2) + 1`) står uten gradtegn. Et produkt er en vinkel når én faktor
//! er det og resten er tall (`2*asin(1/2)`). En vinkel delt på en vinkel er et tall, og det samme er
//! `sin(30°)`. Navn og andre kall avgjør ikke noe, så svaret står da uten gradtegn som før.

use std::cell::Cell;

use setika_expr::commands::{self, CasOp, Op};
use setika_expr::{BinaryOp, Expr, UnaryOp, takes_angle};
use setika_geo::angles;

thread_local! {
    /// Er raden som regnes nå, en vinkel? Satt av [`asking`] rundt utregningen.
    static ANGLE: Cell<bool> = const { Cell::new(false) };
}

/// Regn `f` med raden merket som vinkel eller ikke.
pub(crate) fn asking<T>(angle: bool, f: impl FnOnce() -> T) -> T {
    let before = ANGLE.replace(angle);
    let out = f();
    ANGLE.set(before);
    out
}

/// Ble raden som regnes nå, skrevet som en vinkel?
pub(crate) fn asked() -> bool {
    ANGLE.get()
}

/// Er uttrykket, skrevet i gradmodus, en vinkel? `named` sier om et navn eller `$n` står for en
/// vinkel (`Some(true)`), et tall (`Some(false)`) eller noe annet (`None`).
pub(crate) fn is_angle(written: &Expr, named: &dyn Fn(&str) -> Option<bool>) -> bool {
    let written = match written {
        Expr::Assign { params: None, pieces, .. } if pieces.len() == 1 => &pieces[0].value,
        other => other,
    };
    dimension(written, named) == Some(Dim::Angle)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dim {
    Number,
    Angle,
}

fn dimension(e: &Expr, named: &dyn Fn(&str) -> Option<bool>) -> Option<Dim> {
    use Dim::{Angle, Number};
    let dimension = |e: &Expr| dimension(e, named);
    match e {
        Expr::Symbol(name) => named(name).map(|angle| if angle { Angle } else { Number }),
        Expr::Number(_) | Expr::Constant(_) => Some(Number),
        // Gradtegnet eleven skrev, gjør svaret til en vinkel (D360).
        Expr::Unary { op: UnaryOp::Degree, .. } => Some(Angle),
        Expr::Unary { op: UnaryOp::Neg, expr } => dimension(expr),
        Expr::Call { name, args } if takes_angle(name) && args.len() == 1 => Some(Number),
        // `Numerisk(asin(1/3))` er vinkelen som desimaltall.
        Expr::Call { name, args }
            if !args.is_empty()
                && commands::named(name).any(|c| c.op == Op::Cas(CasOp::Numeric)) =>
        {
            dimension(&args[0])
        }
        // En vinkelfunksjon: det ytterste kallet gir vinkelen, uansett hva som står inni.
        Expr::Call { .. } if angles::angle_valued(e) || angles::is_angle_call(e) => Some(Angle),
        // En sum av vinkel og tall er ingen av delene.
        Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub, lhs, rhs } => {
            match (dimension(lhs)?, dimension(rhs)?) {
                (Number, Number) => Some(Number),
                (Angle, Angle) => Some(Angle),
                _ => None,
            }
        }
        Expr::Binary { op: BinaryOp::Mul, lhs, rhs } => match (dimension(lhs)?, dimension(rhs)?) {
            (Number, Number) => Some(Number),
            (Angle, Angle) => None,
            _ => Some(Angle),
        },
        Expr::Binary { op: BinaryOp::Div, lhs, rhs } => match (dimension(lhs)?, dimension(rhs)?) {
            (Number, Number) | (Angle, Angle) => Some(Number),
            (Angle, Number) => Some(Angle),
            (Number, Angle) => None,
        },
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs } => {
            (dimension(lhs)? == Number && dimension(rhs)? == Number).then_some(Number)
        }
        _ => None,
    }
}

/// Svaret slik det vises, merket med gradtegn når det er et tall. Uttrykk med ukjente, lister,
/// punkter og løsninger står som før.
pub(crate) fn marked(read: Expr) -> Expr {
    if !read.free_symbols().is_empty() || setika_cas::degree_marked(&read).is_some() {
        return read;
    }
    match read {
        Expr::Assign { name, params: None, mut pieces }
            if pieces.len() == 1 && pieces[0].condition.is_none() && plain(&pieces[0].value) =>
        {
            let value = std::mem::replace(&mut pieces[0].value, Expr::int(0));
            pieces[0].value = setika_cas::degree_mark(value);
            Expr::Assign { name, params: None, pieces }
        }
        value if plain(&value) => setika_cas::degree_mark(value),
        other => other,
    }
}

/// Et merket svar skrevet slik det leses inn igjen: `30°`, eller `asin(1/3)` som alt er en vinkel.
pub(crate) fn written(read: &Expr) -> Expr {
    match setika_cas::degree_marked(read) {
        Some(value) if angles::has_inverse(value) => value.clone(),
        Some(value) => Expr::unary(UnaryOp::Degree, value.clone()),
        None => read.clone(),
    }
}

/// Et tall eller regnestykke av tall, ikke en liste, et punkt eller et utsagn.
fn plain(e: &Expr) -> bool {
    match e {
        Expr::Number(_) | Expr::Constant(_) => true,
        Expr::Unary { op: UnaryOp::Neg, expr } => plain(expr),
        Expr::Binary {
            op: BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Pow,
            lhs,
            rhs,
        } => plain(lhs) && plain(rhs),
        Expr::Call { args, .. } => args.iter().all(plain),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use setika_expr::parse;

    #[test]
    fn angles_are_told_apart_from_numbers() {
        for (text, angle) in [
            ("asin(1/2)", true),
            ("30°", true),
            ("asin(1/2) + 1", false),
            ("asin(1/2) + 30°", true),
            ("asin(sin(asin(1/2)))", true),
            ("(sqrt(900))°", true),
            ("sin(asin(1/2))", false),
            ("2*acos(0)", true),
            ("-30°", true),
            ("Numerisk(asin(1/3))", true),
            ("Vinkel([1, 2], [3, 1])", true),
            ("Vinkel(l, m)", true),
            ("2*Vinkel(Zref_1, Zref_2)", true),
            ("sin(30°)", false),
            ("sin(30)", false),
            ("asin(1/2)/30°", false),
            ("1/asin(1/2)", false),
            ("asin(1/2)^2", false),
            ("x(A)", false),
            ("b + 30°", false),
            ("a + 30°", false),
            ("v + 1", false),
            ("v + 30°", true),
            ("v/a", true),
            ("a*v/v", false),
            ("1 + 2", false),
        ] {
            let named = |name: &str| match name {
                "v" => Some(true),
                "a" => Some(false),
                _ => None,
            };
            assert_eq!(is_angle(&parse(text).unwrap(), &named), angle, "{text}");
        }
    }

    /// Et merket svar leses inn igjen med samme verdi i gradmodus.
    #[test]
    fn a_marked_answer_is_written_so_it_reads_back() {
        for (value, text) in
            [("30", "30°"), ("45/2", "(45/2)°"), ("-135", "(-135)°"), ("asin(1/3)", "asin(1/3)")]
        {
            let marked = setika_cas::degree_mark(parse(value).unwrap());
            let written = setika_expr::to_text(&written(&marked));
            assert_eq!(written, text);
            assert_eq!(dimension(&parse(&written).unwrap(), &|_| None), Some(Dim::Angle), "{text}");
        }
    }
}
