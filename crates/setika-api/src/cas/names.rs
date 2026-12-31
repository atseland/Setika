//! Navnene grafikken viser, står også i raden som lager objektet.
//!
//! Et objekt får et automatisk navn når en rad uten navn viser det (`(1, 2)` blir `A`,
//! `Skjæring(c, l)` blir `C` og `D`). Et uttrykk i en variabel (`x^2`) er ingen funksjon og
//! tegnes ikke (D344 K1, `rows::sync::may_draw`), så det får heller ikke noe navn. Eleven må se navnet i raden for å kunne bruke det i andre
//! rader, så raden svarer som en definisjon, `→ A = (1, 2)` (`c: x^2 + y^2 = 4` for en likning), og
//! `defines` sier navnet. Inndataen skrives ikke om. Navnet står uansett om navnelappen vises i
//! grafikken (brukerens valg 2026-12-10); mangekanter og sidene i dem er holdt utenfor.
//!
//! Punktene `Skjæring`, `Nullpunkt` og `Ekstremalpunkt` lager, får eksakt verdi fra `cas/points.rs`
//! når motoren kan gi den (ellers ≈). Det gjelder også punktet raden har navnet på i inndataen.
//! Hvert punkt har én linje, og punktene står i stedet for svarlinja når de sier det samme
//! (D383, regelen eies av `cas/point_answer.rs`).
//!
//! Navnene legges på **etter** at radene er husket ([`name_rows`], kalt av `Session::rows_of`), ikke
//! i utregningen: punktene en CAS-kommando tegner (`Nullpunkt(f)`) følger visningen, og den endrer
//! ikke revisjonen radene huskes på. Utregningen er den samme som før og husker bare det som er
//! sant for inndataen.

use std::collections::HashMap;
use std::sync::Arc;

use setika_doc::AnswerForm;
use setika_expr::commands::{self, MeasureOp, Op};
use setika_expr::{Expr, to_latex, to_text};
use setika_geo::{Construction, GeoObject, ObjectId, ObjectKind};

use crate::cas::engine::{Definitions, SymbolicCas};
use crate::cas::parts;
use crate::cas::point_answer::{PointAnswer, Told};
use crate::cas::points::{self, Found};

use crate::cas::rows::parameter_line;
use crate::cas::rows::{self, Above, Groups, Locals, Row, Start, follows_text};
use crate::render::{labels, space};
use crate::{CasMode, CasRowDto, ResultLine, ResultSign, ValueDto, object, result};

/// Det [`name_rows`] regner ut av radene og konstruksjonen alene, ikke av verdiene, så det kan
/// huskes til de endres (`rows::Memo`). Verdiene, og dermed hvilke objekter som vises, kan
/// endres med visningen uten at innholdet får nytt nummer; de regnes hver gang.
#[derive(Debug, Default, Clone)]
pub(crate) struct Names {
    /// Følgeobjektene hver rad selv lager ([`Groups::of`]), for alle radene.
    companions: Option<Vec<Vec<ObjectId>>>,
    /// Følger objektet raden viser, teksten ([`follows_text`])? `None`: ikke regnet ut.
    follows: Vec<Option<bool>>,
    /// Løsningene i svaret til hver rad som finner punkter på en graf.
    answers: Vec<Option<Arc<PointAnswer>>>,
    /// Hver rad med navn lagt på sist: raden før og etter, og objektene den viste.
    named: Vec<Option<Named>>,
    /// Objektene slik de var da `named` ble laget ([`rows::changed_since`]).
    seen: HashMap<ObjectId, GeoObject>,
    /// Det noen rader som ble regnet ut på nytt, så av radene over (indeksen fra 0), fra
    /// gjennomgangen: kilden deres finnes uten å gå gjennom radene over.
    seen_by: Vec<(usize, Locals)>,
    /// Det gjennomgangen startet med ([`Start`]): det den første raden ser.
    start: Option<Arc<Start>>,
    /// Radene med `≈` lagt inn i svaret sist (D374, [`result::approximate_in_rows`]).
    pub(crate) approximated: result::Approximated,
}

/// En rad med navnene lagt på ([`name_row`]), og det den ble laget av. Raden er den samme når
/// raden før er den samme, desimalvalget er det samme og ingen av objektene (eller det de bygger
/// på) er endret (E10: under draing endres bare noen få av tusenvis av rader).
#[derive(Debug, Clone)]
struct Named {
    before: Arc<CasRowDto>,
    answer: Option<Arc<PointAnswer>>,
    decimal_first: bool,
    objects: Vec<ObjectId>,
    after: Arc<CasRowDto>,
}

impl Names {
    /// Det samme, bortsett fra for radene som er regnet ut på nytt (`redone`): de spørres igjen.
    /// En rad som ikke er regnet ut på nytt, leser ingenting som er endret, og har samme kilde i
    /// grafikken og samme objekt ([`rows::Reuse`]).
    pub(crate) fn kept(self, redone: &[bool]) -> Names {
        // Nye rader nederst er ikke spurt ennå; [`name_rows`] fyller dem inn.
        let follows = match self.follows.len() <= redone.len() {
            true => self.follows.into_iter().zip(redone).map(|(f, r)| f.filter(|_| !r)).collect(),
            false => Vec::new(),
        };
        Names {
            companions: None,
            follows,
            answers: Vec::new(),
            named: self.named,
            seen: self.seen,
            seen_by: Vec::new(),
            start: None,
            approximated: self.approximated,
        }
    }

    /// Følgeobjektene gjennomgangen av radene alt har funnet.
    pub(crate) fn set_companions(&mut self, companions: Vec<Vec<ObjectId>>) {
        self.companions = Some(companions);
    }

    /// Løsningene gjennomgangen fant i svarene ([`PointAnswer`]).
    pub(crate) fn set_answers(&mut self, answers: Vec<Option<Arc<PointAnswer>>>) {
        self.answers = answers;
    }

    /// Det gjennomgangen startet med ([`Names::start`]).
    pub(crate) fn set_start(&mut self, start: Arc<Start>) {
        self.start = Some(start);
    }

    /// Det radene som ble regnet ut på nytt, så av radene over ([`Names::seen_by`]).
    pub(crate) fn set_seen_by(&mut self, seen_by: Vec<(usize, Locals)>) {
        self.seen_by = seen_by;
    }
}

