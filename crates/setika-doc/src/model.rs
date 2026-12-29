//! Typene i `document.json`.
//!
//! Ukjente felt tas vare på ([`UnknownFields`]), manglende felt får standardverdien, og ukjente
//! valg i en opplisting blir til standardvalget. Slik kan filer fra nyere underversjoner åpnes.
//!
//! [`ViewportBounds`], [`Camera`], [`Rounding`] og [`FormatVersion`] er lukkede verdier: ukjente
//! felt i dem ignoreres. Et nytt felt der hører derfor hjemme i objektet utenfor.

use std::collections::BTreeMap;
use std::fmt;
use web_time::{SystemTime, UNIX_EPOCH};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::limits;
use crate::python::{PythonImage, PythonProgram};

/// Felt fra nyere underversjoner. De skrives tilbake, så en lagring her ikke fjerner dem.
pub type UnknownFields = BTreeMap<String, Value>;

/// Godta ukjente verdier ved å falle tilbake til standardverdien.
fn lenient<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + Default,
{
    let value = Value::deserialize(deserializer)?;
    Ok(T::deserialize(value).unwrap_or_default())
}

/// Millisekunder siden 1. januar 1970 (UTC).
fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// Versjon av filformatet. Ny `major` betyr at eldre apper ikke kan lese filen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatVersion {
    pub major: u32,
    #[serde(default)]
    pub minor: u32,
}

impl FormatVersion {
    /// 3.16: objektene en CAS-rad venter med til den er rettet (`CasRow::resting`, D366).
    /// 3.15: motoren skjulte objektet til en CAS-rad som ble skrevet om til en feil
    /// (`CasRow::hidden_by_engine`, E131).
    /// 3.13: punkt på en implisitt kurve (`PointOnImplicit` med ankeret, E21 (2)).
    /// 3.14: bilder satt inn i besvarelsen per deloppgave (`Task::images`, PNG i arkivet, D341).
    /// 3.12: objektet som satte aksenavn og målestokk ved sending til grafikken
    /// (`GraphicsView::axes_from`, E80).
    /// 3.11: visningsvalgene (`Task::views`: aksenavn, målestokk, rutenett, akser, bakgrunn og
    /// navnene på 3D-aksene) hører til oppgaven og kan være ulike i oppgavene (E80).
    /// 3.10: enhetene og «Vis verdier» i diagrammene (B30).
    /// 3.9: valget om «(ikke besvart)» skal stå i levering (`Document::unanswered_hidden`, E38 (10)).
    /// 3.8: figurene og turtle-tegningen fra siste kjøring (`PythonRun::images`, PNG i arkivet).
    /// 3.7: Python-program per deloppgave med utskriften fra siste kjøring (`Task::python` er et
    /// kart fra bokstav, `PythonProgram::run`).
    /// 3.6: glidere en CAS-rad eier (`CasRow::sliders`, G1).
    /// 3.5: poster fra sannsynlighetspanelet som CAS-rader (`CasRow::probability`, B20).
    /// 3.4: e-notasjon (`2e-3`) i uttrykk er en tierpotens (B18).
    /// 3.3: valgfrie regneark- og Python-vedlegg per oppgave.
    /// 3.2: valget om CAS-loggen legges ved PDF-en (`Document::cas_log_attached`), Q8. 3.1: svarene
    /// og figurutsnittene per deloppgave (`Task::answers`, `Task::figures`) og
    /// ●/○ på CAS-radene (`CasRow::included`), docs/besvarelse.md P4 og P5. 3.0: dokumentet har
    /// en liste med oppgaver, og hver har det et 2.0-dokument hadde (P2). 2.0: to flater, `plane`
    /// og `space` (docs/to-flater.md).
    pub const CURRENT: FormatVersion = FormatVersion { major: 3, minor: 16 };

    /// Er dette en nyere underversjon av gjeldende format? Den kan ha innhold appen ikke kjenner.
    pub fn minor_is_newer(self) -> bool {
        self.major == Self::CURRENT.major && self.minor > Self::CURRENT.minor
    }
}

