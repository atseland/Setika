//! Automatiske navn og navneregler.

use setika_expr::{Expr, ParseContext, parse_with};

use crate::{GeoError, ObjectKind};

const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
/// Små bokstaver uten dem som har fast betydning (`e`, `i`, `x`, `y`, `z`).
const LOWER: &str = "abcdfghjklmnopqrstuvw";
const GREEK: &str = "αβγδεζηθικλμνξρστφχψω";
const VECTORS: &str = "uvw";
/// Linjer (D362): `l`, `m`, `n`, `p`, `q`, så `l_1` osv. Uten `o`, som ligner `0`, og uten `r`, `s`,
/// `t` (parametre i parameterlinjer) og `u`, `v`, `w` (vektorer). Implementerens valg.
const LINES: &str = "lmnpq";

/// Det første automatiske navnet i rekken for en objekttype. Slag med samme rekke (`Sirkel` og
/// `Ellipse`) kan arve navn av hverandre.
pub fn first_name(kind: ObjectKind) -> String {
    auto_name(kind, |_| false)
}

/// Det første ledige navnet for en objekttype.
#[expect(
    clippy::expect_used,
    reason = "søket går gjennom uendelig mange navn, og bare endelig mange er tatt"
)]
pub(crate) fn auto_name(kind: ObjectKind, taken: impl Fn(&str) -> bool) -> String {
    let (letters, from) = match kind {
        ObjectKind::Point => (UPPER, 'A'),
        ObjectKind::Function => (LOWER, 'f'),
        // En linje er ingen funksjon eleven har definert (D362), så `f` er ledig.
        ObjectKind::Line | ObjectKind::Ray | ObjectKind::Line3 => (LINES, 'l'),
        ObjectKind::Segment => (LOWER, 'a'),
        ObjectKind::Circle => (LOWER, 'c'),
        ObjectKind::Conic => (LOWER, 'c'),
        ObjectKind::Vector => (VECTORS, 'u'),
        ObjectKind::Number | ObjectKind::Angle => (GREEK, 'α'),
        ObjectKind::Polygon => return numbered("mangekant", taken),
        ObjectKind::Equation => return numbered("eq", taken),
        ObjectKind::Inequality => return numbered("ul", taken),
        ObjectKind::Curve => return numbered("kurve", taken),
        ObjectKind::List => return numbered("liste", taken),
        ObjectKind::Matrix => return numbered("matrise", taken),
        ObjectKind::Text => return numbered("tekst", taken),
        ObjectKind::Point3 => (UPPER, 'A'),
        ObjectKind::Segment3 => (LOWER, 'a'),
        ObjectKind::Circle3 => (LOWER, 'c'),
        ObjectKind::Vector3 => (VECTORS, 'u'),
        ObjectKind::Plane => return numbered("plan", taken),
        ObjectKind::Sphere => return numbered("kule", taken),
        ObjectKind::Polygon3 => return numbered("mangekant", taken),
        ObjectKind::Solid => return numbered("figur", taken),
        ObjectKind::Surface => return numbered("flate", taken),
        ObjectKind::Curve3 => return numbered("romkurve", taken),
        ObjectKind::Locus => return numbered("sted", taken),
        ObjectKind::Arc => (LOWER, 'c'),
        ObjectKind::Sector => return numbered("sektor", taken),
    };
    let pool: Vec<char> = letters.chars().skip_while(|c| *c != from).collect();
    (0usize..)
        .flat_map(|round| {
            pool.iter().map(move |c| match round {
                0 => c.to_string(),
                n => format!("{c}_{n}"),
            })
        })
        .find(|s| !taken(s))
        .expect("uendelig mange navn")
}

/// Navnet et stedsobjekt uten navn får etter kommandoen som lager det: `histogram1` for
/// `Histogram(…)`, `boksplott1` for `Boksplott(…)`, `polylinje1` for `Polylinje(…)`. Andre steder
/// heter `sted1`. Forslag fra implementereren (E37 (4)): `sted1` sier ikke noe om et histogram.
pub(crate) fn locus_name(definition: &Expr, taken: impl Fn(&str) -> bool) -> String {
    use setika_expr::commands::{self, Op, Owner, PathOp};
    let prefix = match definition {
        Expr::Call { name, .. } => match commands::find(Owner::Path, name).map(|r| r.op) {
            Some(Op::Path(PathOp::Histogram)) => "histogram",
            Some(Op::Path(PathOp::BoxPlot)) => "boksplott",
            Some(Op::Path(PathOp::Polyline)) => "polylinje",
            _ => "sted",
        },
        _ => "sted",
    };
    numbered(prefix, taken)
}