/// Skriv navnene til objektene hver rad viser, inn i svarene. `dtos` er radene slik utregningen
/// husket dem, én per rad i `rows`; `names` er det som er husket fra før for de samme radene.
pub(crate) fn name_rows(
    dtos: &mut [Arc<CasRowDto>],
    rows: &[Row],
    c: &Construction,
    cas: &SymbolicCas,
    form: AnswerForm,
    names: &mut Names,
    above: Option<&Above>,
) {
    // Alt under regnes én gang for alle radene, ikke én gang per rad.
    let companions = names.companions.get_or_insert_with(|| {
        let groups = Groups::new(c, rows);
        rows.iter().map(|r| r.graphics.map(|id| groups.of(id)).unwrap_or_default()).collect()
    });
    // Objektene hver rad viser, først for alle radene: grafikkilden regnes bare fram til den siste
    // raden som viser noe. Radene under kan bygge store uttrykk på hverandre (Codex F1).
    let shown: Vec<Option<(&GeoObject, Vec<&GeoObject>)>> = dtos
        .iter()
        .enumerate()
        .map(|(index, dto)| {
            if dto.error.is_some() {
                return None;
            }
            let main = rows.get(index).and_then(|r| r.object(c))?;
            let mut shown = shown_by(c, &companions[index], main, &rows[index]);
            all_graph_points(c, &rows[index], &mut shown);
            (!shown.is_empty()).then_some((main, shown))
        })
        .collect();
    names.follows.resize(rows.len(), None);
    // Radene gjennomgangen husket det de så for, trenger bare kilden sin (E10).
    if let Some(above) = above {
        for (index, locals) in std::mem::take(&mut names.seen_by) {
            if index < rows.len() && shown[index].is_some() && names.follows[index].is_none() {
                let source = rows::graphics_source_seen(above, &locals, rows, index + 1, c);
                names.follows[index] = Some(follows_text(c, rows, index + 1, &source));
            }
        }
    }
    let wanted = |(index, shown): (usize, &Option<_>)| shown.is_some().then_some(index);
    // Kildene regnes bare fram til den siste raden som viser noe og ikke er husket.
    let unknown =
        shown.iter().enumerate().filter_map(wanted).filter(|i| names.follows[*i].is_none()).max();
    // Mangler bare den nederste raden, kan den spørres uten å gå gjennom radene over.
    let only_last = unknown == rows.len().checked_sub(1)
        && shown
            .iter()
            .enumerate()
            .filter_map(wanted)
            .all(|i| names.follows[i].is_some() || Some(i) == unknown);
    if let Some(index) = unknown.filter(|_| only_last) {
        let source = rows::graphics_source_over(above, rows, index + 1, c);
        names.follows[index] = Some(follows_text(c, rows, index + 1, &source));
    } else if let Some(index) = unknown {
        #[cfg(test)]
        NAME_WALKS.set(NAME_WALKS.get() + 1);
        let locals = match &names.start {
            Some(start) => start.locals.clone(),
            None => Locals::start(rows, c),
        };
        let sources = rows::graphics_sources(rows, index + 1, c, locals);
        for (i, source) in sources.iter().enumerate() {
            let known = &mut names.follows[i];
            if known.is_none() {
                *known = Some(follows_text(c, rows, i + 1, source));
            }
        }
    }
    #[cfg(debug_assertions)]
    if let Some(last) = shown.iter().enumerate().filter_map(wanted).max() {
        // Det huskede er det samme som en ny utregning gir.
        let sources = rows::graphics_sources(rows, last + 1, c, Locals::start(rows, c));
        for (i, source) in sources.iter().enumerate() {
            if shown[i].is_some() {
                let now = follows_text(c, rows, i + 1, source);
                assert_eq!(names.follows[i], Some(now), "rad {} følger teksten", i + 1);
            }
        }
    }
    // Objektene som er endret siden sist; `None` når noen er kommet til eller borte.
    let changed = rows::changed_since(&mut names.seen, c);
    if changed.is_none() {
        names.named.clear();
    }
    let changed = changed.unwrap_or_default();
    names.named.resize(rows.len(), None);
    names.named.truncate(rows.len());
    for ((index, dto), shown) in dtos.iter_mut().enumerate().zip(shown) {
        let Some((main, shown)) = shown else { continue };
        if names.follows[index] != Some(true) {
            continue;
        }
        // Raden regnet numerisk (Ctrl/Cmd+Enter), eller svarformen er desimal: da gjelder
        // desimalene også i punktlinjene. Har svaret begge former, følger punktene formen det står i.
        let decimal_first = rows[index].mode == CasMode::Numeric
            || match dto.alternate {
                true => dto.showing_decimal,
                false => (form == AnswerForm::Decimal) != rows[index].flipped,
            };
        let answer = names.answers.get(index).cloned().flatten();
        let row = NamedRow {
            c,
            cas,
            saved: &rows[index],
            main,
            shown: &shown,
            answer: answer.as_deref(),
            decimal_first,
        };
        let objects: Vec<ObjectId> = shown.iter().map(|o| o.id).collect();
        if let Some(named) = &names.named[index]
            && named.decimal_first == decimal_first
            && named.objects == objects
            && named.answer == answer
            && !changed.contains(&main.id)
            && !objects.iter().any(|id| changed.contains(id))
            && (Arc::ptr_eq(&named.before, dto) || named.before == *dto)
        {
            #[cfg(debug_assertions)]
            {
                let mut fresh = (**dto).clone();
                name_one(&mut fresh, &row);
                let json = |d: &CasRowDto| serde_json::to_string(d).unwrap_or_default();
                assert_eq!(json(&named.after), json(&fresh), "rad {} med navn husket", index + 1);
            }
            *dto = Arc::clone(&named.after);
            continue;
        }
        let before = Arc::clone(dto);
        name_one(Arc::make_mut(dto), &row);
        names.named[index] =
            Some(Named { before, answer, decimal_first, objects, after: Arc::clone(dto) });
    }
}

// Gangene navngivingen gikk gjennom radene over for å finne kildene, så en test kan se at det
// gjennomgangen så ([`Names::seen_by`]), ble brukt.
#[cfg(test)]
thread_local!(pub(crate) static NAME_WALKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

/// En rad som får navnene lagt på: raden `saved`, som viser `main` og `shown`, løsningene i svaret,
/// og om verdiene står med desimaler.
struct NamedRow<'a> {
    c: &'a Construction,
    cas: &'a SymbolicCas,
    saved: &'a Row,
    main: &'a GeoObject,
    shown: &'a [&'a GeoObject],
    answer: Option<&'a PointAnswer>,
    decimal_first: bool,
}

/// Legg navnene på raden (`dto`). Svaret kan da ha fått andre
/// linjer, et navn eller en merknad, så knappen for svarformen regnes på nytt.
fn name_one(dto: &mut CasRowDto, row: &NamedRow) {
    name_lines(dto, row);
    equation_parts(dto, row.shown);
    // Et svar med bare ≈ fra et objekt bygd på desimaltall eleven skrev, er tilnærmet av den
    // grunnen, som `Løs` med de samme tallene (#63).
    let from_decimals = !dto.result.is_empty()
        && dto.result.iter().all(|l| l.sign == ResultSign::Approx)
        && rows::built_on_decimals(row.c, row.main.id);
    let approximate = rows::form::from_inputs(dto) || from_decimals;
    dto.form = rows::form::of_row(dto, approximate);
}

/// Likningen til et navngitt objekt (`f: x + y = 3`, `c: x^2 + y^2 = 4`): høyresiden er en
/// klikkflate (D342), uansett hva som står på venstresiden. Objektet avgjør: en funksjon er
/// `f(x) = …`, og den deles som andre navn.
fn equation_parts(dto: &mut CasRowDto, shown: &[&GeoObject]) {
    for line in &mut dto.result {
        for o in shown.iter().filter(|o| o.kind != ObjectKind::Function) {
            let name = to_latex(&Expr::symbol(o.name.clone()));
            let text = format!("{}: ", o.name);
            let found =
                [format!("{name}: "), format!("{name}\\colon\\ ")].into_iter().find_map(|latex| {
                    parts::equation_parts(&line.value, &ValueDto { text: text.clone(), latex })
                });
            if let Some(found) = found {
                line.parts = found;
            }
        }
    }
}

