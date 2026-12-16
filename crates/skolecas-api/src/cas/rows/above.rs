//! Det en ny rad nederst (eller den nederste raden skrevet om) ser av radene over, husket fra forrige
//! gjennomgang, så den som spør, ikke tolker alle radene en gang til. Eier ikke utregningen (`compute`)
//! eller når den huskes (`memo`).

use super::locals::{Locals, locals_before};
use super::row::Row;
use skolecas_geo::Construction;
use std::borrow::Cow;

/// Navnene radene gir, før den siste raden og etter alle, slik [`locals_before`] ville gitt dem.
pub(crate) struct Above {
    /// Nummeret på innholdet i konstruksjonen da de ble bygget.
    revision: u64,
    degrees: bool,
    rows: Vec<Row>,
    before_last: Locals,
    end: Locals,
}

impl Above {
    pub(super) fn new(rows: &[Row], c: &Construction, before_last: Locals, end: Locals) -> Above {
        Above {
            revision: c.revision(),
            degrees: c.degrees(),
            rows: rows.to_vec(),
            before_last,
            end,
        }
    }

    /// Det rad `row` (fra 1) i `rows` ser av radene over seg, når de er de samme som sist: raden
    /// kommer rett etter de huskede, eller er den siste av dem. Radene fra og med `row` kan være
    /// skrevet om, men ikke ha fått andre objekter: det en rad eier, er under den.
    pub(super) fn locals(&self, rows: &[Row], row: usize, c: &Construction) -> Option<&Locals> {
        let n = self.rows.len();
        let at = row.checked_sub(1)?;
        let (locals, same_below) = match row {
            _ if row == n + 1 => (&self.end, rows.iter().skip(at).all(|r| r.graphics.is_none())),
            _ if row == n && rows.len() == n => {
                (&self.before_last, rows[at].shown_id() == self.rows[at].shown_id())
            }
            _ => return None,
        };
        if !same_below
            || c.revision() != self.revision
            || c.degrees() != self.degrees
            || rows.get(..at) != self.rows.get(..at)
        {
            return None;
        }
        debug_assert!(
            locals.sees_the_same(&locals_before(rows, row, c)),
            "rad {row}: de huskede navnene er ikke de samme som en ny gjennomgang gir"
        );
        Some(locals)
    }
}

/// [`locals_before`], uten å tolke radene over når `above` husker dem.
pub(crate) fn locals_for<'a>(
    above: Option<&'a Above>,
    rows: &[Row],
    row: usize,
    c: &Construction,
) -> Cow<'a, Locals> {
    match above.and_then(|above| above.locals(rows, row, c)) {
        Some(locals) => Cow::Borrowed(locals),
        None => Cow::Owned(locals_before(rows, row, c)),
    }
}
