//! 3D-kommandoene (`Plan(A, B, C)`, `Kule(M, 2)`, `Prisme(poly1, 3)`): typesjekk og utregning.
//! Argumentene er objektnavn, punkter skrevet rett ut (`(1, 2, 3)`) eller tall.

use setika_expr::msg;
use std::collections::BTreeSet;

use setika_expr::commands::{self, Op, Owner, SpaceOp};
use setika_expr::{Expr, Message, eval_number};
use setika_space::{
    Cone, Cylinder, Line3, LineLine, LinePlane, LineSphere, Plane, PlanePlane, PlaneSphere, Point3,
    Polygon3, Polyhedron, Regular, SpaceError, Sphere, Vec3, line_line, line_plane, line_sphere,
    plane_plane, plane_sphere,
};

use super::crossing::{self, Hits};
use super::exact::{self, Common, Thing};
use super::value::{self, Solid, SpaceValue, Straight};
use crate::alongside::{End, Reach, Shared, overlap};
use crate::construction::State;
use crate::expression::{self, Checked, GeoEnv, Related};
use crate::{Dimension, GeoError, GeoValue, ObjectKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cmd {
    Line,
    Segment,
    Vector,
    Point,
    Midpoint,
    Polygon,
    Normal,
    Plane,
    Sphere,
    Prism,
    Pyramid,
    Platonic(Regular),
    Cylinder,
    Cone,
    Intersect,
}

/// Operasjonen i kommandoregisteret ([`setika_expr::commands`]) som utføres her.
fn command(op: SpaceOp) -> Cmd {
    match op {
        SpaceOp::Line => Cmd::Line,
        SpaceOp::Segment => Cmd::Segment,
        SpaceOp::Vector => Cmd::Vector,
        SpaceOp::Point => Cmd::Point,
        SpaceOp::Midpoint => Cmd::Midpoint,
        SpaceOp::Polygon => Cmd::Polygon,
        SpaceOp::Normal => Cmd::Normal,
        SpaceOp::Intersect => Cmd::Intersect,
        SpaceOp::Plane => Cmd::Plane,
        SpaceOp::Sphere => Cmd::Sphere,
        SpaceOp::Prism => Cmd::Prism,
        SpaceOp::Pyramid => Cmd::Pyramid,
        SpaceOp::Cube => Cmd::Platonic(Regular::Cube),
        SpaceOp::Tetrahedron => Cmd::Platonic(Regular::Tetrahedron),
        SpaceOp::Octahedron => Cmd::Platonic(Regular::Octahedron),
        SpaceOp::Dodecahedron => Cmd::Platonic(Regular::Dodecahedron),
        SpaceOp::Icosahedron => Cmd::Platonic(Regular::Icosahedron),
        SpaceOp::Cylinder => Cmd::Cylinder,
        SpaceOp::Cone => Cmd::Cone,
    }
}

/// 3D-kommandoen med dette navnet.
fn lookup(name: &str) -> Option<Cmd> {
    match commands::find(Owner::Space, name)?.op {
        Op::Space(op) => Some(command(op)),
        _ => None,
    }
}

/// Deles navnet med plangeometrien? Da hører kallet til rommet bare når et av argumentene gjør
/// det.
fn shared(name: &str) -> bool {
    [Owner::Construction, Owner::Vector]
        .into_iter()
        .any(|owner| commands::find(owner, name).is_some())
}

/// Hører argumentet til rommet?
pub(super) fn is_space_argument(state: &State, arg: &Expr) -> bool {
    match arg {
        Expr::Symbol(name) => state.by_name(name).is_ok_and(|o| o.kind.is_space()),
        Expr::Tuple(items) => items.len() == 3,
        // En romkommando inne i en annen.
        Expr::Call { name, args } => find(state, name, args).is_some(),
        _ => false,
    }
}

/// Kommandoen kallet står for, hvis det er en 3D-kommando.
pub(super) fn find(state: &State, name: &str, args: &[Expr]) -> Option<Cmd> {
    let cmd = lookup(name)?;
    // I rommet er alle navn rommet har, romkommandoer, også de planet deler dem med: det finnes
    // ingen plankonstruksjoner å lese dem som.
    let in_space = state.dimension == Dimension::Space
        && commands::find(Owner::Space, name).is_some_and(|row| row.arity.accepts(args.len()));
    (!shared(name)
        || in_space
        || args.iter().any(|a| is_space_argument(state, a))
        // `Vektor(1, 2, 3)` er en vektor i rommet.
        || (cmd == Cmd::Vector
            && args.len() == 3
            && args.iter().all(|a| type_of(state, a) == Ty::Number)))
    .then_some(cmd)
    .filter(|_| !centre_name(name) || matches!(types(state, args)[..], [Ty::Sphere | Ty::Circle]))
}

/// Er `name` skrevet som sentrum (`Sentrum`, `Center`) og ikke som midtpunkt? I rommet er sentrum
/// bare midtpunktet i en kule eller en sirkel; for en linje eller et linjestykke svarer planet med
/// den vanlige feilen om argumentene (E61 (4)). `Midtpunkt` gjelder alt.
fn centre_name(name: &str) -> bool {
    commands::find(Owner::Construction, name)
        .is_some_and(|row| matches!(row.op, Op::Construction { tag: "Center", .. }))
}

/// Er kallet vektorkommandoen i rommet (`Vektor(1, 2, 3)`, `Vektor(A, B)`)?
pub(super) fn is_vector(state: &State, name: &str, args: &[Expr]) -> bool {
    find(state, name, args) == Some(Cmd::Vector)
}

/// Slaget argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ty {
    Surface,
    Curve,
    Point,
    Vector,
    Straight,
    Plane,
    Sphere,
    Polygon,
    Circle,
    Solid,
    Number,
    Other,
}

