//! Besvarelsen slik den leveres som PDF (docs/besvarelse.md, fase 4: K6, K7, K9–K11, Q8): alle
//! oppgavene i rekkefølge, per deloppgave radene som er med (●), figuren og elevens svar, svar uten
//! deloppgave, toppteksten og CAS-loggen som valgfritt vedlegg.
//!
//! Forhåndsvisningen og PDF-en lages av grensesnittet fra [`DeliveryView`]; selve utskriften gjør
//! webviewen (`src-tauri/src/pdf.rs`), og filen skrives av filkommandoen `export_pdf`
//! (`files.rs`). Toppteksten og vedleggsvalget gjelder hele dokumentet og lagres i det
//! (`Document::header`, `Document::cas_log_attached`, `Document::unanswered_hidden`), utenfor angreloggen som svarene.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use setika_doc::{Header, MAX_HEADER_CHARS, UnknownFields};
use setika_expr::{Message, msg};

use crate::assignments::answers::{AnswerRow, OrphanAnswer};
use crate::panels::python::OutputClip;
use crate::panels::sheet::ChartView;
use crate::wire::Empty;
use crate::wire::{arguments, reply};
use crate::{CasRowDto, Host, OrbitState, Session, SurfaceKind};

/// Figuren per deloppgave i besvarelsen og PDF-en, i CSS-piksler (D341, agentens forslag 340 px).
/// Samme størrelse begge steder, så et utsnitt eleven har justert viser det samme.
pub const FIGURE_W: f64 = 340.0;
pub const FIGURE_H: f64 = 255.0;

/// Toppteksten på hver side (K11).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeaderDto {
    pub candidate: String,
    pub subject: String,
    pub date: String,
}

/// En CAS-rad i CAS-loggen bak i PDF-en.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeliveryRow {
    pub surface: SurfaceKind,
    /// Raden slik CAS-loggen viser den.
    pub row: CasRowDto,
}

/// En deloppgave i besvarelsen.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeliverySection {
    /// `None` for delen uten bokstav (radene før første merke, eller hele oppgaven uten merker).
    pub letter: Option<String>,
    /// Alle radene, 2D før 3D, med ●/○; PDF-en viser bare dem som er med.
    pub rows: Vec<AnswerRow>,
    /// Elevens tekstsvar; tomt når det ikke er skrevet. Under en bokstav gir tomt eller bare
    /// mellomrom «(ikke besvart)» (K9), se `missing`; delen uten bokstav mangler aldri svar.
    pub answer: String,
    pub missing: bool,
    /// Figuren som SVG, [`FIGURE_W`] × [`FIGURE_H`]; `None` når deloppgaven ikke har noe å tegne.
    pub figure: Option<String>,
    /// Bildene som er satt inn i besvarelsen (`answer_add_image`), i den rekkefølgen de kom. PNG-en
    /// hentes med `answer_image`.
    pub images: Vec<DeliveryImage>,
    pub space_figure: bool,
}

/// Bare brukte celler sendes, med opprinnelige koordinater.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DeliveryCell {
    pub row: u16,
    pub col: u16,
    pub text: String,
    /// Skrivemåtene tallet kan vises med, som i arket (`CellDto::fits`, #67): besvarelsen viser
    /// den første som får plass i kolonnebredden eleven har i arket, ellers `###` (#132). Et tall
    /// med bare én skrivemåte har den alene; tom for tekst, feil og tomme celler.
    pub fits: Vec<String>,
    /// Bredden på cellens kolonne i arket i piksler; `None` er standardbredden.
    pub width: Option<u16>,
    pub formula: Option<String>,
    pub bold: bool,
    pub border: bool,
    pub background: Option<u32>,
    pub align: String,
}

/// Et bilde fra siste kjøring (en figur eller turtle-tegningen). Selve PNG-en hentes med
/// `answer_python_image` og `id`, så den ikke ligger i hver visning av besvarelsen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeliveryImage {
    /// Avtrykk av bildet; et nytt bilde har en ny id, så grensesnittet viser aldri et gammelt.
    pub id: String,
    pub width: u32,
    pub height: u32,
    /// Beskrivelsen en skjermleser leser opp.
    pub alt: String,
}

