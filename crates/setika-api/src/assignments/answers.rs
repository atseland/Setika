//! Besvarelsen til en oppgave (docs/besvarelse.md, B9 fase 3): CAS-radene ordnet per deloppgave
//! med ●/○ (K8), elevens tekstsvar per bokstav (P4), hvilke deloppgaver som mangler svar (K9) og
//! figuren per deloppgave med utsnittet eleven har valgt (Q6, A3, P5).
//!
//! Svarene og utsnittene ligger i oppgaven (`Task::answers`, `Task::figures`), utenfor
//! angreloggen, som Python-programmet. ●/○ står på CAS-raden (`Row::included`) og angres som en
//! endring av raden. Regneark og Python kan legges ved per oppgave.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use setika_doc::{MAX_ANSWER_CHARS, ViewportBounds, is_subtask_letter};
use setika_expr::{Message, msg};
use setika_geo::{Construction, ObjectId, Point2, Shape};

use super::delivery::{DeliveryImage, DeliveryPython};
use super::figure_points::{found_points, framed_points, several};
use crate::panels::python::clip_output;
use crate::perf::DrawCache;
use crate::render::draw;
use crate::render::grid;
use crate::render::svg;
use crate::render::view_fit::{
    STRIP, Utsnitt, drawable, fitted_points, fitted_points_stretching, fitted_with, has_form,
};
use crate::storage::document;
use crate::wire::{arguments, reply};
use crate::{CasRowDto, CasStatus, Host, Session, SurfaceKind, Viewport};

/// Største figur som tegnes, i piksler per side.
const MAX_FIGURE_PX: f64 = 4096.0;
/// Er raden med i besvarelsen når eleven ikke har valgt (P5)? Rader med feil er ute, resten inne.
pub(crate) fn included_by_rule(row: &CasRowDto) -> bool {
    row.status != CasStatus::Error
}

/// En rad i besvarelsen.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerRow {
    pub surface: SurfaceKind,
    /// Raden er med (●) eller ute (○): elevens valg, ellers regelen.
    pub included: bool,
    /// Raden slik CAS-loggen viser den.
    pub row: CasRowDto,
}

/// En deloppgave i besvarelsen.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerSection {
    /// `None` for delen uten bokstav: radene før første merke, eller hele oppgaven når den ikke
    /// har merker. Den står først, uten overskrift, og har eget tekstsvar (D341, PLs valg).
    pub letter: Option<String>,
    /// 2D-radene først, så 3D-radene.
    pub rows: Vec<AnswerRow>,
    /// Elevens tekstsvar; tomt når det ikke er skrevet. Delen uten bokstav har sitt under `""`.
    pub answer: String,
    /// Deloppgaven har bokstav og mangler tekstsvar (K9).
    pub missing: bool,
    /// Radene som er med, lager noe som kan tegnes i 2D, så deloppgaven har en figur.
    pub figure: bool,
    pub space_figure: bool,
}

/// Et svar til en bokstav som ikke har noe merke lenger: «Svar uten deloppgave (b)» (P4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrphanAnswer {
    pub letter: String,
    pub text: String,
}

/// Besvarelsen til den valgte oppgaven.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerView {
    pub attach_sheet: bool,
    pub attach_python: bool,
    /// Programmene som følger med i besvarelsen, slik PDF-en viser dem: kode, utskrift kuttet for
    /// visning og om koden er endret etter siste kjøring. Et program med bokstav er alltid med
    /// (#86); programmet uten bokstav bare når Python er lagt ved (D204).
    pub python: Vec<DeliveryPython>,
    pub sections: Vec<AnswerSection>,
    /// Svar uten merke, etter bokstav.
    pub orphans: Vec<OrphanAnswer>,
    /// Bokstavene som mangler tekstsvar, i rekkefølgen deloppgavene står.
    pub missing: Vec<String>,
}

