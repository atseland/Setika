//! Delt forskrift i kommandoene (docs/inntasting.md, «Kommandoene deler opp per bit»).
//!
//! Et uttrykk der en delt funksjon kalles med en ukjent (`f(x) + 1`, `Grense(f(x); x, 2, -)`)
//! løftes til biter: hver bit har en verdi og en betingelse (ulikheter om variabelen). Kommandoen
//! kjøres så per bit med bitens betingelse, på samme vei som en funksjon med definisjonsmengde
//! (P1), og svarene slås sammen. Det som ikke kan deles slik, gir `fn.piecewiseUnsupported`.

use super::*;
use setika_expr::domain::{self, Bound, Bounds, Whole};
use setika_expr::polynomial::Expansion;
use setika_expr::{BindVar, EmptyEnv, RelOp};

/// Navnet på stedfortrederne som står der en delt funksjon kalles, mens uttrykket regnes ut.
const PLACEHOLDER: &str = "§";

/// Et uttrykk delt i biter.
pub(super) struct Lifted {
    pub(super) var: String,
    pub(super) pieces: Vec<Piece>,
}

/// Et kall av en delt funksjon: bitene skrevet om variabelen i kallet.
struct Site {
    name: String,
    var: String,
    pieces: Vec<Piece>,
}

fn unsupported(name: &str) -> Message {
    msg!("fn.piecewiseUnsupported", name = name)
}

fn number(e: &Expr) -> Option<f64> {
    eval_f64(e, &EmptyEnv).ok().filter(|v| !v.is_nan())
}

/// Er de to grensene samme tall?
fn same(a: &Expr, b: &Expr) -> bool {
    a == b || exact_order(a, b) == Some(std::cmp::Ordering::Equal)
}

fn read(piece: &Piece, var: &str, name: &str) -> Result<Bounds, Message> {
    let Some(condition) = &piece.condition else { return Err(unsupported(name)) };
    domain::bounds(condition, var).map_err(|_| unsupported(name))
}

/// Største eller minste verdi (`Maks(f)`, `Min(f)`) av en funksjon med biter. En bit uten
/// betingelse gjelder hele tallinja, og en ende som mangler (`x >= 0`), er uendelig (E107).
/// Oppnådde verdier (lukkede ender, endepunkter og punkter i definisjonsmengden, topp- og
/// bunnpunkter, et punkt inni) sammenlignes med grenseverdier mot åpne ender, mot uendelig, mot
/// poler og mot hull, som bare nærmes. Vinner en grense, finnes ikke verdien: `fn.notAttained`,
/// eller `fn.maxUnbounded`/`fn.minUnbounded` når den er uendelig. Svaret er eksakt, og to
/// kandidater f64 ikke skiller, sammenlignes eksakt; går ikke det, `fn.extremeUnknown`.
pub(super) fn global_value(
    parts: &[Piece],
    var: &str,
    maximum: bool,
    name: &str,
) -> Result<Expr, Message> {
    let unknown = || msg!("fn.extremeUnknown", name = name);
    // Største ledd i en følge er ikke største verdi av formelen, som kan ligge mellom to ledd.
    if whole::indexed(parts.iter().filter_map(|p| p.condition.as_ref()), Some(var)) {
        return Err(whole::needs_function(name));
    }
    let mut found = Vec::new();
    for p in parts {
        let bounds = match &p.condition {
            Some(_) => read(p, var, name)?,
            None => Bounds::default(),
        };
        candidates(p, var, name, &bounds, &mut found)?;
    }
    let mut best: Option<(Expr, bool)> = None;
    for (value, attained) in found {
        number(&value).ok_or_else(unknown)?;
        let better = match &best {
            None => true,
            Some((b, b_attained)) => {
                let order = exact_order(&value, b).ok_or_else(unknown)?;
                let order = if maximum { order } else { order.reverse() };
                order.is_gt() || (order.is_eq() && attained && !b_attained)
            }
        };
        if better {
            best = Some((value, attained));
        }
    }
    match best {
        Some((value, true)) => Ok(value),
        Some((value, false)) if number(&value).is_some_and(f64::is_infinite) => {
            Err(match maximum {
                true => msg!("fn.maxUnbounded", name = name),
                false => msg!("fn.minUnbounded", name = name),
            })
        }
        Some(_) => Err(msg!("fn.notAttained", name = name)),
        None => Err(unknown()),
    }
}

/// Rekkefølgen på to tall. Ligger de nærmere enn f64 kan skille (`10^16 + 1` og `10^16`),
/// avgjør motoren den eksakt.
pub(super) fn exact_order(a: &Expr, b: &Expr) -> Option<std::cmp::Ordering> {
    let (x, y) = (number(a)?, number(b)?);
    if x.is_infinite() || y.is_infinite() || (x - y).abs() > 1e-9 * (1.0 + x.abs().max(y.abs())) {
        return x.partial_cmp(&y);
    }
    if a == b {
        return Some(std::cmp::Ordering::Equal);
    }
    cas::exact_order(a, b)
}

/// Fortegnet til et tall som ikke er skrevet som 0. `None` når det ikke kan avgjøres.
fn nonzero_sign(e: &Expr) -> Option<i8> {
    match exact_order(e, &Expr::int(0))? {
        std::cmp::Ordering::Less => Some(-1),
        std::cmp::Ordering::Greater => Some(1),
        std::cmp::Ordering::Equal => None,
    }
}

/// En ende av definisjonsmengden som tall, sammen med enden.
fn end<'a>(b: Option<&'a Bound>, name: &str) -> Result<Option<(f64, &'a Bound)>, Message> {
    match b {
        Some(b) => Ok(Some((number(&b.value).ok_or_else(|| unsupported(name))?, b))),
        None => Ok(None),
    }
}

fn value_at(f: &Expr, var: &str, at: &Expr) -> Result<Expr, Message> {
    cas::simplify(&substitute(f, &[(var.to_owned(), at.clone())])).map_err(|e| e.message())
}

/// Kandidatene for én bit. Endene av biten og punktene der funksjonen får eller mister definisjon
/// ([`cas::domain_breaks`]: hull, poler, endepunkter som `x = ±1` i `sqrt(x^2 - 1)`) deler biten i
/// intervaller der funksjonen er definert overalt eller ingen steder. For hvert intervall der den
/// er definert: verdien i et punkt inni og grensene mot begge ender. For hvert punkt der den er
/// definert: verdien der. Til slutt topp- og bunnpunktene. Det motoren ikke kan avgjøre, gir
/// `fn.extremeUnknown`, som ber eleven avgrense definisjonsmengden.
fn candidates(
    p: &Piece,
    var: &str,
    name: &str,
    bounds: &Bounds,
    out: &mut Vec<(Expr, bool)>,
) -> Result<(), Message> {
    let unknown = || msg!("fn.extremeUnknown", name = name);
    let f = &p.value;
    let (lower, upper) = (end(bounds.lower.as_ref(), name)?, end(bounds.upper.as_ref(), name)?);
    let strictly_inside =
        |x: f64| lower.is_none_or(|(a, _)| x > a) && upper.is_none_or(|(c, _)| x < c);
    let defined = |at: &Expr| cas::in_domain(f, var, at).map_err(|_| unknown());
    let range = lower.zip(upper).map(|((a, _), (c, _))| (a, c));
    let mut breaks = Vec::new();
    for b in cas::domain_breaks(f, var, range).map_err(|_| unknown())? {
        if strictly_inside(number(&b).ok_or_else(unknown)?) {
            breaks.push(b);
        }
    }
    // Endene: verdien i en lukket ende.
    for (_, b) in lower.iter().chain(&upper) {
        if b.closed && defined(&b.value)? {
            out.push((value_at(f, var, &b.value)?, true));
        }
    }
    // Punktene inni der funksjonen er definert.
    for b in &breaks {
        if defined(b)? {
            out.push((value_at(f, var, b)?, true));
        }
    }
    // Intervallene mellom: et punkt inni og grensene mot endene. `None` er uendelig.
    let stops: Vec<Option<Expr>> = std::iter::once(lower.map(|(_, b)| b.value.clone()))
        .chain(breaks.into_iter().map(Some))
        .chain(std::iter::once(upper.map(|(_, b)| b.value.clone())))
        .collect();
    let mut oscillates = false;
    for pair in stops.windows(2) {
        let [from, to] = pair else { continue };
        let sample = match (from, to) {
            (Some(a), Some(b)) => Expr::binary(
                BinaryOp::Div,
                Expr::binary(BinaryOp::Add, a.clone(), b.clone()),
                Expr::int(2),
            ),
            (Some(a), None) => Expr::binary(BinaryOp::Add, a.clone(), Expr::int(1)),
            (None, Some(b)) => Expr::binary(BinaryOp::Sub, b.clone(), Expr::int(1)),
            (None, None) => Expr::int(0),
        };
        if !defined(&sample)? {
            continue;
        }
        out.push((value_at(f, var, &sample)?, true));
        for (stop, above, infinity) in [(from, true, "-∞"), (to, false, "∞")] {
            let limit = match stop {
                Some(at) => cas::limit_side(f, var, at, Some(above)),
                None => {
                    let point = setika_expr::parse(infinity).map_err(|_| unknown())?;
                    cas::limit_side(f, var, &point, None)
                }
            };
            match limit {
                Ok(value) => out.push((value, false)),
                // Svinger uten grense (`sin(x)`): da må topp- og bunnpunktene gi svaret.
                Err(cas::CasError::NoLimit) if stop.is_none() => oscillates = true,
                Err(_) => return Err(unknown()),
            }
        }
    }
    // Topp- og bunnpunktene inni.
    let range = lower.zip(upper).map(|((a, _), (b, _))| (a, b));
    match cas::extrema(f, var, range) {
        Ok(points) if !oscillates || range.is_some() => {
            for point in points {
                let Expr::Tuple(mut coords) = point else { return Err(unknown()) };
                let (Some(y), Some(x)) = (coords.pop(), coords.pop()) else {
                    return Err(unknown());
                };
                if strictly_inside(number(&x).ok_or_else(unknown)?) && defined(&x)? {
                    out.push((y, true));
                }
            }
        }
        // Uendelig mange topp- og bunnpunkter (`sin(x)`): familiene, der høyden ikke avhenger av
        // heltallet. En halvlinje eller tallinja inneholder punkter fra hver familie.
        Err(cas::CasError::Unsupported(m))
            if m.is("cas.infinitelyManyPoints") && range.is_none() =>
        {
            for kind in [CasOp::LocalMaximum, CasOp::LocalMinimum] {
                let command = commands::norwegian(Op::Cas(kind));
                let Ok(Expr::List(items)) =
                    cas::eval_command(command, std::slice::from_ref(f), cas::Mode::Exact)
                else {
                    return Err(unknown());
                };
                for item in items {
                    let point = match item {
                        Expr::Call { name: when, args } if when == cas::WHEN => {
                            args.into_iter().next()
                        }
                        other => Some(other),
                    };
                    let Some(Expr::Tuple(mut coords)) = point else { return Err(unknown()) };
                    match coords.pop() {
                        Some(y) if y.free_symbols().is_empty() => out.push((y, true)),
                        _ => return Err(unknown()),
                    }
                }
            }
        }
        _ => return Err(unknown()),
    }
    Ok(())
}

