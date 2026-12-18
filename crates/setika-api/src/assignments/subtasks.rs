//! Deloppgavemerker i CAS (B9 fase 2, `docs/besvarelse.md` P3): en rad med bare `b)` starter
//! deloppgave b, og radene til neste merke hører til den. Merket er vanlig inndata; det tolkes
//! aldri som uttrykk og får ikke svar. Her står regelen for hva som er et merke, grupperingen av
//! radene i en oppgave og neste ledige bokstav.

use serde::Serialize;

use crate::{Session, SurfaceKind};

/// Bokstaven når `input` er et merke: én bokstav a–z (store eller små) og `)`, med mellomrom
/// rundt (skissen `docs/design/besvarelse/p3-merker.html`). Bokstaven gis som liten.
pub(crate) fn marker(input: &str) -> Option<char> {
    let mut chars = input.trim().chars();
    let (letter, paren) = (chars.next()?, chars.next()?);
    (letter.is_ascii_alphabetic() && paren == ')' && chars.next().is_none())
        .then(|| letter.to_ascii_lowercase())
}

/// Bokstaven når `input` starter som et merke, men har mer på samme rad: `a) Løs likningen`
/// (beta-review L1-C-04). Merket må stå alene, så raden er ikke et merke og leses som uttrykk, og
/// `)` har da ingen start. Brukes til å si hvordan det skrives i stedet.
pub(crate) fn marker_with_text(input: &str) -> Option<char> {
    let trimmed = input.trim_start();
    let mut chars = trimmed.chars();
    let (letter, paren) = (chars.next()?, chars.next()?);
    (letter.is_ascii_alphabetic() && paren == ')' && !chars.as_str().trim().is_empty())
        .then(|| letter.to_ascii_lowercase())
}

/// En rad i en deloppgave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtaskRow {
    pub surface: SurfaceKind,
    /// Radnummeret i loggen på flaten, fra 1.
    pub row: usize,
}

/// En deloppgave: bokstaven og radene som hører til den, 2D-radene før 3D-radene.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Subtask {
    /// `None` for radene før første merke.
    pub letter: Option<String>,
    pub rows: Vec<SubtaskRow>,
}

/// Radene i oppgaven ordnet etter deloppgave. Radene uten bokstav står først (når det finnes
/// noen), så bokstavene alfabetisk. En bokstav uten rader
/// er med. Samme bokstav to ganger i en logg samler radene under den samme deloppgaven. Tomme
/// rader og selve merkene er ikke med.
pub fn group<'a>(logs: impl IntoIterator<Item = (SurfaceKind, Vec<&'a str>)>) -> Vec<Subtask> {
    let mut groups = vec![Subtask { letter: None, rows: Vec::new() }];
    for (surface, inputs) in logs {
        // Hver logg begynner uten bokstav.
        let mut at = 0;
        for (index, input) in inputs.iter().enumerate() {
            if let Some(letter) = marker(input) {
                let letter = Some(letter.to_string());
                at = match groups.iter().position(|g| g.letter == letter) {
                    Some(found) => found,
                    None => {
                        groups.push(Subtask { letter, rows: Vec::new() });
                        groups.len() - 1
                    }
                };
            } else if !input.trim().is_empty() {
                groups[at].rows.push(SubtaskRow { surface, row: index + 1 });
            }
        }
    }
    if groups[0].rows.is_empty() {
        groups.remove(0);
    }
    groups.sort_by(|a, b| a.letter.cmp(&b.letter));
    groups
}

/// Neste merke Alt+D setter inn: bokstaven etter den høyeste som er brukt i oppgaven, `a` når
/// ingen er brukt, og ingen etter `z`.
pub fn next_letter<'a>(inputs: impl IntoIterator<Item = &'a str>) -> Option<char> {
    match inputs.into_iter().filter_map(marker).max() {
        None => Some('a'),
        Some('z') => None,
        Some(last) => Some((last as u8 + 1) as char),
    }
}

