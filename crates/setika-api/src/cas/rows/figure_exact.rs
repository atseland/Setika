//! Eksakt form for punktene, linjene og sirklene figurkommandoene lager av punkter skrevet med hele
//! tall og brøker: brennpunkt, aksepunkt og akse til en ellipse eller hyperbel gitt ved
//! brennpunktene, tyngdepunkt, sentrum i den omskrevne sirkelen, sirkelen gjennom tre punkter og
//! passeren (#8 (d)). Formelen gir et uttrykk motoren forenkler; svaret gjelder bare når det
//! stemmer med objektet i figuren, så en formel som ikke passer gir `None` (og desimaltall med ≈),
//! aldri et galt `=`. Eier ikke visningen av svaret.

use super::measure::{exact_form, only_whole_numbers, plane_point};
use crate::cas::engine;
use setika_expr::BinaryOp::{Add, Div, Mul, Pow, Sub};
use setika_expr::Expr;
use setika_geo::{
    ConicDef, Construction, Definition as Built, GeoObject, GeoValue, ObjectId, ShapeDef,
};

/// Det eksakte punktet eller den eksakte linjen for `object`, når kommandoen er en av dem modulen
/// kjenner og alt den bygger på er skrevet med hele tall og brøker.
pub(super) fn exact_part(
    c: &Construction,
    object: &GeoObject,
    cas: &engine::SymbolicCas,
) -> Option<Expr> {
    let candidates = match &object.definition {
        Built::Conic(ConicDef::Focus { conic, .. }) => focal(c, *conic)?.foci(),
        Built::Conic(ConicDef::Vertex { conic, .. }) => focal(c, *conic)?.vertices(),
        Built::Conic(ConicDef::Axis { conic, .. }) => focal(c, *conic)?.axes(),
        Built::Shape(ShapeDef::Centroid { points }) => vec![centroid(&forms(c, points)?)],
        Built::Shape(ShapeDef::CentroidPolygon { polygon }) => {
            let Expr::Call { args, .. } = exact_form(c, *polygon)? else { return None };
            vec![polygon_centroid(&args)?]
        }
        Built::Shape(ShapeDef::Circumcenter { points }) => {
            vec![circumcenter(&forms(c, points)?)?]
        }
        Built::Inline(def) => {
            let Some(Expr::List(args)) = object.definition.expr() else { return None };
            let points = args
                .iter()
                .map(|a| plane_point(c, a).filter(only_whole_numbers))
                .collect::<Option<Vec<_>>>();
            match def.tool() {
                "Centroid" => vec![centroid(&points?)],
                "Circumcenter" => vec![circumcenter(&points?)?],
                // `Tyngdepunkt(Mangekant(A, B, C))`: mangekanten står i kallet.
                "CentroidPolygon" => {
                    let corners = match args.first()? {
                        Expr::Symbol(s) => match exact_form(c, c.find(s)?)? {
                            Expr::Call { args, .. } => args,
                            _ => return None,
                        },
                        Expr::Call { args, .. } => {
                            args.iter().map(|a| plane_point(c, a)).collect::<Option<Vec<_>>>()?
                        }
                        _ => return None,
                    };
                    if !corners.iter().all(only_whole_numbers) {
                        return None;
                    }
                    vec![polygon_centroid(&corners)?]
                }
                _ => return None,
            }
        }
        _ => return None,
    };
    candidates.into_iter().find_map(|candidate| fitted(c, object, candidate, cas))
}

