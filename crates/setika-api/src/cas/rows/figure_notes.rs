//! Det figuren sier om en rad: glidere som mangler, forklaringen når en kommando får feil argumenter, og
//! «Fra figuren: …». Eier ikke tegningen av raden (`sync`).

use super::above::Above;
use super::locals::Locals;
use super::reading::UNKNOWNS;
use super::row::Row;
use super::row_sliders::{make_sliders, undefined_in};
use super::source::graphics_source;
use super::sync::may_draw;
use crate::ErrorDto;
use crate::cas::engine::{Definitions, SymbolicCas};
use setika_expr::Message;
use setika_expr::commands::{self, Op, VectorOp};
use setika_expr::msg;
use setika_expr::{BinaryOp, Expr};
use setika_geo::Sliders;
use setika_geo::{Construction, Dimension, GeoError, ObjectKind};
use std::collections::BTreeSet;

/// Navnene som må bli glidere før rad `row` kan vises, eller før objektet til en vist rad som er
/// skrevet om (`f(x) = a x^2`), kan følge teksten. Glidere lages ikke ved Enter (brukerens valg
/// S1, `SLIDERS_ON_ENTER`), så raden spør med «Lag glidere». Visningen prøves på en kopi av
/// konstruksjonen (`trial`, laget første gang den trengs), og bare når raden har et navn som
/// ikke er definert.
pub(super) fn wanted_sliders(
    c: &Construction,
    rows: &[Row],
    row: usize,
    locals: &Locals,
    // Det raden ser av radene over, og etter alle radene, når utregningen har det.
    known: Option<(&Locals, &Locals, Option<usize>)>,
    trial: &mut Option<Construction>,
) -> Option<Vec<String>> {
    let saved = &rows[row - 1];
    let expr = c.parse_over(&locals.figure, &saved.input).ok()?;
    let params: BTreeSet<&String> = match &expr {
        Expr::Assign { params: Some(p), .. } => p.iter().collect(),
        _ => BTreeSet::new(),
    };
    let unknown = expr.free_symbols().into_iter().any(|n| {
        !matches!(n.as_str(), "x" | "y" | "z")
            && !params.contains(&n)
            && !locals.contains_key(n.as_str())
            && c.find(&n).is_none()
    });
    if !unknown {
        return None;
    }
    let above = known.map(|(before, end, corrected_from)| {
        Above::new(rows, c, before.clone(), end.clone(), corrected_from)
    });
    if !may_draw(saved, row, rows, c, above.as_ref()) {
        return None;
    }
    let copy = trial.get_or_insert_with(|| c.clone());
    let names = undefined_in(copy, rows, row, above.as_ref());
    if names.is_empty() {
        return Some(names);
    }
    // Knappen tilbys bare på en rad som selv tegner noe som avhenger av navnene (G1): en rad som
    // `f(1/k)` svarer symbolsk, og tegner ingenting. Prøves som «Lag glidere» på kopien.
    // `try_out` holder ikke regnearket i takt, så de nye gliderne ikke tolker alle formlene på
    // nytt (E10). Om objektet kan tegnes, avhenger av slaget og definisjonen, ikke av cellene.
    let mut rows = rows.to_vec();
    let mut draws = false;
    copy.try_out(|copy| {
        make_sliders(copy, &mut rows, row, &names, above.as_ref())?;
        draws = rows[row - 1].object(copy).is_some_and(crate::cas::rows::drawable);
        Ok(())
    });
    Some(if draws { names } else { Vec::new() })
}

/// Er raden et kall til en konstruksjonskommando?
pub(super) fn builds(full: &Expr) -> bool {
    matches!(full.assigned_value().unwrap_or(full), Expr::Call { name, .. }
        if commands::named(name).any(|r| matches!(r.op, Op::Construction { .. })))
}