pub(super) fn type_of(state: &State, arg: &Expr) -> Ty {
    use ObjectKind as K;
    match arg {
        Expr::Symbol(name) => match state.by_name(name).map(|o| super::kind_of(o.kind, &o.value)) {
            Ok(K::Point | K::Point3) => Ty::Point,
            Ok(K::Vector | K::Vector3) => Ty::Vector,
            Ok(K::Line | K::Segment | K::Ray | K::Line3 | K::Segment3) => Ty::Straight,
            Ok(K::Surface) => Ty::Surface,
            Ok(K::Curve3) => Ty::Curve,
            Ok(K::Plane) => Ty::Plane,
            Ok(K::Sphere) => Ty::Sphere,
            Ok(K::Polygon | K::Polygon3) => Ty::Polygon,
            Ok(K::Circle | K::Circle3) => Ty::Circle,
            Ok(K::Solid) => Ty::Solid,
            Ok(K::Number | K::Angle) => Ty::Number,
            Ok(_) => Ty::Other,
            // Ukjente navn meldes av talltolkningen.
            Err(_) => Ty::Number,
        },
        Expr::Tuple(items) if (2..=3).contains(&items.len()) => Ty::Point,
        // En skrevet likning er en form i rommet: `x = 1` er et plan.
        Expr::Equation { .. } => match super::shaped_kind(state, arg) {
            // Tallene i likningen avgjør om flaten er en kule.
            Some(ObjectKind::Surface) => {
                match super::evaluate(state, ObjectKind::Surface, arg).map(GeoValue::Space) {
                    Some(value) => ty_of_kind(super::kind_of(ObjectKind::Surface, &value)),
                    None => Ty::Surface,
                }
            }
            Some(kind) => ty_of_kind(kind),
            None => Ty::Number,
        },
        // En skjæring kan være et punkt, en linje eller en sirkel: verdien avgjør, som for et navn.
        Expr::Call { .. } if let Some((cmd, args, kind)) = inner(state, arg) => {
            let value = (cmd == Cmd::Intersect).then(|| evaluate(state, cmd, args)).flatten();
            ty_of_kind(value.map_or(kind, |v| super::kind_of(kind, &GeoValue::Space(v))))
        }
        // En kurve skrevet rett inn (`Kurve((t, t^2, t), t, 0, 3)`).
        Expr::Call { .. } if super::shaped_kind(state, arg) == Some(K::Curve3) => Ty::Curve,
        // Et regnestykke med punkter og vektorer (`2*v`, `A + v`) er punktet eller vektoren det gir.
        _ => match crate::vectors::check(state, arg) {
            Some(Ok(Checked { kind: K::Point | K::Point3, .. })) => Ty::Point,
            Some(Ok(Checked { kind: K::Vector | K::Vector3, .. })) => Ty::Vector,
            _ => Ty::Number,
        },
    }
}

/// Er argumentet et linjestykke?
fn is_segment(state: &State, arg: &Expr) -> bool {
    use ObjectKind as K;
    let kind = match arg {
        Expr::Symbol(name) => state.by_name(name).ok().map(|o| o.kind),
        _ => inner(state, arg).map(|(.., kind)| kind),
    };
    matches!(kind, Some(K::Segment | K::Segment3))
}

/// Typene av argumentene slik kommandoen leser dem: der den tar en lengde (radien, høyden,
/// sidekanten), står et linjestykke for lengden sin, som i `Sirkel(P, s)` i planet.
fn read_types(state: &State, cmd: Cmd, args: &[Expr]) -> Vec<Ty> {
    let mut tys = types(state, args);
    let takes_length = matches!(
        cmd,
        Cmd::Sphere | Cmd::Prism | Cmd::Pyramid | Cmd::Platonic(_) | Cmd::Cylinder | Cmd::Cone
    );
    if let (true, Some(arg), Some(ty)) = (takes_length, args.last(), tys.last_mut())
        && *ty == Ty::Straight
        && is_segment(state, arg)
    {
        *ty = Ty::Number;
    }
    tys
}

/// Kommandoen et kall inne i en annen romkommando står for, og typen den gir. Der hører også de
/// delte navnene til rommet, så `Plan(A, Linje(B, C))` virker for punkter i planet også.
fn inner<'a>(state: &State, arg: &'a Expr) -> Option<(Cmd, &'a [Expr], ObjectKind)> {
    let Expr::Call { name, args } = arg else { return None };
    let cmd = lookup(name)?;
    let kind = signature(cmd, &read_types(state, cmd, args))?;
    Some((cmd, args, kind))
}

fn ty_of_kind(kind: ObjectKind) -> Ty {
    use ObjectKind as K;
    match kind {
        K::Point3 => Ty::Point,
        K::Vector3 => Ty::Vector,
        K::Line3 | K::Segment3 => Ty::Straight,
        K::Surface => Ty::Surface,
        K::Plane => Ty::Plane,
        K::Sphere => Ty::Sphere,
        K::Polygon3 => Ty::Polygon,
        K::Circle3 => Ty::Circle,
        K::Solid => Ty::Solid,
        _ => Ty::Other,
    }
}

/// Typen og foreldrene til et nøstet kall, brukt av målefunksjonene. `None` når uttrykket ikke er
/// en romkommando.
pub(super) fn check_nested(state: &State, arg: &Expr) -> Option<Result<Checked, GeoError>> {
    let Expr::Call { name, args } = arg else { return None };
    let checked = find(state, name, args).map(|cmd| check(state, cmd, args))?;
    Some(
        checked.and_then(|checked| undecided_circle(state, arg, &checked).map_or(Ok(checked), Err)),
    )
}

