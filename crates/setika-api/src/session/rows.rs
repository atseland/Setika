//! CAS-radene i økten: utregning, visning i grafikken og sletting.

use super::*;
use crate::{DeleteReport, RowForm};

/// Det som legges på de utregnede radene før de vises, i samme rekkefølge for økten og testene som
/// sammenligner med en ny utregning.
pub(crate) fn shown_rows(
    answers: &mut [std::sync::Arc<CasRowDto>],
    rows: &[Row],
    construction: &Construction,
    cas: &SymbolicCas,
    form: setika_doc::AnswerForm,
    names: &mut crate::cas::names::Names,
    above: Option<&crate::cas::rows::Above>,
) {
    // Gliderne radene eier, med verdiene de har nå; verdiene endrer ikke svarene.
    crate::cas::rows::slider_rows(answers, rows, construction);
    // Navnene grafikken viser, legges på etter det husket: punktene en CAS-kommando tegner
    // følger visningen, og den endrer ikke nøkkelen over (`cas/names.rs`).
    crate::cas::names::name_rows(answers, rows, construction, cas, form, names, above);
    // D374: et avrundet navn med en verdi har `≈` i selve svaret.
    crate::result::approximate_in_rows(answers, &mut names.approximated);
}

impl Session {
    pub(crate) fn cas_request(
        &mut self,
        id: u64,
        row: usize,
        text: &str,
        mode: CasMode,
    ) -> CasResult {
        if id == 0 {
            return self.cas_eval(row, text, mode);
        }
        // Tilbakerulling må aldri gjenåpne angregruppen til en avsluttet gest.
        self.end_gesture();
        let before = self.surface.construction.clone();
        setika_cas::cancellable(id, || self.cas_eval(row, text, mode)).unwrap_or_else(|| {
            self.surface.construction = before;
            self.surface.row_memo.take();
            self.surface.draw_cache.take();
            input_failure(msg!("cas.cancelled"), text)
        })
    }
    /// CAS-radene på den valgte flaten.
    pub fn cas_rows(&self) -> Vec<CasRowDto> {
        self.rows_of(&self.surface)
    }

    /// `text` som LaTeX matte-feltet kan redigere, lest med navnene en ny rad nederst ser
    /// (`input_to_latex`). `None` når teksten ikke kan leses eller ikke gir det samme tilbake.
    pub fn edit_latex(&self, text: &str) -> Option<String> {
        let construction = &self.surface.construction;
        let rows = document::rows(construction);
        let above = self.above();
        let locals = crate::cas::rows::locals_for(
            above.as_deref(),
            &rows,
            rows.len() + 1,
            construction,
            text,
        );
        crate::cas::rows::edit_latex(text, locals.context())
    }

    /// `text` tolket med navnene rad `row` (fra 1) ser av radene over seg, som da den ble regnet
    /// ut, med plassholdernavnet og radnummeret for hver `$n`.
    pub(crate) fn parse_input(
        &self,
        row: usize,
        text: &str,
    ) -> Option<(Expr, Vec<(String, usize)>)> {
        let construction = &self.surface.construction;
        let rows = document::rows(construction);
        let above = self.above();
        let locals = crate::cas::rows::locals_for(above.as_deref(), &rows, row, construction, text);
        crate::cas::rows::parse_input(text, locals.context())
    }

    /// CAS-radene på flaten `kind`, den valgte eller den parkerte.
    pub fn cas_rows_of(&self, kind: SurfaceKind) -> Vec<CasRowDto> {
        self.rows_of(self.surface_of(kind))
    }

    fn rows_of(&self, surface: &Surface) -> Vec<CasRowDto> {
        self.shared_rows_of(surface).into_iter().map(std::sync::Arc::unwrap_or_clone).collect()
    }

    /// CAS-radene på den valgte flaten, delt med det som er husket: en rad som er den samme som
    /// sist, er den samme `Arc` (`ui_snapshot` gjenbruker da JSON-en, E10).
    pub(crate) fn shared_cas_rows(&self) -> Vec<std::sync::Arc<CasRowDto>> {
        self.shared_rows_of(&self.surface)
    }

    fn shared_rows_of(&self, surface: &Surface) -> Vec<std::sync::Arc<CasRowDto>> {
        let settings = &self.frame.settings;
        let construction = &surface.construction;
        let stamp = crate::cas::rows::Stamp {
            generation: surface.generation,
            revision: construction.revision(),
            frame: self.frame_revision,
            degrees: construction.degrees(),
            rounding: settings.rounding,
            answer_form: settings.answer_form,
            angle_unit: settings.angle_unit,
            language: self.language,
        };
        let _format = self.format_scope();
        let rows = document::rows(construction);
        let form = settings.answer_form;
        let mut memo = surface.row_memo.borrow_mut();
        let mut answers = memo.get(stamp, &rows, construction, &self.cas, form);
        let above = memo.above(surface.generation);
        shown_rows(
            &mut answers,
            &rows,
            construction,
            &self.cas,
            form,
            memo.names(),
            above.as_deref(),
        );
        memo.tell_cells(&mut answers, construction);
        answers
    }

