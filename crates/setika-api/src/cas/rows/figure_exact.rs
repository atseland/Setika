//! Eksakt form for punktene, linjene og sirklene figurkommandoene lager av punkter skrevet med
//! tall (hele tall, brøker og desimaltall, ikke røtter): brennpunkt, aksepunkt, akse, asymptote og
//! styrelinje til et kjeglesnitt gitt ved brennpunktene eller ved en likning uten `xy`-ledd (#8),
//! tyngdepunkt, sentrum i den omskrevne sirkelen,
//! sirkelen gjennom tre punkter, passeren, hjørner, speiling, rotasjon, forskyvning og forstørring
//! av punkter, og lengder, areal og volum (#8 (d)). Et konstruert punkt med slike koordinater
//! regnes som skrevet ([`super::measure::exact_form`]). Formelen gir et uttrykk motoren forenkler;
//! svaret gjelder bare når det stemmer med objektet i figuren, så en formel som ikke passer gir
//! `None` (og desimaltall med ≈), aldri et galt `=`. Eier ikke visningen av svaret.

use super::measure::{
    circle_parts, exact_form, in_written_form, only_whole_numbers, only_written_numbers,
    plane_point, space_form,
};
use crate::cas::engine;
use setika_expr::BinaryOp::{Add, Div, Mul, Pow, Sub};
use setika_expr::Expr;
use setika_expr::commands::{self, Op};
use setika_geo::{
    ConicDef, Construction, Definition as Built, GeoObject, GeoValue, ObjectId, ObjectKind,
    ShapeDef, Sliders,
};

/// Det eksakte punktet eller den eksakte linjen for `object`, når kommandoen er en av dem modulen
/// kjenner og alt den bygger på er skrevet med tall.
pub(super) fn exact_part(
    c: &Construction,
    object: &GeoObject,
    cas: &engine::SymbolicCas,
) -> Option<Expr> {
    exact_part_written(c, object, cas).map(|(exact, _)| exact)
}

/// Som [`exact_part`], og om formelen bygger på desimaltall: da står svaret med desimaler, og et
/// punkt som blir hele tall (`(1, 7)`), skal fortsatt gi desimaler videre.
pub(super) fn exact_part_written(
    c: &Construction,
    object: &GeoObject,
    cas: &engine::SymbolicCas,
) -> Option<(Expr, bool)> {
    let candidates = candidates(c, object, cas)?;
    let decimal = candidates.iter().any(setika_cas::has_decimal);
    // Treffet må være entydig: ligger to kandidater innenfor toleransen (to aksepunkter tett i
    // forhold til størrelsen på koordinatene), vet vi ikke hvilken figuren har, og svaret får ≈.
    let exact =
        only_one(candidates.into_iter().filter_map(|candidate| fitted(c, object, candidate, cas)))?;
    Some((exact, decimal))
}

/// Formlene for `object` som kan være punktet eller linjen i figuren.
fn candidates(
    c: &Construction,
    object: &GeoObject,
    cas: &engine::SymbolicCas,
) -> Option<Vec<Expr>> {
    let is_point = matches!(object.value, GeoValue::Point(_));
    let candidates = match &object.definition {
        Built::Conic(ConicDef::Focus { conic, .. }) => on_conic(c, "ConicFocus", *conic)?,
        Built::Conic(ConicDef::Vertex { conic, .. }) => on_conic(c, "ConicVertex", *conic)?,
        Built::Conic(ConicDef::Axis { conic, .. }) => on_conic(c, "ConicAxis", *conic)?,
        Built::Conic(ConicDef::Asymptote { conic, .. }) => on_conic(c, "ConicAsymptote", *conic)?,
        Built::Conic(ConicDef::Directrix { conic, .. }) => on_conic(c, "ConicDirectrix", *conic)?,
        Built::Intersection { a, b, .. } => {
            let [a, b] = [a, b].map(|id| Some(Expr::symbol(c.get(*id)?.name.clone())));
            circles_meet(c, &a?, &b?)?
        }
        Built::Shape(ShapeDef::Centroid { points }) => vec![centroid(&forms(c, points)?)],
        Built::Shape(ShapeDef::CentroidPolygon { polygon }) => {
            vec![polygon_centroid(&corners(c, *polygon)?)?]
        }
        Built::Shape(ShapeDef::Circumcenter { points }) => {
            vec![circumcenter(&forms(c, points)?)?]
        }
        Built::Shape(ShapeDef::Incenter { points }) => vec![incenter(&forms(c, points)?)?],
        Built::Center { object } => {
            let ((x, y), _) = focal(c, *object)?.frame();
            vec![Expr::Tuple(vec![x, y])]
        }
        Built::PolygonVertex { polygon, index } => vec![corners(c, *polygon)?.get(*index)?.clone()],
        Built::Reflect { object: of, mirror } if is_point => {
            vec![reflected(c, point_of(c, *of)?, Arg::Object(*mirror))?]
        }
        Built::Rotate { object: of, center, angle } if is_point => {
            vec![rotated(c, point_of(c, *of)?, point_of(c, *center)?, angle, cas)?]
        }
        Built::Translate { object: of, vector } if is_point => {
            vec![translated(point_of(c, *of)?, vector_of(c, *vector)?)]
        }
        Built::Dilate { object: of, center, factor } if is_point => {
            vec![dilated(point_of(c, *of)?, point_of(c, *center)?, written_number(c, factor)?)]
        }
        Built::Inline(def) => {
            let Some(Expr::List(args)) = object.definition.expr() else { return None };
            let points = args
                .iter()
                .map(|a| plane_point(c, a).filter(only_written_numbers))
                .collect::<Option<Vec<_>>>();
            let arg = |i: usize| Some(Arg::Written(args.get(i)?));
            let point = |i: usize| point_arg(c, arg(i)?);
            match def.tool() {
                // `Speil(P, (0, 0))`, `Forskyv(P, Vektor((1, 1)))`: speilet, sentrum eller vektoren
                // står i kallet.
                "Reflect" if is_point => vec![reflected(c, point(0)?, arg(1)?)?],
                "Rotate" if is_point => vec![rotated(c, point(0)?, point(1)?, args.get(2)?, cas)?],
                "Translate" if is_point => vec![translated(point(0)?, vector_arg(c, arg(1)?)?)],
                "Dilate" if is_point => {
                    vec![dilated(point(0)?, point(1)?, written_number(c, args.get(2)?)?)]
                }
                // `Hjørne(Mangekant((5, 5), (6, 5), (5, 6)), 1)`: hjørnene telles fra 1.
                "PolygonVertex" => {
                    let corners = match args.first()? {
                        Expr::Call { name, args } if is_tool(name, "Polygon") => {
                            args.iter().map(|a| written_point(c, a)).collect::<Option<Vec<_>>>()?
                        }
                        Expr::Call { name, args } if is_tool(name, "RegularPolygon") => {
                            let [a, b, n] = args.as_slice() else { return None };
                            let a = coordinates(&written_point(c, a)?)?;
                            regular_corners(
                                a,
                                coordinates(&written_point(c, b)?)?,
                                c.eval(n).ok()?,
                            )?
                        }
                        _ => corners(c, arg(0)?.id(c)?)?,
                    };
                    let n = usize::try_from(c.eval(args.get(1)?).ok()? as i64).ok()?;
                    vec![corners.get(n.checked_sub(1)?)?.clone()]
                }
                "Center" => match args.first()? {
                    // `Sentrum(Sirkel(A, B))`, `Midtpunkt(Linjestykke(A, B))`: figuren står i kallet.
                    Expr::Call { name, args } => vec![written_center(c, name, args)?],
                    _ => {
                        let ((x, y), _) = focal(c, arg(0)?.id(c)?)?.frame();
                        vec![Expr::Tuple(vec![x, y])]
                    }
                },
                "PointAtDistance" => vec![at_distance(c, args, cas)?],
                "Centroid" => vec![centroid(&points?)],
                "Circumcenter" => vec![circumcenter(&points?)?],
                "Incenter" => vec![incenter(&points?)?],
                // `Aksepunkt(Ellipse((1, 2), (4, 6), 4))` og `Brennpunkt(x^2/25 + y^2/16 = 1)`:
                // kjeglesnittet står i kallet, og regnes som det med navn.
                tool @ ("ConicFocus" | "ConicVertex" | "ConicAxis" | "ConicAsymptote"
                | "ConicDirectrix") => {
                    let mut scratch = c.clone();
                    let made = scratch.input_with(args.first()?.clone(), Sliders::Reject).ok()?;
                    on_conic(&scratch, tool, *made.first()?)?
                }
                "Intersection" => circles_meet(c, args.first()?, args.get(1)?)?,
                // `Tyngdepunkt(Mangekant(A, B, C))`: mangekanten står i kallet.
                "CentroidPolygon" => {
                    let corners = match args.first()? {
                        Expr::Symbol(s) => corners(c, c.find(s)?)?,
                        Expr::Call { args, .. } => {
                            args.iter().map(|a| plane_point(c, a)).collect::<Option<Vec<_>>>()?
                        }
                        _ => return None,
                    };
                    if !corners.iter().all(only_written_numbers) {
                        return None;
                    }
                    vec![polygon_centroid(&corners)?]
                }
                _ => return None,
            }
        }
        _ => return None,
    };
    Some(candidates)
}

