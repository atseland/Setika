//! Klikkverktøyene: valg, verdier, avbryt og forhåndsvisning.

use super::*;
use crate::cas;
use crate::cas::rows::RowNumber;
use crate::format::UNKNOWN_PIXEL;
use crate::toolbox;
use setika_expr::ParseError;
use setika_expr::commands::{self, Op, VectorOp};
use setika_geo::{Click, NextPick, ObjectKind};

/// Det et verktøyvalg i planet pekte på.
pub(crate) enum Pointed {
    /// Et sted i grafikkfeltet; `tolerance` er treffradien.
    At { position: Point2, tolerance: f64 },
    /// Et objekt valgt fra listen over objektene, med ankerpunktet.
    Object { id: ObjectId, at: Point2 },
}

impl Session {
    /// Svaret på et klikk: utfallet og det verktøyet har valgt så langt.
    pub(crate) fn tool_result(&self, outcome: Result<ToolOutcome, GeoError>) -> ToolResult {
        let mut result = ToolResult {
            status: ToolStatus::Ignored,
            selected: self.surface.active.selected(),
            selected_names: Vec::new(),
            picks: self.surface.active.pick_count(),
            next: None,
            created: Vec::new(),
            error: None,
            asks: None,
        };
        match outcome {
            Ok(ToolOutcome::Ignored) => {}
            Ok(ToolOutcome::Pending) => {
                result.status = ToolStatus::Pending;
                result.next = self.surface.active.next_pick().map(|n| match n {
                    NextPick::Point => NextPickDto::Point,
                    NextPick::Object => NextPickDto::Object,
                    NextPick::Either => NextPickDto::Either,
                });
            }
            Ok(ToolOutcome::NeedsValue) => {
                result.status = ToolStatus::NeedsValue;
                result.asks = self.surface.active.question();
            }
            Ok(ToolOutcome::Created(ids)) => {
                result.status = ToolStatus::Created;
                result.created = ids.iter().map(|id| id.0).collect();
            }
            Err(e) => {
                result.status = ToolStatus::Error;
                result.error = Some(geo_error(&e, None).into());
            }
        }
        result.selected_names = result
            .selected
            .iter()
            .filter_map(|id| self.surface.construction.get(ObjectId(*id)))
            .map(|o| o.name.clone())
            .collect();
        result
    }

    /// Et klikk med et verktøy valgt.
    pub fn tool_click(&mut self, click: &ToolClick) -> ToolResult {
        let valid = click.x.is_finite() && click.y.is_finite() && click.units_per_px > 0.0;
        let pointed = valid.then(|| Pointed::At {
            position: Point2::new(click.x, click.y),
            tolerance: HIT_PX * click.units_per_px,
        });
        self.pick_in(&click.tool, pointed, click.x_range, click.units_per_px)
    }

    /// Et valg med pekeren eller fra tastaturet. Det verktøyet lager, blir en CAS-rad;
    /// nye punkter rundes av etter `units_per_px`.
    pub(crate) fn pick_in(
        &mut self,
        tool: &str,
        pointed: Option<Pointed>,
        view: Option<[f64; 2]>,
        units_per_px: f64,
    ) -> ToolResult {
        // Punktverktøyet på en kurve fra en punkt- eller vektorfunksjon skriver `Punkt(r(a))`
        // (B27).
        if toolbox::plane_tool(tool) == Some(Tool::Point)
            && let Some((curve, at)) = self.curve_under(pointed.as_ref())
        {
            return self.curve_point_click(&curve, at);
        }
        self.surface.cas_tool = Some(units_per_px);
        // Hvert utdata fra et eget verktøy er noe eleven har valgt; ingenting av det slettes.
        let keep_all = tool.starts_with(crate::custom_tools::PREFIX);
        self.as_cas_row(units_per_px, keep_all, |s| s.plane_pick(tool, pointed, view))
    }

    /// Kurvefunksjonen øverst under pekeren, eller den valgt fra objektlisten, og stedet.
    fn curve_under(&self, pointed: Option<&Pointed>) -> Option<(String, Option<Point2>)> {
        let c = &self.surface.construction;
        let (id, at) = match *pointed? {
            Pointed::At { position, tolerance } => {
                (*c.hit_test(position.x, position.y, tolerance).first()?, position)
            }
            Pointed::Object { id, at } => (id, at),
        };
        self.curve_function(id).map(|name| (name, Some(at)))
    }

    /// Navnet på objektet `id` når det er kurven til en punkt- eller vektorfunksjon.
    pub(crate) fn curve_function(&self, id: ObjectId) -> Option<String> {
        let c = &self.surface.construction;
        let object = c.get(id)?;
        if !matches!(object.kind, ObjectKind::Curve | ObjectKind::Curve3) {
            return None;
        }
        let rows = document::rows(c);
        cas::rows::is_curve_function(&rows, c, &object.name).then(|| object.name.clone())
    }

