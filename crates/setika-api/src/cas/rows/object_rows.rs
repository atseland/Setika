//! Objekter laget med verktøy i CAS: raden eier objektet, teksten er definisjonen. Omdøping av objekter
//! (`rename_rows`) og å ta imot nye objekter som rader (`adopt`).

use super::figure_answer::written;
use super::give_rows::typed_intersection;
use super::groups::{is_side, side_of, sides};
use super::references::{PLACEHOLDER, placeholders, rewrite};
use super::row::Row;
use crate::CasMode;
use setika_expr::commands::{self, Op};
use setika_expr::msg;
use setika_expr::{Expr, ParseContext, parse_with};
use setika_expr::{to_latex, to_text};
use setika_geo::Sliders;
use setika_geo::spreadsheet::Relocation;
use setika_geo::{Construction, GeoError, ObjectId, ObjectKind};
use std::collections::{BTreeMap, BTreeSet};

/// Verdien i `navn = verdi` eller `navn := verdi`.
pub(crate) fn value_of<'a>(expr: &'a Expr, name: &str) -> Option<&'a Expr> {
    match expr {
        Expr::Assign { name: n, params: None, .. } if n == name => expr.assigned_value(),
        Expr::Equation { lhs, rhs } if matches!(&**lhs, Expr::Symbol(n) if n == name) => Some(rhs),
        _ => None,
    }
}

/// Objektet slik det vises under en rad: `A = (1, 2)`, `c = Sirkel(A, B)`, som tekst og LaTeX.
pub(super) fn definition_text(
    c: &Construction,
    id: ObjectId,
) -> Result<(String, String), GeoError> {
    let name = c.get(id).map(|o| o.name.clone()).ok_or(GeoError::UnknownObject(id))?;
    let expr = c.definition_expr(id)?;
    let value = value_of(&expr, &name).unwrap_or(&expr);
    Ok((format!("{name} = {}", to_text(value)), format!("{name} = {}", to_latex(value))))
}

/// `name := value` slik en rad skriver det, så raden leses inn igjen som definisjonen av navnet
/// uansett hvor mange bokstaver det har (`trekant1 := Mangekant(A, B, C)`). En likning får navnet
/// med kolon (`f: y = 1`), og en funksjon står som `f(x) = …`.
fn row_input(name: &str, params: Option<Vec<String>>, value: &Expr) -> String {
    let functional = params.is_some();
    let text = to_text(&Expr::assign(name.to_owned(), params, value.clone()));
    let plain = format!("{} = ", to_text(&Expr::symbol(name)));
    match text.strip_prefix(&plain) {
        Some(rest) if !functional => format!("{} := {rest}", to_text(&Expr::symbol(name))),
        _ => text,
    }
}

/// Objektet skrevet som en rad som lager det igjen: `A := (1, 2)`, `c := Sirkel(A, B)`.
pub(super) fn object_row_input(c: &Construction, id: ObjectId) -> Result<String, GeoError> {
    written_row_input(c, id, &c.definition_expr(id)?)
}

/// Raden som viser objektet `id`, skrives med den nye definisjonen slik eleven skrev den i
/// Egenskaper (`expr`): en vinkel står som skrevet, ikke som den lagrede gradverdien (E118).
/// `true` når raden er endret.
pub(crate) fn write_definition(
    c: &Construction,
    rows: &mut [Row],
    id: ObjectId,
    expr: &Expr,
) -> bool {
    let Some(row) = rows.iter_mut().find(|r| r.graphics == Some(id)) else { return false };
    let Ok(text) = written_row_input(c, id, expr) else { return false };
    // Raden beholder `=` når eleven skrev den slik (E115).
    let name = c.get(id).map(|o| to_text(&Expr::symbol(o.name.clone()))).unwrap_or_default();
    let equals = row
        .input
        .trim_start()
        .strip_prefix(&name)
        .is_some_and(|rest| rest.trim_start().starts_with('='));
    row.input = match text.strip_prefix(&format!("{name} := ")) {
        Some(rest) if equals => format!("{name} = {rest}"),
        _ => text,
    };
    true
}

/// Bruker den nye definisjonen `expr` av objektet `id` et navn som først er definert i en rad under
/// raden som viser objektet, så raden selv ville gitt en feil (R-b)? Gir feilen, med navnet og raden
/// som definerer det. Et navn uttrykket selv binder (`Sum(k, k, 1, 3)` over `k := 5`), er ikke det.
pub(crate) fn defined_below(
    c: &Construction,
    rows: &[Row],
    id: ObjectId,
    expr: &Expr,
) -> Option<setika_expr::Message> {
    let (name, row, at) = first_below(c, rows, id, expr)?;
    let mut written = rows.to_vec();
    let fails = !write_definition(c, &mut written, id, expr)
        || super::graphics_source(&written, row, c).is_err();
    fails.then(|| msg!("cas.definedBelow", name = name, row = at))
}