/// Formlene for brennpunktene, aksepunktene, aksene, asymptotene eller styrelinjene til kjeglesnittet
/// `conic`.
fn on_conic(c: &Construction, tool: &str, conic: ObjectId) -> Option<Vec<Expr>> {
    if let Some(focal) = focal(c, conic) {
        return match tool {
            "ConicFocus" => Some(focal.foci()),
            "ConicVertex" => Some(focal.vertices()),
            "ConicAxis" => Some(focal.axes()),
            "ConicAsymptote" => focal.asymptotes(),
            _ => Some(focal.directrices()),
        };
    }
    let parabola = parabola_of(c, conic);
    match tool {
        "ConicFocus" => Some(vec![parabola?.focus()]),
        "ConicVertex" => match parabola {
            Some(parabola) => Some(vec![parabola.vertex()]),
            None => equation_vertices(c, conic),
        },
        "ConicAxis" => Some(vec![parabola?.axis()]),
        "ConicDirectrix" => Some(vec![parabola?.directrix()]),
        _ => None,
    }
}

/// Punktene der to sirkler møtes: `M + k·v ± h·v⊥`, der `v` går fra sentrum `M` til det andre,
/// `k = (d² + r² - s²)/(2d²)` og `h² = r²/d² - k²`. `None` når en av dem ikke er skrevet med tall.
fn circles_meet(c: &Construction, a: &Expr, b: &Expr) -> Option<Vec<Expr>> {
    let distance = commands::norwegian(Op::Measure(commands::MeasureOp::Distance));
    let square = |e: Expr| bin(Pow, e, Expr::int(2));
    let ((m, r), (n, s)) = (circle_parts(c, a, distance)?, circle_parts(c, b, distance)?);
    let ((mx, my), (nx, ny)) = (coordinates(&m)?, coordinates(&n)?);
    if ![&m, &n, &r, &s].into_iter().all(|e| e.free_symbols().is_empty()) {
        return None;
    }
    let (vx, vy) = (bin(Sub, nx, mx.clone()), bin(Sub, ny, my.clone()));
    let d2 = bin(Add, square(vx.clone()), square(vy.clone()));
    let r2 = square(r);
    let k = bin(
        Div,
        bin(Sub, bin(Add, d2.clone(), r2.clone()), square(s)),
        bin(Mul, Expr::int(2), d2.clone()),
    );
    let h = Expr::call("sqrt", vec![bin(Sub, bin(Div, r2, d2), square(k.clone()))]);
    let at = |h: Expr| {
        let x = bin(Sub, bin(Mul, k.clone(), vx.clone()), bin(Mul, h.clone(), vy.clone()));
        let y = bin(Add, bin(Mul, k.clone(), vy.clone()), bin(Mul, h, vx.clone()));
        Expr::Tuple(vec![bin(Add, mx.clone(), x), bin(Add, my.clone(), y)])
    };
    Some(vec![at(h.clone()), at(Expr::negate(h))])
}

/// Det eksakte punktet for `PunktIAvstand(A, 3, π/2)` med et punkt i figuren: vinkelen er lagret
/// som flyttall, så den leses fra kallet i raden, `call`, og svaret kontrolleres mot figuren.
pub(super) fn exact_at_distance(
    c: &Construction,
    object: &GeoObject,
    call: &Expr,
    cas: &engine::SymbolicCas,
) -> Option<Expr> {
    let Built::PointAtDistance { .. } = object.definition else { return None };
    let Expr::Call { name, args } = call else { return None };
    if !is_tool(name, "PointAtDistance") {
        return None;
    }
    fitted(c, object, at_distance(c, args, cas)?, cas)
}

/// `(x + r·cos v, y + r·sin v)` for `PunktIAvstand((x, y), r, v)`.
fn at_distance(c: &Construction, args: &[Expr], cas: &engine::SymbolicCas) -> Option<Expr> {
    let [from, length, angle] = args else { return None };
    let (x, y) = point_arg(c, Arg::Written(from))?;
    let length = written_number(c, length)?;
    let (cos, sin) = turn(c, angle, cas)?;
    let away = |t: Expr| bin(Mul, length.clone(), t);
    Some(Expr::Tuple(vec![bin(Add, x, away(cos)), bin(Add, y, away(sin))]))
}

/// Kandidaten som passer med figuren, når den er entydig: passer flere, må de være samme verdi
/// (en dobbeltrot), ellers vet vi ikke hvilken figuren har.
pub(super) fn only_one(found: impl IntoIterator<Item = Expr>) -> Option<Expr> {
    let mut found = found.into_iter();
    let first = found.next()?;
    let same = |other: &Expr| {
        *other == first || {
            let equal =
                Expr::Equation { lhs: Box::new(first.clone()), rhs: Box::new(other.clone()) };
            setika_cas::decide(&equal) == Some(true)
        }
    };
    found.all(|other| same(&other)).then_some(first)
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
    // Sirkelsvaret står med → (`circle_answer`), så desimaltall, som kan gi et avrundet svar, gir
    // tallene i figuren.
    if setika_cas::has_decimal(&m) || setika_cas::has_decimal(&squared) {
        return None;
    }
    let Expr::Tuple(m) = m else { return None };
    let close = |e: &Expr, want: f64| close(c, e, want);
    (close(&m[0], center.x) && close(&m[1], center.y) && close(&squared, radius * radius))
        .then_some((m, squared))
}