fn name_lines(dto: &mut CasRowDto, row: &NamedRow) {
    let &NamedRow { c, cas, saved, main, shown, answer, decimal_first } = row;
    // Raden som gir navnet selv, viser ikke navnet på nytt. Unntaket er linjestykket og buen
    // (#104, #8): `s = Linjestykke(A, B)` svarer med lengden, som raden uten navn, og navnet er
    // lengden i regning (#176). En sektor svarer med arealet, også med navn (#272). Likeså vinkelen når raden ellers ikke viser noe
    // (`v = Vinkel(B, A, (1, 0))`); motoren svarer selv på `α := Vinkel(A, B, C)`. En linje, sirkel,
    // mangekant eller et legeme i rommet med navn svarer også som uten navn (D399).
    let unanswered = dto.result.is_empty();
    let named: Vec<&GeoObject> = shown
        .iter()
        .copied()
        .filter(|o| {
            Some(o.name.as_str()) != dto.defines.as_deref()
                || matches!(
                    o.kind,
                    ObjectKind::Segment
                        | ObjectKind::Segment3
                        | ObjectKind::Arc
                        | ObjectKind::Sector
                )
                || ((o.kind == ObjectKind::Angle || o.kind.is_space()) && unanswered)
        })
        .collect();
    // E61 (7)/(8): en navngitt parameterlinje (`l := P + t*v`) vises som den automatisk
    // navngitte: navnet foran linjen, ikke kallet raden ble skrevet om til.
    if dto.defines.as_deref() == Some(main.name.as_str())
        && written_as_parameter_line(&saved.input, main)
    {
        let mut lines = object_line(c, cas, main, decimal_first);
        for line in &mut lines {
            let value = with_parameter(line.value.clone(), &saved.input, c);
            result::set_value(line, value);
        }
        dto.output = lines.first().map(|l| l.value.clone());
        dto.result = lines;
        offer_both_forms(dto, saved, decimal_first, has_two_forms(c, cas, main, &Found::default()));
        return;
    }
    // Punktene motoren kan gi eksakt (`Skjæring`, `Nullpunkt`, `Ekstremalpunkt`). Uendelig mange
    // bare når raden ber om alle (R1).
    let all = points::asks_for_all(&saved.input);
    let mut found = points::solutions(c, main, shown);
    found.periodic &= all;
    let mut found = found.listed(shown.len());
    let told = answer.map(|a| a.told_by(&mut found, shown)).unwrap_or_default();
    // Alle løsningene er eksakte og står i raden, så ingen punkter kan mangle.
    found.searched &= !told.complete;
    found.searched |= found.crowded && all;
    let two_forms = shown.iter().any(|o| has_two_forms(c, cas, o, &found));
    name_row(dto, row, found, told, &named);
    offer_both_forms(dto, saved, decimal_first, two_forms);
}

/// Knappen bytter objektene mellom eksakt og desimaltall også når raden ikke har noe annet svar
/// (`Skjæring(f, g)`, D337).
fn offer_both_forms(dto: &mut CasRowDto, saved: &Row, decimal_first: bool, two_forms: bool) {
    if two_forms && !dto.alternate && !matches!(saved.mode, CasMode::Numeric | CasMode::Keep) {
        dto.alternate = true;
        dto.showing_decimal = decimal_first;
    }
}

/// Har punktet eller linjen i rommet en eksakt verdi som skrives annerledes med desimaltall?
fn has_two_forms(c: &Construction, cas: &SymbolicCas, o: &GeoObject, found: &Found) -> bool {
    if matches!(o.shown_kind(), ObjectKind::Line3 | ObjectKind::Circle3) {
        return space::exact_text(c, o)
            .is_some_and(|exact| object::decimal_value(o).is_some_and(|d| d.text != exact.text));
    }
    matches!(o.shown_kind(), ObjectKind::Point | ObjectKind::Point3)
        && exact_value(c, cas, o, found).is_some_and(|(value, _)| {
            rows::decimal_form(value.clone()).is_none_or(|d| to_text(&d) != to_text(&value))
        })
}

/// Den eksakte verdien til objektet, og hvor den ligger når den kommer fra motorens løsninger.
fn exact_value(
    c: &Construction,
    cas: &SymbolicCas,
    o: &GeoObject,
    found: &Found,
) -> Option<(Expr, Option<(f64, f64)>)> {
    // Brennpunkt nr. 2 og de andre aksepunktene står eksakt som det første (#8 (d)).
    found
        .at(o)
        .map(|e| (e.value.clone(), Some(e.at)))
        .or_else(|| rows::plane_exact_value(c, o, cas).map(|value| (value, None)))
}

/// En linje skrevet som parameterframstilling (`l := (1, 2, 3) + t*[1, 1, 1]`), som raden gjør om
/// til `Linje(…)` (`rows/parameter_line.rs`). Et `Linje(P, v)` eleven skrev selv, står som skrevet.
fn written_as_parameter_line(input: &str, main: &GeoObject) -> bool {
    fn calls(e: &Expr) -> bool {
        use setika_expr::commands::{self, Op, SpaceOp};
        matches!(e, Expr::Call { name, .. } if commands::named(name).any(|r| {
            r.op == Op::Space(SpaceOp::Line) || matches!(r.op, Op::Construction { tag: "LineThrough", .. })
        })) || e.children().into_iter().any(calls)
    }
    matches!(main.kind, ObjectKind::Line | ObjectKind::Line3)
        && setika_expr::parse(input).is_ok_and(|e| {
            let value = match &e {
                Expr::Assign { params: None, pieces, .. } if pieces.len() == 1 => &pieces[0].value,
                other => other,
            };
            parameter_line::is_form(value) && !calls(value)
        })
}

/// Linjen i rommet vises med parameteren `t` (`(1, 2, 3) + t·[1, 0, 0]`); eleven skrev kanskje en
/// annen (`l := P + k*v`), og `t` kan være et tall i arket.
fn with_parameter(value: ValueDto, input: &str, c: &Construction) -> ValueDto {
    let written = setika_expr::parse(input).ok().and_then(|e| {
        let free = match &e {
            Expr::Assign { pieces, .. } => parameter_line::symbols_right(&pieces.first()?.value),
            other => parameter_line::symbols_right(other),
        };
        let mut unknown = free.into_iter().filter(|s| c.find(s).is_none());
        match (unknown.next(), unknown.next()) {
            (Some(p), None) if p != "t" => Some(p),
            _ => None,
        }
    });
    let Some(parameter) = written else { return value };
    let latex = to_latex(&Expr::symbol(parameter.clone()));
    let swap = |text: &str, after: &str, to: &str| {
        ["+ ", "- "].iter().fold(text.to_owned(), |t, sign| {
            t.replace(&format!("{sign}t{after}"), &format!("{sign}{to}{after}"))
        })
    };
    ValueDto { text: swap(&value.text, "·", &parameter), latex: swap(&value.latex, " ", &latex) }
}

/// Objektene rad `index` viser: hovedobjektet og følgeobjektene den selv lager. De som raden ikke
/// har navnet på fra før (`P := …` har det), får det satt på; alle kan få eksakte koordinater.
/// Tom når objektet står igjen etter en omskriving grafikken avviste.
/// E163: raden ber om alle punktene (`Skjæring(f, g)`, `Nullpunkt(f)`, uten nummer eller
/// intervall), men noen fantes fra før og ble ikke laget på nytt. De står i raden med de nye,
/// sortert etter x, så raden ikke ser ut til å ha færre punkter enn grafene har.
fn all_graph_points<'c>(c: &'c Construction, saved: &Row, shown: &mut Vec<&'c GeoObject>) {
    let Some(first) = shown.first() else { return };
    let siblings = c.graph_point_siblings(first.id);
    if siblings.len() <= shown.len() || !shown.iter().all(|o| siblings.contains(&o.id)) {
        return;
    }
    let parents = c.get(first.id).map_or(0, |o| o.parents().len());
    let all = setika_expr::parse(&saved.input).is_ok_and(|e| {
        matches!(e.assigned_value().unwrap_or(&e), Expr::Call { args, .. } if args.len() == parents)
    });
    if !all {
        return;
    }
    *shown = siblings
        .iter()
        .filter_map(|id| c.get(*id))
        .filter(|o| o.style.visible && o.value.is_defined())
        .collect();
}

fn shown_by<'c>(
    c: &'c Construction,
    companions: &[ObjectId],
    main: &'c GeoObject,
    row: &Row,
) -> Vec<&'c GeoObject> {
    // Skjules raden med øyet, står svaret som før, med navnene (#126, #258). Et følgeobjekt eleven
    // har skjult for seg, står fortsatt ikke i raden.
    let visible = |id: &ObjectId| c.get(*id).is_some_and(|o| o.style.visible);
    let hidden_row =
        !visible(&main.id) && !companions.iter().any(visible) && rows::answers_by_figure(c, main);
    let named = |o: &GeoObject| match hidden_row {
        false => o.style.visible,
        true => !rows::companion_number(c, main.id, o.id)
            .is_some_and(|n| row.hidden_companions.contains(&n)),
    };
    std::iter::once(main.id)
        .chain(companions.iter().copied())
        .filter_map(|id| c.get(id))
        .filter(|o| named(o) && o.value.is_defined() && rows::drawable(o))
        // Mangekanten har ingen verdi å vise, og sidene står i grafikken uten navn: raden sier
        // hjørnene, ikke dem (forslaget fra implementøren, godtatt av brukeren).
        .filter(|o| {
            !matches!(o.kind, ObjectKind::Polygon | ObjectKind::Segment) || {
                !matches!(main.kind, ObjectKind::Polygon) && o.kind != ObjectKind::Polygon
            }
        })
        // En mangekant i rommet viser arealet, og har ikke noe når sidene krysser.
        .filter(|o| o.kind != ObjectKind::Polygon3 || measured_number(o).is_some())
        .collect()
}

