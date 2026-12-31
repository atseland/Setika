//! Det en rad ser av radene over seg: navnene de definerer og eier (`Locals`), og avgjørelsen av hva en
//! rad definerer for radene under. Eier ikke lesingen av en enkelt rad (`reading`, `parse`).

use super::groups::Groups;
use super::parse::parse_row;
use super::row::Row;
use crate::CasMode;
use crate::cas::engine::{self};
use crate::cas::sequences;
use setika_expr::Message;
use setika_expr::commands::{self};
use setika_expr::{Expr, ParseContext, is_builtin_function};
use setika_geo::Construction;
use std::collections::{HashMap, HashSet};

/// Det en rad ser av radene over seg (R-b, brukerens valg 2026-12-09, Q10): navnene de definerer,
/// raden som definerte hvert navn først (R-a), og hvilke objekter som hører til raden selv eller
/// radene under, så et navn som bare er definert lenger ned, er et fritt symbol. Én eier for
/// «hva er definert over raden»: svaret (`compute`), objektet (`graphics_source`) og lesingen av
/// `a = 5` spør her.
#[derive(Debug, Clone, Default)]
pub(crate) struct Locals {
    /// Navnene radene definerer, med om de er funksjoner.
    names: HashMap<String, bool>,
    /// Raden (fra 1) som først definerer navnet: teksten, eller objektet raden viser.
    defined_in: HashMap<String, usize>,
    /// Navn som følger er delt over flere rader (`a(1) := 1`, `a(n) := …`): én definisjon (R-d).
    sequences: HashSet<String>,
    /// Navnene på objektene raden selv og radene under eier; de er ikke definert over raden.
    below: HashSet<String>,
    /// Navnene på objektene hver rad eier, i radens rekkefølge.
    pub(super) owned: std::sync::Arc<Vec<Vec<String>>>,
    /// Navnene i konstruksjonen ([`Construction::parse_context`]), bygget én gang i
    /// [`Locals::start`].
    pub(super) figure: std::sync::Arc<ParseContext>,
    /// Det en rad tolkes med: `figure` under og `names` over, lagt til etter hvert som radene
    /// gjennomgås.
    pub(super) context: ParseContext,
    /// Radene (fra 1) der `$n` er et punkt eller en vektor ([`shape`]).
    shapes: HashMap<usize, Holds>,
}

impl Locals {
    /// Gir `other` en rad det samme å se? Alt utenom hvilke objekter radene eier: rader under
    /// som ikke eier noe, teller ikke.
    pub(super) fn sees_the_same(&self, other: &Locals) -> bool {
        self.names == other.names
            && self.defined_in == other.defined_in
            && self.sequences == other.sequences
            && self.below == other.below
            && self.figure == other.figure
            && self.context == other.context
            && self.shapes == other.shapes
    }

    /// Som [`Locals::sees_the_same`], men uten om navnene holder et uttrykk (`context`): etter
    /// en rettet gjetning er det bare den som er ulik (`Above`).
    pub(super) fn defines_the_same(&self, other: &Locals) -> bool {
        self.names == other.names
            && self.defined_in == other.defined_in
            && self.sequences == other.sequences
            && self.below == other.below
            && self.figure == other.figure
    }

    /// Navnene radene definerer som ikke er funksjoner.
    pub(super) fn variables(&self) -> impl Iterator<Item = &str> {
        self.names.iter().filter(|(_, function)| !**function).map(|(name, _)| name.as_str())
    }

    /// Navnene raden leses med.
    pub(crate) fn context(&self) -> &ParseContext {
        &self.context
    }

    /// Det en første rad ser: ingenting er definert, og alle objekter radene eier, er under.
    pub(crate) fn start(rows: &[Row], c: &Construction) -> Locals {
        Locals::start_with(rows, c, &Groups::new(c, rows))
    }