    /// Sett et punkt på kurven `curve`: en ny rad `A := Punkt(r(a))` med sin egen glider, der
    /// punktet ligger nærmest `at`. Raden og plasseringen er ett angresteg.
    pub(crate) fn curve_point_click(&mut self, curve: &str, at: Option<Point2>) -> ToolResult {
        self.end_gesture();
        self.surface.active.clear();
        self.surface.protocol_step = None;
        let outcome = self.grouped(|s| {
            let rows = document::rows(&s.surface.construction);
            let used = cas::rows::defined_names(&rows);
            let name = s.surface.construction.free_name(ObjectKind::Point, &used);
            let call = commands::norwegian(Op::Vector(VectorOp::Point));
            match s.cas_eval(rows.len() + 1, &format!("{name} := {call}({curve})"), CasMode::Exact)
            {
                CasResult::Error { error, .. } => Err(error),
                CasResult::Ok { row } => {
                    let Some(id) = row.object.map(ObjectId) else { return Ok(Vec::new()) };
                    // Navnet står i raden, men det er motorens og viker for et navn eleven
                    // skriver (D363, #10).
                    if let Err(e) = s.surface.construction.mark_automatic(id) {
                        return Err(geo_error(&e, None).into());
                    }
                    if let Some(at) = at
                        && s.surface.construction.is_draggable_point(id)
                    {
                        // Feiler flyttingen, står punktet der glideren startet.
                        let _ = s.surface.construction.drag_point(id, at.x, at.y);
                    }
                    Ok(vec![id])
                }
            }
        });
        match outcome {
            Ok(created) => self.tool_result(Ok(ToolOutcome::Created(created))),
            Err(error) => {
                let mut result = self.tool_result(Ok(ToolOutcome::Ignored));
                result.status = ToolStatus::Error;
                result.error = Some(error);
                result
            }
        }
    }

    /// I CAS blir det verktøyet lager, en rad, og handlingen og raden er ett angresteg. Med
    /// `keep_all` står det raden ikke lager, igjen med egne rader.
    pub(crate) fn as_cas_row(
        &mut self,
        units_per_px: f64,
        keep_all: bool,
        act: impl FnOnce(&mut Self) -> ToolResult,
    ) -> ToolResult {
        self.as_row_with(units_per_px, keep_all, None, act)
    }

    /// Som [`Self::as_cas_row`] for verdien et verktøy venter på. Tall fra radene (`a := 2`) kan
    /// stå i feltet, og raden skrives med navnet, så figuren følger det (D400).
    pub(crate) fn as_value_row(
        &mut self,
        text: &str,
        act: impl FnOnce(&mut Self, Result<Expr, ParseError>) -> ToolResult,
    ) -> ToolResult {
        let units_per_px = self.surface.cas_tool.unwrap_or(UNKNOWN_PIXEL);
        let number = cas::rows::row_number(&self.surface.construction, text);
        let value = match &number {
            Some(number) => Ok(number.source.clone()),
            None => self.surface.construction.parse(text),
        };
        let closed = value.as_ref().is_ok_and(|v| v.free_symbols().is_empty());
        self.as_row_with(units_per_px, false, number.as_ref(), |s| {
            let (construction, tool) = (s.surface.construction.clone(), s.surface.active.clone());
            let result = act(s, value);
            // Et tall figuren ikke kan lages med (radius `1/0` eller -1), gir ingen rad uten svar:
            // verktøyet sier det og venter fortsatt på et tall. Et navn kan få en annen verdi.
            let undefined = |id: &u64| {
                s.surface.construction.value(ObjectId(*id)).is_some_and(|v| !v.is_defined())
            };
            let created = result.status == ToolStatus::Created;
            if !(closed && created && result.created.iter().any(undefined)) {
                return result;
            }
            (s.surface.construction, s.surface.active) = (construction, tool);
            s.tool_result(Err(GeoError::Symbolic(msg!("cas.undefined"))))
        })
    }

    /// `number`: verdien skrevet med navn fra radene, som raden skal beholde.
    fn as_row_with(
        &mut self,
        units_per_px: f64,
        keep_all: bool,
        number: Option<&RowNumber>,
        act: impl FnOnce(&mut Self) -> ToolResult,
    ) -> ToolResult {
        let before = self.begin_rows();
        let mut result = act(self);
        if result.status == ToolStatus::Created {
            let created: Vec<ObjectId> = result.created.iter().map(|id| ObjectId(*id)).collect();
            match self.adopt(&created, units_per_px, keep_all) {
                Ok(kept) => {
                    if let Some(number) = number {
                        self.write_value(number);
                    }
                    result.created = kept.iter().map(|id| id.0).collect();
                }
                Err(e) => {
                    self.surface.construction.reserve_names(Default::default());
                    self.surface.construction.cancel_group();
                    return self.tool_result(Err(e));
                }
            }
        }
        // Det verktøyet laget som raden ikke eier, får egne rader.
        self.end_rows(before);
        result
    }