/// Figuren til en deloppgave.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FigureDto {
    /// Bildet; `None` når deloppgaven ikke har noe å tegne.
    pub svg: Option<String>,
    /// Utsnittet som er tegnet, tilpasset bildets sideforhold.
    pub bounds: ViewportBounds,
    /// Eleven har valgt utsnittet; ellers er det tilpasset objektene.
    pub adjusted: bool,
}

/// Nøkkelen til utsnittet og svaret for `letter`: bokstaven, eller `""` for delen uten bokstav.
fn figure_key(letter: Option<&str>) -> &str {
    letter.unwrap_or("")
}
use crate::TaskList;
use crate::panels::python::PythonImageData;
use crate::render::space::SceneDto;
use crate::wire::Empty;
use figure_key as answer_key;

/// Er `letter` en bokstav et merke kan ha (`a`–`z`, liten)?
fn check_letter(letter: &str) -> Result<(), Message> {
    if is_subtask_letter(letter) { Ok(()) } else { Err(msg!("answer.badLetter", letter = letter)) }
}

/// Har eleven skrevet et svar? Bare mellomrom teller ikke.
fn written(text: Option<&String>) -> bool {
    text.is_some_and(|t| !t.trim().is_empty())
}

impl Session {
    /// Bokstavene til deloppgavene som mangler svar (K9), i rekkefølgen de står. Leser bare
    /// inndataene, så den er billig nok til prikken på hver fane.
    pub(crate) fn missing_answers(&self) -> Vec<String> {
        self.subtasks()
            .groups
            .into_iter()
            .filter_map(|g| g.letter)
            .filter(|l| self.lacks(l))
            .collect()
    }

    /// Deloppgaven `letter` mangler svar: eleven har ikke skrevet noe, og det er ikke noe
    /// Python-program med kode for bokstaven (#86; programmet kommer alltid med). Bare mellomrom
    /// teller ikke, som i et tekstsvar.
    fn lacks(&self, letter: &str) -> bool {
        let program = self.frame.python.get(letter).is_some_and(|p| !p.text.trim().is_empty());
        !written(self.frame.answers.get(letter)) && !program
    }

    /// Besvarelsen slik panelet viser den.
    pub fn answer_view(&self) -> AnswerView {
        let groups = self.subtasks().groups;
        let shown = SurfaceKind::ALL.map(|kind| self.cas_rows_of(kind));
        let saved = SurfaceKind::ALL.map(|kind| document::rows(self.construction_of(kind)));
        let at = |kind: SurfaceKind| usize::from(kind == SurfaceKind::Space);
        let mut missing = Vec::new();
        let sections = groups
            .iter()
            .map(|group| {
                let rows: Vec<AnswerRow> = group
                    .rows
                    .iter()
                    .filter_map(|r| {
                        let row = shown[at(r.surface)].get(r.row - 1)?.clone();
                        let choice = saved[at(r.surface)].get(r.row - 1).and_then(|s| s.included);
                        let included = choice.unwrap_or_else(|| included_by_rule(&row));
                        Some(AnswerRow { surface: r.surface, included, row })
                    })
                    .collect();
                let answer = self
                    .frame
                    .answers
                    .get(answer_key(group.letter.as_deref()))
                    .cloned()
                    .unwrap_or_default();
                // Delen uten bokstav mangler aldri svar: der står ofte bare oppsettet (D347).
                let lacking = group.letter.as_deref().is_some_and(|l| self.lacks(l));
                if lacking {
                    missing.extend(group.letter.clone());
                }
                let figure = !self.figure_objects(&rows, SurfaceKind::Plane).is_empty();
                let space_figure = !self.figure_objects(&rows, SurfaceKind::Space).is_empty();
                AnswerSection {
                    letter: group.letter.clone(),
                    rows,
                    answer,
                    missing: lacking,
                    figure,
                    space_figure,
                }
            })
            .collect::<Vec<_>>();
        let mut sections = sections;
        let letters: BTreeSet<&str> = groups.iter().filter_map(|g| g.letter.as_deref()).collect();
        // Delen uten bokstav finnes når den har rader. Uten rader står den likevel først når oppgaven
        // ikke har merker (eleven kan svare med ord alene), eller når den har et svar.
        let unlettered = self.frame.answers.get("").filter(|t| !t.is_empty());
        if sections.first().is_none_or(|s| s.letter.is_some())
            && (letters.is_empty() || unlettered.is_some())
        {
            sections.insert(
                0,
                AnswerSection {
                    letter: None,
                    rows: Vec::new(),
                    answer: unlettered.cloned().unwrap_or_default(),
                    missing: false,
                    figure: false,
                    space_figure: false,
                },
            );
        }
        let orphans = self
            .frame
            .answers
            .iter()
            .filter(|(letter, text)| {
                !letter.is_empty() && !letters.contains(letter.as_str()) && !text.is_empty()
            })
            .map(|(letter, text)| OrphanAnswer { letter: letter.clone(), text: text.clone() })
            .collect();
        AnswerView {
            sections,
            orphans,
            missing,
            attach_sheet: self.frame.attach_sheet,
            attach_python: self.frame.attach_python,
            python: self
                .python_programs()
                .into_iter()
                .filter(|p| p.letter.is_some() || self.frame.attach_python)
                .collect(),
        }
    }

