use std::collections::BTreeMap;
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use setika_doc::*;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

/// En tom mappe som fjernes igjen.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("setika-doc-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        TempDir(path)
    }

    fn entries(&self) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(&self.0)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn zip_with(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in entries {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// Et arkiv med `document.json` og en PNG til hvert bilde dokumentet nevner, så bare det testen
/// endrer i JSON-en kan feile.
fn file_with(document: &Value) -> Vec<u8> {
    let json = document.to_string();
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    for (index, task) in document["tasks"].as_array().into_iter().flatten().enumerate() {
        for (key, program) in task["python"].as_object().into_iter().flatten() {
            let images = program["run"]["images"].as_array().map_or(0, Vec::len);
            let folder = if key.is_empty() {
                format!("python/{}", index + 1)
            } else {
                format!("python/{}/{key}", index + 1)
            };
            entries.extend((1..=images).map(|n| (format!("{folder}/figur-{n}.png"), png(1, 1))));
        }
    }
    let mut files: Vec<(&str, &[u8])> = vec![("document.json", json.as_bytes())];
    files.extend(entries.iter().map(|(name, data)| (name.as_str(), data.as_slice())));
    zip_with(&files)
}

fn graphics_view(offset: f64, grid_type: GridType) -> GraphicsView {
    GraphicsView {
        viewport: ViewportBounds {
            xmin: -offset,
            xmax: offset,
            ymin: -offset / 2.0,
            ymax: offset / 3.0,
        },
        axes_visible: false,
        grid_visible: false,
        grid_type,
        numbers_visible: false,
        x_label: "t".into(),
        y_label: "s".into(),
        lock_ratio: false,
        ratio: offset,
        background: "#102030".into(),
        viewport_saved: true,
        axes_from: vec!["data1Linje".into(), "data2Linje".into()],
        unknown: later("visning"),
    }
}

/// Et felt appen ikke kjenner.
fn later(value: &str) -> UnknownFields {
    UnknownFields::from([("senere".to_owned(), json!(value))])
}

/// Et dokument der hvert felt har en annen verdi enn standardverdien, med to oppgaver.
fn full_document() -> Document {
    Document {
        format: FormatVersion::CURRENT,
        metadata: Metadata {
            title: "Oppgave 3 – æøå".into(),
            created: 1_700_000_000_000,
            modified: 1_700_000_100_000,
            app_version: "9.8.7".into(),
            unknown: later("metadata"),
        },
        header: Header {
            candidate: "1234".into(),
            subject: "R1".into(),
            date: "2027-05-20".into(),
            unknown: later("topptekst"),
        },
        cas_log_attached: true,
        unanswered_hidden: true,
        settings: Settings {
            rounding: Rounding { mode: RoundingMode::SignificantFigures, digits: 5 },
            angle_unit: AngleUnit::Radians,
            language: Language::Nn,
            font_size: 22,
            labeling: Labeling::PointsOnly,
            answer_form: AnswerForm::Decimal,
            unknown: later("valg"),
        },
        tasks: vec![full_task(), second_task()],
        unknown: BTreeMap::from([
            // Eldre versjoner skrev dette feltet; det brukes ikke, men blir stående.
            ("examMode".into(), json!({ "enabled": false })),
            ("senere".into(), json!([1, 2])),
        ]),
    }
}

/// En annen oppgave med et objekt med samme navn som i den første.
fn second_task() -> Task {
    Task {
        name: "Oppgave 2".into(),
        plane: SurfaceContent {
            objects: vec![ObjectRecord {
                name: "M".into(),
                kind: "point".into(),
                definition: "M = (5, 6)".into(),
                ..ObjectRecord::default()
            }],
            ..SurfaceContent::default()
        },
        python: BTreeMap::from([(
            String::new(),
            PythonProgram { text: "print('to')\n".into(), ..PythonProgram::default() },
        )]),
        ..Task::default()
    }
}

/// En oppgave der hvert felt har en annen verdi enn standardverdien.
fn full_task() -> Task {
    Task {
        attach_python: true,
        attach_sheet: true,
        images: BTreeMap::new(),
        name: "Oppgave 1 – æøå".into(),
        space: SurfaceContent {
            objects: vec![ObjectRecord {
                name: "S".into(),
                kind: "plane3".into(),
                definition: "S: x + y + z = 1".into(),
                ..ObjectRecord::default()
            }],
            cas_rows: vec![CasRow { input: "x + y + z = 1".into(), ..CasRow::default() }],
            unknown: later("flate"),
        },
        plane: SurfaceContent {
            unknown: UnknownFields::new(),
            objects: vec![
                ObjectRecord {
                    name: "M".into(),
                    kind: "point".into(),
                    definition: "M = (1, 2)".into(),
                    tool_definition: Some(json!({"tool": "Midpoint", "args": ["A", "B"]})),
                    style: Style {
                        color: "#ff0000".into(),
                        thickness: 4.5,
                        point_size: 11.0,
                        line_dash: LineDash::DashDot,
                        fill_opacity: 0.75,
                        label_visible: false,
                        label_mode: LabelMode::NameAndValue,
                        layer: 3,
                        hidden: true,
                        auxiliary: true,
                        fixed: true,
                        dash_auto: false,
                        point_style: PointStyle::Cross,
                        condition: Some("a > 2".into()),
                        unselectable: true,
                        unknown: later("stil"),
                    },
                    caption: Some("Midtpunktet".into()),
                    unknown: later("objekt"),
                },
                ObjectRecord { name: "f".into(), ..ObjectRecord::default() },
            ],
            cas_rows: vec![CasRow {
                input: "solve(x^2 = 2)".into(),
                graphics: None,
                interpretation: Some(Interpretation::Definition),
                flipped: true,
                long_exact: true,
                kept_from: None,
                included: Some(false),
                hidden_by_engine: true,
                sliders: vec![CasSlider { name: "a".into(), object: "a_r1".into() }],
                hidden_companions: vec![0],
                resting: vec![ObjectRecord { name: "g".into(), ..ObjectRecord::default() }],
                mode: CasMode::Numeric,
                output: Some(CasOutput {
                    text: "x = 1.41".into(),
                    latex: Some(r"x = 1.41".into()),
                    unknown: later("svar"),
                }),
                unknown: later("rad"),
            }],
        },
        spreadsheet: BTreeMap::from([("A1".into(), "2".into()), ("B7".into(), "=A1^2".into())]),
        spreadsheet_layout: Some(json!({"widths": {"A": 120}})),
        views: Views {
            graphics: graphics_view(3.0, GridType::Polar),
            view3d: View3d {
                axis_names: Default::default(),
                camera: Camera {
                    azimuth: 1.25,
                    elevation: -0.5,
                    distance: 42.0,
                    target: [1.0, 2.0, 3.0],
                },
                camera_saved: true,
                unknown: later("rom"),
            },
            unknown: later("visninger"),
        },
        layout: Layout {
            sub_app: SubApp::TreD,
            panels: vec![Panel {
                id: "algebra".into(),
                visible: true,
                size: 0.3,
                unknown: later("panel"),
            }],
            unknown: later("oppsett"),
        },
        // Valgene står i dokumentet, ikke i oppgaven.
        settings: Settings::default(),
        probability: Some(serde_json::json!({ "distribution": "normal" })),
        dynamics: Some(serde_json::json!({ "keep": true, "traces": [] })),
        custom_tools: Some(serde_json::json!([{ "name": "Passer" }])),
        python: BTreeMap::from([(
            String::new(),
            PythonProgram {
                text: "print('hei æøå')\n".into(),
                unknown: later("python"),
                run: Some(PythonRun {
                    output: "hei\n".into(),
                    code: python_fingerprint("print('hei æøå')\n"),
                    images: vec![
                        PythonImage {
                            unknown: later("bilde"),
                            ..PythonImage::from_png(png(3, 2), "Figur 1".into()).unwrap()
                        },
                        PythonImage::from_png(png(5, 4), "Tegning".into()).unwrap(),
                    ],
                    unknown: later("kjøring"),
                }),
                ..PythonProgram::default()
            },
        )]),
        answers: BTreeMap::from([("a".into(), "x = 2 – æøå".into())]),
        figures: BTreeMap::from([(
            "b".into(),
            ViewportBounds { xmin: -1.0, xmax: 4.0, ymin: -2.0, ymax: 3.0 },
        )]),
        unknown: later("oppgave"),
    }
}

/// Den første oppgaven i et dokument som er lest.
fn first(document: &Document) -> &Task {
    &document.tasks[0]
}

/// Et dokument med én oppgave.
fn single(task: Task) -> Document {
    Document { tasks: vec![task], ..Document::default() }
}

/// JSON-en til et 3.0-dokument med én oppgave med innholdet `task`.
fn one_task(task: Value) -> Value {
    json!({"format": FormatVersion::CURRENT, "tasks": [task]})
}

#[test]
fn every_field_round_trips() {
    let document = full_document();
    assert_eq!(from_bytes(&to_bytes(&document).unwrap()).unwrap(), document);

    let dir = TempDir::new();
    let path = dir.0.join("oppgave.setika");
    save(&document, &path).unwrap();
    assert_eq!(load(&path).unwrap(), document);
}

#[test]
fn default_and_new_documents_round_trip() {
    for document in [Document::default(), Document::new("Ny")] {
        assert_eq!(from_bytes(&to_bytes(&document).unwrap()).unwrap(), document);
    }
    let mut document = Document::new("Ny");
    assert!(document.metadata.created > 0);
    document.metadata.modified = 0;
    document.touch();
    assert!(document.metadata.modified >= document.metadata.created);
}

#[test]
fn json_uses_the_agreed_names() {
    let value = serde_json::to_value(full_document()).unwrap();
    assert_eq!(value["format"], json!({"major": 3, "minor": 16}));
    assert_eq!(value["casLogAttached"], true);
    assert_eq!(value["header"]["date"], "2027-05-20");
    let task = &value["tasks"][0];
    assert_eq!(task["attachPython"], true);
    assert_eq!(task["attachSheet"], true);
    assert_eq!(task["answers"]["a"], "x = 2 – æøå");
    assert_eq!(task["figures"]["b"], json!({"xmin": -1.0, "xmax": 4.0, "ymin": -2.0, "ymax": 3.0}));
    assert_eq!(task["plane"]["casRows"][0]["included"], false);
    assert_eq!(task["name"], "Oppgave 1 – æøå");
    assert_eq!(task["plane"]["casRows"][0]["mode"], "numeric");
    assert_eq!(task["layout"]["subApp"], "3d");
    // Alle seriene i et linjediagram (E80, B4).
    assert_eq!(task["views"]["graphics"]["axesFrom"], json!(["data1Linje", "data2Linje"]));
    assert_eq!(value["settings"]["language"], "nn");
    assert_eq!(value["header"]["candidate"], "1234");
    assert_eq!(task["plane"]["objects"][0]["toolDefinition"]["tool"], "Midpoint");
    // Valgene står bare i dokumentet.
    assert!(task.get("settings").is_none());
}

#[test]
fn archive_has_readme_and_deflated_document() {
    let mut document = full_document();
    for task in &mut document.tasks {
        task.python.clear();
    }
    let bytes = to_bytes(&document).unwrap();
    let mut archive = ZipArchive::new(Cursor::new(&bytes)).unwrap();
    assert_eq!(archive.len(), 2);
    let mut readme = String::new();
    archive.by_name("README.txt").unwrap().read_to_string(&mut readme).unwrap();
    assert!(readme.contains("Setika"));
    let method = archive.by_name("document.json").unwrap().compression();
    assert_eq!(method, zip::CompressionMethod::Deflated);
}

#[test]
fn big_document_round_trips_quickly() {
    let template = full_task().plane.objects.remove(0);
    let mut task = Task::default();
    task.plane.objects = (0..10_000)
        .map(|i| ObjectRecord {
            name: format!("P_{i}"),
            definition: format!("P_{i} = ({i}, {})", i * 7 % 1000),
            ..template.clone()
        })
        .collect();
    let document = Document { tasks: vec![task], ..Document::new("Stor") };
    let dir = TempDir::new();
    let path = dir.0.join("stor.setika");

    let start = Instant::now();
    save(&document, &path).unwrap();
    let loaded = load(&path).unwrap();
    let elapsed = start.elapsed();

    assert_eq!(loaded, document);
    // Ca. 0.4 s i debug på en M-Mac, 1.2 s på en delt CI-maskin. Grensen skal fange kvadratisk
    // oppførsel (som ville gitt titalls sekunder), ikke variasjon mellom maskiner.
    assert!(elapsed < Duration::from_secs(4), "{elapsed:?}");
    println!("10 000 objekter: {elapsed:?}");
}

#[test]
fn corrupted_files_give_errors() {
    let good = to_bytes(&full_document()).unwrap();
    let truncated = &good[..good.len() / 2];
    for bytes in [&b""[..], b"dette er ikke en zip-fil", truncated] {
        let error = from_bytes(bytes).unwrap_err();
        assert!(matches!(error, DocError::Archive(_)), "{error:?}");
        assert!(error.to_string().contains("skadet"));
    }

    // Skadet innhold i et ellers lesbart arkiv.
    let json = &serde_json::to_vec(&json!({"format": FormatVersion::CURRENT})).unwrap()[..];
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("document.json", stored).unwrap();
    zip.write_all(json).unwrap();
    let mut bytes = zip.finish().unwrap().into_inner();
    let at = bytes.windows(json.len()).position(|w| w == json).unwrap();
    bytes[at] = b'[';
    assert!(matches!(from_bytes(&bytes), Err(DocError::Archive(_))));
}

#[test]
fn bad_contents_give_errors() {
    let missing = zip_with(&[("README.txt", b"hei")]);
    assert!(matches!(from_bytes(&missing), Err(DocError::MissingDocument)));

    let not_json = zip_with(&[("document.json", b"{")]);
    assert!(matches!(from_bytes(&not_json), Err(DocError::Json(_))));

    for value in [json!({}), json!([]), json!({"format": "en"})] {
        assert!(matches!(from_bytes(&file_with(&value)), Err(DocError::Invalid(_))), "{value}");
    }

    let wrong_type = one_task(json!({"plane": {"objects": 5}}));
    assert!(matches!(from_bytes(&file_with(&wrong_type)), Err(DocError::Json(_))));
    let wrong_type = json!({"format": FormatVersion::CURRENT, "tasks": {"plane": {}}});
    assert!(matches!(from_bytes(&file_with(&wrong_type)), Err(DocError::Json(_))));

    assert!(matches!(load("/finnes/ikke.setika"), Err(DocError::Io { .. })));
}

#[test]
fn newer_major_version_is_refused_in_norwegian() {
    // Innholdet kan ha en helt annen form; versjonen sjekkes først.
    let future = json!({"format": {"major": 4, "minor": 4}, "tasks": "noe helt annet"});
    let error = from_bytes(&file_with(&future)).unwrap_err();
    assert!(matches!(error, DocError::NewerVersion { .. }), "{error:?}");
    let message = error.to_string();
    assert!(message.contains("nyere versjon") && message.contains("4.4"), "{message}");
}

#[test]
fn unknown_fields_and_choices_from_newer_minor_versions_are_ignored() {
    let mut value = serde_json::to_value(full_document()).unwrap();
    value["format"]["minor"] = json!(17);
    value["nyttFelt"] = json!({"a": 1});
    value["metadata"]["forfatter"] = json!("x");
    let task = &mut value["tasks"][0];
    task["plane"]["objects"][0]["style"]["skygge"] = json!(true);
    task["plane"]["objects"][0]["style"]["lineDash"] = json!("wavy");
    task["views"]["graphics"]["gridType"] = json!("hex");
    task["layout"]["subApp"] = json!("statistikk");
    value["settings"]["language"] = json!("se");
    let document = from_bytes(&file_with(&value)).unwrap();
    assert_eq!(document.format, FormatVersion { major: 3, minor: 17 });
    let task = first(&document);
    assert_eq!(task.plane.objects[0].style.line_dash, LineDash::Solid);
    assert_eq!(task.views.graphics.grid_type, GridType::Major);
    assert_eq!(task.layout.sub_app, SubApp::Cas);
    assert_eq!(document.settings.language, Language::Nb);
    assert_eq!(document.settings.font_size, 22);

    // Ved lagring merkes filen med formatet den faktisk skrives i.
    let saved = from_bytes(&to_bytes(&document).unwrap()).unwrap();
    assert_eq!(saved.format, FormatVersion::CURRENT);
}

#[test]
fn a_cas_row_remembers_how_it_is_read() {
    let mut document = full_document();
    document.tasks[0].plane.cas_rows[0].interpretation = Some(Interpretation::Equation);
    let back = from_bytes(&to_bytes(&document).unwrap()).unwrap();
    assert_eq!(first(&back).plane.cas_rows[0].interpretation, Some(Interpretation::Equation));
    // Uten valg skrives ikke feltet, og en fil uten feltet åpnes som før.
    let mut plain = serde_json::to_value(full_document()).unwrap();
    let row = &mut plain["tasks"][0]["plane"]["casRows"][0];
    row.as_object_mut().unwrap().remove("interpretation");
    let read = from_bytes(&file_with(&plain)).unwrap();
    assert_eq!(first(&read).plane.cas_rows[0].interpretation, None);
    let value = serde_json::to_value(&back).unwrap();
    assert_eq!(value["tasks"][0]["plane"]["casRows"][0]["interpretation"], json!("equation"));
    // Et valg fra en nyere versjon som denne ikke kjenner, gir standardlesingen.
    plain["tasks"][0]["plane"]["casRows"][0]["interpretation"] = json!("noeNytt");
    let read = from_bytes(&file_with(&plain)).unwrap();
    assert_eq!(first(&read).plane.cas_rows[0].interpretation, None);
}

#[test]
fn spreadsheet_sub_app_is_saved_and_read() {
    let mut document = full_document();
    document.tasks[0].layout.sub_app = SubApp::Regneark;
    let back = from_bytes(&to_bytes(&document).unwrap()).unwrap();
    assert_eq!(first(&back).layout.sub_app, SubApp::Regneark);
    let mut value = serde_json::to_value(full_document()).unwrap();
    value["tasks"][0]["layout"]["subApp"] = json!("regneark");
    let read = from_bytes(&file_with(&value)).unwrap();
    assert_eq!(first(&read).layout.sub_app, SubApp::Regneark);
}

#[test]
fn removed_graph_and_geometry_sub_apps_open_in_cas() {
    for removed in ["graf", "geometri"] {
        let mut value = serde_json::to_value(full_document()).unwrap();
        value["tasks"][0]["layout"]["subApp"] = json!(removed);
        let read = from_bytes(&file_with(&value)).unwrap();
        assert_eq!(first(&read).layout.sub_app, SubApp::Cas, "{removed}");
    }
    let mut value = serde_json::to_value(full_document()).unwrap();
    value["tasks"][0]["layout"].as_object_mut().unwrap().remove("subApp");
    assert_eq!(first(&from_bytes(&file_with(&value)).unwrap()).layout.sub_app, SubApp::Cas);
}

#[test]
fn missing_fields_get_defaults() {
    let value = one_task(json!({"plane": {"objects": [{"definition": "a = 1"}]}}));
    let document = from_bytes(&file_with(&value)).unwrap();
    assert_eq!(first(&document).plane.objects[0].style, Style::default());
    assert_eq!(first(&document).name, "");
    assert_eq!(document.settings, Settings::default());
    assert_eq!(document.header, Header::default());
    // Uten oppgaver er listen tom; appen gir dokumentet en oppgave.
    let empty = from_bytes(&file_with(&json!({"format": FormatVersion::CURRENT}))).unwrap();
    assert!(empty.tasks.is_empty());
}

#[test]
fn older_versions_are_refused() {
    // Før 2.0 hadde dokumentet én flate, og før 3.0 ingen oppgaver (`plane` og `space` på øverste
    // nivå). Slike filer leses ikke (docs/besvarelse.md, P2).
    for major in [0, 1, 2] {
        let old = json!({"format": {"major": major, "minor": 3}, "metadata": {"title": "Gammel"}});
        let error = from_bytes(&file_with(&old)).unwrap_err();
        assert!(matches!(error, DocError::Invalid(_)), "{error:?}");
        assert!(error.to_string().contains(&format!("{major}.3")), "{error}");
    }
    // En eldre underversjon kan bety noe annet: i 3.6 var `python` ett program, ikke et kart fra
    // bokstav, og koden ville forsvunnet ved neste lagring (E60 F7).
    let current = FormatVersion::CURRENT;
    for minor in [0, 6, 7, current.minor - 1] {
        let old = json!({"format": {"major": current.major, "minor": minor}, "tasks": [{}]});
        let error = from_bytes(&file_with(&old)).unwrap_err();
        assert!(error.to_string().contains("leses ikke lenger"), "3.{minor}: {error}");
    }
    let no_minor = json!({"format": {"major": current.major}, "tasks": [{}]});
    assert!(from_bytes(&file_with(&no_minor)).is_err(), "uten underversjon er den 0");
    let two = json!({"format": {"major": 2, "minor": 0}, "plane": {"objects": []}});
    let error = from_bytes(&file_with(&two)).unwrap_err();
    assert!(error.to_string().contains("leses ikke lenger"), "{error}");
}

#[test]
fn both_surfaces_are_written_and_read_apart() {
    let document = full_document();
    let value = serde_json::to_value(&document).unwrap();
    let task = &value["tasks"][0];
    assert_eq!(task["plane"]["objects"][0]["name"], "M");
    assert_eq!(task["space"]["objects"][0]["name"], "S");
    assert_eq!(task["space"]["casRows"][0]["input"], "x + y + z = 1");
    assert!(value.get("plane").is_none() && value.get("objects").is_none());
    let back = from_bytes(&to_bytes(&document).unwrap()).unwrap();
    assert_eq!(first(&back).space, first(&document).space);
    assert_eq!(first(&back).plane, first(&document).plane);
    assert_ne!(first(&back).plane.objects, first(&back).space.objects);
}

#[test]
fn tasks_keep_their_order_names_and_own_content() {
    let document = full_document();
    let back = from_bytes(&to_bytes(&document).unwrap()).unwrap();
    let names: Vec<_> = back.tasks.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["Oppgave 1 – æøå", "Oppgave 2"]);
    // Samme navn i to oppgaver er to objekter.
    assert_eq!(back.tasks[0].plane.objects[0].definition, "M = (1, 2)");
    assert_eq!(back.tasks[1].plane.objects[0].definition, "M = (5, 6)");
    // Valgene gjelder alle oppgavene.
    assert_eq!(back.task(1).unwrap().settings, document.settings);
    assert_eq!(back.tasks[1].settings, Settings::default());
}

#[test]
fn too_many_tasks_are_refused() {
    let many = Document { tasks: vec![Task::default(); MAX_TASKS + 1], ..Document::default() };
    assert!(matches!(to_bytes(&many), Err(DocError::TooLarge(_))));
    let value = json!({"format": FormatVersion::CURRENT, "tasks": vec![json!({}); MAX_TASKS + 1]});
    assert!(matches!(from_bytes(&file_with(&value)), Err(DocError::Json(_))));
}

/// Kodene i feilen fra å lese `task` som eneste oppgave.
fn refusal(task: Value) -> DocError {
    from_bytes(&file_with(&json!({"format": FormatVersion::CURRENT, "tasks": [task]})))
        .expect_err("avvist")
}

#[test]
fn a_header_that_is_too_long_is_refused_on_open_and_on_save() {
    let long = "x".repeat(MAX_HEADER_CHARS + 1);
    let file =
        json!({"format": FormatVersion::CURRENT, "header": {"subject": long}, "tasks": [{}]});
    let error = from_bytes(&file_with(&file)).expect_err("avvist");
    assert!(matches!(&error, DocError::TooLarge(m) if m.is("file.headerTooLong")), "{error:?}");
    let mut bad = Document { tasks: vec![Task::default()], ..Document::default() };
    bad.header.candidate = long;
    assert!(matches!(to_bytes(&bad), Err(DocError::TooLarge(m)) if m.is("file.headerTooLong")));
}

#[test]
fn answers_that_could_not_be_saved_again_are_refused_on_open() {
    // Et svar under noe annet enn en bokstav eller `""` (delen uten bokstav, D341) kunne verken
    // vises eller slettes; fila avvises med nøkkelen i meldingen i stedet for at teksten forsvinner.
    let file = json!({"format": FormatVersion::CURRENT, "tasks": [{"answers": {"": "tekst"}}]});
    assert_eq!(from_bytes(&file_with(&file)).unwrap().tasks[0].answers[""], "tekst");
    for key in ["A", "ab", "1", "æ"] {
        let error = refusal(json!({"answers": {key: "tekst"}}));
        assert!(
            matches!(&error, DocError::Invalid(m) if m.is("file.answerKeyInvalid")),
            "{key}: {error:?}"
        );
    }
    // Et svar som er for langt, kuttes ikke; fila avvises nå i stedet for ved neste lagring.
    let long = "x".repeat(MAX_ANSWER_CHARS + 1);
    let error = refusal(json!({"answers": {"a": long}}));
    assert!(matches!(&error, DocError::TooLarge(m) if m.is("file.answerTooLong")), "{error:?}");
    // Ved lagring gjelder det samme.
    let mut task = Task::default();
    task.answers.insert("ab".into(), "tekst".into());
    let bad = Document { tasks: vec![task], ..Document::default() };
    assert!(matches!(to_bytes(&bad), Err(DocError::Invalid(_))));
    // Et utsnitt er bare et valg av visning: under en ugyldig nøkkel droppes det.
    let view = json!({"xmin": -1.0, "xmax": 1.0, "ymin": -1.0, "ymax": 1.0});
    let file = json!({"format": FormatVersion::CURRENT, "tasks": [{"figures": {"": view, "b": view, "B": view, "bb": view}}]});
    let read = from_bytes(&file_with(&file)).unwrap();
    assert_eq!(read.tasks[0].figures.keys().collect::<Vec<_>>(), ["", "b"]);
}

// L5-C-5: en lagring som ble avbrutt, etterlot `.setika-<pid>-<n>.tmp` i brukerens mappe. Bare
// gamle, vanlige filer med nøyaktig det navnet fjernes; alt annet står.
#[test]
fn stale_temp_files_from_an_interrupted_save_are_removed_and_nothing_else() {
    let dir = TempDir::new();
    let long_ago = std::time::SystemTime::now() - Duration::from_secs(3 * 3600);
    let write = |name: &str, old: bool| {
        let path = dir.0.join(name);
        let file = fs::File::create(&path).unwrap();
        if old {
            file.set_modified(long_ago).unwrap();
        }
    };
    write(".setika-123-4.tmp", true);
    write(".setika-123-5.tmp", false);
    for other in [
        ".setika-notater.tmp",
        ".setika-1-2.tmp.bak",
        ".setika--.tmp",
        "setika-1-2.tmp",
        "øving.setika",
        "rapport.tmp",
    ] {
        write(other, true);
    }
    fs::create_dir(dir.0.join(".setika-9-9.tmp")).unwrap();
    remove_stale_temp_files(&dir.0);
    assert_eq!(
        dir.entries(),
        [
            ".setika--.tmp",
            ".setika-1-2.tmp.bak",
            ".setika-123-5.tmp",
            ".setika-9-9.tmp",
            ".setika-notater.tmp",
            "rapport.tmp",
            "setika-1-2.tmp",
            "øving.setika",
        ]
    );
}

#[test]
fn saving_replaces_the_file_and_leaves_no_temp_files() {
    let dir = TempDir::new();
    let path = dir.0.join("a.setika");
    save(&Document::new("første"), &path).unwrap();
    save(&full_document(), &path).unwrap();
    assert_eq!(load(&path).unwrap(), full_document());
    assert_eq!(dir.entries(), ["a.setika"]);

    // En mislykket lagring rører verken filen eller mappen.
    let mut bad = full_document();
    bad.tasks[1].views.graphics.viewport.xmin = f64::NAN;
    assert!(matches!(save(&bad, &path), Err(DocError::Invalid(_))));
    let mut bad = full_document();
    bad.tasks[0].plane.objects[0].style.thickness = f32::INFINITY;
    assert!(matches!(save(&bad, &path), Err(DocError::Invalid(_))));
    assert_eq!(load(&path).unwrap(), full_document());

    // Navnet er opptatt av en mappe, så det siste steget feiler.
    fs::create_dir(dir.0.join("mappe.setika")).unwrap();
    assert!(matches!(
        save(&Document::default(), dir.0.join("mappe.setika")),
        Err(DocError::Io { .. })
    ));
    assert_eq!(dir.entries(), ["a.setika", "mappe.setika"]);
}

#[test]
fn autosave_can_be_written_recovered_and_discarded() {
    let dir = TempDir::new();
    let app = dir.0.join("data");
    assert!(orphans(&app).is_empty());
    let own = Autosave::create(&app).unwrap();
    assert!(own.path().starts_with(&app));
    own.discard().unwrap();

    own.write(&full_document()).unwrap();
    // Mens økten lever, er kopien ikke foreldreløs; først etter at den er borte.
    assert!(orphans(&app).is_empty());
    drop(own);
    let found = orphans(&app);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].load().unwrap(), full_document());
    let name = found[0].name().to_owned();
    drop(found);

    // En ny økt overtar kopien; den gamle låsfilen er borte.
    let next = Autosave::create(&app).unwrap();
    orphans(&app).pop().unwrap().adopt(&next).unwrap();
    assert!(orphans(&app).is_empty());
    assert!(!app.join(&name).exists());
    assert!(next.path().exists());
    next.discard().unwrap();
    drop(next);
    assert_eq!(fs::read_dir(&app).unwrap().count(), 0, "ingen filer etter en avsluttet økt");

    // Skadet kopi: gir en feil ved lesing og kan slippes.
    let broken = Autosave::create(&app).unwrap();
    fs::write(broken.path(), "søppel").unwrap();
    drop(broken);
    let found = orphans(&app);
    assert!(found[0].load().is_err());
}

