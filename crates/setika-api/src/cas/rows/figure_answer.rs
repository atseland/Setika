//! Svaret til rader figuren eier: kjeglesnitt og sirkler (`conic_answer`, `circle_answer`), gradervisning
//! og om en rad er en figurrad. Eier ikke den vanlige utregningen (`run`).

use super::exact_input::{as_read, defined, defined_args, exact_input};
use super::figure_notes::left_as_written;
use super::locals::Locals;
use super::measure::{exact_form, measured};
use super::object_rows::value_of;
use super::origin::from_decimals;
use super::parameter_line::ParameterLine;
use super::reading::{UNKNOWNS, known_name};
use super::row::Row;
use super::run::Outcome;
use super::sync::drawn_by_cas;
use crate::CasMode;
use crate::cas::engine::{self, shown};
use crate::cas::engine::{Definitions, SymbolicCas};
use crate::format;
use crate::result;
use crate::{ErrorDto, ResultSign, ValueDto};
use setika_expr::Message;
use setika_expr::commands::{self, MeasureOp, Op};
use setika_expr::{BinaryOp, Constant, Expr, UnaryOp};
use setika_geo::symbolic::Lookup;
use setika_geo::{Construction, Definition as Built, ObjectId, ObjectKind};
use setika_geo::{angles, symbolic};

/// Feilene motoren gir for en kommando som bygger en figur: den regner ikke med punkter som skal
/// konstrueres, likninger som argument, tekst plassert i figuren, en regresjon den ikke kjenner
/// eller lister den ikke tar (`Histogram` med klassegrenser og frekvenser, L4-C-5).
pub(super) const FIGURE_ERRORS: [&str; 7] = [
    "cas.notList",
    "cas.notPoint",
    "cas.notVector",
    "cas.notRelation",
    "cas.notText",
    "cas.usage",
    "fit.input",
];

/// Er feilen `code` fra motoren bare at raden er figurens? `Asymptote` av et kjeglesnitt er det, selv
/// om motoren venter en funksjon.
pub(super) fn figure_error(code: &str, full: &Expr, c: &Construction) -> bool {
    FIGURE_ERRORS.contains(&code)
        || (code == "cas.expectedFunction" && super::sync::of_a_conic(full, c))
}

/// Motoren kunne ikke regne raden fordi den lager en figur (`Midtpunkt(A, B)`, `Kule(O, 2)`,
/// `Farge(A, "red")`): et kall til en kommando i registeret som ikke bare er en CAS-kommando, med
/// riktig antall argumenter og bare kjente navn. Raden blir en figurrad; en skrivefeil i et navn
/// står fortsatt som feil.
pub(super) fn builds_figure(
    saved: &Row,
    full: &Expr,
    line: Option<&ParameterLine>,
    outcome: &Outcome,
    c: &Construction,
    locals: &Locals,
) -> bool {
    // En handling (`SettVerdi(α, 3)` på en glider) virker på figuren, også når motoren kunne
    // regne kallet ut som et ekko med tallene satt inn (E138 (b)).
    let action = super::sync::is_action(full);
    // Et navn som mangler der kommandoen tar et tall, kan bli en glider (D364).
    let sliders = super::reading::slider_places(full, &|n| known_name(n, c, locals), c);
    match &outcome.error {
        Some(error) if figure_error(&error.code, full, c) => {}
        _ if action => {}
        // Motoren ga bare kallet tilbake (`Skjæring(x^2, a*x)`, `GrafSkjæring(f, g, 9, -5, 5)`): det er
        // ikke et svar. En linje skrevet som `P + t·v` står som skrevet ([`parameter_line_answer`]), og
        // en vektor med en ukjent (`[1, t]`) er svaret sitt, som punktet `(1, t)`.
        None if left_as_written(outcome.result.as_ref(), full)
            && full.assigned_value().unwrap_or(full).vector_items().is_none()
            && !written_as_parameter_line(line, outcome)
            && match saved.object(c) {
                Some(object) => !object.value.is_defined(),
                None => !sliders.is_empty(),
            } => {}
        _ => return false,
    }
    // Raden viser et objekt (`w = u + v` med vektorer): figuren har det motoren ikke kunne regne.
    if saved.object(c).is_some() {
        return true;
    }
    let value = match full {
        Expr::Assign { params: None, .. } => full.assigned_value().unwrap_or(full),
        other => other,
    };
    let Expr::Call { name, args } = value else { return false };
    commands::named(name).any(|r| r.owner() != commands::Owner::Cas && r.arity.accepts(args.len()))
        && value.free_symbols().iter().all(|n| {
            UNKNOWNS.contains(&n.as_str()) || known_name(n, c, locals) || sliders.contains(n)
        })
}

/// En rad som viser en vinkel (`α := Vinkel(A, B, C)` fra vinkelverktøyet), svarer med gradtegn:
/// `90°`, som vinkelen i figuren. Det gjelder i gradmodus og i Standard, som regner i radianer men
/// viser målte vinkler i grader (T2-C-2); der endres bare visningen, og radene under regner med
/// radianene. Et tall skrevet uten objekt (`Vinkel((1, 0), (0, 1))`) svarer fortsatt med tallet.
pub(super) fn in_degrees(saved: &Row, mut outcome: Outcome, c: &Construction) -> Outcome {
    let object = saved.object(c).filter(|o| o.kind == ObjectKind::Angle);
    let standard = !c.degrees() && !format::radians();
    let Some(result) =
        outcome.result.as_ref().filter(|_| object.is_some() && (c.degrees() || standard))
    else {
        return outcome;
    };
    // I Standard er svaret i radianer og avrundet; gradene tas av vinkelen i figuren, med alle
    // sifrene. Tegnet følger gradene: `≈` bare når siffer faller bort (`63.435°`), `=` for
    // `90°` (D374).
    // Vinkelen mellom tre punkter står i grader som i figuren også når motoren har den eksakt;
    // vinkelen mellom vektorer står eksakt (E138 (e)).
    let between_points = object.is_some_and(|o| match &o.definition {
        Built::Angle { .. } => true,
        Built::Inline(def) => def.tool() == "Angle",
        _ => false,
    });
    let lost = std::cell::Cell::new(false);
    let degrees = |e: &Expr| -> Option<Expr> {
        let e = match standard {
            true => {
                let v = object?.value.as_number()?.to_degrees();
                let full = Expr::Number(setika_expr::Number::decimal(v)?);
                let short = format::short_expr(&full);
                // Har motoren vinkelen eksakt (`atan(10^18)`), er `90°` fra flyttallet ikke et
                // bevis: `=` bare når den eksakte vinkelen er lik gradene som vises (K1). Et
                // svar med desimaltall har ingen eksakt form, og gradene står som før.
                let factor =
                    Expr::binary(BinaryOp::Div, Expr::int(180), Expr::Constant(Constant::Pi));
                let unproved = !setika_cas::has_decimal(e)
                    && !result::same_value(
                        &Expr::binary(BinaryOp::Mul, e.clone(), factor),
                        &setika_expr::to_text(&short),
                    );
                lost.set(rounded_away(&full) || unproved);
                short
            }
            // Et eksakt svar som ikke er et tall (`atan(4/3)`), står i grader som vinkelen i
            // figuren, med ≈ og svarrundingen; radene under regner med den eksakte vinkelen.
            false if between_points && !matches!(e, Expr::Number(_)) => {
                let v = object?.value.as_number()?.to_degrees();
                let v = setika_expr::format::round_significant(v, engine::DIGITS);
                lost.set(true);
                format::rounded_expr(&Expr::Number(setika_expr::Number::decimal(v)?))
            }
            // Svaret radene under får, har 15 sifre (E35 (1)); raden viser dem med svarrundingen,
            // som andre desimalsvar (D374, #8 (d)).
            false => format::rounded_expr(&super::references::rewrite(e, &|n| {
                let Expr::Number(setika_expr::Number::Decimal { value, .. }) = n else {
                    return None;
                };
                let rounded = setika_expr::format::round_significant(*value, engine::DIGITS);
                setika_expr::Number::decimal(rounded).map(Expr::Number)
            })),
        };
        // `atan(2)` er alt en vinkel; bare tall får gradtegn.
        Some(match angles::has_inverse(&e) {
            true => e,
            false => Expr::Unary { op: UnaryOp::Degree, expr: Box::new(e) },
        })
    };
    let mut rounded = false;
    // Svaret er `α = 90` eller bare `90`.
    let read = match angles::degree_form(result) {
        Expr::Assign { name, params: None, pieces }
            if pieces.len() == 1 && pieces[0].value.free_symbols().is_empty() =>
        {
            match degrees(&pieces[0].value) {
                Some(value) => Expr::assign(name, None, value),
                None => return outcome,
            }
        }
        Expr::Equation { lhs, rhs } if rhs.free_symbols().is_empty() => match degrees(&rhs) {
            Some(rhs) => Expr::Equation { lhs, rhs: Box::new(rhs) },
            None => return outcome,
        },
        number @ Expr::Number(_) => match degrees(&number) {
            Some(value) => value,
            None => return outcome,
        },
        // E138 (e): `Vinkel(u, v)` mellom vektorer og vinkler i rommet gir vinkelen eksakt i
        // radianer (`π/4`, `acos(sqrt(5)/5)`). I Standard står den i grader som de andre målte
        // vinklene: eksakt når den er en brøkdel av π, ellers som desimaltall med `≈`.
        value if standard && value.free_symbols().is_empty() => {
            // Desimallinjen under var radianene; gradene står alene, som for de andre vinklene.
            outcome.lines.truncate(1);
            let factor = Expr::binary(BinaryOp::Div, Expr::int(180), Expr::Constant(Constant::Pi));
            let turned = Expr::binary(BinaryOp::Mul, value.clone(), factor);
            match setika_cas::simplify(&turned).ok().filter(only_numbers) {
                Some(exact) => Expr::Unary { op: UnaryOp::Degree, expr: Box::new(exact) },
                None => {
                    rounded = true;
                    match degrees(&value) {
                        Some(value) => value,
                        None => return outcome,
                    }
                }
            }
        }
        // Vinkelen mellom punkter skrevet med tall, eksakt (`atan(4/3)`): gradene som i figuren.
        value if between_points && c.degrees() && value.free_symbols().is_empty() => {
            match degrees(&value) {
                Some(value) => value,
                None => return outcome,
            }
        }
        _ => return outcome,
    };
    if outcome.error.is_some() {
        return outcome;
    }
    let value = shown(&read);
    // Desimallinjen under er radianene eller den samme vinkelen; gradene står alene.
    if standard || lost.get() {
        outcome.lines.truncate(1);
    }
    if let Some(line) = outcome.lines.first_mut() {
        result::set_value(line, value.clone());
        if rounded || lost.get() {
            line.sign = ResultSign::Approx;
        } else if standard {
            // Gradene som vises, er vinkelen i figuren (`90°`). Radene under regner med
            // radianene, som er et desimaltall og gir dem sitt eget tegn.
            line.sign = result::sign_of(&read);
            outcome.approximate = false;
        }
    }
    outcome.output = Some(value);
    outcome
}

