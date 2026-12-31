//! Tolking av formler til uttrykk og avhengigheter.

use setika_expr::msg;
use std::collections::BTreeSet;
use std::sync::Arc;

use setika_expr::commands::SheetOp;
use setika_expr::{
    Expr, Message, ParseContext, RelOp, UnaryOp, is_builtin_function, parse_formula_with,
};

use crate::error::CellError;
use crate::functions::{self, EQUALS};
use crate::refs::{CellRange, CellRef, RefSpec};
use crate::scan::{self, Piece, RANGE};
use crate::sheet::Value;

/// En tolket formel.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Formula {
    pub pieces: Vec<Piece>,
    pub expr: Result<Expr, CellError>,
    /// Celler formelen bruker, enkeltvis.
    pub cells: BTreeSet<CellRef>,
    /// Områder formelen bruker.
    pub ranges: BTreeSet<CellRange>,
    /// Navn utenfor regnearket (variabler, objekter og funksjoner).
    pub external: BTreeSet<String>,
}

impl Formula {
    /// Kan formelen tolkes annerledes med andre navn i appen? Ord (navn, funksjoner, greske
    /// bokstaver) og en referanse som kalles (`A1(…)` kan være en brukerfunksjon) gjør det. Alt
    /// utenom ASCII regnes med, så svaret er nei bare når det er sikkert. Da er formelen den
    /// samme med alle navnesett, og arket slipper å tolke den på nytt når et navn kommer (E10).
    pub(crate) fn reads_names(&self) -> bool {
        let wordy = |t: &str| {
            t.chars().any(|c| !c.is_ascii() || c.is_ascii_alphabetic() || c == '_' || c == '$')
        };
        self.pieces.iter().enumerate().any(|(i, p)| match p {
            Piece::Function { .. } => true,
            Piece::Text(t) => wordy(t),
            Piece::Ref(_) | Piece::Range(..) => matches!(
                self.pieces.get(i + 1),
                Some(Piece::Text(t)) if t.trim_start().starts_with('(')
            ),
            Piece::Quoted(_) | Piece::BadRef | Piece::Exponent(_) => false,
        })
    }
}

/// Tolk formelteksten (uten det ledende `=`).
pub(crate) fn compile(body: &str, ctx: &Arc<ParseContext>) -> Formula {
    let pieces = scan::scan(body, ctx);
    let mut formula = Formula {
        expr: Err(CellError::Ref),
        cells: BTreeSet::new(),
        ranges: BTreeSet::new(),
        external: BTreeSet::new(),
        pieces,
    };
    if formula.pieces.contains(&Piece::BadRef) {
        return formula;
    }
    formula.expr = expression(&formula.pieces, ctx);
    if let Err(CellError::Syntax(m)) = &formula.expr
        && let Some(name) = unknown_call_in_syntax_error(m, &formula.pieces)
        && !ctx.is_variable(&name)
        && !ctx.is_function(&name)
    {
        formula.expr = Err(CellError::Name(msg!("cell.unknownFunction", name = name)));
    }
    let exponent = formula.pieces.iter().find_map(|p| match p {
        Piece::Exponent(written) => Some(written),
        _ => None,
    });
    // Et desimalkomma forklares først: `2,5E3` er først og fremst skrevet med komma.
    if let Some(written) = exponent
        && !matches!(&formula.expr, Err(CellError::Syntax(m)) if m.decimal_comma().is_some())
    {
        formula.expr = Err(CellError::Syntax(ambiguous_exponent(written)));
    }
    if let Ok(expr) = &formula.expr {
        dependencies(expr, &mut formula.cells, &mut formula.ranges, &mut formula.external);
        // `A1B1` deles av parseren; slike skjulte referanser ville ikke fulgt med ved kopiering.
        let written: Vec<CellRange> = scan::references(&formula.pieces).collect();
        if let Some(hidden) =
            formula.cells.iter().find(|c| !written.iter().any(|r| r.contains(**c)))
        {
            formula.expr = Err(CellError::Syntax(msg!("cell.multiply", cell = hidden.to_string())));
            formula.cells.clear();
            formula.ranges.clear();
            formula.external.clear();
        }
    }
    formula
}