/// Det første navnet i `expr` som er definert i en rad under raden som viser `id`, med de to
/// radene.
fn first_below(
    c: &Construction,
    rows: &[Row],
    id: ObjectId,
    expr: &Expr,
) -> Option<(String, usize, usize)> {
    let all = super::locals_after(rows, c);
    let own = rows.iter().position(|r| r.graphics == Some(id)).map(|at| at + 1);
    // En løsning nummer to har ikke egen rad; den står i raden som lager den.
    let row = own.or_else(|| all.defined_at(&c.get(id)?.name))?;
    super::surface::names_in(expr)
        .into_iter()
        .find_map(|n| all.defined_or_derived_at(&n).filter(|at| *at > row).map(|at| (n, row, at)))
}

/// Feilen når `missing`, et av navnene uten verdi i `expr`, er definert i en rad under (R-b).
pub(crate) fn missing_from_below(
    c: &Construction,
    id: ObjectId,
    missing: &[String],
) -> Option<setika_expr::Message> {
    let rows = crate::storage::document::rows(c);
    missing.iter().find_map(|name| {
        let (name, _, at) = first_below(c, &rows, id, &Expr::symbol(name.as_str()))?;
        Some(msg!("cas.definedBelow", name = name, row = at))
    })
}

/// [`object_row_input`] med definisjonen slik den er skrevet (`expr`).
pub(super) fn written_row_input(
    c: &Construction,
    id: ObjectId,
    expr: &Expr,
) -> Result<String, GeoError> {
    let name = c.get(id).map(|o| o.name.clone()).ok_or(GeoError::UnknownObject(id))?;
    Ok(match expr {
        Expr::Assign { name: n, params, pieces } if *n == name && pieces.len() == 1 => {
            row_input(&name, params.clone(), &pieces[0].value)
        }
        Expr::Assign { .. } => to_text(expr),
        Expr::Equation { lhs, rhs } if matches!(&**lhs, Expr::Symbol(n) if *n == name) => {
            row_input(&name, None, rhs)
        }
        // `2*x^2` for `f(x) := x^2`: funksjonen beholder variabelen.
        other => {
            let params = match c.definition_expr(id) {
                Ok(Expr::Assign { params, .. }) => params,
                _ => None,
            };
            row_input(&name, params, other)
        }
    })
}

/// Raden som viser objektet og definerer det gamle navnet `old`, skrevet med det nye `new`.
fn rename_shown(expr: &Expr, old: &str, new: &str) -> Option<String> {
    match expr {
        Expr::Assign { name, params, pieces } if name == old && pieces.len() == 1 => {
            Some(row_input(new, params.clone(), &pieces[0].value))
        }
        _ => value_of(expr, old).map(|value| row_input(new, None, value)),
    }
}

/// Etter at objektet `id` har fått nytt navn (`old` var det gamle): raden som eier det, definerer
/// det nye navnet, og de andre radene som bruker det gamle, bruker det nye. En parameter med
/// samme navn (`g(a) := a^2`) er ikke objektet og står. Teksten eleven skrev, beholdes når det
/// holder å bytte ordet; ellers skrives raden ut på nytt. `true` når en rad er endret.
pub(crate) fn rename_rows(c: &Construction, rows: &mut [Row], id: ObjectId, old: &str) -> bool {
    let Some((new, kind)) = c.get(id).map(|o| (o.name.clone(), o.kind)) else { return false };
    let mut changed = false;
    // Radene leses som CAS-raden leser dem, med `$n` (M8). Det gamle navnet er av samme slag som
    // objektet, så `f(3)` og `P(0.5)` på en kurve er kall og `x(A)` en koordinat (G4).
    let read = |text: &str| -> Option<Expr> {
        let mut ctx: ParseContext = c.parse_context();
        setika_geo::register(&mut ctx, old, kind);
        let source = with_placeholders(text, &mut ctx);
        parse_with(&source, &ctx).ok()
    };
    let count = rows.len();
    for row in rows.iter_mut() {
        let Some(expr) = read(&row.input) else { continue };
        let owner = row.graphics == Some(id);
        let mut renamed = expr.clone();
        if Construction::rename_in(&mut renamed, old, &new).is_err() {
            continue;
        }
        if owner {
            match &mut renamed {
                Expr::Assign { name, .. } if name == old => *name = new.clone(),
                Expr::Equation { lhs, .. } if matches!(&**lhs, Expr::Symbol(n) if n == old) => {
                    **lhs = Expr::Symbol(new.clone());
                }
                // En rad uten navn (`Mangekant(A, B, C)`) får navnet eleven ga, foran, når det
                // ellers står det samme. `Nullpunkt(f)` lager alle løsningene og står som før.
                Expr::Assign { .. } | Expr::Equation { .. } => {}
                _ => {
                    let named = object_row_input(c, id).ok().filter(|text| {
                        c.parse(text).is_ok_and(|e| e.assigned_value() == Some(&expr))
                    });
                    if let Some(text) = named {
                        row.input = text;
                        changed = true;
                    }
                    continue;
                }
            }
        }
        if renamed == expr {
            continue;
        }
        let words = crate::commands_help::rename_words(&row.input, &[(old.into(), new.clone())]);
        row.input = if read(&words).is_some_and(|e| e == renamed) {
            words
        } else if let Some(text) = owner.then(|| rename_shown(&expr, old, &new)).flatten() {
            text
        } else {
            write_text(&renamed, count)
        };
        changed = true;
    }
    changed
}