    /// Det en ny rad nederst på den valgte flaten ser, husket fra forrige gjennomgang.
    fn above(&self) -> Option<std::sync::Arc<crate::cas::rows::Above>> {
        self.surface.row_memo.borrow().above(self.surface.generation)
    }

    /// Endre radene og objektene de viser, som ett angresteg.
    pub(super) fn change_rows(
        &mut self,
        mut rows: Vec<Row>,
        f: impl FnOnce(&mut Construction, &mut Vec<Row>) -> Result<(), GeoError>,
    ) -> Result<(), GeoError> {
        self.surface.construction.transaction(|c| {
            let ranges = crate::cas::rows::slider_ranges(&document::rows(c), c);
            // Radene lagres først, så objektene bygges mot den nye teksten.
            f(c, &mut rows)?;
            c.retain_resting(&rows.iter().filter_map(|r| r.graphics).collect());
            c.set_rows(rows.iter().map(document::text_row).collect());
            // En kurve med ny definisjonsmengde gir punktene på den nye grenser (B27).
            crate::cas::rows::follow_ranges(c, &rows, &ranges)
        })
    }

    /// #48 (D379): en definisjonsrad utregningen avviser
    /// (`cas/rows/memo.rs::REFUSING`), eier ikke navnet, og en avvist rad som lykkes igjen, eier
    /// det igjen. Radene regnes ut som grensesnittet ville gjort; stemmer merket `Row::refused`
    /// med svaret i alle radene, er det alt, og svarene er husket til grensesnittet spør. Ellers
    /// settes merket på alle radene som avviker, figuren synkes fra hver av dem, og radene regnes
    /// ut på nytt. Kalles i angresteget til handlingen, så angre tar alt.
    pub(crate) fn settle_refusals(&mut self) {
        // Hver gjennomgang setter merket på alle radene som avviker. En ny gjennomgang trengs bare
        // når et merke endrer svaret på en rad under, så taket stopper bare en ring.
        for _ in 0..=document::rows(&self.surface.construction).len() {
            let _ = self.shared_cas_rows();
            let verdict = self.surface.row_memo.borrow().refusals(self.surface.generation);
            let Some(verdict) = verdict else { return };
            let rows = document::rows(&self.surface.construction);
            let changed: Vec<usize> = (0..rows.len().min(verdict.len()))
                .filter(|&at| rows[at].refused != verdict[at])
                .collect();
            if changed.is_empty() {
                return;
            }
            let _ = self.change_rows(rows, |c, rows| {
                // Alle merkene settes før figuren synkes, så hver sync ser de nye.
                let before: Vec<Row> = changed.iter().map(|&at| rows[at].clone()).collect();
                for &at in &changed {
                    rows[at].refused = verdict[at];
                }
                for (&at, before) in changed.iter().zip(&before) {
                    crate::cas::rows::sync_rewritten(c, rows, at + 1, Some(before));
                    // Eier raden navnet igjen, tegnes den som en ny rad ved Enter; avvist hadde
                    // den ikke noe objekt å vise eller skjule.
                    // Avvist slipper den navnet: den første raden under som definerer det og ikke
                    // har noe objekt, tegnes som ved Enter.
                    let next = match before.refused {
                        true => Some(at),
                        false => {
                            let name = crate::cas::rows::defined_name(&rows[at].input);
                            (at + 1..rows.len()).find(|&r| {
                                name.is_some()
                                    && crate::cas::rows::defined_name(&rows[r].input) == name
                            })
                        }
                    };
                    if let Some(r) = next.filter(|&r| rows[r].object(c).is_none()) {
                        crate::cas::rows::show_on_enter(c, rows, r + 1, None, None);
                        if rows[r].graphics.is_some() {
                            crate::cas::rows::sync(c, rows, r + 2);
                        }
                    } else if before.refused {
                        // Raden fikk tilbake objektet den ventet med: det som bygde på det, tegnes
                        // også igjen (#275).
                        crate::cas::rows::sync_waiting(c, rows, at + 2);
                    }
                }
                Ok(())
            });
        }
    }

    fn check_row(&self, saved: &Row, row: usize, rows: &[Row]) -> Result<(), Box<CasResult>> {
        // Et deloppgavemerke (`b)`) lagres som det er, uten å tolkes.
        if crate::assignments::subtasks::marker(&saved.input).is_some() {
            return Ok(());
        }
        let above = self.above();
        let locals = crate::cas::rows::locals_for(
            above.as_deref(),
            rows,
            row,
            &self.surface.construction,
            &saved.input,
        );
        crate::cas::rows::parse_row(saved, row, &self.surface.construction, &locals)
            .map(drop)
            .map_err(|e| row_failure(&saved.input, e))
    }

