//! Hvor tallene i et svar kommer fra: et desimaltall eleven skrev, en tilnærmet utregning i motoren
//! eller et mål i figuren. Lest én gang ([`Origin`]), før svaret er forenklet, og avgjør da om svaret
//! skrives med desimaler, og hva radene under regner videre med (D45). Eier merket som følger tallene
//! videre ([`carried_decimals`]), men ikke tegnet foran svaret (`run`).

use super::references::rewrite;
use crate::CasMode;
use crate::cas::engine::{self, Definitions};
use setika_expr::commands::CasOp;
use setika_expr::{Constant, Expr, Number};

/// Gjeldende siffer i verdien en avrundet rad gir videre til `$n` og definisjoner (E35 (1)).
pub(super) const PASSED_DIGITS: u8 = 15;

/// [`PASSED_DIGITS`], eller så mange siffer som det lengste desimaltallet i `written` har.
pub(super) fn passed_digits(written: &Expr) -> u8 {
    let own = match written {
        Expr::Number(Number::Decimal { text, .. }) => {
            let digits = text.trim_start_matches(['-', '0', '.']);
            u8::try_from(digits.bytes().filter(u8::is_ascii_digit).count()).unwrap_or(u8::MAX)
        }
        _ => 0,
    };
    written.children().into_iter().map(passed_digits).fold(own.max(PASSED_DIGITS), u8::max)
}

/// Lengste eksakte svar en rad med desimaltall gir videre, i tegn. En kjede av slike rader (en
/// iterasjon med desimaltall) dobler ellers sifrene for hver rad.
const LONGEST_PASSED: usize = 400;

pub(super) fn short_enough(exact: &Expr) -> bool {
    setika_expr::to_text(exact).len() <= LONGEST_PASSED
}

/// Det som er kjent om tallene i et svar når motoren har regnet det ut.
#[derive(Clone, Copy)]
pub(super) struct Origin {
    /// Raden, eller en verdi den slår opp, har et desimaltall. Leses av det som er skrevet, ikke av
    /// svaret: `4.0/2` er 2, men bygger på et desimaltall.
    pub(super) written_decimals: bool,
    /// Motoren regnet numerisk, og svaret rundes og skrives med desimaler.
    pub(super) approximate: bool,
    /// `Numerisk` avrundet et tall; sifrene står, men svaret og radene som bruker det, får `≈`
    /// (rettingsrunde 1).
    pub(super) rounded_by_command: bool,
    /// En fordeling i svaret er regnet ut; det er et desimaltall i begge modusene (L4-C-3).
    pub(super) distributions: bool,
    /// Et mål er tallet i figuren, et flyttall.
    pub(super) from_figure: bool,
}

/// Har raden `expr`, eller en av verdiene `names` den slo opp, et desimaltall? Et mål står i `expr`
/// med tallene det er regnet av, desimaltall bare når de er det.
pub(super) fn written_decimals(expr: &Expr, names: &[String], definitions: &Definitions) -> bool {
    let decimal = |name: &String| {
        definitions
            .get(name)
            .is_some_and(|d| d.pieces.iter().any(|p| setika_cas::has_decimal(&p.value)))
    };
    setika_cas::has_decimal(expr) || names.iter().any(decimal)
}

/// Et svar slik det skrives, og det eksakte svaret når det er skrevet med desimaler.
pub(super) struct Written {
    pub(super) result: Expr,
    pub(super) exact: Option<Expr>,
}

impl Origin {
    /// Skal svaret `answer` på raden `expr` skrives med desimaler? Brukerens valg 2026-12-07: en rad
    /// med desimaltall, direkte eller via en definisjon, har praktiske tall. Det samme gjelder når
    /// motoren selv har regnet en del numerisk, så en desimalbrøk aldri står som eksakt.
    fn asks_for_decimals(self, mode: CasMode, expr: &Expr, answer: &Expr) -> bool {
        // `Faktoriser(0.5*24)` er `2^2*3`: der er faktorene svaret, ikke tallet 12.
        let factors = || {
            engine::calls(expr, CasOp::Factor)
                && setika_expr::eval_f64(answer, &setika_expr::EmptyEnv)
                    .is_ok_and(|v| v.fract() == 0.0)
        };
        self.decimal_row(mode, expr, answer) && !factors()
    }

