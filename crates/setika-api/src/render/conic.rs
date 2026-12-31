//! Kjeglesnitt i grensesnittet: likningen på standardform og generell form, og valget mellom de to formene.
//!
//! Den eksakte visningen brukes når alle tallene i formen er brøker med liten nevner, også for
//! dreide kjeglesnitt der aksene har rasjonal stigning.

use crate::wire::{arguments, reply};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use setika_expr::msg;
use setika_expr::{Expr, Message};
use setika_geo::{
    Conic, ConicShape, ConicType, Construction, GeoObject, GeoValue, ObjectId, Point2,
};
use setika_num::fraction;

use crate::format::{decimal_text, unrounded};

use crate::{Session, ValueDto};

/// Største nevner i den eksakte visningen.
const DENOMINATOR: i64 = 10_000;
/// Så nær må en brøk være tallet for å gjelde for det.
const EXACT: f64 = 1e-11;

/// Det CAS-raden trenger å vite om et kjeglesnitt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConicDto {
    /// Likningen vises på generell form i stedet for standardform.
    pub general: bool,
    /// Hva standardformen viser, så bryteren i Innstillinger kan si det (D344). `None` når
    /// standardformen og den generelle formen er like; da vises ikke bryteren.
    pub standard: Option<ConicStandard>,
}

/// Hva standardformen til et kjeglesnitt viser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConicStandard {
    /// Sirkel: sentrum og radius.
    Radius,
    /// Ellipse og hyperbel: sentrum og halvakser.
    SemiAxes,
    /// Parabel: toppunktet.
    Vertex,
    /// Linjepar: produktet av linjene.
    Lines,
    /// Ett punkt: punktet.
    Point,
    /// Ingen punkter: den tomme mengden.
    Empty,
}

pub(crate) fn info(object: &GeoObject) -> Option<ConicDto> {
    let GeoValue::Conic(conic) = &object.value else { return None };
    let standard = match &conic.shape {
        ConicShape::Ellipse { .. } if conic.kind() == ConicType::Circle => ConicStandard::Radius,
        ConicShape::Ellipse { .. } | ConicShape::Hyperbola { .. } => ConicStandard::SemiAxes,
        ConicShape::Parabola { .. } => ConicStandard::Vertex,
        ConicShape::Lines(_) => ConicStandard::Lines,
        ConicShape::Point(_) => ConicStandard::Point,
        ConicShape::Empty => ConicStandard::Empty,
    };
    // Bryteren vises bare når den endrer likningen som vises (eksakt når den finnes).
    let shown = |general| {
        written(conic, general, Numbers::Exact).or_else(|| written(conic, general, Numbers::Shown))
    };
    let standard = (shown(false) != shown(true)).then_some(standard);
    Some(ConicDto { general: object.style.look.general_form, standard })
}

/// `v` som brøk med liten nevner.
fn rational(v: f64) -> Option<(i64, i64)> {
    fraction::rational(v, DENOMINATOR, EXACT)
}

/// Hvordan tallene i likningen skrives.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Numbers {
    /// Brøker med liten nevner; ellers finnes ikke formen.
    Exact,
    /// Desimaltallene eleven ser.
    Shown,
    /// Desimaltall med alle sifrene i figuren, for regning.
    All,
}

/// Teksten og LaTeX-en bygges side om side.
struct Writer {
    numbers: Numbers,
}

/// Et stykke tekst i begge former.
#[derive(Clone)]
struct Piece {
    text: String,
    latex: String,
}

impl Piece {
    fn same(s: impl Into<String>) -> Piece {
        let s = s.into();
        Piece { text: s.clone(), latex: s }
    }

    fn join(parts: &[Piece]) -> Piece {
        Piece {
            text: parts.iter().map(|p| p.text.as_str()).collect(),
            latex: parts.iter().map(|p| p.latex.as_str()).collect(),
        }
    }

    fn dto(self) -> ValueDto {
        ValueDto { text: self.text, latex: self.latex }
    }
}

fn zero(v: f64) -> bool {
    v.abs() < 1e-9
}