    fn row_result(&self, row: usize) -> CasResult {
        CasResult::Ok { row: Box::new(self.cas_rows().swap_remove(row - 1)) }
    }

    /// Svaret på rad `row` etter merkene utregningen setter (#48, [`Self::settle_refusals`]),
    /// så svaret har objektene raden har etter dem. Bare i angresteget til en skrevet rad.
    fn settled_result(&mut self, row: usize) -> CasResult {
        self.settle_refusals();
        self.row_result(row)
    }

    /// Skriv rad `row` (fra 1) og regn den ut. Et nummer etter siste rad legger til en ny.
    pub fn cas_eval(&mut self, row: usize, text: &str, mode: CasMode) -> CasResult {
        self.cas_eval_including(row, text, mode, None)
    }

    /// Som [`Self::cas_eval`]; en ny rad får ●/○-valget `included` (en rad som flyttes, tar
    /// valget med seg). En rad som finnes, beholder sitt.
    fn cas_eval_including(
        &mut self,
        row: usize,
        text: &str,
        mode: CasMode,
        included: Option<bool>,
    ) -> CasResult {
        // Enter på en rad uten endring: en referanse til en slettet rad står slettet, og viser ikke
        // til raden som har flyttet opp (#163). Eleven ser `$1`, raden har `$01`.
        let kept = text
            .contains('$')
            .then(|| document::rows(&self.surface.construction))
            .and_then(|rows| rows.get(row.wrapping_sub(1)).map(|r| r.input.clone()))
            .filter(|input| crate::cas::rows::unchanged_with_gone(input, text));
        let text = kept.as_deref().unwrap_or(text);
        // Et eget verktøy skrevet som tekst (`Normalen(A, B)`) lager objekter, og de får rader
        // (M14). Raden som ble skrevet, blir ikke stående som tekst.
        let mut made = None;
        let result = self.with_row_write(|s| {
            let custom = s.eval_custom_at(text, Some(row));
            match custom {
                Some(InputResult::Ok { object }) => {
                    made = Some(ObjectId(object.id));
                    None
                }
                Some(InputResult::Error { error, start, end }) => {
                    Some(CasResult::Error { error, start, end })
                }
                None => Some(s.write_row(row, text, mode, included, None)),
            }
        });
        if let (None, Some(id)) = (&result, made) {
            let rows = document::rows(&self.surface.construction);
            // Raden til første utdata; ellers den siste, siden nye rader kommer på slutten.
            let at = rows.iter().position(|r| r.graphics == Some(id)).or(rows.len().checked_sub(1));
            return match at {
                Some(at) => self.row_result(at + 1),
                None => input_failure(msg!("notFound"), text),
            };
        }
        result.unwrap_or_else(|| input_failure(msg!("notFound"), text))
    }

    /// Legg deloppgavemerket `letter)` (bokstavlista, D347) til nederst på den valgte flaten, i ett
    /// angresteg. Motoren velger raden, så grensesnittet aldri sender et radnummer som kan peke på
    /// en rad som er kommet tilbake med gjør om (review F1).
    ///
    /// En bokstav som alt har merke i CAS (2D eller 3D), avvises, så to raske valg av samme bokstav
    /// ikke gir to like merker. Et merke eleven skriver selv på en rad, følger de vanlige reglene.
    pub fn cas_add_subtask(&mut self, letter: char) -> CasResult {
        let text = format!("{letter})");
        if self.cas_letters().contains(&letter) {
            return input_failure(msg!("cas.subtaskInUse", letter = letter.to_string()), &text);
        }
        let row = document::rows(&self.surface.construction).len() + 1;
        self.cas_eval(row, &text, CasMode::Exact)
    }