/// En skjæring uten verdi leses som en sirkel. Er det fordi tallene ligger for tett, sier feilen det,
/// og ikke at kommandoen rundt vil ha noe annet enn en sirkel.
fn undecided_circle(state: &State, arg: &Expr, checked: &Checked) -> Option<GeoError> {
    (checked.kind == ObjectKind::Circle3 && too_close(state, arg))
        .then(|| GeoError::InvalidDefinition(msg!("space.crossingTooClose")))
}

/// Verdien av et nøstet kall.
pub(super) fn evaluate_nested(state: &State, arg: &Expr) -> Option<(ObjectKind, GeoValue)> {
    let (cmd, args, kind) = inner(state, arg)?;
    let value = evaluate(state, cmd, args).map_or(GeoValue::Undefined, GeoValue::Space);
    Some((kind, value))
}

fn types(state: &State, args: &[Expr]) -> Vec<Ty> {
    args.iter().map(|a| type_of(state, a)).collect()
}

/// Typen kommandoen gir for disse argumentene.
fn signature(cmd: Cmd, tys: &[Ty]) -> Option<ObjectKind> {
    use ObjectKind as K;
    use Ty as T;
    let points = |t: &[Ty]| t.iter().all(|t| *t == T::Point);
    Some(match (cmd, tys) {
        (Cmd::Line, [T::Point, T::Point | T::Vector | T::Straight]) => K::Line3,
        (Cmd::Point, [T::Point | T::Vector]) => K::Point3,
        (Cmd::Segment, [T::Point, T::Point]) => K::Segment3,
        (Cmd::Vector, [T::Point] | [T::Point, T::Point]) => K::Vector3,
        (Cmd::Vector, [T::Number, T::Number, T::Number]) => K::Vector3,
        (Cmd::Midpoint, [T::Point, T::Point] | [T::Straight | T::Sphere | T::Circle]) => K::Point3,
        (Cmd::Polygon, t) if t.len() >= 3 && points(t) => K::Polygon3,
        (Cmd::Normal, [T::Point, T::Plane] | [T::Plane, T::Point]) => K::Line3,
        (Cmd::Plane, [T::Point, T::Point, T::Point] | [T::Plane]) => K::Plane,
        (Cmd::Plane, [T::Point, T::Vector | T::Straight | T::Plane]) => K::Plane,
        (Cmd::Sphere, [T::Point, T::Point | T::Number]) => K::Sphere,
        (Cmd::Prism | Cmd::Pyramid, [T::Polygon, T::Point | T::Number]) => K::Solid,
        (Cmd::Prism | Cmd::Pyramid, [base @ .., T::Point | T::Number])
            if base.len() >= 3 && points(base) =>
        {
            K::Solid
        }
        (Cmd::Platonic(_), [T::Point, T::Point | T::Number] | [T::Point, T::Point, T::Point]) => {
            K::Solid
        }
        (Cmd::Cylinder | Cmd::Cone, [T::Point, T::Point, T::Number] | [T::Circle, T::Number]) => {
            K::Solid
        }
        (Cmd::Intersect, [T::Straight, T::Straight]) => K::Point3,
        (Cmd::Intersect, [T::Straight, T::Plane] | [T::Plane, T::Straight]) => K::Point3,
        (
            Cmd::Intersect,
            [T::Curve, T::Plane | T::Surface | T::Sphere | T::Curve]
            | [T::Plane | T::Surface | T::Sphere, T::Curve]
            | [T::Curve, T::Plane | T::Surface | T::Sphere | T::Curve, T::Number]
            | [T::Plane | T::Surface | T::Sphere, T::Curve, T::Number],
        ) => K::Point3,
        (Cmd::Intersect, [T::Plane, T::Plane]) => K::Line3,
        (Cmd::Intersect, [T::Plane, T::Plane, T::Plane]) => K::Point3,
        (Cmd::Intersect, [T::Plane, T::Sphere] | [T::Sphere, T::Plane]) => K::Circle3,
        (Cmd::Intersect, [T::Straight, T::Sphere, T::Number]) => K::Point3,
        (Cmd::Intersect, [T::Sphere, T::Straight, T::Number]) => K::Point3,
        _ => return None,
    })
}

pub(super) fn curve_intersection(state: &State, args: &[Expr]) -> bool {
    matches!(
        types(state, args).as_slice(),
        [Ty::Curve, Ty::Plane | Ty::Surface | Ty::Sphere | Ty::Curve]
            | [Ty::Plane | Ty::Surface | Ty::Sphere, Ty::Curve]
    )
}

/// Argumentene når `expr` er en skjæring med en kurve i rommet, med eller uten nummer.
pub(super) fn find_intersection<'a>(state: &State, expr: &'a Expr) -> Option<&'a [Expr]> {
    let Expr::Call { name, args } = expr.assigned_value().unwrap_or(expr) else { return None };
    let pair = args.get(..2)?;
    (find(state, name, args) == Some(Cmd::Intersect) && curve_intersection(state, pair))
        .then_some(args.as_slice())
}

/// Uten løsningsnummer får hvert treff en egen definisjon.
pub(super) fn solution_count(state: &State, name: &str, args: &[Expr]) -> Option<i64> {
    if find(state, name, args) != Some(Cmd::Intersect) {
        return None;
    }
    match types(state, args).as_slice() {
        [Ty::Straight, Ty::Sphere] | [Ty::Sphere, Ty::Straight] => Some(2),
        [Ty::Curve, Ty::Plane | Ty::Surface | Ty::Sphere | Ty::Curve]
        | [Ty::Plane | Ty::Surface | Ty::Sphere, Ty::Curve] => {
            let hits = crossing::hits(&arguments(state, args));
            Some(hits.map_or(0, |h| h.points.len()).max(1) as i64)
        }
        _ => None,
    }
}