/// Sentrum og kvadratet av radien til sirkelen `object` gjennom tre punkter (`Sirkel(A, B, C)`,
/// `OmskrevetSirkel`) eller laget med passer, eksakt og kontrollert mot figuren.
pub(super) fn exact_circle(c: &Construction, object: &GeoObject) -> Option<(Vec<Expr>, Expr)> {
    let GeoValue::Circle { center, radius } = &object.value else { return None };
    let (m, squared) = match &object.definition {
        Built::CircleThreePoints { a, b, c: third } => {
            let points = forms(c, &[*a, *b, *third])?;
            let m = circumcenter(&points)?;
            let squared = distance_squared(&m, &points[0])?;
            (m, squared)
        }
        Built::Shape(ShapeDef::Compass { points: [a, b, m] }) => {
            let points = forms(c, &[*a, *b, *m])?;
            (points[2].clone(), distance_squared(&points[0], &points[1])?)
        }
        Built::Shape(ShapeDef::CompassSegment { segment, center }) => {
            let Built::Segment { a, b } = &c.get(*segment)?.definition else { return None };
            let points = forms(c, &[*a, *b, *center])?;
            (points[2].clone(), distance_squared(&points[0], &points[1])?)
        }
        Built::Inline(def) if matches!(def.tool(), "CircleThreePoints" | "Compass") => {
            let Some(Expr::List(args)) = object.definition.expr() else { return None };
            let points = args.iter().map(|a| plane_point(c, a)).collect::<Option<Vec<_>>>()?;
            if !points.iter().all(only_whole_numbers) || points.len() != 3 {
                return None;
            }
            if def.tool() == "Compass" {
                (points[2].clone(), distance_squared(&points[0], &points[1])?)
            } else {
                let m = circumcenter(&points)?;
                let squared = distance_squared(&m, &points[0])?;
                (m, squared)
            }
        }
        _ => return None,
    };
    let Expr::Tuple(m) = m else { return None };
    let close = |e: &Expr, want: f64| close(c, e, want);
    (close(&m[0], center.x) && close(&m[1], center.y) && close(&squared, radius * radius))
        .then_some((m, squared))
}

/// Det eksakte tallet figuren måler for `object` (#8 (d)): lengden av et linjestykke
/// (`Linjestykke(A, B)`, `Medianlinje(A, B, C)`) og en halvsirkel, og volumet av en kule, sylinder
/// eller kjegle. Bare når alt er skrevet med hele tall og brøker, og kontrollert mot figuren.
pub(crate) fn exact_number(
    c: &Construction,
    object: &GeoObject,
    cas: &engine::SymbolicCas,
) -> Option<Expr> {
    if let GeoValue::Space(setika_geo::SpaceValue::Solid(_)) = &object.value {
        return cas.simplify(&super::measure::exact_volume(c, object)?);
    }
    let (p, q, figure) = match (&object.definition, &object.value) {
        (Built::Segment { a, b }, GeoValue::Segment { start, end }) => {
            let points = forms(c, &[*a, *b])?;
            (points[0].clone(), points[1].clone(), start.distance(*end))
        }
        (Built::Shape(ShapeDef::Median { points }), GeoValue::Segment { start, end }) => {
            let points = forms(c, points)?;
            let half = |i: usize| {
                let (x, y) = (coordinates(&points[1])?, coordinates(&points[2])?);
                let (u, v) = if i == 0 { (x.0, y.0) } else { (x.1, y.1) };
                Some(bin(Div, bin(Add, u, v), Expr::int(2)))
            };
            (points[0].clone(), Expr::Tuple(vec![half(0)?, half(1)?]), start.distance(*end))
        }
        (Built::Inline(def), GeoValue::Segment { start, end }) if def.tool() == "Segment" => {
            let Some(Expr::List(args)) = object.definition.expr() else { return None };
            let point = |i: usize| plane_point(c, args.get(i)?).filter(only_whole_numbers);
            (point(0)?, point(1)?, start.distance(*end))
        }
        (Built::Shape(ShapeDef::Semicircle { points }), GeoValue::Arc(arc)) => {
            let points = forms(c, points)?;
            (points[0].clone(), points[1].clone(), arc.length())
        }
        _ => return None,
    };
    let mut length = Expr::call("sqrt", vec![distance_squared(&p, &q)?]);
    if matches!(object.value, GeoValue::Arc(_)) {
        // Halve omkretsen av sirkelen med linjestykket som diameter.
        let pi = Expr::Constant(setika_expr::Constant::Pi);
        length = bin(Div, bin(Mul, pi, length), Expr::int(2));
    }
    close(c, &length, figure).then_some(())?;
    cas.simplify(&length)
}