/// Forklaringen til et tall med E i en formel: tallet en vanlig celle ville lest, og produktet en
/// kan ha ment når det er en formel arket forstår.
#[expect(clippy::expect_used, reason = "kalles bare når skanneren har funnet en E i teksten")]
fn ambiguous_exponent(written: &str) -> Message {
    let at = written.find(['e', 'E']).expect("skanneren fant en E");
    let (mantissa, rest) = written.split_at(at);
    let (e, rest) = rest.split_at(1);
    let (sign, digits) = match rest.strip_prefix(['-', '−']) {
        Some(digits) => ("-", digits),
        None => rest.strip_prefix('+').map_or(("", rest), |digits| ("+", digits)),
    };
    // Uten fortegn er `E3` cellen, hvis den finnes. Med fortegn er det bare `e` som er et tall;
    // `E` alene er ikke noe navn.
    let product = if sign.is_empty() {
        let cell = format!("E{digits}");
        RefSpec::prefix(&cell)
            .is_some_and(|(_, n)| n == cell.len())
            .then(|| format!("{mantissa}*{cell}"))
    } else {
        (e == "e").then(|| format!("{mantissa}*e {sign} {digits}"))
    };
    let minus = if sign == "-" { "-" } else { "" };
    // Flyttall skrives aldri med E; svært store og små tall skrives som en tierpotens.
    let number = format!("{mantissa}e{minus}{digits}")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v != 0.0)
        .map(|v| v.to_string())
        .filter(|v| v.len() <= 15)
        .unwrap_or_else(|| format!("{mantissa}*10^{minus}{digits}"));
    match product {
        Some(product) => {
            msg!("cell.exponent", written = written, product = product, number = number)
        }
        None => msg!("cell.exponentNumber", written = written, number = number),
    }
}

fn expression(pieces: &[Piece], ctx: &Arc<ParseContext>) -> Result<Expr, CellError> {
    // Cellenavnene legges oppå de delte navnene, så de ikke kopieres for hver formel.
    let mut ctx = ParseContext::over(Arc::clone(ctx));
    for p in pieces {
        match p {
            Piece::Ref(r) => ctx.define_variable(r.cell.to_string()),
            Piece::Range(a, b) => {
                ctx.define_variable(a.cell.to_string());
                ctx.define_variable(b.cell.to_string());
            }
            _ => {}
        }
    }
    // E-notasjon i en formel avgjøres av skanneren (`Piece::Exponent`, en feil som ber eleven
    // velge). Teksten parseren får, kan likevel ha `2e-3` foran en referanse eller et kall
    // (`=2e-3A1` blir `2e-3 A1`), og den skal leses som `2·e − 3·A1`.
    let text = scan::parse_text(pieces);
    if pieces.iter().any(|p| matches!(p, Piece::Text(t) if t.contains(":="))) {
        return Err(CellError::Syntax(msg!("cell.walrus")));
    }
    let expr = parse_formula_with(&text, &ctx).map_err(|e| CellError::Syntax(e.message))?;
    Ok(as_excel(expr))
}

/// Navnet på et kall til en funksjon regnearket ikke har, slik brukeren skrev det: `SUMIF(…)` eller
/// `VLOOKUP(…)`. Parseren leser slike navn som en rekke bokstaver, så feilen den gir
/// («Ukjent navn S») forklarer ikke at funksjonen mangler. Ord med færre enn tre bokstaver er
/// kanskje variabler: `ab(2)` er et produkt.
pub(crate) fn unknown_call(pieces: &[Piece]) -> Option<String> {
    pieces.iter().find_map(|piece| {
        let Piece::Text(text) = piece else { return None };
        let mut word = String::new();
        let mut found = None;
        let mut chars = text.chars().chain(std::iter::once(' ')).peekable();
        while let Some(c) = chars.next() {
            // Excel-navn med punktum (`ANTALL.TOM`) er ett navn (#74).
            if c.is_alphabetic() || (matches!(c, '_' | '.') && !word.is_empty()) {
                word.push(c);
                continue;
            }
            // Mellomrom før parentesen hører til kallet, som i skanneren (`SUMIF (…)`).
            if c.is_whitespace() && !word.is_empty() {
                while chars.next_if(|c| c.is_whitespace()).is_some() {}
                if chars.peek() == Some(&'(') {
                    continue;
                }
            }
            let digits = c.is_ascii_digit() && !word.is_empty();
            if c == '(' && word.chars().count() >= 3 && !digits && found.is_none() {
                let known = is_builtin_function(&word) || functions::canonical(&word).is_some();
                if !known {
                    found = Some(word.clone());
                }
            }
            word.clear();
        }
        found
    })
}