/// Teksten med plassholdere for `$n`, som navn i `ctx`.
fn with_placeholders(text: &str, ctx: &mut ParseContext) -> String {
    let (source, refs) = placeholders(text);
    for n in refs {
        ctx.define_variable(format!("{PLACEHOLDER}_{n}"));
    }
    source
}

/// Uttrykket som radtekst, med `$n` for plassholderne ([`with_placeholders`]). `count` er antallet
/// rader.
fn write_text(expr: &Expr, count: usize) -> String {
    let mut text = to_text(expr);
    // Høyeste nummer først, så `Zref_1` ikke treffer begynnelsen av `Zref_12`.
    for n in (1..=count).rev() {
        text = text.replace(&format!("{PLACEHOLDER}_{n}"), &format!("${n}"));
    }
    text
}

/// Etter at celler i regnearket er flyttet: radene som viser til dem, viser til den nye plassen,
/// så teksten sier det raden regner med. Et navn en rad definerer (`B2 := 3`), er ikke cellen.
/// Teksten eleven skrev, beholdes når det holder å bytte adressene.
pub(crate) fn relocate_rows(c: &Construction, rows: &mut [Row], to: Relocation) {
    let defined = defined_names(rows);
    let count = rows.len();
    let figure = std::sync::Arc::new(c.parse_context());
    for row in rows.iter_mut() {
        let read = |text: &str| {
            let mut ctx = ParseContext::over(figure.clone());
            let source = with_placeholders(text, &mut ctx);
            c.parse_over(&std::sync::Arc::new(ctx), &source).ok()
        };
        let Some(expr) = read(&row.input) else { continue };
        let Some((moved, names)) = c.relocated(&expr, to, &defined) else { continue };
        let words = crate::commands_help::rename_words(&row.input, &names);
        row.input = match read(&words) {
            Some(read) if read == moved => words,
            _ => write_text(&moved, count),
        };
    }
}

/// Navnet rad `row` (fra 1) definerer, lest slik raden selv leses (`parse_row`, `locals::defines`):
/// med `$n`, og med navnene radene over gir. `A == (1, 2)` (en sjekk), `n = 5` med Løs og
/// `A = (5, 5)` eller `f(x) = 4` der navnet alt er definert over (Q13, H2) definerer ingenting.
/// `m: y = 3x` gir alltid navnet, også når det er tatt (raden er da nektet, `name_taken`).
pub(super) fn row_defines(
    c: &Construction,
    rows: &[Row],
    row: usize,
    above: Option<&super::Above>,
) -> Option<String> {
    let saved = rows.get(row.wrapping_sub(1))?;
    let locals = super::locals_for(above, rows, row, c, &saved.input);
    let (expr, _) = super::parse_row(saved, row, c, &locals).ok()?;
    super::locals::defines(&saved.input, saved.mode, &expr)
        .map(|(name, _)| name.to_owned())
        .or_else(|| labelled(&saved.input))
}

/// Navnet foran likningen i `m: y = 3x`.
fn labelled(input: &str) -> Option<String> {
    let name = input.split_once(':').filter(|(_, rest)| !rest.starts_with('='))?.0.trim();
    let labels = matches!(setika_expr::parse(input), Ok(Expr::Assign { name: n, .. }) if n == name);
    labels.then(|| name.to_owned())
}