/// Kallet uten vilkåret, når svaret er kallet i raden med et vilkår (`SkjæringYAkse(1/(1 - x))` når
/// `|x| < 1`).
pub(super) fn conditional_echo(result: &Expr, full: &Expr) -> Option<Expr> {
    let (value, conditions) =
        setika_cas::split_conditions(result.assigned_value().unwrap_or(result));
    let about_curve = |c: &Expr| c.free_symbols().iter().all(|n| UNKNOWNS.contains(&n.as_str()));
    let echo = !conditions.is_empty()
        && conditions.iter().all(about_curve)
        && matches!((&value, full.assigned_value().unwrap_or(full)),
            (Expr::Call { name: a, .. }, Expr::Call { name: b, .. }) if a == b && builds(full));
    echo.then(|| match result {
        Expr::Assign { name, params: None, .. } => Expr::assign(name.clone(), None, value),
        _ => value,
    })
}

/// Lot motoren raden stå uregnet: det samme uttrykket, eller samme kommando med navnene satt inn
/// (`Skjæring(f, g)` blir `Skjæring(x^2, x^2)`, L3-C-8)?
pub(super) fn left_as_written(result: Option<&Expr>, full: &Expr) -> bool {
    // `A := Skjæring(f, g)`: kallet teller, ikke navnet foran.
    fn bare(e: &Expr) -> &Expr {
        match e {
            Expr::Assign { params: None, .. } => e.assigned_value().unwrap_or(e),
            other => other,
        }
    }
    match (result.map(bare), bare(full)) {
        // Koordinatene er et svar på `Vektor(A, B)`, også om de står i et kall med samme navn.
        (Some(vector), full) if vector.vector_items().is_some() => vector == full,
        (Some(Expr::Call { name: a, .. }), Expr::Call { name: b, .. }) => a == b,
        (result, full) => result == Some(full),
    }
}

/// Forklaringen figuren gir når en konstruksjonskommando får argumenter den ikke kan bruke
/// (`Midtpunkt(A, 3, 4)`, `Skjæring(a, y = x)`, `Normal(1, 2)`). Motoren
/// har da bare en uklar feil (`cas.notPoint`) eller lar kallet stå uregnet. Kallet prøves på en
/// kopi av konstruksjonen (`trial`), som rulles tilbake. `None` når figuren godtar kallet, eller
/// feilen ikke forklarer argumentene (et navn som ikke er definert, gir «Lag glidere»).
pub(super) fn figure_refusal(
    c: &Construction,
    rows: &[Row],
    row: usize,
    full: &Expr,
    trial: &mut Option<Construction>,
) -> Option<Message> {
    let value = match full {
        Expr::Assign { params: None, .. } => full.assigned_value().unwrap_or(full),
        other => other,
    };
    let Expr::Call { name, .. } = value else { return None };
    let call = name.as_str();
    if !commands::named(name).any(|r| r.owner() != commands::Owner::Cas) {
        return None;
    }
    let expr = graphics_source(rows, row, c).ok()?;
    let copy = trial.get_or_insert_with(|| c.clone());
    // En handling som ikke lar seg gjøre (`SettVerdi(b, 3)` på et avhengig tall), sier hvorfor:
    // ellers sto raden uten svar, og ingenting skjedde (E138 (b)).
    let action = commands::named(call).all(|r| r.owner() == commands::Owner::Action);
    // `Skjæring(f, g)` uten punkter, et søk uten treff i utsnittet, og `Asymptote(k)` for en ellipse:
    // raden sto uregnet uten melding (E34 (4), E138 (a)).
    let crossing = commands::named(call).any(|r| is_intersection(&r.op));
    let error = copy.try_out(|copy| copy.input_with(expr, Sliders::Reject))?;
    match if crossing { error.of_crossing() } else { error.of_search() } {
        e if action => Some(e.message()),
        e @ (GeoError::Arguments { .. } | GeoError::WrongType { .. }) => Some(e.message()),
        GeoError::InvalidDefinition(m) | GeoError::InvalidExpression(m) if m.is_sentence() => {
            Some(m)
        }
        // `NLøsODE(y'' = y; 0, 1)`: skrivemåten kommandoen tar, med innledningen (E151).
        // `Skjæring(k, j)` for to kuler: rommet har ingen slik kommando, og raden sto stille (E151).
        // `Tekst("hei", 3)`: teksten må stå i et punkt (E151).
        GeoError::InvalidDefinition(m) | GeoError::InvalidExpression(m)
            if m.is("ode.solveForm")
                || m.is("ode.fieldForm")
                || m.is("space.commandMismatch")
                || m.is("geo.invalidIndex")
                || m.is("geo.argumentPositiveInteger")
                || m.is("geo.textPosition") =>
        {
            Some(msg!("geo.invalidDefinition", reason = m))
        }
        // `Boksplott(3)`: uten melding sto kallet uregnet (A6).
        GeoError::InvalidExpression(m) if m.is("geo.listRequired") => Some(msg!("list.required")),
        // CAS-motoren nektet kallet inne i figuren (`Ekstremalpunkt(f, x, -20, 20)`): meldingen er
        // svaret, ikke et ekko av inndata (E106).
        GeoError::Symbolic(m) => Some(m),
        _ => None,
    }
}

/// E157: punktene `Skjæring(f, g)` (eller `Nullpunkt(f)`) uten navn gir, når alle finnes fra før,
/// for eksempel fra `GrafSkjæring(f, g)`. Raden lager ingen nye, men viser dem som finnes. Tom ellers.
pub(super) fn existing_points(
    c: &Construction,
    rows: &[Row],
    row: usize,
    full: &Expr,
) -> Vec<setika_geo::ObjectId> {
    // Bare grafkommandoene: kilden under er en gjennomgang av radene over.
    let Expr::Call { name, .. } = full else { return Vec::new() };
    let graph_command = commands::named(name).any(|r| {
        matches!(
            r.op,
            Op::Construction {
                tag: "Root" | "Extremum" | "Intersection" | "GraphIntersection",
                ..
            }
        )
    });
    if !graph_command {
        return Vec::new();
    }
    match graphics_source(rows, row, c) {
        Ok(expr @ Expr::Call { .. }) => c.existing_graph_points(&expr),
        _ => Vec::new(),
    }
}

/// E105: `Tangentvektor(r, a)` der `a` er glideren til punktraden `A := Punkt(r)` (G1). Glideren
/// gjelder bare den raden, så `a` er et ukjent tall her og pilen kan ikke tegnes; raden peker på
/// punktet i stedet. Et tall `a` som er definert for alle radene, virker som før.
pub(super) fn slider_of_curve_point(
    expr: &Expr,
    rows: &[Row],
    row: usize,
    c: &Construction,
    locals: &Locals,
) -> Option<Message> {
    let value = match expr {
        Expr::Assign { params: None, .. } => expr.assigned_value().unwrap_or(expr),
        other => other,
    };
    let Expr::Call { name, args } = value else { return None };
    if !commands::named(name).any(|r| r.op == Op::Vector(VectorOp::Tangent)) {
        return None;
    }
    let [Expr::Symbol(curve), Expr::Symbol(arg)] = args.as_slice() else { return None };
    if locals.defined_at(arg).is_some() || c.find_written(arg).is_some() {
        return None;
    }
    rows.iter().enumerate().filter(|(i, _)| i + 1 != row).find_map(|(i, other)| {
        if !other.sliders.iter().any(|s| &s.name == arg) {
            return None;
        }
        let point =
            other.object(c).filter(|o| matches!(o.kind, ObjectKind::Point | ObjectKind::Point3))?;
        let written = setika_expr::parse(&other.input).ok()?;
        let on_curve = match written.assigned_value().unwrap_or(&written) {
            Expr::Call { args, .. } => match args.first() {
                Some(Expr::Symbol(s)) => s == curve,
                Some(Expr::Call { name, .. }) => name == curve,
                _ => false,
            },
            _ => false,
        };
        on_curve.then(|| {
            let fix = format!("{name}({curve}, {})", point.name);
            // Hele raden med punktet i stedet for glideren, til knappen som skriver den om (E108).
            let call = Expr::call(
                name.clone(),
                vec![Expr::symbol(curve.as_str()), Expr::symbol(point.name.as_str())],
            );
            let rewrite = match expr {
                Expr::Assign { name: own, params: None, .. } => {
                    format!("{own} := {}", setika_expr::to_text(&call))
                }
                _ => setika_expr::to_text(&call),
            };
            msg!(
                "cas.sliderOfPoint",
                name = arg.clone(),
                point = point.name.clone(),
                row = i + 1,
                fix = fix
            )
            .with("rewrite", rewrite)
        })
    })
}

/// Det raden selv regnet ut, av objektene den eier (`owns`): ikke punktene den bygger på
/// (`A` og `B` i `Skjæring(Linje(A, B), y = 1)`), som har verdi uansett.
pub(super) fn results<'c>(c: &'c Construction, owns: &[u64]) -> Vec<&'c setika_geo::GeoObject> {
    let owned: Vec<_> = owns.iter().filter_map(|id| c.get(setika_geo::ObjectId(*id))).collect();
    let used = |id| owned.iter().any(|o| o.parents().contains(&id));
    owned.iter().filter(|o| !used(o.id)).copied().collect()
}

/// `Skjæring(c, l)` der ingen av objektene raden eier, har verdi: raden får en merknad, og
/// objektene står, så de får verdi når figuren dras. Møtes objektene ikke (sirkelen og linjen,
/// parallelle linjer, kula og planet), er merknaden «Objektene skjærer ikke hverandre» (E34 (4);
/// forslag fra sporet `cas`, 2026-12-16). Faller de sammen (like linjer, like plan, en linje i et
/// plan), har de felles punkter overalt, og merknaden sier det (E160).
///
/// Finnes punktene, men grafene faller også sammen på en strekning, sier raden det, også når motoren
/// svarte (`is_figure` er usann): punktene er da ikke alt grafene har felles.
pub(super) fn crossing_note(
    c: &Construction,
    full: &Expr,
    owns: &[u64],
    is_figure: bool,
) -> Option<Message> {
    let value = match full {
        Expr::Assign { params: None, .. } => full.assigned_value().unwrap_or(full),
        other => other,
    };
    let Expr::Call { name, args } = value else { return None };
    if !commands::named(name).any(|r| is_intersection(&r.op)) || owns.is_empty() {
        return None;
    }
    let objects = results(c, owns);
    let empty = objects.iter().all(|o| {
        matches!(
            o.kind,
            ObjectKind::Point | ObjectKind::Point3 | ObjectKind::Line3 | ObjectKind::Circle3
        ) && !o.value.is_defined()
    });
    // En kurve i rommet uten definisjonsmengde, der bare en del av den er undersøkt (#272). De andre
    // treffene står på egne rader med nummer, og merknaden står på den første.
    let searched = match objects.as_slice() {
        [first] if args.len() == 2 => c.curve_search(first.id),
        _ => None,
    };
    if !empty {
        if let Some((name, from, to)) = searched {
            return Some(msg!("row.curveSearched", name = name, from = from, to = to));
        }
        return objects.iter().any(|o| c.rests_on_overlapping(o.id)).then(|| msg!("row.overlap"));
    }
    if !is_figure {
        return None;
    }
    let coinciding = objects.iter().all(|o| c.rests_on_coinciding(o.id))
        || matches!(args.as_slice(), [a, b] if same_equation(a, b));
    // Et nummer i et intervall sier ikke om grafene møtes utenfor det.
    let in_range = args.len() > 2
        && commands::named(name)
            .any(|r| matches!(r.op, Op::Construction { tag: "GraphIntersection", .. }));
    if let Some((name, from, to)) = searched.filter(|_| !coinciding) {
        return Some(msg!("row.curveNotFound", name = name, from = from, to = to));
    }
    // `Skjæring(Tangent(Q, f), y = 0)` med to tangenter: ingen av dem er valgt, så raden vet ikke om
    // de møtes.
    if let Some(several) = super::figure_answer::ambiguous_argument(args, c) {
        return Some(several);
    }
    match coinciding {
        true => Some(msg!("row.coincide")),
        false if in_range => Some(msg!("row.noPoints", reason = msg!("geo.noPointsInSearch"))),
        false => Some(msg!("row.noCrossing")),
    }
}

/// Er `a` og `b` likninger skrevet i raden som beskriver samme punktmengde, fordi den ene er den
/// andre ganget med et tall (`y = x` og `2y = 2x`)? Objektene i figuren har da ingen foreldre å
/// sammenligne (E160).
fn same_equation(a: &Expr, b: &Expr) -> bool {
    let (Expr::Equation { lhs: l1, rhs: r1 }, Expr::Equation { lhs: l2, rhs: r2 }) = (a, b) else {
        return false;
    };
    let ratio = Expr::binary(
        BinaryOp::Div,
        Expr::binary(BinaryOp::Sub, (**l1).clone(), (**r1).clone()),
        Expr::binary(BinaryOp::Sub, (**l2).clone(), (**r2).clone()),
    );
    setika_cas::simplify(&ratio).is_ok_and(|r| {
        r.free_symbols().is_empty()
            && setika_expr::eval_f64(&r, &setika_expr::EmptyEnv)
                .is_ok_and(|v| v.is_finite() && v != 0.0)
    })
}

/// Raden med grafene i `Skjæring(f, x)`, `Skjæring(f, 4)` og `SkjæringYAkse(a)` skrevet som `y = …`,
/// slik figuren leser dem ([`setika_geo::written_graphs`]). `f'` som navn er grafen til `f'(x)`
/// også når den deriverte ikke er tegnet som et objekt.
pub(super) fn graphs_written(full: &Expr, c: &Construction, definitions: &Definitions) -> Expr {
    fn number(e: &Expr, c: &Construction, definitions: &Definitions, depth: u8) -> bool {
        let known = |n: &str| match definitions.get(n) {
            Some(d) => {
                depth > 0
                    && d.params.is_none()
                    && matches!(d.pieces.as_slice(), [p] if number(&p.value, c, definitions, depth - 1))
            }
            None => {
                c.find(n).and_then(|id| c.get(id)).is_some_and(|o| o.kind == ObjectKind::Number)
            }
        };
        match e {
            Expr::Number(_) | Expr::Constant(_) => true,
            Expr::Symbol(n) => known(n),
            Expr::Unary { .. } | Expr::Binary { .. } => {
                e.children().into_iter().all(|e| number(e, c, definitions, depth))
            }
            Expr::Call { name, args } => {
                (setika_expr::is_builtin_function(name)
                    || definitions.get(name).is_some_and(|d| d.params.is_some()))
                    && args.iter().all(|e| number(e, c, definitions, depth))
            }
            _ => false,
        }
    }
    // I rommet er `y = x` et plan, ikke en graf.
    if c.dimension() == Dimension::Space {
        return full.clone();
    }
    super::references::rewrite(full, &|e| match e {
        Expr::Call { name, args } if !definitions.contains_key(name.as_str()) => {
            let derivative = |f: &str| c.find(f).is_none() && is_derivative(f, c);
            setika_geo::written_graphs(name, args, |e| number(e, c, definitions, 8), derivative)
                .map(|args| Expr::call(name.clone(), args))
        }
        _ => None,
    })
}

/// Er `name` den deriverte `f'` (eller `f''`) av en funksjon i figuren (D335)?
pub(super) fn is_derivative(name: &str, c: &Construction) -> bool {
    let base = name.trim_end_matches('\'');
    base.len() < name.len()
        && c.find(base).and_then(|id| c.get(id)).is_some_and(|o| o.kind == ObjectKind::Function)
}

/// Navnet som mangler når motoren ga konstruksjonen tilbake uregnet (`Skjæring(f, g)` med
/// `g(x) = a*x` og ingen `a`). Vektoren `[1, a]` er svaret sitt, som punktet `(1, a)`.
pub(super) fn unknown_in_echo(
    full: &Expr,
    outcome: &super::run::Outcome,
    known: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let result = outcome.result.as_ref()?;
    let value = full.assigned_value().unwrap_or(full);
    let Expr::Call { name, .. } = value else { return None };
    let builds = value.vector_items().is_none()
        && commands::named(name).any(|r| matches!(r.op, Op::Construction { .. }));
    if outcome.error.is_some() || !builds || !left_as_written(Some(result), full) {
        return None;
    }
    let unknown = |n: &String| !UNKNOWNS.contains(&n.as_str()) && n != "t" && !known(n);
    result.free_symbols().into_iter().find(unknown)
}

/// Skrivemåten til et mål figuren ikke kan ta (`Avstand((0, 2), x)`): målet lager ikke noe objekt, så
/// uten svar sto raden tom. Likeså `Skjæring(x, y)` i rommet, der `x` alene ikke er en flate.
pub(super) fn measure_usage(full: &Expr, c: &Construction) -> Option<Message> {
    let Expr::Call { name, args } = full.assigned_value().unwrap_or(full) else { return None };
    let axis = |a: &Expr| matches!(a, Expr::Symbol(s) if ["x", "y", "z"].contains(&s.as_str()));
    let measure = commands::named(name).any(|r| r.owner() == commands::Owner::Measure);
    let bare =
        c.dimension() == Dimension::Space && intersection_call(full) && args.iter().any(axis);
    (measure || bare).then(|| commands::usage(name, args.len()))
}

/// Er raden et kall til `Skjæring` eller `GrafSkjæring`?
pub(super) fn intersection_call(full: &Expr) -> bool {
    let value = match full {
        Expr::Assign { params: None, .. } => full.assigned_value().unwrap_or(full),
        other => other,
    };
    matches!(value, Expr::Call { name, .. } if commands::named(name).any(|r| is_intersection(&r.op)))
}

fn is_intersection(op: &Op) -> bool {
    matches!(op, Op::Construction { tag: "Intersection" | "GraphIntersection", .. })
}

/// Gliderne raden bruker uten å eie dem: navn i raden som ikke er definert i en tidligere rad,
/// og som er en glider i figuren.
pub(super) fn used_sliders(
    saved: &Row,
    expr: &Expr,
    c: &Construction,
    locals: &Locals,
) -> Vec<u64> {
    let own = saved.graphics;
    let params: BTreeSet<&String> = match expr {
        Expr::Assign { params: Some(p), .. } => p.iter().collect(),
        _ => BTreeSet::new(),
    };
    expr.free_symbols()
        .iter()
        // Gliderne står i rader over (H1), så også navn definert over gjelder, men ikke en glider
        // raden selv eller en rad under eier.
        .filter(|n| !params.contains(n) && !locals.is_below(n.as_str()))
        .filter_map(|n| c.find(n))
        .filter(|id| Some(*id) != own)
        .filter(|id| c.get(*id).is_some_and(|o| o.slider.is_some()))
        .map(|id| id.0)
        .collect()
}

/// «Fra figuren: a = 1, f(x) = x²»: tall med verdi, funksjoner med definisjon og andre objekter
/// med navn. `None` når raden ikke bruker noe fra figuren.
pub(super) fn figure_message(
    c: &Construction,
    cas: &SymbolicCas,
    names: &BTreeSet<String>,
) -> Option<ErrorDto> {
    let entries: Vec<Message> = names
        .iter()
        .filter_map(|name| {
            let object = c.get(c.find(name)?)?;
            let dto = crate::object::dto(c, object, cas);
            let (text, latex) = match object.kind {
                // Et tall skrevet rett ut («a = 1») har definisjonen som verdi.
                ObjectKind::Number | ObjectKind::Angle => {
                    match dto.decimal_value.or(dto.exact_value) {
                        Some(value) => (
                            format!("{name} = {}", value.text),
                            format!("{name} = {}", value.latex),
                        ),
                        None => (dto.text, dto.latex),
                    }
                }
                ObjectKind::Function => (dto.text, dto.latex),
                _ => (name.clone(), name.clone()),
            };
            Some(msg!("math.value", text = text).with("latex", latex))
        })
        .collect();
    (!entries.is_empty()).then(|| msg!("cas.fromFigure", names = entries).into())
}