impl Writer {
    /// Et tall uten fortegn. `None` når den eksakte formen ikke finnes.
    fn magnitude(&self, v: f64) -> Option<Piece> {
        let v = v.abs();
        if self.numbers == Numbers::All {
            return Some(Piece::same(v.to_string()));
        }
        if self.numbers == Numbers::Shown {
            // Likningen skal kunne skrives inn igjen (skjermleser, redigering): ti siffer, ikke
            // dokumentets avrunding (`y^2 = -3(x - 0.333)` ga konstantleddet 0.999, ikke 1).
            let text = unrounded(|| decimal_text(v));
            let latex = match text.split_once("·10^") {
                Some((m, e)) => format!(r"{m} \cdot 10^{{{e}}}"),
                None => text.clone(),
            };
            return Some(Piece { text, latex });
        }
        let (p, q) = rational(v)?;
        Some(if q == 1 {
            Piece::same(p.to_string())
        } else {
            Piece { text: format!("{p}/{q}"), latex: format!(r"\frac{{{p}}}{{{q}}}") }
        })
    }

    /// Er tallet slik det vises, lik null eller én?
    fn shows_as(&self, v: f64, as_text: &str) -> bool {
        match self.magnitude(v) {
            Some(p) => p.text == as_text,
            None => false,
        }
    }

    /// Koeffisienten foran en faktor: `3x`, `x`, `(1/2)x`.
    fn scaled(&self, k: f64, factor: &Piece) -> Option<Piece> {
        if self.shows_as(k, "1") {
            return Some(factor.clone());
        }
        let number = self.magnitude(k)?;
        let text = if number.text.contains('/') || number.text.contains('·') {
            format!("({})", number.text)
        } else {
            number.text
        };
        let text = format!("{text}{}", factor.text);
        Some(Piece { text, latex: format!("{} {}", number.latex, factor.latex) })
    }

    /// Ledd med fortegn lagt etter hverandre; en tom sum er `0`.
    fn sum(&self, terms: &[(f64, Option<Piece>)]) -> Option<Piece> {
        let mut out: Vec<Piece> = Vec::new();
        for (k, factor) in terms {
            if zero(*k) {
                continue;
            }
            let body = match factor {
                Some(f) => self.scaled(*k, f)?,
                None => self.magnitude(*k)?,
            };
            let negative = *k < 0.0;
            let sign = match (out.is_empty(), negative) {
                (true, true) => "-",
                (true, false) => "",
                (false, true) => " - ",
                (false, false) => " + ",
            };
            out.push(Piece::join(&[Piece::same(sign), body]));
        }
        Some(if out.is_empty() { Piece::same("0") } else { Piece::join(&out) })
    }

    /// `x`, eller `(x - 2)` når det er forskjøvet.
    fn shifted(&self, name: &str, by: f64) -> Option<Piece> {
        if zero(by) {
            return Some(Piece::same(name));
        }
        let sum = self.sum(&[(1.0, Some(Piece::same(name))), (-by, None)])?;
        Some(Piece {
            text: format!("({})", sum.text),
            latex: setika_expr::fenced("(", ")", &sum.latex),
        })
    }

    fn squared(&self, base: &Piece) -> Piece {
        Piece { text: format!("{}^2", base.text), latex: format!("{}^{{2}}", base.latex) }
    }

    /// `base² / divisor`.
    fn over(&self, base: &Piece, divisor: f64) -> Option<Piece> {
        let square = self.squared(base);
        if self.shows_as(divisor, "1") {
            return Some(square);
        }
        let d = self.magnitude(divisor)?;
        let text = if d.text.contains('/') || d.text.contains('·') {
            format!("{}/({})", square.text, d.text)
        } else {
            format!("{}/{}", square.text, d.text)
        };
        Some(Piece { text, latex: format!(r"\frac{{{}}}{{{}}}", square.latex, d.latex) })
    }