/// Et navn eleven skriver, går foran et automatisk navn (D363). Definerer rad `row` (fra 1) et navn
/// et objekt har fått av motoren (`(1, 2)` ga `A`, og eleven skriver `A := (5, 5)`), får objektet
/// neste ledige navn, og radene som viste til det, følger med ([`rename_rows`]). Raden som eier
/// objektet, står uten navn som før, og en rad som selv definerer navnet, er ikke objektets. Et navn
/// eleven har skrevet eller gitt, viker ikke. `above` er det som er husket om radene over. `true`
/// når et objekt fikk nytt navn.
pub(crate) fn give_way(
    c: &mut Construction,
    rows: &mut [Row],
    row: usize,
    above: Option<&super::Above>,
) -> Result<bool, GeoError> {
    let Some(name) = row_defines(c, rows, row, above) else {
        return Ok(false);
    };
    let Some(id) = c
        .find(&name)
        .and_then(|id| c.get(id))
        .filter(|o| o.auto_named() && rows[row - 1].graphics != Some(o.id))
        .map(|o| o.id)
    else {
        return Ok(false);
    };
    if side_in_use(c, rows, row, id, &name) {
        return Ok(false);
    }
    // Radene som nevner navnet eller har `$n`, leses slik de selv leses (`row_defines`), før byttet:
    // en sjekk `A == (1, 2)` definerer ikke `A` og følger objektet, og `B := $1` holder av `B`. De
    // andre leses bare som tekst, så en stor fil ikke tolkes rad for rad.
    let defines: Vec<Option<String>> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| match i + 1 {
            n if n == row => Some(name.clone()),
            n if r.input.contains('$') || r.input.contains(name.as_str()) => {
                row_defines(c, rows, n, None)
            }
            _ => defined_name(&r.input),
        })
        .collect();
    let mut taken = names_in_rows(rows);
    taken.extend(defines.iter().flatten().cloned());
    let new = c.next_name(id, &sides(c, rows), &taken)?;
    // Teksten står i raden som eier objektet uten navn, og i de andre radene som definerer navnet
    // selv. Raden et verktøy skrev (`A := (1, 1)`), følger objektet som ved «Gi nytt navn».
    let kept: Vec<(usize, String)> = rows
        .iter()
        .zip(&defines)
        .enumerate()
        .filter(|(_, (r, own))| match own {
            None => r.graphics == Some(id),
            Some(own) => *own == name && r.graphics != Some(id),
        })
        .map(|(i, (r, _))| (i, r.input.clone()))
        .collect();
    c.rename_automatic(id, &new)?;
    rename_rows(c, rows, id, &name);
    for (i, input) in kept {
        rows[i].input = input;
    }
    Ok(true)
}

/// Er `id` siden i en mangekant, og bruker en annen rad enn `row` navnet på den? Siden står ikke i
/// noen rad, så en rad som skifter fra `a + 1` til `a_1 + 1`, ville endret seg uten at eleven ser
/// hvorfor. Navnet viker da ikke, og raden får en feil som sier hvor det kommer fra (#275).
fn side_in_use(c: &Construction, rows: &[Row], row: usize, id: ObjectId, name: &str) -> bool {
    is_side(c, rows, id)
        && rows.iter().enumerate().any(|(i, r)| i + 1 != row && mentioned(&r.input).contains(name))
}

/// Rad `row` (fra 1) er skrevet av eleven: definerer den navnet objektet den viser har, er navnet
/// elevens og viker ikke lenger (D363).
pub(crate) fn mark_written(
    c: &mut Construction,
    rows: &[Row],
    row: usize,
    above: Option<&super::Above>,
) -> Result<(), GeoError> {
    let Some(id) = rows.get(row.wrapping_sub(1)).and_then(|r| r.graphics) else { return Ok(()) };
    match (row_defines(c, rows, row, above), c.get(id)) {
        (Some(name), Some(object)) if object.name == name => c.mark_written(id),
        _ => Ok(()),
    }
}