/// En oppsummering av ett uttrykk med en ukjent (`Maks(x^2)`, `Snitt(x^2)`) eller av et uttrykk
/// med et intervall (`Maks(x^2, -1, 3)`), etter at navnene er satt inn: `Maks` og `Min` gir
/// største og minste verdi, de andre en feil. `domain` er definisjonsmengdene til funksjonene som
/// er kalt med variabelen (`h(x)` med `h` på et intervall), og svaret gjelder snittet av dem. Kan
/// en av dem ikke leses som et intervall i variabelen, eller er snittet tomt, er svaret
/// `fn.extremeUnknown`, aldri verdien på hele tallinja. `None` når kallet er en vanlig liste
/// (E107, #69).
pub(super) fn summary_of_expression(
    op: lists::Op,
    name: &str,
    walked: &[Expr],
    domain: &[Expr],
) -> Option<Result<Expr, Message>> {
    let extreme = matches!(op, lists::Op::Max | lists::Op::Min);
    // En konstant funksjon (`h(x) := 5, 0 <= x <= 1`) har ingen frie symboler etter innsettingen,
    // men mengdene må fortsatt ha et felles punkt (#69).
    let constant = extreme
        && !domain.is_empty()
        && matches!(walked, [e] if e.free_symbols().is_empty() && number(e).is_some());
    match walked {
        [e] if function_like(e) || constant => Some(match extreme {
            true => {
                let unknown = || msg!("fn.extremeUnknown", name = name);
                let mut symbols = e.free_symbols();
                if constant {
                    symbols = domain.iter().flat_map(Expr::free_symbols).collect();
                }
                let var = match symbols.len() {
                    1 => symbols.into_iter().next().unwrap_or_default(),
                    _ if symbols.contains("x") => "x".to_owned(),
                    _ => return Some(Err(unknown())),
                };
                let mut within = Bounds::default();
                for d in domain {
                    let Ok(b) = domain::bounds(d, &var) else { return Some(Err(unknown())) };
                    if uncertain(&within, &b) {
                        return Some(Err(unknown()));
                    }
                    match intersect(&within, &b) {
                        Some(Some(both)) => within = both,
                        _ => return Some(Err(unknown())),
                    }
                }
                if constant {
                    return Some(Ok(e.clone()));
                }
                let piece = Piece::new(e.clone(), within.to_expr(&var));
                global_value(&[piece], &var, op == lists::Op::Max, name)
            }
            false => Err(msg!("list.summaryFunction", name = name)),
        }),
        [e, a, b]
            if extreme
                && !matches!(e, Expr::Symbol(_))
                && function_like(e)
                && number(a).is_some()
                && number(b).is_some() =>
        {
            Some(Err(msg!("list.summaryInterval", name = name)))
        }
        // Med flere ledd sammenlignes leddene, og mengden til funksjonen i et ledd ville falle
        // bort (`Maks(f(x), x)` med `f` på et intervall): heller en feil enn et svar utenfor
        // mengden (review F1).
        [_, _, ..] if extreme && !domain.is_empty() => {
            Some(Err(msg!("list.extremeDomain", name = name)))
        }
        [Expr::List(items)] if extreme && items.len() > 1 && !domain.is_empty() => {
            Some(Err(msg!("list.extremeDomain", name = name)))
        }
        _ => None,
    }
}

/// Et bestemt integral (`ready` er argumentene til `Integral`) over et intervall som ikke ligger
/// i definisjonsmengden til funksjonen, er `cas.integralOutsideDomain`, ikke integralet av
/// forskriften utenfor mengden (review F2). `found` er mengdene til funksjonene som er kalt med
/// variabelen (`f(x) + 1`, `f(2x)`); en funksjon gitt ved navn har mengden i forskriften. En delt
/// forskrift sjekkes bit for bit i [`Piecewise::integral`].
///
/// En ulikhet som er lineær i variabelen (`0 <= 2x`), er en halvlinje, og da ligger intervallet i
/// den når begge endene gjør det (åpne ender regnes med, de endrer ikke integralet). For en annen
/// ulikhet (`x^2 <= 1` fra `f(x^2)`) avgjør største eller minste verdi av uttrykket på intervallet
/// det. Feilen «utenfor» kommer bare når et punkt utenfor mengden er funnet; kan det ikke avgjøres,
/// er svaret `cas.integralDomainUnknown` (kontroll S17 F3).
///
/// En grense som ikke er et tall (`A(t) := Integral(f; 0, t)`), arver mengden: svaret er ulikhetene
/// med grensen satt inn (`0 <= t`, `t <= 1`), som kommandoen gir videre til definisjonen rundt
/// (eierens valg 2026-12-24, #152). En ulikhet som ikke er lineær, gir da `cas.integralDomainBounds`.
/// `None` når integralet ikke er bestemt (ingen grenser), og mengden følger svaret som den er.
pub(super) fn integral_within(
    ready: &[Expr],
    found: &[Expr],
) -> Result<Option<Vec<Expr>>, Message> {
    let Some((item, rest)) = ready.split_first() else { return Ok(None) };
    let (named, a, b) = match rest {
        [a, b] => (None, a, b),
        [Expr::Symbol(v), a, b] => (Some(v.clone()), a, b),
        _ => return Ok(None),
    };
    let mut conditions = found.to_vec();
    let mut var = named;
    if let Expr::Assign { params: Some(params), pieces, .. } = item {
        if pieces.len() > 1 {
            return Ok(Some(Vec::new()));
        }
        if let [param] = params.as_slice() {
            var.get_or_insert_with(|| param.clone());
        }
        conditions.extend(pieces.iter().filter_map(|p| p.condition.clone()));
    }
    if conditions.is_empty() {
        return Ok(Some(Vec::new()));
    }
    let var = var.unwrap_or_else(|| {
        let free = item.free_symbols();
        match free.len() {
            1 => free.into_iter().next().unwrap_or_default(),
            _ => "x".to_owned(),
        }
    });
    let outside = || msg!("cas.integralOutsideDomain");
    let unknown = || msg!("cas.integralDomainUnknown");
    // En ende er et tall, eller `inf`/`-inf` (`Some(true)`/`Some(false)`).
    let end = |e: &Expr| match infinite(e) {
        Some(up) => Some((None, up)),
        None => number(e).filter(|v| v.is_finite()).map(|v| (Some(v), false)),
    };
    let (Some(from), Some(to)) = (end(a), end(b)) else {
        return inherited(&conditions, &var, [a, b]).map(Some);
    };
    let ends = [(a, from), (b, to)];
    let mut leaves = Vec::new();
    for c in &conditions {
        split_and(c, &mut leaves);
    }
    for leaf in leaves {
        let Expr::Relation { op, lhs, rhs } = leaf else { return Err(unknown()) };
        if *op == RelOp::Ne {
            return Err(unknown());
        }
        // `x < inf` sier ingenting.
        if infinite(lhs).is_some() || infinite(rhs).is_some() {
            continue;
        }
        let difference = Expr::binary(BinaryOp::Sub, (**lhs).clone(), (**rhs).clone());
        let in_x = substitute(&difference, &[(var.clone(), Expr::symbol("x"))]);
        if in_x.free_symbols().iter().any(|s| s != "x") {
            return Err(unknown());
        }
        let Some([slope, 0.0, _]) = crate::polynomial::linear(&in_x, &EmptyEnv) else {
            within_by_extreme(&difference, *op, &var, &ends)?;
            continue;
        };
        let upward = matches!(op, RelOp::Gt | RelOp::Ge);
        let closed = match op {
            RelOp::Lt => RelOp::Le,
            RelOp::Gt => RelOp::Ge,
            other => *other,
        };
        for (value, (finite, up)) in &ends {
            let holds = match finite {
                Some(_) => {
                    let at = [(var.clone(), (*value).clone())];
                    let relation =
                        Expr::relation(closed, substitute(lhs, &at), substitute(rhs, &at));
                    cas::decide(&relation) == Some(true)
                }
                // Mot uendelig holder ulikheten når den peker samme vei som stigningen.
                None => slope != 0.0 && (upward == (slope > 0.0)) == *up,
            };
            if !holds {
                return Err(outside());
            }
        }
    }
    Ok(Some(Vec::new()))
}

/// Mengden til et integral med en grense som ikke er et tall: hver ulikhet i `conditions` (om
/// `var`) med hver av endene satt inn. En ende som er et tall, sjekkes som før; usann gir
/// `cas.integralOutsideDomain`. Er en ulikhet ikke lineær i `var`, ligger ikke intervallet i den
/// bare fordi endene gjør det: `cas.integralDomainBounds`.
fn inherited(conditions: &[Expr], var: &str, ends: [&Expr; 2]) -> Result<Vec<Expr>, Message> {
    let mut leaves = Vec::new();
    for c in conditions {
        split_and(c, &mut leaves);
    }
    let mut out = Vec::new();
    for leaf in leaves {
        let Expr::Relation { op, lhs, rhs } = leaf else {
            return Err(msg!("cas.integralDomainBounds"));
        };
        if infinite(lhs).is_some() || infinite(rhs).is_some() {
            continue;
        }
        let difference = Expr::binary(BinaryOp::Sub, (**lhs).clone(), (**rhs).clone());
        if *op == RelOp::Ne || slope(&difference, var).is_none() {
            return Err(msg!("cas.integralDomainBounds"));
        }
        let closed = match op {
            RelOp::Lt => RelOp::Le,
            RelOp::Gt => RelOp::Ge,
            other => *other,
        };
        for end in ends {
            if infinite(end).is_some() {
                return Err(msg!("cas.integralDomainBounds"));
            }
            let at = [(var.to_owned(), end.clone())];
            let relation = Expr::relation(closed, substitute(lhs, &at), substitute(rhs, &at));
            match cas::decide(&relation) {
                Some(true) => {}
                Some(false) => return Err(msg!("cas.integralOutsideDomain")),
                None => out.push(relation),
            }
        }
    }
    Ok(out)
}

/// Om `condition` (definisjonsmengden til en funksjon i `var`) holder i `point`. `strict` krever et
/// indre punkt, som `Taylor` trenger: de deriverte må finnes rundt punktet. `None` når det ikke kan
/// avgjøres.
pub(super) fn holds_at(condition: &Expr, var: &str, point: &Expr, strict: bool) -> Option<bool> {
    let mut leaves = Vec::new();
    split_and(condition, &mut leaves);
    let at = [(var.to_owned(), point.clone())];
    let mut all = Some(true);
    for leaf in leaves {
        let leaf = match leaf {
            Expr::Relation { op, lhs, rhs } if strict => {
                let op = match op {
                    RelOp::Le => RelOp::Lt,
                    RelOp::Ge => RelOp::Gt,
                    other => *other,
                };
                Expr::relation(op, (**lhs).clone(), (**rhs).clone())
            }
            other => other.clone(),
        };
        match cas::decide(&substitute(&leaf, &at)) {
            Some(true) => {}
            Some(false) => return Some(false),
            None => all = None,
        }
    }
    all
}

/// Hvordan `Grense` kan nærme seg et punkt i definisjonsmengden.
#[derive(Debug, PartialEq)]
pub(super) enum Approach {
    /// Punktet ligger i mengden eller i et endepunkt, og siden (om den er valgt) går innenfra.
    Inside,
    /// Punktet ligger utenfor mengden og endene.
    Outside,
    /// Punktet er et endepunkt, og den valgte siden ligger utenfor mengden.
    WrongSide,
}