/// Koordinatene til et punkt eller en vektor i figuren, slik flyttallene er.
fn coordinates(o: &setika_geo::GeoObject) -> Option<Vec<f64>> {
    use setika_geo::{GeoValue, SpaceValue};
    match &o.value {
        GeoValue::Point(p) => Some(vec![p.x, p.y]),
        GeoValue::Vector { start, end } => Some(vec![end.x - start.x, end.y - start.y]),
        GeoValue::Space(SpaceValue::Point(p)) => Some(vec![p.x, p.y, p.z]),
        GeoValue::Space(SpaceValue::Vector { start, end }) => {
            Some(vec![end.x - start.x, end.y - start.y, end.z - start.z])
        }
        _ => None,
    }
}

/// Største koordinat der et flyttall som er lik tallene som vises, regnes som svaret. Ved 10^9
/// skiller ikke flyttallene to kandidater som ligger tett (`Brennpunkt` av en smal hyperbel).
const TRUSTED: f64 = 1e6;

/// Er tallene i `text` (`(5, 3, 0)`) nøyaktig flyttallene `xs`, så ingen siffer er falt bort?
fn shows_floats(xs: &[f64], text: &str) -> bool {
    if xs.iter().any(|x| x.abs() >= TRUSTED) {
        return false;
    }
    let Ok(Expr::Tuple(items)) = setika_expr::parse(text) else { return false };
    let number = |e: &Expr| match e {
        Expr::Number(n) => Some(n.to_f64()),
        Expr::Unary { op: UnaryOp::Neg, expr } => match &**expr {
            Expr::Number(n) => Some(-n.to_f64()),
            _ => None,
        },
        _ => None,
    };
    items.len() == xs.len() && items.iter().zip(xs).all(|(e, x)| number(e) == Some(*x))
}

/// Er tallene `value` viser, punktet eller vektoren `o`, så raden kan stå uten `≈`? En vektor også når
/// motoren har vist at tallene er vektoren mellom punkter skrevet med hele tall og brøker.
fn shows_the_floats(c: &Construction, o: &setika_geo::GeoObject, value: &ValueDto) -> bool {
    o.kind == ObjectKind::Vector && shows_exact_vector(c, o, value)
        || coordinates(o).is_some_and(|xs| shows_floats(&xs, &value.text))
            && !known_to_differ(c, o.id, &value.text)
}

/// Den eksakte formen til punktet `object` ([`exact_form`]) med gliderne satt inn. En koordinat er
/// desimaltall bare når den selv er regnet fra desimaltall (D45): midtpunktet mellom (2, 2) og
/// (-1, 0.5) har x = 1/2 og y = 1.25.
fn exact_point(
    c: &Construction,
    object: &setika_geo::GeoObject,
    cas: &SymbolicCas,
) -> Option<Expr> {
    let form = exact_input(c, &exact_form(c, object.id)?)?;
    let Expr::Tuple(parts) = &form else { return None };
    let items = parts
        .iter()
        .map(|part| super::measure::in_written_form(part, cas.simplify(part)?))
        .collect::<Option<Vec<_>>>()?;
    let numbers = coordinates(object)?;
    (items.len() == numbers.len() && items.iter().zip(numbers).all(|(e, x)| is_near(e, x)))
        .then_some(Expr::Tuple(items))
}

/// Punktet eller vektoren fra en rad uten navn (`w/7`, `Vektor(A, B)`, `(1/7, 0, 0)`), regnet av
/// motoren fra de eksakte navnene i den, som i raden selv. Regnet fra desimaltall er svaret
/// desimaltall (D45); står koordinatene hver for seg, gjelder det hver av dem.
fn exact_written(
    c: &Construction,
    object: &setika_geo::GeoObject,
    cas: &SymbolicCas,
) -> Option<Expr> {
    let with_values = |e: &Expr| exact_input(c, &defined(c, e));
    let named = |id| Some(Expr::symbol(c.get(id)?.name.clone()));
    let between = commands::norwegian(Op::Vector(commands::VectorOp::Position));
    // Punktene i `Vektor(A, B)` hver for seg: hele kallet ville figuren målt med flyttall.
    let vector = |ends: Vec<Expr>| {
        let ends = ends.iter().map(with_values).collect::<Option<Vec<_>>>()?;
        Some(super::measure::vector_between(Expr::call(between, ends)))
    };
    let form = match &object.definition {
        Built::Expression(Expr::Call { name, args }) if name == between => vector(args.clone())?,
        Built::Expression(written) => with_values(written)?,
        Built::Inline(def) if def.tool() == "Vector" => match def.written() {
            Expr::List(ends) => vector(ends.clone())?,
            _ => return None,
        },
        Built::Vector { from, to } => vector(vec![named(*from)?, named(*to)?])?,
        _ => return None,
    };
    let value = unrounded(&form, cas)?;
    let (items, numbers) = (parts(&value)?, coordinates(object)?);
    if items.len() != numbers.len() || !items.iter().zip(numbers).all(|(e, x)| is_near(e, x)) {
        return None;
    }
    let written = parts(&form).filter(|written| written.len() == items.len());
    let in_form = |(i, e): (usize, &Expr)| {
        let from = written.map_or(&form, |written| &written[i]);
        if setika_cas::has_decimal(from) { from_decimals(e) } else { e.clone() }
    };
    let items = items.iter().enumerate().map(in_form).collect();
    Some(match value {
        Expr::Tuple(_) => Expr::Tuple(items),
        _ => Expr::vector(items),
    })
}

/// Koordinatene i et tallpar, et tallsett eller en vektor.
fn parts(e: &Expr) -> Option<&[Expr]> {
    match e {
        Expr::Tuple(items) => Some(items),
        other => other.vector_items(),
    }
}

/// Er uttrykket `e` tallet `x` i figuren, med plass til avrundingen i flyttallene?
fn is_near(e: &Expr, x: f64) -> bool {
    setika_expr::eval_f64(e, &setika_expr::EmptyEnv)
        .is_ok_and(|v| (v - x).abs() <= 1e-9 * (1.0 + x.abs()))
}

/// Koordinatene til punktet eller vektoren `object` som uttrykk, og om de er tilnærmet: de eksakte når
/// de finnes (regnet fra desimaltall er de desimaltall, D45), ellers tallene i figuren, tilnærmet når
/// raden viser dem med `≈`. Et tilnærmet helt tall er et desimaltall: `|Z|` med Z ≈ [-1, 2] er 2.236
/// og ikke `sqrt(5)`.
fn coordinate_value(
    c: &Construction,
    object: &setika_geo::GeoObject,
    cas: &SymbolicCas,
) -> Option<(Expr, bool)> {
    let exact = exact_point(c, object, cas)
        .or_else(|| {
            super::measure::plane_exact_value(c, object, cas)
                .filter(|e| e.free_symbols().is_empty())
        })
        .or_else(|| exact_written(c, object, cas));
    if let Some(exact) = exact {
        return Some((exact, false));
    }
    // Avrundingsrester (`-3.67·10^-16` ved siden av `-9.425`) er null, som i punktet figuren viser.
    let numbers = match *coordinates(object)? {
        [x, y] => format::tidy_coordinates([x, y]).to_vec(),
        [x, y, z] => format::tidy_coordinates([x, y, z]).to_vec(),
        _ => return None,
    };
    let shown = crate::object::rounded_line_value(object)
        .or_else(|| crate::object::decimal_value(object))
        .is_none_or(|value| shows_the_floats(c, object, &value));
    let number = |v: f64| match shown {
        true => written(v),
        false => setika_expr::Number::decimal(v).map(Expr::Number),
    };
    let items = numbers.into_iter().map(number).collect::<Option<Vec<_>>>()?;
    let value = match object.kind {
        ObjectKind::Vector | ObjectKind::Vector3 => Expr::vector(items),
        _ => Expr::Tuple(items),
    };
    Some((value, !shown))
}