/// Det ukjente kallet en lesefeil kommer av (D13). Med arkets navneregler (gangetegn kreves,
/// D357) leser parseren `SUMIF(…)` som et produkt uten tegn og `ANTALL.TOM(…)` som et ukjent
/// tegn, så feilen kommer før utregningen, der [`explain_missing_function`] ser den.
fn unknown_call_in_syntax_error(m: &Message, pieces: &[Piece]) -> Option<String> {
    let name = unknown_call(pieces)?;
    let part_of_call = |key: &str| match m.params.get(key) {
        Some(setika_expr::Param::Text(n)) => {
            name.to_lowercase().contains(&n.trim_end_matches('(').to_lowercase())
        }
        _ => false,
    };
    let fits = match m.code.as_ref() {
        "parse.product" => part_of_call("name"),
        "parse.unknownCharacter" => name.contains('.') && part_of_call("char"),
        _ => false,
    };
    fits.then_some(name)
}

/// Verdien en formel fikk, men med forklaringen «ukjent funksjon» når feilen kommer av et kall til
/// en funksjon som mangler ([`unknown_call`]).
///
/// Feilen byttes bare når den kan komme av kallet: et ukjent navn som er funksjonsnavnet, eller et
/// område utenfor en funksjon når området som ble regnet, står rett i kallet (`Foo(A1:A3)`). Da gir
/// `=Hvis(1; A1:A3; Foo(2))` fortsatt feilen om området (E56 F3). Feil antall argumenter nevner
/// funksjonen slik den ble skrevet (`SUMPRODUCT`, E56 F4).
pub(crate) fn explain_missing_function(formula: &Formula, value: Value) -> Value {
    let pieces = &formula.pieces;
    let found = match &value {
        Value::Error(CellError::Name(m)) => unknown_call(pieces).filter(|name| {
            // Parseren kan dele et ukjent kall i biter (`SUMIF` gir navnet `S`), så navnet i
            // feilen skal være en del av kallet. Et annet ukjent navn har sin egen melding.
            let call = name.to_lowercase();
            m.params.get("name").is_none_or(|p| match p {
                setika_expr::Param::Text(n) => call.contains(&n.to_lowercase()),
                _ => true,
            })
        }),
        Value::Error(CellError::Value(m)) if m.code == "cell.rangeOutsideFunction" => {
            let range = match m.params.get("range") {
                Some(setika_expr::Param::Text(r)) => Some(r.as_str()),
                _ => None,
            };
            unknown_call_on_range(pieces, range)
        }
        Value::Error(CellError::Value(m)) if m.code == "arity" => {
            return Value::Error(CellError::Value(as_written(m, pieces)));
        }
        _ => None,
    };
    match found {
        Some(name) => Value::Error(CellError::Name(msg!("cell.unknownFunction", name = name))),
        None => value,
    }
}

/// Et ukjent funksjonskall med et område rett etter parentesen: `Foo(A1:A3)`, der området er det
/// som ble regnet (`range`). `=Hvis(1; A1:A3; Foo(B1:B3))` regner bare `A1:A3`.
fn unknown_call_on_range(pieces: &[Piece], range: Option<&str>) -> Option<String> {
    pieces.windows(2).find_map(|pair| match pair {
        [Piece::Text(text), Piece::Range(a, b)]
            if range.is_none_or(|r| CellRange::new(a.cell, b.cell).to_string() == r) =>
        {
            unknown_call(std::slice::from_ref(&Piece::Text(text.trim_end().to_owned())))
                .filter(|name| text.trim_end().ends_with(&format!("{name}(")))
        }
        _ => None,
    })
}

