//! CAS-radene og motoren bak dem: motorkoblingen, navn, punkter, følger og de nummererte radene.

pub(crate) mod engine;
pub(crate) mod names;
pub(crate) mod points;
#[path = "rows/compute.rs"]
pub(crate) mod rows;
pub(crate) mod sequences;