/// Rad `row` (fra 1) er skrevet om fra `before` og nevner ikke navnet objektet har: raden gir fra
/// seg navnet (#11). Kan objektet ikke tegnes nå (`A := (3, 3)` eller `(1, 2)` skrevet om til `1`),
/// går det, som om raden var ny; ellers ville radene under regnet med et navn ingen rad definerer.
/// Var navnet skrevet av eleven i raden (`A := (3, 3)` til `(3, 3)`), er det motorens igjen og viker
/// (D363); definerer en annen rad navnet, får objektet et nytt ledig navn med en gang, så den raden
/// får objektet sitt igjen. Teksten i radene står: de som nevner navnet, viser til raden som
/// definerer det. Står objektet igjen fordi noe bygger på det, er det skjult. `true` når noe er
/// endret. `companions` er det raden laget i tillegg, funnet før omskrivingen: da finnes
/// kallet de hører til, ennå (S44 R3).
pub(crate) fn give_up_name(
    c: &mut Construction,
    rows: &mut [Row],
    row: usize,
    before: &[Row],
    companions: &[ObjectId],
) -> Result<bool, GeoError> {
    if before.get(row - 1).is_none_or(|b| b.is_marker() || b.input == rows[row - 1].input) {
        return Ok(false);
    }
    let Some((id, name)) = rows[row - 1].object(c).map(|o| (o.id, o.name.clone())) else {
        return Ok(false);
    };
    if row_defines(c, rows, row, None).as_ref() == Some(&name) {
        return Ok(false);
    }
    // Raden gir ikke objektet lenger: et tall, eller et svar objektet ikke kan få fordi noe bygger
    // på det (et punkt som blir `1`). Det siste er motsatt av når `sync_rewritten` viser objektet
    // igjen: motoren har skjult det, raden mangler ingen navn, og teksten gir ikke objektet. En
    // rad som venter på et navn eller gir en feil, beholder objektet til den er rettet.
    let unusable = || {
        rows[row - 1].hidden_by_engine
            && super::row_sliders::undefined_in(&mut c.clone(), rows, row, None).is_empty()
            && !super::sync::builds(c, rows, row, id)
    };
    let hidden = !c.get(id).is_some_and(super::sync::drawable) || unusable();
    if hidden {
        let others: Vec<ObjectId> = companions.iter().copied().filter(|&o| o != id).collect();
        super::sync::drop_companions(c, rows, &others, &[id]);
        super::sync::withdraw(c, rows, id)?;
        if c.get(id).is_none() {
            rows[row - 1].graphics = None;
            return Ok(true);
        }
        // Bygger noe på objektet, står det skjult. Raden som definerer navnet, tar det over;
        // ellers holder raden det skjult, så det står der det stod når fila åpnes igjen.
        rows[row - 1].graphics = None;
        super::sync::rehome(c, rows, id, None);
        if rows.iter().any(|r| r.graphics == Some(id)) {
            rows[row - 1].hidden_by_engine = false;
            return Ok(true);
        }
        rows[row - 1].graphics = Some(id);
    }
    if c.get(id).is_some_and(setika_geo::GeoObject::auto_named)
        || row_defines(c, before, row, None).as_ref() != Some(&name)
    {
        return Ok(hidden);
    }
    c.mark_automatic(id)?;
    // Bare en rad som definerer navnet slik den tolkes, tar det: `A = (5, 5)` under `A` er en
    // påstand, og `x(A)` viser fortsatt til objektet.
    let claimed = (1..=rows.len()).any(|k| {
        k != row
            && defined_name(&rows[k - 1].input).as_ref() == Some(&name)
            && row_defines(c, rows, k, None).as_ref() == Some(&name)
    });
    if claimed {
        let taken = names_in_rows(rows);
        c.rename_automatic(id, &c.next_name(id, &sides(c, rows), &taken)?)?;
    }
    Ok(true)
}

/// Et fritt punkt i planet eller i rommet (`(1, 2, 3)`, laget med punktverktøyet i 3D).
fn is_free_point(c: &Construction, id: ObjectId) -> bool {
    c.get(id).is_some_and(|o| o.definition.free_point().is_some()) || c.is_free_point3(id)
}

/// De frie punktene objektet er laget av.
pub(super) fn free_points_of(c: &Construction, id: ObjectId) -> Vec<ObjectId> {
    let parents = c.get(id).map(|o| o.parents().to_vec()).unwrap_or_default();
    parents.into_iter().filter(|p| is_free_point(c, *p)).collect()
}

/// Navnene radene gir en verdi (`A = (1, 2)`, `a := 3`, `f(x) := …`). Et verktøy i CAS gir ikke
/// nye objekter disse navnene, så en rad lenger ned ikke viser til to ting med samme navn.
/// `f'` holdes ikke av når radene også definerer `f`: `f'(x) = 0` er da en likning, og grafen
/// `f'(x)` skal hete `f'` (D335).
pub(crate) fn defined_names(rows: &[Row]) -> BTreeSet<String> {
    let names: BTreeSet<String> = rows.iter().filter_map(|r| defined_name(&r.input)).collect();
    let derived = |n: &String| {
        let base = n.trim_end_matches('\'');
        base.len() < n.len() && names.contains(base)
    };
    names.iter().filter(|n| !derived(n)).cloned().collect()
}

/// Navnene radene definerer eller nevner. Et objekt som må gi fra seg navnet, får ikke et av disse:
/// radene som viser til det, skrives om, og `Avstand(A, B)` der B mangler, ble ellers
/// `Avstand(B, B)` med svaret 0 når `A` ble til `B`.
pub(super) fn names_in_rows(rows: &[Row]) -> BTreeSet<String> {
    let mut names = defined_names(rows);
    names.extend(rows.iter().flat_map(|r| mentioned(&r.input)));
    names
}

/// Som [`names_in_rows`], men bare med navnene i radene som viser til `old` og dermed skrives om.
pub(super) fn names_beside(rows: &[Row], old: &str) -> BTreeSet<String> {
    let mut names = defined_names(rows);
    names.extend(rows.iter().map(|r| mentioned(&r.input)).filter(|m| m.contains(old)).flatten());
    names
}