    /// Programmene med kode, først det uten deloppgave, så deloppgavene etter bokstav. Én modell
    /// for besvarelsespanelet og PDF-en.
    pub(crate) fn python_programs(&self) -> Vec<DeliveryPython> {
        self.frame
            .python
            .iter()
            .filter(|(_, program)| !program.text.is_empty())
            .map(|(key, program)| DeliveryPython {
                letter: Some(key.clone()).filter(|k| !k.is_empty()),
                code: program.text.clone(),
                output: program.run.as_ref().map(|run| clip_output(&run.output)),
                images: program
                    .run
                    .iter()
                    .flat_map(|run| &run.images)
                    .map(|image| DeliveryImage {
                        id: image.id.clone(),
                        width: image.width,
                        height: image.height,
                        alt: image.alt.clone(),
                    })
                    .collect(),
                outdated: program.outdated() == Some(true),
            })
            .collect()
    }

    /// Objektene figuren til en deloppgave viser: det radene som er med lager på flaten, og det de
    /// bygger på fra radene over. Bare det som vises i grafikken og kan tegnes (ikke tall,
    /// glidere eller skjulte hjelpeobjekter).
    fn figure_objects(&self, rows: &[AnswerRow], surface: SurfaceKind) -> BTreeSet<ObjectId> {
        let c = self.construction_of(surface);
        let seeds: Vec<ObjectId> = rows
            .iter()
            .filter(|r| r.included && r.surface == surface)
            .flat_map(|r| r.row.object.into_iter().chain(r.row.owns.iter().copied()))
            .map(ObjectId)
            .collect();
        c.lineage(&seeds).into_iter().filter(|id| drawable(c, *id)).collect()
    }

    /// Radene i deloppgaven `letter` (`None`: radene før første merke), som i [`Self::answer_view`].
    /// Tom når deloppgaven ikke finnes (merket er slettet mens bildet ble bedt om).
    fn section_rows(&self, letter: Option<&str>) -> Vec<AnswerRow> {
        self.answer_view()
            .sections
            .into_iter()
            .find(|s| s.letter.as_deref() == letter)
            .map(|s| s.rows)
            .unwrap_or_default()
    }