pub(super) fn check(state: &State, cmd: Cmd, args: &[Expr]) -> Result<Checked, GeoError> {
    let tys = types(state, args);
    // `Plan(x^2 + y^2 + z^2 = 4)`: en likning som ikke er av første grad, er ikke et plan (E61 (9b)).
    if let (Cmd::Plane, [Expr::Equation { .. }], [ty]) = (cmd, args, tys.as_slice())
        && *ty != Ty::Plane
    {
        return Err(GeoError::InvalidDefinition(msg!("space.planeEquation")));
    }
    let mut parents = BTreeSet::new();
    for (arg, ty) in args.iter().zip(&tys) {
        // Det indre kallet sjekkes for seg, og foreldrene hans blir våre. Det samme gjelder en
        // skrevet likning, som leses i rommet.
        if let Some(nested) = match arg {
            Expr::Call { name, args } => inner(state, arg)
                .map(|(cmd, args, _)| check(state, cmd, args))
                .or_else(|| find(state, name, args).map(|cmd| check(state, cmd, args)))
                .or_else(|| (*ty == Ty::Curve).then(|| super::check(state, arg))?)
                .or_else(|| crate::vectors::check(state, arg)),
            Expr::Equation { .. } => super::check(state, arg),
            Expr::Symbol(_) | Expr::Tuple(_) => None,
            _ => crate::vectors::check(state, arg),
        } {
            let nested = nested?;
            if let Some(error) = undecided_circle(state, arg, &nested) {
                return Err(error);
            }
            parents.extend(nested.parents);
            continue;
        }
        match (arg, ty) {
            (Expr::Symbol(name), Ty::Other) => {
                let object = state.by_name(name)?;
                return Err(GeoError::WrongType { name: name.clone(), found: object.kind });
            }
            (Expr::Symbol(name), ty) if *ty != Ty::Number => {
                parents.insert(state.by_name(name)?.id);
            }
            (Expr::Tuple(items), _) => {
                for item in items {
                    expression::walk(state, item, &[], &mut parents)?;
                }
            }
            (other, _) => expression::walk(state, other, &[], &mut parents)?,
        }
    }
    let kind = signature(cmd, &read_types(state, cmd, args)).ok_or_else(|| {
        GeoError::InvalidDefinition(match (cmd, tys.as_slice()) {
            (Cmd::Intersect, [Ty::Sphere, Ty::Sphere]) => two_spheres(&arguments(state, args)),
            _ => msg!("space.commandMismatch"),
        })
    })?;
    Ok(Checked { kind, parents: parents.into_iter().collect() })
}

/// Hvorfor `Skjæring` av to kuler ikke gir noe: de faller sammen, de møtes ikke, eller de møtes i en
/// sirkel, som kommandoen ikke lager (#248).
fn two_spheres(a: &Args<'_>) -> Message {
    let (Some(p), Some(q)) = (a.sphere(0), a.sphere(1)) else {
        return msg!("space.twoSpheres");
    };
    match coinciding(a.state, a.args) {
        Related::Yes => return msg!("row.coincide"),
        Related::Unknown => return msg!("space.crossingTooClose"),
        Related::No => {}
    }
    let between = p.center.distance(q.center);
    let near = 1e-9 * (1.0 + p.radius.max(q.radius));
    let (outside, inside) =
        (between - (p.radius + q.radius), (p.radius - q.radius).abs() - between);
    let exact = || {
        let reader = exact::Reader::new(exact::InFigure(a.state));
        match (reader.read(&a.args[0])?, reader.read(&a.args[1])?) {
            (Thing::Sphere(m, r), Thing::Sphere(n, s)) => exact::spheres_apart((&m, &r), (&n, &s)),
            _ => None,
        }
    };
    let apart = match outside.max(inside) {
        gap if gap.abs() > near => gap > 0.0,
        _ => exact().unwrap_or(false),
    };
    if apart { msg!("row.noCrossing") } else { msg!("space.twoSpheres") }
}

/// Faller figurene i `args` sammen, eller ligger linjen i planet?
pub(crate) fn coinciding(state: &State, args: &[Expr]) -> Related {
    let [first, rest @ ..] = args else { return Related::No };
    if !matches!(rest.len(), 1 | 2) {
        return Related::No;
    }
    let values = arguments(state, args);
    let reader = exact::Reader::new(exact::InFigure(state));
    let made = |e: &Expr| match e {
        Expr::Symbol(name) => state.by_name(name).ok().map(|o| o.definition.clone()),
        _ => None,
    };
    let mut found = Related::Yes;
    for (i, arg) in rest.iter().enumerate() {
        let (Some(GeoValue::Space(a)), Some(GeoValue::Space(b))) =
            (values.object(0), values.object(i + 1))
        else {
            return Related::No;
        };
        if let Some(shared) = alongside(state, (first, a), (arg, b)) {
            match shared {
                Shared::Stretch => continue,
                Shared::Nothing | Shared::Point(_) => return Related::No,
                Shared::Unknown => {
                    found = Related::Unknown;
                    continue;
                }
            }
        }
        if !near(a, b) {
            return Related::No;
        }
        if first == arg || made(first).is_some_and(|d| made(arg) == Some(d)) {
            continue;
        }
        let exact = || exact::coincide(&reader.read(first)?, &reader.read(arg)?);
        match exact().unwrap_or(Related::Unknown) {
            Related::Yes => {}
            Related::No => return Related::No,
            Related::Unknown => found = Related::Unknown,
        }
    }
    found
}