    /// `form`: svarformen knappen har valgt (`cas_cycle`); uten den står `flipped` når teksten og
    /// modusen er de samme, og raden husker ingen kommando.
    fn write_row(
        &mut self,
        row: usize,
        text: &str,
        mode: CasMode,
        new_included: Option<bool>,
        form: Option<Form>,
    ) -> CasResult {
        let mut rows = document::rows(&self.surface.construction);
        let row = row.clamp(1, rows.len() + 1);
        let text = match crate::cas::rows::copy_outputs(
            text,
            row,
            &rows,
            &self.surface.construction,
            self.cas(),
        ) {
            Ok(text) => text,
            Err(e) => return *row_failure(text, e),
        };
        // `Punkt(r)` på en kurve skrives om til `Punkt(r(a))`, med en glider raden eier (B27).
        let on_curve =
            crate::cas::rows::curve_point(&rows, row, &self.surface.construction, &text, mode);
        let text = on_curve.as_ref().map_or(text, |p| p.input.clone());
        let graphics = rows.get(row - 1).and_then(|r| r.graphics);
        // Gliderne hører til raden, ikke til teksten.
        let sliders = rows.get(row - 1).map(|r| r.sliders.clone()).unwrap_or_default();
        // Valget gjelder inntastingen det ble gjort for. Bytter bare svarformen (`form`, knappen
        // til høyre), er inntastingen den samme, og valget står.
        let interpretation = rows
            .get(row - 1)
            .filter(|r| r.input == text && (r.mode == mode || form.is_some()))
            .and_then(|r| r.interpretation);
        let same = rows.get(row - 1).filter(|r| r.input == text && r.mode == mode);
        let Form { flipped, long_exact, kept_from } = form.unwrap_or(Form {
            flipped: same.is_some_and(|r| r.flipped),
            long_exact: same.is_some_and(|r| r.long_exact),
            kept_from: same.and_then(|r| r.kept_from),
        });
        // ●/○ hører til raden, ikke til teksten: valget står når raden skrives om.
        let included = rows.get(row - 1).map_or(new_included, |r| r.included);
        let saved = Row {
            input: text.clone(),
            mode,
            graphics,
            interpretation,
            flipped,
            long_exact,
            kept_from,
            included,
            sliders,
            // Merket følger raden; `sync_rewritten` setter og fjerner det etter omskrivingen.
            hidden_by_engine: rows.get(row - 1).is_some_and(|r| r.hidden_by_engine),
            // En ny tekst lager andre objekter.
            hidden_companions: same.map(|r| r.hidden_companions.clone()).unwrap_or_default(),
            // #48: samme tekst er samme utregning; en ny tekst prøves på nytt.
            refused: same.is_some_and(|r| r.refused),
        };
        if let Err(result) = self.check_row(&saved, row, &rows) {
            return *result;
        }
        let before = rows.get(row - 1).cloned();
        let old_rows = rows.clone();
        let to_marker = saved.is_marker();
        let mut above = self.above();
        match rows.get_mut(row - 1) {
            Some(existing) => *existing = saved,
            None => rows.push(saved),
        }
        let stored = self.change_rows(rows, |c, rows| {
            let names = crate::cas::rows::auto_names::Before::new(c, &old_rows);
            c.reserve_names(crate::cas::rows::defined_names(rows));
            // Et navn eleven skriver, går foran et automatisk navn (D363), i samme angresteg. Det
            // som er husket om radene over, kjenner det gamle navnet.
            if crate::cas::rows::give_way(c, rows, row, above.as_deref())? {
                above = None;
            }
            if let Some(id) = rows[row - 1].graphics {
                if to_marker {
                    // Objektet går med raden, men følgesvennene (de andre løsningene, sidene)
                    // finnes ut fra den gamle teksten (review F3). Bygger andre på det, står det
                    // skjult, og merket holder på det (`Row::parked`, review F2).
                    if before.as_ref().is_some_and(|b| !b.is_marker()) {
                        crate::cas::rows::withdraw(c, &old_rows, id)?;
                    }
                    rows[row - 1].graphics = c.get(id).map(|_| id);
                } else if before.as_ref().is_some_and(Row::is_marker) {
                    // Et merke skrevet tilbake til samme navn tar det skjulte objektet igjen;
                    // ellers slippes det, og raden lages som ny.
                    let same_name =
                        crate::cas::rows::graphics_source(rows, row, c).is_ok_and(|e| {
                            matches!(&e, Expr::Assign { name, .. }
                            if c.get(id).is_some_and(|o| o.name == *name))
                        });
                    if !same_name {
                        rows[row - 1].graphics = None;
                    }
                }
            }
            // Det raden laget i tillegg, finnes bare så lenge kallet står (S44 R3).
            let companions = old_rows
                .get(row - 1)
                .and_then(|r| r.graphics)
                .map(|id| crate::cas::rows::companions(c, &old_rows, id))
                .unwrap_or_default();
            let drawn = crate::cas::rows::drawn_kinds(c, rows, row);
            // Radene under ser bare det raden gir (R-b), så de regnes ut på nytt (R-c).
            crate::cas::rows::sync_rewritten(c, rows, row, before.as_ref());
            // Nevner raden ikke lenger navnet eleven skrev, gir den det fra seg, og radene under
            // regnes ut med navnet ledig (#11).
            if !to_marker && crate::cas::rows::give_up_name(c, rows, row, &old_rows, &companions)? {
                above = None;
                crate::cas::rows::sync(c, rows, row + 1);
            }
            crate::cas::rows::drop_undrawn(c, rows, &drawn);
            crate::cas::rows::drop_hidden(c, rows, row, &drawn)?;
            // Gliderne raden ikke bruker lenger, går med (G1).
            crate::cas::rows::drop_unused_sliders(c, rows, row)?;
            if let Some(point) = &on_curve {
                crate::cas::rows::place_slider(c, rows, row, point)?;
            }
            // Objektet merket holdt skjult, vises igjen med følgesvennene.
            if let Some(id) = before.as_ref().and_then(Row::parked)
                && rows[row - 1].shown_id() == Some(id)
            {
                for o in std::iter::once(id).chain(crate::cas::rows::companions(c, rows, id)) {
                    c.set_visible(o, true)?;
                }
            }
            // Det som kan tegnes, vises med en gang, som del av samme angresteg.
            let had = rows[row - 1].graphics;
            crate::cas::rows::show_on_enter(c, rows, row, before.as_ref(), above.as_deref());
            // Laget raden objektet nå, får radene under som venter på navnet, sitt tilbake
            // (`Skjæring(l, y = 1)` når `2x + 3` skrives tilbake til `y = 2x`, review S24 F1).
            if had.is_none() && rows[row - 1].graphics.is_some() {
                crate::cas::rows::sync(c, rows, row + 1);
            } else {
                crate::cas::rows::sync_waiting(c, rows, row + 1);
            }
            for below in row + 1..=rows.len() {
                crate::cas::rows::drop_unused_sliders(c, rows, below)?;
            }
            // Har eleven skrevet navnet objektet har (`(1, 2)` skrevet om til `A := (1, 2)`), viker
            // det ikke lenger (D363). Bare når teksten er endret: å bytte svarform (`cas_cycle`)
            // skriver raden med samme tekst, og verktøyets navn er fortsatt motorens.
            if before.as_ref().is_none_or(|b| b.input != rows[row - 1].input) {
                crate::cas::rows::mark_written(c, rows, row, above.as_deref())?;
            }
            crate::cas::rows::auto_names::settle(c, rows, &names)
        });
        match stored {
            Ok(()) => self.settled_result(row),
            Err(e) => input_failure(geo_error(&e, None), &text),
        }
    }