    /// Figuren til deloppgaven `letter` i et bilde på `width_px` × `height_px`. Utsnittet er
    /// `bounds` når det er gitt (mens eleven justerer), ellers det eleven har valgt (med mindre
    /// `fitted`, som i «Tilpass»), ellers tilpasset objektene. Utsnittet utvides til bildets
    /// sideforhold, så sirkler er runde, med mindre eleven har strukket aksene i grafikken (B25):
    /// da følger figuren målestokken loddrett per vannrett som grafikken har.
    pub fn answer_figure(
        &self,
        letter: Option<&str>,
        bounds: Option<ViewportBounds>,
        fitted_view: bool,
        width_px: f64,
        height_px: f64,
    ) -> Result<FigureDto, Message> {
        if let Some(letter) = letter {
            check_letter(letter)?;
        }
        let size = |px: f64| px.is_finite() && (1.0..=MAX_FIGURE_PX).contains(&px);
        if !(size(width_px) && size(height_px)) {
            return Err(msg!("export.badSize"));
        }
        let rows = self.section_rows(letter);
        let ids = self.figure_objects(&rows, SurfaceKind::Plane);
        let c = self.construction_of(SurfaceKind::Plane);
        // Aksenavn og målestokk fra en sending gjelder bare figurer der den er med (E80).
        let view = self.figure_view(&ids);
        // Et utsnitt som ikke kan tegnes (f.eks. så stort at bredden blir uendelig), gir plass
        // til det tilpassede. Utsnitt eleven har valgt eller justerer har bildets proportioner
        // (dialogen sender tilbake det den fikk), og brukes som de er, bortsett fra at det utvides
        // til 1:1 når figuren har en sirkel eller annen form strekk ville forvrengt (B25), med
        // mindre eleven selv har strukket aksene i grafikken: et utsnitt som ble tilpasset
        // en stripe før formen kom til, skal ikke gjøre den oval.
        let keep_round = view.lock_ratio && has_form(c, &ids);
        let usable = |b: ViewportBounds| {
            let vp = if keep_round {
                with_aspect(b, width_px, height_px, 1.0)
            } else {
                viewport_of(b, width_px, height_px)
            };
            Some(vp).filter(|vp| b.is_area() && grid::drawable(vp))
        };
        let chosen = self.frame.figures.get(figure_key(letter)).copied().filter(|_| !fitted_view);
        let chosen = chosen.and_then(usable);
        let adjusted = bounds.is_none() && chosen.is_some();
        let vp = bounds.and_then(usable).or(chosen).unwrap_or_else(|| {
            let window = width_px / height_px;
            // To eller flere punkter radene finner: dem og y-skjæringen (D341). Ett punkt eller
            // ingen: særpunktene på grafene med punktet (D119, #59). Uten noe å ramme inn: elevens
            // utsnitt.
            let points = found_points(c, &rows, &ids);
            // Har eleven ikke strukket aksene i grafikken, velger figuren selv målestokk når
            // innholdet ellers ville blitt en stripe (B25); ellers følger den grafikkens.
            let ratio = if view.lock_ratio { 1.0 } else { view.ratio };
            let chosen_ratio = (!view.lock_ratio).then_some(ratio);
            // Ett punkt eller ingen: utsnittet etter grafenes særpunkter (#59). Uten kurver er det
            // ingen særpunkter å velge etter, og da rammes punktet inn som før. Har særpunktene
            // ingen utstrekning, flyttes elevens utsnitt så det har midten der.
            let mut students = view.viewport;
            let curves = if several(&points) {
                None
            } else {
                match fitted_with(c, &ids, &points, window, chosen_ratio) {
                    Utsnitt::Frame(b) => Some(b),
                    Utsnitt::Around((x, y)) => {
                        // Radens punkt må med (D341): faller det utenfor det flyttede utsnittet,
                        // rammes punktet og særpunktene inn som når de har utstrekning.
                        let moved = centred(students, x, y);
                        if points.iter().all(|&(px, py)| inside_bounds(&moved, px, py)) {
                            students = moved;
                        }
                        None
                    }
                    Utsnitt::Nothing => {
                        if points.is_empty() {
                            students = onto_line(c, &ids, students);
                        }
                        None
                    }
                }
            };
            let fit = if curves.is_some() || points.is_empty() || students != view.viewport {
                curves
            } else if view.lock_ratio {
                let points = framed_points(c, &ids, points);
                fitted_points_stretching(c, &ids, &points, window).map(|f| f.bounds)
            } else {
                fitted_points(&framed_points(c, &ids, points), window * ratio)
            };
            fit.map_or_else(
                || {
                    students_view(
                        students,
                        width_px,
                        height_px,
                        ratio,
                        keep_round_view(c, &ids, &view),
                    )
                },
                |b| viewport_of(padded(b, width_px, height_px), width_px, height_px),
            )
        });
        let bounds = ViewportBounds { xmin: vp.xmin, xmax: vp.xmax, ymin: vp.ymin, ymax: vp.ymax };
        if ids.is_empty() || !grid::drawable(&vp) {
            return Ok(FigureDto { svg: None, bounds, adjusted });
        }
        let _format = self.format_scope();
        let mut list = grid::grid_with(&vp, &view);
        let margin = grid::fit_numbers(&mut list, &vp);
        let grid_len = list.items.len();
        // Et eget buffer: figurene har andre utsnitt enn grafikken, og skal ikke fortrenge den.
        let mut cache = DrawCache::default();
        let mut cache = cache.view(c);
        list.items.extend(draw::objects(c, &vp, &mut cache, |id| ids.contains(&id)));
        draw::drop_captions_repeating_the_axis(&mut list);
        let svg = svg::render_framed(&list, &vp, 1.0, false, margin, grid_len);
        Ok(FigureDto { svg: Some(svg), bounds, adjusted })
    }

