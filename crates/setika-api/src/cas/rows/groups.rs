//! Objektene en rads tekst lager i tillegg til hovedobjektet (`companions`, `Groups`): sidene i en
//! mangekant, hjørner og de andre løsningene av et kall.

use super::object_rows::value_of;
use super::row::Row;
use setika_expr::{Expr, Message, msg};
use setika_geo::{Construction, Definition as Built, Dimension, ObjectId};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Objektene teksten i raden lager i tillegg til `main`, og som ingen rad viser: sidene i en
/// mangekant, hjørnene til en regulær mangekant eller et bilde (`Hjørne(t', 1)`) og de andre
/// løsningene av samme kall (`Skjæring(c, f, 2)` ved siden av `Skjæring(c, f, 1)`) når raden er
/// skrevet uten indeksen (`Skjæring(c, f)`). De hører til raden og går med den.
///
/// Ett kall bygger oppslaget i [`Groups`]; den som spør for mange rader, bygger det selv én gang.
pub(crate) fn companions(c: &Construction, rows: &[Row], main: ObjectId) -> Vec<ObjectId> {
    // De fleste objekter (punkter, tall, funksjoner) har ingen; da trengs ikke oppslaget.
    let Some(object) = c.get(main) else { return Vec::new() };
    if !matches!(object.definition, Built::Polygon { .. })
        && !matches!(call_value(c, main), Some(Expr::Call { .. }))
    {
        return Vec::new();
    }
    Groups::new(c, rows).of(main)
}

/// Kallet objektet er definert med (`Skjæring(c, f, 1)` for `A = Skjæring(c, f, 1)`), når det er
/// et kall.
fn call_of(c: &Construction, id: ObjectId) -> Option<Expr> {
    call_value(c, id).filter(|e| matches!(e, Expr::Call { .. }))
}

/// Verdien objektet er definert med, uten navnet: `Skjæring(c, f, 1)` for `A = Skjæring(c, f, 1)`.
fn call_value(c: &Construction, id: ObjectId) -> Option<Expr> {
    let name = &c.get(id)?.name;
    let expr = c.definition_expr(id).ok()?;
    Some(value_of(&expr, name).unwrap_or(&expr).clone())
}

/// Punktene en kurve i rommet har fått flere av etter at et tall eller et punkt er dratt, lages for
/// radene som viser alle ([`Construction::add_missing_solutions`]).
pub(crate) fn add_missing_solutions(c: &mut Construction, rows: &[Row]) {
    if c.dimension() != Dimension::Space {
        return;
    }
    let mut found = Groups::new(c, rows).solutions();
    found.sort_unstable();
    for ids in found {
        // Kan punktene ikke lages, står raden med dem den har.
        let _ = c.add_missing_solutions(&ids);
    }
}

/// Oppslaget [`companions`] svarer fra, for én konstruksjon og ett sett rader: verdien til hvert
/// objekt tolkes én gang, og kandidatene til hvert hovedobjekt slås opp i stedet for å letes
/// fram blant alle objektene. Det blir gammelt når konstruksjonen eller radene endres; den som
/// legger til rader underveis, sier fra med [`Groups::add_row`].
pub(crate) struct Groups<'c> {
    c: &'c Construction,
    /// Objektene radene viser (`graphics`, også det et deloppgavemerke holder).
    in_rows: HashSet<ObjectId>,
    /// Inndataen til første rad som viser objektet.
    first_input: HashMap<ObjectId, String>,
    /// Objektene som er definert med et kall: navnet og argumentene.
    calls: HashMap<ObjectId, (String, Vec<Expr>)>,
    /// Objektene med kall, etter navnet på kommandoen, i rekkefølgen objektene har.
    by_command: HashMap<String, Vec<ObjectId>>,
    /// Objektene med kall og bare ett foreldreobjekt, etter forelderen.
    by_parent: HashMap<ObjectId, Vec<ObjectId>>,
    /// Sidene til hver mangekant: linjestykkene den er den siste mangekanten før, med
    /// endepunktene som nabohjørner. En side to mangekanter deler, lages bare med den første.
    sides: HashMap<ObjectId, Vec<ObjectId>>,
    /// To like kall eier hvert sitt sett løsninger: en løsning hører til det siste hovedobjektet
    /// før den som ikke alt har løsningen med det nummeret (et kall som er skrevet om, får den
    /// andre løsningen etter at kallet under har sin).
    owner: HashMap<ObjectId, ObjectId>,
}