/// Meldingen med funksjonsnavnet slik det står i formelen.
fn as_written(m: &Message, pieces: &[Piece]) -> Message {
    let mut m = m.clone();
    let written = pieces.iter().find_map(|p| match p {
        Piece::Function { written, canonical }
            if m.params.get("name") == Some(&setika_expr::Param::from(canonical.as_str())) =>
        {
            Some(written.clone())
        }
        _ => None,
    });
    if let Some(written) = written {
        m.params.insert("name".into(), setika_expr::Param::from(written.as_str()));
    }
    m
}

/// Uttrykket med Excels regler der arket skiller seg fra CAS. En likhet er et kall, siden
/// evaluatoren ikke regner ut likninger (på øverste nivå tolker parseren `A1 = B1` som en
/// tilordning), og `Hvis` uten ellers-verdi er usann, altså 0.
fn as_excel(expr: Expr) -> Expr {
    let equals = |a: Expr, b: Expr| Expr::call(EQUALS, vec![as_excel(a), as_excel(b)]);
    let boxed = |e: Box<Expr>| Box::new(as_excel(*e));
    let each = |v: Vec<Expr>| v.into_iter().map(as_excel).collect();
    match expr {
        Expr::Equation { lhs, rhs } => equals(*lhs, *rhs),
        Expr::Assign { name, params, mut pieces } if pieces.len() == 1 => {
            let value = pieces.remove(0).value;
            let lhs = match params {
                Some(p) => Expr::call(name, p.into_iter().map(Expr::Symbol).collect()),
                None => Expr::Symbol(name),
            };
            equals(lhs, value)
        }
        Expr::Relation { op: RelOp::Ne, lhs, rhs } => Expr::unary(UnaryOp::Not, equals(*lhs, *rhs)),
        Expr::Relation { op, lhs, rhs } => Expr::Relation { op, lhs: boxed(lhs), rhs: boxed(rhs) },
        Expr::Unary { op, expr } => Expr::Unary { op, expr: boxed(expr) },
        Expr::Binary { op, lhs, rhs } => Expr::Binary { op, lhs: boxed(lhs), rhs: boxed(rhs) },
        Expr::Call { name, args } => {
            let mut args: Vec<Expr> = each(args);
            if name == SheetOp::If.expression_name()
                && !args.is_empty()
                && args.len().is_multiple_of(2)
            {
                args.push(Expr::int(0));
            }
            Expr::Call { name, args }
        }
        Expr::List(v) => Expr::List(each(v)),
        Expr::Tuple(v) => Expr::Tuple(each(v)),
        other => other,
    }
}

/// Området i et `CellRange(A1, B5)`-kall.
pub(crate) fn range_of(args: &[Expr]) -> Option<CellRange> {
    match args {
        [Expr::Symbol(a), Expr::Symbol(b)] => {
            Some(CellRange::new(CellRef::from_symbol(a)?, CellRef::from_symbol(b)?))
        }
        _ => None,
    }
}

fn dependencies(
    expr: &Expr,
    cells: &mut BTreeSet<CellRef>,
    ranges: &mut BTreeSet<CellRange>,
    external: &mut BTreeSet<String>,
) {
    match expr {
        Expr::Symbol(name) => match CellRef::from_symbol(name) {
            Some(c) => _ = cells.insert(c),
            None => _ = external.insert(name.clone()),
        },
        Expr::Call { name, args } => {
            if name == RANGE
                && let Some(r) = range_of(args)
            {
                ranges.insert(r);
                return;
            }
            if name != EQUALS && !is_builtin_function(name) && !functions::is_function(name) {
                external.insert(name.clone());
            }
            for a in args {
                dependencies(a, cells, ranges, external);
            }
        }
        _ => {
            for child in expr.children() {
                dependencies(child, cells, ranges, external);
            }
        }
    }
}