    /// Vis en CAS-rad i grafikken, eller fjern den derfra. Navn raden bruker uten at de er
    /// definert, avvises og navngis.
    pub fn cas_show(&mut self, row: usize, shown: bool) -> CasResult {
        self.cas_show_with(row, shown, Sliders::Reject)
    }

    /// Som [`Self::cas_show`], men navn som ikke er definert, blir glidere hvis `sliders` sier
    /// det.
    pub fn cas_show_with(&mut self, row: usize, shown: bool, sliders: Sliders) -> CasResult {
        // Raden er kilden: gliderne som lages, får egne rader, men ingen rad skrives om etter
        // objektet sitt, som har gliderens indre navn (`r_r1`) i definisjonen (#44, D364).
        self.with_row_write(|s| s.show_row(row, shown, sliders))
    }

    fn show_row(&mut self, row: usize, shown: bool, sliders: Sliders) -> CasResult {
        let rows = document::rows(&self.surface.construction);
        if row == 0 || row > rows.len() {
            return input_failure(msg!("cas.unknownRowUnnamed"), "");
        }
        let text = rows[row - 1].input.clone();
        let known: std::collections::BTreeSet<ObjectId> =
            self.surface.construction.objects().map(|o| o.id).collect();
        let mut added = 0;
        let done = self.change_rows(rows, |c, rows| {
            match (shown, sliders) {
                // «Lag glidere» gir raden egne glidere (G1); ingen andre rader ser dem.
                (true, Sliders::Create) => {
                    let names = crate::cas::rows::undefined_in(&mut c.clone(), rows, row, None);
                    crate::cas::rows::make_sliders(c, rows, row, &names, None)?;
                }
                _ => crate::cas::rows::set_shown(c, rows, row, shown, None)?,
            }
            // Objekter som ble laget og ingen rad eier, får rader rett over raden som spurte (Q10).
            // Gliderne fra «Lag glidere» eies av raden og får ingen.
            let made: Vec<ObjectId> =
                c.objects().map(|o| o.id).filter(|id| !known.contains(id)).collect();
            let own = rows[row - 1].graphics;
            let made: Vec<ObjectId> = made.into_iter().filter(|id| Some(*id) != own).collect();
            added = crate::cas::rows::give_rows_above(c, rows, row, &made);
            // Gliderne og det som nå vises, endrer hva grafene under binder (M2).
            crate::cas::rows::sync(c, rows, row + added + 1);
            Ok(())
        });
        match done {
            Ok(()) => self.settled_result(row + added),
            Err(e) => input_failure(geo_error(&e, None), &text),
        }
    }