    fn decimal_row(self, mode: CasMode, expr: &Expr, answer: &Expr) -> bool {
        let decimal = setika_cas::has_decimal(answer);
        self.distributions
            || mode != CasMode::Numeric
                && !engine::calls(expr, CasOp::StandardForm)
                && (self.approximate
                    || self.written_decimals
                    // E148: motoren regnet selv ut et desimaltall av eksakte inndata
                    // (forklaringsgraden, en lang sum); en avrundet visning av det får `≈`.
                    // `Numerisk` har egne siffer.
                    || decimal && !engine::calls(expr, CasOp::Numeric)
                    // E162: et tall avrundet av `Numerisk` og regnet videre
                    // (`Numerisk(1/3; 15) + 1`) er blitt en brøk; den skrives med desimaler som
                    // tallet den kom fra.
                    || !decimal && self.rounded_by_command)
    }

    /// Motorens svar slik det skrives: med desimaler når raden ber om det og svaret lar seg skrive
    /// slik, ellers som det er.
    pub(super) fn written(self, mode: CasMode, expr: &Expr, answer: Expr) -> Written {
        if self.asks_for_decimals(mode, expr, &answer)
            && let Ok(result) = setika_cas::decimalize(&answer, engine::DIGITS)
        {
            return Written { result, exact: Some(answer) };
        }
        Written { result: answer, exact: None }
    }

    /// Er noe i svaret regnet med avrundede tall, så det eksakte svaret bak det bare er en avrunding?
    pub(super) fn computed(self) -> bool {
        self.approximate || self.rounded_by_command || self.distributions || self.from_figure
    }

    /// Bygger svaret på desimaltall, så radene under også skal skrive desimaltall?
    pub(super) fn builds_on_decimals(self, mode: CasMode, expr: &Expr, answer: &Expr) -> bool {
        self.written_decimals || self.decimal_row(mode, expr, answer)
    }
}

/// Punktet `point`, regnet ut fra desimaltall, med hele tall skrevet som desimaltall med samme
/// tekst (`7`): det står likt, men regelen om desimalsvar ([`in_written_form`]) følger det videre
/// i kjeden, så `Midtpunkt(M, A)` gir `(0.5, 3.5)` og ikke `(1/2, 7/2)`.
pub(crate) fn from_decimals(point: &Expr) -> Expr {
    let written = |text: &String| match text.parse::<f64>() {
        Ok(value) => Expr::Number(Number::Decimal { value, text: text.clone() }),
        Err(_) => Expr::Number(Number::Integer(text.clone())),
    };
    match point {
        Expr::Number(Number::Integer(text)) => written(text),
        Expr::Number(Number::Rational { num, den }) => {
            Expr::binary(setika_expr::BinaryOp::Div, written(num), written(den))
        }
        // Eksponenten er et helt tall, ikke et mål: `x^2` er fortsatt et polynom.
        Expr::Binary { op: setika_expr::BinaryOp::Pow, lhs, rhs }
            if matches!(&**rhs, Expr::Number(Number::Integer(_))) =>
        {
            Expr::binary(setika_expr::BinaryOp::Pow, from_decimals(lhs), (**rhs).clone())
        }
        other => other.map_children(from_decimals),
    }
}

/// Det eksakte svaret bak et avrundet, til radene og regningene under ([`from_decimals`]). `1.0*π`
/// er π uten noe tall å merke: da står π som `1.0*π`, så radene under også skriver desimaltall.
pub(crate) fn carried_decimals(answer: &Expr) -> Expr {
    fn constants(e: &Expr) -> Expr {
        match e {
            Expr::Constant(Constant::Pi | Constant::E) => {
                Expr::binary(setika_expr::BinaryOp::Mul, from_decimals(&Expr::int(1)), e.clone())
            }
            other => other.map_children(constants),
        }
    }
    let marked = from_decimals(answer);
    if setika_cas::has_decimal(&marked) { marked } else { constants(&marked) }
}

/// `e` slik eleven ser det: `1*π` fra [`carried_decimals`] er π. Eleven skriver selv `1` som
/// heltall og `1.0` med desimaler, så et desimaltall skrevet `1` er alltid merket.
pub(super) fn without_marks(e: &Expr) -> Expr {
    use setika_expr::BinaryOp;
    rewrite(e, &|e| match e {
        Expr::Binary { op: BinaryOp::Mul, lhs, rhs }
            if matches!(&**lhs, Expr::Number(Number::Decimal { text, .. }) if text == "1")
                && matches!(&**rhs, Expr::Constant(_)) =>
        {
            Some((**rhs).clone())
        }
        _ => None,
    })
}