/// Et Python-program i PDF-en: koden og utskriften fra siste kjøring.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeliveryPython {
    /// Deloppgaven programmet hører til; `None` for programmet uten deloppgave.
    pub letter: Option<String>,
    pub code: String,
    /// Utskriften fra siste kjøring, kuttet for visning ([`clip_output`]); `None` før programmet er
    /// kjørt.
    pub output: Option<OutputClip>,
    /// Figurene og turtle-tegningen fra siste kjøring, i den rekkefølgen de ble laget; vises under
    /// utskriften og er utdatert når utskriften er det.
    pub images: Vec<DeliveryImage>,
    /// Koden er endret etter siste kjøring, så utskriften hører til en annen kode enn den som
    /// vises.
    pub outdated: bool,
}

/// En oppgave i besvarelsen.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeliveryTask {
    pub source: u64,
    pub camera: Option<OrbitState>,
    /// Regnearket har innhold, så det kan legges ved.
    pub has_sheet: bool,
    /// Oppgaven har et program uten bokstav, så avkrysningen «Python-kode» har noe å legge ved.
    /// Programmene med bokstav er alltid med (#86).
    pub has_python: bool,
    pub attach_sheet: bool,
    pub attach_python: bool,
    /// Bildene satt inn uten deloppgave; de står under oppgaveoverskriften.
    pub images: Vec<DeliveryImage>,
    /// Cellene (`None`: regnearket er ikke lagt ved).
    pub sheet: Option<Vec<DeliveryCell>>,
    pub markers: Vec<(u16, String)>,
    pub charts: Vec<ChartView>,
    /// Programmene som er med (`None`: Python er ikke lagt ved, og ingen deloppgave har et
    /// program): først det uten deloppgave, så deloppgavene etter bokstav.
    pub python: Option<Vec<DeliveryPython>>,
    pub name: String,
    pub sections: Vec<DeliverySection>,
    /// Svar uten merke (P4); de kommer med, merket.
    pub orphans: Vec<OrphanAnswer>,
    /// Hele CAS-loggen, også rader som er ute (○), 2D før 3D. Tom når loggen ikke legges ved.
    pub log: Vec<DeliveryRow>,
}

/// Alt PDF-en og forhåndsvisningen viser.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeliveryView {
    /// Innholdet visningen er laget av (`Host::document_revision`). `export_pdf` avviser en
    /// utskrift av en eldre visning.
    pub revision: String,
    pub header: HeaderDto,
    pub cas_log_attached: bool,
    /// «(ikke besvart)» skal ikke stå under deloppgaver uten svar.
    pub unanswered_hidden: bool,
    pub tasks: Vec<DeliveryTask>,
}

// Grensen gjelder den samlede SVG-teksten i én visning, på tvers av oppgaver.
const FIGURE_BYTES: usize = 32 * 1024 * 1024;

fn reserve_figure(left: &mut usize, svg: &str) -> Result<(), Message> {
    *left = left.checked_sub(svg.len()).ok_or_else(|| msg!("delivery.figuresTooLarge"))?;
    Ok(())
}

#[test]
fn figures_share_one_budget() {
    let mut left = 6;
    reserve_figure(&mut left, "abcd").unwrap();
    reserve_figure(&mut left, "ø").unwrap();
    assert!(reserve_figure(&mut left, "a").is_err());
}