impl<'c> Groups<'c> {
    pub(crate) fn new(c: &'c Construction, rows: &[Row]) -> Groups<'c> {
        let mut groups = Groups {
            c,
            in_rows: HashSet::new(),
            first_input: HashMap::new(),
            calls: HashMap::new(),
            by_command: HashMap::new(),
            by_parent: HashMap::new(),
            sides: HashMap::new(),
            owner: HashMap::new(),
        };
        for r in rows {
            if let Some(id) = r.graphics {
                groups.add_row(id, &r.input);
            }
        }
        // Mangekantene etter nabohjørnene (i begge retninger), etter id. Slås opp per linjestykke,
        // så ingen linjestykker søker gjennom alle mangekantene (Codex F2).
        let pair = |p: ObjectId, q: ObjectId| if p < q { (p, q) } else { (q, p) };
        let mut by_pair: HashMap<(ObjectId, ObjectId), Vec<ObjectId>> = HashMap::new();
        let mut polygon_ids: Vec<ObjectId> = Vec::new();
        for o in c.objects() {
            if let Built::Polygon { points } = &o.definition {
                polygon_ids.push(o.id);
                for i in 0..points.len() {
                    let key = pair(points[i], points[(i + 1) % points.len()]);
                    let list = by_pair.entry(key).or_default();
                    if list.last() != Some(&o.id) {
                        list.push(o.id);
                    }
                }
            }
        }
        debug_assert!(polygon_ids.is_sorted(), "objektene kommer etter id");
        for o in c.objects() {
            if let Built::Segment { a, b } = &o.definition {
                // Som [`side_of`], blant mangekantene alene: den siste foran linjestykket.
                let side_of = by_pair
                    .get(&pair(*a, *b))
                    .and_then(|ids| ids.iter().copied().take_while(|id| *id < o.id).last());
                if let Some(polygon) = side_of {
                    groups.sides.entry(polygon).or_default().push(o.id);
                }
            }
            if let Some(Expr::Call { name, args }) = call_of(c, o.id) {
                groups.by_command.entry(name.clone()).or_default().push(o.id);
                if let [parent] = o.parents() {
                    groups.by_parent.entry(*parent).or_default().push(o.id);
                }
                groups.calls.insert(o.id, (name, args));
            }
        }
        let mut mains: BTreeMap<ObjectId, Vec<ObjectId>> = BTreeMap::new();
        for &main in &groups.in_rows {
            for id in groups.candidates(main) {
                mains.entry(id).or_default().push(main);
            }
        }
        let mut given: HashSet<(ObjectId, usize)> = HashSet::new();
        for (id, mut mains) in mains {
            // Det siste før løsningen først, så de som er laget etter den.
            mains.sort_by_key(|&m| (m > id, std::cmp::Reverse(m)));
            let number = groups.number(id);
            let free = |m: &&ObjectId| number.is_none_or(|n| !given.contains(&(**m, n)));
            if let Some(&main) = mains.iter().find(free).or(mains.first()) {
                groups.owner.insert(id, main);
                given.extend(number.map(|n| (main, n)));
            }
        }
        groups
    }

    /// Nummeret kallet til `id` slutter med (`Skjæring(c, f, 2)`).
    fn number(&self, id: ObjectId) -> Option<usize> {
        match self.calls.get(&id)?.1.last()? {
            Expr::Number(setika_expr::Number::Integer(n)) => n.parse().ok(),
            _ => None,
        }
    }

    /// En rad med inndata `input` viser nå `id`.
    pub(crate) fn add_row(&mut self, id: ObjectId, input: &str) {
        self.in_rows.insert(id);
        self.first_input.entry(id).or_insert_with(|| input.to_owned());
    }

    /// Se [`companions`].
    pub(crate) fn of(&self, main: ObjectId) -> Vec<ObjectId> {
        self.candidates(main)
            .into_iter()
            .filter(|id| self.owner.get(id).is_none_or(|m| *m == main))
            .collect()
    }

    /// Lager raden til `main` alle løsningene av kallet? Bare når teksten er skrevet uten indeksen
    /// (`Skjæring(c, f)`); `Skjæring(c, f, 1)` lager én. Teksten tolkes bare for et kall med indeks til
    /// slutt; ellers tolket hver forespørsel alle radene (E10).
    fn makes_all_solutions(&self, main: ObjectId, args: &[Expr]) -> bool {
        let written = || self.first_input.get(&main).and_then(|input| written_args(input));
        matches!(args.last(), Some(Expr::Number(_))) && written().is_none_or(|n| n < args.len())
    }

    /// Løsningene hver rad med alle løsningene av et kall har nå, hovedobjektet først.
    fn solutions(&self) -> Vec<Vec<ObjectId>> {
        let mains = self.in_rows.iter().filter(|id| {
            self.calls.get(id).is_some_and(|(_, args)| self.makes_all_solutions(**id, args))
        });
        mains.map(|&id| std::iter::once(id).chain(self.of(id)).collect()).collect()
    }

    fn candidates(&self, main: ObjectId) -> Vec<ObjectId> {
        let Some(object) = self.c.get(main) else { return Vec::new() };
        let free = |id: &ObjectId| !self.in_rows.contains(id);
        if matches!(object.definition, Built::Polygon { .. }) {
            let sides = self.sides.get(&main).map_or(&[][..], Vec::as_slice);
            return sides.iter().copied().filter(free).collect();
        }
        let Some((command, args)) = self.calls.get(&main) else { return Vec::new() };
        let symbol = Expr::symbol(object.name.clone());
        let all_solutions = self.makes_all_solutions(main, args);
        // Samme kall med en annen indeks til slutt.
        let same_call = |other: &[Expr]| {
            all_solutions
                && matches!((args.split_last(), other.split_last()),
                (Some((Expr::Number(_), rest)), Some((Expr::Number(_), others))) if rest == others)
        };
        let corner = |other: &[Expr]| matches!(other, [first, Expr::Number(_)] if *first == symbol);
        let candidates = |list: Option<&Vec<ObjectId>>| -> Vec<ObjectId> {
            list.map_or(&[][..], Vec::as_slice)
                .iter()
                .copied()
                .filter(|id| *id != main && free(id))
                .collect()
        };
        // Bare objekter med ett foreldreobjekt kan være hjørner (`parents == [main]`).
        let mut found: Vec<ObjectId> = candidates(self.by_parent.get(&main))
            .into_iter()
            .filter(|id| self.calls.get(id).is_some_and(|(_, other)| corner(other)))
            .collect();
        if all_solutions {
            found.extend(
                candidates(self.by_command.get(command))
                    .into_iter()
                    .filter(|id| self.calls.get(id).is_some_and(|(_, other)| same_call(other))),
            );
        }
        // I rekkefølgen objektene har (etter id), hvert én gang.
        found.sort_unstable();
        found.dedup();
        found
    }
}

/// Hvilket av objektene raden laget i tillegg til `main`, `id` er, fra 1: siden i mangekanten som går
/// fra hjørne nr. `n`, og ellers indeksen kallet slutter med (`Skjæring(c, f, 2)`, `Hjørne(t, 3)`).
/// Nummeret er det samme når raden skjules og vises igjen, også når en egen rad har overtatt et av
/// de andre objektene (#224); plassen i [`companions`] er det ikke.
pub(crate) fn companion_number(c: &Construction, main: ObjectId, id: ObjectId) -> Option<usize> {
    match (&c.get(main)?.definition, &c.get(id)?.definition) {
        (Built::Polygon { points }, Built::Segment { a, b }) => {
            let next = |i: usize| points[(i + 1) % points.len()];
            let side = |i: &usize| {
                (points[*i], next(*i)) == (*a, *b) || (points[*i], next(*i)) == (*b, *a)
            };
            (0..points.len()).find(side).map(|i| i + 1)
        }
        _ => match call_of(c, id)? {
            Expr::Call { args, .. } => match args.last()? {
                Expr::Number(setika_expr::Number::Integer(n)) => n.parse().ok(),
                _ => None,
            },
            _ => None,
        },
    }
}

/// Mangekanten linjestykket `id` er laget som side i: den siste før linjestykket som har
/// endepunktene som nabohjørner. En side to mangekanter deler, lages bare med den første.
pub(super) fn side_of(c: &Construction, id: ObjectId) -> Option<ObjectId> {
    let Some(Built::Segment { a, b }) = c.get(id).map(|o| &o.definition) else { return None };
    let neighbours = |points: &[ObjectId]| {
        (0..points.len()).any(|i| {
            let (p, q) = (points[i], points[(i + 1) % points.len()]);
            (p, q) == (*a, *b) || (p, q) == (*b, *a)
        })
    };
    c.objects()
        .filter(|o| o.id < id)
        .filter(|o| matches!(&o.definition, Built::Polygon { points } if neighbours(points)))
        .map(|o| o.id)
        .max()
}

/// Er `id` siden i en mangekant, og viser ingen rad den selv? Navnet har den da fått av motoren da
/// mangekanten ble tegnet.
pub(super) fn is_side(c: &Construction, rows: &[Row], id: ObjectId) -> bool {
    side_of(c, id).is_some() && !rows.iter().any(|r| r.graphics == Some(id))
}

/// Feilen når en rad eller Egenskaper gir navnet `name`, og rad `row` alt har det. Har en side i en
/// mangekant navnet, står det ikke i raden, så feilen sier hvor det kommer fra (#275).
pub(crate) fn already_defined(c: &Construction, rows: &[Row], name: &str, row: usize) -> Message {
    match c.find(name).is_some_and(|id| is_side(c, rows, id)) {
        true => msg!("cas.sideName", name = name, row = row),
        false => msg!("cas.alreadyDefined", name = name, row = row),
    }
}

/// Antall argumenter i kallet raden `input` er skrevet med (`Skjæring(c, f)` gir 2), når den er et
/// kall. Det eneste [`Groups`] leser i teksten til en rad med et kall.
fn written_args(input: &str) -> Option<usize> {
    let expr = setika_expr::parse(input).ok()?;
    match expr.assigned_value().unwrap_or(&expr) {
        Expr::Call { args, .. } => Some(args.len()),
        _ => None,
    }
}
