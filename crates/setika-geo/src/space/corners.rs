//! Hjørnene i en mangekant i rommet: har de et felles plan, og krysser sidene hverandre? Reglene er
//! de samme som i planet ([`crate::geom::crosses_itself`]); her avgjøres bare hvilket plan de
//! gjelder i.

use setika_expr::{Message, msg};
use setika_space::{Point3, Polygon3, in_one_plane};

use crate::Point2;
use crate::geom::crosses_itself;

/// Hvorfor hjørnene ikke avgrenser en flate med et areal: de ligger ikke i ett plan, eller sidene
/// krysser hverandre. `None` når de gjør det.
pub fn corner_fault(corners: &[Point3]) -> Option<Message> {
    let Some(flat) = in_one_plane(corners) else { return Some(msg!("space.polygonPlane")) };
    let flat: Vec<Point2> = flat.into_iter().map(|[u, v]| Point2::new(u, v)).collect();
    crosses_itself(&flat).then(|| msg!("geo.polygonCrosses"))
}

/// Arealet av mangekanten i rommet, eller `None` når den ikke har noe ([`corner_fault`]).
pub fn space_polygon_area(corners: &[Point3]) -> Option<f64> {
    if corner_fault(corners).is_some() {
        return None;
    }
    Polygon3::new(corners.to_vec()).ok().map(|p| p.area())
}