    /// Velg om rad `row` (fra 1) er en definisjon eller en likning, eller fjern valget (`None`) så
    /// reglene gjelder igjen. Inntastingen er uendret; valget er ett angresteg.
    pub fn cas_interpret(&mut self, row: usize, choice: Option<Interpretation>) -> CasResult {
        self.end_gesture();
        let mut rows = document::rows(&self.surface.construction);
        if row == 0 || row > rows.len() {
            return input_failure(msg!("cas.unknownRowUnnamed"), "");
        }
        let text = rows[row - 1].input.clone();
        rows[row - 1].interpretation = choice;
        match self.change_rows(rows, |c, rows| {
            crate::cas::rows::sync(c, rows, row);
            Ok(())
        }) {
            Ok(()) => self.settled_result(row),
            Err(e) => input_failure(geo_error(&e, None), &text),
        }
    }

    /// Gjør den nektede raden `row` (fra 1) om til en sjekk (`a = 3` blir `a == 3`). `input` er
    /// teksten eleven så på knappen: er raden ikke lenger akkurat den (en rad over er slettet, eller
    /// raden er skrevet om) eller ikke nektet lenger, endres ingenting, og svaret er raden som den
    /// står nå. Omskrivingen er en vanlig redigering av raden (`cas_eval`), så den er ett angresteg.
    /// Sjekken svarer sann eller usann uansett hvilken modus den nektede raden ble skrevet i.
    pub fn cas_check(&mut self, row: usize, input: &str) -> CasResult {
        let rows = document::rows(&self.surface.construction);
        let Some(saved) = row.checked_sub(1).and_then(|i| rows.get(i)) else {
            return input_failure(msg!("cas.unknownRowUnnamed"), "");
        };
        if saved.input != input || !self.cas_rows()[row - 1].can_check {
            return self.row_result(row);
        }
        match setika_expr::as_check(&saved.input) {
            Some(text) => self.cas_eval(row, &text, CasMode::Exact),
            None => self.row_result(row),
        }
    }

    /// Bytt svaret i rad `row` (fra 1) til den andre formen enn dokumentets svarform, eller
    /// tilbake. Valget lagres på raden og er ett angresteg.
    pub fn cas_flip(&mut self, row: usize) -> CasResult {
        self.end_gesture();
        let mut rows = document::rows(&self.surface.construction);
        if row == 0 || row > rows.len() {
            return input_failure(msg!("cas.unknownRowUnnamed"), "");
        }
        let shown = self.cas_rows().swap_remove(row - 1);
        let saved = &mut rows[row - 1];
        let text = saved.input.clone();
        // Et langt svar står som desimaltall uten at raden er byttet, så formen settes mot det som
        // vises. Ber eleven om det eksakte, gjelder det også når svaret blir langt siden (D81).
        saved.flipped = shown.decimal_by_default == shown.showing_decimal;
        saved.long_exact = shown.showing_decimal;
        match self.change_rows(rows, |_, _| Ok(())) {
            Ok(()) => self.row_result(row),
            Err(e) => input_failure(geo_error(&e, None), &text),
        }
    }

    /// Knappen til høyre i rad `row` (fra 1): gå til neste form svaret kan stå i, rundt
    /// = → ≈ → ✓ → = (D337, `cas::rows::form`). = ↔ ≈ bytter bare visningen (`cas_flip`). Til ✓
    /// beholdes raden uregnet og husker kommandoen den hadde; fra ✓ regnes den ut igjen med
    /// kommandoen (eller eksakt) og vises eksakt. Kan formen ikke byttes, endres ingenting. Ett
    /// angresteg.
    pub fn cas_cycle(&mut self, row: usize) -> CasResult {
        self.end_gesture();
        let rows = document::rows(&self.surface.construction);
        let Some(saved) = row.checked_sub(1).and_then(|i| rows.get(i)).cloned() else {
            return input_failure(msg!("cas.unknownRowUnnamed"), "");
        };
        let dtos = self.cas_rows();
        let Some(form) = dtos[row - 1].form.clone() else { return self.row_result(row) };
        let Some(next) = form.next else { return self.row_result(row) };
        let numeric = saved.mode == CasMode::Numeric;
        let (mode, form) = match (form.now, next) {
            (_, RowForm::Keep) => {
                let kept_from =
                    crate::cas::rows::form::is_command(saved.mode).then_some(saved.mode);
                (CasMode::Keep, Form { flipped: false, long_exact: false, kept_from })
            }
            (RowForm::Keep, _) | (RowForm::Decimal, RowForm::Exact)
                if numeric || saved.mode == CasMode::Keep =>
            {
                // Raden regnes ut på nytt og skal vise det eksakte svaret: byttet (`flipped`)
                // settes mot formen raden ellers ville fått (dokumentets svarform, `$n`). Også et
                // langt svar skal stå eksakt.
                let flipped = dtos[row - 1].decimal_by_default;
                let mode = saved.kept_from.filter(|_| !numeric).unwrap_or(CasMode::Exact);
                (mode, Form { flipped, long_exact: true, kept_from: None })
            }
            _ => return self.cas_flip(row),
        };
        let text = saved.input;
        self.with_row_write(|s| s.write_row(row, &text, mode, None, Some(form)))
    }

    /// Ta rad `row` (fra 1) på den valgte flaten med i besvarelsen (●) eller ut av den (○). Er
    /// valget det regelen ville gitt (`answers::included_by_rule`), glemmes det, så regelen gjelder
    /// igjen. `input` er teksten eleven så: står raden ikke lenger slik, endres ingenting, og
    /// svaret er raden som den står nå. Ett angresteg.
    pub fn cas_include(&mut self, row: usize, input: &str, included: bool) -> CasResult {
        self.end_gesture();
        let mut rows = document::rows(&self.surface.construction);
        let Some(index) = row.checked_sub(1).filter(|&i| i < rows.len()) else {
            return input_failure(msg!("cas.unknownRowUnnamed"), "");
        };
        if rows[index].input != input || rows[index].is_marker() {
            return self.row_result(row);
        }
        let by_rule = crate::assignments::answers::included_by_rule(&self.cas_rows()[index]);
        let choice = (included != by_rule).then_some(included);
        if rows[index].included == choice {
            return self.row_result(row);
        }
        rows[index].included = choice;
        match self.change_rows(rows, |_, _| Ok(())) {
            Ok(()) => self.row_result(row),
            Err(e) => input_failure(geo_error(&e, None), input),
        }
    }

    /// Flytt rad `row` (fra 1) i 2D til sist i 3D, og velg 3D. Bare en rad som tilbyr det
    /// (`RowOfferDto::MoveToSpace`) kan flyttes; en annen gir `cas.cannotMove`. Raden leses på
    /// planet uansett hvilken flate som er valgt.
    ///
    /// Det er to angresteg, ett på hver flate: 3D får raden (og angres der), 2D mister den (og får
    /// den igjen ved å angre der). Raden regnes ut i 3D før noe skrives (rommet nekter den, navnet
    /// er tatt), så en rad som ikke passer der, blir stående i 2D med begge flater urørt. Raden
    /// tilbys bare når den ikke leser et navn fra 2D og ingen andre rader bygger på den (se
    /// `crate::cas::rows::can_move`), så flyttingen endrer ikke hva noen rad betyr.
    pub fn cas_move_to_space(&mut self, row: usize) -> Result<(), Message> {
        let moving = self.on_plane(|s| {
            s.end_gesture();
            // Tilbudet er det eleven så (Codex F3). De huskede radene er de samme som en ny
            // utregning av alle (debug-bygg sammenligner hver gjennomgang med en full), så
            // flyttingen regner ikke ut alle radene på nytt (E10).
            let rows = s.cas_rows();
            let found = row.checked_sub(1).and_then(|i| rows.get(i))?;
            (found.offer == Some(crate::RowOfferDto::MoveToSpace)).then(|| {
                let saved = document::rows(&s.surface.construction).swap_remove(row - 1);
                Row { graphics: None, interpretation: None, sliders: Vec::new(), ..saved }
            })
        });
        let Some(moved) = moving else { return Err(msg!("cas.cannotMove")) };
        // Raden som den står i 3D: sist, uten objekt og uten valg som hørte til 2D. Den regnes ut
        // der før noe skrives (rommet nekter den, navnet er tatt), så en rad som ikke fungerer i
        // 3D, blir stående i 2D uten at noen av flatene er endret.
        let fitted = self.on_surface(SurfaceKind::Space, |s| {
            let _format = s.format_scope();
            let rows = document::rows(&s.surface.construction);
            let form = s.frame.settings.answer_form;
            crate::cas::rows::fits_surface(&rows, &moved, &s.surface.construction, &s.cas, form)
        });
        fitted?;
        let appended = self.on_surface(SurfaceKind::Space, |s| {
            let next = document::rows(&s.surface.construction).len() + 1;
            // ●/○ går med raden, i samme angresteg som den legges til.
            s.cas_eval_including(next, &moved.input, moved.mode, moved.included)
        });
        match appended {
            CasResult::Error { error, .. } => return Err(error.into()),
            // Skulle raden likevel stå med feil, rulles 3D tilbake før 2D er rørt.
            CasResult::Ok { row: made } if made.error.is_some() => {
                self.on_surface(SurfaceKind::Space, Session::undo);
                return Err(made.error.map_or_else(|| msg!("cas.cannotMove"), Into::into));
            }
            CasResult::Ok { .. } => {}
        }
        // Raden står i 3D; nå fjernes den fra 2D, med alt den hadde laget der.
        if self.on_plane(|s| s.cas_delete_reporting(row)).is_none() {
            self.on_surface(SurfaceKind::Space, Session::undo);
            return Err(msg!("cas.cannotMove"));
        }
        self.set_surface(SurfaceKind::Space);
        Ok(())
    }

    /// Objektene et verktøy nettopp har laget, blir en ny CAS-rad som viser hovedobjektet. Gir
    /// objektene som står igjen.
    pub(crate) fn adopt(
        &mut self,
        created: &[ObjectId],
        units_per_px: f64,
        keep_all: bool,
    ) -> Result<Vec<ObjectId>, GeoError> {
        let mut kept = Vec::new();
        let rows = document::rows(&self.surface.construction);
        self.change_rows(rows, |c, rows| {
            kept = crate::cas::rows::adopt(c, rows, created, units_per_px, keep_all)?;
            Ok(())
        })?;
        Ok(kept)
    }

    /// Etter at punkter er dratt eller en glider er flyttet: radene som viser et fritt punkt, får de
    /// nye koordinatene. `dragged` er punktene eleven drar.
    pub(crate) fn follow_points(&mut self, dragged: &Dragged) {
        let mut rows = document::rows(&self.surface.construction);
        crate::cas::rows::add_missing_solutions(&mut self.surface.construction, &rows);
        // `Skjæring(f, y = a)` uten punkter der raden ble skrevet: den tegnes når de finnes.
        if rows.iter().any(crate::cas::rows::waits_for_solutions) {
            let _ = self.change_rows(rows, |c, rows| {
                crate::cas::rows::sync_solutions(c, rows);
                Ok(())
            });
            rows = document::rows(&self.surface.construction);
        }
        let c = &self.surface.construction;
        let Some(first) = crate::cas::rows::follow_points(c, &mut rows, dragged) else {
            return;
        };
        // Grafene som bruker svaret på den endrede raden (`$n`), er laget av teksten den ga
        // (R-c, M2). De andre binder seg til objektet og følger det selv.
        let _ = self.change_rows(rows, |c, rows| {
            crate::cas::rows::sync_references(c, rows, first + 1);
            Ok(())
        });
    }

    /// Teksten som gjør verdiene til gliderne raden eier (G1) til en ny definisjon, f.eks.
    /// `g(x) := Bytt(f(x); a = 3, k = 2)`, med neste ledige funksjonsnavn og desimalpunktum. Raden
    /// kjøres ikke; grensesnittet legger teksten i inntastingsfeltet. `cas.noRowSliders` når raden
    /// ikke eier glidere.
    pub fn cas_use_values(&self, row: usize) -> Result<String, Message> {
        let rows = document::rows(&self.surface.construction);
        crate::cas::rows::use_values_text(&self.surface.construction, &rows, row)
    }

    /// Fjern en CAS-rad, se [`Self::cas_delete_reporting`]. `false` når raden ikke finnes.
    pub fn cas_delete(&mut self, row: usize) -> bool {
        self.cas_delete_reporting(row).is_some()
    }

    /// Fjern en CAS-rad med objektet den viser, alt som bygger på det, og radene som viser det
    /// (C5), som ett angresteg. Radene etter får nye numre. Rapporten sier hva
    /// som gikk med, til meldingen med angre. `None` når raden ikke finnes eller ikke kunne slettes.
    pub fn cas_delete_reporting(&mut self, row: usize) -> Option<DeleteReport> {
        self.end_gesture();
        let rows = document::rows(&self.surface.construction);
        if row == 0 || row > rows.len() {
            return None;
        }
        let removal = crate::cas::rows::removal(&self.surface.construction, &rows, row);
        let waiting = crate::cas::rows::waiting(&self.surface.construction, &rows, &removal.rows);
        // Slettingen og merkene den endrer (#48) er ett angresteg.
        self.surface.construction.begin_group();
        let removed = self.change_rows(rows, |c, rows| {
            crate::cas::rows::remove_rows(c, rows, &removal)?;
            crate::cas::rows::sync_removed(c, rows, removal.rows[0], &waiting);
            Ok(())
        });
        if removed.is_ok() {
            self.settle_refusals();
        }
        self.surface.construction.end_group();
        removed.ok()?;
        let crate::cas::rows::Removal { name, dependents, .. } = removal;
        Some(DeleteReport { name, dependents, revision: self.step() })
    }
}

/// Svarformen `cas_cycle` skriver raden med.
#[derive(Debug, Clone, Copy)]
struct Form {
    flipped: bool,
    long_exact: bool,
    kept_from: Option<CasMode>,
}
