//! Knappen til høyre i CAS-raden (D337): formen svaret står i nå (= eksakt, ≈ desimaltall,
//! ✓ beholdt uregnet) og hva neste klikk gir. Klikkene går rundt = → ≈ → ✓ → =, og former raden
//! ikke har, hoppes over. Selve byttet gjør `Session::cas_cycle`.

use crate::{CasMode, CasRowDto, CasStatus, ErrorDto, FormCycleDto, ResultSign, RowForm};
use setika_expr::commands::{self, Owner};
use setika_expr::{Expr, msg};

/// Det en rad vet om svaret sitt.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Facts {
    pub mode: CasMode,
    /// Svaret kan skrives både eksakt og som desimaltall, og de to er ulike (`alternate`).
    pub alternate: bool,
    /// Raden viser desimalformen (`showing_decimal`), eller svaret står bare med ≈.
    pub showing_decimal: bool,
    /// Svaret finnes bare tilnærmet: en numerisk løsning, eller bygd på en.
    pub approximate: bool,
    /// «Behold» gir mening: raden definerer ikke et navn, er ingen figur, sjekk eller post. En
    /// beholdt definisjon ville tatt verdien fra radene under.
    pub keep: bool,
    /// Raden er lagret med en annen modus, men motoren lot den stå uregnet (`u(n) := u(n - 1) + 3`,
    /// en definisjon med `Hvis`): svaret står beholdt, og formen kan ikke byttes.
    pub kept_by_engine: bool,
}

const ORDER: [RowForm; 3] = [RowForm::Exact, RowForm::Decimal, RowForm::Keep];

/// Knappen for en rad med svar. En beholdt rad går til utregning (`Exact`); om svaret da blir
/// eksakt eller tilnærmet, vet raden først når den er regnet.
pub(crate) fn cycle(f: Facts, reason: Option<ErrorDto>) -> FormCycleDto {
    if f.mode == CasMode::Keep {
        let next = Some(RowForm::Exact);
        return FormCycleDto { now: RowForm::Keep, next, approximate: false, reason: None };
    }
    if f.kept_by_engine {
        return FormCycleDto { now: RowForm::Keep, next: None, approximate: false, reason: None };
    }
    let numeric = f.mode == CasMode::Numeric;
    let now = if f.approximate || numeric || f.showing_decimal {
        RowForm::Decimal
    } else {
        RowForm::Exact
    };
    let has = |form: RowForm| match form {
        RowForm::Exact => !f.approximate && (f.alternate || numeric),
        RowForm::Decimal => !f.approximate && (f.alternate || numeric),
        RowForm::Keep => f.keep,
    };
    let at = ORDER.iter().position(|&o| o == now).unwrap_or(0);
    let next = (1..ORDER.len()).map(|step| ORDER[(at + step) % ORDER.len()]).find(|&o| has(o));
    FormCycleDto { now, next, approximate: f.approximate, reason }
}

/// Knappen for en definisjon motoren lot stå som skrevet (`u(n) := u(n - 1) + 3`, en `Hvis`).
pub(crate) fn kept_by_engine() -> FormCycleDto {
    cycle(Facts { kept_by_engine: true, ..Facts::default() }, None)
}