impl Default for FormatVersion {
    fn default() -> Self {
        Self::CURRENT
    }
}

impl fmt::Display for FormatVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

/// Et helt Setika-dokument: oppgavene og det som er felles for dem.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Document {
    pub format: FormatVersion,
    pub metadata: Metadata,
    /// Toppteksten i besvarelsen.
    pub header: Header,
    /// CAS-loggen legges ved PDF-en, etter oppgavene (Q8).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cas_log_attached: bool,
    /// «(ikke besvart)» står ikke under deloppgaver uten svar i levering. Av som standard, så
    /// elevens besvarelse er uendret; læreren slår den på i løsningsforslaget (E38 (10)).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unanswered_hidden: bool,
    /// Valgene, felles for alle oppgavene (avrunding, vinkelenhet, språket filen ble lagret med).
    /// Visningsvalgene står i hver oppgave ([`Task::views`]).
    pub settings: Settings,
    /// Oppgavene, i den rekkefølgen fanene står.
    #[serde(deserialize_with = "limits::tasks")]
    pub tasks: Vec<Task>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

/// Toppteksten på hver side i besvarelsen (K11). Tom til eleven fyller den inn. Hvert felt har
/// høyst [`crate::MAX_HEADER_CHARS`] tegn.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Header {
    pub candidate: String,
    pub subject: String,
    pub date: String,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

/// Én oppgave: det et dokument var før oppgavene kom (format 2.0), med et navn.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Task {
    /// Navnet på fanen.
    pub name: String,
    /// 2D-flaten. Regneark, Python, statistikk og sannsynlighet hører til den.
    pub plane: SurfaceContent,
    /// 3D-flaten.
    pub space: SurfaceContent,
    /// Rå inntasting per celle, med A1-adresser som nøkler.
    #[serde(deserialize_with = "limits::cells")]
    pub spreadsheet: BTreeMap<String, String>,
    /// Formatering og kolonnebredder i regnearket, på regnearkets eget format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spreadsheet_layout: Option<Value>,
    pub views: Views,
    pub layout: Layout,
    /// Dokumentets valg ([`Document::settings`]). De står her så oppgaven kan regnes ut alene,
    /// men skrives bare én gang i filen, i dokumentet.
    #[serde(skip)]
    pub settings: Settings,
    /// Sannsynlighetspanelets tilstand, med én fane per deloppgave (D346). Tolkes ikke her.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub probability: Option<Value>,
    /// Spor brukeren vil beholde. Tolkes ikke her.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamics: Option<Value>,
    /// Egendefinerte verktøy som hører til oppgaven. Tolkes ikke her.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_tools: Option<Value>,
    /// Python-programmene: nøkkelen `""` er programmet uten deloppgave, ellers bokstaven til
    /// deloppgaven programmet hører til. Hvert program har sin kode (i arkivet, `python/<nr>/…`)
    /// og utskriften fra siste kjøring (i JSON-en).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub python: BTreeMap<String, PythonProgram>,
    /// Elevens tekstsvar per deloppgave: bokstaven (`"b"`) til teksten. Et svar slettes aldri av
    /// seg selv; finnes ikke merket lenger, vises det som «Svar uten deloppgave» (P4).
    #[serde(skip_serializing_if = "BTreeMap::is_empty", deserialize_with = "limits::answers")]
    pub answers: BTreeMap<String, String>,
    /// Utsnittet eleven har valgt for figuren per deloppgave (bokstaven, `""` for radene før
    /// første merke). Mangler bokstaven, er utsnittet tilpasset objektene (P5). Et utsnitt som
    /// ikke kan leses, droppes.
    #[serde(skip_serializing_if = "BTreeMap::is_empty", deserialize_with = "limits::figures")]
    pub figures: BTreeMap<String, ViewportBounds>,
    /// Bilder satt inn i besvarelsen per deloppgave (bokstaven, `""` uten deloppgave), i den
    /// rekkefølgen de kom, f.eks. grafikkfeltet fra sannsynlighetskalkulatoren (D341). PNG-ene ligger
    /// i arkivet ([`Task::image_entry_name`]), beskrivelsen og størrelsen her.
    #[serde(
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "limits::answer_images"
    )]
    pub images: BTreeMap<String, Vec<PythonImage>>,
    /// Vedlegg viser alltid oppgavens egne data, uten en lagret kopi.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub attach_sheet: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub attach_python: bool,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