fn name_row(dto: &mut CasRowDto, row: &NamedRow, found: Found, told: Told, named: &[&GeoObject]) {
    let &NamedRow { c, cas, main, shown, decimal_first, .. } = row;
    // Punktene som ikke finnes eksakt, står med ≈. Vises svaret med desimaler, står et eksakt punkt
    // med desimaler og → når ingen siffer er avrundet bort ([`point_lines`]). Om lista er komplett,
    // gjelder også i desimalform (E158).
    let exact = found;
    // Punktene grafikken fant, er ikke vist å være alle (U1, E20a): raden sier fra som `Løs`.
    if dto.note.is_none() && dto.error.is_none() {
        if exact.searched {
            dto.note = Some(setika_expr::msg!("cas.searchedPoints").into());
        } else if exact.periodic {
            // Uendelig mange punkter, og raden viser dem i utsnittet (E158).
            dto.note = Some(setika_expr::msg!("cas.periodicPoints").into());
        } else if c.leaves_solutions_undrawn(main.id) {
            dto.note = Some(setika_expr::msg!("cas.undrawnSolutions").into());
        }
    }
    // Likningene i motorens eksakte svar (`Tangent(A, c)` gir begge tangentene): en linje figuren
    // har regnet ut med flyttall, står med den av dem den ligger på (E100).
    let exact_lines = if decimal_first { Vec::new() } else { answer_equations(dto) };
    let tangent = |o: &GeoObject| rows::exact_tangent(c, o, cas).filter(|_| !decimal_first);
    let lines_of = |o: &GeoObject| match exact_line(&exact_lines, o).cloned().or_else(|| tangent(o))
    {
        Some(equation) => exact_first(c, cas, o, decimal_first, &equation, None),
        None => point_lines(c, cas, o, decimal_first, &exact),
    };
    // Punktene sier alt svaret sier, og står i stedet for det (D383).
    if told.replaces_answer {
        // Punktet raden har navnet på, står først, også når andre rader har punkter samme sted.
        let own = |o: &&&GeoObject| dto.defines.as_deref() == Some(o.name.as_str());
        let ordered = shown.iter().filter(own).chain(shown.iter().filter(|o| !own(o)));
        dto.result = ordered.flat_map(|o| lines_of(o)).collect();
        dto.output = dto.result.first().map(|l| l.value.clone());
        let defined = if shown.iter().any(|o| o.id == main.id) { main } else { shown[0] };
        dto.defines = dto.defines.take().or_else(|| Some(defined.name.clone()));
        return;
    }
    // Hovedpunktet har navnet i inndataen (`P := Skjæring(c, l, 1)`): svaret står der fra før, men
    // får de eksakte koordinatene. Et punkt motoren bare fant med ≈, står med navnet foran, som de
    // eksakte (#175); svaret var tall fra før, så ingen form går tapt.
    if named.iter().all(|o| o.id != main.id)
        && (exact.at(main).is_some()
            || dto.result.first().is_some_and(|l| {
                ((l.sign == ResultSign::Approx || exact.crowded)
                    && points::made_by_command(c, main))
                    || is_stale_point(c, main, &l.value.text)
            }))
        && dto.result.first().is_some_and(|first| answers_value(c, main, &first.value.text))
    {
        let lines = lines_of(main);
        dto.output = lines.first().map(|l| l.value.clone());
        dto.result.splice(0..1, lines);
    }
    // #174: `E = Ekstremalpunkt(f)` svarer med løsningene uten navn
    // (`rows/compute.rs::root_point`), og E er punktet: det står på egen linje under svaret, før de
    // andre punktene. Likeså `N = Nullpunkt(f)` når svarlinja står (D383).
    if named.iter().all(|o| o.id != main.id)
        && dto.defines.as_deref() == Some(main.name.as_str())
        && matches!(main.kind, ObjectKind::Point)
        && points::made_by_command(c, main)
        && dto.result.first().is_some_and(|l| {
            // Linjen er punktet med navnet foran (`N = (-2, 0)`), ikke bare en linje som begynner
            // med navnet: heter punktet som variabelen, er `t = -2` en løsning.
            let named = |sign: &str| {
                l.value
                    .text
                    .strip_prefix(&format!("{}{sign}", main.name))
                    .is_some_and(|rest| answers_value(c, main, rest.trim_start_matches(['=', ' '])))
            };
            !answers_value(c, main, &l.value.text) && !named(" ") && !named(":")
        })
    {
        let lines = lines_of(main);
        dto.result.extend(lines);
    }
    // Har raden flere punkter (`F = Brennpunkt(d)`, `P = Skjæring(k, l)` i rommet), står navnet
    // også foran det første, så hver linje sier hvilket punkt den er (#206). Ett skjæringspunkt i
    // rommet står også med navnet, som i planet (D399).
    let crossing = main.shown_kind() == ObjectKind::Point3 && points::made_by_command(c, main);
    if (!named.is_empty() || crossing)
        && matches!(main.shown_kind(), ObjectKind::Point | ObjectKind::Point3)
        && dto.defines.as_deref() == Some(main.name.as_str())
        && named.iter().all(|o| o.id != main.id)
    {
        for line in dto.result.iter_mut().take_while(|l| answers_value(c, main, &l.value.text)) {
            result::set_value(line, prefixed(c, main, &line.value));
            if line.sign == ResultSign::Equals {
                line.sign = ResultSign::Gives;
            }
        }
        dto.output = dto.result.first().map(|l| l.value.clone());
    }
    if named.is_empty() {
        return;
    }
    let mut others = named;
    // Navnet raden definerer: hovedobjektet når raden viser det, også når punkter som fantes fra
    // før, står foran (E163); `CasTools` bruker det når en kommando brukes på raden.
    let defined = if named.iter().any(|o| o.id == main.id) { main } else { named[0] };
    // Svaret er objektet når det har formen til objektet: `(1, 2)` for et punkt, en funksjon for
    // en funksjon. `Nullpunkt(f)` svarer med løsningene av likningen, så punktene står under.
    let answers = named[0].id == main.id
        && match dto.result.first() {
            Some(first) => answers_value(c, main, &first.value.text),
            None => true,
        };
    // `Skjæring(f, g)` og `Vektor(A, B)` svarer med kallet selv når motoren ikke har regnet det ut;
    // da er objektene svaret.
    // Punktene som fantes fra før, kan stå foran hovedobjektet (E163).
    if !answers && named.iter().any(|o| o.id == main.id) && echoes_command(c, main, dto) {
        dto.result.remove(0);
        let lines: Vec<ResultLine> = named.iter().flat_map(|o| lines_of(o)).collect();
        dto.output = lines.first().map(|l| l.value.clone());
        dto.result.splice(0..0, lines);
        dto.defines = dto.defines.take().or_else(|| Some(defined.name.clone()));
        return;
    }
    if answers {
        others = &named[1..];
        let line = match dto.result.first_mut() {
            // Punktet har en eksakt verdi: den står først, og ≈-linjen under når den er annerledes.
            // Kan figuren ikke skille løsningene der, står det med ≈ (#207).
            Some(_) if exact.at(main).is_some() || exact.crowded => {
                let mut lines = lines_of(main);
                let first = lines.remove(0);
                dto.result = std::iter::once(first.clone()).chain(lines).collect();
                first
            }
            // Svaret er husket fra før visningen ble flyttet: punktet (en av løsningene av
            // `Skjæring(f, l)`) står nå et annet sted, og linjen skrives på nytt fra objektet.
            Some(first) if is_stale_point(c, main, &first.value.text) => {
                *first = object_lines(c, cas, main, decimal_first).swap_remove(0);
                first.clone()
            }
            Some(first) => {
                let value = prefixed(c, main, &first.value);
                result::set_value(first, value);
                if first.sign == ResultSign::Equals {
                    first.sign = ResultSign::Gives;
                }
                first.clone()
            }
            None => {
                let lines = object_line(c, cas, main, decimal_first);
                dto.result.extend(lines.iter().cloned());
                lines[0].clone()
            }
        };
        dto.output = Some(line.value);
    }
    // Resten er svaret på noe annet, eller en løsning til (`Skjæring(c, l)` har to punkter): navnet
    // og verdien kommer som egne linjer, eksakt når det finnes og ellers med ≈ som andre svar.
    // Punkter motoren ikke har noen eksakt verdi for (løsninger av en likning), står med ≈.
    for o in others {
        dto.result.extend(lines_of(o));
    }
    dto.defines = dto.defines.take().or_else(|| Some(defined.name.clone()));
}