/// Navnet en mangekant med kjent antall hjørner får: `trekant1`, `firkant1`, ellers `mangekant1`.
/// Valgt av orkestratoren 2026-12-08 (U4): norske skolenavn leser bedre i CAS enn `poly1`.
pub(crate) fn polygon_name(corners: usize, taken: impl Fn(&str) -> bool) -> String {
    let prefix = match corners {
        3 => "trekant",
        4 => "firkant",
        _ => "mangekant",
    };
    numbered(prefix, taken)
}

/// Navnet et inntastet tall uten navn får: en latinsk bokstav.
pub(crate) fn typed_number_name(taken: impl Fn(&str) -> bool) -> String {
    auto_name(ObjectKind::Segment, taken)
}

#[expect(
    clippy::expect_used,
    reason = "søket går gjennom uendelig mange navn, og bare endelig mange er tatt"
)]
fn numbered(prefix: &str, taken: impl Fn(&str) -> bool) -> String {
    (1..).map(|n| format!("{prefix}{n}")).find(|s| !taken(s)).expect("uendelig mange navn")
}

/// Hvorfor [`is_valid_name`] avviste navnet.
pub(crate) fn name_error(name: &str) -> GeoError {
    let owned = name.to_owned();
    if crate::names::is_reserved_command_name(name) {
        GeoError::ReservedName(owned)
    } else {
        GeoError::InvalidName(owned)
    }
}

/// Kan brukeren gi et objekt dette navnet?
pub(crate) fn is_valid_name(name: &str) -> bool {
    const RESERVED: &[&str] = &[
        "x", "y", "z", "e", "i", "pi", "π", "inf", "infinity", "uendelig", "and", "og", "or",
        "eller", "not", "ikke",
    ];
    let starts_with_letter = name.chars().next().is_some_and(char::is_alphabetic);
    if !starts_with_letter
        || RESERVED.contains(&name)
        || setika_expr::is_builtin_function(name)
        // Alle kommandonavnene i registeret.
        || crate::names::is_reserved_command_name(name)
    {
        return false;
    }
    // Navnet må leses tilbake som nøyaktig ett symbol.
    let mut ctx = ParseContext::new();
    ctx.define_variable(name);
    matches!(parse_with(name, &ctx), Ok(Expr::Symbol(s)) if s == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pools_wrap_with_subscripts() {
        let mut used: Vec<String> = Vec::new();
        for _ in 0..28 {
            let n = auto_name(ObjectKind::Point, |s| used.iter().any(|u| u == s));
            used.push(n);
        }
        assert_eq!(used[0], "A");
        assert_eq!(used[25], "Z");
        assert_eq!(used[26], "A_1");
        assert_eq!(used[27], "B_1");
    }

    #[test]
    fn lines_start_at_l_and_functions_at_f() {
        let none = |_: &str| false;
        for kind in [ObjectKind::Line, ObjectKind::Ray, ObjectKind::Line3] {
            assert_eq!(auto_name(kind, none), "l", "{kind:?}");
        }
        assert_eq!(auto_name(ObjectKind::Function, none), "f");
        let mut used: Vec<String> = Vec::new();
        for _ in 0..7 {
            used.push(auto_name(ObjectKind::Line, |s| used.iter().any(|u| u == s)));
        }
        assert_eq!(used, ["l", "m", "n", "p", "q", "l_1", "m_1"]);
    }

    #[test]
    fn every_auto_name_is_valid() {
        for kind in [
            ObjectKind::Point,
            ObjectKind::Line,
            ObjectKind::Segment,
            ObjectKind::Circle,
            ObjectKind::Vector,
            ObjectKind::Number,
            ObjectKind::Angle,
            ObjectKind::Polygon,
            ObjectKind::Equation,
            ObjectKind::Inequality,
            ObjectKind::Curve,
            ObjectKind::List,
            ObjectKind::Text,
            ObjectKind::Point3,
            ObjectKind::Vector3,
            ObjectKind::Line3,
            ObjectKind::Segment3,
            ObjectKind::Plane,
            ObjectKind::Sphere,
            ObjectKind::Circle3,
            ObjectKind::Polygon3,
            ObjectKind::Solid,
            ObjectKind::Surface,
            ObjectKind::Curve3,
            ObjectKind::Conic,
            ObjectKind::Matrix,
            ObjectKind::Locus,
            ObjectKind::Arc,
            ObjectKind::Sector,
        ] {
            let mut used: Vec<String> = Vec::new();
            for _ in 0..60 {
                let n = auto_name(kind, |s| used.iter().any(|u| u == s));
                assert!(is_valid_name(&n), "{n}");
                used.push(n);
            }
        }
    }

    #[test]
    fn reserved_names() {
        for bad in ["", "x", "e", "pi", "sin", "Distance", "2a", "a b", "a+b"] {
            assert!(!is_valid_name(bad), "{bad}");
        }
        for good in ["A", "r", "A'", "A_1", "radius", "α", "poly1", "trekant1", "firkant1"] {
            assert!(is_valid_name(good), "{good}");
        }
    }
}