impl Session {
    /// Oppgaven slik den står i PDF-en. Loggen tas med når `log`.
    fn delivered(
        &self,
        source: u64,
        name: &str,
        log: bool,
        left: &mut usize,
    ) -> Result<DeliveryTask, Message> {
        let view = self.answer_view();
        let mut sections = Vec::with_capacity(view.sections.len());
        let lettered = view.sections.iter().any(|s| s.letter.is_some());
        for section in view.sections {
            let rows = section.rows;
            // Delen uten bokstav står med når den har rader eller et svar, og alltid i en oppgave
            // uten merker: der er den hele oppgaven, og eleven kan svare med ord alene (D341).
            let empty = rows.is_empty() && section.answer.is_empty();
            if section.letter.is_none() && empty && lettered {
                continue;
            }
            let figure = if section.figure {
                let letter = section.letter.as_deref();
                self.answer_figure(letter, None, false, FIGURE_W, FIGURE_H)?.svg
            } else {
                None
            };
            if let Some(svg) = &figure {
                reserve_figure(left, svg)?;
            }
            // Bildene uten deloppgave eier oppgaven (`DeliveryTask::images`), så de står én gang.
            let images = match section.letter.as_deref() {
                Some(letter) => self.answer_images(Some(letter)),
                None => Vec::new(),
            };
            sections.push(DeliverySection {
                images,
                letter: section.letter,
                rows,
                answer: section.answer,
                missing: section.missing,
                figure,
                space_figure: section.space_figure,
            });
        }
        let log = if log {
            SurfaceKind::ALL
                .into_iter()
                .flat_map(|surface| {
                    self.cas_rows_of(surface)
                        .into_iter()
                        .map(move |row| DeliveryRow { surface, row })
                })
                .collect()
        } else {
            Vec::new()
        };
        let sheet = view.attach_sheet.then(|| {
            let data = self.construction_of(SurfaceKind::Plane).sheet();
            let widths = self.construction_of(SurfaceKind::Plane).column_widths();
            data.cells()
                .filter(|cell| {
                    !data.input(*cell).is_empty()
                        || data.format(*cell).border
                        || data.format(*cell).background.is_some()
                })
                .map(|cell| DeliveryCell {
                    formula: data
                        .input(cell)
                        .trim_start()
                        .starts_with('=')
                        .then(|| data.input(cell).to_owned()),
                    bold: data.format(cell).bold,
                    border: data.format(cell).border,
                    background: data.format(cell).background,
                    align: match data.format(cell).align {
                        setika_geo::spreadsheet::Align::Auto
                            if data.value(cell).number().is_some() =>
                        {
                            "right".into()
                        }
                        setika_geo::spreadsheet::Align::Center => "center".into(),
                        setika_geo::spreadsheet::Align::Right => "right".into(),
                        _ => "left".into(),
                    },
                    row: cell.row(),
                    col: cell.col(),
                    // Som i regnearket: cellens eget format, ellers dokumentets avrunding (D331).
                    text: crate::panels::sheet::shown_text(data, cell),
                    fits: match data.fitting_texts(cell, crate::format::precision()) {
                        fits if fits.is_empty() && data.value(cell).number().is_some() => {
                            vec![crate::panels::sheet::shown_text(data, cell)]
                        }
                        fits => fits,
                    },
                    width: widths.get(&cell.col()).copied(),
                })
                .collect()
        });
        let python = Some(view.python).filter(|p| view.attach_python || !p.is_empty());
        let data = self.construction_of(SurfaceKind::Plane).sheet();
        Ok(DeliveryTask {
            source,
            camera: crate::render::camera::saved(&self.frame),
            has_sheet: data.cells().any(|cell| !data.input(cell).is_empty()),
            has_python: self.python_programs().iter().any(|p| p.letter.is_none()),
            attach_sheet: view.attach_sheet,
            attach_python: view.attach_python,
            images: self.answer_images(None),
            markers: self
                .construction_of(SurfaceKind::Plane)
                .sheet_extras()
                .markers
                .iter()
                .map(|(r, l)| (*r, l.clone()))
                .collect(),
            charts: if view.attach_sheet {
                crate::panels::sheet::charts::views(self.construction_of(SurfaceKind::Plane))
            } else {
                vec![]
            },
            sheet,
            python,
            name: name.to_owned(),
            sections,
            orphans: view.orphans,
            log,
        })
    }
}

/// Et felt i toppteksten, uten mellomrom i endene.
pub(crate) fn header_field(text: &str) -> Result<String, Message> {
    let text = text.trim();
    if text.chars().count() > MAX_HEADER_CHARS {
        return Err(msg!("delivery.headerTooLong", max = MAX_HEADER_CHARS));
    }
    Ok(text.to_owned())
}