impl Task {
    /// Id-en et bilde med avtrykket `fingerprint` får i besvarelsen der `images` står fra før:
    /// avtrykket, eller `avtrykk-2`, `avtrykk-3` … når et likt bilde alt har det. Hver bildepost får
    /// en egen id, så sletting treffer riktig post. Lesing av fila gir postene id i samme rekkefølge,
    /// så de er ulike også etter åpning (D341).
    pub fn answer_image_id(images: &[PythonImage], fingerprint: &str) -> String {
        let taken = |id: &str| images.iter().any(|i| i.id == id);
        if !taken(fingerprint) {
            return fingerprint.to_owned();
        }
        let mut n = 2;
        loop {
            let id = format!("{fingerprint}-{n}");
            if !taken(&id) {
                return id;
            }
            n += 1;
        }
    }

    /// Navnet arkivoppføringen til bilde nummer `image` (fra 0) i besvarelsen til deloppgaven `key`
    /// i oppgave nummer `index` (fra 0) har: `besvarelse/1/a/bilde-1.png`, og
    /// `besvarelse/1/bilde-1.png` uten deloppgave.
    pub(crate) fn image_entry_name(index: usize, key: &str, image: usize) -> String {
        let nr = index + 1;
        let folder = if key.is_empty() { format!("{nr}") } else { format!("{nr}/{key}") };
        format!("besvarelse/{folder}/bilde-{}.png", image + 1)
    }
}

/// Innholdet på én flate: objektene og CAS-loggen.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SurfaceContent {
    /// I konstruksjonsrekkefølge: et objekt kommer etter dem det bygger på.
    #[serde(deserialize_with = "limits::objects")]
    pub objects: Vec<ObjectRecord>,
    #[serde(deserialize_with = "limits::cas_rows")]
    pub cas_rows: Vec<CasRow>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

impl Document {
    /// Et tomt dokument uten oppgaver, med tidsstemplene satt til nå.
    pub fn new(title: impl Into<String>) -> Self {
        let now = now_ms();
        Document {
            metadata: Metadata {
                title: title.into(),
                created: now,
                modified: now,
                ..Metadata::default()
            },
            ..Document::default()
        }
    }

    /// Merk dokumentet som endret nå, av denne appversjonen.
    pub fn touch(&mut self) {
        self.metadata.modified = now_ms();
        self.metadata.app_version = Metadata::default().app_version;
    }

    /// Et dokument med én oppgave, med oppgavens valg som dokumentets.
    pub fn of_task(task: Task) -> Self {
        Document { settings: task.settings.clone(), tasks: vec![task], ..Document::new("") }
    }