    /// Som [`Locals::start`], med oppslaget for radene bygget fra før.
    pub(crate) fn start_with(rows: &[Row], c: &Construction, groups: &Groups) -> Locals {
        let owned: Vec<Vec<String>> = rows
            .iter()
            .map(|r| {
                let Some(id) = r.object(c).map(|o| o.id) else { return Vec::new() };
                std::iter::once(id)
                    .chain(groups.of(id))
                    .filter_map(|id| Some(c.get(id)?.name.clone()))
                    .collect()
            })
            .collect();
        let below: std::collections::BTreeSet<String> = owned.iter().flatten().cloned().collect();
        let (figure, context) = c.row_contexts(&below);
        let below = below.into_iter().collect();
        Locals { below, owned: std::sync::Arc::new(owned), figure, context, ..Locals::default() }
    }

    pub(crate) fn contains_key(&self, name: &str) -> bool {
        self.names.contains_key(name)
    }

    pub(crate) fn get(&self, name: &str) -> Option<&bool> {
        self.names.get(name)
    }

    /// Raden (fra 1) som først definerer `name`, eller viser objektet med navnet.
    pub(crate) fn defined_at(&self, name: &str) -> Option<usize> {
        self.defined_in.get(name).copied()
    }

    /// Raden som definerer `name`, eller for `f'` og `f''` raden som definerer funksjonen `f`: den
    /// deriverte er definert sammen med `f` (D335), så `f'(x) = 0` er en likning og
    /// `f'(x) := …` en ny definisjon av et navn som er tatt, med mindre den er `Derivert(f)`.
    pub(crate) fn defined_or_derived_at(&self, name: &str) -> Option<usize> {
        self.defined_at(name).or_else(|| {
            self.is_derived(name).then(|| self.defined_at(name.trim_end_matches('\''))).flatten()
        })
    }

    /// Er `name` et `f'` (eller `f''`) der `f` er en funksjon radene definerer (D335)?
    pub(crate) fn is_derived(&self, name: &str) -> bool {
        let base = name.trim_end_matches('\'');
        base.len() < name.len() && self.get(base) == Some(&true)
    }

    /// Hører objektet `name` til raden selv eller en rad under? Da er navnet ikke definert over.
    pub(crate) fn is_below(&self, name: &str) -> bool {
        self.below.contains(name)
    }

    /// Er `name` den deriverte `f'` av en funksjon `f` som hører til en rad under (D335)? Et `P'` en
    /// rad over har definert, er et eget navn.
    pub(super) fn is_derivative_of_below(&self, name: &str) -> bool {
        let base = name.trim_end_matches('\'');
        base.len() < name.len() && !self.contains_key(name) && self.is_below(base)
    }

    /// Navnene på objektene rad `row` (fra 1) eier.
    pub(super) fn owned_by(&self, row: usize) -> &[String] {
        self.owned.get(row.wrapping_sub(1)).map_or(&[], Vec::as_slice)
    }

    /// Raden `saved` (rad `row`) definerer et navn som alt er definert over (R-a): navnet og raden
    /// som definerer det. En følge delt over flere rader er én definisjon (R-d).
    pub(super) fn redefinition(&self, saved: &Row, expr: &Expr) -> Option<(String, usize)> {
        let (name, function) = defines(&saved.input, saved.mode, expr)?;
        // `f'` er alltid den deriverte av funksjonen `f` (D335): har en rad over definert `f'`
        // selv, kan ikke `f` bli en funksjon, ellers ville `f'` vært to ting.
        if function && let Some(taken) = self.derivative_defined(name) {
            return Some(taken);
        }
        // `f'(x) := Derivert(f)` (verktøyet Derivert) definerer den deriverte, slik navnet sier.
        let derivative = expr.assigned_value().and_then(setika_geo::symbolic::derivative_form);
        let at = match derivative {
            Some((derived, _)) if derived == name => self.defined_at(name)?,
            _ => self.defined_or_derived_at(name)?,
        };
        let sequence = sequences::classify(&saved.input, saved.mode, expr).is_some();
        (!(sequence && self.sequences.contains(name))).then(|| (name.to_owned(), at))
    }