/// Hva to rette kurver på samme linje i rommet har felles, når minst én er et linjestykke. `None` når
/// de ikke ligger på samme linje.
fn alongside(
    state: &State,
    a: (&Expr, &SpaceValue),
    b: (&Expr, &SpaceValue),
) -> Option<Shared<Expr>> {
    use SpaceValue as S;
    if !matches!(
        (a.1, b.1),
        (S::Segment { .. }, S::Segment { .. } | S::Line(_)) | (S::Line(_), S::Segment { .. })
    ) {
        return None;
    }
    let line = |v: &SpaceValue| value::straight(&GeoValue::Space(v.clone())).map(|s| s.line);
    let (l, m) = (line(a.1)?, line(b.1)?);
    if !matches!(line_line(&l, &m), LineLine::Coincident) {
        return None;
    }
    let reader = exact::Reader::new(exact::InFigure(state));
    let reach = |(arg, value): (&Expr, &SpaceValue), dir: Vec3| {
        let ends = match value {
            S::Segment { a, b } => {
                let (keys, exact) = (segment_ends(state, arg), reader.read(arg));
                let exact = |i: usize| match &exact {
                    Some(Thing::Segment(p, q)) => Some([p, q][i].to_vec()),
                    _ => None,
                };
                [(0, a), (1, b)].map(|(i, p)| {
                    let key = keys.as_ref().and_then(|keys| keys.get(i).cloned());
                    Some(End { at: vec![p.x, p.y, p.z], key, exact: exact(i), open: false })
                })
            }
            _ => [None, None],
        };
        Reach { dir: vec![dir.x, dir.y, dir.z], ends }
    };
    let same = || {
        let related = || exact::coincide(&reader.read(a.0)?, &reader.read(b.0)?);
        related().unwrap_or(Related::Unknown)
    };
    overlap(&[&reach(a, l.dir), &reach(b, m.dir)], same)
}

/// Punktene linjestykket `arg` er skrevet med.
fn segment_ends(state: &State, arg: &Expr) -> Option<Vec<Expr>> {
    let written = match arg {
        Expr::Symbol(name) => {
            let e = state.by_name(name).ok()?.definition.expr()?.clone();
            e.assigned_value().cloned().unwrap_or(e)
        }
        e => e.clone(),
    };
    match written {
        Expr::Call { name, args } if lookup(&name) == Some(Cmd::Segment) => Some(args),
        _ => None,
    }
}

/// Ligger figurene så tett at flyttallene ikke skiller dem?
fn near(a: &SpaceValue, b: &SpaceValue) -> bool {
    use SpaceValue as S;
    match (a, b) {
        (S::Plane(p), S::Plane(q)) => matches!(plane_plane(p, q), PlanePlane::Coincident),
        (S::Line(l), S::Plane(p)) | (S::Plane(p), S::Line(l)) => {
            matches!(line_plane(l, p), LinePlane::Contained)
        }
        (S::Segment { a, b }, S::Plane(p)) | (S::Plane(p), S::Segment { a, b }) => {
            Line3::through(*a, *b).is_ok_and(|l| matches!(line_plane(&l, p), LinePlane::Contained))
        }
        (S::Line(l), S::Line(m)) => matches!(line_line(l, m), LineLine::Coincident),
        (S::Sphere(p), S::Sphere(q)) => {
            let near = 1e-9 * (1.0 + p.radius.max(q.radius));
            p.center.distance(q.center) <= near && (p.radius - q.radius).abs() <= near
        }
        (a, b) => a == b,
    }
}

/// Oppslag av argumentverdier.
pub(super) struct Args<'a> {
    pub(super) state: &'a State,
    pub(super) args: &'a [Expr],
    /// Verdiene av argumentene som selv er kommandoer.
    nested: Vec<Option<GeoValue>>,
}

impl Args<'_> {
    fn object(&self, i: usize) -> Option<&GeoValue> {
        match self.args.get(i)? {
            Expr::Symbol(name) => self.state.by_name(name).ok().map(|o| &o.value),
            _ => self.nested.get(i)?.as_ref(),
        }
    }

    fn point(&self, i: usize) -> Option<Point3> {
        match self.args.get(i)? {
            Expr::Tuple(items) => value::eval_triple(items, &GeoEnv::new(self.state)),
            _ => value::point(self.object(i)?),
        }
    }

    fn points(&self, to: usize) -> Option<Vec<Point3>> {
        (0..to).map(|i| self.point(i)).collect()
    }

    /// Tallet, eller lengden når argumentet er et linjestykke.
    pub(super) fn number(&self, i: usize) -> Option<f64> {
        if let Some(Straight { line, min, max }) = self.object(i).and_then(value::straight) {
            let length = line.at(max).distance(line.at(min));
            return length.is_finite().then_some(length);
        }
        eval_number(self.args.get(i)?, &GeoEnv::new(self.state)).ok().filter(|v| v.is_finite())
    }

    fn straight(&self, i: usize) -> Option<Straight> {
        value::straight(self.object(i)?)
    }

    pub(super) fn plane(&self, i: usize) -> Option<Plane> {
        value::plane(self.object(i)?)
    }

    pub(super) fn sphere(&self, i: usize) -> Option<Sphere> {
        value::sphere(self.object(i)?)
    }
}

/// Normalen til grunnflaten, valgt så en positiv høyde går oppover.
fn upward(normal: Vec3) -> Vec3 {
    if normal.z < 0.0 { -normal } else { normal }
}