/// Om `Grense` kan nærme seg `point` i mengden `condition` fra siden `above` (`None`: tosidig).
/// Et endepunkt, åpent eller lukket, er med når siden går innenfra; tosidig regnes den som før,
/// fra innsiden. `None` når det ikke kan avgjøres.
pub(super) fn approachable(
    condition: &Expr,
    var: &str,
    point: &Expr,
    above: Option<bool>,
) -> Option<Approach> {
    let mut leaves = Vec::new();
    split_and(condition, &mut leaves);
    let at = [(var.to_owned(), point.clone())];
    let mut result = Approach::Inside;
    for leaf in leaves {
        let Expr::Relation { op, lhs, rhs } = leaf else { return None };
        // Et hull (`x != 0`) hindrer ikke grensen.
        if *op == RelOp::Ne {
            continue;
        }
        let (closed, strict) = match op {
            RelOp::Lt | RelOp::Le => (RelOp::Le, RelOp::Lt),
            RelOp::Gt | RelOp::Ge => (RelOp::Ge, RelOp::Gt),
            other => (*other, *other),
        };
        let relation = |op| Expr::relation(op, substitute(lhs, &at), substitute(rhs, &at));
        match cas::decide(&relation(closed))? {
            false => return Some(Approach::Outside),
            true if cas::decide(&relation(strict))? => continue,
            true => {}
        }
        // Et endepunkt: siden avgjør, gitt ved fortegnet til stigningen.
        let Some(above) = above else { continue };
        let difference = Expr::binary(BinaryOp::Sub, (**lhs).clone(), (**rhs).clone());
        let k = number(&slope(&difference, var)?)?;
        let step = if above { k } else { -k };
        let inside = match closed {
            RelOp::Le => step < 0.0,
            RelOp::Ge => step > 0.0,
            _ => false,
        };
        if !inside {
            result = Approach::WrongSide;
        }
    }
    Some(result)
}

/// Stigningen til `difference` i `var` når den er lineær (stigningen er et tall som ikke er 0).
fn slope(difference: &Expr, var: &str) -> Option<Expr> {
    let slope = cas::simplify(&cas::derivative(difference, var, 1).ok()?).ok()?;
    let nonzero = cas::decide(&Expr::relation(RelOp::Ne, slope.clone(), Expr::int(0)));
    (slope.free_symbols().is_empty() && nonzero == Some(true)).then_some(slope)
}

/// Ulikhetene `conditions` fra funksjoner kalt med et uttrykk i `var` (`0 <= x - 1` fra `f(x - 1)`)
/// løst for `var` og slått sammen til ett intervall i lagret form, `1 <= x <= 2`, så de kan stå som
/// definisjonsmengde (#150). En ulikhet som ikke er lineær i `var`, eller som har en annen bokstav,
/// kan ikke føres videre som et intervall: `fn.domainNotCarried`, aldri et svar uten mengden. Det
/// samme gjelder et tomt snitt. `None` når ulikhetene ikke sier noe (`x < inf`).
pub(super) fn carried_domain(conditions: &[Expr], var: &str) -> Result<Option<Expr>, Message> {
    let lost = || msg!("fn.domainNotCarried");
    let mut leaves = Vec::new();
    for c in conditions {
        split_and(c, &mut leaves);
    }
    let mut bounds = Bounds::default();
    let mut whole = Vec::new();
    for leaf in leaves {
        if let Some(value) = domain::as_whole(leaf) {
            if value.free_symbols().iter().any(|s| s != var) {
                return Err(lost());
            }
            let value = whole::requirement(value);
            whole.extend(domain::as_whole(&value).cloned());
            continue;
        }
        let Expr::Relation { op, lhs, rhs } = leaf else { return Err(lost()) };
        if infinite(lhs).is_some() || infinite(rhs).is_some() {
            continue;
        }
        let difference = Expr::binary(BinaryOp::Sub, (**lhs).clone(), (**rhs).clone());
        if *op == RelOp::Ne || difference.free_symbols().iter().any(|s| s != var) {
            return Err(lost());
        }
        let Some(slope) = slope(&difference, var) else { return Err(lost()) };
        let falling = cas::decide(&Expr::relation(RelOp::Lt, slope.clone(), Expr::int(0)))
            .ok_or_else(lost)?;
        // `slope·x + c op 0` er `x op -c/slope`, med ulikheten snudd når stigningen er negativ.
        let at_zero = substitute(&difference, &[(var.to_owned(), Expr::int(0))]);
        let value =
            cas::simplify(&Expr::binary(BinaryOp::Div, Expr::unary(UnaryOp::Neg, at_zero), slope))
                .map_err(|_| lost())?;
        let lower = matches!(op, RelOp::Gt | RelOp::Ge) != falling;
        let new = Bound { value, closed: matches!(op, RelOp::Ge | RelOp::Le) };
        let slot = if lower { &mut bounds.lower } else { &mut bounds.upper };
        *slot = Some(match slot.take() {
            None => new,
            Some(old) => tighter(old, new, lower).ok_or_else(lost)?,
        });
    }
    if let (Some(l), Some(u)) = (&bounds.lower, &bounds.upper) {
        let op = if l.closed && u.closed { RelOp::Le } else { RelOp::Lt };
        if cas::decide(&Expr::relation(op, l.value.clone(), u.value.clone())) != Some(true) {
            return Err(lost());
        }
    }
    bounds.whole = needed(whole, var);
    Ok(bounds.to_expr(var))
}

/// Kravene om hele tall uten dubletter, og uten dem som følger av at `var` selv er helt (`2n`).
fn needed(values: Vec<Expr>, var: &str) -> Vec<Whole> {
    let own = values.iter().any(|v| matches!(v, Expr::Symbol(s) if s == var));
    let mut out: Vec<Whole> = Vec::new();
    for value in values {
        let implied = own && !matches!(value, Expr::Symbol(_)) && whole::follows(&value, var);
        let new = Whole { param: var.to_owned(), value };
        if !implied && !out.contains(&new) {
            out.push(new);
        }
    }
    out
}

/// Vilkåret `found` om løpevariabelen `var` i en rekke, som vilkår om grensene `from` og `to`.
/// Et vilkår som ikke er lineært i `var`, sier ikke noe om grensene alene: `fn.domainNotCarried`.
pub(super) fn each_term(
    found: &Expr,
    var: &str,
    from: &Expr,
    to: &Expr,
) -> Result<Vec<Expr>, Message> {
    let mut leaves = Vec::new();
    split_and(found, &mut leaves);
    let mut out = Vec::new();
    for leaf in leaves {
        let at = |end: &Expr| substitute(leaf, &[(var.to_owned(), end.clone())]);
        if let Some(value) = domain::as_whole(leaf) {
            // Løpevariabelen er hel, så leddnummeret er det når formen sier det.
            if whole::follows(value, var) {
                continue;
            }
            return Err(match cas::decide(&at(from)) {
                Some(false) => undefined_at(var, from),
                _ => msg!("fn.domainNotCarried"),
            });
        }
        let Expr::Relation { op, lhs, rhs } = leaf else {
            return Err(msg!("fn.domainNotCarried"));
        };
        if infinite(lhs).is_some() || infinite(rhs).is_some() {
            continue;
        }
        let difference = Expr::binary(BinaryOp::Sub, (**lhs).clone(), (**rhs).clone());
        let rising = slope(&difference, var)
            .and_then(|k| number(&k))
            .map(|k| (k > 0.0) == matches!(op, RelOp::Gt | RelOp::Ge));
        let end = match (rising, op) {
            (_, RelOp::Ne) | (None, _) => return Err(msg!("fn.domainNotCarried")),
            (Some(true), _) => from,
            (Some(false), _) => to,
        };
        let condition = at(end);
        match cas::decide(&condition) {
            Some(true) => {}
            Some(false) => return Err(undefined_at(var, end)),
            None => out.push(condition),
        }
    }
    Ok(out)
}

/// Der alle vilkårene `conditions` gjelder, som intervaller i `var`. Lineære vilkår løses direkte
/// ([`carried_domain`]); andre (`1 <= x^2 <= 4`, `1/x < 1`) gir ett intervall per stykke i
/// løsningen, og ingen når ingen verdi oppfyller dem. `None` når løsningen ikke er eksakt.
pub(super) fn where_holds(conditions: &[Expr], var: &str) -> Option<Vec<Option<Expr>>> {
    if let Ok(domain) = carried_domain(conditions, var) {
        return Some(vec![domain]);
    }
    let all = conditions.iter().cloned().reduce(|a, b| Expr::binary(BinaryOp::And, a, b))?;
    if all.free_symbols().iter().any(|s| s != var) {
        return None;
    }
    // Kravene om hele tall er ingen ulikheter å løse; de følger med til hvert sted.
    let (range, indices) = domain::split_whole(&all);
    let whole = needed(
        indices.iter().filter_map(|v| domain::as_whole(&whole::requirement(v)).cloned()).collect(),
        var,
    );
    let places = match range {
        Some(range) => cas::solution_intervals(&range, var)?
            .iter()
            .map(as_bounds)
            .collect::<Option<Vec<_>>>()?,
        None => vec![Bounds::default()],
    };
    Some(
        places
            .into_iter()
            .map(|place| Bounds { whole: whole.clone(), ..place }.to_expr(var))
            .collect(),
    )
}

/// Biten der også kravene `own` holder: ett stykke for hvert intervall, og ingen når de aldri gjør
/// det.
fn narrowed(piece: Piece, own: Vec<Expr>, var: &str) -> Result<Vec<Piece>, Message> {
    if own.is_empty() {
        return Ok(vec![piece]);
    }
    let conditions: Vec<Expr> = piece.condition.into_iter().chain(own).collect();
    let places = where_holds(&conditions, var).ok_or_else(|| msg!("fn.domainNotCarried"))?;
    Ok(places.into_iter().map(|place| Piece::new(piece.value.clone(), place)).collect())
}

/// Den nedre enden av `domain` som tall, til å ordne biter etter. `None` når den ikke er et tall.
fn lower_end(domain: Option<&Expr>, var: &str) -> Option<f64> {
    match domain.and_then(|d| domain::bounds(d, var).ok()).and_then(|b| b.lower) {
        Some(l) => number(&l.value),
        None => Some(f64::NEG_INFINITY),
    }
}

/// Den strengeste av to nedre (`lower`) eller øvre grenser. `None` når rekkefølgen ikke kan
/// avgjøres.
fn tighter(old: Bound, new: Bound, lower: bool) -> Option<Bound> {
    let holds =
        |op| cas::decide(&Expr::relation(op, new.value.clone(), old.value.clone())) == Some(true);
    let (inside, outside) = if lower { (RelOp::Gt, RelOp::Lt) } else { (RelOp::Lt, RelOp::Gt) };
    if holds(inside) {
        Some(new)
    } else if holds(outside) {
        Some(old)
    } else if cas::decide(&Expr::relation(RelOp::Ne, new.value.clone(), old.value.clone()))
        == Some(false)
    {
        Some(Bound { value: old.value, closed: old.closed && new.closed })
    } else {
        None
    }
}

/// Holder `difference op 0` på hele intervallet mellom endene? Avgjøres med minste verdi av
/// `difference` (for `>` og `>=`) eller største (for `<` og `<=`) på det lukkede intervallet. En
/// verdi på feil side, eller en som er ubegrenset den veien, viser et punkt utenfor mengden.
/// Verdien 0 med streng ulikhet, eller en verdi som ikke kan finnes, avgjør ikke.
fn within_by_extreme(
    difference: &Expr,
    op: RelOp,
    var: &str,
    ends: &[(&Expr, (Option<f64>, bool)); 2],
) -> Result<(), Message> {
    let outside = || msg!("cas.integralOutsideDomain");
    let unknown = || msg!("cas.integralDomainUnknown");
    // Endene i stigende rekkefølge; en uendelig ende har ingen grense.
    let key = |(finite, up): (Option<f64>, bool)| match finite {
        Some(v) => v,
        None if up => f64::INFINITY,
        None => f64::NEG_INFINITY,
    };
    let [first, second] = ends;
    let (low, high) = if key(first.1) <= key(second.1) { (first, second) } else { (second, first) };
    let end = |(value, (finite, _)): &(&Expr, (Option<f64>, bool))| {
        finite.map(|_| Bound { value: (*value).clone(), closed: true })
    };
    let interval = Bounds { lower: end(low), upper: end(high), ..Bounds::default() };
    let upward = matches!(op, RelOp::Gt | RelOp::Ge);
    let piece = Piece::new(difference.clone(), interval.to_expr(var));
    let value =
        match global_value(&[piece], var, !upward, commands::norwegian(Op::Cas(CasOp::Integral))) {
            Ok(value) => value,
            Err(e) if e.code == if upward { "fn.minUnbounded" } else { "fn.maxUnbounded" } => {
                return Err(outside());
            }
            Err(_) => return Err(unknown()),
        };
    let zero = Expr::int(0);
    let strict = matches!(op, RelOp::Gt | RelOp::Lt);
    let relation = |op| Expr::relation(op, value.clone(), zero.clone());
    let (holds, wrong_side) = if upward {
        (relation(if strict { RelOp::Gt } else { RelOp::Ge }), relation(RelOp::Lt))
    } else {
        (relation(if strict { RelOp::Lt } else { RelOp::Le }), relation(RelOp::Gt))
    };
    if cas::decide(&holds) == Some(true) {
        Ok(())
    } else if cas::decide(&wrong_side) == Some(true) {
        Err(outside())
    } else {
        Err(unknown())
    }
}