/// E157: linjene og merknaden for punkter raden viser uten å eie dem (punktene finnes fra før, se
/// `existing_points`): navn og verdi som i raden som eier dem, og samme merknad om søket.
pub(crate) fn existing_point_lines(
    c: &Construction,
    cas: &SymbolicCas,
    input: &str,
    ids: &[ObjectId],
    decimal_first: bool,
) -> Option<(Vec<ResultLine>, Option<setika_expr::Message>)> {
    let shown: Vec<&GeoObject> =
        ids.iter().filter_map(|id| c.get(*id)).filter(|o| o.value.is_defined()).collect();
    let main = *shown.first()?;
    let found = points::solutions(c, main, &shown).listed(shown.len());
    let note =
        match (found.searched || (found.crowded && points::asks_for_all(input)), found.periodic) {
            (true, _) => Some(setika_expr::msg!("cas.searchedPoints")),
            (false, true) => Some(setika_expr::msg!("cas.periodicPoints")),
            _ => None,
        };
    let lines = shown.iter().flat_map(|o| point_lines(c, cas, o, decimal_first, &found)).collect();
    Some((lines, note))
}

/// Svarlinjene for et objekt ved siden av svaret. Har motoren en eksakt verdi for punktet, står den
/// (`A = (-sqrt(2), 0)`), med ≈-linjen under bare når den er uhåndterlig (D81, D383).
fn point_lines(
    c: &Construction,
    cas: &SymbolicCas,
    o: &GeoObject,
    decimal_first: bool,
    exact: &Found,
) -> Vec<ResultLine> {
    // Figuren kan ikke skille løsningene ved punktet (#207): flyttallet er ingen av dem, også når
    // det er et helt tall.
    if exact.crowded
        && exact.at(o).is_none()
        && let Some(p) = o.value.as_point()
    {
        let numbers = [p.x, p.y].map(crate::format::Value::Number).to_vec();
        let value = crate::format::Value::Tuple(numbers).dto();
        return vec![result::line(ResultSign::Approx, prefixed(c, o, &value))];
    }
    match exact_value(c, cas, o, exact) {
        // Med desimalsvar står punktet med desimaler, og med → bare når ingen siffer er avrundet.
        // En linje med samme likning i desimalform (`x = 0`, `y = 1.5x`) står også med → (#8 (d)).
        Some((value, at)) if decimal_first => {
            match rows::decimal_form(value.clone()).or_else(|| rows::decimal_equation(&value)) {
                Some(decimal) => {
                    let decimal = ValueDto { text: to_text(&decimal), latex: to_latex(&decimal) };
                    vec![result::line(ResultSign::Gives, prefixed(c, o, &decimal))]
                }
                // Det eksakte punktet avrundet, også når figuren ikke har egne desimaler (3D).
                None => match rounded_point(&value, at) {
                    Some(rounded) => {
                        vec![result::line(ResultSign::Approx, prefixed(c, o, &rounded))]
                    }
                    None => object_lines(c, cas, o, decimal_first),
                },
            }
        }
        Some((value, at)) => exact_first(c, cas, o, decimal_first, &value, at),
        None => object_lines(c, cas, o, decimal_first),
    }
}

/// Den eksakte verdien `value` for objektet først. For et punkt står ≈-linjen under bare når den
/// eksakte verdien er uhåndterlig ([`result::unwieldy`]); ellers gir knappen i raden desimaltallet
/// (D383). For andre objekter står den når den er en annen enn den eksakte. `at` er hvor den eksakte
/// verdien ligger når den er lest i dokumentets vinkelenhet (`asin(3/5)` i grader).
fn exact_first(
    c: &Construction,
    cas: &SymbolicCas,
    o: &GeoObject,
    decimal_first: bool,
    value: &Expr,
    at: Option<(f64, f64)>,
) -> Vec<ResultLine> {
    let exact = value;
    let value = ValueDto { text: to_text(value), latex: to_latex(value) };
    let line = result::line(ResultSign::Gives, prefixed(c, o, &value));
    // ≈-linjen under et eksakt punkt er det eksakte punktet avrundet, ikke figurens flyttall: nær
    // asymptoten kan de skille seg i tredje desimal (#7).
    if matches!(exact, Expr::Tuple(_)) {
        let rounded = rounded_point(exact, at)
            .filter(|_| result::unwieldy(exact))
            .map(|r| result::line(ResultSign::Approx, prefixed(c, o, &r)))
            .filter(|r| r.value.text != line.value.text);
        return std::iter::once(line).chain(rounded).collect();
    }
    let mut lines = object_lines(c, cas, o, decimal_first);
    // Objektets egne linjer er tall som er rundet av; bare ≈-linjene står ved siden av den
    // eksakte verdien.
    lines.retain(|l| l.sign == ResultSign::Approx && l.value.text != line.value.text);
    // En linje med hele tall (`y = 2 - x`, `x = 0`) har ingen avrundet form ved siden av seg.
    // Figurens flyttall kan likevel være `x = -2.78·10^-17`.
    if let Expr::Equation { lhs, rhs } = exact {
        if whole_numbers(exact) {
            lines.clear();
        }
        let prefix = format!("{}: ", o.name);
        lines.retain(|l| {
            let text = l.value.text.strip_prefix(&prefix).unwrap_or(&l.value.text);
            !matches!(setika_expr::parse(text), Ok(Expr::Equation { lhs: l2, rhs: r2 })
                if l2 == *lhs && same_side(rhs, &r2))
        });
    }
    lines.insert(0, line);
    lines
}

/// Det eksakte punktet `exact` avrundet. `at` er hvor det ligger når verdien er lest i dokumentets
/// vinkelenhet. `None` for noe annet enn et punkt med tall.
fn rounded_point(exact: &Expr, at: Option<(f64, f64)>) -> Option<ValueDto> {
    let Expr::Tuple(items) = exact else { return None };
    let coordinates = match at {
        Some((x, y)) => vec![x, y],
        None => items
            .iter()
            .map(|e| setika_expr::eval_f64(e, &setika_expr::EmptyEnv).ok())
            .collect::<Option<Vec<f64>>>()?,
    };
    let numbers = coordinates.into_iter().map(crate::format::Value::Number).collect();
    Some(crate::format::Value::Tuple(numbers).dto())
}

/// Er alle tallene i `e` hele, uten brøker, røtter og konstanter?
fn whole_numbers(e: &Expr) -> bool {
    match e {
        Expr::Number(n) => matches!(n, setika_expr::Number::Integer(_)),
        Expr::Symbol(_) => true,
        Expr::Unary { .. } | Expr::Equation { .. } => e.children().into_iter().all(whole_numbers),
        Expr::Binary { op, .. } => {
            !matches!(op, setika_expr::BinaryOp::Div | setika_expr::BinaryOp::Pow)
                && e.children().into_iter().all(whole_numbers)
        }
        _ => false,
    }
}