    /// En rad som selv definerer den deriverte av `name` (`f'(x) := …`), og hvilken derivert.
    fn derivative_defined(&self, name: &str) -> Option<(String, usize)> {
        (1..=3).find_map(|n| {
            let primed = format!("{name}{}", "'".repeat(n));
            self.defined_at(&primed).map(|at| (primed, at))
        })
    }

    /// Feilen en rad får når den definerer `name` og en av radene alt gjør det (R-a), til et
    /// objekt som skal få navnet i Egenskaper. `self` er det alle radene gir ([`locals_after`]).
    pub(crate) fn already_defined(
        &self,
        c: &Construction,
        rows: &[Row],
        name: &str,
        function: bool,
    ) -> Option<Message> {
        let (name, row) = function
            .then(|| self.derivative_defined(name))
            .flatten()
            .or_else(|| Some((name.to_owned(), self.defined_at(name)?)))?;
        Some(super::groups::already_defined(c, rows, &name, row))
    }

    /// Rad `row` (fra 1) er gjennomgått: navnet den definerer og objektene den eier, er definert
    /// for radene under. `defined` er `None` for en rad som ikke definerer noe, og for en som feiler
    /// på R-a. Den er navnet, om det er en funksjon, om det er en følge og hva det holder
    /// ([`holding`]).
    /// `shape` er det `$n` til raden er, når det er et punkt eller en vektor.
    pub(super) fn pass(
        &mut self,
        row: usize,
        defined: Option<(&str, bool, bool, Holds)>,
        shape: Option<Holds>,
    ) {
        let owned_shape = || {
            let name = self.owned_by(row).first()?;
            match (self.figure.is_vector(name), self.figure.is_point(name)) {
                (true, _) => Some(Holds::Vector),
                (_, true) => Some(Holds::Point),
                _ => None,
            }
        };
        if let Some(shape) = shape.or_else(owned_shape) {
            self.shapes.insert(row, shape);
        }
        if let Some((name, function, sequence, holding)) = defined {
            self.names.insert(name.to_owned(), function);
            // Siste definisjon gjelder, som i `names`.
            if function {
                self.context.define_function(name);
            } else {
                match holding {
                    Holds::Expression => self.context.define_holding(name),
                    Holds::Point => self.context.define_point(name),
                    Holds::Vector => self.context.define_vector(name),
                    Holds::Value => self.context.define_variable(name),
                }
            }
            if !self.defined_in.contains_key(name) {
                self.defined_in.insert(name.to_owned(), row);
                if sequence {
                    self.sequences.insert(name.to_owned());
                }
            }
        }
        // Navnene deles med starten (`Arc`); de kopieres bare der de legges inn.
        let owned = std::sync::Arc::clone(&self.owned);
        for name in owned.get(row.wrapping_sub(1)).map_or(&[][..], Vec::as_slice) {
            if self.figure.is_vector(name) {
                self.context.define_vector(name);
            } else if self.figure.is_point(name) {
                self.context.define_point(name);
            } else if !self.names.contains_key(name) {
                if self.figure.is_function(name) {
                    self.context.define_function(name);
                } else {
                    self.context.define_variable(name);
                }
            }
            self.below.remove(name);
            if !self.defined_in.contains_key(name) {
                self.defined_in.insert(name.clone(), row);
            }
        }
    }
}

