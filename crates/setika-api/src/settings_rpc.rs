//! Kommandoene for innstillinger, egenskaper, eksport og eksamensmodus.

use crate::wire::{arguments, reply};
use serde::Deserialize;
use serde_json::Value;
use setika_expr::Message;
use setika_expr::msg;

use crate::ExamStatus;
use crate::ExamSummary;
use crate::PropsDto;
use crate::ViewAck;
use crate::ViewState;
use crate::render::export::ImageRequest;
use crate::{AppSettings, DocSettings, ExamEventKind, Host, ViewUpdate};

#[derive(Deserialize)]
struct NewAppSettings {
    settings: AppSettings,
}

#[derive(Deserialize)]
struct NewSettings {
    settings: DocSettings,
}

#[derive(Deserialize)]
struct Update {
    update: ViewUpdate,
}

#[derive(Deserialize)]
struct Ids {
    ids: Vec<u64>,
}

#[derive(Deserialize)]
struct MoveSlider {
    id: u64,
    x: f64,
    y: f64,
    gesture: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Start {
    block_paste: bool,
    #[serde(default)]
    utc_offset_minutes: i32,
    /// Eksamensprofilen (KR1).
    #[serde(default)]
    profile: Option<crate::exam_policy::ExamProfile>,
    /// Kandidatnummeret i besvarelsen (D352).
    #[serde(default)]
    candidate: String,
}

#[derive(Deserialize)]
struct Event {
    kind: ExamEventKind,
}

pub(crate) fn rpc(host: &mut Host, command: &str, args: Value) -> Result<Value, Message> {
    match command {
        "app_settings" => reply::<AppSettings>(host.app_settings()),
        "set_app_settings" => reply::<AppSettings>(
            host.set_app_settings(arguments::<NewAppSettings>(args)?.settings)?,
        ),
        "set_settings" => {
            // Dokumentets valg gjelder alle oppgavene, visningsvalgene bare denne.
            let settings = arguments::<NewSettings>(args)?.settings;
            host.session.set_settings(settings);
            host.sync_document_settings();
            reply::<DocSettings>(host.session.settings())
        }
        "view_state" => reply::<ViewState>(host.session.view_state()),
        "set_view_state" => {
            reply::<ViewAck>(host.session.set_view_state(arguments::<Update>(args)?.update))
        }
        "object_props" => {
            reply::<Vec<PropsDto>>(host.session.object_props(&arguments::<Ids>(args)?.ids))
        }
        "move_slider" => {
            let a: MoveSlider = arguments(args)?;
            reply::<bool>(host.session.move_slider(a.id, a.x, a.y, a.gesture))
        }
        "render_svg" => {
            reply::<String>(host.session.export_svg(&arguments::<ImageRequest>(args)?)?)
        }
        "exam_start" => {
            let a: Start = arguments(args)?;
            reply::<ExamStatus>(host.start_exam_as(
                a.block_paste,
                a.profile,
                &a.candidate,
                a.utc_offset_minutes,
            )?)
        }
        "exam_status" => reply::<ExamStatus>(host.exam_status()),
        "exam_event" => reply::<ExamStatus>(host.exam_event(arguments::<Event>(args)?.kind)),
        "exam_end" => reply::<ExamSummary>(host.end_exam()?),
        "exam_summary" => reply::<Option<ExamSummary>>(host.exam_summary()),
        "exam_log_seen" => {
            host.exam_log_seen();
            reply::<ExamStatus>(host.exam_status())
        }
        other => Err(msg!("rpc.unknownCommand", name = other)),
    }
}

#[test]
fn document_settings_undo_and_redo_affect_all_tasks() {
    let mut h = Host::new(None);
    h.task_add(None).unwrap();
    let old = h.session.settings();
    let mut new = old.clone();
    new.angle_unit = setika_doc::AngleUnit::Degrees;
    rpc(&mut h, "set_settings", serde_json::json!({"settings":new})).unwrap();
    for (action, expected) in [("undo", old), ("redo", new)] {
        crate::rpc::call(&mut h, action, serde_json::json!({})).unwrap();
        assert!(h.sessions().all(|(_, s)| s.settings() == expected));
    }
}