fn prism_or_pyramid(a: &Args<'_>, tys: &[Ty], pyramid: bool) -> Option<Polyhedron> {
    let last = tys.len() - 1;
    let base = if tys[0] == Ty::Polygon { value::polygon(a.object(0)?)? } else { a.points(last)? };
    // Uten en grunnflate med areal har legemet ikke noe volum.
    if super::corners::corner_fault(&base).is_some() {
        return None;
    }
    let built: Result<Polyhedron, SpaceError> = if tys[last] == Ty::Number {
        let height = a.number(last)?;
        let normal = upward(Polygon3::new(base.clone()).ok()?.plane().ok()?.unit_normal());
        if pyramid {
            let sum = base.iter().fold(Vec3::ZERO, |acc, &p| acc + p);
            Polyhedron::pyramid(&base, sum / base.len() as f64 + normal * height)
        } else {
            Polyhedron::prism(&base, normal * height)
        }
    } else {
        let top = a.point(last)?;
        if pyramid {
            Polyhedron::pyramid(&base, top)
        } else {
            Polyhedron::prism(&base, top - *base.first()?)
        }
    };
    built.ok()
}

fn platonic(a: &Args<'_>, tys: &[Ty], kind: Regular) -> Option<Polyhedron> {
    let first = a.point(0)?;
    if tys.get(1) == Some(&Ty::Number) {
        return Polyhedron::regular(kind, first, a.number(1)?).ok();
    }
    let second = a.point(1)?;
    let toward = match tys.len() {
        3 => a.point(2)?,
        // Sideflaten legges vannrett og figuren går oppover; en loddrett kant får flaten mot x.
        _ => {
            let side = Vec3::Z.cross(second - first);
            first + side.normalized().unwrap_or(Vec3::X)
        }
    };
    Polyhedron::regular_on_edge(kind, first, second, toward).ok()
}

pub(super) fn arguments<'a>(state: &'a State, args: &'a [Expr]) -> Args<'a> {
    let nested = args
        .iter()
        .map(|a| match a {
            Expr::Equation { .. } => {
                let kind = super::shaped_kind(state, a)?;
                super::evaluate(state, kind, a).map(GeoValue::Space)
            }
            Expr::Symbol(_) | Expr::Tuple(_) => None,
            _ => match inner(state, a) {
                Some((cmd, args, _)) => evaluate(state, cmd, args).map(GeoValue::Space),
                None => crate::vectors::value(state, a),
            },
        })
        .collect();
    Args { state, args, nested }
}

/// Det objektene har felles. `None` når de ikke møtes, og når tallene ligger for tett til at figuren
/// kan avgjøre det ([`too_close`]): ellers ville det som bygger på skjæringen, regnet med et punkt
/// som ikke finnes.
fn intersect(a: &Args<'_>, tys: &[Ty]) -> Option<SpaceValue> {
    let found = in_figure(a, tys);
    (!contradicted(a, tys, found.as_ref())).then_some(found).flatten()
}

/// Er objektene så nær å være parallelle eller å røre hverandre at de eksakte tallene må avgjøre det,
/// og sier de noe annet enn figuren?
fn contradicted(a: &Args<'_>, tys: &[Ty], found: Option<&SpaceValue>) -> bool {
    if !delicate(a, tys).unwrap_or(false) {
        return false;
    }
    let figure = match found {
        _ if let Some(hits) = on_sphere(a, tys) => match hits {
            LineSphere::Two(..) => Common::TwoPoints,
            LineSphere::Tangent(_) => Common::Point,
            LineSphere::Miss => Common::Other,
        },
        Some(SpaceValue::Point(_)) => Common::Point,
        Some(SpaceValue::Line(_)) => Common::Line,
        Some(SpaceValue::Circle(_)) => Common::Circle,
        _ => Common::Other,
    };
    exact::contradicts(a.state, a.args, &figure)
}

/// Treffene mellom linjen og kula, når det er dem skjæringen gjelder.
fn on_sphere(a: &Args<'_>, tys: &[Ty]) -> Option<LineSphere> {
    let (l, s) = match tys {
        [Ty::Straight, Ty::Sphere, ..] => (0, 1),
        [Ty::Sphere, Ty::Straight, ..] => (1, 0),
        _ => return None,
    };
    Some(line_sphere(&a.straight(l)?.line, &a.sphere(s)?))
}

/// Ligger tallene så tett at avrundingen kan avgjøre hva objektene har felles?
fn delicate(a: &Args<'_>, tys: &[Ty]) -> Option<bool> {
    use Ty as T;
    const NEAR: f64 = 1e-6;
    let unit = |v: Vec3| v.normalized();
    let touches = |distance: f64, sphere: &Sphere| {
        let size = 1.0 + sphere.radius + sphere.center.length();
        (distance.abs() - sphere.radius).abs() < NEAR * size
    };
    Some(match tys {
        // To linjer møtes bare når avstanden mellom dem er null.
        [T::Straight, T::Straight] => true,
        [T::Straight, T::Plane] | [T::Plane, T::Straight] => {
            let (l, p) = if tys[0] == T::Straight { (0, 1) } else { (1, 0) };
            unit(a.straight(l)?.line.dir)?.dot(unit(a.plane(p)?.normal)?).abs() < NEAR
        }
        [T::Plane, T::Plane] => {
            unit(a.plane(0)?.normal)?.cross(unit(a.plane(1)?.normal)?).length() < NEAR
        }
        [T::Plane, T::Plane, T::Plane] => {
            let n = |i| unit(a.plane(i)?.normal);
            n(0)?.cross(n(1)?).dot(n(2)?).abs() < NEAR
        }
        [T::Plane, T::Sphere] | [T::Sphere, T::Plane] => {
            let (p, s) = if tys[0] == T::Plane { (0, 1) } else { (1, 0) };
            let sphere = a.sphere(s)?;
            touches(a.plane(p)?.signed_distance(sphere.center), &sphere)
        }
        [T::Straight, T::Sphere, ..] | [T::Sphere, T::Straight, ..] => {
            let (l, s) = if tys[0] == T::Straight { (0, 1) } else { (1, 0) };
            let (line, sphere) = (a.straight(l)?.line, a.sphere(s)?);
            touches((sphere.center - line.point).cross(unit(line.dir)?).length(), &sphere)
        }
        _ => false,
    })
}