#[test]
fn files_with_foreign_names_are_never_touched_by_recovery() {
    let dir = TempDir::new();
    let app = dir.0.join("data");
    fs::create_dir_all(&app).unwrap();
    // Et vanlig dokument og en låsfil som ikke har det genererte navnet.
    save(&full_document(), app.join("autosave-eksamen.setika")).unwrap();
    fs::write(app.join("autosave-eksamen.lock"), "ikke vår").unwrap();
    // Riktig navn, men mapper er ikke vanlige filer.
    fs::create_dir(app.join("autosave-000001781000000-1-1.setika")).unwrap();
    fs::create_dir(app.join("autosave-000001781000000-1-2.lock")).unwrap();
    let list = || {
        let mut names: Vec<_> = fs::read_dir(&app)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    };
    let before = list();
    assert!(orphans(&app).is_empty());
    assert_eq!(list(), before);
    assert_eq!(load(app.join("autosave-eksamen.setika")).unwrap(), full_document());
    assert_eq!(fs::read(app.join("autosave-eksamen.lock")).unwrap(), "ikke vår".as_bytes());
}

#[test]
fn a_fresh_lock_file_is_left_alone_until_it_is_old() {
    let dir = TempDir::new();
    let app = dir.0.join("data");
    fs::create_dir_all(&app).unwrap();
    // En økt som har laget låsfilen, men ikke tatt låsen eller skrevet kopien ennå.
    let lock = app.join("autosave-000001781000000-1-1.lock");
    fs::write(&lock, "").unwrap();
    assert!(orphans(&app).is_empty());
    assert!(lock.exists(), "en ung låsfil uten kopi slettes ikke av andre");

    // Er den gammel, er økten borte, og den ryddes.
    let file = fs::OpenOptions::new().write(true).open(&lock).unwrap();
    file.set_modified(std::time::SystemTime::now() - Duration::from_secs(3600)).unwrap();
    drop(file);
    assert!(orphans(&app).is_empty());
    assert!(!lock.exists());
}