/// Er den eksakte formen til punktet et annet tallpar enn `text`? Flyttallet kan være tallet som
/// vises, uten at svaret er det: midtpunktet mellom `(2.0, 0)` og `(0.0000000000000001, 0)` er ikke
/// `(1, 0)` (D374, #183).
fn known_to_differ(c: &Construction, id: ObjectId, text: &str) -> bool {
    let Some(Expr::Tuple(exact)) = exact_form(c, id) else { return false };
    let Ok(Expr::Tuple(shown)) = setika_expr::parse(text) else { return false };
    exact.iter().zip(shown).any(|(e, shown)| {
        super::measure::only_written_numbers(e)
            && setika_cas::decide(&Expr::equation(e.clone(), shown)) == Some(false)
    })
}

/// Faller siffer bort når tallet `full` rundes av slik [`format::short_expr`] viser det?
fn rounded_away(full: &Expr) -> bool {
    let shown = format::short_expr(full);
    shown != *full && !setika_cas::same_value(full, &shown)
}

/// Et tall skrevet med hele tall og brøker, uten π eller funksjoner.
fn only_numbers(e: &Expr) -> bool {
    match e {
        Expr::Number(_) => true,
        Expr::Unary { op: UnaryOp::Neg, expr } => only_numbers(expr),
        Expr::Binary { op: BinaryOp::Div | BinaryOp::Mul, lhs, rhs } => {
            only_numbers(lhs) && only_numbers(rhs)
        }
        _ => false,
    }
}

/// En funksjon definert med `Hvis` (`h(x) := Hvis(x < 1, x, 2)`): vilkåret kan ikke avgjøres før
/// funksjonen brukes, så definisjonen står som den er skrevet i stedet for som feil. Grenen velges
/// når en senere rad setter inn et tall.
pub(super) fn defines_by_cases(full: &Expr, outcome: &Outcome) -> bool {
    matches!(full, Expr::Assign { params: Some(_), .. })
        && outcome.error.as_ref().is_some_and(|e| e.code == "cas.ifUndecided")
}

/// Svaret til en figurrad. Raden står som den er skrevet og har ikke noe svar, bortsett fra en
/// sirkel, et plan og en kule, som svarer med likningen sin, og et punkt eller en vektor, som
/// svarer med verdien i figuren. Linjen, sirkelen, mangekanten og legemet i rommet får linjen sin
/// av `cas/names.rs` (D399). Et mål uten eget objekt (`Avstand(Midtpunkt(A, B), O)`) svarer
/// med tallet konstruksjonen regner ut (E64 (3)). Et objekt figuren ikke kunne lage, viser motorens
/// feil. `decimal`: raden viser desimaltall (regnet numerisk, eller dokumentet har desimalsvar).
#[expect(clippy::too_many_arguments, reason = "raden, figuren, motoren og svarformen")]
pub(super) fn figure_outcome(
    saved: &Row,
    full: &Expr,
    kept: Outcome,
    c: &Construction,
    cas: &SymbolicCas,
    definitions: &Definitions,
    circle: &mut Option<Expr>,
    decimal: bool,
) -> Outcome {
    let object = saved.object(c);
    // Figuren kunne ikke lage objektet (`Tangent((0, 0), x^2 + y^2 = 1)`: ingen tangent gjennom et
    // punkt inne i sirkelen), og motoren eier kommandoen: raden viser motorens feil med rådet, ikke
    // et ekko (E94).
    if object.is_some_and(|o| !o.value.is_defined()) && answered_by_cas(saved, full, c) {
        let ran = super::run::run(saved.mode, full.clone(), c, cas, definitions);
        // Feilene som bare sier at motoren ikke regner med figurobjekter (`Sirkel(…)` som argument),
        // hjelper ikke eleven; da står raden som før.
        if ran.error.as_ref().is_some_and(|e| !FIGURE_ERRORS.contains(&e.code.as_str())) {
            return ran;
        }
    }
    let mut outcome = Outcome { lines: Vec::new(), ..kept };
    if let Some((equation, exact, expr)) =
        object.and_then(|o| circle_answer(c, o.id, cas, definitions, decimal))
    {
        *circle = Some(expr);
        let sign = if exact { ResultSign::Gives } else { ResultSign::Approx };
        outcome.lines = vec![result::line(sign, equation.clone())];
        outcome.output = Some(equation);
    } else if let Some((equation, exact)) =
        object.and_then(|o| crate::render::space::equation(c, o, decimal))
    {
        // Et plan eller en kule svarer med likningen, som sirkelen (R3).
        let sign = if exact { ResultSign::Gives } else { ResultSign::Approx };
        outcome.lines = vec![result::line(sign, equation.clone())];
        outcome.output = Some(equation);
    } else if let Some(exact) = object
        .and_then(|o| {
            super::measure::plane_exact_value(c, o, cas).or_else(|| {
                let call = full.assigned_value().unwrap_or(full);
                super::figure_exact::exact_at_distance(c, o, call, cas)
            })
        })
        .and_then(|exact| match (saved.mode, decimal) {
            (CasMode::Numeric, _) => super::measure::decimal_form(exact),
            // Med desimalsvar i dokumentet står en linje eksakt, som en linje figuren har regnet ut.
            (_, true) if !matches!(exact, Expr::Equation { .. }) => {
                super::measure::decimal_form(exact)
            }
            _ => Some(exact),
        })
    {
        // Midtpunkt og sentrum av skrevne punkter står eksakt. Når raden viser desimaltall
        // (regnet numerisk, eller desimalsvar i dokumentet), står et punkt med desimaler, med →
        // bare når ingen siffer er avrundet bort; ellers med ≈ under.
        let value = shown(&super::run::readable(&exact, c));
        // Radene under regner med punktet, ikke med kallet motoren ikke kunne regne ut
        // (`Tangent(A, f)` med `A := Midtpunkt(…)`, E138 (g)). Et punkt med desimaler står i
        // figuren som før: radene under regner med figurens punkt.
        if matches!(exact, Expr::Tuple(_)) && !setika_cas::has_decimal(&exact) {
            outcome.result = Some(named_value(full, exact));
        }
        outcome.lines = vec![result::line(ResultSign::Gives, value.clone())];
        outcome.output = Some(value);
    } else if matches!(full, Expr::Assign { params: None, .. })
        && let Some((equation, approximate)) =
            object.filter(|o| o.kind == ObjectKind::Line).and_then(|o| name_value(c, o))
    {
        // En linje med navn viser det navnet gir i radene under (#197). Uten navn i raden setter
        // figuren navnet, og linjen står med tallene derfra ([`crate::cas::names`]).
        let ran = super::run::run(saved.mode, equation, c, cas, definitions);
        if ran.error.is_none() {
            outcome.output = ran.output;
            outcome.lines = ran.lines;
            outcome.decimal = ran.decimal;
            outcome.approximate |= ran.approximate || approximate;
            outcome.exact = ran.exact.filter(|_| !approximate);
        }
    } else if let Some(o) = object.filter(|o| {
        matches!(
            o.shown_kind(),
            ObjectKind::Point | ObjectKind::Point3 | ObjectKind::Vector | ObjectKind::Vector3
        ) && o.value.is_defined()
    }) && let Some(value) = crate::object::decimal_value(o)
    {
        // Et punkt uten eksakt form er regnet ut med flyttall: `≈` når siffer faller bort når
        // tallene rundes av til visning, `→` når flyttallene er tallene som vises
        // (`(5, 3, 0)`, D374). En vektor står også med `→` når motoren har vist at tallene er
        // vektoren mellom punkter skrevet med hele tall og brøker.
        // Punktet står med svarrundingen, som andre desimalsvar (D5, #87); de ti sifrene er for
        // Egenskaper.
        let value = crate::object::rounded_line_value(o).unwrap_or(value);
        let sign = match shows_the_floats(c, o, &value) {
            true => ResultSign::Gives,
            false => ResultSign::Approx,
        };

        outcome.lines = vec![result::line(sign, value.clone())];
        outcome.output = Some(value);
        // Raden viser desimaltall fordi den er satt til det, og punktet har en eksakt form
        // (`Tyngdepunkt` med desimalsvar): det er ikke «bare desimaltall» (#94).
        outcome.exact_behind =
            decimal && saved.mode != CasMode::Numeric && exact_form(c, o.id).is_some();
    } else if object.is_none()
        && let Some(v) = figure_number(c, full.assigned_value().unwrap_or(full))
        && v.is_finite()
        && saved.mode != CasMode::Numeric
        && !decimal
        && let Some(exact) = super::figure_exact::exact_eccentricity(
            c,
            &defined(c, full.assigned_value().unwrap_or(full)),
            v,
            cas,
        )
    {
        // `Eksentrisitet(k)` av et kjeglesnitt skrevet med tall er eksakt (#8 (a)), med tallet
        // under når det ikke er det samme.
        let value = shown(&named_value(full, as_read(c, &exact).into_owned()));
        let decimal = format::Value::Number(v).dto();
        outcome.lines = vec![result::line(ResultSign::Gives, value.clone())];
        if !result::same_value(&exact, &decimal.text) {
            let decimal = match full {
                Expr::Assign { name, params: None, .. } => ValueDto {
                    text: format!("{name} = {}", decimal.text),
                    latex: format!(
                        "{} = {}",
                        setika_expr::to_latex(&Expr::symbol(name.clone())),
                        decimal.latex
                    ),
                },
                _ => decimal,
            };
            outcome.lines.push(result::line(ResultSign::Approx, decimal));
        }
        outcome.result = Some(named_value(full, exact));
        outcome.output = Some(value);
    } else if object.is_none()
        && let Some(v) = figure_number(c, full.assigned_value().unwrap_or(full))
        && v.is_finite()
        && let Some(exact) = super::figure_exact::exact_measure(
            c,
            &defined(c, full.assigned_value().unwrap_or(full)),
            v,
            cas,
            definitions,
        )
    {
        // Målet av en figur skrevet rett inn (`Omkrets(Sirkel((0, 0), 1/2))`) er eksakt, som for
        // en figur med navn (#106), og desimaltallet er den andre svarformen. Regnet numerisk
        // står desimaltallet, og radene under regner med det eksakte, som ellers i numerisk modus.
        let exact = named_value(full, exact);
        let read = as_read(c, &exact);
        let value = shown(&read);
        let sign = match full {
            Expr::Assign { .. } => ResultSign::Gives,
            _ => ResultSign::Equals,
        };
        let lines = vec![result::line(sign, value)];
        let decimal = result::decimal_lines(CasMode::Exact, &read, &lines, c.degrees());
        (outcome.lines, outcome.decimal) = match decimal {
            Some(decimal) if saved.mode == CasMode::Numeric => (decimal, None),
            decimal => (lines, decimal),
        };
        outcome.output = outcome.lines.first().map(|l| l.value.clone());
        outcome.result = Some(exact);
    } else if object.is_none()
        && let Some(v) = figure_number(c, full.assigned_value().unwrap_or(full))
        && v.is_finite()
    {
        let mut value = format::Value::Number(v).dto();
        // Motoren kunne ikke regne målet, så tallet er målt i figuren med flyttall. Det er en
        // tilnærming også når ingen siffer vises tapt: `1 + 10^-17` og `1` er samme flyttall
        // (rettingsrunde R2). Radene under regner med tallet (E93) og arver `≈`.
        let number = setika_expr::Number::decimal(v).map(Expr::Number);
        outcome.approximate = true;
        outcome.exact = None;
        outcome.result = match (full, number) {
            (Expr::Assign { name, params: None, .. }, Some(n)) => {
                Some(Expr::assign(name.clone(), None, n))
            }
            (_, number) => number,
        };
        if let Expr::Assign { name, params: None, .. } = full {
            let latex = setika_expr::to_latex(&Expr::symbol(name.clone()));
            value = ValueDto {
                text: format!("{name} = {}", value.text),
                latex: format!("{latex} = {}", value.latex),
            };
        }
        outcome.lines = vec![result::line(ResultSign::Approx, value.clone())];
        outcome.output = Some(value);
    }
    // Navnet står for det raden viste, ikke for kallet motoren ikke regner med (#176).
    if outcome.error.is_none()
        && matches!(full, Expr::Assign { params: None, .. })
        && let Some((value, approximate)) = object.and_then(|o| name_value(c, o))
    {
        outcome.result = Some(named_value(full, value));
        outcome.approximate |= approximate;
        outcome.exact = outcome.exact.filter(|_| !approximate);
    }
    // E138 (c), #197: figuren laget objektet uten verdi (`Kjeglesnitt` gjennom fem punkter der fire
    // ligger på en linje, `Vinkel((1, 0), A, A)`): raden sier det, ikke et stille ekko. Skjæringene
    // får sin egen merknad (`crossing_note`).
    if outcome.error.is_none()
        && outcome.note.is_none()
        && object.is_some_and(|o| !o.value.is_defined() && !c.is_pending(o.id))
        && !super::figure_notes::intersection_call(full)
    {
        outcome.note =
            Some(super::corners::undefined_figure(full, object.map(|o| o.id), c, definitions));
        // En sirkel med negativ radius har ingen likning (`x^2 + y^2 = 1` for radius −1).
        (outcome.lines, outcome.output, outcome.decimal) = Default::default();
    }
    // En mangekant viser arealet sitt; finnes det ikke, sier raden hvorfor.
    if outcome.error.is_none() && outcome.note.is_none() {
        outcome.note = object.and_then(polygon_fault);
    }
    if object.is_none()
        && outcome.lines.is_empty()
        && let Some(message) =
            missing_measure(c, full.assigned_value().unwrap_or(full), definitions)
    {
        return Outcome::failed(message);
    }
    outcome
}

/// Feilen for et mål som ikke finnes for figuren i kallet (`Areal(Sirkel((0, 0), -2))`,
/// `Radius` av en ellipse): uten den sto raden tom.
fn missing_measure(c: &Construction, call: &Expr, definitions: &Definitions) -> Option<Message> {
    let Expr::Call { name, args } = call else { return None };
    if !measures_a_number(call) {
        return None;
    }
    if let Some(message) = several_figures(call, c) {
        return Some(message);
    }
    let (named, args) = match args.iter().all(|a| matches!(a, Expr::Symbol(_))) {
        true => (c.clone(), args.clone()),
        false => super::measure::written_figures_named(name, args, c, definitions)?,
    };
    let values = args
        .iter()
        .map(|a| match a {
            Expr::Symbol(s) => named.value(named.find(s)?),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    // Figuren finnes, men kommandoen gjelder andre figurer (`Lengde` av en sirkel, `Radius` av en
    // ellipse, `Volum` av en flate som ikke er en kule): skrivemåten sier hvilke. En ellipse har en
    // omkrets, men Setika regner den ikke ut.
    let is = |op| commands::named(name).any(|r| r.op == Op::Measure(op));
    let one_kind = is(MeasureOp::Length) || is(MeasureOp::Perimeter) || is(MeasureOp::Radius);
    let surface = |v: &&setika_geo::GeoValue| {
        matches!(v, setika_geo::GeoValue::Space(setika_geo::SpaceValue::Surface))
    };
    Some(match values.iter().all(|v| v.is_defined()) && one_kind || values.iter().any(surface) {
        true => commands::usage(name, args.len()),
        false => setika_expr::msg!("cas.undefined"),
    })
}

/// Tallet figuren regner ut for målet `e`: et mål ([`measures_a_number`]), eller en konstruksjon
/// som gir ett tall og ikke noe å tegne (`Eksentrisitet(k)`, E138 (a)), regnet ut på en kopi. En
/// vinkel er ikke et tall her; den har grader.
fn figure_number(c: &Construction, e: &Expr) -> Option<f64> {
    if measures_a_number(e) {
        return c.eval(e).ok();
    }
    let Expr::Call { name, .. } = e else { return None };
    if !commands::named(name).any(|r| matches!(r.op, Op::Construction { .. })) {
        return None;
    }
    let mut trial = c.clone();
    let ids = trial.input_with(e.clone(), setika_geo::Sliders::Reject).ok()?;
    let [id] = ids.as_slice() else { return None };
    let object = trial.get(*id).filter(|o| o.kind == ObjectKind::Number)?;
    object.value.as_number()
}

/// Det navnet på figuren `object` står for i regningen (#176, D376 og D377):
/// det raden som lager figuren, viser, og om det er tilnærmet. Et linjestykke og en bue er
/// lengden sin, en mangekant og en sektor arealet og et legeme volumet ([`size`](setika_geo::GeoValue::size)), eksakt
/// når det kan avgjøres (D53), ellers figurens flyttall med full presisjon og merket tilnærmet, så
/// radene som bruker navnet, arver ≈. En sirkel, et kjeglesnitt og en linje er likningen, og et
/// punkt eller en vektor er koordinatene ([`coordinate_value`]). `None` for figurene uten ett tall
/// eller én likning (en stråle, en mangekant der sidene krysser hverandre): de kan ikke brukes i
/// regning.
pub(crate) fn name_value(c: &Construction, object: &setika_geo::GeoObject) -> Option<(Expr, bool)> {
    if !object.value.is_defined() {
        return None;
    }
    let cas = SymbolicCas::default();
    match object.kind {
        kind if kind.has_size() => {
            let measured = object.value.size()?;
            if let Some(exact) = exact_size(c, object, measured, &cas) {
                return Some((exact, false));
            }
            let number = setika_expr::Number::decimal(measured).map(Expr::Number)?;
            Some((number, true))
        }
        // En vinkel er vinkelen i vinkelmålet appen står i: i gradmodus regner motoren med antall
        // grader, ellers med radianer. Eksakt bare når motoren regner den ut eksakt fra punktene
        // ([`exact_angle`]); et helt antall grader i flyttall er ikke et bevis (`atan2` gir π/2
        // for en vinkel litt under 90°). Ellers figurens tall med alle sifrene, merket tilnærmet.
        ObjectKind::Angle => {
            let radians = object.value.as_number()?;
            if let Some(exact) = exact_angle(c, object, &cas) {
                return Some((angle_in_unit(c, exact), false));
            }
            let value = match c.degrees() {
                true => setika_expr::Number::decimal(radians.to_degrees())?,
                false => setika_expr::Number::decimal(radians)?,
            };
            Some((Expr::Number(value), true))
        }
        ObjectKind::Circle => circle_answer(c, object.id, &cas, &Definitions::new(), false)
            .map(|(_, exact, e)| (e, !exact)),
        ObjectKind::Conic => conic_value(c, object),
        ObjectKind::Line => super::measure::exact_line(c, object, &cas)
            .map(|e| (e, false))
            .or_else(|| Some((measured_line(c, object)?, true))),
        ObjectKind::Point | ObjectKind::Vector | ObjectKind::Point3 | ObjectKind::Vector3 => {
            coordinate_value(c, object, &cas)
        }
        ObjectKind::Plane | ObjectKind::Sphere => super::exact_equation(c, object)
            .map(|(equation, decimal)| {
                (if decimal { from_decimals(&equation) } else { equation }, false)
            })
            .or_else(|| Some((measured_surface(object)?, true))),
        _ => None,
    }
}

/// Likningen til et plan eller en kule med tallene i figuren, med alle sifrene.
fn measured_surface(object: &setika_geo::GeoObject) -> Option<Expr> {
    use setika_geo::{GeoValue, SpaceValue};
    let GeoValue::Space(value) = &object.value else { return None };
    let axes = |numbers: [f64; 3], term: &dyn Fn(Expr, Expr) -> Expr| {
        let terms = ["x", "y", "z"].into_iter().zip(numbers).map(|(name, v)| {
            let number = setika_expr::Number::decimal(v).map(Expr::Number)?;
            Some(term(Expr::symbol(name), number))
        });
        let terms = terms.collect::<Option<Vec<_>>>()?;
        terms.into_iter().reduce(|a, b| Expr::binary(BinaryOp::Add, a, b))
    };
    let (left, right) = match value {
        SpaceValue::Plane(p) => {
            let term = |axis, number| Expr::binary(BinaryOp::Mul, number, axis);
            (axes([p.normal.x, p.normal.y, p.normal.z], &term)?, p.d)
        }
        SpaceValue::Sphere(s) => {
            let term = |axis, number| {
                let inner = Expr::binary(BinaryOp::Sub, axis, number);
                Expr::binary(BinaryOp::Pow, inner, Expr::int(2))
            };
            (axes([s.center.x, s.center.y, s.center.z], &term)?, s.radius * s.radius)
        }
        _ => return None,
    };
    Some(Expr::equation(left, setika_expr::Number::decimal(right).map(Expr::Number)?))
}

/// Vinkelen `radians` i vinkelmålet appen står i: et antall grader, eller radianer.
pub(super) fn angle_in_unit(c: &Construction, radians: Expr) -> Expr {
    if !c.degrees() {
        return radians;
    }
    let factor = Expr::binary(BinaryOp::Div, Expr::int(180), Expr::Constant(Constant::Pi));
    let turned = Expr::binary(BinaryOp::Mul, radians, factor);
    setika_cas::simplify(&turned).unwrap_or(turned)
}

/// Målet `call` regnet ut av motoren, når svaret er et eksakt tall uten desimaler. Målingen er en
/// del av svarlinja, ikke av radens utregning: merkene står som før.
pub(super) fn exactly(call: &Expr, cas: &SymbolicCas) -> Option<Expr> {
    unrounded(call, cas).filter(|e| !setika_cas::has_decimal(e))
}

/// Som [`exactly`], også når tallene er skrevet med desimaler, så lenge motoren ikke har rundet av.
pub(super) fn unrounded(call: &Expr, cas: &SymbolicCas) -> Option<Expr> {
    let (approx, caveat) = (setika_cas::approximation(), setika_cas::caveat());
    setika_cas::clear_approximation();
    let answer = cas.evaluate(CasMode::Exact, call, &Definitions::new());
    let exact = !setika_cas::was_approximated() && !setika_cas::caveat().searched;
    setika_cas::set_approximation(approx);
    setika_cas::set_caveat(caveat);
    answer.ok().filter(|e| exact && e.free_symbols().is_empty())
}

/// Grensen figuren bruker for null når den viser en linje ([`crate::object::near_zero`]).
const NOISE_SHOWN: f64 = 1e-12;

/// Likningen til en linje med tallene i figuren, med alle sifrene, for en linje uten eksakt form
/// (`Halveringslinje`, en linje gjennom et punkt funnet numerisk). Radene under regner videre med
/// den, så et ledd faller bort bare når flyttallene ikke skiller det fra null: et stigningstall på
/// 5·10⁻¹³ er med, mens 10⁻¹⁷ i en vannrett linje er støy.
fn measured_line(c: &Construction, object: &setika_geo::GeoObject) -> Option<Expr> {
    let setika_geo::GeoValue::Line(line) = &object.value else { return None };
    let (x, y) = (Expr::symbol("x"), Expr::symbol("y"));
    let d = line.dir.unit()?;
    // Feilen i retningen: avrundingen av koordinatene, forstørret når retningen er en liten
    // differanse. Et punkt funnet ved søk er ikke mer nøyaktig enn grensen for visning.
    let size = 1.0 + line.origin.x.abs().max(line.origin.y.abs());
    let noise = match super::measure::found_numerically(c, object.id) {
        true => NOISE_SHOWN,
        false => 8.0 * f64::EPSILON * size / line.dir.x.hypot(line.dir.y).min(1.0),
    };
    let is_noise = |v: f64, scale: f64| v.abs() < (noise * scale).min(NOISE_SHOWN);
    let constant = |v: f64, scale: f64| written(if is_noise(v, scale) { 0.0 } else { v });
    if is_noise(d.x, 1.0) {
        return Some(Expr::equation(x, constant(line.origin.x, 1.0)?));
    }
    let slope = d.y / d.x;
    let along = slope * line.origin.x;
    let intercept = line.origin.y - along;
    let scale = 1.0 + line.origin.y.abs() + along.abs();
    // Et stigningstall på ±1 med støy skrives som `x` og `-x`, ikke `1*x`.
    let product = match slope {
        m if is_noise(m - 1.0, 1.0) => x,
        m if is_noise(m + 1.0, 1.0) => Expr::negate(x),
        m => Expr::binary(BinaryOp::Mul, written(m)?, x),
    };
    let right = match (is_noise(slope, 1.0), is_noise(intercept, scale)) {
        (true, _) => constant(intercept, scale)?,
        (false, true) => product,
        (false, false) => Expr::binary(BinaryOp::Add, product, written(intercept)?),
    };
    Some(Expr::equation(y, right))
}

/// Står navnet `name` for en figur med en tilnærmet verdi ([`name_value`])? Da er en rad som
/// regner med navnet, tilnærmet. En linje, et punkt eller en vektor raden over har gitt videre
/// (`from_row`), er merket der. Et punkt med eksakt form står med den i radene
/// ([`super::measure::exact_form`]), og en linje skrevet som likning har sin egen definisjon.
pub(crate) fn name_is_approximate(c: &Construction, name: &str, from_row: bool) -> bool {
    c.find(name)
        .and_then(|id| c.get(id))
        .filter(|o| {
            o.kind.has_size()
                || matches!(
                    o.kind,
                    ObjectKind::Angle | ObjectKind::Circle | ObjectKind::Plane | ObjectKind::Sphere
                )
                || !from_row
                    && (super::measure::is_point_or_vector(o.kind) && exact_form(c, o.id).is_none()
                        || matches!(o.kind, ObjectKind::Line | ObjectKind::Conic)
                            && matches!(
                                symbolic::lookup(c).binding(name),
                                Some(symbolic::Binding::Unusable)
                            ))
        })
        .and_then(|o| name_value(c, o))
        .is_some_and(|(_, approximate)| approximate)
}

/// Målet til figuren ([`size`](setika_geo::GeoValue::size)) eksakt, når det kan avgjøres: lengden ([`exact_length`]), eller arealet og
/// volumet slik `Areal(p)` og `Volum(p)` gir det. `measured` er tallet figuren målte.
pub(crate) fn exact_size(
    c: &Construction,
    o: &setika_geo::GeoObject,
    measured: f64,
    cas: &SymbolicCas,
) -> Option<Expr> {
    if let Some(length) = exact_length(c, o, cas) {
        return Some(length);
    }
    let op = match o.kind {
        ObjectKind::Polygon | ObjectKind::Polygon3 => MeasureOp::Area,
        ObjectKind::Solid => MeasureOp::Volume,
        _ => return None,
    };
    let name = commands::norwegian(Op::Measure(op));
    let call = Expr::call(name, vec![Expr::symbol(o.name.clone())]);
    super::exact_measure(c, &call, measured, cas, &Definitions::new()).or_else(|| match op {
        MeasureOp::Area => super::exact_polygon_area(c, o, name, measured, cas),
        _ => None,
    })
}

/// Den eksakte lengden til et linjestykke eller en bue: fra endepunktene når de er skrevet med
/// tall ([`exact_number`](super::figure_exact::exact_number)), ellers målt slik `Lengde(s)` måles,
/// når den målte lengden er eksakt (endepunkter som `(sqrt(2), 0)` fra `Nullpunkt`, #184).
fn exact_length(
    c: &Construction,
    object: &setika_geo::GeoObject,
    cas: &SymbolicCas,
) -> Option<Expr> {
    super::figure_exact::exact_number(c, object, cas).or_else(|| {
        // Bare mellom to punkter med eksakt form uten desimaltall: med desimaltall står svaret
        // med desimaler (D45), og et punkt funnet numerisk har ingen eksakt lengde.
        let ends = match &object.definition {
            Built::Segment { a, b } => [*a, *b],
            _ => return None,
        };
        let exact_end = |id| exact_form(c, id).is_some_and(|e| !setika_cas::has_decimal(&e));
        (ends.into_iter().all(exact_end) && !super::measure::found_numerically(c, object.id))
            .then(|| exactly(&measured_length(c, object), cas))
            .flatten()
    })
}

/// Er vinkelen målt av `Vinkel` mellom tre punkter (ikke skrevet med tall som `30°`)?
pub(crate) fn measured_angle(object: &setika_geo::GeoObject) -> bool {
    match &object.definition {
        Built::Angle { .. } => true,
        Built::Inline(inline) => inline.tool() == "Angle",
        _ => false,
    }
}

/// Den eksakte vinkelen i radianer, regnet av motoren fra de eksakte formene til punktene
/// (`Vinkel((1, 0), (0, 0), (1/10^18, 1))` gir `atan(10^18)`, ikke `π/2`). Bare mellom punkter med
/// eksakt form uten desimaltall, ikke funnet numerisk, og bare når svaret stemmer med vinkelen i
/// figuren.
pub(crate) fn exact_angle(
    c: &Construction,
    object: &setika_geo::GeoObject,
    cas: &SymbolicCas,
) -> Option<Expr> {
    if super::measure::found_numerically(c, object.id) {
        return None;
    }
    // Et punkt uten egen form (`PunktPå(f, 2)`) står med den eksakte verdien radene under får.
    let form = |id| {
        exact_form(c, id).or_else(|| match name_value(c, c.get(id)?)? {
            (value, false) => Some(value),
            _ => None,
        })
    };
    // Et punkt som objekt, eller skrevet inn i kallet (`Vinkel((1, 0), A, (0, 1))`).
    let point = |e: &Expr| match e {
        Expr::Symbol(name) => form(c.find(name)?),
        Expr::Tuple(_) if e.free_symbols().is_empty() => Some(e.clone()),
        _ => None,
    };
    let forms: Vec<Expr> = match &object.definition {
        Built::Angle { a, vertex, c: end } => {
            [*a, *vertex, *end].into_iter().map(form).collect::<Option<_>>()?
        }
        Built::Inline(inline) if inline.tool() == "Angle" => {
            let args = defined_args(c, object).filter(|args| args.len() == 3)?;
            args.iter().map(point).collect::<Option<_>>()?
        }
        _ => return None,
    };
    if forms.iter().any(setika_cas::has_decimal) {
        return None;
    }
    let call = Expr::call(commands::norwegian(Op::Measure(MeasureOp::Angle)), forms);
    let answer = exactly(&call, cas)?;
    // Et kall motoren ikke regnet ut, gir ikke noe tall her.
    let radians = object.value.as_number()?;
    let value = setika_expr::eval_f64(&answer, &setika_expr::EmptyEnv).ok()?;
    ((value - radians).abs() <= 1e-9 * radians.abs().max(1.0)).then_some(answer)
}

fn measured_length(c: &Construction, object: &setika_geo::GeoObject) -> Expr {
    let length = commands::norwegian(Op::Measure(MeasureOp::Length));
    let call = Expr::call(length, vec![Expr::symbol(object.name.clone())]);
    measured(&call, c, &Definitions::new())
}

/// Hvorfor mangekanten ikke har noe areal: sidene krysser hverandre, eller hjørnene i rommet ligger
/// ikke i ett plan. `None` når den har det, og for andre figurer.
fn polygon_fault(o: &setika_geo::GeoObject) -> Option<Message> {
    match &o.value {
        setika_geo::GeoValue::Space(setika_geo::SpaceValue::Polygon(points)) => {
            setika_geo::corner_fault(points)
        }
        setika_geo::GeoValue::Polygon(points) => setika_geo::geom::crosses_itself(points)
            .then(|| setika_expr::msg!("geo.polygonCrosses")),
        _ => None,
    }
}

/// Feilen når en rad regner med figuren `object`, skrevet `name` (navnet eller `$n`), og den ikke har
/// noe tall eller noen likning ([`name_value`]).
pub(super) fn unusable(object: Option<&setika_geo::GeoObject>, name: &str) -> Message {
    object.and_then(polygon_fault).unwrap_or_else(|| setika_expr::msg!("fn.unusable", name = name))
}

/// Feilen raden får når et navn i `expr` står for noe motoren ikke regner med, der motorens egen feil
/// ikke sier hva som er galt (#176): en figur uten ett tall eller én likning, som har kallet som
/// lager den som definisjon (`r = Stråle(A, B)`, [`name_value`]), og `x(N)` når `N` står for
/// alle løsningene.
pub(super) fn name_error(
    expr: &Expr,
    error: &ErrorDto,
    definitions: &Definitions,
    c: &Construction,
) -> Option<Message> {
    if ["cas.notList", "cas.notPoint", "cas.usageHelp", "cas.coordinateOfValue", "fn.unusable"]
        .contains(&error.code.as_str())
        && let Some(message) = several_figures(expr, c)
    {
        return Some(message);
    }
    match error.code.as_str() {
        "cas.notPoint" | "cas.notVector" | "cas.notRelation" => {
            let figure = |name: &String| {
                definitions.get(name).is_some_and(|d| {
                    d.params.is_none()
                        && d.sequence.is_none()
                        && matches!(d.pieces.as_slice(), [piece] if figure_call(&piece.value))
                }) || c
                    // `v = Vinkel((1, 0), A, A)`: figuren finnes, men har ingen verdi.
                    .find(name)
                    .and_then(|id| c.get(id))
                    .is_some_and(|o| o.kind == ObjectKind::Angle && !o.value.is_defined())
            };
            let name = expr.free_symbols().into_iter().find(figure)?;
            Some(unusable(c.find(&name).and_then(|id| c.get(id)), &name))
        }
        "cas.coordinateOfValue" => {
            let name = coordinate_of(expr, &|n| super::measure::for_solutions(n, c, definitions))?;
            Some(setika_expr::msg!("cas.coordinateOfSolutions", name = name))
        }
        _ => None,
    }
}

/// Meldingen når et mål i `expr` gjelder en figurkommando med flere løsninger
/// (`Stigning(Tangent(P, c))` med to tangenter): eleven skriver hvilken, som i en figurkommando.
fn several_figures(expr: &Expr, c: &Construction) -> Option<Message> {
    if let Expr::Call { name, args } = expr
        && commands::named(name).any(|r| matches!(r.op, Op::Measure(_)))
        && let Some(message) = ambiguous_argument(args, c)
    {
        return Some(message);
    }
    expr.children().into_iter().find_map(|e| several_figures(e, c))
}

/// Meldingen når en av `args` er en figurkommando med flere løsninger.
pub(super) fn ambiguous_argument(args: &[Expr], c: &Construction) -> Option<Message> {
    args.iter().find_map(|a| match a {
        Expr::Call { name, args }
            if commands::named(name).any(|r| matches!(r.op, Op::Construction { .. })) =>
        {
            c.nested_ambiguity(name, args)
        }
        _ => None,
    })
}

/// Feilen for en rad som bare er navnet på en figur uten et tall, når figuren selv har gitt den
/// navn (`Stråle(A, B)` og så `l`): motoren kjenner ikke navnet og ville svart med det (#197).
pub(super) fn unusable_name(
    expr: &Expr,
    definitions: &Definitions,
    c: &Construction,
) -> Option<Message> {
    let Expr::Symbol(name) = expr else { return None };
    let object = c.get(c.find(name)?)?;
    use ObjectKind::{Polygon, Polygon3, Ray, Sector, Solid};
    (matches!(object.kind, Ray | Polygon | Sector | Polygon3 | Solid)
        && !definitions.contains_key(name))
    .then(|| unusable(Some(object), name))
}

/// Feilen for en funksjon som bruker en mangekant uten areal (`f(x) := K*x`): regningen lar navnet
/// stå, og raden ville vist en funksjon uten verdi noe sted.
pub(super) fn without_area(result: &Expr, c: &Construction) -> Option<Message> {
    let Expr::Assign { params: Some(_), .. } = result else { return None };
    result.free_symbols().iter().find_map(|name| polygon_fault(c.get(c.find(name)?)?))
}

/// Navnet i det første kallet `x(N)`, `y(N)` eller `z(N)` der `wanted(N)`.
fn coordinate_of(expr: &Expr, wanted: &dyn Fn(&str) -> bool) -> Option<String> {
    if let Expr::Call { name, args } = expr
        && matches!(name.as_str(), "x" | "y" | "z")
        && let [Expr::Symbol(n)] = args.as_slice()
        && wanted(n)
    {
        return Some(n.clone());
    }
    expr.children().into_iter().find_map(|e| coordinate_of(e, wanted))
}

/// Et kall som bygger en figur i planet eller rommet (`Mangekant(A, B, C)`, `Stråle(A, B)`).
fn figure_call(e: &Expr) -> bool {
    use commands::Owner;
    let Expr::Call { name, .. } = e else { return false };
    commands::named(name).next().is_some()
        && commands::named(name).all(|c| matches!(c.owner(), Owner::Construction | Owner::Space))
}

/// Verdien med navnet foran når raden har et (`A := …`), som svaret motoren ville gitt.
pub(super) fn named_value(full: &Expr, value: Expr) -> Expr {
    match full {
        Expr::Assign { name, params: None, .. } => Expr::assign(name.clone(), None, value),
        _ => value,
    }
}

/// Punktet i planet som tallpar, med tallene slik de skrives.
pub(super) fn point_expr(value: &setika_geo::GeoValue) -> Option<Expr> {
    let p = value.as_point()?;
    // Avrundingsrester (`-3.67·10^-16` ved siden av `-9.425`) er null, som i punktet figuren viser.
    let [x, y] = format::tidy_coordinates([p.x, p.y]);
    Some(Expr::Tuple(vec![written(x)?, written(y)?]))
}

/// Et mål som er et tall uten enhet (`Avstand`, `Areal`, `Stigning`), og y-verdien til et sted
/// (`Verdi(s, 1)`, E138 (a)). Vinkler har grader, og `ErParallell` svarer sann/usann, så de står
/// utenfor.
fn measures_a_number(e: &Expr) -> bool {
    use setika_expr::commands::{MeasureOp as M, Op, PathOp};
    let Expr::Call { name, .. } = e else { return false };
    commands::named(name).any(|r| {
        matches!(
            r.op,
            Op::Measure(
                M::Distance
                    | M::Area
                    | M::Perimeter
                    | M::Slope
                    | M::Length
                    | M::Radius
                    | M::Volume
                    | M::SurfaceArea
            ) | Op::Path(PathOp::ValueAt)
        )
    })
}

/// Likningen til kjeglesnittet raden eier, på formen eleven har valgt (`conic_form`):
/// standardform (sentrum og radius, `(x - 2)^2 + (y + 1)^2 = 9`) til eleven velger generell form
/// (T36). Står det desimaltall i raden, skrives likningen med desimaler. Finnes ingen eksakt form
/// (irrasjonale tall), står likningen med desimaltall (≈), men en likningsrad på standardform står
/// som eleven skrev den. En figurrad (`k := Ellipse(F, G, P)`) svarer alltid med likningen.
pub(super) fn conic_answer(
    saved: &Row,
    written: &Expr,
    c: &Construction,
    is_figure: bool,
) -> Option<(ValueDto, ResultSign)> {
    let object = saved.object(c)?;
    match is_figure {
        // En rad med kommandoen har likningen fra [`figure_outcome`].
        true => None,
        false => sphere_form(object, c),
    }
    .or_else(|| conic_form(object, written, c, is_figure))
}

/// Likningen til kula eleven skrev som likning, på standardform som sirkelen i planet (#252).
/// Likningen uten løsninger (`x^2 + y^2 + z^2 = -1`) er den tomme mengden.
fn sphere_form(object: &setika_geo::GeoObject, c: &Construction) -> Option<(ValueDto, ResultSign)> {
    if object.kind != ObjectKind::Surface {
        return None;
    }
    let value = match super::degenerate_sphere(c, object) {
        Some(super::Degenerate::Empty) => {
            ValueDto { text: "∅".to_owned(), latex: r"\emptyset".to_owned() }
        }
        Some(super::Degenerate::Point(equation)) => shown(&super::run::readable(&equation, c)),
        None => return surface_form(object, c, false),
    };
    Some((value, ResultSign::Gives))
}

/// Likningen til et plan eller en kule, og tegnet foran.
fn surface_form(
    object: &setika_geo::GeoObject,
    c: &Construction,
    decimal: bool,
) -> Option<(ValueDto, ResultSign)> {
    let (equation, exact) = crate::render::space::equation(c, object, decimal)?;
    Some((equation, if exact { ResultSign::Gives } else { ResultSign::Approx }))
}

/// Likningen en rad med bare navnet til en sirkel eller et kjeglesnitt (`c`) viser: den samme som
/// raden som laget figuren, ikke ganget ut (#260). Gir også likningen `$n` står for når det er en
/// sirkel laget med en kommando.
pub(super) fn named_conic(
    name: &str,
    c: &Construction,
    cas: &SymbolicCas,
    definitions: &Definitions,
    decimal: bool,
) -> Option<(ValueDto, ResultSign, Option<Expr>)> {
    let object = c.get(c.find(name)?)?;
    if let Some((shown, exact, expr)) = circle_answer(c, object.id, cas, definitions, decimal) {
        let sign = if exact { ResultSign::Gives } else { ResultSign::Approx };
        return Some((shown, sign, Some(expr)));
    }
    let written = c.definition_expr(object.id).ok();
    let equation = written.as_ref().map(|e| e.assigned_value().unwrap_or(e));
    let (shown, sign) = match (object.kind, equation) {
        // Et plan skrevet som likning står slik det er skrevet.
        (ObjectKind::Plane, Some(Expr::Equation { .. })) => return None,
        (ObjectKind::Surface, _) => sphere_form(object, c)?,
        (ObjectKind::Plane | ObjectKind::Sphere, _) => surface_form(object, c, decimal)?,
        _ => conic_form(object, written.as_ref()?, c, true)?,
    };
    Some((shown, sign, None))
}

/// Likningen navnet på et kjeglesnitt står for i regning: den raden viser, og med alle sifrene i
/// figuren når den bare finnes med desimaltall.
fn conic_value(c: &Construction, object: &setika_geo::GeoObject) -> Option<(Expr, bool)> {
    use crate::render::conic;
    let written = c.definition_expr(object.id).ok()?;
    let equation = |value: ValueDto| match setika_expr::parse(&value.text) {
        Ok(e @ Expr::Equation { .. }) => Some(e),
        _ => None,
    };
    match conic::exact(object) {
        Some(exact) if conic::as_written(&exact, c, object.id) == Some(true) => {
            let exact = defined(c, &equation(exact)?);
            let decimal = setika_cas::has_decimal(&written);
            Some((if decimal { from_decimals(&exact) } else { exact }, false))
        }
        _ => Some((equation(conic::full(object)?)?, true)),
    }
}

fn conic_form(
    object: &setika_geo::GeoObject,
    written: &Expr,
    c: &Construction,
    is_figure: bool,
) -> Option<(ValueDto, ResultSign)> {
    let setika_geo::GeoValue::Conic(conic) = &object.value else { return None };
    let decimal = || crate::render::conic::decimal(object, conic);
    match crate::render::conic::exact(object) {
        // Desimaler i inndata gir desimalsvar; ≈ når avrundingen endrer et tall (`1/3` blir
        // `0.3333333333`).
        Some(exact) if setika_cas::has_decimal(written) => decimal().map(|d| {
            // Et tall med flere sifre enn figuren har (`y = -1.00000000000000001`), er avrundet
            // alt i figuren, så det skrevne avgjør også her (#225).
            let shown = same_numbers(&exact, &d)
                && crate::render::conic::as_written(&exact, c, object.id) == Some(true);
            (d, if shown { ResultSign::Gives } else { ResultSign::Approx })
        }),
        // Brøkene i den eksakte formen er funnet fra flyttall. Likningen eleven skrev, eller den
        // bygd fra tallene i definisjonen, avgjør om de stemmer (#46): ellers står desimalformen
        // med ≈.
        Some(equation)
            if crate::render::conic::as_written(&equation, c, object.id) == Some(true) =>
        {
            Some((equation, ResultSign::Gives))
        }
        Some(_) => decimal().map(|e| (e, ResultSign::Approx)),
        // Uten eksakt form (`sqrt(2)` i et kjeglesnitt) er svaret desimalformen med ≈, på den
        // valgte formen; likningen slik den er skrevet bare når desimalformen mangler.
        None => decimal().map(|e| (e, ResultSign::Approx)).or_else(|| {
            if is_figure {
                return None;
            }
            let equation = written.assigned_value().unwrap_or(written);
            matches!(equation, Expr::Equation { .. }).then(|| {
                let value = ValueDto {
                    text: setika_expr::to_text(equation),
                    latex: setika_expr::to_latex(equation),
                };
                (value, ResultSign::Gives)
            })
        }),
    }
}

/// Viser `a` og `b` de samme tallene, med samme form ellers? Ledd uten navn sammenlignes som
/// tall (`1/3` mot `0.3333333333` er ulike, `2` mot `2.0` like).
fn same_numbers(a: &ValueDto, b: &ValueDto) -> bool {
    fn same(a: &Expr, b: &Expr) -> bool {
        let env = setika_expr::EmptyEnv;
        if a.free_symbols().is_empty() && b.free_symbols().is_empty() {
            return match (setika_expr::eval_f64(a, &env), setika_expr::eval_f64(b, &env)) {
                (Ok(x), Ok(y)) => (x - y).abs() <= 1e-12 * x.abs().max(1.0),
                _ => false,
            };
        }
        let (ca, cb) = (a.children(), b.children());
        std::mem::discriminant(a) == std::mem::discriminant(b)
            && ca.len() == cb.len()
            && (!ca.is_empty() || a == b)
            && ca.iter().zip(&cb).all(|(x, y)| same(x, y))
    }
    match (setika_expr::parse(&a.text), setika_expr::parse(&b.text)) {
        (Ok(a), Ok(b)) => same(&a, &b),
        _ => false,
    }
}

/// `true` når tallene `value` viser, er den eksakte vektoren `o`, avgjort av motoren.
fn shows_exact_vector(c: &Construction, o: &setika_geo::GeoObject, value: &ValueDto) -> bool {
    let Some((x, y)) = super::figure_exact::vector_of(c, o.id) else { return false };
    let Ok(expr) = setika_expr::parse(&value.text) else { return false };
    let items = match &expr {
        Expr::Tuple(items) => items.as_slice(),
        _ => expr.vector_items().unwrap_or_default(),
    };
    let equal = |exact: Expr, item: &Expr| {
        let equation = Expr::Equation { lhs: Box::new(exact), rhs: Box::new(item.clone()) };
        setika_cas::decide(&equation) == Some(true)
    };
    matches!(items, [a, b] if equal(x, a) && equal(y, b))
}

/// Tallet slik det skrives: heltall som heltall, ellers som desimaltall.
pub(super) fn written(v: f64) -> Option<Expr> {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        return Some(Expr::int(v as i64));
    }
    setika_expr::Number::decimal(v).map(Expr::Number)
}

/// Likningen til sirkelen `id`, og om den er eksakt. Er sentrum og punktet (eller radien) skrevet
/// inn eller frie punkter, regner motoren den eksakt, med navnene objektene er skrevet med; ellers
/// er det tallene i figuren, avrundet.
fn circle_answer(
    c: &Construction,
    id: ObjectId,
    cas: &SymbolicCas,
    definitions: &Definitions,
    decimal: bool,
) -> Option<(ValueDto, bool, Expr)> {
    use setika_expr::BinaryOp::{Add, Pow, Sub};
    let object = c.get(id)?;
    if object.kind != ObjectKind::Circle {
        return None;
    }
    let exact = || {
        let square = |e: Expr| Expr::binary(Pow, e, Expr::int(2));
        let circle = super::circle::of_object(c, object)?;
        let square_of_radius = circle.radius_squared()?;
        let Expr::Tuple(center) = circle.center else { return None };
        let [cx, cy] = <[Expr; 2]>::try_from(center).ok()?;
        // Som i en vanlig rad: står det desimaltall i spørsmålet, eller viser raden desimaltall,
        // skrives svaret med desimaler, og med ≈ når et siffer er avrundet bort.
        let rounded = std::cell::Cell::new(false);
        let simple = |e: Expr| {
            let e = super::figure_numbers::distributions(measured(&e, c, definitions), c);
            let answer = cas.evaluate(CasMode::Exact, &e, definitions)?;
            // Avrundingen gjelder bare det eleven ser. Referanser bruker hele svaret, merket som
            // desimaltall når spørsmålet hadde det, så raden under viser samme form (#198).
            let decimals = setika_cas::has_decimal(&e);
            let display = if decimal || decimals {
                let display = setika_cas::decimalize(&answer, engine::DIGITS).ok();
                if display.as_ref().is_some_and(|d| !setika_cas::same_value(&answer, d)) {
                    rounded.set(true);
                }
                display
            } else {
                None
            };
            let shown = shown(&as_read(c, display.as_ref().unwrap_or(&answer)));
            Ok::<_, Message>((shown, if decimals { from_decimals(&answer) } else { answer }))
        };
        let inner = |name: &str, at: Expr| {
            let symbol = Expr::symbol(name);
            let (display, term) = simple(Expr::binary(Sub, symbol.clone(), at)).ok()?;
            Some(((term != symbol).then_some(display), term))
        };
        let (radius_display, radius) = simple(square_of_radius).ok()?;
        let (x, dx) = inner("x", cx)?;
        let (y, dy) = inner("y", cy)?;
        let display = crate::object::circle_form(x, y, radius_display);
        let equation = Expr::equation(Expr::binary(Add, square(dx), square(dy)), radius);
        Some((display, !rounded.get(), equation))
    };
    if let Some((equation, exact, expr)) = exact() {
        return Some((equation, exact, expr));
    }
    match &object.value {
        setika_geo::GeoValue::Circle { center, radius } => {
            let term = |n: &str, v: f64| {
                Some(Expr::binary(
                    Pow,
                    Expr::binary(Sub, Expr::symbol(n), symbolic::number(v).ok()?),
                    Expr::int(2),
                ))
            };
            let expr = Expr::equation(
                Expr::binary(Add, term("x", center.x)?, term("y", center.y)?),
                symbolic::number(radius * radius).ok()?,
            );
            Some((crate::object::circle_equation(*center, *radius), false, expr))
        }
        _ => None,
    }
}

/// En rad som viser en figur laget med en konstruksjonskommando (`c = Sirkel(A, B)`). Motoren har
/// ikke noe svar på den, så raden står som den er skrevet.
pub(super) fn figure_row(saved: &Row, written: &Expr, expr: &Expr, c: &Construction) -> bool {
    use ObjectKind as K;
    let Some(object) = saved.object(c) else { return false };
    let (name, kind) = (object.name.as_str(), Some(object.kind));
    let figure = matches!(
        kind,
        Some(
            K::Line
                | K::Segment
                | K::Ray
                | K::Circle
                | K::Polygon
                | K::Conic
                | K::Arc
                | K::Sector
                | K::Locus
        )
    );
    let value = value_of(expr, name).unwrap_or(expr);
    // En punktliste (fra Python, regnearket eller statistikken) står som den er skrevet. Bare en
    // liste som står skrevet i raden: `L := $2` etter `Toppunkt(f)` svarer med punktene, ikke
    // med kommandoen objektet er laget av (T5).
    let written = value_of(written, name).unwrap_or(written);
    let points = kind == Some(K::List)
        && matches!(written, Expr::List(items) if items.iter().all(|i| matches!(i, Expr::Tuple(_))));
    points
        || (figure && matches!(value, Expr::Call { .. }))
        || (kind == Some(K::Vector)
            && expr
                .vector_items()
                .is_some_and(|items| items.iter().all(|v| matches!(v, Expr::Number(_)))))
}

/// En rad som tegnes av en CAS-kommando ([`drawn_by_cas`]): motoren svarer på den først, og den
/// blir en figurrad bare når motoren ikke kan (`Tangent(C, c, 1)` fra et punkt til en sirkel).
pub(super) fn answered_by_cas(saved: &Row, full: &Expr, c: &Construction) -> bool {
    let name = saved.shown_name(c).unwrap_or_default();
    matches!(value_of(full, name).unwrap_or(full), Expr::Call { name, .. } if drawn_by_cas(name))
}

/// E98, D402: en parameterframstilling (`l: (1, 0, 0) + t*[1, a, 0]`) gjøres om til `Linje(…)` før
/// den regnes (`rows/parameter_line.rs`). Med bare tall lager figuren linjen, og raden viser den med
/// parameteren (`cas/names.rs`). Med en ukjent i punktet eller retningen blir det ingen figur, og
/// svaret ville stått som kallet: da vises `P + t·v` med parameteren eleven skrev. Det radene under
/// regner med (`result`), er fortsatt linjen.
pub(super) fn parameter_line_answer(
    saved: &Row,
    line: Option<&ParameterLine>,
    mut outcome: Outcome,
    c: &Construction,
) -> Outcome {
    if outcome.error.is_some() || saved.object(c).is_some() {
        return outcome;
    }
    let Some(form) = line.zip(outcome.result.as_ref()).and_then(|(l, r)| parameter_form(l, r))
    else {
        return outcome;
    };
    let sign = outcome.lines.first().map_or(ResultSign::Gives, |l| l.sign);
    let value = form;
    outcome.lines = vec![result::line(sign, value.clone())];
    outcome.decimal = None;
    outcome.output = Some(value);
    outcome
}

/// Er svaret en linje eleven skrev som parameterframstilling? Den står med det ukjente tallet, som
/// skrevet.
pub(super) fn written_as_parameter_line(line: Option<&ParameterLine>, outcome: &Outcome) -> bool {
    line.zip(outcome.result.as_ref()).is_some_and(|(l, r)| parameter_form(l, r).is_some())
}

/// `P + t·v` for svaret `Linje(P, v)` (eller `l = Linje(P, v)`), med parameteren eleven skrev.
/// Teksten skrives som linjene i figuren (`render/space.rs`, `l = (1, 0, 0) + t·[1, 2, 0]`).
/// `None` ellers, også i planet, der linjen går gjennom to punkter.
fn parameter_form(line: &ParameterLine, answer: &Expr) -> Option<ValueDto> {
    use setika_expr::BinaryOp::{Add, Mul};
    use setika_expr::commands::{Op, SpaceOp};
    let (name, call) = match answer {
        Expr::Assign { name, params: None, pieces } => match pieces.as_slice() {
            [piece] if piece.condition.is_none() => (Some(name), &piece.value),
            _ => return None,
        },
        other => (None, other),
    };
    let Expr::Call { name: called, args } = call else { return None };
    let [point, direction] = args.as_slice() else { return None };
    let line_call = commands::named(called).any(|r| r.op == Op::Space(SpaceOp::Line));
    if !line_call || direction.vector_items().is_none() {
        return None;
    }
    let parameter = &line.parameter;
    let step = Expr::binary(Mul, Expr::symbol(parameter.clone()), direction.clone());
    let form = Expr::binary(Add, point.clone(), step);
    let form = match name {
        Some(name) => Expr::assign(name, None, form),
        None => form,
    };
    let prefix = name.map(|n| format!("{n} = ")).unwrap_or_default();
    let (point, direction) = (shown(point).text, shown(direction).text);
    Some(ValueDto {
        text: format!("{prefix}{point} + {parameter}·{direction}"),
        latex: shown(&form).latex,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(parameter: &str, answer: &str) -> Option<String> {
        let answer = setika_expr::parse(answer).expect("svaret kan leses");
        let line =
            ParameterLine { line: answer.clone(), parameter: parameter.to_owned(), equation: None };
        parameter_form(&line, &answer).map(|v| v.text)
    }

    #[test]
    fn a_parameter_line_with_unknowns_is_shown_as_written() {
        assert_eq!(
            form("t", "l = Linje((1, 0, 0), [1, a, 0])").as_deref(),
            Some("l = (1, 0, 0) + t·[1, a, 0]")
        );
        // Parameteren eleven skrev, og uten navn.
        assert_eq!(
            form("s", "Linje((1, b, 0), [1, 2, 0])").as_deref(),
            Some("(1, b, 0) + s·[1, 2, 0]")
        );
    }

    #[test]
    fn other_rows_keep_their_answer() {
        // I planet er svaret en likning, eller linjen gjennom to punkter.
        assert_eq!(form("t", "l: y = a*x - a"), None);
        assert_eq!(form("t", "Linje((1, 0), (2, a))"), None);
    }
}