/// Knappen for raden `dto`, regnet av det raden viser. `approximate`: svaret bygger på tilnærmede
/// verdier (`compute`). Et svar som står bare med ≈ uten en eksakt form (`Normal(0, 1, 3, false)`,
/// numeriske skjæringspunkter) er også tilnærmet; desimalvisningen eleven har valgt (Ctrl+Enter,
/// byttet, dokumentets svarform) er det ikke, for der finnes den eksakte formen (`alternate`).
/// `None` for rader uten svar: feil, deloppgavemerker og tomme rader. Kalles på nytt når
/// navngivingen (`cas/names.rs`) har skrevet om svaret, med `from_inputs` av forrige knapp.
pub(crate) fn of_row(dto: &CasRowDto, approximate: bool) -> Option<FormCycleDto> {
    let answered = dto.status == CasStatus::Ok
        && dto.error.is_none()
        && dto.subtask.is_none()
        && (!dto.result.is_empty() || dto.boolean.is_some());
    if !answered {
        return None;
    }
    // Regnes knappen på nytt (navngivingen), står en definisjon motoren beholdt, fortsatt beholdt.
    if dto.mode != CasMode::Keep
        && let Some(kept) = dto.form.as_ref().filter(|f| f.now == RowForm::Keep && f.next.is_none())
    {
        return Some(kept.clone());
    }
    let only_approx =
        !dto.result.is_empty() && dto.result.iter().all(|l| l.sign == ResultSign::Approx);
    // En figurrad som viser desimaltall den er satt til, har en eksakt form uten å kunne byttes
    // (`showing_decimal` uten `alternate`, #94).
    let no_exact = only_approx
        && !dto.alternate
        && !dto.showing_decimal
        && !matches!(dto.mode, CasMode::Numeric | CasMode::Keep);
    let facts = Facts {
        mode: dto.mode,
        alternate: dto.alternate,
        showing_decimal: dto.showing_decimal || (only_approx && !dto.alternate),
        approximate: approximate || no_exact,
        keep: !defines_by_input(dto) && !dto.figure && dto.boolean.is_none(),
        kept_by_engine: dto.mode != CasMode::Keep
            && dto.result.iter().any(|l| l.sign == ResultSign::Check),
    };
    // Figurraden viser desimaltall fordi dokumentet er satt til det, og knappen kan ikke bytte den:
    // hintet sier at desimaltall er valgt, ikke at svaret bare finnes slik (#94).
    let chosen = only_approx
        && !dto.alternate
        && dto.showing_decimal
        && !matches!(dto.mode, CasMode::Numeric | CasMode::Keep);
    let note = dto.note.as_ref().filter(|n| in_hint(&n.code)).cloned();
    let reason = match note {
        Some(note) => Some(note),
        None if dto.mode == CasMode::Keep || facts.kept_by_engine => None,
        None if approximate && !fits_itself(dto) => Some(msg!("cas.onlyApproximate").into()),
        None if approximate || no_exact => Some(msg!("cas.noExactForm").into()),
        None if chosen => Some(msg!("cas.decimalByChoice").into()),
        None => None,
    };
    Some(cycle(facts, reason))
}

/// Bygde svaret på tilnærmede verdier, slik `compute` fant det? Lest av knappen raden fikk der,
/// for navngivingen (`cas/names.rs`), som regner knappen på nytt uten å vite det selv.
pub(crate) fn from_inputs(dto: &CasRowDto) -> bool {
    dto.form.as_ref().is_some_and(|f| {
        let no_exact = f.reason.as_ref().is_some_and(|r| r.code == "cas.noExactForm");
        f.approximate && (!no_exact || fits_itself(dto))
    })
}

/// Regner raden ut en regresjon selv (`f := RegLin(…)`)? Tallene er da avrundet av regresjonen, ikke
/// av noe raden bygger på (#267).
fn fits_itself(dto: &CasRowDto) -> bool {
    fn fits(e: &Expr) -> bool {
        matches!(e, Expr::Call { name, .. } if commands::find(Owner::Regression, name).is_some())
            || e.children().into_iter().any(fits)
    }
    setika_expr::parse(&dto.input).is_ok_and(|e| fits(&e))
}

/// Er raden skrevet som en definisjon av navnet den definerer (`f(x) := …`, `a = 3` lest som
/// definisjon)? Da gir «behold» ingen mening. Et uttrykk som bare har fått et navn i grafikken
/// (`x^2` vist som `f`), kan beholdes: grafen er den samme.
fn defines_by_input(dto: &CasRowDto) -> bool {
    let Some(name) = dto.defines.as_deref() else { return false };
    match setika_expr::parse(&dto.input) {
        Ok(Expr::Assign { .. }) => true,
        Ok(Expr::Equation { lhs, .. }) => match *lhs {
            Expr::Symbol(s) => s == name,
            Expr::Call { name: called, .. } => called == name,
            _ => false,
        },
        Ok(_) => false,
        // Det motoren ikke leser på nytt, regnes som en definisjon: knappen blir grå.
        Err(_) => true,
    }
}