#[test]
fn a_live_session_is_never_offered_even_while_another_starts() {
    let dir = TempDir::new();
    let app = dir.0.join("data");
    let a = Autosave::create(&app).unwrap();
    // A er nettopp startet og har ikke skrevet kopien; B leter og rører ikke A sin låsfil.
    assert!(orphans(&app).is_empty());
    let b = Autosave::create(&app).unwrap();
    assert_ne!(a.path(), b.path());
    a.write(&full_document()).unwrap();
    assert!(orphans(&app).is_empty());
    assert!(a.path().exists());
}

#[test]
fn recent_files_are_limited_ordered_and_persisted() {
    let dir = TempDir::new();
    let app = dir.0.join("data");
    assert!(RecentFiles::load(&app).files().is_empty());

    let mut recent = RecentFiles::default();
    for i in 0..15 {
        recent.add(format!("/tmp/{i}.setika"));
    }
    recent.add("/tmp/10.setika");
    assert_eq!(recent.files().len(), MAX_RECENT_FILES);
    assert_eq!(recent.files()[0], PathBuf::from("/tmp/10.setika"));
    assert_eq!(recent.files()[1], PathBuf::from("/tmp/14.setika"));
    assert_eq!(recent.files().iter().filter(|p| p.ends_with("10.setika")).count(), 1);

    recent.save(&app).unwrap();
    assert_eq!(RecentFiles::load(&app), recent);

    recent.remove(&PathBuf::from("/tmp/10.setika"));
    assert_eq!(recent.files().len(), MAX_RECENT_FILES - 1);

    fs::write(app.join("recent.json"), "{ødelagt").unwrap();
    assert!(RecentFiles::load(&app).files().is_empty());
}

#[test]
fn markdown_export_escapes_table_syntax() {
    let rows = [
        CasRow {
            input: "abs(x) | 2*x_1\ny".into(),
            mode: CasMode::Exact,
            output: None,
            graphics: None,
            interpretation: None,
            flipped: false,
            long_exact: false,
            kept_from: None,
            included: None,
            hidden_by_engine: false,
            sliders: Vec::new(),
            hidden_companions: Vec::new(),
            resting: Vec::new(),
            unknown: UnknownFields::new(),
        },
        full_task().plane.cas_rows.remove(0),
    ];
    assert_eq!(
        export_cas_rows_markdown(&rows, &[], &[], &[], &[], Language::Nb),
        "| # | Inndata | Modus | Resultat |\n|---|---|---|---|\n\
         | 1 | abs(x) \\| 2\\*x\\_1<br>y | Eksakt |  |\n\
         | 2 | solve(x^2 = 2) | Numerisk | x = 1.41 |\n"
    );
}

#[test]
fn markdown_export_shows_a_subtask_marker_as_a_heading() {
    let row = |input: &str| CasRow { input: input.into(), ..full_task().plane.cas_rows.remove(0) };
    let rows = [row("1+1"), row("b)"), row("2+2")];
    let subtasks = [None, Some("b".to_owned()), None];
    let out = export_cas_rows_markdown(&rows, &[], &[], &[], &subtasks, Language::Nb);
    let head = "| # | Inndata | Modus | Resultat |\n|---|---|---|---|\n";
    // Merket teller i nummereringen (som `$n`), men står som overskrift, ikke som en rad uten svar.
    assert_eq!(
        out,
        format!(
            "{head}| 1 | 1+1 | Numerisk | x = 1.41 |\n\n### b)\n\n{head}| 3 | 2+2 | Numerisk | x = 1.41 |\n"
        )
    );
    assert!(!out.contains("| 2 |"), "{out}");
    // Et merke øverst gir ingen tom tabell foran overskriften.
    let out = export_cas_rows_markdown(&rows[1..], &[], &[], &[], &subtasks[1..], Language::Nb);
    assert!(out.starts_with("### b)\n\n| #"), "{out}");
}

#[test]
fn csv_export_quotes_fields() {
    let objects = [ObjectRecord {
        name: "A".into(),
        kind: "point".into(),
        definition: "A = (1, 2)".into(),
        caption: Some("kalt \"A\"\nher".into()),
        ..ObjectRecord::default()
    }];
    assert_eq!(
        export_objects_csv(&objects),
        "name,kind,definition,caption,color,hidden\r\n\
         A,point,\"A = (1, 2)\",\"kalt \"\"A\"\"\nher\",#1565c0,false\r\n"
    );
}

/// Hodet av en PNG (signatur og IHDR); `from_png` leser bare størrelsen derfra.
fn png(width: u32, height: u32) -> Vec<u8> {
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13];
    png.extend(b"IHDR");
    png.extend(width.to_be_bytes());
    png.extend(height.to_be_bytes());
    png.extend([8, 6, 0, 0, 0]);
    png
}

/// Et dokument med ett program som har kjørt og laget `images` bilder.
fn with_images(count: usize) -> Document {
    let images = (0..count)
        .map(|n| PythonImage::from_png(png(10 + n as u32, 7), format!("Figur {}", n + 1)).unwrap())
        .collect();
    let mut task = program("plt.show()");
    task.python.get_mut("").unwrap().run = Some(PythonRun {
        output: "x\n".into(),
        code: python_fingerprint("plt.show()"),
        images,
        ..PythonRun::default()
    });
    single(task)
}

fn program(text: &str) -> Task {
    Task {
        python: BTreeMap::from([(
            String::new(),
            PythonProgram { text: text.into(), ..PythonProgram::default() },
        )]),
        ..Task::default()
    }
}

#[test]
fn each_task_has_its_own_python_entry_and_no_text_in_json() {
    let document = Document {
        tasks: vec![program("print(1)"), Task::default(), program("print(3)")],
        ..Document::default()
    };
    let bytes = to_bytes(&document).unwrap();
    let mut zip = ZipArchive::new(Cursor::new(&bytes)).unwrap();
    for (entry, expected) in [("python/1/main.py", "print(1)"), ("python/3/main.py", "print(3)")] {
        let mut text = String::new();
        zip.by_name(entry).unwrap().read_to_string(&mut text).unwrap();
        assert_eq!(text, expected);
    }
    assert!(zip.by_name("python/2/main.py").is_err());
    let mut json = String::new();
    zip.by_name("document.json").unwrap().read_to_string(&mut json).unwrap();
    let value: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["tasks"][0]["python"], json!({"": {}}));
    assert!(value["tasks"][1].get("python").is_none());
    assert_eq!(from_bytes(&bytes).unwrap(), document);
}

#[test]
fn documents_without_python_have_no_python_field_or_entries() {
    let bytes = to_bytes(&single(Task::default())).unwrap();
    let zip = ZipArchive::new(Cursor::new(&bytes)).unwrap();
    assert!(zip.file_names().all(|n| !n.is_ok_and(|n| n.starts_with("python"))));
    let plain = one_task(json!({}));
    assert!(first(&from_bytes(&file_with(&plain)).unwrap()).python.is_empty());
}

#[test]
fn a_python_program_missing_from_the_archive_is_empty_and_marked_missing() {
    let value = one_task(json!({"python": {"": {}}}));
    let bytes = zip_with(&[("document.json", value.to_string().as_bytes())]);
    let program = first(&from_bytes(&bytes).unwrap()).python[""].clone();
    assert_eq!(program.text, "");
    assert!(program.missing, "en manglende oppføring skal kunne meldes (L5-G-3)");
    // En oppføring på null byte er et tomt program, ikke en manglende.
    let bytes =
        zip_with(&[("document.json", value.to_string().as_bytes()), ("python/1/main.py", b"")]);
    let program = first(&from_bytes(&bytes).unwrap()).python[""].clone();
    assert!(!program.missing);
    // Merket lagres ikke: skrives dokumentet på nytt, er det en oppføring og ikke noe å melde.
    let again = from_bytes(&to_bytes(&from_bytes(&bytes).unwrap()).unwrap()).unwrap();
    assert!(!first(&again).python[""].missing);
}

#[test]
fn export_names_are_checked() {
    assert!(valid_python_file_name("figur 1.csv"));
    for name in ["../x.py", "a/b.py", "a\\b.py", "x.exe", ".py", "x", "x..py"] {
        assert!(!valid_python_file_name(name), "{name}");
    }
}

#[test]
fn too_large_or_unreadable_python_is_refused() {
    let big = "x".repeat(MAX_PYTHON_FILE_BYTES as usize + 1);
    let error = to_bytes(&single(program(&big))).unwrap_err();
    assert!(matches!(error, DocError::TooLarge(_)), "{error:?}");
    // En oppføring som er større enn den skal, stoppes ved lesing også når arkivet lyver.
    let value = one_task(json!({"python": {"": {}}}));
    let bytes = zip_with(&[
        ("document.json", value.to_string().as_bytes()),
        ("python/1/main.py", big.as_bytes()),
    ]);
    assert!(matches!(from_bytes(&bytes), Err(DocError::TooLarge(_))));
    let bytes = zip_with(&[
        ("document.json", value.to_string().as_bytes()),
        ("python/1/main.py", &[0xff, 0xfe]),
    ]);
    assert!(matches!(from_bytes(&bytes), Err(DocError::Invalid(_))));
}

#[test]
fn unknown_fields_in_a_saved_python_run_survive_save() {
    let value = one_task(json!({"python": {"a": {
        "run": {"output": "2\n", "code": "abc", "senere": {"x": 1}},
        "senereFelt": true,
    }}}));
    let bytes = zip_with(&[
        ("document.json", value.to_string().as_bytes()),
        ("python/1/a/main.py", b"print(2)"),
    ]);
    let document = from_bytes(&bytes).unwrap();
    let saved = to_bytes(&document).unwrap();
    let mut zip = ZipArchive::new(Cursor::new(&saved)).unwrap();
    let mut json = String::new();
    zip.by_name("document.json").unwrap().read_to_string(&mut json).unwrap();
    let value: Value = serde_json::from_str(&json).unwrap();
    let program = &value["tasks"][0]["python"]["a"];
    assert_eq!(program["run"]["senere"], json!({"x": 1}));
    assert_eq!(program["senereFelt"], json!(true));
    assert_eq!(first(&from_bytes(&saved).unwrap()).python, first(&document).python);
}

#[test]
fn python_images_live_in_the_archive_in_the_order_they_were_made() {
    let document = with_images(3);
    let bytes = to_bytes(&document).unwrap();
    let mut zip = ZipArchive::new(Cursor::new(&bytes)).unwrap();
    for (n, entry) in ["figur-1", "figur-2", "figur-3"].iter().enumerate() {
        let mut data = Vec::new();
        zip.by_name(&format!("python/1/{entry}.png")).unwrap().read_to_end(&mut data).unwrap();
        assert_eq!(data, png(10 + n as u32, 7));
    }
    let mut json = String::new();
    zip.by_name("document.json").unwrap().read_to_string(&mut json).unwrap();
    assert!(!json.contains("iVBOR"), "bytene skal ikke ligge i document.json");
    let value: Value = serde_json::from_str(&json).unwrap();
    let images = &value["tasks"][0]["python"][""]["run"]["images"];
    assert_eq!(images[1], json!({"width": 11, "height": 7, "alt": "Figur 2"}));
    // Åpnet igjen: samme bilder, i samme rekkefølge, med størrelse lest ut av PNG-en.
    let opened = from_bytes(&bytes).unwrap();
    assert_eq!(opened, document);
    let run = opened.tasks[0].python[""].run.as_ref().unwrap();
    assert_eq!(run.images.iter().map(|i| i.width).collect::<Vec<_>>(), [10, 11, 12]);
}

#[test]
fn d341_images_in_the_answer_live_in_the_archive_per_subtask() {
    let image = |w: u32| PythonImage::from_png(png(w, 7), format!("Bilde {w}")).unwrap();
    let task = Task {
        images: BTreeMap::from([
            (String::new(), vec![image(5)]),
            ("c".into(), vec![image(10), image(11)]),
        ]),
        ..Task::default()
    };
    let document = single(task);
    let bytes = to_bytes(&document).unwrap();
    let mut zip = ZipArchive::new(Cursor::new(&bytes)).unwrap();
    for (name, w) in [("besvarelse/1/bilde-1.png", 5), ("besvarelse/1/c/bilde-2.png", 11)] {
        let mut data = Vec::new();
        zip.by_name(name).unwrap().read_to_end(&mut data).unwrap();
        assert_eq!(data, png(w, 7));
    }
    let mut json = String::new();
    zip.by_name("document.json").unwrap().read_to_string(&mut json).unwrap();
    let value: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(
        value["tasks"][0]["images"]["c"][0],
        json!({"width": 10, "height": 7, "alt": "Bilde 10"})
    );
    assert_eq!(from_bytes(&bytes).unwrap(), document);
    // En oppføring som mangler, avviser fila: bildet skal ikke forsvinne stille.
    let missing =
        zip_with(&[("document.json", json.as_bytes()), ("besvarelse/1/bilde-1.png", &png(5, 7))]);
    let error = format!("{:?}", from_bytes(&missing).unwrap_err());
    assert!(error.contains("besvarelse/1/c/bilde-1.png"), "{error}");
}

#[test]
fn a_python_image_without_an_entry_or_without_png_bytes_refuses_the_file() {
    let bytes = to_bytes(&with_images(2)).unwrap();
    let json = {
        let mut zip = ZipArchive::new(Cursor::new(&bytes)).unwrap();
        let mut json = Vec::new();
        zip.by_name("document.json").unwrap().read_to_end(&mut json).unwrap();
        json
    };
    let main = b"plt.show()".as_slice();
    let missing = zip_with(&[
        ("document.json", &json),
        ("python/1/main.py", main),
        ("python/1/figur-1.png", &png(10, 7)),
    ]);
    let error = format!("{:?}", from_bytes(&missing).unwrap_err());
    assert!(error.contains("figur-2.png"), "{error}");
    let not_png = zip_with(&[
        ("document.json", &json),
        ("python/1/main.py", main),
        ("python/1/figur-1.png", b"GIF89a, ikke en PNG, men lang nok til hodet"),
        ("python/1/figur-2.png", &png(11, 7)),
    ]);
    let error = format!("{:?}", from_bytes(&not_png).unwrap_err());
    assert!(error.contains("figur-1.png"), "{error}");
}

#[test]
fn too_many_or_too_large_python_images_are_refused_when_saving_and_opening() {
    let too_many = with_images(MAX_PYTHON_IMAGES + 1);
    assert!(to_bytes(&too_many).is_err());
    let mut big = with_images(1);
    let run = big.tasks[0].python.get_mut("").unwrap().run.as_mut().unwrap();
    let mut png = png(4, 4);
    png.resize(MAX_PYTHON_IMAGE_BYTES + 1, 0);
    run.images = vec![PythonImage::from_png(png, String::new()).unwrap()];
    assert!(to_bytes(&big).is_err());
    // En fil med flere bilder enn grensen i `document.json` avvises før noe pakkes ut.
    let many: Vec<Value> =
        (0..=MAX_PYTHON_IMAGES).map(|_| json!({"width": 1, "height": 1})).collect();
    let value =
        one_task(json!({"python": {"": {"run": {"output": "", "code": "", "images": many}}}}));
    assert!(from_bytes(&file_with(&value)).is_err());
}

/// #206: ≈ foran første linje når den er avrundet, og bare der.
#[test]
fn markdown_export_marks_the_rounded_first_line() {
    let row = |input: &str| CasRow { input: input.into(), ..full_task().plane.cas_rows.remove(0) };
    let rows = [row("1+1"), row("2+2")];
    let out = export_cas_rows_markdown(&rows, &[true, false], &[], &[], &[], Language::Nb);
    assert!(out.contains("| 1 | 1+1 | Numerisk | ≈ x = 1.41 |"), "{out}");
    assert!(out.contains("| 2 | 2+2 | Numerisk | x = 1.41 |"), "{out}");
}