/// Er `a` og `b` samme uttrykk (`2 - x` og `-x + 2`)? Avgjort av motoren, ikke med flyttall.
fn same_side(a: &Expr, b: &Expr) -> bool {
    let difference = Expr::binary(setika_expr::BinaryOp::Sub, a.clone(), b.clone());
    setika_cas::simplify(&difference).is_ok_and(|d| d == Expr::int(0))
}

/// Likningene i radens første svar: én likning, en liste av dem eller `a ∨ b`. Tom ellers.
fn answer_equations(dto: &CasRowDto) -> Vec<Expr> {
    fn collect(e: &Expr, out: &mut Vec<Expr>) {
        match e {
            Expr::Equation { .. } => out.push(e.clone()),
            Expr::List(items) => items.iter().for_each(|i| collect(i, out)),
            Expr::Binary { op: setika_expr::BinaryOp::Or, lhs, rhs } => {
                collect(lhs, out);
                collect(rhs, out);
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    if let Some(first) = dto.result.first()
        && let Ok(e) = setika_expr::parse(&first.value.text)
    {
        collect(&e, &mut out);
    }
    out
}

/// Likningen i `equations` som er linja `o` (i `x` og `y`): den har samme retning som linja, og
/// begge punktene linja er gitt ved oppfyller den, målt mot hvor fort likningen endrer seg bort
/// fra linja. Retningen sjekkes uten koordinatenes størrelse, så to tangenter langt ute ikke
/// treffer samme likning (C6), og bare ett entydig treff gir likningen.
pub(super) fn exact_line<'e>(equations: &'e [Expr], o: &GeoObject) -> Option<&'e Expr> {
    let setika_geo::GeoValue::Line(line) = &o.value else { return None };
    let l = line.linear();
    let along = l.dir.unit()?;
    let normal = along.perp();
    let points = [l.origin, l.origin + l.dir];
    let mut hits = equations.iter().filter(|e| {
        let Expr::Equation { lhs, rhs } = e else { return false };
        let at = |x: f64, y: f64| {
            let env = setika_expr::EmptyEnv;
            let env = setika_expr::BindVar { name: "x", value: x, parent: &env };
            let env = setika_expr::BindVar { name: "y", value: y, parent: &env };
            Some(setika_expr::eval_f64(lhs, &env).ok()? - setika_expr::eval_f64(rhs, &env).ok()?)
        };
        let Some(here) = at(l.origin.x, l.origin.y) else { return false };
        let Some(scale) = at(l.origin.x + normal.x, l.origin.y + normal.y)
            .map(|a| (a - here).abs())
            .filter(|s| *s > 0.0 && s.is_finite())
        else {
            return false;
        };
        let same_direction = at(l.origin.x + along.x, l.origin.y + along.y)
            .is_some_and(|a| (a - here).abs() <= 1e-6 * scale);
        same_direction
            && points.iter().all(|p| {
                at(p.x, p.y)
                    .is_some_and(|v| v.abs() <= 1e-9 * scale * (1.0 + p.x.abs() + p.y.abs()))
            })
    });
    let hit = hits.next()?;
    hits.next().is_none().then_some(hit)
}

/// Står det første svaret bare som kallet raden består av (`Skjæring(x^2, x + 2)`)?
fn echoes_command(c: &Construction, main: &GeoObject, dto: &CasRowDto) -> bool {
    let Some(first) = dto.result.first() else { return false };
    let called =
        c.definition_expr(main.id).ok().and_then(|e| match rows::value_of(&e, &main.name)? {
            Expr::Call { name, .. } => Some(name.clone()),
            _ => None,
        });
    matches!(
        (setika_expr::parse(&first.value.text), called),
        (Ok(Expr::Call { name, .. }), Some(called)) if rows::same_command(&name, &called)
    )
}

/// Sier svaret `text` et annet punkt enn objektet står på nå? Bare for punkter en kommando lager
/// (`Skjæring(f, l)`), der løsningen følger visningen. Tallene som kan leses, sammenlignes med
/// avrundingen svaret er skrevet med; står det noe annet (`(a, 2)`), er svaret ikke gammelt av det.
fn is_stale_point(c: &Construction, o: &GeoObject, text: &str) -> bool {
    let by_command = c
        .definition_expr(o.id)
        .is_ok_and(|e| matches!(e.assigned_value().unwrap_or(&e), Expr::Call { .. }));
    let (Some(p), Ok(Expr::Tuple(parts)), true) =
        (o.value.as_point(), setika_expr::parse(text), by_command)
    else {
        return false;
    };
    parts.iter().zip([p.x, p.y]).any(|(part, now)| {
        let Ok(v) = setika_expr::eval_f64(part, &setika_expr::EmptyEnv) else { return false };
        let written = to_text(part);
        let decimals = written
            .split_once('.')
            .map_or(0, |(_, rest)| rest.chars().take_while(char::is_ascii_digit).count());
        let tolerance = 0.5 * 10f64.powi(-i32::try_from(decimals).unwrap_or(9)) + 1e-9;
        (v - now).abs() > tolerance * (1.0 + now.abs())
    })
}

/// Har svaret `text` formen til verdien av `o`? `x = 0` er ikke verdien til et punkt, og en
/// likning er ikke verdien til en funksjon.
fn answers_value(c: &Construction, o: &GeoObject, text: &str) -> bool {
    if o.kind == ObjectKind::Function && text.starts_with('(') && text.contains(") :=") {
        return true;
    }
    // En likning uten løsninger er den tomme mengden.
    if text == "∅" {
        use ObjectKind as K;
        return matches!(o.kind, K::Surface | K::Conic | K::Circle);
    }
    let Ok(expr) = setika_expr::parse(text) else {
        // `2*x, x > 0` er en forskrift med definisjonsmengde, og leses bare som en definisjon.
        return o.kind == ObjectKind::Function && {
            let definition = format!("f({}) := {text}", function_params(c, o).join(", "));
            matches!(setika_expr::parse(&definition), Ok(Expr::Assign { params: Some(_), .. }))
        };
    };
    let statement = matches!(expr, Expr::Equation { .. } | Expr::Relation { .. });
    match o.shown_kind() {
        ObjectKind::Point | ObjectKind::Point3 => matches!(expr, Expr::Tuple(_)),
        ObjectKind::Vector | ObjectKind::Vector3 => expr.vector_items().is_some(),
        ObjectKind::Plane
        | ObjectKind::Sphere
        | ObjectKind::Surface
        | ObjectKind::Conic
        | ObjectKind::Circle
        | ObjectKind::Equation
        | ObjectKind::Inequality
        | ObjectKind::Line => statement,
        ObjectKind::List => matches!(expr, Expr::List(_)),
        _ => !statement && !matches!(expr, Expr::Tuple(_) | Expr::List(_)),
    }
}

/// Variablene i forskriften til funksjonen `o`.
fn function_params(c: &Construction, o: &GeoObject) -> Vec<String> {
    match c.definition_expr(o.id) {
        Ok(Expr::Assign { params: Some(params), .. }) => params,
        _ => vec!["x".to_owned()],
    }
}

/// `value` med navnet foran, slik en definisjon står: `A = (1, 2)`, `g(x) = x^2`, og for en
/// likning `c: x^2 + y^2 = 4`, som en definisjon av likningen skrives.
fn prefixed(c: &Construction, o: &GeoObject, value: &ValueDto) -> ValueDto {
    let name = to_latex(&Expr::symbol(o.name.clone()));
    let (text, latex) = match o.kind {
        ObjectKind::Function => {
            let params = function_params(c, o);
            // En delt forskrift svarer med `(x) := …` uten navn: navnet settes foran. Den deriverte
            // av en delt forskrift har navnet sitt fra før.
            let unnamed = format!("({}) :=", params.join(", "));
            let call = Expr::call(o.name.clone(), params.into_iter().map(Expr::symbol).collect());
            // Med ett unntakspunkt (`x ≠ 2`) vises den som én formel, med `=`.
            let own = to_text(&call);
            if value.text.strip_prefix(&own).is_some_and(|rest| {
                let rest = rest.trim_start();
                rest.starts_with(":=") || rest.starts_with("= ")
            }) {
                return value.clone();
            }
            if value.text.starts_with(&unnamed) {
                (o.name.clone(), name)
            } else {
                // `Hvis(x < 1, a, b)` svarer med bitene, og en delt forskrift skrives med `:=`.
                let split = format!("{own} := {}", value.text);
                let split = matches!(setika_expr::parse(&split),
                    Ok(Expr::Assign { pieces, .. }) if pieces.len() > 1);
                let sign = if split { ":=" } else { "=" };
                (format!("{own} {sign} "), format!("{} = ", to_latex(&call)))
            }
        }
        _ if is_equation(&value.text) => (format!("{}: ", o.name), format!("{name}: ")),
        _ => (format!("{} = ", o.name), format!("{name} = ")),
    };
    ValueDto { text: format!("{text}{}", value.text), latex: format!("{latex}{}", value.latex) }
}

fn is_equation(text: &str) -> bool {
    text == "∅"
        || setika_expr::parse(text)
            .is_ok_and(|e| matches!(e, Expr::Equation { .. } | Expr::Relation { .. }))
}

/// Svaret for `o` slik CAS-radene viser det, uten navnet foran. Viser ingen rad verdien (sidene i en
/// mangekant), regnes linjen som i en rad. `name` er navnet eleven ser.
pub(crate) fn lines_in_rows(
    c: &Construction,
    cas: &SymbolicCas,
    rows: &[Arc<CasRowDto>],
    o: &GeoObject,
    name: &str,
) -> Vec<ResultLine> {
    let named = |lines: &[ResultLine]| -> Vec<ResultLine> {
        lines.iter().filter_map(|line| without_name(c, o, name, line)).collect()
    };
    let id = o.id.0;
    for row in rows.iter().filter(|r| r.object == Some(id) || r.owns.contains(&id)) {
        let lines = named(&row.result);
        if !lines.is_empty() {
            return lines;
        }
        // Raden kan svare uten navnet: `M := Midtpunkt(A, B)` gir `(5/2, 4)`.
        if row.object == Some(id)
            && let Some(first) = row.result.first().filter(|l| answers_value(c, o, &l.value.text))
        {
            return vec![first.clone()];
        }
    }
    let own = object_line(c, cas, o, false);
    let lines = named(&own);
    if lines.is_empty() { own } else { lines }
}

/// Linjen `navn = verdi`, `navn ≈ verdi`, `navn: likning` eller `f(x) = …` uten navnet.
fn without_name(
    c: &Construction,
    o: &GeoObject,
    name: &str,
    line: &ResultLine,
) -> Option<ResultLine> {
    let head = match o.kind {
        ObjectKind::Function => Expr::call(
            name.to_owned(),
            function_params(c, o).into_iter().map(Expr::symbol).collect(),
        ),
        _ => Expr::symbol(name.to_owned()),
    };
    let text = line.value.text.strip_prefix(&to_text(&head))?;
    let latex = line.value.latex.strip_prefix(&to_latex(&head))?;
    let (sign, text, latex) = [
        (ResultSign::Equals, " = ", " = "),
        (ResultSign::Approx, " ≈ ", r" \approx "),
        (ResultSign::Gives, " := ", " = "),
        (ResultSign::Gives, ": ", r"\colon\ "),
        (ResultSign::Gives, ": ", ": "),
    ]
    .into_iter()
    .find_map(|(sign, t, l)| Some((sign, text.strip_prefix(t)?, latex.strip_prefix(l)?)))?;
    let mut bare = line.clone();
    result::set_value(&mut bare, ValueDto { text: text.to_owned(), latex: latex.to_owned() });
    if bare.sign != ResultSign::Approx {
        bare.sign = sign;
    }
    Some(bare)
}

/// Linjene for et objekt som står ved siden av svaret: navnet foran verdien, og desimalverdien
/// under når den eksakte formen ikke er den samme.
fn object_lines(
    c: &Construction,
    cas: &SymbolicCas,
    o: &GeoObject,
    decimal_first: bool,
) -> Vec<ResultLine> {
    if let Some(line) = space_line(c, o, decimal_first) {
        return vec![line];
    }
    let shown = object::dto(c, o, cas);
    let mut lines = shown.result;
    // Desimalformen er regnet med flyttall: en likning med avrundede tall står med ≈, ikke med
    // «gir», når den ikke er vist å være den eksakte (E100, samme regel som målene i R2).
    if let Some(decimal) = &shown.decimal_value
        && !shown.exact_value.as_ref().is_some_and(|e| result::shows_exactly(e, decimal))
    {
        // En linje står med svarrundingen, ikke med de ti sifrene Egenskaper viser (E145).
        let rounded = object::rounded_line_value(o).filter(|r| r.text != decimal.text);
        for line in lines.iter_mut().filter(|l| l.value.text == decimal.text) {
            if let Some(rounded) = &rounded {
                result::set_value(line, rounded.clone());
                line.sign = ResultSign::Approx;
            }
            if line.sign == ResultSign::Gives {
                line.sign = ResultSign::Approx;
            }
        }
    }
    if decimal_first && let Some(at) = lines.iter().position(|l| l.sign == ResultSign::Approx) {
        lines = vec![lines.swap_remove(at)];
    }
    match lines.first_mut() {
        Some(first) => {
            let value = prefixed(c, o, &first.value);
            result::set_value(first, value);
            if first.sign == ResultSign::Equals {
                first.sign = ResultSign::Gives;
            }
            lines
        }
        None => object_line(c, cas, o, decimal_first),
    }
}

/// Svarlinjen med [`object_value`]. En linje uten eksakt form står med svarrundingen, og med ≈
/// når siffer er falt bort, som andre desimalsvar (E121, E145). Et tall figuren måler (lengden av
/// et linjestykke, en bue, et volum) står med → bare når motoren har vist at det er den eksakte
/// formen, og den eksakte formen står først (#8 (d)). Aldri tom.
fn object_line(
    c: &Construction,
    cas: &SymbolicCas,
    o: &GeoObject,
    decimal_first: bool,
) -> Vec<ResultLine> {
    if let Some(line) = angle_line(c, cas, o).or_else(|| space_line(c, o, decimal_first)) {
        return vec![line];
    }
    let value = object_value(c, cas, o, decimal_first);
    if let Some(full) = object::decimal_value(o)
        && value.text == prefixed(c, o, &full).text
        && let Some(rounded) = object::rounded_line_value(o)
        && rounded.text != full.text
    {
        return vec![result::line(ResultSign::Approx, prefixed(c, o, &rounded))];
    }
    if let Some(measured) = measured_number(o) {
        // Tallet er regnet med flyttall i figuren. Det er bare vist å være svaret når motoren
        // avgjør at det er lik den eksakte formen; et tall som ser rundt ut, eller som ligger
        // innenfor en toleranse, står med ≈ (#8 (d)). Tallet står med svarrundingen, som andre
        // desimalsvar (D5); de ti sifrene i rommet er for Egenskaper (#8).
        // Har motoren den eksakte lengden, er avrundingen den eksakte lengden avrundet, ikke
        // figurens tall: et linjestykke mellom dårlig betingede punkter kan avvike (K2).
        let exact = rows::exact_length(c, o, cas).or_else(|| exact_area(c, o, measured, cas));
        let measured = exact
            .as_ref()
            .and_then(|e| setika_expr::eval_f64(e, &setika_expr::EmptyEnv).ok())
            .filter(|v| v.is_finite())
            .unwrap_or(measured);
        let bare = value.text.strip_prefix(&format!("{} = ", o.name)).unwrap_or(&value.text);
        let value = match bare.parse::<f64>() {
            Ok(_) => prefixed(c, o, &crate::format::Value::Number(measured).dto()),
            Err(_) => value,
        };
        let shown = value.text.strip_prefix(&format!("{} = ", o.name)).unwrap_or(&value.text);
        let proved = exact.as_ref().is_some_and(|e| result::same_value(e, shown));
        let sign = if proved { ResultSign::Gives } else { ResultSign::Approx };
        let line = result::line(sign, value);
        if let Some(exact) = exact.filter(|_| !decimal_first) {
            let exact = ValueDto { text: to_text(&exact), latex: to_latex(&exact) };
            let exact = result::line(ResultSign::Gives, prefixed(c, o, &exact));
            return if exact.value.text == line.value.text {
                vec![exact]
            } else {
                vec![exact, line]
            };
        }
        return vec![line];
    }
    // Bygger objektet på et punkt funnet numerisk, er tallene flyttall (#52). En linje gjennom
    // skrevne punkter (`Linje((0, 0), (1.0000000000001, 1))`) er avrundet når den eksakte likningen er
    // en annen enn den som står (#267).
    let shown = value.text.strip_prefix(&format!("{}: ", o.name)).unwrap_or(&value.text);
    let other = match rows::exact_line(c, o, cas) {
        Some(exact) => !result::same_value(&exact, shown),
        None => o.kind == ObjectKind::Line && rows::built_on_long_numbers(c, o.id),
    };
    let sign = match other || rows::found_numerically(c, o.id) {
        true => ResultSign::Approx,
        false => ResultSign::Gives,
    };
    vec![result::line(sign, value)]
}

/// Svarlinjen til en linje eller sirkel i rommet: eksakt når den har en eksakt form, ellers med
/// svarrundingen, og ≈ når siffer er falt bort (D374). `None` for andre objekter.
fn space_line(c: &Construction, o: &GeoObject, decimal_first: bool) -> Option<ResultLine> {
    if !matches!(o.shown_kind(), ObjectKind::Line3 | ObjectKind::Circle3) {
        return None;
    }
    let exact = if decimal_first { None } else { space::exact_text(c, o) };
    let (mut value, sign) = match exact {
        Some(exact) => (exact, ResultSign::Gives),
        None => {
            let value = object::rounded_line_value(o)?;
            let rounded =
                rows::found_numerically(c, o.id) || !space::shows_all_digits(&o.value, &value.text);
            (value, if rounded { ResultSign::Approx } else { ResultSign::Gives })
        }
    };
    // Linjen settes som en rad eleven skriver: `t [1, 1, 1]` uten gangetegn.
    if o.kind == ObjectKind::Line3
        && let Ok(written) = setika_expr::parse(&value.text)
    {
        value.latex = to_latex(&written);
    }
    Some(result::line(sign, prefixed(c, o, &value)))
}

/// Svarlinjen til en vinkel fra `Vinkel` (K1, K2): tallet med svarrundingen, i grader eller i
/// radianer slik vinkelen vises, og `=` bare når motoren har regnet vinkelen eksakt
/// ([`rows::exact_angle`]) og den er lik tallet som vises. Et helt antall grader i flyttall er ikke
/// et bevis: `atan2` gir 90° også for en vinkel litt under. Med den eksakte vinkelen er tallet den
/// avrundet, ikke figurens tall. `None` for andre objekter og for en vinkel skrevet med tall.
fn angle_line(c: &Construction, cas: &SymbolicCas, o: &GeoObject) -> Option<ResultLine> {
    if o.kind != ObjectKind::Angle || !rows::measured_angle(o) {
        return None;
    }
    let exact = rows::exact_angle(c, o, cas);
    let radians = exact
        .as_ref()
        .and_then(|e| setika_expr::eval_f64(e, &setika_expr::EmptyEnv).ok())
        .or_else(|| o.value.as_number())
        .filter(|v| v.is_finite())?;
    let radian_unit = crate::format::radians();
    let shown = crate::format::Value::Number(match radian_unit {
        true => radians,
        false => radians.to_degrees(),
    })
    .dto();
    let proved = exact.is_some_and(|exact| {
        let exact = match radian_unit {
            true => exact,
            false => Expr::binary(
                setika_expr::BinaryOp::Mul,
                exact,
                Expr::binary(
                    setika_expr::BinaryOp::Div,
                    Expr::int(180),
                    Expr::Constant(setika_expr::Constant::Pi),
                ),
            ),
        };
        result::same_value(&exact, &shown.text)
    });
    let value = match radian_unit {
        true => ValueDto {
            text: format!("{} rad", shown.text),
            latex: format!(r"{}\,\text{{rad}}", shown.latex),
        },
        false => ValueDto {
            text: format!("{}°", shown.text),
            latex: format!(r"{}^{{\circ}}", shown.latex),
        },
    };
    let sign = if proved { ResultSign::Gives } else { ResultSign::Approx };
    Some(result::line(sign, prefixed(c, o, &value)))
}

/// Arealet av en mangekant eller volumet av et legeme slik `Areal(p)` og `Volum(p)` gir det, når det
/// er eksakt.
fn exact_area(c: &Construction, o: &GeoObject, figure: f64, cas: &SymbolicCas) -> Option<Expr> {
    let op = match o.kind {
        ObjectKind::Polygon | ObjectKind::Polygon3 => MeasureOp::Area,
        ObjectKind::Solid => MeasureOp::Volume,
        _ => return None,
    };
    let area = commands::norwegian(Op::Measure(op));
    let call = Expr::call(area, vec![Expr::symbol(o.name.clone())]);
    rows::exact_measure(c, &call, figure, cas, &Definitions::new())
}

/// Tallet figuren måler for objektet, med flyttall: lengden av et linjestykke eller en bue,
/// arealet av en sektor eller en mangekant, volumet av et legeme.
fn measured_number(o: &GeoObject) -> Option<f64> {
    use setika_geo::GeoValue as V;
    use setika_geo::SpaceValue as S;
    match &o.value {
        V::Segment { start, end } => Some(start.distance(*end)),
        V::Arc(a) => Some(if a.sector { a.area() } else { a.length() }),
        V::Polygon(points) => setika_geo::geom::polygon_area(points),
        V::Space(S::Segment { a, b }) => Some(a.distance(*b)),
        V::Space(S::Polygon(points)) => setika_geo::space_polygon_area(points),
        V::Space(S::Solid(s)) => Some(s.volume()),
        _ => None,
    }
}

/// Objektet slik navnelappen viser det: `A = (1, 2)`, og `c: x^2 + y^2 = 4` for en likning.
fn object_value(
    c: &Construction,
    cas: &SymbolicCas,
    o: &GeoObject,
    decimal_first: bool,
) -> ValueDto {
    // Midtpunkt, sentrum og linje gjennom skrevne punkter står eksakt (`(5/2, 4)`, `y = -x/2 - 3/2`),
    // men ikke når svaret skal ha desimaler (numerisk modus).
    if !decimal_first && let Some(exact) = rows::plane_exact_value(c, o, cas) {
        let value = ValueDto { text: to_text(&exact), latex: to_latex(&exact) };
        return prefixed(c, o, &value);
    }
    // En liste eller kurve er definert med `navn := verdi`; verdien står etter navnet.
    let value = c.definition_expr(o.id).ok().and_then(|e| rows::value_of(&e, &o.name).cloned());
    let defined = value.as_ref().map(to_text);
    // Står teksten slik definisjonen skriver den, gir uttrykket LaTeX-en, så ord som `rådata` og
    // navn med flere bokstaver står som ett navn, ikke som bokstaver ganget sammen (E92).
    let latex_of = |text: &str| match &value {
        Some(v) if to_text(v) == text => to_latex(v),
        _ => setika_expr::parse(text).map_or_else(|_| text.to_owned(), |e| to_latex(&e)),
    };
    let written = labels::value_text(c, o).filter(|_| !o.kind.is_sampled());
    match if o.kind == ObjectKind::List { defined.or(written) } else { written.or(defined) } {
        Some(text) => prefixed(c, o, &ValueDto { latex: latex_of(&text), text }),
        None => {
            let text = labels::with_value(c, o);
            ValueDto { latex: latex_of(&text), text }
        }
    }
}