fn mentioned(input: &str) -> BTreeSet<String> {
    // `$1 + 2B` leses med plassholdere for radene, så `B` er et navn og ikke `2B`.
    match setika_expr::parse(&placeholders(input).0) {
        Ok(expr) => super::surface::names_in(&expr),
        // En rad under arbeid: hvert ord i teksten kan være et navn.
        Err(_) => {
            let word = |c: char| c.is_alphanumeric() || c == '_' || c == '\'';
            input.split(|c| !word(c)).filter(|w| !w.is_empty()).map(str::to_owned).collect()
        }
    }
}

/// Navnet én rad gir en verdi. Svaret hviler bare på teksten, så det huskes per tekst: hver
/// forespørsel spør for alle radene, og en stor fil tolket ellers tusenvis av rader hver gang
/// (E10).
pub(crate) fn defined_name(input: &str) -> Option<String> {
    use std::cell::RefCell;
    use std::collections::HashMap;
    thread_local! {
        static NAMES: RefCell<HashMap<String, Option<String>>> = RefCell::default();
    }
    const MAX: usize = 50_000;
    if let Some(name) = NAMES.with_borrow(|names| names.get(input).cloned()) {
        return name;
    }
    // Også en rad som ikke kan tolkes, huskes.
    let name = setika_expr::parse(input).ok().and_then(|e| match e {
        Expr::Assign { name, .. } => Some(name),
        Expr::Equation { lhs, .. } => match *lhs {
            Expr::Symbol(name) => Some(name),
            _ => None,
        },
        _ => None,
    });
    NAMES.with_borrow_mut(|names| {
        if names.len() >= MAX {
            names.clear();
        }
        names.insert(input.to_owned(), name.clone());
    });
    name
}

/// Objektene et verktøy har laget i CAS. Hovedobjektet (det første som ikke er et nytt fritt
/// punkt, ellers punktet) blir en ny rad som viser det. Nye frie punkter rundes av etter
/// `units_per_px`, så raden kan skrive dem. Andre objekter verktøyet laget i tillegg (sidene i en
/// mangekant), fjernes, siden ingen rad viser dem. Gir objektene som står igjen.
/// Et punkt på et objekt fra verktøyet (`PunktPå(c, 0.9292401586969873)`) får så få desimaler i
/// parameteren at det flytter seg mindre enn `tolerance`, så raden kan leses og objektet står der
/// raden sier (V6). Ellers står det som det er. På en implisitt kurve er tallene stedet punktet
/// hentes fra (`PunktPå(c, x, y)`), og de avrundes sammen (E88).
fn round_parameter(c: &mut Construction, id: ObjectId, tolerance: f64) {
    let point_on = |name: &str| {
        commands::named(name).any(|r| matches!(r.op, Op::Construction { tag: "PointOnObject", .. }))
    };
    let Some(object) = c.get(id) else { return };
    let setika_geo::GeoValue::Point(at) = object.value else { return };
    let Ok(expr) = c.definition_expr(id) else { return };
    let Some(Expr::Call { name, args }) = value_of(&expr, &object.name).cloned() else { return };
    let [path, parameters @ ..] = args.as_slice() else { return };
    if !matches!(parameters.len(), 1 | 2) || !point_on(&name) {
        return;
    }
    // En vinkel i gradmodus står med `°` (`PunktPå(c, 53.13°)`) og rundes av i grader (E114).
    let Some(values) = parameters.iter().map(in_degrees).collect::<Option<Vec<_>>>() else {
        return;
    };
    for digits in 0..=12 {
        let scale = 10f64.powi(digits);
        let Some(rounded) = values
            .iter()
            .map(|&(t, degrees)| {
                let v = (t * scale).round() / scale + 0.0;
                let number = written(v.abs())?;
                let number = if degrees {
                    Expr::unary(setika_expr::UnaryOp::Degree, number)
                } else {
                    number
                };
                Some(if v < 0.0 { Expr::negate(number) } else { number })
            })
            .collect::<Option<Vec<_>>>()
        else {
            continue;
        };
        if parameters == rounded.as_slice() {
            return;
        }
        let call = Expr::call(name.clone(), [vec![path.clone()], rounded].concat());
        let near = c.transaction(|c| {
            c.edit_input(id, call)?;
            match c.get(id).map(|o| &o.value) {
                Some(setika_geo::GeoValue::Point(p))
                    if (p.x - at.x).hypot(p.y - at.y) < tolerance =>
                {
                    Ok(())
                }
                _ => Err(GeoError::Symbolic(msg!("row.noObject"))),
            }
        });
        if near.is_ok() {
            return;
        }
    }
}