/// Er `expr` en skjæring der tallene ligger for tett til at figuren kan avgjøre den, eller bygger
/// den på en, også skrevet rett inn i en annen kommando?
pub(crate) fn too_close(state: &State, expr: &Expr) -> bool {
    let own = |e: &Expr| {
        let Expr::Call { name, args } = e else { return false };
        if find(state, name, args) != Some(Cmd::Intersect) {
            return false;
        }
        let (a, tys) = (arguments(state, args), read_types(state, Cmd::Intersect, args));
        match crossing_of_curve(&tys) {
            true => crossing::hits(&a).is_some_and(|h| h.undecided),
            false => contradicted(&a, &tys, in_figure(&a, &tys).as_ref()),
        }
    };
    let found = std::cell::Cell::new(false);
    crate::symbolic::rewrite(expr, &|e| {
        found.set(found.get() || own(e));
        None
    });
    found.get()
}

fn crossing_of_curve(tys: &[Ty]) -> bool {
    tys.get(..2).is_some_and(|pair| pair.contains(&Ty::Curve))
}

/// Det figuren finner med flyttall.
fn in_figure(a: &Args<'_>, tys: &[Ty]) -> Option<SpaceValue> {
    use Ty as T;
    match tys {
        [T::Curve, T::Plane | T::Surface | T::Sphere | T::Curve]
        | [T::Plane | T::Surface | T::Sphere, T::Curve] => {
            known(crossing::hits(a)?)?.points.first().copied().map(SpaceValue::Point)
        }
        [T::Curve, T::Plane | T::Surface | T::Sphere | T::Curve, T::Number]
        | [T::Plane | T::Surface | T::Sphere, T::Curve, T::Number] => {
            let index = a.number(2)?;
            if index.fract() != 0.0 || index < 1.0 {
                return None;
            }
            known(crossing::hits(a)?)?
                .points
                .get(index as usize - 1)
                .copied()
                .map(SpaceValue::Point)
        }
        [T::Straight, T::Straight] => {
            let (p, q) = (a.straight(0)?, a.straight(1)?);
            match line_line(&p.line, &q.line) {
                LineLine::Intersect(x) if p.contains(x) && q.contains(x) => {
                    Some(SpaceValue::Point(x))
                }
                LineLine::Coincident => match (a.object(0)?, a.object(1)?) {
                    (GeoValue::Space(p), GeoValue::Space(q)) => {
                        match alongside(a.state, (&a.args[0], p), (&a.args[1], q))? {
                            Shared::Point(end) => {
                                let at: [f64; 3] = end.at.try_into().ok()?;
                                Some(SpaceValue::Point(Vec3::from(at)))
                            }
                            _ => None,
                        }
                    }
                    _ => None,
                },
                _ => None,
            }
        }
        [T::Straight, T::Plane] | [T::Plane, T::Straight] => {
            let (l, p) = if tys[0] == T::Straight { (0, 1) } else { (1, 0) };
            let straight = a.straight(l)?;
            match line_plane(&straight.line, &a.plane(p)?) {
                LinePlane::Point { point, .. } if straight.contains(point) => {
                    Some(SpaceValue::Point(point))
                }
                _ => None,
            }
        }
        [T::Plane, T::Plane] => match plane_plane(&a.plane(0)?, &a.plane(1)?) {
            PlanePlane::Line(line) => Some(SpaceValue::Line(line)),
            _ => None,
        },
        [T::Plane, T::Plane, T::Plane] => {
            // To av planene som ikke er parallelle, og det tredje.
            let planes = [a.plane(0)?, a.plane(1)?, a.plane(2)?];
            let (line, third) =
                [(0, 1, 2), (0, 2, 1), (1, 2, 0)].into_iter().find_map(|(i, j, k)| {
                    match plane_plane(&planes[i], &planes[j]) {
                        PlanePlane::Line(line) => Some((line, &planes[k])),
                        _ => None,
                    }
                })?;
            match line_plane(&line, third) {
                LinePlane::Point { point, .. } => Some(SpaceValue::Point(point)),
                // Planene har en hel linje felles.
                LinePlane::Contained => Some(SpaceValue::Line(line)),
                LinePlane::Parallel => None,
            }
        }
        [T::Plane, T::Sphere] | [T::Sphere, T::Plane] => {
            let (p, s) = if tys[0] == T::Plane { (0, 1) } else { (1, 0) };
            match plane_sphere(&a.plane(p)?, &a.sphere(s)?) {
                PlaneSphere::Circle(c) => Some(SpaceValue::Circle(c)),
                // Et tangentplan har ett punkt felles med kula.
                PlaneSphere::Tangent(point) => Some(SpaceValue::Point(point)),
                PlaneSphere::Miss => None,
            }
        }
        [T::Straight, T::Sphere, T::Number] | [T::Sphere, T::Straight, T::Number] => {
            let straight = a.straight(usize::from(tys[0] == T::Sphere))?;
            let index = a.number(2)?;
            let hit = match (on_sphere(a, tys)?, index) {
                (LineSphere::Tangent(p), 1.0) => p,
                (LineSphere::Two(p, _), 1.0) => p,
                (LineSphere::Two(_, q), 2.0) => q,
                _ => return None,
            };
            straight.contains(hit).then_some(SpaceValue::Point(hit))
        }
        _ => None,
    }
}

