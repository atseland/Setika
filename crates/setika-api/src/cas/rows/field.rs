//! Tallet i et felt utenfor radene (verdien til et verktøy, feltene i Sannsynlighet), lest slik en
//! ny rad nederst leser det: navnene radene over gir et tall (`a := 2`), kan stå der (D400). Eier
//! ikke feltene, og ikke raden verktøyet lager (`object_rows`).

use super::alone::{Question, alone};
use super::locals::locals_before;
use super::object_rows::{value_of, write_definition};
use super::parse::parse_row;
use super::row::Row;
use super::source::graphics_source;
use crate::CasMode;
use crate::cas::engine::{Definitions, SymbolicCas};
use crate::format::field_value;
use setika_expr::{EmptyEnv, Expr, eval_f64};
use setika_geo::{Construction, ObjectId, angles};

/// Et felt med navn fra radene.
pub(crate) struct RowNumber {
    /// Slik raden verktøyet lager, skal skrive det: med navnene, så figuren følger dem.
    pub written: Expr,
    /// Uttrykket figuren regnes av, med verdiene fra radene satt inn.
    pub source: Expr,
}

/// `text` lest med navnene fra radene. `None` når teksten ikke bruker noe radene gir, eller ikke
/// kan leses: da gjelder teksten slik konstruksjonen leser den, med feilene derfra.
pub(crate) fn row_number(c: &Construction, text: &str) -> Option<RowNumber> {
    let mut rows = crate::storage::document::rows(c);
    if rows.is_empty() {
        return None;
    }
    rows.push(Row {
        input: text.trim().to_owned(),
        mode: CasMode::Exact,
        graphics: None,
        interpretation: None,
        flipped: false,
        long_exact: false,
        kept_from: None,
        included: None,
        hidden_by_engine: false,
        hidden_companions: Vec::new(),
        refused: false,
        sliders: Vec::new(),
    });
    let row = rows.len();
    let locals = locals_before(&rows, row, c);
    let (written, refs) = parse_row(&rows[row - 1], row, c, &locals).ok()?;
    if !refs.is_empty() || matches!(written, Expr::Assign { .. } | Expr::Equation { .. }) {
        return None;
    }
    let source = graphics_source(&rows, row, c).ok()?;
    if source == written {
        return None;
    }
    if c.eval(&source).is_err()
        && let Some(answer) = answer(c, &source)
    {
        return Some(RowNumber { written: answer.clone(), source: answer });
    }
    Some(RowNumber { written, source })
}

/// Tallet bare CAS-en kan regne ut (`s := Integral(x; 0, 2)`). Figuren har ikke kommandoen, så den
/// får svaret.
fn answer(c: &Construction, source: &Expr) -> Option<Expr> {
    let asked = if c.degrees() { angles::radian_form(source) } else { source.clone() };
    let question = Question { text: "", written: source, asked: &asked, angle: false };
    let cas = SymbolicCas::default();
    let read = alone(&question, c, &cas, &Definitions::new(), &|_| false, &|_| false).ok()?.read;
    c.eval(&read).is_ok().then_some(read)
}

/// Raden som viser `id`, skrives med verdien slik eleven skrev den i feltet: verdien står sist i
/// kallet (`Sirkel(A, a)`). Antall hjørner lagres som et tall, og en rad kan ikke skrive et tall fra
/// figuren der (`geo.argumentFixed`, #185); da blir tallet stående.
pub(crate) fn write_last_argument(
    c: &Construction,
    rows: &mut [Row],
    id: ObjectId,
    number: &RowNumber,
) -> bool {
    let Some(name) = c.get(id).map(|o| o.name.clone()) else { return false };
    let Ok(definition) = c.definition_expr(id) else { return false };
    let Some(Expr::Call { name: command, args }) = value_of(&definition, &name) else {
        return false;
    };
    let mut args = args.clone();
    let Some(last) = args.last_mut() else { return false };
    if *last != number.source && eval_f64(&number.source, &EmptyEnv).is_err() {
        return false;
    }
    *last = number.written.clone();
    write_definition(c, rows, id, &Expr::call(command.clone(), args))
}

/// Tallet i et felt i Sannsynlighet: som [`field_value`], og ellers med tallene fra radene.
/// Feltet beholder teksten, så svaret regnes på nytt når raden endres.
pub(crate) fn field_number(c: &Construction, text: &str) -> Option<f64> {
    field_value(c, text)
        .or_else(|| c.eval(&row_number(c, text)?.source).ok().filter(|v| !v.is_nan()))
}