/// Et skrevet tall og om det står i grader: `30°` og `-(30°)` gir 30 og −30 i grader.
fn in_degrees(expr: &Expr) -> Option<(f64, bool)> {
    use setika_expr::UnaryOp::{Degree, Neg};
    match expr {
        Expr::Unary { op: Degree, expr } => Some((eval_number(expr)?, true)),
        Expr::Unary { op: Neg, expr } => in_degrees(expr).map(|(v, degrees)| (-v, degrees)),
        other => Some((eval_number(other)?, false)),
    }
}

fn eval_number(expr: &Expr) -> Option<f64> {
    setika_expr::eval_f64(expr, &setika_expr::EmptyEnv).ok()
}

/// Det raden `input` til objektet `id` lager når den skrives inn, utenom objektet selv: typen og
/// verdien til hvert av de andre objektene. Prøves og rulles tilbake; ingenting endres.
fn made_by_text(c: &mut Construction, id: ObjectId, input: &str) -> Vec<(ObjectKind, String)> {
    // Konstruksjonen leser navn som `t'` som navn, ikke som en derivert.
    let Ok(expr) = c.parse(input) else { return Vec::new() };
    // Navnet har objektet fra før, så teksten prøves med et ledig navn.
    let value = match (expr, c.get(id).map(|o| o.kind)) {
        (Expr::Assign { params: None, pieces, .. }, Some(kind)) => {
            Expr::Assign { name: c.free_name(kind, &BTreeSet::new()), params: None, pieces }
        }
        (expr, _) => expr.assigned_value().cloned().unwrap_or(expr),
    };
    let mut made = Vec::new();
    let before: BTreeSet<ObjectId> = c.objects().map(|o| o.id).collect();
    let _ = c.transaction(|c| {
        let ids = c.input_with(value, Sliders::Reject)?;
        made = c
            .objects()
            .filter(|o| !before.contains(&o.id) && ids.first() != Some(&o.id))
            .map(|o| (o.kind, format!("{:?}", o.value)))
            .collect();
        Err::<(), _>(GeoError::Symbolic(msg!("row.noObject")))
    });
    made
}

/// Er `created[i]` et punkt et senere objekt fra samme handling bygger på?
fn part_of_later(c: &Construction, created: &[ObjectId], i: usize) -> bool {
    let id = created[i];
    c.get(id).is_some_and(|o| o.kind == ObjectKind::Point && !o.definition.is_point_on_object())
        && !is_free_point(c, id)
        && built_on_later(c, created, i)
}

/// Bygger et senere objekt verktøyet laget, på objekt nr. `i`?
fn built_on_later(c: &Construction, created: &[ObjectId], i: usize) -> bool {
    let id = created[i];
    created[i + 1..].iter().filter_map(|l| c.get(*l)).any(|l| l.parents().contains(&id))
}

/// Et punkt på et objekt som et senere objekt bygger på (punktet på grafen under tangenten,
/// D344): det kan ikke skrives inn i raden (`PunktPå` er ikke et argument), så det får sin egen
/// rad over raden til objektet.
fn own_row_part(c: &Construction, created: &[ObjectId], i: usize) -> bool {
    c.get(created[i]).is_some_and(|o| o.definition.is_point_on_object())
        && built_on_later(c, created, i)
}

/// Punktene `main` er bygget på, og som bare er en del av det (endepunktet til et linjestykke med
/// fast lengde), settes inn i definisjonen: `LinjestykkeMedLengde(A, 3)`. Raden kan da
/// skrives uten dem, og de kan slettes uten å ta `main` med seg (M7).
fn inline_parts(
    c: &mut Construction,
    main: ObjectId,
    created: &[ObjectId],
) -> Result<(), GeoError> {
    let parts: BTreeMap<String, Expr> = created
        .iter()
        .enumerate()
        .filter(|(i, _)| part_of_later(c, created, *i))
        .filter(|(_, id)| c.get(main).is_some_and(|o| o.parents().contains(id)))
        .filter_map(|(_, id)| {
            let name = c.get(*id)?.name.clone();
            let expr = c.definition_expr(*id).ok()?;
            let value = value_of(&expr, &name).unwrap_or(&expr).clone();
            Some((name, value))
        })
        .collect();
    if parts.is_empty() {
        return Ok(());
    }
    let expr = c.definition_expr(main)?;
    let inlined = rewrite(&expr, &|e| match e {
        Expr::Symbol(name) => parts.get(name).cloned(),
        _ => None,
    });
    c.edit_input(main, inlined)
}

/// Verktøyet ga alle løsningene av et kall (`Skjæring(c, f, 1)` og `Skjæring(c, f, 2)`): raden
/// skrives uten indeksen (`E := Skjæring(c, f)`), så den lager og eier alle (M3). Også når et søk
/// på hele grafen fant bare én. `None` når `main` er én av flere løsninger teksten ville gitt.
fn all_solutions_row(c: &mut Construction, main: ObjectId, created: &[ObjectId]) -> Option<String> {
    let object = c.get(main)?;
    let (name, kind) = (object.name.clone(), object.kind);
    let expr = c.definition_expr(main).ok()?;
    let Expr::Call { name: command, args } = value_of(&expr, &name)? else { return None };
    let (Expr::Number(_), rest) = args.split_last()? else { return None };
    let solutions = 1 + created.iter().filter(|id| **id != main).filter(|id| {
        let Some(object) = c.get(**id) else { return false };
        let Ok(other) = c.definition_expr(**id) else { return false };
        matches!(value_of(&other, &object.name),
            Some(Expr::Call { name: n, args: a })
                if n == command && matches!(a.split_last(), Some((Expr::Number(_), r)) if r == rest))
    }).count();
    // Skjæringen med en graf lagres som `GrafSkjæring`; eleven skriver `Skjæring`. Står fra og til
    // etter nummeret, er punktet det ene eleven klikket på.
    let typed = typed_intersection(command).filter(|_| rest.len() == 2);
    if solutions == 1 && typed.is_none() {
        return None;
    }
    let call = Expr::call(typed.unwrap_or(command), rest.to_vec());
    let text = row_input(&name, None, &call);
    let made = made_by_text(c, main, &text).into_iter().filter(|(k, _)| *k == kind).count();
    // Faller to løsninger sammen (en tangent), lager teksten bare den ene.
    (made < solutions).then_some(text)
}

pub(crate) fn adopt(
    c: &mut Construction,
    rows: &mut Vec<Row>,
    created: &[ObjectId],
    units_per_px: f64,
    keep_all: bool,
) -> Result<Vec<ObjectId>, GeoError> {
    // Et punkt verktøyet laget som et senere objekt bygger på (endepunktet til et linjestykke med
    // fast lengde), er en del av det objektet, ikke raden (M7).
    let main = created
        .iter()
        .enumerate()
        .find(|(i, id)| {
            !is_free_point(c, **id)
                && !part_of_later(c, created, *i)
                && !own_row_part(c, created, *i)
        })
        .map(|(_, id)| *id)
        .or(created.last().copied());
    let Some(main) = main else { return Ok(Vec::new()) };
    let round = |v: f64| crate::format::pixel_coordinate(v, units_per_px);
    let near = 0.5 / 10f64.powi(crate::format::pixel_decimals(units_per_px).into());
    for &id in created {
        if let Some([x, y]) = c.get(id).and_then(|o| o.definition.free_point()) {
            c.drag_point(id, round(x), round(y))?;
        }
    }
    round_parameter(c, main, near);
    let parts: Vec<ObjectId> = (0..created.len())
        .filter(|&i| created[i] != main && own_row_part(c, created, i))
        .map(|i| created[i])
        .collect();
    let mut part_rows = Vec::new();
    for &id in &parts {
        round_parameter(c, id, near);
        part_rows.push(Row {
            input: object_row_input(c, id)?,
            mode: CasMode::Exact,
            graphics: Some(id),
            interpretation: None,
            flipped: false,
            long_exact: false,
            kept_from: None,
            included: None,
            hidden_by_engine: false,
            hidden_companions: Vec::new(),
            refused: false,
            sliders: Vec::new(),
        });
    }
    inline_parts(c, main, created)?;
    let input =
        all_solutions_row(c, main, created).map_or_else(|| object_row_input(c, main), Ok)?;
    // Raden skal lage det samme som teksten: det verktøyet laget i tillegg, står bare når teksten
    // også lager det (sidene i en mangekant, hjørnene til en regulær mangekant og et bilde).
    // Med `keep_all` (et eget verktøy) står resten også, og får egne rader etterpå.
    let mut also = made_by_text(c, main, &input);
    let mut kept = Vec::new();
    for &id in created {
        let Some(object) = c.get(id) else { continue };
        let free = is_free_point(c, id);
        let key = (object.kind, format!("{:?}", object.value));
        // Sidene verktøyet tegnet, er de teksten lager; teksten ser dem som tegnet fra før.
        if free || id == main || parts.contains(&id) || side_of(c, rows, id) == Some(main) {
            kept.push(id);
        } else if let Some(i) = also.iter().position(|k| *k == key) {
            also.swap_remove(i);
            kept.push(id);
        } else if keep_all {
            kept.push(id);
        } else {
            c.delete(id)?;
        }
    }
    rows.extend(part_rows);
    rows.push(Row {
        input,
        mode: CasMode::Exact,
        graphics: Some(main),
        interpretation: None,
        flipped: false,
        long_exact: false,
        kept_from: None,
        included: None,
        hidden_by_engine: false,
        hidden_companions: Vec::new(),
        refused: false,
        sliders: Vec::new(),
    });
    Ok(kept)
}