/// Modusene som er en kommando (Løs, Forenkle …). Raden husker den når den beholdes, så ✓ → =
/// regner ut kommandoen igjen.
pub(crate) fn is_command(mode: CasMode) -> bool {
    matches!(
        mode,
        CasMode::Solve
            | CasMode::Simplify
            | CasMode::Factor
            | CasMode::Expand
            | CasMode::Derivative
            | CasMode::Integral
    )
}

/// Merknadene om hvor sikkert et numerisk svar er. De står i hintet på knappen, ikke under svaret.
pub(crate) fn in_hint(code: &str) -> bool {
    matches!(
        code,
        "cas.searchedSolutions" | "cas.searchedPoints" | "cas.periodicPoints" | "solve.approximate"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use RowForm::{Decimal, Exact, Keep};

    fn run(f: Facts) -> (RowForm, Option<RowForm>) {
        let c = cycle(f, None);
        (c.now, c.next)
    }

    fn exact() -> Facts {
        Facts { mode: CasMode::Exact, keep: true, ..Facts::default() }
    }

    #[test]
    fn an_answer_with_both_forms_goes_round_all_three() {
        let f = Facts { alternate: true, ..exact() };
        assert_eq!(run(f), (Exact, Some(Decimal)));
        assert_eq!(run(Facts { showing_decimal: true, ..f }), (Decimal, Some(Keep)));
        assert_eq!(run(Facts { mode: CasMode::Keep, ..f }), (Keep, Some(Exact)));
    }

    #[test]
    fn an_answer_without_a_decimal_form_skips_it() {
        assert_eq!(run(exact()), (Exact, Some(Keep)));
        assert_eq!(run(Facts { mode: CasMode::Keep, ..exact() }), (Keep, Some(Exact)));
    }

    #[test]
    fn an_answer_found_only_approximately_skips_exact() {
        let f = Facts { approximate: true, ..exact() };
        let c = cycle(f, None);
        assert_eq!((c.now, c.next, c.approximate), (Decimal, Some(Keep), true));
        // Den numeriske løsningen kan også stå med begge former før den merkes tilnærmet.
        assert_eq!(run(Facts { alternate: true, ..f }), (Decimal, Some(Keep)));
    }

    #[test]
    fn a_numeric_row_goes_to_keep_and_then_exact() {
        let f = Facts { mode: CasMode::Numeric, ..exact() };
        assert_eq!(run(f), (Decimal, Some(Keep)));
        assert_eq!(run(Facts { keep: false, ..f }), (Decimal, Some(Exact)));
    }

    #[test]
    fn a_row_that_cannot_be_kept_toggles_or_is_grey() {
        let f = Facts { keep: false, ..exact() };
        assert_eq!(run(f), (Exact, None));
        assert_eq!(run(Facts { alternate: true, ..f }), (Exact, Some(Decimal)));
        assert_eq!(
            run(Facts { alternate: true, showing_decimal: true, ..f }),
            (Decimal, Some(Exact))
        );
        assert_eq!(run(Facts { approximate: true, ..f }), (Decimal, None));
    }

    #[test]
    fn a_row_the_engine_kept_shows_keep_and_is_grey() {
        let f = Facts { kept_by_engine: true, keep: false, ..exact() };
        let c = cycle(f, None);
        assert_eq!((c.now, c.next, c.approximate), (Keep, None, false));
    }

    #[test]
    fn a_command_is_remembered_but_numeric_is_not() {
        assert!(is_command(CasMode::Solve) && is_command(CasMode::Factor));
        assert!(!is_command(CasMode::Numeric) && !is_command(CasMode::Exact));
        assert!(!is_command(CasMode::Keep));
    }
}