/// Navnet raden definerer for senere rader: `a := 3` eller `f(x) = x^2`. Knappene som utfører en
/// kommando definerer ingenting.
pub(super) fn defines<'a>(text: &str, mode: CasMode, expr: &'a Expr) -> Option<(&'a str, bool)> {
    // `a(1) := 2` er en startverdi i følgen `a`.
    if text.contains(":=")
        && engine::command_of(mode).is_none()
        && let Some((name, _, _)) = setika_expr::sequence::start_value(expr)
    {
        return Some((name, true));
    }
    // `a = 3` er allerede skrevet om til en definisjon når eleven eller reglene har valgt det.
    let Expr::Assign { name, params, .. } = expr else { return None };
    engine::command_of(mode).is_none().then_some((name.as_str(), params.is_some()))
}

/// Hva et navn uten parametre holder, for lesingen av radene under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Holds {
    /// Et tall eller en annen verdi.
    Value,
    /// Et uttrykk: `g(2)` er et kall.
    Expression,
    /// Et punkt eller en vektor skrevet med koordinatene, også når en av dem er ukjent og figuren
    /// ikke har det: `x(P)` er koordinaten.
    Point,
    Vector,
}

/// Holder `expr`, en definisjon uten parametre (`g := Deriver(f)`), noe annet enn et tall? Da er
/// `g(` et kall i radene under, ikke et produkt (T2-C-1). Avgjøres fra teksten og radene over,
/// ikke fra svaret, så svaret, objektet raden viser og mattefeltet leser raden likt. Et tall er
/// tall, konstanter, regning med dem, innebygde funksjoner av dem og navn som selv er tall:
/// `K := 5000` gir `K(1 + 0.05)` som produkt, som før.
pub(super) fn holding(expr: &Expr, locals: &Locals) -> Holds {
    let Expr::Assign { params: None, pieces, .. } = expr else { return Holds::Value };
    let [piece] = pieces.as_slice() else { return Holds::Value };
    if let Some(shape) = shape_of(&piece.value, locals) {
        return shape;
    }
    let plain = !matches!(
        piece.value,
        Expr::Tuple(_)
            | Expr::List(_)
            | Expr::Matrix(_)
            | Expr::Equation { .. }
            | Expr::Relation { .. }
            | Expr::Interval { .. }
            | Expr::Assign { .. }
            | Expr::Text(_)
    );
    let expression = piece.condition.is_none()
        && plain
        && !is_number(&piece.value, locals)
        && !is_figure(&piece.value);
    if expression { Holds::Expression } else { Holds::Value }
}

/// Punktet eller vektoren svaret på raden er, når teksten sier det ([`shape_of`]).
pub(super) fn shape(saved: &Row, expr: &Expr, locals: &Locals) -> Option<Holds> {
    let value = match expr {
        Expr::Assign { params: None, pieces, .. } => match pieces.as_slice() {
            [piece] if piece.condition.is_none() => &piece.value,
            _ => return None,
        },
        Expr::Assign { .. } => return None,
        other => other,
    };
    shape_of(value, locals).filter(|_| engine::command_of(saved.mode).is_none())
}