/// Deloppgavene i oppgaven og neste ledige merke, for grensesnittet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Subtasks {
    pub groups: Vec<Subtask>,
    /// Merket Alt+D setter inn (`"d"`), eller `None` når z er brukt.
    pub next: Option<String>,
    /// Bokstavene med merke i CAS-loggene (2D og 3D), alfabetisk: «i bruk» i bokstavlista i CAS
    /// (C1). Python-programmene og regnearkets skiller teller ikke der.
    pub cas: Vec<String>,
    /// Bokstavene som har et Python-program, alfabetisk: «i bruk» i bokstavlistene i Python (C1)
    /// og fanene i Python-baren (D343). Programmet uten deloppgave er ikke med.
    pub python: Vec<String>,
}

impl Session {
    /// Inndataene i CAS-loggen på hver flate, 2D først.
    fn row_inputs(&self) -> Vec<(SurfaceKind, Vec<String>)> {
        SurfaceKind::ALL
            .iter()
            .map(|&kind| {
                let rows = self.construction_of(kind).rows();
                (kind, rows.iter().map(|r| r.input.clone()).collect())
            })
            .collect()
    }

    /// Bokstavene med merke i CAS-loggene, 2D og 3D sammen, alfabetisk og uten dubletter.
    pub(crate) fn cas_letters(&self) -> Vec<char> {
        let mut letters: Vec<char> = self
            .row_inputs()
            .iter()
            .flat_map(|(_, inputs)| inputs.iter().filter_map(|i| marker(i)))
            .collect();
        letters.sort_unstable();
        letters.dedup();
        letters
    }

    /// Deloppgavene i oppgaven (P3) og neste ledige merke. Leser bare inndataene, så ingen rad
    /// regnes ut.
    pub fn subtasks(&self) -> Subtasks {
        let logs = self.row_inputs();
        let borrowed =
            logs.iter().map(|(kind, inputs)| (*kind, inputs.iter().map(String::as_str).collect()));
        let all = logs.iter().flat_map(|(_, inputs)| inputs.iter().map(String::as_str));
        let mut groups = group(borrowed);
        let markers = &self.construction_of(SurfaceKind::Plane).sheet_extras().markers;
        // Regnearkets skiller, Python-programmene og bildene i besvarelsen gjør også en bokstav
        // til en deloppgave.
        let images = self.frame.images.keys().filter(|k| !k.is_empty()).map(String::as_str);
        let lettered: Vec<&str> = markers
            .values()
            .map(String::as_str)
            .chain(self.python_letters())
            .chain(images)
            .collect();
        for l in &lettered {
            if !groups.iter().any(|g| g.letter.as_deref() == Some(*l)) {
                groups.push(Subtask { letter: Some((*l).to_owned()), rows: vec![] });
            }
        }
        groups.sort_by(|a, b| a.letter.cmp(&b.letter));
        let extra: Vec<_> = lettered.iter().map(|l| format!("{l})")).collect();
        Subtasks {
            groups,
            next: next_letter(all.chain(extra.iter().map(String::as_str))).map(|c| c.to_string()),
            cas: self.cas_letters().iter().map(char::to_string).collect(),
            python: self.python_program_letters(),
        }
    }
}