    /// Skriv svaret til deloppgaven `letter` (`None`: delen uten bokstav). Tom tekst fjerner svaret;
    /// det er elevens eget valg, aldri noe appen gjør av seg selv (P4).
    pub fn answer_set(&mut self, letter: Option<&str>, text: String) -> Result<(), Message> {
        if let Some(letter) = letter {
            check_letter(letter)?;
        }
        let letter = answer_key(letter);
        if text.chars().count() > MAX_ANSWER_CHARS {
            return Err(msg!("answer.tooLong", max = MAX_ANSWER_CHARS));
        }
        let changed = if text.is_empty() {
            self.frame.answers.remove(letter).is_some()
        } else {
            self.frame.answers.insert(letter.to_owned(), text.clone()).as_ref() != Some(&text)
        };
        if changed {
            self.frame_revision += 1;
        }
        Ok(())
    }

    /// Lagre utsnittet eleven har valgt for figuren til `letter`; `None` gir tilbake det
    /// tilpassede (P5).
    pub fn answer_set_figure(
        &mut self,
        letter: Option<&str>,
        bounds: Option<ViewportBounds>,
    ) -> Result<(), Message> {
        if let Some(letter) = letter {
            check_letter(letter)?;
        }
        let key = figure_key(letter).to_owned();
        let changed = match bounds {
            Some(b) if !b.is_area() => return Err(msg!("anim.badViewport")),
            Some(b) => self.frame.figures.insert(key, b) != Some(b),
            None => self.frame.figures.remove(&key).is_some(),
        };
        if changed {
            self.frame_revision += 1;
        }
        Ok(())
    }
}

/// `bounds` som utsnitt for et bilde på `width_px` × `height_px`, uten å endre grensene.
/// Luften i piksler rammen får på hver side i tillegg til den relative (E124), så navnet på en
/// graf og aksenavnet ved et punkt nær kanten får plass i figuren.
const FIGURE_PAD_PX: f64 = 14.0;

/// `b` utvidet om midten med minst [`FIGURE_PAD_PX`] på hver side, med samme sideforhold.
fn padded(b: ViewportBounds, width_px: f64, height_px: f64) -> ViewportBounds {
    let shortest = width_px.min(height_px);
    if shortest <= 4.0 * FIGURE_PAD_PX {
        return b;
    }
    let k = shortest / (shortest - 2.0 * FIGURE_PAD_PX);
    let (cx, cy) = (f64::midpoint(b.xmin, b.xmax), f64::midpoint(b.ymin, b.ymax));
    let (hw, hh) = ((b.xmax - b.xmin) * k / 2.0, (b.ymax - b.ymin) * k / 2.0);
    ViewportBounds { xmin: cx - hw, xmax: cx + hw, ymin: cy - hh, ymax: cy + hh }
}

fn viewport_of(b: ViewportBounds, width_px: f64, height_px: f64) -> Viewport {
    Viewport { xmin: b.xmin, xmax: b.xmax, ymin: b.ymin, ymax: b.ymax, width_px, height_px }
}