    /// Den nye raden nederst får verdien slik eleven skrev den.
    fn write_value(&mut self, number: &RowNumber) {
        let c = &mut self.surface.construction;
        let mut rows = document::rows(c);
        let Some(id) = rows.last().and_then(|r| r.graphics) else { return };
        if cas::rows::write_last_argument(c, &mut rows, id, number) {
            c.set_rows(rows.iter().map(document::text_row).collect());
        }
    }

    /// Det eneste stedet et valg går til et verktøy i planet. `view` er `x`-intervallet grafer
    /// søkes i. Uten noe å peke på, eller med et ukjent verktøy, forkastes det påbegynte.
    pub(crate) fn plane_pick(
        &mut self,
        tool: &str,
        pointed: Option<Pointed>,
        view: Option<[f64; 2]>,
    ) -> ToolResult {
        self.end_gesture();
        // Verktøy virker på hele konstruksjonen.
        self.surface.protocol_step = None;
        let outcome = match (tool.strip_prefix(crate::custom_tools::PREFIX), pointed) {
            (Some(name), Some(pointed)) => self.tools.find(name).cloned().map(|found| {
                let session = self.surface.active.resume_custom(found);
                if let Some([from, to]) = view {
                    session.set_view(from, to);
                }
                match pointed {
                    Pointed::At { position, tolerance } => {
                        session.click_world(&mut self.surface.construction, position, tolerance)
                    }
                    Pointed::Object { id, at } => {
                        session.click(&mut self.surface.construction, Click::on(id, at.x, at.y))
                    }
                }
            }),
            (None, Some(pointed)) => toolbox::plane_tool(tool).map(|tool| {
                let session = self.surface.active.resume_plane(tool);
                if let Some([from, to]) = view {
                    session.set_view(from, to);
                }
                match pointed {
                    Pointed::At { position, tolerance } => {
                        session.click_world(&mut self.surface.construction, position, tolerance)
                    }
                    Pointed::Object { id, at } => {
                        session.click(&mut self.surface.construction, Click::on(id, at.x, at.y))
                    }
                }
            }),
            (_, None) => None,
        };
        let outcome = outcome.unwrap_or_else(|| {
            self.surface.active.clear();
            Ok(ToolOutcome::Ignored)
        });
        self.tool_result(outcome)
    }

    /// Oppgi tallet et verktøy venter på.
    pub fn tool_value(&mut self, text: &str) -> ToolResult {
        if let Some(result) = self.space_tool_value(text) {
            return result;
        }
        // Tekstverktøyet tar teksten slik den er skrevet.
        if self.surface.active.plane().is_some_and(|tool| tool.tool() == Tool::Text) {
            let units_per_px = self.surface.cas_tool.unwrap_or(UNKNOWN_PIXEL);
            let text = Expr::Text(text.to_owned());
            return self.as_cas_row(units_per_px, false, |s| s.plane_value(Ok(text)));
        }
        self.as_value_row(text, Self::plane_value)
    }

    fn plane_value(&mut self, parsed: Result<Expr, ParseError>) -> ToolResult {
        self.end_gesture();
        let outcome = match (self.surface.active.plane_mut(), parsed) {
            (Some(tool), Ok(expr)) => tool.provide_value(&mut self.surface.construction, expr),
            (None, _) => Err(GeoError::NoPendingValue),
            (_, Err(e)) => Err(GeoError::InvalidExpression(e.message)),
        };
        self.tool_result(outcome)
    }

    /// Avbryt verktøyet. `true` hvis det var noe å avbryte.
    pub fn tool_cancel(&mut self) -> bool {
        self.surface.active.cancel()
    }

    /// Gummistrikken: det verktøyet ville laget hvis det ble klikket i `(x, y)`.
    pub fn tool_preview(&self, tool: &str, vp: &Viewport, x: f64, y: f64) -> DrawList {
        let Some(tool) = toolbox::plane_tool(tool).filter(|t| *t != Tool::Move) else {
            return DrawList::default();
        };
        if !(x.is_finite() && y.is_finite() && vp.width_px >= 1.0 && vp.height_px >= 1.0) {
            return DrawList::default();
        }
        let fresh;
        let session = match self.surface.active.plane() {
            Some(session) if session.tool() == tool => session,
            _ => {
                fresh = ToolSession::new(tool);
                &fresh
            }
        };
        let tolerance = HIT_PX * (vp.xmax - vp.xmin) / vp.width_px;
        let primitives = session.preview(&self.surface.construction, Point2::new(x, y), tolerance);
        DrawList { items: draw::preview(&primitives, vp) }
    }
}