    /// Koordinatene langs `axis` og på tvers, regnet fra `origin`, hver med tallet kvadratet må
    /// deles på for å bli kvadratet av avstanden.
    ///
    /// Dreide retninger skrives med koeffisienten én foran `x`: `u² = (x + m·y + c)² / (1 + m²)`.
    /// Da blir formen eksakt når stigningen `m` er en brøk, som i `x·y = 1`.
    fn coordinates(&self, origin: Point2, axis: Point2) -> Option<[(Piece, f64); 2]> {
        if zero(axis.y) {
            return Some([
                (self.shifted("x", origin.x)?, 1.0),
                (self.shifted("y", origin.y)?, 1.0),
            ]);
        }
        if zero(axis.x) {
            return Some([
                (self.shifted("y", origin.y)?, 1.0),
                (self.shifted("x", origin.x)?, 1.0),
            ]);
        }
        let along = |d: Point2| {
            let sum = self.sum(&[
                (1.0, Some(Piece::same("x"))),
                (d.y / d.x, Some(Piece::same("y"))),
                (-d.dot(origin) / d.x, None),
            ])?;
            let piece = Piece {
                text: format!("({})", sum.text),
                latex: setika_expr::fenced("(", ")", &sum.latex),
            };
            Some((piece, 1.0 / (d.x * d.x)))
        };
        Some([along(axis)?, along(axis.perp())?])
    }

    fn standard(&self, conic: &Conic) -> Option<Piece> {
        let equals = |left: Piece, right: Piece| Piece::join(&[left, Piece::same(" = "), right]);
        let one = || Piece::same("1");
        Some(match &conic.shape {
            ConicShape::Ellipse { center, a, .. } if conic.kind() == ConicType::Circle => {
                let x = self.squared(&self.shifted("x", center.x)?);
                let y = self.squared(&self.shifted("y", center.y)?);
                equals(Piece::join(&[x, Piece::same(" + "), y]), self.magnitude(a * a)?)
            }
            ConicShape::Ellipse { center, axis, a, b } => {
                let [(u, f), (v, g)] = self.coordinates(*center, *axis)?;
                let mut terms = [(u, a * a * f), (v, b * b * g)];
                // x-leddet først.
                if zero(axis.x) {
                    terms.swap(0, 1);
                }
                let [(u, a), (v, b)] = terms;
                equals(
                    Piece::join(&[self.over(&u, a)?, Piece::same(" + "), self.over(&v, b)?]),
                    one(),
                )
            }
            ConicShape::Hyperbola { center, axis, a, b } => {
                let [(u, f), (v, g)] = self.coordinates(*center, *axis)?;
                let left =
                    [self.over(&u, a * a * f)?, Piece::same(" - "), self.over(&v, b * b * g)?];
                equals(Piece::join(&left), one())
            }
            ConicShape::Parabola { vertex, axis, p } => {
                // (på tvers)² = 4p·(langs); fortegnet følger retningen parabelen åpner.
                let (along, across, sign) = if zero(axis.y) {
                    (("x", vertex.x), ("y", vertex.y), axis.x.signum())
                } else if zero(axis.x) {
                    (("y", vertex.y), ("x", vertex.x), axis.y.signum())
                } else {
                    let [(u, _), (v, g)] = self.coordinates(*vertex, *axis)?;
                    // v² = 4p·u, skrevet med de to formene som har én foran x.
                    let k = 4.0 * p * axis.x * g;
                    return Some(equals(self.squared(&v), self.sum(&[(k, Some(u))])?));
                };
                let left = self.squared(&self.shifted(across.0, across.1)?);
                let right = self.scaled(4.0 * p, &self.shifted(along.0, along.1)?)?;
                let right =
                    if sign < 0.0 { Piece::join(&[Piece::same("-"), right]) } else { right };
                equals(left, right)
            }
            ConicShape::Lines(lines) => {
                let sides = lines
                    .iter()
                    .map(|l| {
                        self.sum(&[
                            (l.a, Some(Piece::same("x"))),
                            (l.b, Some(Piece::same("y"))),
                            (l.c, None),
                        ])
                    })
                    .collect::<Option<Vec<_>>>()?;
                let left = match sides.as_slice() {
                    [only] => only.clone(),
                    many => Piece::join(
                        &many
                            .iter()
                            .map(|s| Piece {
                                text: format!("({})", s.text),
                                latex: setika_expr::fenced("(", ")", &s.latex),
                            })
                            .collect::<Vec<_>>(),
                    ),
                };
                equals(left, Piece::same("0"))
            }
            ConicShape::Point(p) => {
                let x = self.squared(&self.shifted("x", p.x)?);
                let y = self.squared(&self.shifted("y", p.y)?);
                equals(Piece::join(&[x, Piece::same(" + "), y]), Piece::same("0"))
            }
            ConicShape::Empty => Piece { text: "∅".to_owned(), latex: r"\emptyset".to_owned() },
        })
    }

    fn general(&self, conic: &Conic) -> Option<Piece> {
        let q = normalised(conic.q);
        let power = |t: &str, l: &str| Some(Piece { text: t.to_owned(), latex: l.to_owned() });
        let sum = self.sum(&[
            (q[0], power("x^2", "x^{2}")),
            (q[1], power("x y", "x y")),
            (q[2], power("y^2", "y^{2}")),
            (q[3], power("x", "x")),
            (q[4], power("y", "y")),
            (q[5], None),
        ])?;
        Some(Piece::join(&[sum, Piece::same(" = 0")]))
    }
}

/// Koeffisientene skalert så de blir små hele tall når forholdene mellom dem er brøker, ellers så
/// det første leddet får koeffisienten én. Det første leddet er positivt.
fn normalised(q: [f64; 6]) -> [f64; 6] {
    fraction::scale_to_integers(q, DENOMINATOR, EXACT)
}

fn written(conic: &Conic, general: bool, numbers: Numbers) -> Option<ValueDto> {
    let writer = Writer { numbers };
    let piece = if general { writer.general(conic) } else { writer.standard(conic) };
    piece.map(Piece::dto)
}

/// Likningen med desimaltall, på formen objektet er satt til.
pub(crate) fn decimal(object: &GeoObject, conic: &Conic) -> Option<ValueDto> {
    written(conic, object.style.look.general_form, Numbers::Shown)
}

/// Likningen med desimaltall med alle sifrene, for radene som regner med navnet.
pub(crate) fn full(object: &GeoObject) -> Option<ValueDto> {
    let GeoValue::Conic(c) = &object.value else { return None };
    written(c, object.style.look.general_form, Numbers::All)
}

/// Den eksakte likningen, når den finnes.
pub(crate) fn exact(object: &GeoObject) -> Option<ValueDto> {
    let GeoValue::Conic(c) = &object.value else { return None };
    written(c, object.style.look.general_form, Numbers::Exact)
}

/// Er den eksakte likningen `shown` den samme som kjeglesnittet `id` slik det er skrevet, opp til en
/// faktor? Brøkene i den eksakte formen er funnet fra flyttall (#46), så motoren avgjør det eksakt
/// mot likningen eleven skrev eller likningen bygd fra tallene i definisjonen
/// ([`Construction::exact_conic_equation`]): to kjeglesnitt er like når likningene står i samme
/// forhold i seks punkter som bestemmer et kjeglesnitt. `None` når kjeglesnittet ikke har en slik
/// likning (en glider i likningen, punkter som bare finnes med flyttall).
pub(crate) fn as_written(shown: &ValueDto, c: &Construction, id: ObjectId) -> Option<bool> {
    use setika_expr::BinaryOp::{Mul, Sub};
    let side = |e: &Expr| match e {
        Expr::Equation { lhs, rhs } => Some(Expr::binary(Sub, (**lhs).clone(), (**rhs).clone())),
        _ => None,
    };
    let w = c.exact_conic_equation(id)?;
    if w.free_symbols().iter().any(|s| s != "x" && s != "y") {
        return None;
    }
    let text = shown.text.split_once(": ").map_or(shown.text.as_str(), |(_, e)| e);
    let Some(g) = setika_expr::parse(text).ok().as_ref().and_then(side) else { return Some(false) };
    fn at(e: &Expr, (x, y): (i64, i64)) -> Expr {
        match e {
            Expr::Symbol(s) if s == "x" => Expr::int(x),
            Expr::Symbol(s) if s == "y" => Expr::int(y),
            other => other.map_children(|c| at(c, (x, y))),
        }
    }
    let zero = |e: Expr| setika_cas::decide(&Expr::equation(e, Expr::int(0)));
    const POINTS: [(i64, i64); 6] = [(0, 0), (1, 0), (2, 0), (0, 1), (0, 2), (1, 1)];
    let Some(r) = POINTS.into_iter().find(|p| zero(at(&g, *p)) == Some(false)) else {
        return Some(false);
    };
    let (gr, wr) = (at(&g, r), at(&w, r));
    Some(POINTS.into_iter().all(|p| {
        let left = Expr::binary(Mul, at(&g, p), wr.clone());
        let right = Expr::binary(Mul, at(&w, p), gr.clone());
        zero(Expr::binary(Sub, left, right)) == Some(true)
    }))
}

/// Standardformen som tekst som kan tolkes igjen, til skjermleseren.
pub(crate) fn equation_text(conic: &Conic) -> Option<String> {
    written(conic, false, Numbers::Shown).map(|v| v.text)
}

#[derive(Deserialize)]
struct Form {
    id: u64,
    general: bool,
}

impl Session {
    /// Vis likningen til et kjeglesnitt på generell form (`true`) eller standardform. `false`
    /// når objektet ikke er et kjeglesnitt.
    pub fn conic_form(&mut self, id: u64, general: bool) -> bool {
        let id = ObjectId(id);
        let found = |c: &Construction| {
            c.get(id).filter(|o| matches!(o.value, GeoValue::Conic(_))).map(|o| o.style.clone())
        };
        let Some(mut style) = found(&self.surface.construction) else { return false };
        self.end_gesture();
        style.look.general_form = general;
        self.surface.construction.set_style(id, style).is_ok()
    }
}

/// Er kommandoen en av modulens?
pub(crate) fn rpc(session: &mut Session, command: &str, args: Value) -> Result<Value, Message> {
    match command {
        "conic_form" => {
            let a: Form = arguments(args)?;
            reply::<bool>(session.conic_form(a.id, a.general))
        }
        other => Err(msg!("rpc.unknownCommand", name = other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::eval;
    use crate::{DrawItem, InputResult, ObjectDto, ObjectKind, Viewport};

    #[track_caller]
    fn ok(s: &mut Session, text: &str) -> ObjectDto {
        match eval(s, text) {
            InputResult::Ok { object } => *object,
            error => panic!("{text}: {error:?}"),
        }
    }

    fn shown(s: &mut Session, text: &str) -> (Option<String>, String) {
        let o = ok(s, text);
        assert_eq!(o.kind, ObjectKind::Conic, "{text}");
        // Står formen alt i definisjonen, gjentas den ikke.
        let decimal = o.decimal_value.map_or_else(|| o.text.clone(), |v| v.text);
        (o.exact_value.map(|v| v.text), decimal)
    }

    #[test]
    fn standard_forms() {
        let mut s = Session::new();
        let cases = [
            ("x^2/9 + y^2/4 = 1", "x^2/9 + y^2/4 = 1"),
            ("4x^2 + 9y^2 - 16x + 18y - 11 = 0", "(x - 2)^2/9 + (y + 1)^2/4 = 1"),
            ("x^2 + y^2 + 2x - 3 = 0", "(x + 1)^2 + y^2 = 4"),
            ("y^2 = 4x", "y^2 = 4x"),
            ("x^2 + 2x + 4y = 0", "(x + 1)^2 = -4(y - 1/4)"),
            ("x^2 - y^2/4 = 1", "x^2 - y^2/4 = 1"),
            ("y^2 - x^2 = 4", "y^2/4 - x^2/4 = 1"),
            ("x^2 = y^2", "(x + y)(x - y) = 0"),
        ];
        for (input, expected) in cases {
            let (exact, decimal) = shown(&mut s, input);
            match exact {
                Some(found) => assert_eq!(found, expected, "{input}"),
                // Står formen alt i definisjonen, gjentas den ikke.
                None if input == expected => {
                    let typed = setika_expr::parse(expected).unwrap();
                    assert_eq!(decimal, setika_expr::to_text(&typed), "{input}");
                }
                // Linjene har irrasjonale normaler og vises med desimaltall.
                None => assert!(input == "x^2 = y^2" && decimal.ends_with("= 0"), "{input}"),
            }
        }
        // Dreid 45°: eksakt.
        let (exact, _) = shown(&mut s, "x y = 1");
        assert_eq!(exact.as_deref(), Some("(x + y)^2/4 - (x - y)^2/4 = 1"));
        // Irrasjonale akser vises bare med desimaltall.
        let (exact, decimal) = shown(&mut s, "x^2 + x y + 2y^2 = 1");
        assert_eq!(exact, None);
        assert!(decimal.ends_with("= 1"), "{decimal}");
    }

    #[test]
    fn shown_equations_can_be_typed_again() {
        // Med dokumentets standard (tre desimaler), ikke ti sifre.
        let mut s = Session::new();
        for input in [
            "x^2/9 + y^2/4 = 1",
            "x y = 1",
            "2x^2 + x y + y^2 - 3x = 5",
            "y^2 = -3x + 1",
            "x^2 - 2x y + y^2 - 3x - y = 2",
            "x^2 + 4x y + 4y^2 + y = 0",
            "x^2 - x y - y^2 + x = 3",
        ] {
            let o = ok(&mut s, input);
            let id = o.id;
            for general in [false, true] {
                assert!(s.conic_form(id, general));
                let o = s.objects().into_iter().find(|o| o.id == id).unwrap();
                assert_eq!(o.conic.as_ref().unwrap().general, general);
                let text = o.decimal_value.map_or_else(|| o.text.clone(), |v| v.text);
                let again = ok(&mut s, &text);
                let c = s.construction();
                let value = |id: u64| match c.value(ObjectId(id)) {
                    Some(GeoValue::Conic(c)) => c.clone(),
                    other => panic!("{other:?}"),
                };
                let (a, b) = (value(id), value(again.id));
                assert_eq!(a.kind(), b.kind(), "{input} → {text}");
                for t in [0.3, 1.9, 4.4] {
                    let p = a.point_at(t).unwrap();
                    assert!(b.distance(p).unwrap() < 1e-6, "{input} → {text}");
                }
            }
        }
    }

    /// Bryteren i Innstillinger sier hva standardformen viser (D344).
    #[test]
    fn the_standard_form_is_named_by_the_kind_of_conic() {
        let mut s = Session::new();
        for (text, standard) in [
            ("(x - 1)^2 + y^2 = 4", Some(ConicStandard::Radius)),
            ("x^2/9 + y^2/4 = 1", Some(ConicStandard::SemiAxes)),
            ("x^2/9 - y^2/4 = 1", Some(ConicStandard::SemiAxes)),
            ("y^2 = 4x", Some(ConicStandard::Vertex)),
            ("(y - 1)^2 = 4(x - 2)", Some(ConicStandard::Vertex)),
            ("x^2 - y^2 = 0", Some(ConicStandard::Lines)),
            ("(x - 1)^2 + (y - 2)^2 = 0", Some(ConicStandard::Point)),
        ] {
            assert_eq!(ok(&mut s, text).conic.unwrap().standard, standard, "{text}");
        }
        // Den tomme mengden står som ∅ på standardform og som likning på generell form.
        assert_eq!(
            ok(&mut s, "x^2 + y^2 = -1").conic.unwrap().standard,
            Some(ConicStandard::Empty)
        );
        // Gir begge formene samme likning (punktet i origo), endrer bryteren ingenting og vises ikke.
        assert_eq!(ok(&mut s, "x^2 + y^2 = 0").conic.unwrap().standard, None);
    }

    #[test]
    fn general_form_and_toggle() {
        let mut s = Session::new();
        let o = ok(&mut s, "x^2/9 + y^2/4 = 1");
        assert!(o.conic.is_some());
        assert!(s.conic_form(o.id, true));
        let o = s.objects().remove(0);
        assert_eq!(o.exact_value.unwrap().text, "4x^2 + 9y^2 - 36 = 0");
        assert!(s.undo());
        assert!(!s.objects().remove(0).conic.unwrap().general);
        let a = ok(&mut s, "A = (0, 0)");
        assert!(!s.conic_form(a.id, true));
    }

    /// CAS-raden som eier kjeglesnittet, viser formen valgt i radmenyen (spor M1). En figurrad
    /// svarer alltid med likningen.
    #[test]
    fn cas_rows_follow_the_form() {
        use crate::{CasMode, CasResult};
        let mut s = Session::new();
        for (row, text) in [
            "x^2/9 + y^2/4 = 1",
            "F := (-2, 0)",
            "G := (2, 0)",
            "P := (0, 2)",
            "k := Ellipse(F, G, P)",
        ]
        .iter()
        .enumerate()
        {
            assert!(matches!(s.cas_eval(row + 1, text, CasMode::Exact), CasResult::Ok { .. }));
        }
        let output = |s: &Session, row: usize| s.cas_rows()[row - 1].output.clone().unwrap().text;
        assert_eq!(output(&s, 1), "c: x^2/9 + y^2/4 = 1");
        assert_eq!(output(&s, 5), "x^2/8 + y^2/4 = 1");
        let id = |s: &Session, row: usize| s.cas_rows()[row - 1].object.unwrap();
        assert!(s.conic_form(id(&s, 1), true));
        assert!(s.conic_form(id(&s, 5), true));
        assert_eq!(output(&s, 1), "c: 4x^2 + 9y^2 - 36 = 0");
        assert_eq!(output(&s, 5), "x^2 + 2y^2 - 8 = 0");
        assert!(s.undo());
        assert_eq!(output(&s, 5), "x^2/8 + y^2/4 = 1");
        assert!(s.conic_form(id(&s, 1), false));
        assert_eq!(output(&s, 1), "c: x^2/9 + y^2/4 = 1");
    }

    #[test]
    fn drawn_exactly() {
        let mut s = Session::new();
        let vp = Viewport {
            xmin: -8.0,
            xmax: 8.0,
            ymin: -6.0,
            ymax: 6.0,
            width_px: 800.0,
            height_px: 600.0,
        };
        let lines = |s: &Session, id: u64| {
            s.draw_list("graphics", &vp)
                .items
                .into_iter()
                .filter_map(|i| match i {
                    DrawItem::Polyline { points, object, .. } if object == Some(id) => Some(points),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let e = ok(&mut s, "x^2/9 + y^2/4 = 1");
        let drawn = lines(&s, e.id);
        assert_eq!(drawn.len(), 1);
        assert_eq!(drawn[0].first(), drawn[0].last());
        assert!(
            drawn[0].iter().all(|p| (p[0] * p[0] / 9.0 + p[1] * p[1] / 4.0 - 1.0).abs() < 1e-9)
        );
        let h = ok(&mut s, "x y = 1");
        assert_eq!(lines(&s, h.id).len(), 2);
        // Et enkelt punkt tegnes som et merke.
        let dot = ok(&mut s, "x^2 + y^2 = 0");
        assert!(
            s.draw_list("graphics", &vp)
                .items
                .iter()
                .any(|i| matches!(i, DrawItem::Point { object, .. } if *object == Some(dot.id)))
        );
    }

    #[test]
    fn saved_with_the_chosen_form() {
        let mut s = Session::new();
        for text in [
            "F = (-3, 0)",
            "G = (3, 0)",
            "P = (0, 4)",
            "k = Ellipse(F, G, P)",
            "x y = 1",
            "A = (0, -5)",
            "B = (1, -5)",
            "d = Linje(A, B)",
            "p = Parabel(F, d)",
            "h = Hyperbel(F, G, 2)",
            "Brennpunkt(k)",
            "Aksepunkt(k)",
            "Asymptote(h)",
            "Styrelinje(p)",
            "Akse(h)",
            "ε = Eksentrisitet(k)",
            "Polarlinje(P, h)",
            "Q = (2, 7)",
            "Kjeglesnitt(F, G, P, A, Q)",
        ] {
            ok(&mut s, text);
        }
        let k = s.objects().into_iter().find(|o| o.name.as_deref() == Some("k")).unwrap();
        assert!(s.conic_form(k.id, true));
        let bytes = setika_doc::to_bytes(&s.to_document().unwrap()).unwrap();
        let document = setika_doc::from_bytes(&bytes).unwrap();
        let mut copy = Session::new();
        copy.load_document(&document).unwrap();
        let strip = |s: &Session| {
            s.objects()
                .into_iter()
                .map(|o| (o.name, o.text, o.kind, o.conic, o.decimal_value, o.exact_value))
                .collect::<Vec<_>>()
        };
        assert_eq!(strip(&copy), strip(&s));
    }
}