/// Treffene når det er avgjort hvor mange de er.
fn known(hits: Hits) -> Option<Hits> {
    (!hits.undecided).then_some(hits)
}

/// Verdien av en 3D-kommando, `None` når den er udefinert for disse verdiene.
pub(super) fn evaluate(state: &State, cmd: Cmd, args: &[Expr]) -> Option<SpaceValue> {
    use Ty as T;
    let tys = read_types(state, cmd, args);
    signature(cmd, &tys)?;
    let a = arguments(state, args);
    Some(match cmd {
        Cmd::Line => {
            let p = a.point(0)?;
            let line = match tys[1] {
                T::Point => Line3::through(p, a.point(1)?),
                T::Vector => Line3::new(p, value::vector(a.object(1)?)?),
                _ => Line3::new(p, a.straight(1)?.line.dir),
            };
            SpaceValue::Line(line.ok()?)
        }
        Cmd::Segment => {
            let (p, q) = (a.point(0)?, a.point(1)?);
            SpaceValue::Segment { a: p, b: q }
        }
        // `Punkt(v)` er `O + v`; et punkt er seg selv.
        Cmd::Point if tys.first() == Some(&Ty::Vector) => {
            SpaceValue::Point(value::vector(a.object(0)?)?)
        }
        Cmd::Point => SpaceValue::Point(a.point(0)?),
        Cmd::Vector if tys.len() == 1 => SpaceValue::Vector { start: Vec3::ZERO, end: a.point(0)? },
        Cmd::Vector if tys.len() == 3 => SpaceValue::Vector {
            start: Vec3::ZERO,
            end: Vec3::from([a.number(0)?, a.number(1)?, a.number(2)?]),
        },
        Cmd::Vector => SpaceValue::Vector { start: a.point(0)?, end: a.point(1)? },
        Cmd::Midpoint if tys == [T::Sphere] => SpaceValue::Point(a.sphere(0)?.center),
        Cmd::Midpoint if tys == [T::Circle] => {
            SpaceValue::Point(value::circle(a.object(0)?)?.center)
        }
        Cmd::Midpoint if tys.len() == 1 => {
            let s = a.straight(0)?;
            (s.min.is_finite() && s.max.is_finite()).then_some(())?;
            SpaceValue::Point(s.line.at(f64::midpoint(s.min, s.max)))
        }
        Cmd::Midpoint => SpaceValue::Point(a.point(0)?.midpoint(a.point(1)?)),
        Cmd::Polygon => SpaceValue::Polygon(Polygon3::new(a.points(tys.len())?).ok()?.vertices),
        Cmd::Normal => {
            let (p, plane) = if tys[0] == T::Point { (0, 1) } else { (1, 0) };
            SpaceValue::Line(Line3::new(a.point(p)?, a.plane(plane)?.normal).ok()?)
        }
        // `Plan(3x - 2y + 6z = 5)`: planet likningen står for.
        Cmd::Plane if tys.len() == 1 => SpaceValue::Plane(a.plane(0)?),
        Cmd::Plane => {
            let p = a.point(0)?;
            let plane = match tys.get(1)? {
                T::Point => Plane::through_points(p, a.point(1)?, a.point(2)?),
                T::Vector => Plane::point_normal(p, value::vector(a.object(1)?)?),
                T::Straight => {
                    let line = a.straight(1)?.line;
                    Plane::through_points(p, line.point, line.at(1.0))
                }
                _ => Plane::point_normal(p, a.plane(1)?.normal),
            };
            SpaceValue::Plane(plane.ok()?)
        }
        Cmd::Sphere => {
            let center = a.point(0)?;
            let radius = match tys[1] {
                T::Point => center.distance(a.point(1)?),
                _ => a.number(1)?,
            };
            SpaceValue::Sphere(Sphere::new(center, radius).ok()?)
        }
        Cmd::Prism | Cmd::Pyramid => {
            let solid = prism_or_pyramid(&a, &tys, cmd == Cmd::Pyramid)?;
            SpaceValue::Solid(Solid::Polyhedron(solid))
        }
        Cmd::Platonic(kind) => SpaceValue::Solid(Solid::Polyhedron(platonic(&a, &tys, kind)?)),
        Cmd::Cylinder | Cmd::Cone => {
            let (base, axis, radius) = if tys[0] == T::Circle {
                let c = value::circle(a.object(0)?)?;
                (c.center, upward(c.normal) * a.number(1)?, c.radius)
            } else {
                let base = a.point(0)?;
                (base, a.point(1)? - base, a.number(2)?)
            };
            SpaceValue::Solid(if cmd == Cmd::Cylinder {
                Solid::Cylinder(Cylinder::new(base, axis, radius).ok()?)
            } else {
                Solid::Cone(Cone::new(base, axis, radius).ok()?)
            })
        }
        Cmd::Intersect => intersect(&a, &tys)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E61 (4): `Sentrum` og `Center` er sentrum (bare kule og sirkel i rommet), `Midtpunkt` og
    /// `Midpoint` midtpunkt av alt. Registeret gir `Sentrum` til rommet først når cas sin del er
    /// flettet; regelen avhenger bare av navnet.
    #[test]
    fn centre_is_told_from_midpoint_by_name() {
        assert!(centre_name("Sentrum") && centre_name("Center"));
        assert!(!centre_name("Midtpunkt") && !centre_name("Midpoint"));
    }
}