impl Host {
    /// Revisjonen [`DeliveryView::revision`] gir.
    pub(crate) fn delivery_revision(&self) -> String {
        // Kamerabevegelser gjør ikke dokumentet ulagret, men endrer 3D-bildet i PDF-en.
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut hash = DefaultHasher::new();
        self.document_revision().hash(&mut hash);
        for (_, session) in self.sessions() {
            crate::render::camera::saved(&session.frame)
                .map(|c| {
                    [c.azimuth, c.elevation, c.half, c.center[0], c.center[1], c.center[2]]
                        .map(f64::to_bits)
                })
                .hash(&mut hash);
        }
        format!("{:016x}", hash.finish())
    }

    /// Hele besvarelsen, alle oppgavene i fanerekkefølge.
    pub fn delivery_view(&self) -> Result<DeliveryView, Message> {
        let mut left = FIGURE_BYTES;
        let log = self.tasks.cas_log_attached;
        let tasks = self
            .delivery_sessions()
            .map(|(source, name, session)| {
                let _format = session.format_scope();
                session.delivered(source, name, log, &mut left)
            })
            .collect::<Result<_, _>>()?;
        let header = &self.tasks.header;
        Ok(DeliveryView {
            revision: self.delivery_revision(),
            header: HeaderDto {
                candidate: header.candidate.clone(),
                subject: header.subject.clone(),
                date: header.date.clone(),
            },
            cas_log_attached: log,
            unanswered_hidden: self.tasks.unanswered_hidden,
            tasks,
        })
    }

    /// Skriv toppteksten. Felt fra en nyere versjon står.
    pub fn delivery_set_header(&mut self, header: &HeaderDto) -> Result<(), Message> {
        let next = Header {
            candidate: header_field(&header.candidate)?,
            subject: header_field(&header.subject)?,
            date: header_field(&header.date)?,
            unknown: UnknownFields::new(),
        };
        // I eksamen og eksamensprofil kan kandidatnummeret endres, men ikke tømmes (D352).
        if next.candidate.trim().is_empty() && (self.exam_active() || self.exam_profile().is_some())
        {
            return Err(msg!("exam.noCandidate"));
        }
        let now = &mut self.tasks.header;
        if (&now.candidate, &now.subject, &now.date) != (&next.candidate, &next.subject, &next.date)
        {
            now.candidate = next.candidate;
            now.subject = next.subject;
            now.date = next.date;
            self.tasks.changed();
        }
        Ok(())
    }

    /// Legg CAS-loggen ved PDF-en, eller ta den bort (Q8).
    pub fn delivery_set_log(&mut self, attached: bool) {
        if self.tasks.cas_log_attached != attached {
            self.tasks.cas_log_attached = attached;
            self.tasks.changed();
        }
    }

    /// Ta «(ikke besvart)» bort fra leveringen, eller sett den tilbake (E38 (10)).
    pub fn delivery_set_unanswered_hidden(&mut self, hidden: bool) {
        if self.tasks.unanswered_hidden != hidden {
            self.tasks.unanswered_hidden = hidden;
            self.tasks.changed();
        }
    }
}

#[derive(Deserialize)]
struct SetLog {
    attached: bool,
}

#[derive(Deserialize)]
struct SetUnansweredHidden {
    hidden: bool,
}

pub(crate) fn rpc(host: &mut Host, command: &str, args: Value) -> Result<Value, Message> {
    match command {
        "delivery_view" => reply::<DeliveryView>(host.delivery_view()?),
        "delivery_set_header" => {
            host.delivery_set_header(&arguments::<HeaderDto>(args)?)?;
            reply::<Empty>(Empty {})
        }
        "delivery_set_log" => {
            host.delivery_set_log(arguments::<SetLog>(args)?.attached);
            reply::<Empty>(Empty {})
        }
        "delivery_set_unanswered_hidden" => {
            host.delivery_set_unanswered_hidden(arguments::<SetUnansweredHidden>(args)?.hidden);
            reply::<Empty>(Empty {})
        }
        other => Err(msg!("rpc.unknownCommand", name = other)),
    }
}