    /// Oppgave nummer `index` med dokumentets valg, slik den regnes ut.
    pub fn task(&self, index: usize) -> Option<Task> {
        let task = self.tasks.get(index)?;
        Some(Task { settings: self.settings.clone(), ..task.clone() })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Metadata {
    pub title: String,
    /// Millisekunder siden 1. januar 1970 (UTC).
    pub created: u64,
    /// Millisekunder siden 1. januar 1970 (UTC).
    pub modified: u64,
    pub app_version: String,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

impl Default for Metadata {
    fn default() -> Self {
        Metadata {
            title: String::new(),
            created: 0,
            modified: 0,
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            unknown: UnknownFields::new(),
        }
    }
}

/// Ett objekt i konstruksjonen.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ObjectRecord {
    pub name: String,
    /// Typemerke, f.eks. `point` eller `function`. Tolkes ikke her.
    pub kind: String,
    /// Kanonisk tekst, som tolkes på nytt ved lasting.
    pub definition: String,
    /// Verktøydefinisjon på geometrikjernens eget format,
    /// f.eks. `{"tool":"Midpoint","args":["A","B"]}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_definition: Option<Value>,
    pub style: Style,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Style {
    /// CSS-farge.
    pub color: String,
    pub thickness: f32,
    pub point_size: f32,
    #[serde(deserialize_with = "lenient")]
    pub line_dash: LineDash,
    pub fill_opacity: f32,
    pub label_visible: bool,
    #[serde(deserialize_with = "lenient")]
    pub label_mode: LabelMode,
    pub layer: u8,
    pub hidden: bool,
    pub auxiliary: bool,
    pub fixed: bool,
    /// Strekmønsteret følger objektet; [`Style::line_dash`] brukes bare når dette er `false`.
    pub dash_auto: bool,
    #[serde(deserialize_with = "lenient")]
    pub point_style: PointStyle,
    /// Synlighetsvilkåret som tekst.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>,
    pub unselectable: bool,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

impl Default for Style {
    fn default() -> Self {
        Style {
            color: "#1565c0".to_owned(),
            thickness: 2.0,
            point_size: 8.0,
            line_dash: LineDash::default(),
            fill_opacity: 0.1,
            label_visible: true,
            label_mode: LabelMode::default(),
            layer: 0,
            hidden: false,
            auxiliary: false,
            fixed: false,
            dash_auto: true,
            point_style: PointStyle::default(),
            condition: None,
            unselectable: false,
            unknown: UnknownFields::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LineDash {
    #[default]
    Solid,
    Dashed,
    Dotted,
    DashDot,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PointStyle {
    #[default]
    Dot,
    Ring,
    Cross,
    Square,
    Diamond,
}

/// Hvilke nye objekter som får etikett.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Labeling {
    #[default]
    Automatic,
    PointsOnly,
    Off,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LabelMode {
    #[default]
    Name,
    NameAndValue,
    Value,
    Caption,
}

/// En rad i CAS-visningen.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CasRow {
    pub input: String,
    #[serde(deserialize_with = "lenient")]
    pub mode: CasMode,
    /// Mellomlagret svar, så dokumentet kan vises før raden regnes ut på nytt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<CasOutput>,
    /// Navnet på objektet raden vises som i grafikken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graphics: Option<String>,
    /// Hvordan eleven (eller appen) har valgt å lese `a = 3`: som definisjon eller likning. Mangler
    /// feltet, leser motoren raden etter reglene; inntastingen skrives aldri om.
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "lenient")]
    pub interpretation: Option<Interpretation>,
    /// Svaret står i den andre formen enn dokumentets svarform (`Settings::answer_form`).
    #[serde(skip_serializing_if = "std::ops::Not::not", deserialize_with = "lenient")]
    pub flipped: bool,
    /// Eleven har bedt om å se et langt svar eksakt (D81). Uten det står det som desimaltall.
    #[serde(skip_serializing_if = "std::ops::Not::not", deserialize_with = "lenient")]
    pub long_exact: bool,
    /// Kommandoen raden hadde før den ble beholdt med svarformknappen (✓, D337); neste klikk
    /// regner den ut igjen. Bare satt når `mode` er `keep`.
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "lenient")]
    pub kept_from: Option<CasMode>,
    /// Elevens valg om raden er med i besvarelsen (●/○, K8). Mangler feltet, gjelder regelen:
    /// rader med feil er ute, resten inne (P5).
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "lenient")]
    pub included: Option<bool>,
    /// Gliderne raden eier («Lag glidere», G1): bare raden og grafen den viser følger dem, og de
    /// går med raden. Hver glider er et vanlig tall-objekt i `objects` med et navn eleven ikke
    /// skriver.
    #[serde(skip_serializing_if = "Vec::is_empty", deserialize_with = "lenient")]
    pub sliders: Vec<CasSlider>,
    /// Motoren skjulte objektet raden viser, fordi raden ble skrevet om til noe som ikke gir det
    /// (E131): det vises igjen når raden rettes. Et objekt eleven har skjult, står skjult.
    #[serde(skip_serializing_if = "std::ops::Not::not", deserialize_with = "lenient")]
    pub hidden_by_engine: bool,
    /// Raden er skjult med øyet, og eleven hadde da alt skjult disse av objektene raden laget i
    /// tillegg til `graphics`: de står skjult når raden vises igjen. Tallet er siden i mangekanten,
    /// løsningen eller hjørnet, fra 1.
    #[serde(skip_serializing_if = "Vec::is_empty", deserialize_with = "lenient")]
    pub hidden_companions: Vec<usize>,
    /// Objektene raden venter med: den er skrevet om til noe som ikke gir dem (et navn mangler), så
    /// de er tatt ut av figuren og kommer tilbake med stilen når raden er rettet (D366).
    /// Hovedobjektet først, så de andre løsningene; `definition` er tom.
    #[serde(skip_serializing_if = "Vec::is_empty", deserialize_with = "lenient")]
    pub resting: Vec<ObjectRecord>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

/// En glider en CAS-rad eier.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CasSlider {
    /// Navnet eleven ser og skriver i raden (`a`).
    pub name: String,
    /// Navnet på tall-objektet som holder verdien.
    pub object: String,
}

/// Valget som er lagret for en CAS-rad som både kan være en definisjon og en likning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Interpretation {
    Definition,
    Equation,
}

/// Knappen som ble brukt på en CAS-rad.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CasMode {
    #[default]
    Exact,
    Numeric,
    Solve,
    Simplify,
    Factor,
    Expand,
    Derivative,
    Integral,
    /// Behold inntastingen uregnet.
    Keep,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CasOutput {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latex: Option<String>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Views {
    pub graphics: GraphicsView,
    pub view3d: View3d,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GraphicsView {
    pub viewport: ViewportBounds,
    pub axes_visible: bool,
    pub grid_visible: bool,
    #[serde(deserialize_with = "lenient")]
    pub grid_type: GridType,
    /// Tallmerker på aksene.
    pub numbers_visible: bool,
    /// Navn på aksene; tomt betyr ingen.
    pub x_label: String,
    pub y_label: String,
    /// Aksene har samme målestokk.
    pub lock_ratio: bool,
    /// Piksler per enhet loddrett delt på vannrett, når målestokken ikke er låst.
    pub ratio: f64,
    /// CSS-farge; tomt følger fargetemaet.
    pub background: String,
    /// Utsnittet er tatt vare på og skal gjenopprettes.
    pub viewport_saved: bool,
    /// Navnene på objektene som satte aksenavnene og målestokken da de ble sendt til grafikken
    /// (diagram med alle seriene, datasett). Er ingen av dem synlige lenger, går aksene tilbake til
    /// x/y og 1:1 (E80). Tomt når eleven har valgt dem selv.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub axes_from: Vec<String>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

impl Default for GraphicsView {
    fn default() -> Self {
        GraphicsView {
            viewport: ViewportBounds::default(),
            axes_visible: true,
            grid_visible: true,
            grid_type: GridType::default(),
            numbers_visible: true,
            x_label: String::new(),
            y_label: String::new(),
            lock_ratio: true,
            ratio: 1.0,
            background: String::new(),
            viewport_saved: false,
            axes_from: Vec::new(),
            unknown: UnknownFields::new(),
        }
    }
}

/// Utsnittet av verdensplanet.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ViewportBounds {
    pub xmin: f64,
    pub xmax: f64,
    pub ymin: f64,
    pub ymax: f64,
}

impl ViewportBounds {
    /// Er utsnittet et ekte område: endelige grenser, og høyre over venstre og topp over bunn?
    pub fn is_area(&self) -> bool {
        [self.xmin, self.xmax, self.ymin, self.ymax].iter().all(|v| v.is_finite())
            && self.xmax > self.xmin
            && self.ymax > self.ymin
    }
}

impl Default for ViewportBounds {
    fn default() -> Self {
        ViewportBounds { xmin: -10.0, xmax: 10.0, ymin: -7.0, ymax: 7.0 }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GridType {
    #[default]
    Major,
    MajorAndMinor,
    Isometric,
    Polar,
}

/// 3D-visningen.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct View3d {
    pub axis_names: [String; 3],
    pub camera: Camera,
    /// Kameraet er lagret av en visning. Uten dette har filen bare standardverdiene.
    pub camera_saved: bool,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

/// Kamera som går i bane rundt et målpunkt. Vinkler i radianer.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Camera {
    pub azimuth: f64,
    pub elevation: f64,
    pub distance: f64,
    pub target: [f64; 3],
}

impl Default for Camera {
    fn default() -> Self {
        Camera { azimuth: 0.8, elevation: 0.5, distance: 20.0, target: [0.0; 3] }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Layout {
    #[serde(deserialize_with = "lenient")]
    pub sub_app: SubApp,
    /// Panelene i rekkefølge. En tom liste betyr delappens standardoppsett.
    pub panels: Vec<Panel>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

/// Delappene (se `docs/en-flate.md`). En ukjent verdi åpnes i CAS (`lenient` gir standardverdien).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SubApp {
    #[serde(rename = "3d")]
    TreD,
    #[default]
    Cas,
    Sannsynlighet,
    Kalkulator,
    Python,
    Regneark,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Panel {
    /// F.eks. `graphics` eller `cas`.
    pub id: String,
    pub visible: bool,
    /// Andel av plassen i delingen, fra 0 til 1.
    pub size: f64,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub rounding: Rounding,
    #[serde(deserialize_with = "lenient")]
    pub angle_unit: AngleUnit,
    #[serde(deserialize_with = "lenient")]
    pub language: Language,
    pub font_size: u16,
    #[serde(deserialize_with = "lenient")]
    pub labeling: Labeling,
    /// Hvordan tallsvar i CAS-radene skrives: eksakt eller som desimaltall.
    #[serde(deserialize_with = "lenient")]
    pub answer_form: AnswerForm,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            rounding: Rounding::default(),
            angle_unit: AngleUnit::default(),
            language: Language::default(),
            font_size: 16,
            labeling: Labeling::default(),
            answer_form: AnswerForm::default(),
            unknown: UnknownFields::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Rounding {
    #[serde(deserialize_with = "lenient")]
    pub mode: RoundingMode,
    /// Antall desimaler eller signifikante siffer.
    pub digits: u8,
}

impl Rounding {
    /// Standarden i hele appen: tre desimaler, og standardform fra 100 000 (brukerens valg
    /// 2026-12-15, D5, D331 for Sannsynlighet og Regneark). Den eneste kilden: et nytt dokument, en
    /// fil uten `rounding` og appens valg bruker den.
    pub const DEFAULT: Rounding =
        Rounding { mode: RoundingMode::Standard, digits: setika_expr::format::STANDARD_DECIMALS };
}

impl Default for Rounding {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RoundingMode {
    /// Standardvisningen (D5). Et eget valg, ikke det samme som «Antall desimaler» 3, som gir tre
    /// desimaler også fra 100 000 (eierens valg 2026-12-24, #91).
    #[default]
    Standard,
    Decimals,
    SignificantFigures,
}

/// Hvordan et tallsvar i en CAS-rad skrives. Motoren regner alltid eksakt; valget gjelder bare
/// visningen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AnswerForm {
    #[default]
    Exact,
    Decimal,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AngleUnit {
    #[default]
    Degrees,
    Radians,
    /// Radianer i uttrykk, vinkelobjekter vist i grader.
    Standard,
}

/// Språket i grensesnittet og i tekstene motoren skriver: det ene språkvalget.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    #[default]
    Nb,
    Nn,
    En,
}

impl Language {
    pub const ALL: [Language; 3] = [Language::Nb, Language::Nn, Language::En];

    /// Språkkoden, slik den lagres og brukes i grensesnittet.
    pub const fn code(self) -> &'static str {
        match self {
            Language::Nb => "nb",
            Language::Nn => "nn",
            Language::En => "en",
        }
    }

    pub fn from_code(code: &str) -> Option<Language> {
        Self::ALL.into_iter().find(|l| l.code() == code)
    }

    /// Verdien for språket: bokmål, nynorsk, engelsk.
    pub fn pick<T>(self, nb: T, nn: T, en: T) -> T {
        match self {
            Language::Nb => nb,
            Language::Nn => nn,
            Language::En => en,
        }
    }
}
