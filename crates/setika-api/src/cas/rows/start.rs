//! Det en gjennomgang av radene starter med (`Start`): hva hver rad eier og lager i tillegg
//! ([`Groups`]), og det første raden ser ([`Locals::start_with`]). Bygges på nytt når
//! radene eller objektene er endret på en måte den leser (`same_start` i `memo.rs`).

use super::give_rows::owned_with;
use super::groups::Groups;
use super::locals::Locals;
use super::row::Row;
use setika_geo::{Construction, ObjectId};

/// Se modulen.
#[derive(Debug, Clone)]
pub(crate) struct Start {
    /// Det første raden ser.
    pub(crate) locals: Locals,
    /// Følgeobjektene hver rad lager ([`Groups::of`] for objektet raden viser).
    pub(crate) companions: Vec<Vec<ObjectId>>,
    /// Det hver rad eier ([`owned_with`]), som id-er.
    pub(crate) owns: Vec<Vec<u64>>,
}

impl Start {
    pub(crate) fn new(rows: &[Row], c: &Construction) -> Start {
        let groups = &Groups::new(c, rows);
        let locals = Locals::start_with(rows, c, groups);
        let companions =
            rows.iter().map(|r| r.graphics.map(|id| groups.of(id)).unwrap_or_default()).collect();
        let owns = rows
            .iter()
            .map(|r| {
                r.object(c)
                    .map(|o| owned_with(c, groups, o.id))
                    .unwrap_or_default()
                    .into_iter()
                    .map(|id| id.0)
                    .collect()
            })
            .collect();
        Start { locals, companions, owns }
    }
}