/// Er `value` et punkt eller en vektor, lest som tekst: skrevet med koordinatene, `$n` og navn som
/// er det (#275), og regning med dem? To punkter er bare en sum inne i `(A + B)/2`.
fn shape_of(value: &Expr, locals: &Locals) -> Option<Holds> {
    use setika_expr::BinaryOp as Op2;
    if let Some(items) = value.vector_items() {
        return matches!(items.len(), 2 | 3).then_some(Holds::Vector);
    }
    match value {
        Expr::Tuple(items) => matches!(items.len(), 2 | 3).then_some(Holds::Point),
        Expr::Symbol(name) => match super::references::placeholder(name) {
            Some(row) => locals.shapes.get(&row).copied(),
            None if locals.context.is_vector(name) => Some(Holds::Vector),
            None => locals.context.is_point(name).then_some(Holds::Point),
        },
        Expr::Unary { op: setika_expr::UnaryOp::Neg, expr } => shape_of(expr, locals),
        Expr::Binary { op, lhs, rhs } => match (op, shape_of(lhs, locals), shape_of(rhs, locals)) {
            (Op2::Add, Some(a), Some(b)) => {
                let vectors = a == Holds::Vector && b == Holds::Vector;
                Some(if vectors { Holds::Vector } else { Holds::Point })
            }
            (Op2::Sub, Some(a), Some(b)) => Some(if a == b { Holds::Vector } else { Holds::Point }),
            (Op2::Cross, Some(Holds::Vector), Some(Holds::Vector)) => Some(Holds::Vector),
            (Op2::Mul, Some(shape), None)
            | (Op2::Mul, None, Some(shape))
            | (Op2::Div, Some(shape), None) => Some(shape),
            _ => None,
        },
        Expr::Call { name, args } => {
            use commands::{MeasureOp, Op, VectorOp as V};
            let is = |op: &dyn Fn(&Op) -> bool| commands::named(name).any(|r| op(&r.op));
            let vector = is(&|op| match op {
                Op::Vector(V::Position) => args.len() == 2,
                Op::Vector(V::Unit | V::Projection) | Op::Measure(MeasureOp::Cross) => true,
                _ => false,
            });
            if vector {
                return Some(Holds::Vector);
            }
            let middle = |op: &Op| matches!(op, Op::Construction { tag: "Midpoint", .. });
            (args.len() == 2 && is(&middle)).then_some(Holds::Point)
        }
        _ => None,
    }
}

/// Er `value` et kall som lager en figur (`Linje(A, B)`, `Kule(M, r)`)? En figur er ingen funksjon,
/// så `l(2)` er feil uansett hvordan linjen er laget, som for `l: y = 2x + 1` (#252). En kurve har
/// en parameter, og en speiling, rotasjon, forskyvning eller skalering kan være grafen til en
/// funksjon.
fn is_figure(value: &Expr) -> bool {
    let Expr::Call { name, .. } = value else { return false };
    let mut rows = commands::named(name).peekable();
    rows.peek().is_some()
        && rows.all(|r| match r.op {
            commands::Op::Construction { tag, .. } => {
                !matches!(tag, "Reflect" | "Rotate" | "Translate" | "Dilate")
            }
            commands::Op::Space(_) => true,
            _ => false,
        })
}

/// Er `value`, regnet ut, et tall? Da er et navn som holder det, et produkt foran en parentes,
/// også der teksten ikke viser det ([`holding`]): `a := $1` og `s := Sum(…)`. En forskrift
/// (`g = Hvis(x < 1, x^2, 2x)`) har ingen frie symboler, for parameteren er bundet, men er ikke
/// et tall.
pub(super) fn is_number_value(value: &Expr) -> bool {
    !matches!(value, Expr::Assign { params: Some(_), .. }) && value.free_symbols().is_empty()
}

/// Er `e` beviselig et tall, lest som tekst ([`holding`])? En funksjon fra radene over eller
/// figuren av tall (`f(1)`, `f'(1)`) regnes som et tall; tar det feil (`f(x) := a x`), blir
/// `k(` et produkt, som før T2-C-1.
fn is_number(e: &Expr, locals: &Locals) -> bool {
    let context = locals.context();
    match e {
        Expr::Number(_) | Expr::Constant(_) => true,
        Expr::Symbol(name) => context.is_variable(name) && !context.is_holding(name),
        Expr::Unary { expr, .. } => is_number(expr, locals),
        Expr::Binary { lhs, rhs, .. } => is_number(lhs, locals) && is_number(rhs, locals),
        Expr::Call { name, args } => {
            let function = name.trim_end_matches('\'');
            (is_builtin_function(name) || context.is_function(function))
                && args.iter().all(|a| is_number(a, locals))
        }
        _ => false,
    }
}