/// Det eksakte tallet figuren måler for `object` (#8 (d)): lengden av et linjestykke
/// (`Linjestykke(A, B)`, `Medianlinje(A, B, C)`) og en halvsirkel, og volumet av en kule, sylinder
/// eller kjegle. Bare når alt er skrevet med tall, og kontrollert mot figuren.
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
            let (p, q) = median(&forms(c, points)?)?;
            (p, q, start.distance(*end))
        }
        // `Linjestykke((0, 0), (2.5, 0))`, `Medianlinje((0, 0), (4, 0), (0, 6))`,
        // `Halvsirkel((0, 0), (2, 0))`: punktene står i kallet.
        (Built::Inline(def), value) => {
            let Some(Expr::List(args)) = object.definition.expr() else { return None };
            let point = |i: usize| end_point(c, args.get(i)?);
            match (def.tool(), value) {
                ("Segment", GeoValue::Segment { start, end }) => {
                    (point(0)?, point(1)?, start.distance(*end))
                }
                ("TriangleMedian", GeoValue::Segment { start, end }) => {
                    let (p, q) = median(&[point(0)?, point(1)?, point(2)?])?;
                    (p, q, start.distance(*end))
                }
                ("Semicircle", GeoValue::Arc(arc)) => (point(0)?, point(1)?, arc.length()),
                _ => return None,
            }
        }
        (Built::Shape(ShapeDef::Semicircle { points }), GeoValue::Arc(arc)) => {
            let points = forms(c, points)?;
            (points[0].clone(), points[1].clone(), arc.length())
        }
        // `Linjestykke((0, 0, 0), (3, 4, 0))` i rommet: endepunktene er skrevet inn.
        (
            Built::Expression(Expr::Call { name, args }),
            GeoValue::Space(setika_geo::SpaceValue::Segment { a, b }),
        ) if commands::named(name).any(|r| r.op == Op::Space(commands::SpaceOp::Segment)) => {
            let point = |e: &Expr| {
                space_form(c, e, 8).filter(|p| {
                    matches!(p, Expr::Tuple(items) if items.len() == 3) && only_written_numbers(p)
                })
            };
            let [p, q] = args.as_slice() else { return None };
            (point(p)?, point(q)?, a.distance(*b))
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
    in_written_form(&length, cas.simplify(&length)?)
}

/// Eksentrisiteten i `Eksentrisitet(k)` eksakt (#8 (a)): `c/a` for en ellipse eller hyperbel gitt ved
/// brennpunktene, der `c` er halve avstanden mellom dem, og 1 for en parabel. Bare når alt er
/// skrevet med tall, og kontrollert mot tallet `figure` figuren regnet ut.
pub(super) fn exact_eccentricity(
    c: &Construction,
    call: &Expr,
    figure: f64,
    cas: &engine::SymbolicCas,
) -> Option<Expr> {
    let Expr::Call { name, args } = call else { return None };
    if !is_tool(name, "ConicEccentricity") {
        return None;
    }
    let focal = match args.as_slice() {
        [Expr::Symbol(s)] => {
            let id = c.find(s)?;
            match focal(c, id) {
                Some(focal) => focal,
                None => {
                    return parabola_of(c, id)
                        .map(|_| Expr::int(1))
                        .filter(|_| close(c, &Expr::int(1), figure));
                }
            }
        }
        [Expr::Call { name, args }] => written_focal(c, name, args)?,
        _ => return None,
    };
    let (_, d) = focal.frame();
    let squared = bin(Add, bin(Pow, d.0, Expr::int(2)), bin(Pow, d.1, Expr::int(2)));
    let e = bin(Div, Expr::call("sqrt", vec![squared]), bin(Mul, Expr::int(2), focal.a));
    close(c, &e, figure).then_some(())?;
    in_written_form(&e, cas.simplify(&e)?)
}

/// Målet i en figurrad (`Omkrets(Sirkel((0, 0), 1/2))`, `Volum(Kule((0, 0, 0), 2))`) eksakt,
/// regnet av motoren som for et objekt med navn (#106). Svaret gjelder bare når det er eksakt og
/// stemmer med tallet `figure` figuren målte.
pub(super) fn exact_measure(
    c: &Construction,
    call: &Expr,
    figure: f64,
    cas: &engine::SymbolicCas,
    definitions: &engine::Definitions,
) -> Option<Expr> {
    let Expr::Call { name, args } = call else { return None };
    let formula = super::measure::exact_measure(name, args, c)?;
    let formula = super::measure::measured(&formula, c, definitions);
    let ran = super::run::run(crate::CasMode::Exact, formula, c, cas, definitions);
    let exact = ran.result.filter(|_| ran.error.is_none() && !ran.approximate)?;
    (exact.free_symbols().is_empty() && !setika_cas::has_decimal(&exact)).then_some(())?;
    close(c, &exact, figure).then_some(())?;
    in_written_form(call, exact)
}

/// Medianen fra det første hjørnet til midtpunktet av de to andre.
fn median(points: &[Expr]) -> Option<(Expr, Expr)> {
    let [p, b, c] = points else { return None };
    let ((bx, by), (cx, cy)) = (coordinates(b)?, coordinates(c)?);
    let half = |u, v| bin(Div, bin(Add, u, v), Expr::int(2));
    Some((p.clone(), Expr::Tuple(vec![half(bx, cx), half(by, cy)])))
}

/// Punktene `ids` som tallpar skrevet med tall.
fn forms(c: &Construction, ids: &[ObjectId]) -> Option<Vec<Expr>> {
    let points = ids.iter().map(|id| exact_form(c, *id)).collect::<Option<Vec<_>>>()?;
    points.iter().all(|p| matches!(p, Expr::Tuple(items) if items.len() == 2)).then_some(())?;
    points.iter().all(only_written_numbers).then_some(points)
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
            in_written_form(&candidate, cas.simplify(&candidate)?)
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
            let line =
                setika_cas::plane_line(&cas.simplify(p)?, &cas.simplify(q)?).ok().flatten()?;
            in_written_form(&candidate, line)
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

/// Kvadratet av avstanden mellom to punkter med like mange koordinater, i planet eller i rommet.
fn distance_squared(p: &Expr, q: &Expr) -> Option<Expr> {
    let (Expr::Tuple(p), Expr::Tuple(q)) = (p, q) else { return None };
    if p.len() != q.len() || p.len() < 2 {
        return None;
    }
    let square = |(a, b): (&Expr, &Expr)| bin(Pow, bin(Sub, b.clone(), a.clone()), Expr::int(2));
    p.iter().zip(q).map(square).reduce(|a, b| bin(Add, a, b))
}

/// Hjørnene i mangekanten `id`, skrevet med tall: punkter i figuren eller tallpar
/// skrevet i kallet (`q := Mangekant((0, 0), (4, 0), (0, 3))`).
pub(super) fn corners(c: &Construction, id: ObjectId) -> Option<Vec<Expr>> {
    let polygon = c.get(id)?;
    let corners = match &polygon.definition {
        Built::Inline(def) if def.tool() == "Polygon" => {
            let Some(Expr::List(args)) = polygon.definition.expr() else { return None };
            args.iter().map(|a| written_point(c, a)).collect::<Option<Vec<_>>>()?
        }
        // Hjørnene kan ha røtter; punktene de regnes fra, er skrevet med tall.
        Built::RegularPolygon { a, b, n } => {
            return regular_corners(point_of(c, *a)?, point_of(c, *b)?, f64::from(*n));
        }
        Built::Inline(def) if def.tool() == "RegularPolygon" => {
            let Some(Expr::List(args)) = polygon.definition.expr() else { return None };
            let [a, b, n] = args.as_slice() else { return None };
            let a = coordinates(&written_point(c, a)?)?;
            return regular_corners(a, coordinates(&written_point(c, b)?)?, c.eval(n).ok()?);
        }
        _ => match exact_form(c, id)? {
            Expr::Call { args, .. } => args,
            _ => return None,
        },
    };
    corners.iter().all(|p| coordinates(p).is_some() && only_written_numbers(p)).then_some(corners)
}

/// Et argument til en transformasjon: et objekt i figuren, eller et uttrykk skrevet i kallet.
#[derive(Clone, Copy)]
enum Arg<'a> {
    Object(ObjectId),
    Written(&'a Expr),
}

impl Arg<'_> {
    /// Objektet argumentet viser til, også når det er skrevet med navnet.
    fn id(self, c: &Construction) -> Option<ObjectId> {
        match self {
            Arg::Object(id) => Some(id),
            Arg::Written(Expr::Symbol(name)) => c.find(name),
            Arg::Written(_) => None,
        }
    }
}

/// Punktet `id` skrevet med tall, som koordinater.
fn point_of(c: &Construction, id: ObjectId) -> Option<(Expr, Expr)> {
    coordinates(&forms(c, &[id])?.pop()?)
}

/// Et tallpar skrevet i kallet, eller et punkt med navn, med tall.
fn written_point(c: &Construction, e: &Expr) -> Option<Expr> {
    plane_point(c, e).filter(|p| coordinates(p).is_some() && only_written_numbers(p))
}

/// Et endepunkt i et linjestykke skrevet i kallet: et punkt, eller `PunktIAvstand(A, 3, 0°)`, som
/// `LinjestykkeMedLengde(A, 3)` skriver. Bare vinkelen 0 gir et eksakt punkt.
fn end_point(c: &Construction, e: &Expr) -> Option<Expr> {
    if let Expr::Call { name, args } = e
        && is_tool(name, "PointAtDistance")
    {
        let [from, length, angle] = args.as_slice() else { return None };
        let zero = Expr::int(0);
        if *angle != zero && *angle != Expr::unary(setika_expr::UnaryOp::Degree, zero) {
            return None;
        }
        let (x, y) = coordinates(&written_point(c, from)?)?;
        return Some(Expr::Tuple(vec![bin(Add, x, written_number(c, length)?), y]));
    }
    written_point(c, e)
}

fn point_arg(c: &Construction, arg: Arg) -> Option<(Expr, Expr)> {
    match arg {
        Arg::Object(id) => point_of(c, id),
        Arg::Written(e) => coordinates(&written_point(c, e)?),
    }
}

/// Er `name` en av kommandoene som lager `tag` i figuren?
fn is_tool(name: &str, tag: &str) -> bool {
    commands::named(name).any(|r| matches!(r.op, Op::Construction { tag: t, .. } if t == tag))
}

/// Vektoren `id` med tall: fra to slike punkter, eller skrevet som tallpar.
pub(super) fn vector_of(c: &Construction, id: ObjectId) -> Option<(Expr, Expr)> {
    let object = c.get(id)?;
    match &object.definition {
        Built::Vector { from, to } => {
            let ((ax, ay), (bx, by)) = (point_of(c, *from)?, point_of(c, *to)?);
            Some((bin(Sub, bx, ax), bin(Sub, by, ay)))
        }
        Built::Expression(e) => {
            let e = setika_geo::symbolic::expand(e, &setika_geo::symbolic::lookup(c)).ok()?;
            let items = match &e {
                Expr::Tuple(items) => items.clone(),
                other => other.vector_items()?.to_vec(),
            };
            let [x, y] = <[Expr; 2]>::try_from(items).ok()?;
            let pair = Expr::Tuple(vec![x.clone(), y.clone()]);
            only_written_numbers(&pair).then_some((x, y))
        }
        // `Vektor((0, 0), (1, 2))`: punktene står i kallet.
        Built::Inline(def) if def.tool() == "Vector" => {
            let Some(Expr::List(args)) = object.definition.expr() else { return None };
            let [a, b] = args.as_slice() else { return None };
            let ((ax, ay), (bx, by)) =
                (point_arg(c, Arg::Written(a))?, point_arg(c, Arg::Written(b))?);
            Some((bin(Sub, bx, ax), bin(Sub, by, ay)))
        }
        _ => None,
    }
}

/// Vektoren i et argument: et objekt, eller `Vektor((1, 1))` og `Vektor(A, B)` skrevet i kallet.
fn vector_arg(c: &Construction, arg: Arg) -> Option<(Expr, Expr)> {
    if let Some(id) = arg.id(c) {
        return vector_of(c, id);
    }
    let Arg::Written(Expr::Call { name, args }) = arg else { return None };
    if !is_tool(name, "Vector") {
        return None;
    }
    match args.as_slice() {
        [p] => coordinates(&written_point(c, p)?),
        [a, b] => {
            let ((ax, ay), (bx, by)) =
                (coordinates(&written_point(c, a)?)?, coordinates(&written_point(c, b)?)?);
            Some((bin(Sub, bx, ax), bin(Sub, by, ay)))
        }
        _ => None,
    }
}

/// Et tall skrevet med tall, med gliderne satt inn.
fn written_number(c: &Construction, e: &Expr) -> Option<Expr> {
    let e = setika_geo::symbolic::expand(e, &setika_geo::symbolic::lookup(c)).ok()?;
    (e.free_symbols().is_empty() && only_written_numbers(&e)).then_some(e)
}

/// `a·x + b·y = k` for linjen gjennom to punkter.
fn line_through(p: &Expr, q: &Expr) -> Option<[Expr; 3]> {
    let ((x1, y1), (x2, y2)) = (coordinates(p)?, coordinates(q)?);
    let (a, b) = (bin(Sub, y2, y1.clone()), bin(Sub, x1.clone(), x2));
    let k = bin(Add, bin(Mul, a.clone(), x1), bin(Mul, b.clone(), y1));
    Some([a, b, k])
}

/// `a·x + b·y = k` for en likning i `x` og `y` skrevet med tall. Likningen er lineær
/// når linjen i figuren er den; [`fitted`] sjekker svaret mot figuren.
fn equation_line(e: &Expr) -> Option<[Expr; 3]> {
    let Expr::Equation { lhs, rhs } = e else { return None };
    let left = bin(Sub, (**lhs).clone(), (**rhs).clone());
    if !left.free_symbols().iter().all(|n| n == "x" || n == "y") {
        return None;
    }
    fn put(e: &Expr, name: &str, value: i64) -> Expr {
        match e {
            Expr::Symbol(s) if s == name => Expr::int(value),
            other => other.map_children(|e| put(e, name, value)),
        }
    }
    let at = |x: i64, y: i64| put(&put(&left, "x", x), "y", y);
    let (zero, one_x, one_y) = (at(0, 0), at(1, 0), at(0, 1));
    if ![&zero, &one_x, &one_y].into_iter().all(only_written_numbers) {
        return None;
    }
    Some([bin(Sub, one_x, zero.clone()), bin(Sub, one_y, zero.clone()), Expr::negate(zero)])
}

/// Linjen `id` som `a·x + b·y = k`: gjennom to punkter skrevet med tall, eller en
/// skrevet likning med slike tall.
fn line_of(c: &Construction, id: ObjectId) -> Option<[Expr; 3]> {
    let object = c.get(id)?;
    if object.kind != ObjectKind::Line {
        return None;
    }
    match &object.definition {
        Built::Expression(e @ Expr::Equation { .. }) if engine::written_all_the_way(c, object) => {
            equation_line(e)
        }
        _ => match exact_form(c, id)? {
            Expr::Call { args, .. } => match args.as_slice() {
                [p, q] => line_through(p, q),
                _ => None,
            },
            _ => None,
        },
    }
}

/// Retningene til `a` og `b` i planet, skrevet med tall, slik motoren måler vinkelen mellom dem:
/// to vektorer, eller to linjer når minst én av dem er en linje, stråle eller et linjestykke.
pub(super) fn plane_directions(c: &Construction, a: &Expr, b: &Expr) -> Option<[Expr; 2]> {
    // Retningen, og om den er en vektor.
    let direction = |e: &Expr| -> Option<(Expr, Expr, bool)> {
        if let Some(v) = e.vector_items() {
            let (x, y) = coordinates(&Expr::Tuple(v.to_vec()))?;
            return only_written_numbers(e).then_some((x, y, true));
        }
        let Expr::Symbol(name) = e else { return None };
        let id = c.find(name)?;
        let object = c.get(id)?;
        let between = |p: (Expr, Expr), q: (Expr, Expr)| (bin(Sub, q.0, p.0), bin(Sub, q.1, p.1));
        let (x, y) = match &object.definition {
            _ if object.kind == ObjectKind::Vector => {
                let (x, y) = vector_of(c, id)?;
                return Some((x, y, true));
            }
            Built::Ray { start: a, through: b } | Built::Segment { a, b } => {
                between(point_of(c, *a)?, point_of(c, *b)?)
            }
            Built::Inline(def) if matches!(def.tool(), "Ray" | "Segment") => {
                let Some(Expr::List(args)) = object.definition.expr() else { return None };
                let point = |i: usize| coordinates(&end_point(c, args.get(i)?)?);
                between(point(0)?, point(1)?)
            }
            // `a·x + b·y = k` har retningen `[b, -a]`.
            _ => {
                let [a, b, _] = line_of(c, id)?;
                (b, Expr::negate(a))
            }
        };
        Some((x, y, false))
    };
    let (a, b) = (direction(a)?, direction(b)?);
    let vectors = a.2 && b.2;
    let written = |(x, y, _): (Expr, Expr, bool)| match vectors {
        true => Expr::vector(vec![x, y]),
        // Linjen gjennom origo med retningen, som likning.
        false => Expr::equation(bin(Mul, x, Expr::symbol("y")), bin(Mul, y, Expr::symbol("x"))),
    };
    Some([written(a), written(b)])
}

/// Halvaksene til ellipsen `id`, når den er skrevet med tall.
pub(super) fn ellipse_axes(c: &Construction, id: ObjectId) -> Option<(Expr, Expr)> {
    let focal = focal(c, id).filter(|f| f.ellipse)?;
    let [f1, f2] = <[Expr; 2]>::try_from(focal.foci()).ok()?;
    let gap = distance_squared(&f1, &f2)?;
    let square = bin(Pow, focal.a.clone(), Expr::int(2));
    let b = Expr::call("sqrt", vec![bin(Sub, square, bin(Div, gap, Expr::int(4)))]);
    Some((focal.a, b))
}

/// Linjen i et argument: et objekt, en likning eller `Linje(P, Q)` skrevet i kallet.
fn line_arg(c: &Construction, arg: Arg) -> Option<[Expr; 3]> {
    if let Some(id) = arg.id(c) {
        return line_of(c, id);
    }
    match arg {
        Arg::Written(e @ Expr::Equation { .. }) => equation_line(e),
        Arg::Written(Expr::Call { name, args }) if is_tool(name, "LineThrough") => {
            match args.as_slice() {
                [p, q] => line_through(&written_point(c, p)?, &written_point(c, q)?),
                _ => None,
            }
        }
        _ => None,
    }
}

/// `(px, py)` speilet i punktet eller linjen `mirror`.
fn reflected(c: &Construction, (px, py): (Expr, Expr), mirror: Arg) -> Option<Expr> {
    if let Some((mx, my)) = point_arg(c, mirror) {
        let twice = |m: Expr, p: Expr| bin(Sub, bin(Mul, Expr::int(2), m), p);
        return Some(Expr::Tuple(vec![twice(mx, px), twice(my, py)]));
    }
    let [a, b, k] = line_arg(c, mirror)?;
    // P − 2·(a·px + b·py − k)/(a² + b²)·(a, b)
    let level =
        bin(Sub, bin(Add, bin(Mul, a.clone(), px.clone()), bin(Mul, b.clone(), py.clone())), k);
    let norm = bin(Add, bin(Pow, a.clone(), Expr::int(2)), bin(Pow, b.clone(), Expr::int(2)));
    let t = bin(Div, bin(Mul, Expr::int(2), level), norm);
    Some(Expr::Tuple(vec![bin(Sub, px, bin(Mul, t.clone(), a)), bin(Sub, py, bin(Mul, t, b))]))
}

fn translated((px, py): (Expr, Expr), (vx, vy): (Expr, Expr)) -> Expr {
    Expr::Tuple(vec![bin(Add, px, vx), bin(Add, py, vy)])
}

/// `(px, py)` forstørret med faktoren `k` om `(mx, my)`.
fn dilated((px, py): (Expr, Expr), (mx, my): (Expr, Expr), k: Expr) -> Expr {
    let scale = |p: Expr, m: Expr| bin(Add, m.clone(), bin(Mul, k.clone(), bin(Sub, p, m)));
    Expr::Tuple(vec![scale(px, mx), scale(py, my)])
}

/// `(px, py)` dreid vinkelen `angle` om `(mx, my)`, med `cos` og `sin` forenklet av motoren. Som i
/// figuren er et tall uten ° grader når vinkler regnes i grader, ellers radianer.
fn rotated(
    c: &Construction,
    (px, py): (Expr, Expr),
    (mx, my): (Expr, Expr),
    angle: &Expr,
    cas: &engine::SymbolicCas,
) -> Option<Expr> {
    let (cos, sin) = turn(c, angle, cas)?;
    let (dx, dy) = (bin(Sub, px, mx.clone()), bin(Sub, py, my.clone()));
    let x = bin(Sub, bin(Mul, cos.clone(), dx.clone()), bin(Mul, sin.clone(), dy.clone()));
    let y = bin(Add, bin(Mul, sin, dx), bin(Mul, cos, dy));
    Some(Expr::Tuple(vec![bin(Add, mx, x), bin(Add, my, y)]))
}

/// `cos` og `sin` av vinkelen `angle`, forenklet av motoren. Som i figuren er et tall uten ° grader
/// når vinkler regnes i grader, ellers radianer.
fn turn(c: &Construction, angle: &Expr, cas: &engine::SymbolicCas) -> Option<(Expr, Expr)> {
    let angle = setika_geo::symbolic::expand(angle, &setika_geo::symbolic::lookup(c)).ok()?;
    if !angle.free_symbols().is_empty() {
        return None;
    }
    let degree = |e: &Expr| matches!(e, Expr::Unary { op: setika_expr::UnaryOp::Degree, .. });
    let theta = if c.degrees() && !degree(&angle) {
        Expr::unary(setika_expr::UnaryOp::Degree, angle)
    } else {
        angle
    };
    let cos = cas.simplify(&Expr::call("cos", vec![theta.clone()]))?;
    let sin = cas.simplify(&Expr::call("sin", vec![theta]))?;
    Some((cos, sin))
}

/// Sentrum i en figur skrevet i kallet: midtpunktet i et linjestykke, sentrum i en sirkel og
/// midtpunktet mellom brennpunktene i en ellipse eller hyperbel.
fn written_center(c: &Construction, name: &str, args: &[Expr]) -> Option<Expr> {
    let points = args.iter().map(|a| written_point(c, a)).collect::<Option<Vec<_>>>();
    let point = |i: usize| written_point(c, args.get(i)?);
    let middle = |p: Expr, q: Expr| {
        let ((px, py), (qx, qy)) = (coordinates(&p)?, coordinates(&q)?);
        let half = |u: Expr, v: Expr| bin(Div, bin(Add, u, v), Expr::int(2));
        Some(Expr::Tuple(vec![half(px, qx), half(py, qy)]))
    };
    let conic = ["EllipseRadius", "EllipsePoint", "HyperbolaRadius", "HyperbolaPoint"];
    match args.len() {
        2 if is_tool(name, "Segment") => middle(point(0)?, point(1)?),
        // `Sirkel(M, P)` og `Sirkel(M, r)`: sentrum står først.
        2 if is_tool(name, "CircleCenterPoint") => point(0),
        3 if conic.iter().any(|tag| is_tool(name, tag)) => middle(point(0)?, point(1)?),
        3 if is_tool(name, "CircleThreePoints") => circumcenter(&points?),
        _ => None,
    }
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
/// Sentrum i den innskrevne sirkelen: hjørnene veid med lengden av siden rett overfor.
fn incenter(points: &[Expr]) -> Option<Expr> {
    let [p, q, r] = points else { return None };
    let side = |u: &Expr, v: &Expr| Some(Expr::call("sqrt", vec![distance_squared(u, v)?]));
    let weights = [side(q, r)?, side(r, p)?, side(p, q)?];
    let corners = [coordinates(p)?, coordinates(q)?, coordinates(r)?];
    let total = weights.iter().cloned().reduce(|a, b| bin(Add, a, b))?;
    let at = |pick: fn(&(Expr, Expr)) -> Expr| {
        let sum = weights
            .iter()
            .zip(&corners)
            .map(|(w, p)| bin(Mul, w.clone(), pick(p)))
            .reduce(|a, b| bin(Add, a, b))?;
        Some(bin(Div, sum, total.clone()))
    };
    Some(Expr::Tuple(vec![at(|p| p.0.clone())?, at(|p| p.1.clone())?]))
}

/// Hjørnene i den regulære `n`-kanten med `a→b` som første side, mot klokka: hjørne nr. `k` er
/// `a` dreid `2πk/n` om sentrum `m = a + d/2 + cot(π/n)/2·(−dy, dx)`, med `d = b − a`. `None` når
/// `cos` og `sin` av vinklene ikke forenkles til tall og røtter.
fn regular_corners(a: (Expr, Expr), b: (Expr, Expr), n: f64) -> Option<Vec<Expr>> {
    fn roots_only(e: &Expr) -> bool {
        let call = matches!(e, Expr::Call { name, .. } if name != "sqrt");
        !call && e.children().into_iter().all(roots_only)
    }
    if !(3.0..=100.0).contains(&n) || n.fract() != 0.0 {
        return None;
    }
    let n = n as i64;
    let pi = || Expr::Constant(setika_expr::Constant::Pi);
    let exact = |e: Expr| setika_cas::simplify(&e).ok().filter(roots_only);
    let trig = |name: &str, k: i64| {
        let angle = bin(Div, bin(Mul, Expr::int(2 * k), pi()), Expr::int(n));
        exact(Expr::call(name, vec![angle]))
    };
    let half = bin(Div, Expr::call("cos", vec![bin(Div, pi(), Expr::int(n))]), Expr::int(2));
    let half = exact(bin(Div, half, Expr::call("sin", vec![bin(Div, pi(), Expr::int(n))])))?;
    let (dx, dy) = (bin(Sub, b.0, a.0.clone()), bin(Sub, b.1, a.1.clone()));
    let step = |p: Expr, d: Expr, e: Expr| {
        bin(Add, bin(Add, p, bin(Div, d, Expr::int(2))), bin(Mul, half.clone(), e))
    };
    let m = (step(a.0.clone(), dx.clone(), Expr::negate(dy.clone())), step(a.1.clone(), dy, dx));
    let (ux, uy) = (bin(Sub, a.0.clone(), m.0.clone()), bin(Sub, a.1.clone(), m.1.clone()));
    let mut corners = vec![Expr::Tuple(vec![a.0, a.1])];
    for k in 1..n {
        let (cos, sin) = (trig("cos", k)?, trig("sin", k)?);
        let x = bin(Sub, bin(Mul, cos.clone(), ux.clone()), bin(Mul, sin.clone(), uy.clone()));
        let y = bin(Add, bin(Mul, sin, ux.clone()), bin(Mul, cos, uy.clone()));
        corners.push(Expr::Tuple(vec![bin(Add, m.0.clone(), x), bin(Add, m.1.clone(), y)]));
    }
    Some(corners)
}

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

/// Aksepunktene til et kjeglesnitt skrevet som likning uten `xy`-ledd (`x^2/9 + y^2/4 = 1`,
/// `y = x^2`): aksene er da vannrette og loddrette, og aksepunktene er skjæringene med dem, løst
/// eksakt av motoren. [`fitted`] kontrollerer hvert
/// punkt mot figuren.
fn equation_vertices(c: &Construction, id: ObjectId) -> Option<Vec<Expr>> {
    let conic = c.get(id)?;
    let Built::Expression(equation @ Expr::Equation { lhs, rhs }) = &conic.definition else {
        return None;
    };
    let names = equation.free_symbols();
    if !engine::written_all_the_way(c, conic) || !names.iter().all(|n| n == "x" || n == "y") {
        return None;
    }
    let left = bin(Sub, (**lhs).clone(), (**rhs).clone());
    let mixed =
        setika_cas::derivative(&setika_cas::derivative(&left, "x", 1).ok()?, "y", 1).ok()?;
    if setika_cas::simplify(&mixed).ok()? != Expr::int(0) {
        return None;
    }
    // Aksene: der en av de deriverte er null. Uten `xy`-ledd har hver bare sin egen ukjent; en
    // parabel har bare én akse.
    let root = |name: &str| {
        let slope = setika_cas::derivative(&left, name, 1).ok()?;
        let found = setika_cas::solve(&Expr::equation(slope, Expr::int(0)), &[name.to_owned()]);
        match found.ok()?.as_slice() {
            [setika_cas::Solution::Values { values, exact: true, conditions }]
                if conditions.is_empty() =>
            {
                values.iter().find(|(v, _)| v == name).map(|(_, e)| e.clone())
            }
            _ => None,
        }
    };
    let axes = [("y", root("y")), ("x", root("x"))];
    let vars = ["x".to_owned(), "y".to_owned()];
    let mut vertices = Vec::new();
    for (name, at) in axes {
        let Some(at) = at else { continue };
        let axis = Expr::equation(Expr::symbol(name), at);
        let system = Expr::List(vec![equation.clone(), axis]);
        for solution in setika_cas::solve(&system, &vars).ok()? {
            let setika_cas::Solution::Values { values, exact: true, conditions } = solution else {
                continue;
            };
            let find = |name: &str| values.iter().find(|(v, _)| v == name).map(|(_, e)| e.clone());
            let Some(point) = find("x").zip(find("y")).filter(|_| conditions.is_empty()) else {
                continue;
            };
            // Løsningen har brøker; med desimaltall i likningen skrives punktet med desimaler.
            let point = Expr::Tuple(vec![point.0, point.1]);
            let point = match setika_cas::has_decimal(equation) {
                true => super::measure::decimal_form(point),
                false => Some(point),
            };
            vertices.extend(point);
        }
    }
    Some(vertices)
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
/// skrevet med tall (en glider står med verdien sin).
fn focal(c: &Construction, id: ObjectId) -> Option<Focal> {
    let conic = c.get(id)?;
    let one = |id: ObjectId| forms(c, &[id])?.pop();
    let (f1, f2, a, ellipse) = match &conic.definition {
        Built::Conic(ConicDef::EllipseRadius { f1, f2, a }) => {
            (one(*f1)?, one(*f2)?, half_axis(c, a)?, true)
        }
        Built::Conic(ConicDef::HyperbolaRadius { f1, f2, a }) => {
            (one(*f1)?, one(*f2)?, half_axis(c, a)?, false)
        }
        Built::Conic(ConicDef::EllipsePoint { f1, f2, point })
        | Built::Conic(ConicDef::HyperbolaPoint { f1, f2, point }) => {
            let ellipse = matches!(conic.definition, Built::Conic(ConicDef::EllipsePoint { .. }));
            let (f1, f2) = (one(*f1)?, one(*f2)?);
            let a = through(&f1, &f2, &one(*point)?, ellipse)?;
            (f1, f2, a, ellipse)
        }
        // `Ellipse((-3, 0), (3, 0), 5)`: brennpunktene står i kallet.
        Built::Inline(def) => {
            let Some(Expr::List(args)) = conic.definition.expr() else { return None };
            return focal_from(c, def.tool(), args);
        }
        Built::Expression(_) => return equation_focal(c, id),
        _ => return None,
    };
    Focal::new(c, f1, f2, a, ellipse)
}

/// Koeffisientene `[A, C, D, E, F]` i `A·x² + C·y² + D·x + E·y + F = 0` for et kjeglesnitt skrevet
/// som likning med hele tall og brøker, uten `xy`-ledd.
fn equation_terms(c: &Construction, id: ObjectId) -> Option<[Expr; 5]> {
    let conic = c.get(id)?;
    let Built::Expression(equation @ Expr::Equation { lhs, rhs }) = &conic.definition else {
        return None;
    };
    let names = equation.free_symbols();
    if !engine::written_all_the_way(c, conic)
        || !names.iter().all(|n| n == "x" || n == "y")
        || setika_cas::has_decimal(equation)
    {
        return None;
    }
    let left = bin(Sub, (**lhs).clone(), (**rhs).clone());
    let d = |e: &Expr, name: &str, n: u32| setika_cas::derivative(e, name, n).ok();
    let zero = |e: Expr| setika_cas::simplify(&e).ok().is_some_and(|e| e == Expr::int(0));
    // Andregrad i hver ukjent, uten `xy`-ledd.
    if !zero(d(&d(&left, "x", 1)?, "y", 1)?) || !zero(d(&left, "x", 3)?) || !zero(d(&left, "y", 3)?)
    {
        return None;
    }
    let origin = [("x".to_owned(), Expr::int(0)), ("y".to_owned(), Expr::int(0))];
    let at_origin =
        |e: Expr| setika_cas::simplify(&setika_cas::substitute_all(&e, &origin).ok()?).ok();
    let half = |e: Expr| at_origin(bin(Div, e, Expr::int(2)));
    Some([
        half(d(&left, "x", 2)?)?,
        half(d(&left, "y", 2)?)?,
        at_origin(d(&left, "x", 1)?)?,
        at_origin(d(&left, "y", 1)?)?,
        at_origin(left)?,
    ])
}

/// Parabelen skrevet som likning uten `xy`-ledd og med bare ett kvadrat (`y^2 = 8x`): med kvadratet
/// i `y` er den `(y - k)² = 4p(x - h)`, med brennpunktet `(h + p, k)` og styrelinjen `x = h - p`.
fn equation_parabola(c: &Construction, id: ObjectId) -> Option<Parabola> {
    let [a, cc, dx, dy, f] = equation_terms(c, id)?;
    let simplified = |e: Expr| setika_cas::simplify(&e).ok();
    let is_zero = |e: &Expr| c.eval(e).is_ok_and(|v| v == 0.0);
    // `sq` er kvadratets koeffisient, `lin` og `other` de lineære leddene i samme og den andre
    // ukjente.
    let (sq, lin, other, in_y) = match (is_zero(&a), is_zero(&cc)) {
        (true, false) => (cc, dy, dx, true),
        (false, true) => (a, dx, dy, false),
        _ => return None,
    };
    if is_zero(&other) {
        return None;
    }
    let k = simplified(bin(Div, Expr::negate(lin), bin(Mul, Expr::int(2), sq.clone())))?;
    // sq·(t - k)² + other·s + f - sq·k² = 0, så (t - k)² = -(other/sq)·(s - h).
    let rest = bin(Sub, f, bin(Mul, sq.clone(), bin(Pow, k.clone(), Expr::int(2))));
    let h = simplified(bin(Div, Expr::negate(rest), other.clone()))?;
    let p = simplified(bin(Div, Expr::negate(other), bin(Mul, Expr::int(4), sq)))?;
    let (focus_s, line_s) =
        (simplified(bin(Add, h.clone(), p.clone()))?, simplified(bin(Sub, h, p))?);
    Some(match in_y {
        true => Parabola { focus: (focus_s, k), directrix: [Expr::int(1), Expr::int(0), line_s] },
        false => Parabola { focus: (k, focus_s), directrix: [Expr::int(0), Expr::int(1), line_s] },
    })
}

/// Brennpunktene og halvaksen til en ellipse eller hyperbel skrevet som likning uten `xy`-ledd
/// (`x^2/4 - y^2/9 = 1`, #8): likningen skrives `A(x - h)² + C(y - k)² = G`, og hovedaksen er den
/// vannrette eller loddrette aksen med `G/A` eller `G/C` størst og positiv. Bare med hele tall og
/// brøker; [`fitted`] kontrollerer svaret mot figuren.
fn equation_focal(c: &Construction, id: ObjectId) -> Option<Focal> {
    let [a, cc, dx, dy, f] = equation_terms(c, id)?;
    // En parabel har bare ett kvadrat ([`equation_parabola`]).
    if [&a, &cc].iter().any(|e| c.eval(e).is_ok_and(|v| v == 0.0)) {
        return None;
    }
    let centre = |lin: &Expr, sq: &Expr| {
        bin(Div, Expr::negate(lin.clone()), bin(Mul, Expr::int(2), sq.clone()))
    };
    let (h, k) = (centre(&dx, &a), centre(&dy, &cc));
    let square = |e: &Expr| bin(Pow, e.clone(), Expr::int(2));
    let g =
        bin(Sub, bin(Add, bin(Mul, a.clone(), square(&h)), bin(Mul, cc.clone(), square(&k))), f);
    let simplified = |e: Expr| setika_cas::simplify(&e).ok();
    let (p, q) = (simplified(bin(Div, g.clone(), a))?, simplified(bin(Div, g, cc))?);
    let (pv, qv) = (c.eval(&p).ok()?, c.eval(&q).ok()?);
    // Hovedaksen er vannrett når `p` er den store (ellipse) eller den positive (hyperbel).
    let (ellipse, along_x) = match (pv > 0.0, qv > 0.0) {
        (true, true) => (true, pv > qv),
        (true, false) if qv < 0.0 => (false, true),
        (false, true) if pv < 0.0 => (false, false),
        _ => return None,
    };
    let (major, minor) = if along_x { (p, q) } else { (q, p) };
    let root = |e: Expr| simplified(Expr::call("sqrt", vec![e]));
    let gap = root(bin(Sub, major.clone(), minor))?;
    let half_axis = root(major)?;
    let (f1, f2) = match along_x {
        true => (
            Focal::point(bin(Sub, h.clone(), gap.clone()), k.clone()),
            Focal::point(bin(Add, h, gap), k),
        ),
        false => (
            Focal::point(h.clone(), bin(Sub, k.clone(), gap.clone())),
            Focal::point(h, bin(Add, k, gap)),
        ),
    };
    Focal::new(c, f1, f2, half_axis, ellipse)
}

/// Den store halvaksen skrevet i kallet, med verdien til en glider.
fn half_axis(c: &Construction, a: &Expr) -> Option<Expr> {
    let a = setika_geo::symbolic::expand(a, &setika_geo::symbolic::lookup(c)).ok()?;
    only_written_numbers(&a).then_some(a)
}

/// Halvaksen fra et punkt på kurven: halve summen (ellipse) eller differansen (hyperbel) av
/// avstandene til brennpunktene.
fn through(f1: &Expr, f2: &Expr, point: &Expr, ellipse: bool) -> Option<Expr> {
    let root = |q: &Expr| Some(Expr::call("sqrt", vec![distance_squared(point, q)?]));
    let (d1, d2) = (root(f1)?, root(f2)?);
    Some(if ellipse {
        bin(Div, bin(Add, d1, d2), Expr::int(2))
    } else {
        bin(Div, Expr::call("abs", vec![bin(Sub, d1, d2)]), Expr::int(2))
    })
}

/// Ellipsen eller hyperbelen `tool` med brennpunktene og halvaksen eller punktet i `args`.
fn focal_from(c: &Construction, tool: &str, args: &[Expr]) -> Option<Focal> {
    let [f1, f2, third] = args else { return None };
    let point = |e: &Expr| written_point(c, e);
    let (f1, f2) = (point(f1)?, point(f2)?);
    let (a, ellipse) = match tool {
        "EllipseRadius" => (half_axis(c, third)?, true),
        "HyperbolaRadius" => (half_axis(c, third)?, false),
        "EllipsePoint" => (through(&f1, &f2, &point(third)?, true)?, true),
        "HyperbolaPoint" => (through(&f1, &f2, &point(third)?, false)?, false),
        _ => return None,
    };
    Focal::new(c, f1, f2, a, ellipse)
}

/// `Ellipse(…)` eller `Hyperbel(…)` skrevet i kallet: med et punkt som tredje argument går kurven
/// gjennom punktet, ellers er det halvaksen.
fn written_focal(c: &Construction, name: &str, args: &[Expr]) -> Option<Focal> {
    let through = args.get(2).and_then(|e| written_point(c, e)).is_some();
    let tool = match (is_tool(name, "EllipseRadius"), is_tool(name, "HyperbolaRadius"), through) {
        (true, _, true) => "EllipsePoint",
        (true, _, false) => "EllipseRadius",
        (_, true, true) => "HyperbolaPoint",
        (_, true, false) => "HyperbolaRadius",
        _ => return None,
    };
    focal_from(c, tool, args)
}

/// En parabel gitt ved brennpunktet og styrelinjen `a·x + b·y = k`.
struct Parabola {
    focus: (Expr, Expr),
    directrix: [Expr; 3],
}

/// Parabelen `id`, når brennpunktet og styrelinjen er skrevet med tall.
fn parabola_of(c: &Construction, id: ObjectId) -> Option<Parabola> {
    let conic = c.get(id)?;
    match &conic.definition {
        Built::Conic(ConicDef::Parabola { focus, directrix }) => Some(Parabola {
            focus: point_of(c, *focus)?,
            directrix: line_arg(c, Arg::Object(*directrix))?,
        }),
        Built::Inline(def) if def.tool() == "ParabolaFocus" => {
            let Some(Expr::List(args)) = conic.definition.expr() else { return None };
            written_parabola(c, args)
        }
        Built::Expression(_) => equation_parabola(c, id),
        _ => None,
    }
}

/// `Parabel(F, l)` med brennpunktet og styrelinjen skrevet i kallet eller med navn.
fn written_parabola(c: &Construction, args: &[Expr]) -> Option<Parabola> {
    let [focus, directrix] = args else { return None };
    Some(Parabola {
        focus: point_arg(c, Arg::Written(focus))?,
        directrix: line_arg(c, Arg::Written(directrix))?,
    })
}

impl Parabola {
    /// Styrelinjen `a·x + b·y = k` som `Linje(P, P + (-b, a))`, med `P = k/(a² + b²)·(a, b)`.
    fn directrix(&self) -> Expr {
        let [a, b, k] = self.directrix.clone();
        let norm = bin(Add, bin(Pow, a.clone(), Expr::int(2)), bin(Pow, b.clone(), Expr::int(2)));
        let t = bin(Div, k, norm);
        let (px, py) = (bin(Mul, t.clone(), a.clone()), bin(Mul, t, b.clone()));
        let to = Expr::Tuple(vec![bin(Sub, px.clone(), b), bin(Add, py.clone(), a)]);
        line_call(Expr::Tuple(vec![px, py]), to)
    }

    /// Aksen gjennom brennpunktet, vinkelrett på styrelinjen.
    fn axis(&self) -> Expr {
        let [a, b, _] = self.directrix.clone();
        let (fx, fy) = self.focus.clone();
        let to = Expr::Tuple(vec![bin(Add, fx.clone(), a), bin(Add, fy.clone(), b)]);
        line_call(Expr::Tuple(vec![fx, fy]), to)
    }

    fn focus(&self) -> Expr {
        Expr::Tuple(vec![self.focus.0.clone(), self.focus.1.clone()])
    }

    /// Toppunktet: midt mellom brennpunktet og fotpunktet på styrelinjen,
    /// `F − (a·fx + b·fy − k)/(2(a² + b²))·(a, b)`.
    fn vertex(&self) -> Expr {
        let [a, b, k] = self.directrix.clone();
        let (fx, fy) = self.focus.clone();
        let level =
            bin(Sub, bin(Add, bin(Mul, a.clone(), fx.clone()), bin(Mul, b.clone(), fy.clone())), k);
        let norm = bin(Add, bin(Pow, a.clone(), Expr::int(2)), bin(Pow, b.clone(), Expr::int(2)));
        let t = bin(Div, level, bin(Mul, Expr::int(2), norm));
        Expr::Tuple(vec![bin(Sub, fx, bin(Mul, t.clone(), a)), bin(Sub, fy, bin(Mul, t, b))])
    }
}

impl Focal {
    /// Kjeglesnittet med brennpunktene `f1` og `f2` (tallpar) og halvaksen `a`. `None` når
    /// brennpunktene er like.
    fn new(c: &Construction, f1: Expr, f2: Expr, a: Expr, ellipse: bool) -> Option<Focal> {
        let (f1, f2) = (coordinates(&f1)?, coordinates(&f2)?);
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

    /// Asymptotene til hyperbelen, som `Linje(M, M + v)`: retningene er `a·d ± b·d⊥` med
    /// `b = sqrt((|d|/2)² - a²)`. `None` for en ellipse.
    fn asymptotes(&self) -> Option<Vec<Expr>> {
        if self.ellipse {
            return None;
        }
        let (m, d) = self.frame();
        let squared =
            bin(Add, bin(Pow, d.0.clone(), Expr::int(2)), bin(Pow, d.1.clone(), Expr::int(2)));
        let b = Expr::call(
            "sqrt",
            vec![bin(Sub, bin(Div, squared, Expr::int(4)), bin(Pow, self.a.clone(), Expr::int(2)))],
        );
        let perp = (Expr::negate(d.1.clone()), d.0.clone());
        let line = |op| {
            let part = |u: &Expr, w: &Expr| {
                bin(op, bin(Mul, self.a.clone(), u.clone()), bin(Mul, b.clone(), w.clone()))
            };
            let to = Self::point(
                bin(Add, m.0.clone(), part(&d.0, &perp.0)),
                bin(Add, m.1.clone(), part(&d.1, &perp.1)),
            );
            Expr::call(
                commands::norwegian(Op::Space(commands::SpaceOp::Line)),
                vec![Self::point(m.0.clone(), m.1.clone()), to],
            )
        };
        Some(vec![line(Sub), line(Add)])
    }

    /// Styrelinjene, som `Linje(P, Q)`: vinkelrett på hovedaksen i avstanden `a²/c` fra sentrum,
    /// der `c = |d|/2`.
    fn directrices(&self) -> Vec<Expr> {
        let (m, d) = self.frame();
        let squared =
            bin(Add, bin(Pow, d.0.clone(), Expr::int(2)), bin(Pow, d.1.clone(), Expr::int(2)));
        let length = Expr::call("sqrt", vec![squared]);
        let away = bin(
            Div,
            bin(Mul, Expr::int(2), bin(Pow, self.a.clone(), Expr::int(2))),
            length.clone(),
        );
        let perp = (Expr::negate(d.1.clone()), d.0.clone());
        Self::along(&m, &d, &length, &away)
            .into_iter()
            .filter_map(|p| {
                let (x, y) = coordinates(&p)?;
                let to = Self::point(bin(Add, x, perp.0.clone()), bin(Add, y, perp.1.clone()));
                Some(Expr::call(
                    commands::norwegian(Op::Space(commands::SpaceOp::Line)),
                    vec![p, to],
                ))
            })
            .collect()
    }

    /// Hovedaksen og lilleaksen, som `Linje(P, Q)`.
    fn axes(&self) -> Vec<Expr> {
        let (m, d) = self.frame();
        let line = |v: (Expr, Expr)| {
            let to = Self::point(bin(Add, m.0.clone(), v.0), bin(Add, m.1.clone(), v.1));
            Expr::call(
                commands::norwegian(Op::Space(commands::SpaceOp::Line)),
                vec![Self::point(m.0.clone(), m.1.clone()), to],
            )
        };
        let perp = (Expr::negate(d.1.clone()), d.0.clone());
        vec![line(d), line(perp)]
    }
}

/// `Linje(p, q)`.
fn line_call(p: Expr, q: Expr) -> Expr {
    Expr::call(commands::norwegian(Op::Space(commands::SpaceOp::Line)), vec![p, q])
}