/// `Some(true)` for `inf`, `Some(false)` for `-inf`.
pub(super) fn infinite(e: &Expr) -> Option<bool> {
    match e {
        Expr::Constant(Constant::Infinity) => Some(true),
        Expr::Unary { op: UnaryOp::Neg, expr }
            if matches!(**expr, Expr::Constant(Constant::Infinity)) =>
        {
            Some(false)
        }
        _ => None,
    }
}

fn split_and<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Binary { op: BinaryOp::And, lhs, rhs } => {
            split_and(lhs, out);
            split_and(rhs, out);
        }
        other => out.push(other),
    }
}

/// Et uttrykk med ukjente som ikke er en liste eller et kall som ikke kunne regnes ut.
pub(super) fn function_like(e: &Expr) -> bool {
    fn has_command(e: &Expr) -> bool {
        matches!(e, Expr::Call { name, .. } if commands::named(name).next().is_some())
            || e.children().into_iter().any(has_command)
    }
    !matches!(e, Expr::List(_) | Expr::Tuple(_) | Expr::Matrix(_))
        && !e.free_symbols().is_empty()
        && !has_command(e)
}

impl Evaluator<'_> {
    /// Bitene til en funksjon for `Maks` og `Min`: med definisjonsmengde som
    /// [`Self::function_pieces`], og en forskrift uten betingelse gjelder hele tallinja.
    pub(super) fn extreme_parts(
        &mut self,
        name: &str,
        var: &str,
        pieces: &[Piece],
        keep: &Names,
        depth: u32,
    ) -> Result<Vec<Piece>, Message> {
        match pieces {
            [Piece { value, condition: None }] => {
                let inner: Names = Names::from([var.to_owned()]);
                Ok(vec![Piece::new(self.walk(value, &inner, keep, depth + 1)?, None)])
            }
            _ if pieces.iter().all(|p| p.condition.is_some()) => {
                self.function_pieces(name, var, keep, depth)
            }
            _ => Err(unsupported(name)),
        }
    }
}

/// Høyeste derivasjonsorden [`side_sign`] prøver før den gir opp: for et polynom, der hver orden er
/// enklere enn den forrige, og for andre uttrykk, der hver orden er tyngre og en flat funksjon
/// (`e^(-1/x)` i 0) har grensen 0 for alle.
const SEAM_ORDERS: u32 = 24;
const SEAM_ORDERS_OTHER: u32 = 10;

/// Fortegnet til den `from`-deriverte like ved `c`, på høyre side (`above`) eller venstre, og
/// ordenen det ble avgjort ved: den første deriverte av orden `k >= from` som ikke har grensen 0 i
/// `c`, gir fortegnet, snudd på venstre side når `k - from` er odde (Taylor). En derivert som er
/// identisk null (en lineær bit for krumningen), gir fortegn 0. Kan det ikke avgjøres eksakt,
/// heller ikke med en uendelig grense, er svaret `None`.
fn side_sign(f: &Expr, var: &str, c: &Expr, above: bool, from: u32) -> Option<(u32, i8)> {
    let mut d = cas::simplify(&cas::derivative(f, var, from).ok()?).ok()?;
    let constant = |e: &Expr| !e.mentions(var);
    let polynomial = Expansion {
        variables: &[var],
        env: &EmptyEnv,
        max_degree: SEAM_ORDERS,
        constant: &constant,
    }
    .polynomial(f)
    .is_some();
    for k in from..=if polynomial { SEAM_ORDERS } else { SEAM_ORDERS_OTHER } {
        // Videre fra den forrige; å derivere `f` på nytt for hver orden er mye tyngre.
        if k > from {
            d = cas::simplify(&cas::derivative(&d, var, 1).ok()?).ok()?;
        }
        if d == Expr::int(0) {
            return Some((k, 0));
        }
        let limit = cas::limit_side(&d, var, c, Some(above)).ok()?;
        let sign = match infinite(&limit) {
            Some(up) => Some(if up { 1 } else { -1 }),
            None if limit == Expr::int(0) => None,
            None => Some(nonzero_sign(&limit)?),
        };
        if let Some(sign) = sign {
            let flip = !above && (k - from) % 2 == 1;
            return Some((k, if flip { -sign } else { sign }));
        }
    }
    None
}

/// Er de to eksakte verdiene like?
fn equal(a: &Expr, b: &Expr) -> bool {
    a == b
        || cas::simplify(&Expr::binary(BinaryOp::Sub, a.clone(), b.clone()))
            .is_ok_and(|v| v == Expr::int(0))
}

/// Skjøtene i en delt forskrift der grafen har et vendepunkt (`CasOp::Inflection`) eller et
/// terrassepunkt (`CasOp::StationaryInflection`), som eksakte koordinatpar. Hver bit gir bare
/// indre punkter; skjøtene avgjøres her, og både CAS-raden og grafen bruker denne (D382).
/// Funksjonen må være definert og kontinuerlig i skjøten (et hopp eller et hull gir ikke punkt).
/// Vendepunkt: krumningen har motsatt fortegn like til venstre og like til høyre, også ved en
/// knekk. Terrassepunkt: `f'` har grensen 0 fra begge sider og samme fortegn på begge sider. Kan
/// en skjøt ikke avgjøres, er svaret `fn.piecewiseUnsupported`, ikke et svar uten punktet.
pub(crate) fn seam_points(
    pieces: &[Piece],
    var: &str,
    label: &str,
    op: CasOp,
) -> Result<Vec<Expr>, Message> {
    let mut found = Vec::new();
    for seam in seams(pieces, var, label)?.iter().filter(|s| s.left != s.right) {
        let c = &seam.at;
        let (l, r) = (&pieces[seam.left].value, &pieces[seam.right].value);
        let y = value_at(&pieces[seam.owner].value, var, c)?;
        let limit = |e: &Expr, above| {
            cas::limit_side(e, var, c, Some(above)).map_err(|_| unsupported(label))
        };
        if !equal(&limit(l, false)?, &y) || !equal(&limit(r, true)?, &y) {
            continue;
        }
        let sides = |from| {
            side_sign(l, var, c, false, from)
                .zip(side_sign(r, var, c, true, from))
                .ok_or_else(|| unsupported(label))
        };
        let hit = match op {
            CasOp::Inflection => {
                let ((_, a), (_, b)) = sides(2)?;
                a * b == -1
            }
            CasOp::StationaryInflection => {
                let ((ka, a), (kb, b)) = sides(1)?;
                ka >= 2 && kb >= 2 && a != 0 && a == b
            }
            _ => false,
        };
        if hit {
            found.push(Expr::Tuple(vec![c.clone(), y]));
        }
    }
    Ok(found)
}

/// En skjøt med funksjonen definert i punktet og på begge sider, og biten som gjelder hvert sted.
struct Seam {
    at: Expr,
    x: f64,
    left: usize,
    owner: usize,
    right: usize,
}

/// Skjøtene i en delt forskrift. En ende av definisjonsmengden, eller et punkt der funksjonen ikke
/// er definert, er ikke med.
fn seams(pieces: &[Piece], var: &str, label: &str) -> Result<Vec<Seam>, Message> {
    let bounds = pieces.iter().map(|p| read(p, var, label)).collect::<Result<Vec<_>, Message>>()?;
    let mut ends: Vec<&Expr> = Vec::new();
    for end in bounds.iter().flat_map(|b| [&b.lower, &b.upper]).flatten() {
        if !ends.iter().any(|e| same(e, &end.value)) {
            ends.push(&end.value);
        }
    }
    let mut found = Vec::new();
    for &c in &ends {
        let x = number(c).ok_or_else(|| unsupported(label))?;
        // Så tett ved at ingen annen ende ligger mellom.
        let apart = |e: &&Expr| number(e).map(|other| (other - x).abs()).filter(|d| *d > 0.0);
        let delta = ends.iter().filter_map(apart).fold(1e-9 * x.abs().max(1.0), f64::min) / 2.0;
        let owner = |x: f64| -> Result<Option<usize>, Message> {
            let mut hit = None;
            for (i, b) in bounds.iter().enumerate() {
                match b.admits(x, &EmptyEnv) {
                    Some(true) => hit = hit.or(Some(i)),
                    Some(false) => {}
                    None => return Err(unsupported(label)),
                }
            }
            Ok(hit)
        };
        if let (Some(left), Some(owner), Some(right)) =
            (owner(x - delta)?, owner(x)?, owner(x + delta)?)
        {
            let at = cas::simplify(c).map_err(|e| e.message())?;
            found.push(Seam { at, x, left, owner, right });
        }
    }
    Ok(found)
}

/// Skjøtene der grafen har et topp- eller bunnpunkt, med det eksakte punktet: funksjonen ligger
/// under (eller over) verdien i skjøten på begge sider, også der den gjør et hopp. Avgjøres eksakt
/// med grensene og fortegnet til `f'` like ved ([`side_sign`]), så avstanden til origo ikke har noe
/// å si (#205). Klarer ikke motoren det, sammenlignes verdiene tett ved
/// ([`crate::graph::knot_kind`]); kan heller ikke de skilles fra skjøten, sier svaret fra.
pub(crate) fn seam_extrema(
    pieces: &[Piece],
    var: &str,
    label: &str,
) -> Result<Vec<(Expr, cas::PointKind)>, Message> {
    let mut found = Vec::new();
    for seam in seams(pieces, var, label)? {
        if seam.left == seam.owner && seam.right == seam.owner {
            continue;
        }
        let y = value_at(&pieces[seam.owner].value, var, &seam.at)?;
        let side = |piece: usize, above| {
            side_level(&pieces[piece].value, var, &seam.at, &y, above, piece == seam.owner)
        };
        let kind = match side(seam.left, false).zip(side(seam.right, true)) {
            Some((-1, -1)) => Some(cas::PointKind::Maximum),
            Some((1, 1)) => Some(cas::PointKind::Minimum),
            Some(_) => None,
            None => {
                let at = |x: f64| {
                    let piece = match x.total_cmp(&seam.x) {
                        std::cmp::Ordering::Less => seam.left,
                        std::cmp::Ordering::Equal => seam.owner,
                        std::cmp::Ordering::Greater => seam.right,
                    };
                    let env = BindVar { name: var, value: x, parent: &EmptyEnv };
                    eval_f64(&pieces[piece].value, &env).unwrap_or(f64::NAN)
                };
                let kind = crate::graph::knot_kind(&at, seam.x);
                let step = 1e-3 * seam.x.abs().max(1.0);
                let middle = at(seam.x);
                let [left, right] = [seam.x - step, seam.x + step].map(|x| at(x) - middle);
                let clear = left.abs().min(right.abs()) > 1e-12 * middle.abs().max(1.0);
                if kind.is_none() && !(clear && left * right < 0.0) {
                    return Err(unsupported(label));
                }
                kind
            }
        };
        if let Some(kind) = kind {
            found.push((Expr::Tuple(vec![seam.at, y]), kind));
        }
    }
    Ok(found)
}