/// `bounds` flyttet så midten ligger i `(x, y)`, med samme bredde og høyde.
fn inside_bounds(b: &ViewportBounds, x: f64, y: f64) -> bool {
    (b.xmin..=b.xmax).contains(&x) && (b.ymin..=b.ymax).contains(&y)
}

/// Elevens utsnitt `bounds`, flyttet til punktet på den første rette linja blant `ids` som ligger
/// nærmest midten, når ingen av linjene går gjennom utsnittet (#59). Ellers som det er.
fn onto_line(c: &Construction, ids: &BTreeSet<ObjectId>, bounds: ViewportBounds) -> ViewportBounds {
    let lines: Vec<_> = ids
        .iter()
        .flat_map(|&id| c.primitives_of(id))
        .filter_map(|p| match p.shape {
            Shape::Line { point, direction } => Some((point, direction)),
            _ => None,
        })
        .collect();
    let corners = [
        (bounds.xmin, bounds.ymin),
        (bounds.xmax, bounds.ymin),
        (bounds.xmin, bounds.ymax),
        (bounds.xmax, bounds.ymax),
    ];
    let side = |(p, d): &(Point2, Point2), (x, y): (f64, f64)| d.x * (y - p.y) - d.y * (x - p.x);
    let crosses = |l: &(Point2, Point2)| {
        let sides = corners.map(|corner| side(l, corner));
        sides.iter().any(|s| *s >= 0.0) && sides.iter().any(|s| *s <= 0.0)
    };
    let Some((p, d)) = lines.first().filter(|_| !lines.iter().any(crosses)) else { return bounds };
    let (cx, cy) =
        (f64::midpoint(bounds.xmin, bounds.xmax), f64::midpoint(bounds.ymin, bounds.ymax));
    let t = (cx - p.x) * d.x + (cy - p.y) * d.y;
    centred(bounds, p.x + t * d.x, p.y + t * d.y)
}

fn centred(bounds: ViewportBounds, x: f64, y: f64) -> ViewportBounds {
    let (w, h) = ((bounds.xmax - bounds.xmin) / 2.0, (bounds.ymax - bounds.ymin) / 2.0);
    ViewportBounds { xmin: x - w, xmax: x + w, ymin: y - h, ymax: y + h }
}

/// Er elevens utsnitt `bounds` en stripe med 1:1 i et bilde på `width_px` × `height_px` (#59)?
/// Da har «Vis alt» strukket aksene uten å lagre målestokken (B25), og figuren beholder utsnittet
/// som det er i stedet for å utvide det til 1:1, som gjør grafen til en loddrett strek. `round`:
/// figuren har former som må holde 1:1, eller eleven har valgt målestokk selv (`ratio`).
fn students_view(
    bounds: ViewportBounds,
    width_px: f64,
    height_px: f64,
    ratio: f64,
    round: bool,
) -> Viewport {
    let content = (bounds.xmax - bounds.xmin) / (bounds.ymax - bounds.ymin);
    let window = width_px / height_px;
    let strip = content / window > STRIP || window / content > STRIP;
    if !round && strip && content.is_finite() && content > 0.0 {
        return viewport_of(bounds, width_px, height_px);
    }
    with_aspect(bounds, width_px, height_px, ratio)
}

/// Skal elevens utsnitt holde målestokken grafikken har: eleven har strukket aksene selv, eller
/// figuren har en form strekk ville forvrengt?
fn keep_round_view(
    c: &Construction,
    ids: &BTreeSet<ObjectId>,
    view: &setika_doc::GraphicsView,
) -> bool {
    !view.lock_ratio || has_form(c, ids)
}