/// Det første kallet i raden med form som en kommando (`Nullpunkter`, `Tull`) som verken er en
/// kommando, en innebygd funksjon eller et navn radene over eller figuren definerer (T2-C-5).
/// Bare teksten eleven skrev sjekkes: svar satt inn med `$n` har egne kallnavn (`Når`). Navnet
/// raden selv definerer (`own`), er ikke ukjent: `Saldo(1) := 100` starter følgen `Saldo`.
pub(super) fn unknown_command(expr: &Expr, locals: &Locals, own: Option<&str>) -> Option<Message> {
    // `Kost'(2)` er den deriverte av `Kost`: grunnnavnet slås opp.
    if let Expr::Call { name, .. } = expr
        && let base = name.trim_end_matches('\'')
        && own != Some(base)
        && setika_expr::is_command_name(name)
        && commands::named(name).next().is_none()
        && !setika_cas::is_command(name)
        && !is_builtin_function(name)
        && !locals.contains_key(base)
        && !locals.context().is_function(base)
        && !locals.context().is_variable(base)
    {
        return Some(commands::unknown(name));
    }
    expr.children().into_iter().find_map(|c| unknown_command(c, locals, own))
}

/// Rad `row` (fra 1), lest som `expr` (`None` når den ikke kan leses), er gjennomgått: det den
/// definerer og eier, er definert for radene under. En rad som definerer et navn som alt er
/// definert over, definerer ingenting (R-a); den gir `Some((navn, raden som definerer det))`.
/// En rad teksten alene gjør til en feil ([`fails_as_written`]), definerer heller ingenting.
pub(super) fn advance(
    locals: &mut Locals,
    saved: &Row,
    row: usize,
    expr: Option<&Expr>,
    c: &Construction,
) -> Option<(String, usize)> {
    let redefined = expr.and_then(|e| locals.redefinition(saved, e));
    let defined = expr.filter(|_| redefined.is_none()).and_then(|e| {
        if fails_as_written(saved, e, c) {
            return None;
        }
        let (name, function) = defines(&saved.input, saved.mode, e)?;
        let sequence = sequences::classify(&saved.input, saved.mode, e).is_some();
        Some((name, function, sequence, holding(e, locals)))
    });
    let shape = expr
        .filter(|e| redefined.is_none() && !fails_as_written(saved, e, c))
        .and_then(|e| shape(saved, e, locals));
    locals.pass(row, defined, shape);
    redefined
}

/// #48: en rad som feiler, eier ikke navnet (D360): `m(x) := x = 3` er ingen funksjon av x, så
/// `m(1)` under er et ukjent navn, og en ny rad kan definere `m`. Avgjøres fra teksten, eller fra
/// merket utregningen satte sist (`Row::refused`, D379), så svaret,
/// grafikken og radene under er enige; rettes raden, eier den navnet igjen.
pub(super) fn fails_as_written(saved: &Row, expr: &Expr, c: &Construction) -> bool {
    saved.refused || super::parse::not_a_function(expr, &saved.input, c).is_some()
}

/// Det rad `row` (fra 1) ser av radene over seg.
pub(crate) fn locals_before(rows: &[Row], row: usize, c: &Construction) -> Locals {
    #[cfg(test)]
    ROWS_READ.set(ROWS_READ.get() + 1);
    let mut locals = Locals::start(rows, c);
    for (index, saved) in rows.iter().take(row.saturating_sub(1)).enumerate() {
        let parsed = parse_row(saved, index + 1, c, &locals).ok();
        advance(&mut locals, saved, index + 1, parsed.as_ref().map(|(expr, _)| expr), c);
    }
    locals
}

/// Det alle radene gir: navnene de definerer, og raden som definerer hvert av dem.
pub(crate) fn locals_after(rows: &[Row], c: &Construction) -> Locals {
    locals_before(rows, rows.len() + 1, c)
}

// Gangene [`locals_before`] tolket radene over, så en test kan se at gliderne ikke tolker radene
// over for hver rad (ytelse.md, post 4).
#[cfg(test)]
thread_local!(pub(crate) static ROWS_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });
