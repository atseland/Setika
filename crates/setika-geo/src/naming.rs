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

/// Rekken av automatiske navn et objekt velger fra. Den er uendelig, og hvert navn har én plass
/// ([`Series::place`]), så det tidligste av noen gitte navn finnes uten å lete seg fram.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Series {
    /// `A`, `B` … `Z`, `A_1`, `B_1` …: bokstavene, fra og med den andre verdien.
    Letters(&'static str, char),
    /// `trekant1`, `trekant2` …
    Numbered(&'static str),
    /// `a`, `a_1`, `a_2` …: siden overfor `A` i en trekant.
    Side(char),
}

impl Series {
    /// Rekken for en objekttype.
    pub(crate) fn of_kind(kind: ObjectKind) -> Series {
        match kind {
            ObjectKind::Point | ObjectKind::Point3 => Series::Letters(UPPER, 'A'),
            ObjectKind::Function => Series::Letters(LOWER, 'f'),
            // En linje er ingen funksjon eleven har definert (D362), så `f` er ledig.
            ObjectKind::Line | ObjectKind::Ray | ObjectKind::Line3 => Series::Letters(LINES, 'l'),
            ObjectKind::Segment | ObjectKind::Segment3 => Series::Letters(LOWER, 'a'),
            ObjectKind::Circle | ObjectKind::Conic | ObjectKind::Circle3 | ObjectKind::Arc => {
                Series::Letters(LOWER, 'c')
            }
            ObjectKind::Vector | ObjectKind::Vector3 => Series::Letters(VECTORS, 'u'),
            ObjectKind::Number | ObjectKind::Angle => Series::Letters(GREEK, 'α'),
            ObjectKind::Polygon | ObjectKind::Polygon3 => Series::Numbered("mangekant"),
            ObjectKind::Equation => Series::Numbered("eq"),
            ObjectKind::Inequality => Series::Numbered("ul"),
            ObjectKind::Curve => Series::Numbered("kurve"),
            ObjectKind::List => Series::Numbered("liste"),
            ObjectKind::Matrix => Series::Numbered("matrise"),
            ObjectKind::Text => Series::Numbered("tekst"),
            ObjectKind::Plane => Series::Numbered("plan"),
            ObjectKind::Sphere => Series::Numbered("kule"),
            ObjectKind::Solid => Series::Numbered("figur"),
            ObjectKind::Surface => Series::Numbered("flate"),
            ObjectKind::Curve3 => Series::Numbered("romkurve"),
            ObjectKind::Locus => Series::Numbered("sted"),
            ObjectKind::Sector => Series::Numbered("sektor"),
        }
    }

    /// Rekken for et stedsobjekt etter kommandoen som lager det: `histogram1` for
    /// `Histogram(…)`, `boksplott1` for `Boksplott(…)`, `polylinje1` for `Polylinje(…)`. Andre
    /// steder heter `sted1`. Forslag fra implementereren (E37 (4)): `sted1` sier ikke noe om et
    /// histogram.
    pub(crate) fn of_locus(definition: &Expr) -> Series {
        use setika_expr::commands::{self, Op, Owner, PathOp};
        let Expr::Call { name, .. } = definition else { return Series::Numbered("sted") };
        Series::Numbered(match commands::find(Owner::Path, name).map(|r| r.op) {
            Some(Op::Path(PathOp::Histogram)) => "histogram",
            Some(Op::Path(PathOp::BoxPlot)) => "boksplott",
            Some(Op::Path(PathOp::Polyline)) => "polylinje",
            _ => "sted",
        })
    }

    /// Rekken for en mangekant med kjent antall hjørner: `trekant1`, `firkant1`, ellers
    /// `mangekant1`. Valgt av orkestratoren 2026-12-08 (U4): norske skolenavn leser bedre i CAS
    /// enn `poly1`.
    pub(crate) fn of_polygon(corners: usize) -> Series {
        Series::Numbered(match corners {
            3 => "trekant",
            4 => "firkant",
            _ => "mangekant",
        })
    }

    /// Rekken for siden overfor hjørnet `corner` i en trekant: den lille bokstaven til hjørnet når
    /// det heter én stor bokstav (`A` gir `a`). `None` for hjørner med andre navn, og når
    /// bokstaven har fast betydning (`e`, `i`, `x`, `y`, `z`).
    pub(crate) fn of_side(corner: &str) -> Option<Series> {
        let mut letters = corner.chars();
        let letter = letters.next().filter(|c| c.is_uppercase() && letters.next().is_none())?;
        let mut small = letter.to_lowercase();
        let small = small.next().filter(|_| small.next().is_none())?;
        is_valid_name(small.encode_utf8(&mut [0; 4])).then_some(Series::Side(small))
    }

    fn pool(letters: &'static str, from: char) -> impl Iterator<Item = char> + Clone {
        letters.chars().skip_while(move |c| *c != from)
    }

    /// Navnet på plass `n` (fra 0).
    pub(crate) fn name(self, n: usize) -> String {
        let indexed = |c: char, round: usize| match round {
            0 => c.to_string(),
            _ => format!("{c}_{round}"),
        };
        match self {
            Series::Letters(letters, from) => {
                let count = Self::pool(letters, from).count().max(1);
                indexed(Self::pool(letters, from).nth(n % count).unwrap_or(from), n / count)
            }
            Series::Numbered(prefix) => format!("{prefix}{}", n + 1),
            Series::Side(small) => indexed(small, n),
        }
    }

    /// Plassen `name` har i rekken. `None` når navnet hører til en annen rekke.
    pub(crate) fn place(self, name: &str) -> Option<usize> {
        let at = match self {
            Series::Numbered(prefix) => {
                name.strip_prefix(prefix)?.parse::<usize>().ok()?.checked_sub(1)?
            }
            Series::Letters(..) | Series::Side(_) => {
                let mut rest = name.chars();
                let letter = rest.next()?;
                let round = match rest.as_str() {
                    "" => 0,
                    index => index.strip_prefix('_')?.parse::<usize>().ok()?,
                };
                match self {
                    Series::Letters(letters, from) => {
                        let place = Self::pool(letters, from).position(|c| c == letter)?;
                        let count = Self::pool(letters, from).count();
                        round.checked_mul(count)?.checked_add(place)?
                    }
                    _ => (letter == self.name(0).chars().next()?).then_some(round)?,
                }
            }
        };
        // `trekant01` og `A_0` leses som tall, men er ikke navn i rekken.
        (self.name(at) == name).then_some(at)
    }

    /// Det første navnet `taken` ikke har. `taken` må være sann for bare endelig mange navn.
    #[expect(
        clippy::expect_used,
        reason = "søket går gjennom uendelig mange navn, og bare endelig mange er tatt"
    )]
    pub(crate) fn first_free(self, taken: impl Fn(&str) -> bool) -> String {
        (0..).map(|n| self.name(n)).find(|s| !taken(s)).expect("uendelig mange navn")
    }
}

/// Rekken et objekt får automatisk navn fra: bildet av `A` heter helst `A'`, ellers er det rekken
/// etter slaget, hjørnene eller hjørnet overfor. To like har de samme navnene å velge blant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameSeries {
    pub(crate) image: Option<String>,
    pub(crate) series: Series,
}

/// Får objekter av de to slagene automatiske navn fra samme rekke (`Sirkel` og `Ellipse`)? Da kan
/// de arve navn av hverandre.
pub fn share_names(a: ObjectKind, b: ObjectKind) -> bool {
    Series::of_kind(a) == Series::of_kind(b)
}

/// Det første ledige navnet for en objekttype.
pub(crate) fn auto_name(kind: ObjectKind, taken: impl Fn(&str) -> bool) -> String {
    Series::of_kind(kind).first_free(taken)
}

/// Navnet et inntastet tall uten navn får: en latinsk bokstav.
pub(crate) fn typed_number_name(taken: impl Fn(&str) -> bool) -> String {
    auto_name(ObjectKind::Segment, taken)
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

    /// Alle slagene som får automatisk navn.
    const KINDS: [ObjectKind; 29] = [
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
    ];

    #[test]
    fn every_auto_name_is_valid() {
        for kind in KINDS {
            let mut used: Vec<String> = Vec::new();
            for _ in 0..60 {
                let n = auto_name(kind, |s| used.iter().any(|u| u == s));
                assert!(is_valid_name(&n), "{n}");
                used.push(n);
            }
        }
    }

    /// Plassen er den samme veien fram og tilbake, i alle rekker, og et navn fra en annen rekke har
    /// ingen (#275).
    #[test]
    fn every_name_has_one_place_in_its_series() {
        let polygons = [3, 4, 5].map(Series::of_polygon);
        let sides = ["A", "B", "Å"].map(|c| Series::of_side(c).unwrap());
        for series in KINDS.map(Series::of_kind).into_iter().chain(polygons).chain(sides) {
            for n in [0, 1, 2, 7, 25, 26, 27, 59, 1000] {
                assert_eq!(series.place(&series.name(n)), Some(n), "{series:?} {n}");
            }
            for foreign in ["", "_", "a_", "a_0", "a_01", "trekant0", "trekant01", "trekant", "?"] {
                assert_eq!(series.place(foreign), None, "{series:?} {foreign}");
            }
        }
        assert_eq!(Series::of_polygon(4).place("trekant1"), None);
        for corner in ["", "a", "A_1", "A'", "E", "I", "X"] {
            assert_eq!(Series::of_side(corner), None, "{corner}");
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