#[derive(serde::Deserialize, Serialize)]
pub(crate) struct Rename {
    from: String,
    to: String,
    move_answer: bool,
    figures: [Option<setika_doc::ViewportBounds>; 2],
    /// Python-programmet til `from` følger med til `to` (og tilbake ved angre).
    move_python: bool,
    /// Bildene i besvarelsen til `from` følger med til `to`, som ikke har noen (D341).
    move_images: bool,
    paired: bool,
    id: u64,
}
impl Session {
    pub(crate) fn rename_subtask(
        &mut self,
        from: &str,
        to: &str,
    ) -> Result<(), setika_expr::Message> {
        use setika_expr::msg;
        for l in [from, to] {
            if !setika_doc::is_subtask_letter(l) {
                return Err(msg!("answer.badLetter", letter = l));
            }
        }
        if from == to {
            return Ok(());
        }
        if !self.subtasks().groups.iter().any(|g| g.letter.as_deref() == Some(from)) {
            return Err(msg!("answer.badLetter", letter = from));
        }
        let answers = [from, to].map(|l| self.frame.answers.get(l).cloned());
        if answers.iter().all(|a| a.as_ref().is_some_and(|s| !s.trim().is_empty())) {
            return Err(msg!("answer.mergeConflict"));
        }
        if self.frame.python.contains_key(from) && self.frame.python.contains_key(to) {
            return Err(msg!("python.mergeConflict"));
        }
        if self.frame.images.contains_key(from) && self.frame.images.contains_key(to) {
            return Err(msg!("answer.imagesMergeConflict"));
        }
        let figures = [from, to].map(|l| self.frame.figures.get(l).cloned());
        let old = from.chars().next();
        let paired =
            self.construction_of(SurfaceKind::Space).rows().iter().any(|r| marker(&r.input) == old);
        let step = Rename {
            from: from.into(),
            to: to.into(),
            move_answer: answers[1].as_ref().is_none_or(|s| s.trim().is_empty()),
            figures,
            move_python: self.frame.python.contains_key(from),
            move_images: self.frame.images.contains_key(from),
            paired,
            id: self.document_revision(),
        };
        let tag =
            format!("rename:{}", serde_json::to_string(&step).map_err(|_| msg!("sheetRange"))?);
        self.end_gesture();
        for kind in SurfaceKind::ALL {
            if kind == SurfaceKind::Space && !paired {
                continue;
            }
            let c = &mut self.surface_mut_of(kind).construction;
            let before = c.revision();
            c.begin_group();
            let mut rows = c.rows().to_vec();
            for r in &mut rows {
                if marker(&r.input) == old {
                    r.input = format!("{to})");
                }
            }
            c.set_rows(rows);
            if kind == SurfaceKind::Plane {
                let mut extras = c.sheet_extras().clone();
                for l in extras.markers.values_mut() {
                    if l == from {
                        *l = to.into();
                    }
                }
                c.set_sheet_extras(extras).map_err(|e| e.message())?;
            }
            c.end_group();
            if before == c.revision() {
                c.remember_document(tag.clone());
            } else {
                c.tag_step(tag.clone());
            }
        }
        self.apply_rename(&step, true);
        Ok(())
    }
    fn apply_rename(&mut self, step: &Rename, forward: bool) {
        // Svar og utsnitt kan være redigert etter navnebyttet. Flytt dagens innhold.
        let (from, to) = if forward { (&step.from, &step.to) } else { (&step.to, &step.from) };
        if step.move_answer
            && let Some(text) = self.frame.answers.remove(from)
        {
            self.frame.answers.insert(to.clone(), text);
        }
        if step.move_python
            && let Some(program) = self.frame.python.remove(from)
        {
            self.frame.python.insert(to.clone(), program);
            self.frame_revision += 1;
        }
        if step.move_images
            && !self.frame.images.contains_key(to)
            && let Some(images) = self.frame.images.remove(from)
        {
            self.frame.images.insert(to.clone(), images);
            self.frame_revision += 1;
        }
        if step.figures[0].is_some() || step.figures[1].is_none() {
            if let Some(bounds) = self.frame.figures.remove(from) {
                self.frame.figures.insert(to.clone(), bounds);
            }
            if !forward && let Some(old) = step.figures[1] {
                self.frame.figures.insert(from.clone(), old);
            }
        }
    }
    pub(crate) fn move_rename(&mut self, step: Rename, redo: bool) -> bool {
        let target = if redo { &step.to } else { &step.from };
        if step.move_answer && self.frame.answers.get(target).is_some_and(|a| !a.trim().is_empty())
        {
            return false;
        }
        if step.move_python && self.frame.python.contains_key(target) {
            return false;
        }
        // Har målet fått bilder siden, ville de blitt liggende igjen; angre avvises som for Python.
        if step.move_images && self.frame.images.contains_key(target) {
            return false;
        }
        if step.paired
            && self.construction_of(SurfaceKind::Plane).document_step(redo)
                != self.construction_of(SurfaceKind::Space).document_step(redo)
        {
            return false;
        }
        for kind in SurfaceKind::ALL {
            if kind == SurfaceKind::Space && !step.paired {
                continue;
            }
            let c = &mut self.surface_mut_of(kind).construction;
            if redo {
                c.redo();
            } else {
                c.undo();
            }
        }
        self.apply_rename(&step, redo);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers() {
        for (text, letter) in
            [("b)", Some('b')), (" a) ", Some('a')), ("C)", Some('c')), ("z)", Some('z'))]
        {
            assert_eq!(marker(text), letter, "{text}");
        }
        for text in ["b", ")", "ab)", "b))", "b )", "(b)", "1)", "æ)", "b) x", "f(x)", "$1)", ""] {
            assert_eq!(marker(text), None, "{text}");
        }
    }

    #[test]
    fn markers_with_text_on_the_same_row() {
        for (text, letter) in [("a) Løs likningen", 'a'), (" B) x + 1", 'b'), ("c) \"tekst\"", 'c')]
        {
            assert_eq!(marker_with_text(text), Some(letter), "{text}");
        }
        // Selve merket, og alt som ikke starter som et merke, er ikke «merke med tekst».
        for text in ["b)", " a) ", "f(x) = 1", "1) x", "ab) x", "(b) x", "", "æ) x"] {
            assert_eq!(marker_with_text(text), None, "{text}");
        }
    }

    fn rows(surface: SurfaceKind, numbers: &[usize]) -> Vec<SubtaskRow> {
        numbers.iter().map(|&row| SubtaskRow { surface, row }).collect()
    }

    #[test]
    fn grouping_follows_the_sketch() {
        use SurfaceKind::{Plane, Space};
        // Som i p3-merker.html: b) to ganger i 2D, og b) i 3D.
        let plane =
            vec!["k := 5", "a)", "f(x) := x^2", "Løs(f(x) = 0)", "b)", "f'(x)", "", "b)", "f(2)"];
        let space = vec!["A := (1, 2, 0)", "b)", "Avstand(A, (0,0,0))", "c)"];
        let groups = group([(Plane, plane), (Space, space)]);
        let letters: Vec<_> = groups.iter().map(|g| g.letter.as_deref()).collect();
        assert_eq!(letters, [None, Some("a"), Some("b"), Some("c")]);
        let mut first = rows(Plane, &[1]);
        first.extend(rows(Space, &[1]));
        assert_eq!(groups[0].rows, first);
        assert_eq!(groups[1].rows, rows(Plane, &[3, 4]));
        let mut b = rows(Plane, &[6, 9]);
        b.extend(rows(Space, &[3]));
        assert_eq!(groups[2].rows, b);
        assert!(groups[3].rows.is_empty(), "en bokstav uten rader er med");
    }

    #[test]
    fn no_unlettered_group_without_rows() {
        let groups = group([(SurfaceKind::Plane, vec!["a)", "x"]), (SurfaceKind::Space, vec![])]);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].letter.as_deref(), Some("a"));
        assert!(group([(SurfaceKind::Plane, vec![])]).is_empty());
    }

    #[test]
    fn next_letter_is_after_the_highest() {
        assert_eq!(next_letter([]), Some('a'));
        assert_eq!(next_letter(["x", "a)", "c)"]), Some('d'));
        assert_eq!(next_letter(["B)"]), Some('c'));
        assert_eq!(next_letter(["z)"]), None);
    }
}