/// Ligger `f` like ved `c` over (`1`) eller under (`-1`) verdien `y` i skjøten, på høyre side
/// (`above`) eller venstre? `0` når `f` er lik `y` der. `None` når det ikke kan avgjøres eksakt.
/// `owner`: biten har selv verdien i skjøten, så grensen er `y`.
fn side_level(f: &Expr, var: &str, c: &Expr, y: &Expr, above: bool, owner: bool) -> Option<i8> {
    if !owner {
        let limit = cas::limit_side(f, var, c, Some(above)).ok()?;
        if let Some(up) = infinite(&limit) {
            return Some(if up { 1 } else { -1 });
        }
        if !equal(&limit, y) {
            return nonzero_sign(&Expr::binary(BinaryOp::Sub, limit, y.clone()));
        }
    }
    // Stiger `f` inn mot skjøten fra venstre, ligger den under; stiger den ut til høyre, over.
    let (_, sign) = side_sign(f, var, c, above, 1)?;
    Some(if above { sign } else { -sign })
}

/// Bitene med endene som støter mot en annen bit gjort åpne: knekkpunktet er ikke med i den
/// deriverte. En bit som bare er et punkt, blir borte; tallet foran hver bit er plassen den hadde.
fn open_breakpoints(
    pieces: &[Piece],
    var: &str,
    name: &str,
) -> Result<Vec<(usize, Piece)>, Message> {
    let all: Vec<Bounds> =
        pieces.iter().map(|p| read(p, var, name)).collect::<Result<_, Message>>()?;
    // Glatte skjøter (blant annet i en skjøtt antiderivert) beholder punktet.
    let smooth = |i: usize, j: usize, end: &Expr| {
        let at = |e: &Expr| cas::simplify(&substitute(e, &[(var.to_owned(), end.clone())])).ok();
        let matches = |a: &Expr, b: &Expr| {
            at(a).zip(at(b)).is_some_and(|(a, b)| {
                same(&a, &b)
                    || cas::simplify(&Expr::binary(BinaryOp::Sub, a, b))
                        .is_ok_and(|v| v == Expr::int(0))
            })
        };
        let (a, b) = (&pieces[i].value, &pieces[j].value);
        matches(a, b)
            && cas::derivative(a, var, 1)
                .ok()
                .zip(cas::derivative(b, var, 1).ok())
                .is_some_and(|(left, right)| matches(&left, &right))
    };
    let touches = |i: usize, end: &Expr| {
        all.iter().enumerate().any(|(j, b)| {
            j != i
                && [&b.lower, &b.upper].into_iter().flatten().any(|other| same(&other.value, end))
                && !smooth(i, j, end)
        })
    };
    let mut out = Vec::with_capacity(pieces.len());
    for (i, piece) in pieces.iter().enumerate() {
        let mut bounds = all[i].clone();
        for end in [&mut bounds.lower, &mut bounds.upper].into_iter().flatten() {
            if end.closed && touches(i, &end.value) {
                end.closed = false;
            }
        }
        // Et enkelt punkt (`3, x = 2`) har ingen derivert.
        if intersect(&bounds, &bounds) != Some(None) {
            out.push((i, Piece::new(piece.value.clone(), bounds.to_expr(var))));
        }
    }
    Ok(out)
}

/// Er to grenser i `a` og `b` like som f64 uten å være eksakt like (`1` og `1 + 1/10^18`)? Da kan
/// [`intersect`] ikke avgjøre snittet (#69).
fn uncertain(a: &Bounds, b: &Bounds) -> bool {
    let ends =
        |x: &Bounds| [x.lower.clone(), x.upper.clone()].into_iter().flatten().collect::<Vec<_>>();
    ends(a).iter().any(|x| {
        ends(b).iter().any(|y| {
            number(&x.value) == number(&y.value)
                && exact_order(&x.value, &y.value) != Some(std::cmp::Ordering::Equal)
        })
    })
}

/// Snittet av to mengder. `None` når en grense ikke er et tall; `Some(None)` når snittet er tomt.
#[expect(
    clippy::float_cmp,
    reason = "like grenser; et snitt med like endepunkter er tomt når ikke begge er lukket"
)]
fn intersect(a: &Bounds, b: &Bounds) -> Option<Option<Bounds>> {
    fn pick(a: &Option<Bound>, b: &Option<Bound>, lower: bool) -> Option<Option<Bound>> {
        match (a, b) {
            (None, other) | (other, None) => Some(other.clone()),
            (Some(x), Some(y)) => {
                let (vx, vy) = (number(&x.value)?, number(&y.value)?);
                Some(Some(if vx == vy {
                    Bound { value: x.value.clone(), closed: x.closed && y.closed }
                } else if (vx > vy) == lower {
                    x.clone()
                } else {
                    y.clone()
                }))
            }
        }
    }
    let lower = pick(&a.lower, &b.lower, true)?;
    let upper = pick(&a.upper, &b.upper, false)?;
    if let (Some(l), Some(u)) = (&lower, &upper) {
        let (lv, uv) = (number(&l.value)?, number(&u.value)?);
        if lv > uv || (lv == uv && !(l.closed && u.closed)) {
            return Some(None);
        }
    }
    Some(Some(Bounds { lower, upper, whole: domain::both_whole(a, b) }))
}

/// Begge betingelsene samtidig, som ett intervall når endene er tall. `None` når ingen verdi
/// oppfyller begge; `Some(None)` når ingen av dem er gitt.
pub(super) fn both(a: Option<Expr>, b: Option<Expr>, var: &str) -> Option<Option<Expr>> {
    let (Some(a), Some(b)) = (&a, &b) else { return Some(a.or(b)) };
    let read = |e: &Expr| domain::bounds(e, var).ok();
    match read(a).zip(read(b)).and_then(|(x, y)| (!uncertain(&x, &y)).then(|| intersect(&x, &y))) {
        Some(Some(common)) => common.map(|c| c.to_expr(var)),
        _ => Some(Some(Expr::binary(BinaryOp::And, a.clone(), b.clone()))),
    }
}

/// Verdi og betingelse for hver kombinasjon av bitene i kallene, med snittet av betingelsene.
/// Én kombinasjon av delene (en indeks per sted) med felles betingelse.
type Combination = (Vec<usize>, Option<Expr>);

fn combine(sites: &[Site], var: &str) -> Result<Vec<Combination>, Message> {
    if let [only] = sites {
        return Ok(only
            .pieces
            .iter()
            .enumerate()
            .map(|(k, p)| (vec![k], p.condition.clone()))
            .collect());
    }
    let mut combos: Vec<(Vec<usize>, Bounds)> = vec![(Vec::new(), Bounds::default())];
    for site in sites {
        let mut next = Vec::new();
        for (picks, bounds) in &combos {
            for (k, piece) in site.pieces.iter().enumerate() {
                let own = read(piece, var, &site.name)?;
                match intersect(bounds, &own) {
                    Some(Some(both)) => {
                        let mut picks = picks.clone();
                        picks.push(k);
                        next.push((picks, both));
                    }
                    Some(None) => {}
                    None => return Err(unsupported(&site.name)),
                }
            }
        }
        combos = next;
    }
    // En nedre grense som står alene, er ikke sjekket som tall i `intersect`.
    let low = |b: &Bounds| b.lower.as_ref().map_or(Some(f64::NEG_INFINITY), |l| number(&l.value));
    let mut keyed = combos
        .into_iter()
        .map(|(picks, bounds)| Some((low(&bounds)?, picks, bounds)))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| unsupported(sites.first().map_or("", |s| s.name.as_str())))?;
    keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(keyed.into_iter().map(|(_, picks, bounds)| (picks, bounds.to_expr(var))).collect())
}