/// `bounds` utvidet om midten til sideforholdet til et bilde på `width_px` × `height_px`, så en
/// enhet er like lang begge veier når `ratio` er 1. `ratio` er målestokken loddrett per vannrett.
fn with_aspect(bounds: ViewportBounds, width_px: f64, height_px: f64, ratio: f64) -> Viewport {
    let (cx, cy) =
        (f64::midpoint(bounds.xmin, bounds.xmax), f64::midpoint(bounds.ymin, bounds.ymax));
    let (mut w, mut h) = (bounds.xmax - bounds.xmin, bounds.ymax - bounds.ymin);
    let aspect = width_px / height_px * ratio;
    if w / h < aspect {
        w = h * aspect;
    } else {
        h = w / aspect;
    }
    Viewport {
        xmin: cx - w / 2.0,
        xmax: cx + w / 2.0,
        ymin: cy - h / 2.0,
        ymax: cy + h / 2.0,
        width_px,
        height_px,
    }
}

#[derive(Deserialize)]
struct SetAnswer {
    /// Oppgaven svaret hører til; `None` er den valgte (som i alle `answer_*`-kommandoene).
    #[serde(default)]
    source: Option<u64>,
    /// `None`: delen uten bokstav.
    #[serde(default)]
    letter: Option<String>,
    text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Figure {
    #[serde(default)]
    source: Option<u64>,
    #[serde(default)]
    letter: Option<String>,
    #[serde(default)]
    bounds: Option<ViewportBounds>,
    #[serde(default)]
    fitted: bool,
    width_px: f64,
    height_px: f64,
}

#[derive(Deserialize)]
struct SetFigure {
    #[serde(default)]
    source: Option<u64>,
    #[serde(default)]
    letter: Option<String>,
    #[serde(default)]
    bounds: Option<ViewportBounds>,
}

#[derive(Deserialize)]
struct Choices {
    #[serde(default)]
    source: Option<u64>,
    sheet: Option<bool>,
    python: Option<bool>,
}

pub(crate) fn rpc(host: &mut Host, command: &str, args: Value) -> Result<Value, Message> {
    match command {
        "answer_attachments" => {
            let a: Choices = arguments(args)?;
            let s = host.session_by_id_mut(a.source)?;
            let sheet = a.sheet.unwrap_or(s.frame.attach_sheet);
            let python = a.python.unwrap_or(s.frame.attach_python);
            if (sheet, python) != (s.frame.attach_sheet, s.frame.attach_python) {
                s.frame.attach_sheet = sheet;
                s.frame.attach_python = python;
                s.frame_revision += 1;
            }
            reply::<()>(())
        }
        "answer_scene" => {
            #[derive(Deserialize)]
            struct Request {
                source: u64,
                letter: Option<String>,
                view: setika_space::ViewBox,
            }
            let a: Request = arguments(args)?;
            let s = host.session_by_id(Some(a.source))?;
            let _format = s.format_scope();
            let ids = s.figure_objects(&s.section_rows(a.letter.as_deref()), SurfaceKind::Space);
            reply::<SceneDto>(s.answer_scene(a.view, &ids))
        }
        "answer_python_image" => {
            #[derive(Deserialize)]
            struct PythonImage {
                source: u64,
                letter: Option<String>,
                id: String,
            }
            let a: PythonImage = arguments(args)?;
            let s = host.session_by_id(Some(a.source))?;
            reply::<PythonImageData>(s.python_image(a.letter.as_deref(), &a.id)?)
        }
        "answer_set" => {
            let a: SetAnswer = arguments(args)?;
            host.session_by_id_mut(a.source)?.answer_set(a.letter.as_deref(), a.text)?;
            reply::<TaskList>(host.task_list())
        }
        "answer_figure" => {
            let a: Figure = arguments(args)?;
            let s = host.session_by_id(a.source)?;
            reply::<FigureDto>(s.answer_figure(
                a.letter.as_deref(),
                a.bounds,
                a.fitted,
                a.width_px,
                a.height_px,
            )?)
        }
        "answer_set_figure" => {
            let a: SetFigure = arguments(args)?;
            host.session_by_id_mut(a.source)?.answer_set_figure(a.letter.as_deref(), a.bounds)?;
            reply::<Empty>(Empty {})
        }
        other => super::answer_images::rpc(host, other, args),
    }
}
