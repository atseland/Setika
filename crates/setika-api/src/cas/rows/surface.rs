//! Rader som står på feil flate (2D eller 3D): feilen, om raden kan flyttes, og tilbudet eleven får.
//! Se `docs/to-flater.md`. Eier ikke utregningen.

use super::locals::{Locals, advance, defines};
use super::memo::evaluate;
use super::parse::parse_row;
use super::reading::{UNKNOWNS, is_check, known_name};
use super::references::{placeholders, rewrite};
use super::removal::removal;
use super::row::Row;
use crate::cas::engine::{self};
use crate::cas::engine::{Definition, Definitions, SymbolicCas};
use crate::{ErrorDto, RowOfferDto};
use setika_doc::AnswerForm;
use setika_expr::Message;
use setika_expr::{Expr, Param};
use setika_geo::Construction;
use std::collections::BTreeSet;

/// Feilen når raden hører til det andre rommet enn konstruksjonen tolker i (to flater). Raden
/// leses slik knappen ber om den (`Løs`, `Deriver` …), så det som bare regnes ut, går gjennom likt
/// i begge rom (`Løs(x + z = 3; z)`).
///
/// Raden sjekkes slik motoren ser den: et navn raden leser, og som er definert over (`z := 2`,
/// så `y = z x`), er verdien sin og ikke koordinaten `z`, og i en sjekk (`z == 2`) er x, y og z
/// aldri koordinater. Navnene byttes derfor ut før rommet spørres.
pub(super) fn room_error(
    c: &Construction,
    saved: &Row,
    expr: &Expr,
    locals: &Locals,
    definitions: &Definitions,
) -> Option<Message> {
    let check = is_check(saved);
    let bound = |name: &str| UNKNOWNS.contains(&name) && (check || known_name(name, c, locals));
    // Et navn på en matrise er matrisen, så `A*(2, 3, 4)` ikke leses som tall ganger punkt.
    let matrix = |name: &str| match definitions.get(name) {
        Some(Definition { params: None, pieces, sequence: None, .. }) => match pieces.as_slice() {
            [piece] if piece.condition.is_none() && matches!(piece.value, Expr::Matrix(_)) => {
                Some(piece.value.clone())
            }
            _ => None,
        },
        _ => None,
    };
    let seen = rewrite(expr, &|e| match e {
        Expr::Symbol(name) if bound(name) => Some(Expr::symbol(format!("{name}_bound"))),
        Expr::Symbol(name) => matrix(name),
        _ => None,
    });
    c.check_room(&engine::with_command(saved.mode, &seen)).err().map(|e| e.message())
}

/// Feilkodene til en rad som hører til 3D, og som kan flyttes dit.
pub(super) fn is_space_row(code: &str) -> bool {
    matches!(code, "plane.spaceValue" | "plane.spaceVector")
}

/// Navnene uttrykket bruker: symbolene og funksjonene det kaller. Parametrene i en definisjon
/// regnes ikke med.
pub(super) fn names_in(expr: &Expr) -> BTreeSet<String> {
    fn calls(expr: &Expr, out: &mut BTreeSet<String>) {
        if let Expr::Call { name, .. } = expr {
            out.insert(name.clone());
        }
        // En parameter skygger for et navn utenfor: i `p(f) := f(2)` leser raden ikke `f` (#188).
        if let Expr::Assign { params: Some(params), .. } = expr {
            let mut inner = BTreeSet::new();
            expr.children().into_iter().for_each(|child| calls(child, &mut inner));
            out.extend(inner.into_iter().filter(|n| !params.contains(n)));
            return;
        }
        expr.children().into_iter().for_each(|child| calls(child, out));
    }
    let mut names = expr.free_symbols();
    calls(expr, &mut names);
    names
}