impl Evaluator<'_> {
    /// Er `name` en delt funksjon av én variabel, eller den deriverte av en?
    pub(super) fn is_piecewise(&self, name: &str) -> bool {
        self.pieces_of(name).is_some_and(|pieces| pieces.len() > 1)
    }

    /// Er `name` en funksjon av én variabel (eller den deriverte av en) som er delt eller har en
    /// definisjonsmengde?
    pub(super) fn is_restricted(&self, name: &str) -> bool {
        self.pieces_of(name).is_some_and(|pieces| pieces.iter().any(|p| p.condition.is_some()))
    }

    /// Bitene til funksjonen av én variabel `name`, eller til funksjonen den er den deriverte av.
    fn pieces_of(&self, name: &str) -> Option<Vec<Piece>> {
        if is_builtin_function(name) {
            return None;
        }
        let base = match primed(name) {
            Some((base, _)) if self.lookup.binding(name).is_none() => base,
            _ => name,
        };
        match self.lookup.binding(base) {
            Some(Binding::Function { params, pieces }) if params.len() == 1 => Some(pieces),
            _ => None,
        }
    }

    /// Parameteren til den delte funksjonen `name` (`f` eller `f'`).
    pub(super) fn piecewise_parameter(
        &mut self,
        name: &str,
        depth: u32,
    ) -> Result<String, Message> {
        let base = match primed(name) {
            Some((base, _)) if self.lookup.binding(name).is_none() => base,
            _ => name,
        };
        match self.binding(base, depth)? {
            Some(Binding::Function { params, .. }) if params.len() == 1 => Ok(params[0].clone()),
            _ => Err(unsupported(name)),
        }
    }

    /// Bitene til den delte funksjonen `name` (`f` eller `f'`), skrevet om variabelen `var`.
    /// Betingelsene og formlene har definisjonene satt inn. Den deriverte har knekkpunktene utelatt.
    pub(super) fn function_pieces(
        &mut self,
        name: &str,
        var: &str,
        keep: &Names,
        depth: u32,
    ) -> Result<Vec<Piece>, Message> {
        let (base, order) = match primed(name) {
            Some((base, order)) if self.lookup.binding(name).is_none() => (base, order),
            _ => (name, 0),
        };
        let Some(Binding::Function { params, pieces }) = self.binding(base, depth)? else {
            return Err(unsupported(name));
        };
        let param = &params[0];
        let inner: Names = Names::from([param.clone()]);
        let mut walked = Vec::with_capacity(pieces.len());
        for piece in &pieces {
            let Some(condition) = &piece.condition else { return Err(unsupported(base)) };
            let (piece, own) = self.isolated(|e| {
                let body = e.walk(&piece.value, &inner, keep, depth + 1)?;
                Ok(Piece::new(body, Some(e.walk(condition, &inner, keep, depth + 1)?)))
            })?;
            walked.extend(narrowed(piece, own, param)?);
        }
        if walked.is_empty() {
            return Err(msg!("fn.domainNotCarried"));
        }
        for _ in 0..order {
            walked = open_breakpoints(&walked, param, base)?.into_iter().map(|(_, p)| p).collect();
            for p in &mut walked {
                let slope = cas::derivative(&p.value, param, 1).map_err(|e| e.message())?;
                // Et krav mengden til biten alt sikrer, huskes ikke: `ln(x)` for x > 0 og `ln(-x)` for
                // x < 0 har samme deriverte, og ville ellers fått hverandres krav.
                if !cas::lost_conditions(&p.value, &slope, p.condition.as_ref()).is_empty() {
                    cas::remember_derivative(&slope, &p.value);
                }
                p.value = slope;
            }
        }
        let values = [(param.clone(), Expr::symbol(var))];
        Ok(walked
            .into_iter()
            .map(|p| {
                Piece::new(
                    substitute(&p.value, &values),
                    p.condition.map(|c| substitute(&c, &values)),
                )
            })
            .collect())
    }

    /// `Hvis`-kallet `expr` som biter, når vilkårene er ulikheter om én bokstav ([`split_if`]). En
    /// verdi som selv er delt (`Hvis(x < 0, f(x), 3)`), deles innenfor biten sin.
    fn if_site(
        &mut self,
        expr: &Expr,
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Option<Site>, Message> {
        let mut free = Names::new();
        let ready = self.with_conditions(expr, bound, keep, depth, &mut free)?;
        let mut free = free.into_iter();
        let (Some(var), None) = (free.next(), free.next()) else { return Ok(None) };
        let Some(split) = split_if(&var, &ready) else { return Ok(None) };
        let mut pieces = Vec::with_capacity(split.len());
        for Piece { value, condition } in split {
            // En funksjon på en mengde i én gren (`Hvis(x < 0, f(x), x)`) avgrenser bare den.
            let (lifted, own) = self.isolated(|e| match e.lift(&value, bound, keep, depth)? {
                Some(lifted) => Ok(lifted),
                None => Ok(Lifted {
                    var: var.clone(),
                    pieces: vec![Piece::new(e.walk(&value, bound, keep, depth)?, None)],
                }),
            })?;
            if lifted.var != var {
                return Ok(None);
            }
            for p in lifted.pieces {
                let Some(within) = both(condition.clone(), p.condition, &var) else { continue };
                pieces.extend(narrowed(Piece::new(p.value, within), own.clone(), &var)?);
            }
        }
        if pieces.is_empty() {
            return Err(msg!("fn.domainNotCarried"));
        }
        Ok(Some(Site { name: "If".to_owned(), var, pieces }))
    }

    /// Det `work` gir, og kravene fra funksjonene på en mengde som ble kalt underveis: de gjelder
    /// bare der `work` gjør det.
    fn isolated<T>(
        &mut self,
        work: impl FnOnce(&mut Self) -> Result<T, Message>,
    ) -> Result<(T, Vec<Expr>), Message> {
        let outer = std::mem::take(&mut self.restrictions);
        let result = work(self);
        let own = std::mem::replace(&mut self.restrictions, outer);
        Ok((result?, own))
    }

    /// `Hvis`-kallet med definisjonene satt inn i vilkårene, også i et `Hvis` som `ellers`. Bokstavene
    /// som står igjen i dem, samles i `free`.
    fn with_conditions(
        &mut self,
        expr: &Expr,
        bound: &Names,
        keep: &Names,
        depth: u32,
        free: &mut Names,
    ) -> Result<Expr, Message> {
        let Expr::Call { name, args } = expr else { return Ok(expr.clone()) };
        let mut ready = Vec::with_capacity(args.len());
        for (i, arg) in args.iter().enumerate() {
            let last = i + 1 == args.len();
            ready.push(if i % 2 == 0 && !last {
                let condition = self.walk(arg, bound, keep, depth)?;
                free.extend(condition.free_symbols());
                condition
            } else if last && is_if(arg) {
                self.with_conditions(arg, bound, keep, depth, free)?
            } else {
                arg.clone()
            });
        }
        Ok(Expr::call(name.clone(), ready))
    }

    /// Bitene til `name` kalt med et uttrykk i `var` (`f(x - 1)`, `f(2x)`, `f(x^2)`): hvert vilkår
    /// løses for `var`, og en bit får ett stykke for hvert intervall. `None` når et vilkår ikke lar
    /// seg løse eksakt.
    fn pieces_at(
        &mut self,
        name: &str,
        argument: &Expr,
        var: &str,
        keep: &Names,
        depth: u32,
    ) -> Result<Option<Vec<Piece>>, Message> {
        let own = format!("{PLACEHOLDER}x");
        let values = [(own.clone(), argument.clone())];
        // `f((x² - 1)/(x - 1))` har ingen verdi i 1, heller ikke der forskriften er et tall.
        let Some(defined) = cas::written_domain(argument, var) else { return Ok(None) };
        let mut keyed = Vec::new();
        for piece in self.function_pieces(name, &own, keep, depth)? {
            let value = substitute(&piece.value, &values);
            let condition = piece.condition.map(|c| substitute(&c, &values));
            let conditions: Vec<Expr> = condition.into_iter().chain(defined.clone()).collect();
            let Some(places) = where_holds(&conditions, var) else { return Ok(None) };
            for place in places {
                let Some(low) = lower_end(place.as_ref(), var) else { return Ok(None) };
                keyed.push((low, Piece::new(value.clone(), place)));
            }
        }
        // Uttrykket treffer aldri mengden til funksjonen (`f(x^2 + 100)`).
        if keyed.is_empty() {
            return Err(msg!("fn.domainNotCarried"));
        }
        keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
        Ok(Some(keyed.into_iter().map(|(_, piece)| piece).collect()))
    }

    /// Uttrykket der kallene av delte funksjoner med en ukjent som argument er byttet ut med
    /// stedfortredere. Kommandoer og følger har sine egne variabler og regnes ut for seg.
    fn lift_sites(
        &mut self,
        expr: &Expr,
        bound: &Names,
        keep: &Names,
        depth: u32,
        sites: &mut Vec<Site>,
    ) -> Result<Expr, Message> {
        match expr {
            Expr::Call { name, args } => {
                if self.lookup.binding(name).is_none() && reading(name, args, self.lookup).is_some()
                {
                    return Ok(expr.clone());
                }
                // `SkjæringYAkse(f)` gjelder grafen til hele funksjonen, ikke hver bit for seg.
                if self.lookup.binding(name).is_none()
                    && commands::named(name)
                        .any(|c| matches!(c.owner(), Owner::Construction | Owner::Curve))
                {
                    return Ok(expr.clone());
                }
                // `Hvis(x < 1, a, b)` i et uttrykk er en delt funksjon uten navn.
                if is_if(expr)
                    && let Some(site) = self.if_site(expr, bound, keep, depth)?
                {
                    sites.push(site);
                    return Ok(Expr::symbol(format!("{PLACEHOLDER}{}", sites.len() - 1)));
                }
                if let [argument] = args.as_slice()
                    && !bound.contains(name)
                    && !keep.contains(name)
                    && self.is_piecewise(name)
                {
                    match self.walk(argument, bound, keep, depth)? {
                        Expr::Symbol(var) => {
                            let pieces = self.function_pieces(name, &var, keep, depth)?;
                            sites.push(Site { name: name.clone(), var, pieces });
                            return Ok(Expr::symbol(format!("{PLACEHOLDER}{}", sites.len() - 1)));
                        }
                        // Et tall velger bit på vanlig måte.
                        walked if walked.free_symbols().is_empty() => {}
                        walked => {
                            let free = walked.free_symbols();
                            let Some(var) = free.first().filter(|_| free.len() == 1) else {
                                return Err(unsupported(name));
                            };
                            let pieces = self
                                .pieces_at(name, &walked, var, keep, depth)?
                                .ok_or_else(|| unsupported(name))?;
                            sites.push(Site { name: name.clone(), var: var.clone(), pieces });
                            return Ok(Expr::symbol(format!("{PLACEHOLDER}{}", sites.len() - 1)));
                        }
                    }
                }
                expr.try_map_children(|e| self.lift_sites(e, bound, keep, depth, sites))
            }
            Expr::Assign { .. } => Ok(expr.clone()),
            // `p` alene er `p(x)` (E42).
            Expr::Symbol(name)
                if !bound.contains(name) && !keep.contains(name) && self.is_piecewise(name) =>
            {
                let param = self.piecewise_parameter(name, depth)?;
                if bound.contains(&param) || keep.contains(&param) {
                    return Ok(expr.clone());
                }
                let call = Expr::call(name.clone(), vec![Expr::Symbol(param)]);
                self.lift_sites(&call, bound, keep, depth, sites)
            }
            other => other.try_map_children(|e| self.lift_sites(e, bound, keep, depth, sites)),
        }
    }

    /// `expr` delt i biter etter kallene av delte funksjoner i det. `None` når det ikke er noen.
    pub(super) fn lift(
        &mut self,
        expr: &Expr,
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Option<Lifted>, Message> {
        let mut sites = Vec::new();
        let skeleton = self.lift_sites(expr, bound, keep, depth, &mut sites)?;
        let Some(first) = sites.first() else { return Ok(None) };
        let var = first.var.clone();
        if let Some(other) = sites.iter().find(|s| s.var != var) {
            return Err(unsupported(&other.name));
        }
        let walked = self.walk(&skeleton, bound, keep, depth)?;
        let pieces = combine(&sites, &var)?
            .into_iter()
            .map(|(picks, condition)| {
                let values: Vec<(String, Expr)> = picks
                    .iter()
                    .enumerate()
                    .map(|(i, &k)| (format!("{PLACEHOLDER}{i}"), sites[i].pieces[k].value.clone()))
                    .collect();
                Piece::new(substitute(&walked, &values), condition)
            })
            .collect();
        Ok(Some(Lifted { var, pieces }))
    }

    /// Kommandoen `name` kjørt på hver bit av `ready[0]` (en delt forskrift), svarene slått sammen.
    /// `Tangent(a, f)` der `ready[1]` er en delt forskrift.
    pub(super) fn piecewise_tangent(
        &mut self,
        name: &str,
        ready: &[Expr],
    ) -> Result<Expr, Message> {
        let [at, Expr::Assign { name: written, params: Some(params), pieces }] = ready else {
            return Err(unsupported(name));
        };
        let label = if written.is_empty() { name } else { written };
        let var = params[0].clone();
        let reads =
            pieces.iter().map(|p| read(p, &var, name)).collect::<Result<Vec<_>, Message>>()?;
        let ctx =
            Split { name, label, written, var: &var, params, pieces, bounds: &reads, rest: &[] };
        ctx.tangent(at)
    }

    pub(super) fn piecewise_command(
        &mut self,
        name: &str,
        ready: &[Expr],
    ) -> Result<Expr, Message> {
        let Some(Expr::Assign { name: written, params: Some(params), pieces }) = ready.first()
        else {
            return Err(unsupported(name));
        };
        // Navnet i meldinger: funksjonen når den er gitt ved navn.
        let label = if written.is_empty() { name } else { written };
        let var = params[0].clone();
        let rest = &ready[1..];
        let Some(op) = cas::command_op(name) else { return Err(unsupported(name)) };
        let reads =
            pieces.iter().map(|p| read(p, &var, name)).collect::<Result<Vec<_>, Message>>()?;
        let ctx = Split { name, label, written, var: &var, params, pieces, bounds: &reads, rest };
        match op {
            CasOp::Solve | CasOp::ComplexSolve => ctx.solve(),
            CasOp::Roots
            | CasOp::Extremum
            | CasOp::LocalMaximum
            | CasOp::LocalMinimum
            | CasOp::StationaryInflection
            | CasOp::Inflection => ctx.points(op),
            CasOp::Derivative => ctx.derivative(),
            CasOp::Integral if rest.is_empty() || matches!(rest,[Expr::Symbol(v)] if v == &var) => {
                ctx.primitive(|s| self.lookup.binding(s).is_some())
            }
            CasOp::Integral => ctx.integral(),
            CasOp::Limit => ctx.limit(),
            CasOp::FunctionAsymptote => ctx.asymptotes(),
            CasOp::Substitute => ctx.substituted(),
            CasOp::Simplify
            | CasOp::Expand
            | CasOp::ComplexFactor
            | CasOp::Factor
            | CasOp::Numeric
            | CasOp::PartialFractions => ctx.map(),
            _ => Err(unsupported(name)),
        }
    }
}

/// Kommandoen og bitene den skal kjøres på.
struct Split<'a> {
    name: &'a str,
    /// Funksjonen i meldinger.
    label: &'a str,
    /// Navnet funksjonen er gitt med (tomt for et uttrykk).
    written: &'a str,
    var: &'a str,
    params: &'a [String],
    pieces: &'a [Piece],
    bounds: &'a [Bounds],
    /// Argumentene etter den delte funksjonen.
    rest: &'a [Expr],
}