/// Punktene `ids` som tallpar skrevet med hele tall og brøker.
fn forms(c: &Construction, ids: &[ObjectId]) -> Option<Vec<Expr>> {
    let points = ids.iter().map(|id| exact_form(c, *id)).collect::<Option<Vec<_>>>()?;
    points.iter().all(|p| matches!(p, Expr::Tuple(items) if items.len() == 2)).then_some(())?;
    points.iter().all(only_whole_numbers).then_some(points)
}

/// Kandidaten forenklet, når den er objektet i figuren: et punkt med samme koordinater, eller en
/// linje (`Linje(P, Q)`) som går gjennom begge punktene og er objektets linje.
fn fitted(
    c: &Construction,
    object: &GeoObject,
    candidate: Expr,
    cas: &engine::SymbolicCas,
) -> Option<Expr> {
    match (&candidate, &object.value) {
        (Expr::Tuple(items), GeoValue::Point(p)) => {
            (close(c, &items[0], p.x) && close(c, &items[1], p.y)).then_some(())?;
            cas.simplify(&candidate)
        }
        (Expr::Call { args, .. }, GeoValue::Line(line)) => {
            let l = line.linear();
            let unit = l.dir.unit()?;
            let on_line = |e: &Expr| {
                let Expr::Tuple(items) = e else { return false };
                let (Ok(x), Ok(y)) = (c.eval(&items[0]), c.eval(&items[1])) else { return false };
                let away = (x - l.origin.x) * unit.y - (y - l.origin.y) * unit.x;
                away.abs() <= 1e-9 * (1.0 + x.abs() + y.abs())
            };
            let [p, q] = args.as_slice() else { return None };
            (on_line(p) && on_line(q)).then_some(())?;
            let (p, q) = (cas.simplify(p)?, cas.simplify(q)?);
            setika_cas::plane_line(&p, &q).ok().flatten()
        }
        _ => None,
    }
}

/// Er tallet `e` lik `want`, med plass til avrundingen i flyttallene figuren regner med?
fn close(c: &Construction, e: &Expr, want: f64) -> bool {
    c.eval(e).is_ok_and(|got| (got - want).abs() <= 1e-9 * (1.0 + want.abs()))
}

fn bin(op: setika_expr::BinaryOp, a: Expr, b: Expr) -> Expr {
    Expr::binary(op, a, b)
}

fn coordinates(p: &Expr) -> Option<(Expr, Expr)> {
    match p {
        Expr::Tuple(items) if items.len() == 2 => Some((items[0].clone(), items[1].clone())),
        _ => None,
    }
}

fn distance_squared(p: &Expr, q: &Expr) -> Option<Expr> {
    let ((px, py), (qx, qy)) = (coordinates(p)?, coordinates(q)?);
    let square = |e: Expr| bin(Pow, e, Expr::int(2));
    Some(bin(Add, square(bin(Sub, qx, px)), square(bin(Sub, qy, py))))
}

/// Snittet av hjørnene i trekanten.
fn centroid(points: &[Expr]) -> Expr {
    let sum = |i: usize| {
        points
            .iter()
            .filter_map(|p| coordinates(p).map(|(x, y)| if i == 0 { x } else { y }))
            .reduce(|a, b| bin(Add, a, b))
            .unwrap_or(Expr::int(0))
    };
    let n = Expr::int(i64::try_from(points.len()).unwrap_or(1));
    Expr::Tuple(vec![bin(Div, sum(0), n.clone()), bin(Div, sum(1), n)])
}

/// Tyngdepunktet i flaten: `Σ (p + q)(p × q) / (6A)` over sidene, der `A` er det fortegnsbestemte
/// arealet. En flate uten areal gir `None`; figuren bruker da snittet av hjørnene.
fn polygon_centroid(corners: &[Expr]) -> Option<Expr> {
    let corners = corners.iter().map(coordinates).collect::<Option<Vec<_>>>()?;
    if corners.len() < 3 {
        return None;
    }
    let mut cross_sum = Vec::new();
    let mut sx = Vec::new();
    let mut sy = Vec::new();
    for (i, (px, py)) in corners.iter().enumerate() {
        let (qx, qy) = &corners[(i + 1) % corners.len()];
        let cross = bin(Sub, bin(Mul, px.clone(), qy.clone()), bin(Mul, qx.clone(), py.clone()));
        sx.push(bin(Mul, bin(Add, px.clone(), qx.clone()), cross.clone()));
        sy.push(bin(Mul, bin(Add, py.clone(), qy.clone()), cross.clone()));
        cross_sum.push(cross);
    }
    let total = |terms: Vec<Expr>| terms.into_iter().reduce(|a, b| bin(Add, a, b));
    let twice_area = total(cross_sum)?;
    if setika_expr::eval_f64(&twice_area, &setika_expr::EmptyEnv).ok()?.abs() < 1e-12 {
        return None;
    }
    let denominator = bin(Mul, Expr::int(3), twice_area);
    Some(Expr::Tuple(vec![
        bin(Div, total(sx)?, denominator.clone()),
        bin(Div, total(sy)?, denominator),
    ]))
}

/// Sentrum i sirkelen gjennom tre punkter. Punkter på en linje gir `None`.
fn circumcenter(points: &[Expr]) -> Option<Expr> {
    let [a, b, c] = points else { return None };
    let ((ax, ay), (bx, by), (cx, cy)) = (coordinates(a)?, coordinates(b)?, coordinates(c)?);
    let sub = |u: &Expr, v: &Expr| bin(Sub, u.clone(), v.clone());
    let mul = |u: Expr, v: Expr| bin(Mul, u, v);
    let norm = |x: &Expr, y: &Expr| {
        bin(Add, bin(Pow, x.clone(), Expr::int(2)), bin(Pow, y.clone(), Expr::int(2)))
    };
    let d = mul(
        Expr::int(2),
        bin(
            Add,
            bin(Add, mul(ax.clone(), sub(&by, &cy)), mul(bx.clone(), sub(&cy, &ay))),
            mul(cx.clone(), sub(&ay, &by)),
        ),
    );
    if setika_expr::eval_f64(&d, &setika_expr::EmptyEnv).ok()?.abs() < 1e-12 {
        return None;
    }
    let (na, nb, nc) = (norm(&ax, &ay), norm(&bx, &by), norm(&cx, &cy));
    let ux = bin(
        Add,
        bin(Add, mul(na.clone(), sub(&by, &cy)), mul(nb.clone(), sub(&cy, &ay))),
        mul(nc.clone(), sub(&ay, &by)),
    );
    let uy =
        bin(Add, bin(Add, mul(na, sub(&cx, &bx)), mul(nb, sub(&ax, &cx))), mul(nc, sub(&bx, &ax)));
    Some(Expr::Tuple(vec![bin(Div, ux, d.clone()), bin(Div, uy, d)]))
}

/// En ellipse eller hyperbel gitt ved brennpunktene `f1` og `f2` og halvaksen `a`: den store
/// halvaksen for ellipsen, den halve hovedaksen for hyperbelen.
struct Focal {
    f1: (Expr, Expr),
    f2: (Expr, Expr),
    a: Expr,
    ellipse: bool,
}

/// Brennpunktene og halvaksen til kjeglesnittet `id`, når det er gitt ved brennpunktene og alt er
/// skrevet med hele tall og brøker (en glider står med verdien sin).
fn focal(c: &Construction, id: ObjectId) -> Option<Focal> {
    let conic = c.get(id)?;
    let expanded = |a: &Expr| {
        let a = setika_geo::symbolic::expand(a, &setika_geo::symbolic::lookup(c)).ok()?;
        only_whole_numbers(&a).then_some(a)
    };
    let (f1, f2, a, ellipse) = match &conic.definition {
        Built::Conic(ConicDef::EllipseRadius { f1, f2, a }) => {
            (forms(c, &[*f1])?, forms(c, &[*f2])?, expanded(a)?, true)
        }
        Built::Conic(ConicDef::HyperbolaRadius { f1, f2, a }) => {
            (forms(c, &[*f1])?, forms(c, &[*f2])?, expanded(a)?, false)
        }
        Built::Conic(ConicDef::EllipsePoint { f1, f2, point })
        | Built::Conic(ConicDef::HyperbolaPoint { f1, f2, point }) => {
            let ellipse = matches!(conic.definition, Built::Conic(ConicDef::EllipsePoint { .. }));
            let points = forms(c, &[*f1, *f2, *point])?;
            let root = |q: &Expr| Some(Expr::call("sqrt", vec![distance_squared(&points[2], q)?]));
            let (d1, d2) = (root(&points[0])?, root(&points[1])?);
            let a = if ellipse {
                bin(Div, bin(Add, d1, d2), Expr::int(2))
            } else {
                bin(Div, Expr::call("abs", vec![bin(Sub, d1, d2)]), Expr::int(2))
            };
            (vec![points[0].clone()], vec![points[1].clone()], a, ellipse)
        }
        _ => return None,
    };
    let (f1, f2) = (coordinates(&f1[0])?, coordinates(&f2[0])?);
    // To like brennpunkter (en sirkel) har ingen retning å regne aksene fra.
    let gap = distance_squared(
        &Focal::point(f1.0.clone(), f1.1.clone()),
        &Focal::point(f2.0.clone(), f2.1.clone()),
    )?;
    if c.eval(&gap).ok()? <= 0.0 {
        return None;
    }
    Some(Focal { f1, f2, a, ellipse })
}

impl Focal {
    fn point(x: Expr, y: Expr) -> Expr {
        Expr::Tuple(vec![x, y])
    }

    fn foci(&self) -> Vec<Expr> {
        vec![
            Self::point(self.f1.0.clone(), self.f1.1.clone()),
            Self::point(self.f2.0.clone(), self.f2.1.clone()),
        ]
    }

    /// Midtpunktet og vektoren fra `f1` til `f2`.
    fn frame(&self) -> ((Expr, Expr), (Expr, Expr)) {
        let half = |u: &Expr, v: &Expr| bin(Div, bin(Add, u.clone(), v.clone()), Expr::int(2));
        let m = (half(&self.f1.0, &self.f2.0), half(&self.f1.1, &self.f2.1));
        let d = (
            bin(Sub, self.f2.0.clone(), self.f1.0.clone()),
            bin(Sub, self.f2.1.clone(), self.f1.1.clone()),
        );
        (m, d)
    }

    /// `m ± (t/|d|)·v` for retningen `v`.
    fn along(m: &(Expr, Expr), v: &(Expr, Expr), length: &Expr, t: &Expr) -> [Expr; 2] {
        let step = |x: &Expr| bin(Div, bin(Mul, t.clone(), x.clone()), length.clone());
        let at =
            |op| Self::point(bin(op, m.0.clone(), step(&v.0)), bin(op, m.1.clone(), step(&v.1)));
        [at(Sub), at(Add)]
    }

    /// Toppunktene på hovedaksen, og for ellipsen også på lilleaksen, med `b = sqrt(a² - (|d|/2)²)`.
    fn vertices(&self) -> Vec<Expr> {
        let (m, d) = self.frame();
        let squared =
            bin(Add, bin(Pow, d.0.clone(), Expr::int(2)), bin(Pow, d.1.clone(), Expr::int(2)));
        let length = Expr::call("sqrt", vec![squared.clone()]);
        let mut out = Self::along(&m, &d, &length, &self.a).to_vec();
        if self.ellipse {
            let b = Expr::call(
                "sqrt",
                vec![bin(
                    Sub,
                    bin(Pow, self.a.clone(), Expr::int(2)),
                    bin(Div, squared, Expr::int(4)),
                )],
            );
            let perp = (Expr::negate(d.1), d.0);
            out.extend(Self::along(&m, &perp, &length, &b));
        }
        out
    }

    /// Hovedaksen og lilleaksen, som `Linje(P, Q)`.
    fn axes(&self) -> Vec<Expr> {
        let (m, d) = self.frame();
        let line = |v: (Expr, Expr)| {
            let to = Self::point(bin(Add, m.0.clone(), v.0), bin(Add, m.1.clone(), v.1));
            Expr::call(
                setika_expr::commands::norwegian(setika_expr::commands::Op::Space(
                    setika_expr::commands::SpaceOp::Line,
                )),
                vec![Self::point(m.0.clone(), m.1.clone()), to],
            )
        };
        let perp = (Expr::negate(d.1.clone()), d.0.clone());
        vec![line(d), line(perp)]
    }
}