/// Kan rad `row` (fra 1) flyttes fra 2D til 3D uten at noe endrer mening? Den kan ikke
/// - vise til en annen rad med `$n` (nummeret ville peke på en annen rad i 3D),
/// - lese et navn som er definert i 2D (flatene deler ingen navn; i 3D er det noe annet eller
///   ukjent). Innebygde funksjoner og konstanter regnes ikke,
/// - eie objekter andre rader bygger på (de ville gått med når raden fjernes),
/// - ha andre rader som bygger på den: `$n`, eller et navn raden definerer eller eier,
/// - være en rad rommet selv nekter (`Sirkel((0, 0, 0), 2)`: en planfigur).
pub(super) fn can_move(
    saved: &Row,
    row: usize,
    expr: &Expr,
    rows: &[Row],
    c: &Construction,
    locals: &Locals,
    references_rows: bool,
) -> bool {
    let gone = removal(c, rows, row);
    if references_rows || gone.rows != [row] || !gone.emptied.is_empty() {
        return false;
    }
    let own = defines(&saved.input, saved.mode, expr).map(|(name, _)| name.to_owned());
    let reads_plane_names =
        names_in(expr).iter().any(|name| Some(name) != own.as_ref() && known_name(name, c, locals));
    if reads_plane_names {
        return false;
    }
    let room = Construction::new_space();
    if room.check_room(&engine::with_command(saved.mode, expr)).is_err() {
        return false;
    }
    let mut mine: BTreeSet<String> = locals.owned_by(row).iter().cloned().collect();
    mine.extend(own);
    !others_build_on(rows, row, c, &mine)
}

/// Bruker en annen rad enn `row` svaret på den (`$row`) eller ett av navnene `names`? Radene leses
/// både som uttrykk og som tekst, så et navn står selv om raden ikke lar seg tolke.
pub(super) fn others_build_on(
    rows: &[Row],
    row: usize,
    c: &Construction,
    names: &BTreeSet<String>,
) -> bool {
    // Uten egne navn kan bare en eksplisitt radreferanse binde raden.
    if names.is_empty() {
        return rows.iter().enumerate().any(|(i, other)| {
            i + 1 != row
                && !other.is_marker()
                && other.input.contains('$')
                && placeholders(&other.input).1.contains(&row)
        });
    }
    let mut locals = Locals::start(rows, c);
    for (index, other) in rows.iter().enumerate() {
        let n = index + 1;
        let parsed = parse_row(other, n, c, &locals).ok();
        // Overskriften `A)` bruker ikke punktet A.
        if n != row && !other.is_marker() {
            let (source, refs) = placeholders(&other.input);
            if refs.contains(&row) {
                return true;
            }
            let words = source.split(|ch: char| !(ch.is_alphanumeric() || ch == '_'));
            let mut used: BTreeSet<String> = words
                .flat_map(|w| [w, w.trim_start_matches(|ch: char| ch.is_ascii_digit())])
                .map(str::to_owned)
                .collect();
            if let Some((expr, _)) = &parsed {
                used.extend(names_in(expr));
            }
            if used.iter().any(|name| names.contains(name)) {
                return true;
            }
        }
        advance(&mut locals, other, n, parsed.as_ref().map(|(expr, _)| expr), c);
    }
    false
}

/// Kan raden `saved` stå som ny, siste rad i `rows` på flaten `c`? Radene regnes ut med den, og
/// svaret er feilen den får (rommet nekter den, eller navnet er tatt), uten at noe skrives:
/// `cas_move_to_space` spør før den fjerner raden fra 2D.
pub(crate) fn fits_surface(
    rows: &[Row],
    saved: &Row,
    c: &Construction,
    cas: &SymbolicCas,
    form: AnswerForm,
) -> Result<(), Message> {
    let mut all = rows.to_vec();
    all.push(saved.clone());
    match evaluate(&all, c, cas, form).pop().and_then(|last| last.error) {
        Some(error) => Err(error.into()),
        None => Ok(()),
    }
}

/// Hva eleven kan gjøre med en rad som står på feil flate, eller som bruker glideren til et punkt
/// på en annen rad (`cas.sliderOfPoint`, E108), utledet av feilen raden har. `movable` sier om en rad med romfeil kan flyttes (se [`can_move`]).
pub(super) fn offer_of(error: Option<&ErrorDto>, movable: bool) -> Option<RowOfferDto> {
    let error = error?;
    match error.code.as_str() {
        code if is_space_row(code) => movable.then_some(RowOfferDto::MoveToSpace),
        "space.planePoint"
        | "space.pointTimesNumber"
        | "space.pointAsNormal"
        | "cas.sliderOfPoint" => match error.params.get("rewrite") {
            Some(Param::Text(text)) => Some(RowOfferDto::Rewrite { text: text.clone() }),
            _ => None,
        },
        _ => None,
    }
}