/// Svaret en kommando gir for én funksjon: formelen når det er en funksjon med én bit.
fn plain(result: Expr) -> Expr {
    match result {
        Expr::Assign { params: Some(_), mut pieces, .. } if pieces.len() == 1 => {
            pieces.remove(0).value
        }
        other => other,
    }
}

/// Løsningene av en ulikhet fra alle bitene som én mengde, i stigende rekkefølge: `1 < x < 2` for
/// `1 < x < 3/2` og `3/2 <= x < 2`, og `x ∈ ℝ` for `x < 0` og `x >= 0`. `None` når ingen av dem er
/// et intervall, eller når rekkefølgen ikke er sikker.
fn joined(found: &[Expr], var: &str) -> Option<Vec<Expr>> {
    let same_point = |b: &Bounds| match (&b.lower, &b.upper) {
        (Some(l), Some(u)) if l.value == u.value => Some(l.value.clone()),
        _ => None,
    };
    let mut parts = Vec::new();
    for item in found {
        parts.push(match item {
            Expr::Equation { lhs, rhs } if matches!(&**lhs, Expr::Symbol(s) if s == var) => {
                Bounds::closed((**rhs).clone(), (**rhs).clone())
            }
            other => domain::bounds(other, var).ok()?,
        });
    }
    if parts.iter().all(|b| same_point(b).is_some()) {
        return None;
    }
    let low = |b: &Bounds| b.lower.as_ref().map_or(Some(f64::NEG_INFINITY), |l| number(&l.value));
    let keys = parts.iter().map(low).collect::<Option<Vec<_>>>()?;
    let mut order: Vec<usize> = (0..parts.len()).collect();
    // Med samme nedre grense kommer den lukkede først, så et endepunkt ikke blir borte.
    let open = |b: &Bounds| b.lower.as_ref().is_some_and(|l| !l.closed);
    order.sort_by(|&i, &j| keys[i].total_cmp(&keys[j]).then(open(&parts[i]).cmp(&open(&parts[j]))));
    let mut out: Vec<Bounds> = Vec::new();
    for i in order {
        let next = parts[i].clone();
        let Some(last) = out.last_mut() else {
            out.push(next);
            continue;
        };
        let apart = match (&last.upper, &next.lower) {
            (Some(u), Some(l)) => match exact_order(&u.value, &l.value)? {
                std::cmp::Ordering::Less => true,
                std::cmp::Ordering::Equal => !(u.closed || l.closed),
                std::cmp::Ordering::Greater => false,
            },
            _ => false,
        };
        if apart {
            out.push(next);
            continue;
        }
        let further = match (&last.upper, &next.upper) {
            (None, _) => false,
            (_, None) => true,
            (Some(u), Some(v)) => match exact_order(&u.value, &v.value)? {
                std::cmp::Ordering::Less => true,
                std::cmp::Ordering::Equal => v.closed,
                std::cmp::Ordering::Greater => false,
            },
        };
        if further {
            last.upper = next.upper;
        }
    }
    let shown = |b: &Bounds| match same_point(b) {
        Some(at) => Expr::equation(Expr::symbol(var), at),
        None => b.to_expr(var).unwrap_or_else(|| Expr::call(cas::ALL, vec![Expr::symbol(var)])),
    };
    Some(out.iter().map(shown).collect())
}

/// Sorteringsnøkkelen til et punkt eller en løsning: `x`-verdien.
fn key(e: &Expr) -> Option<f64> {
    match e {
        Expr::Equation { rhs, .. } => key(rhs),
        Expr::Tuple(v) => key(v.first()?),
        other => number(other),
    }
}

impl Split<'_> {
    fn run(&self, args: &[Expr]) -> Result<Expr, Message> {
        cas::eval_command(self.name, args, cas::Mode::Exact).map(plain).map_err(|e| e.message())
    }

    /// Argumentene med bit `i` som første argument, slik en funksjon med definisjonsmengde skrives.
    fn with_piece(&self, i: usize) -> Vec<Expr> {
        let wrapper = Expr::Assign {
            name: String::new(),
            params: Some(self.params.to_vec()),
            pieces: vec![self.pieces[i].clone()],
        };
        std::iter::once(wrapper).chain(self.rest.iter().cloned()).collect()
    }

    /// Argumentene med formelen til bit `i` og betingelsen som egen betingelse i kallet, slik
    /// `Løs(likning, betingelse; x)` skrives.
    fn with_condition(&self, i: usize) -> Vec<Expr> {
        let piece = &self.pieces[i];
        let mut args = vec![piece.value.clone()];
        let (before, options) = match self.rest.split_last() {
            Some((last, before)) if last.as_options().is_some() => (before, Some(last)),
            _ => (self.rest, None),
        };
        args.extend(before.iter().cloned());
        args.extend(piece.condition.clone());
        args.extend(options.cloned());
        args
    }

    fn items(result: Expr) -> Vec<Expr> {
        match result {
            Expr::List(items) => items,
            other => vec![other],
        }
    }

    /// Svarene fra alle bitene som én liste, uten dubletter og sortert etter `x`.
    fn merged(found: Vec<Expr>) -> Expr {
        let mut unique: Vec<Expr> = Vec::new();
        for item in found {
            if !unique.contains(&item) {
                unique.push(item);
            }
        }
        if unique.iter().all(|e| key(e).is_some()) {
            unique.sort_by(|a, b| key(a).unwrap_or(0.0).total_cmp(&key(b).unwrap_or(0.0)));
        }
        Expr::List(unique)
    }

    fn solve(&self) -> Result<Expr, Message> {
        let mut found = Vec::new();
        let mut nothing = None;
        for i in 0..self.pieces.len() {
            // Løsningen må ligge i bitens mengde, også der motoren ikke selv tar den med.
            let items = match self.run(&self.with_condition(i)) {
                Ok(result) => Self::items(result),
                // Betingelsen i kallet strider mot bitens mengde: ingen løsninger i den biten.
                Err(m) if m.code == "cas.assumptionContradiction" => continue,
                // Løsningen ligger mellom to ledd i en følge; en annen bit kan ha en.
                // Et søk uten treff i én bit tar heller ikke løsningene fra de andre; forbeholdet står.
                Err(m)
                    if matches!(m.code.as_ref(), "cas.indexNotWhole" | "cas.countNotWhole")
                        || cas::nothing_found(&m) =>
                {
                    nothing = Some(m);
                    continue;
                }
                Err(m) => return Err(m),
            };
            found.extend(items);
        }
        if let Some(m) = nothing.filter(|_| found.is_empty()) {
            return Err(m);
        }
        Ok(joined(&found, self.var).map_or_else(|| Self::merged(found), Expr::List))
    }

    fn points(&self, op: CasOp) -> Result<Expr, Message> {
        let mut found = Vec::new();
        for i in 0..self.pieces.len() {
            found.extend(Self::items(self.run(&self.with_piece(i))?));
            if matches!(op, CasOp::Inflection | CasOp::StationaryInflection) && i == 0 {
                found.extend(seam_points(self.pieces, self.var, self.label, op)?);
            }
        }
        if matches!(op, CasOp::Extremum | CasOp::LocalMaximum | CasOp::LocalMinimum) {
            for (point, kind) in seam_extrema(self.pieces, self.var, self.label)? {
                let kind = match kind {
                    cas::PointKind::Maximum => CasOp::LocalMaximum,
                    cas::PointKind::Minimum => CasOp::LocalMinimum,
                    cas::PointKind::Terrace => continue,
                };
                if op == CasOp::Extremum {
                    let name = Expr::symbol(commands::norwegian(Op::Cas(kind)));
                    found.push(Expr::equation(name, point));
                } else if op == kind {
                    found.push(point);
                }
            }
        }
        Ok(Self::merged(found))
    }

    /// `Bytt(f(x); x = 4)` er verdien i biten 4 ligger i. `Bytt(f(x); x = t + 1)` gjør byttet i
    /// vilkårene også, løst for den nye bokstaven.
    fn substituted(&self) -> Result<Expr, Message> {
        let pairs = substitution_pairs(self.rest).ok_or_else(|| unsupported(self.label))?;
        let mut out = Vec::new();
        let mut own = None;
        for piece in self.pieces {
            let mut args = vec![piece.value.clone()];
            args.extend(self.rest.iter().cloned());
            let Some(condition) = piece.condition.as_ref().map(|c| substitute(c, &pairs)) else {
                return Err(unsupported(self.label));
            };
            let mut free = condition.free_symbols().into_iter();
            match (free.next(), free.next()) {
                (None, _) => match cas::decide(&condition) {
                    Some(true) => return self.run(&args),
                    Some(false) => {}
                    None => return Err(unsupported(self.label)),
                },
                (Some(var), None) => {
                    let places =
                        where_holds(&[condition], &var).ok_or_else(|| unsupported(self.label))?;
                    let value = self.run(&args)?;
                    out.extend(places.into_iter().map(|place| Piece::new(value.clone(), place)));
                    own = Some(var);
                }
                _ => return Err(unsupported(self.label)),
            }
        }
        match own {
            Some(var) if !out.is_empty() => {
                Ok(Expr::Assign { name: String::new(), params: Some(vec![var]), pieces: out })
            }
            _ => Err(match pairs.iter().find(|(v, _)| v == self.var) {
                Some((var, value)) => undefined_at(var, value),
                None => unsupported(self.label),
            }),
        }
    }

    /// Hver bit har asymptotene den når i sin egen mengde: de loddrette i stigende rekkefølge, så
    /// linjene mot −∞ og ∞.
    fn asymptotes(&self) -> Result<Expr, Message> {
        let mut found: Vec<Expr> = Vec::new();
        for i in 0..self.pieces.len() {
            for line in Self::items(self.run(&self.with_piece(i))?) {
                let same = |other: &Expr| match (other, &line) {
                    (Expr::Equation { lhs: a, rhs: p }, Expr::Equation { lhs: b, rhs: q }) => {
                        a == b && cas::same_value(p, q)
                    }
                    (a, b) => a == b,
                };
                if !found.iter().any(same) {
                    found.push(line);
                }
            }
        }
        let own = |e: &Expr| matches!(e, Expr::Equation { lhs, .. } if matches!(&**lhs, Expr::Symbol(s) if s == self.var));
        let (mut vertical, lines): (Vec<_>, Vec<_>) = found.into_iter().partition(own);
        vertical.sort_by(|a, b| key(a).unwrap_or(0.0).total_cmp(&key(b).unwrap_or(0.0)));
        vertical.extend(lines);
        Ok(Expr::List(vertical))
    }

    fn derivative(&self) -> Result<Expr, Message> {
        // Hver bit med den deriverte sin; `opened` følger skjøtene, og er formelen deriveres i trinn.
        let mut opened = self.pieces.to_vec();
        let order = self.rest.last().and_then(number).unwrap_or(1.);
        // Kommandoen validerer ordenen før vi går gjennom skjøtene.
        let mut values = (0..opened.len())
            .map(|i| self.run(&self.with_piece(i)))
            .collect::<Result<Vec<_>, _>>()?;
        for step in 0..order as u32 {
            let (places, left): (Vec<usize>, Vec<Piece>) =
                open_breakpoints(&opened, self.var, self.name)?.into_iter().unzip();
            values = places.into_iter().map(|i| values[i].clone()).collect();
            opened = left;
            if step + 1 < order as u32 {
                for p in &mut opened {
                    p.value = cas::derivative(&p.value, self.var, 1).map_err(|e| e.message())?;
                }
            }
        }
        let out = values.into_iter().zip(opened).map(|(v, p)| Piece::new(v, p.condition)).collect();
        let mut derived = self.assembled(out);
        // `f'(x) := …`: den deriverte får navnet sitt når funksjonen er gitt ved navn.
        if let Expr::Assign { name, .. } = &mut derived
            && !self.written.is_empty()
            && self.rest.iter().all(|e| matches!(e, Expr::Symbol(_)))
        {
            *name = format!("{}'", self.written);
        }
        Ok(derived)
    }

    fn map(&self) -> Result<Expr, Message> {
        let mut out = Vec::with_capacity(self.pieces.len());
        for piece in self.pieces {
            let mut args = vec![piece.value.clone()];
            args.extend(self.rest.iter().cloned());
            out.push(Piece::new(self.run(&args)?, piece.condition.clone()));
        }
        Ok(self.assembled(out))
    }

    fn assembled(&self, pieces: Vec<Piece>) -> Expr {
        Expr::Assign { name: String::new(), params: Some(self.params.to_vec()), pieces }
    }

    fn primitive(&self, bound: impl Fn(&str) -> bool) -> Result<Expr, Message> {
        let mut order = Vec::new();
        for (i, b) in self.bounds.iter().enumerate() {
            let start = match &b.lower {
                Some(l) => number(&l.value).ok_or_else(|| unsupported(self.label))?,
                None => f64::NEG_INFINITY,
            };
            order.push((i, start));
        }
        order.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut out = self.pieces.to_vec();
        let mut group = 0;
        let mut groups = vec![0; out.len()];
        let mut previous: Option<usize> = None;
        for (i, _) in order {
            let p = &self.pieces[i];
            let mut value = cas::integrate(&p.value, self.var).map_err(|e| e.message())?;
            if let Some(j) = previous {
                if let (Some(u), Some(l)) = (&self.bounds[j].upper, &self.bounds[i].lower)
                    && (u.closed || l.closed)
                    && same(&u.value, &l.value)
                {
                    let limit = |e, right| {
                        cas::limit_side(e, self.var, &u.value, Some(right)).map_err(|e| e.message())
                    };
                    if !same(&limit(&self.pieces[j].value, false)?, &limit(&p.value, true)?) {
                        return Err(msg!("fn.piecewiseIndefinite", name = self.label));
                    }
                    let offset = Expr::binary(
                        BinaryOp::Sub,
                        limit(&out[j].value, false)?,
                        limit(&value, true)?,
                    );
                    value = cas::simplify(&Expr::binary(BinaryOp::Add, value, offset))
                        .map_err(|e| e.message())?;
                } else {
                    group += 1;
                }
            }
            out[i].value = value;
            groups[i] = group;
            previous = Some(i);
        }
        // En eksisterende C (for eksempel et punkt) skal ikke binde konstanten.
        let used: Names = out.iter().flat_map(|p| p.value.free_symbols()).collect();
        let mut constants = Vec::new();
        let mut index = usize::from(group > 0);
        while constants.len() <= group {
            let candidate = if index == 0 { "C".to_owned() } else { format!("C{index}") };
            index += 1;
            if candidate != self.var && !used.contains(&candidate) && !bound(&candidate) {
                constants.push(Expr::symbol(candidate));
            }
        }
        for (p, k) in out.iter_mut().zip(groups) {
            p.value = Expr::binary(BinaryOp::Add, p.value.clone(), constants[k].clone());
        }
        Ok(self.assembled(out))
    }

    /// `Integral(f; x, a, b)` regnet bit for bit over delen av `[a, b]` hver bit dekker.
    fn integral(&self) -> Result<Expr, Message> {
        let (a, b) = match self.rest {
            [a, b] => (a, b),
            [Expr::Symbol(v), a, b] if v == self.var => (a, b),
            _ => return Err(unsupported(self.label)),
        };
        let (Some(from), Some(to)) = (number(a), number(b)) else {
            return Err(unsupported(self.label));
        };
        let (lo, hi, sign) = if from <= to { (a, b, false) } else { (b, a, true) };
        let (lo_n, hi_n) = (from.min(to), from.max(to));
        let mut order: Vec<usize> = (0..self.pieces.len()).collect();
        let start = |i: usize| {
            self.bounds[i]
                .lower
                .as_ref()
                .map_or(f64::NEG_INFINITY, |l| number(&l.value).unwrap_or(0.0))
        };
        order.sort_by(|&x, &y| start(x).total_cmp(&start(y)));
        let mut covered = lo_n;
        let mut parts = Vec::new();
        for i in order {
            let own = &self.bounds[i];
            let (low, high) = (
                own.lower.as_ref().map(|l| (number(&l.value), &l.value)),
                own.upper.as_ref().map(|u| (number(&u.value), &u.value)),
            );
            let piece_lo = low.map_or(Some(f64::NEG_INFINITY), |(v, _)| v);
            let piece_hi = high.map_or(Some(f64::INFINITY), |(v, _)| v);
            let (Some(piece_lo), Some(piece_hi)) = (piece_lo, piece_hi) else {
                return Err(unsupported(self.label));
            };
            let from_n = piece_lo.max(lo_n);
            let to_n = piece_hi.min(hi_n);
            if from_n >= to_n {
                continue;
            }
            if from_n > covered {
                return Err(self.outside(covered));
            }
            let from_e = if piece_lo > lo_n { low.map(|(_, e)| e).unwrap_or(lo) } else { lo };
            let to_e = if piece_hi < hi_n { high.map(|(_, e)| e).unwrap_or(hi) } else { hi };
            let args = [
                self.pieces[i].value.clone(),
                Expr::symbol(self.var),
                from_e.clone(),
                to_e.clone(),
            ];
            parts.push(self.run(&args)?);
            covered = to_n;
        }
        if covered < hi_n {
            return Err(self.outside(covered));
        }
        let total = parts
            .into_iter()
            .reduce(|a, b| Expr::binary(BinaryOp::Add, a, b))
            .unwrap_or_else(|| Expr::int(0));
        let total = if sign { Expr::unary(UnaryOp::Neg, total) } else { total };
        cas::simplify(&total).map_err(|e| e.message())
    }

    fn outside(&self, at: f64) -> Message {
        undefined_at(self.var, &number_expr(at))
    }

    /// `Tangent(a, f)` eller `Tangent(A, f)` for en delt funksjon: tangenten til biten punktet
    /// ligger i. I et delepunkt finnes den bare når bitene på hver side gir samme linje (samme
    /// verdi og stigning); ellers har grafen et knekkpunkt eller et sprang der (E42).
    fn tangent(&self, at: &Expr) -> Result<Expr, Message> {
        let x = match at {
            Expr::Tuple(v) if v.len() == 2 => &v[0],
            other => other,
        };
        let line = |i: usize, with_domain: bool| -> Result<Expr, Message> {
            let piece = if with_domain {
                self.pieces[i].clone()
            } else {
                Piece::plain(self.pieces[i].value.clone())
            };
            let f = Expr::Assign {
                name: String::new(),
                params: Some(self.params.to_vec()),
                pieces: vec![piece],
            };
            self.run(&[at.clone(), f])
        };
        match (self.towards(x, false)?, self.towards(x, true)?) {
            (Some(i), Some(j)) if i == j => line(i, true),
            (Some(i), Some(j)) => {
                // Punktet må ligge på grafen: i biten som tar med delepunktet.
                let own = match line(i, true).or_else(|_| line(j, true)) {
                    Ok(own) => own,
                    // Et tall utenfor alle bitene (`x < 0; x > 0` i 0) er utenfor mengden.
                    Err(e) => {
                        let outside = (x == at).then(|| number(x)).flatten();
                        return Err(outside.map_or(e, |v| self.outside(v)));
                    }
                };
                let (left, right) = (line(i, false)?, line(j, false)?);
                if same_line(&left, &right) {
                    Ok(own)
                } else {
                    let value = number(x).map_or_else(
                        || setika_expr::to_text(x),
                        |v| setika_expr::to_text(&number_expr(v)),
                    );
                    Err(msg!("cas.tangentBreak", name = self.label, value = value))
                }
            }
            (Some(i), None) | (None, Some(i)) => line(i, true),
            (None, None) => {
                Err(number(x).map_or_else(|| unsupported(self.label), |v| self.outside(v)))
            }
        }
    }

    /// `Grense(f(x); x, a, side)`: biten som grenser til `a` fra siden, eller begge sidene.
    fn limit(&self) -> Result<Expr, Message> {
        let (rest, side) = match self.rest {
            [rest @ .., Expr::Text(t)] => (rest, Some(t.as_str())),
            rest => (rest, None),
        };
        let above = match side {
            Some("+") => Some(true),
            Some("-" | "−") => Some(false),
            Some(_) => return Err(msg!("cas.limitSide")),
            None => None,
        };
        let point = match rest {
            [a] => a,
            [Expr::Symbol(v), a] if v == self.var => a,
            [_, _, _] => return Err(msg!("cas.limitSide")),
            _ => return Err(unsupported(self.label)),
        };
        let one_side = |upper: bool| -> Result<Option<Expr>, Message> {
            let Some(i) = self.towards(point, upper)? else { return Ok(None) };
            cas::limit_side(&self.pieces[i].value, self.var, point, Some(upper))
                .map(Some)
                .map_err(|e| e.message())
        };
        match above {
            Some(upper) => one_side(upper)?.ok_or_else(|| msg!("cas.limitNoDomain")),
            None => {
                let (below, over) = (self.towards(point, false)?, self.towards(point, true)?);
                match (below, over) {
                    (Some(i), Some(j)) if i == j => {
                        cas::limit_side(&self.pieces[i].value, self.var, point, None)
                            .map_err(|e| e.message())
                    }
                    (Some(_), Some(_)) => {
                        let left = one_side(false)?.ok_or_else(|| msg!("cas.limitNoDomain"))?;
                        let right = one_side(true)?.ok_or_else(|| msg!("cas.limitNoDomain"))?;
                        let difference = Expr::binary(BinaryOp::Sub, left.clone(), right.clone());
                        let equal = left == right
                            || cas::simplify(&difference)
                                .is_ok_and(|d| number(&d).is_some_and(|v| v == 0.0));
                        if equal { Ok(left) } else { Err(msg!("cas.noLimit")) }
                    }
                    _ => Err(msg!("cas.limitNoDomain")),
                }
            }
        }
    }

    /// Biten som har punkter like ved `point` på siden (`upper`: over punktet).
    fn towards(&self, point: &Expr, upper: bool) -> Result<Option<usize>, Message> {
        let before = |a: &Expr, b: &Expr, equal_ok: bool| -> Result<bool, Message> {
            // Er a < b (eller a <= b)?
            let op = if equal_ok { RelOp::Le } else { RelOp::Lt };
            if let (Some(x), Some(y)) = (number(a), number(b)) {
                return Ok(if equal_ok { x <= y } else { x < y });
            }
            if a == b {
                return Ok(equal_ok);
            }
            cas::decide(&Expr::relation(op, a.clone(), b.clone()))
                .ok_or_else(|| unsupported(self.label))
        };
        let mut found = None;
        for (i, own) in self.bounds.iter().enumerate() {
            // Under: nedre grense < a og a <= øvre grense. Over: nedre grense <= a og a < øvre.
            let low_ok = match &own.lower {
                None => true,
                Some(l) => before(&l.value, point, upper)?,
            };
            let high_ok = match &own.upper {
                None => true,
                Some(u) => before(point, &u.value, !upper)?,
            };
            if low_ok && high_ok {
                found = Some(i);
            }
        }
        Ok(found)
    }
}

/// To linjer `y = …` er den samme når forskjellen mellom høyresidene forenkles til 0.
fn same_line(a: &Expr, b: &Expr) -> bool {
    if a == b {
        return true;
    }
    let (Expr::Equation { rhs: r1, .. }, Expr::Equation { rhs: r2, .. }) = (a, b) else {
        return false;
    };
    cas::simplify(&Expr::binary(BinaryOp::Sub, (**r1).clone(), (**r2).clone()))
        .is_ok_and(|d| number(&d).is_some_and(|v| v == 0.0))
}

fn number_expr(v: f64) -> Expr {
    super::number(v).unwrap_or_else(|_| Expr::int(0))
}
