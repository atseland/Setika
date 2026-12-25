// Innstillingene slik grensesnittet viser dem. Motoren eier dem; her holdes en kopi, og utsnitt og
// paneler sendes tilbake så de lagres med dokumentet.
import { createEffect, createRoot, createSignal, flush, untrack } from "solid-js";
import type { ViewId } from "../backend/api";
import { openSettings } from "./commands";
import { onNewDocument } from "./documentScope";
import { inform } from "./toast";
import { formatNumber } from "../shared/number";
import { language, setLanguage, t } from "../i18n";
import { layoutState, restoreLayout, restoringSurface, showDefaultApp } from "./layout";
import {
  prefsApi,
  type AppSettings,
  type Bounds,
  type DocSettings,
  type GraphicsSettings,
} from "../backend/prefsApi";
import { orbit, orbitMoved, orbitMoves, restoreOrbit } from "../space/orbit";
import { calmRevision, fail, holdDrawing, refresh, releaseDrawing, revision } from "./index";
import { chooseTheme, theme } from "./theme";
import { EngineFailure, setZoom, track } from "../backend/transport";
import { cameras, HOME, pending, setPending, sizes, viewportOf } from "./viewstate";
import type { Camera, Size } from "../canvas/render";

const GRAPHICS: GraphicsSettings = {
  viewport: { xmin: -10, xmax: 10, ymin: -7, ymax: 7 },
  axesVisible: true,
  gridVisible: true,
  gridType: "major",
  numbersVisible: true,
  xLabel: "",
  yLabel: "",
  lockRatio: true,
  ratio: 1,
  background: "",
  viewportSaved: false,
};

/** Skriftstørrelsen grensesnittet er laget for. */
export const BASE_FONT = 14;

export const [docSettings, setDocSettings] = createSignal<DocSettings>({
  rounding: { mode: "standard", digits: 3 },
  answerForm: "exact",
  angleUnit: "standard",
  labeling: "automatic",
  graphics: GRAPHICS,
  spaceAxes: ["", "", ""],
});
export const [appSettings, setAppSettings] = createSignal<AppSettings>();
export const [fontSize, setFontSizeSignal] = createSignal(BASE_FONT);

/** Målestokken mens eleven strekker en akse; lagres i innstillingene når strekket er ferdig. */
const [stretching, setStretching] = createSignal<Partial<Record<ViewId, number>>>({});

/**
 * Målestokken «Vis alt» valgte selv fordi innholdet ellers ble en stripe (B25). Den lagres ikke i
 * dokumentet, for da ble den stående som om eleven hadde valgt den, også når det kommer en sirkel
 * til; figuren i besvarelsen og PDF-en velger selv ut fra innholdet. Den forsvinner ved «1:1», ved
 * elevens eget strekk, når innholdet ikke lenger trenger den og når dokumentet eller oppgaven
 * byttes.
 */
const [autoRatio, setAutoRatio] = createSignal<Partial<Record<ViewId, number>>>({});

/** Målestokken eleven har valgt (1 når forholdet er låst), uten den «Vis alt» valgte selv. */
export function studentRatio(view: ViewId): number {
  const graphics = docSettings()[view];
  return graphics.lockRatio ? 1 : graphics.ratio;
}

/** Piksler per enhet loddrett delt på vannrett. */
export function ratioOf(view: ViewId): number {
  return stretching()[view] ?? autoRatio()[view] ?? studentRatio(view);
}

/** Har «Vis alt» valgt målestokken selv i `view`? */
export const isAutoStretched = (view: ViewId) => autoRatio()[view] !== undefined;

/** Bruk målestokken `ratio` som «Vis alt» valgte selv; 1 fjerner den. */
export function holdAutoRatio(view: ViewId, ratio: number) {
  const keep = Math.abs(ratio - 1) > 1e-9;
  setAutoRatio(({ [view]: _, ...rest }) => (keep ? { ...rest, [view]: ratio } : rest));
}

/** Er aksene i `view` strukket, så målestokken loddrett ikke er den samme som vannrett? */
export const isStretched = (view: ViewId) => Math.abs(ratioOf(view) - 1) > 1e-9;

/**
 * Kameraet før og etter et strekk som er lagret, så Angre og Gjør om gir utsnittet tilbake slik det
 * var, ikke bare målestokken loddrett (B25). Det som står igjen av nyere strekk, ligger bakerst.
 */
interface StretchStep {
  view: ViewId;
  from: number;
  to: number;
  before: Camera;
  after: Camera;
}
const steps: StretchStep[] = [];
const MAX_STEPS = 100;
/** Kameraet da det pågående strekket begynte. */
const started: Partial<Record<ViewId, Camera>> = {};

const ratioIn = (settings: DocSettings, view: ViewId) =>
  settings[view].lockRatio ? 1 : settings[view].ratio;
const same = (a: number, b: number) => Math.abs(a - b) < 1e-9;

/** Hvor mange av `steps` som er gjort (resten er angret og kan gjøres om). */
let cursor = 0;

/** Legg til et steg etter de som er gjort; de som var angret, er borte (som i angrelisten i motoren). */
function record(step: StretchStep) {
  steps.length = cursor;
  steps.push(step);
  if (steps.length > MAX_STEPS) steps.shift();
  cursor = steps.length;
}

/**
 * Angre eller Gjør om (`how`) har endret målestokken i `view`: legg utsnittet tilbake slik det var.
 * Stegene følges i rekkefølge, og retningen avgjør hvilket: to utsnitt kan ha samme forhold, og å
 * angre ett steg ser ut som å gjøre om det neste.
 */
function followHistory(view: ViewId, was: number, now: number, how: "undo" | "redo") {
  const step = how === "undo" ? (cursor > 0 ? steps.at(cursor - 1) : undefined) : steps.at(cursor);
  if (step?.view !== view) return;
  const [from, to] = how === "undo" ? [now, was] : [was, now];
  if (!same(step.from, from) || !same(step.to, to)) return;
  cursor += how === "undo" ? -1 : 1;
  const camera = how === "undo" ? step.before : step.after;
  cameras[view][1]({ cx: camera.cx, cy: camera.cy, scale: camera.scale });
}

/** Vis målestokken `ratio` straks, mens eleven drar; `commitRatio` lagrer den. */
export function holdRatio(view: ViewId, ratio: number) {
  if (stretching()[view] === undefined) started[view] = cameras[view][0]();
  setStretching((all) => ({ ...all, [view]: ratio }));
}

/**
 * Lagre målestokken eleven strakk fram, med dokumentet (B25). Én endring per strekk, så angre tar
 * hele strekket. En målestokk på 1 er «låst» igjen. `chosen` er målestokken når den er satt rett
 * før (Solid viser den først etter oppdateringen).
 */
export async function commitRatio(
  view: ViewId,
  chosen = stretching()[view],
  /** Et strekk eleven drar fram, låser aksene når det blir 1:1; `Vinduoppsett` gjør det ikke. */
  relock = true,
) {
  const ratio = chosen;
  if (ratio === undefined) return;
  const settings = docSettings();
  const equal = Math.abs(ratio - 1) < 1e-9;
  const from = ratioIn(settings, view);
  const before = started[view] ?? cameras[view][0]();
  try {
    await applySettings({
      ...settings,
      [view]: {
        ...settings[view],
        lockRatio: relock ? equal : settings[view].lockRatio,
        ratio: equal ? 1 : ratio,
      },
    });
    if (!same(from, equal ? 1 : ratio)) {
      record({ view, from, to: equal ? 1 : ratio, before, after: cameras[view][0]() });
    }
  } finally {
    delete started[view];
    setStretching(({ [view]: _, ...rest }) => rest);
    holdAutoRatio(view, 1);
  }
}

/** «1:1»: lik målestokk på aksene. Det eleven har valgt lagres; det «Vis alt» valgte, fjernes. */
export async function equalRatio(view: ViewId) {
  if (Math.abs(studentRatio(view) - 1) < 1e-9) holdAutoRatio(view, 1);
  else await commitRatio(view, 1);
  setStretching(({ [view]: _, ...rest }) => rest);
}

/** Forholdene motoren godtar mellom målestokkene (`RATIOS` i `settings.rs`). */
const RATIOS = [1e-9, 1e9];

/**
 * Tallene `lo` og `hi` med så mange gjeldende sifre at de to kan skilles (E47 U6): «0 til 0» sier
 * ingenting om et utsnitt fra 0 til 0.001.
 */
function distinct(lo: number, hi: number): [string, string] {
  for (let digits = 4; digits < 15; digits++) {
    const options = { maximumSignificantDigits: digits };
    const [a, b] = [formatNumber(lo, language(), options), formatNumber(hi, language(), options)];
    if (a !== b) return [a, b];
  }
  return [String(lo), String(hi)];
}

/**
 * `Vinduoppsett(x-min, x-maks, y-min, y-maks)` (E47 U6): gi grafikkfeltet utsnittet `window`.
 * Uten lås på forholdet x:y holdes begge områdene, og målestokken loddrett følger av dem; låsen
 * står av, også når tallene gir 1:1 (bare elevens eget valg låser). Med låsen på (standard) er
 * aksene like, også etter et «Vis alt» som strakk dem, så vinduet bestemmer det ene området; da
 * sier en melding hva utsnittet ble og hvor låsen slås av. `false` når utsnittet ikke lot seg vise.
 */
export function showWindow(window: Bounds, size: Size): boolean {
  const view: ViewId = "graphics";
  const { xmin, xmax, ymin, ymax } = window;
  const wide = size.width / (xmax - xmin);
  const centre = { cx: xmin / 2 + xmax / 2, cy: ymin / 2 + ymax / 2 };
  if (!docSettings()[view].lockRatio) {
    const ratio = size.height / (ymax - ymin) / wide;
    if (wide < 1e-9 || wide > 1e9 || ratio < RATIOS[0] || ratio > RATIOS[1]) return false;
    holdRatio(view, ratio);
    cameras[view][1]({ ...centre, scale: wide });
    void commitRatio(view, ratio, false).catch(fail);
    return true;
  }
  const scale = Math.min(wide, size.height / (ymax - ymin));
  if (scale < 1e-9 || scale > 1e9) return false;
  holdAutoRatio(view, 1);
  cameras[view][1]({ ...centre, scale });
  const width = size.width / scale;
  const height = size.height / scale;
  const differs = (shown: number, asked: number) => Math.abs(shown - asked) > asked * 1e-6;
  if (differs(width, xmax - xmin) || differs(height, ymax - ymin)) {
    const [x0, x1] = distinct(centre.cx - width / 2, centre.cx + width / 2);
    const [y0, y1] = distinct(centre.cy - height / 2, centre.cy + height / 2);
    inform(() => t("graphics.windowLocked", { xmin: x0, xmax: x1, ymin: y0, ymax: y1 }), "info", {
      action: {
        label: () => t("graphics.windowLockedAction"),
        run: () => openSettings("graphics"),
      },
    });
  }
  return true;
}

/** Lagre et strekk som ikke er ferdig (hjulet venter på tidsavbruddet), før noe lagres eller byttes. */
async function settleRatios() {
  // Øyeblikksbilde: kalles fra handlinger og effekter som skal lagre det som står nå.
  for (const view of Object.keys(untrack(stretching)) as ViewId[]) await commitRatio(view);
}

/** Storskjerm gir ett trinn større tekst enn det som er valgt i Visning. */
const LARGE_SCREEN_STEP = 4;

export function setFontSize(size: number) {
  setFontSizeSignal(size);
}

/** Dokumentets nummer; `undefined` til dets utsnitt er hentet. */
let generation: number | undefined;
let timer: ReturnType<typeof setTimeout> | undefined;
/** En utsatt sending regnes som underveis. */
let queued: (() => void) | undefined;

function unschedule() {
  clearTimeout(timer);
  queued?.();
}

/** Slutt å sende utsnitt, f.eks. mens dokumentet byttes ut. */
export function holdView() {
  unschedule();
  generation = undefined;
}

/**
 * Vis dokumentet slik det ble lagret: innstillinger, paneler og utsnitt, og hent innholdet. Etter
 * et bytte av dokument eller oppgave hentes innholdet her, én gang, når flaten i motoren er valgt;
 * den som kaller, henter ikke selv.
 */
export async function loadView() {
  holdView();
  setAutoRatio({});
  steps.length = 0;
  cursor = 0;
  // Grafikken som står, viser det forrige innholdet; utsnittet og innstillingene settes under.
  const held = holdDrawing();
  let confirm = async () => {};
  try {
    const state = await prefsApi.viewState();
    setDocSettings(state.settings);
    const surfaced = restoringSurface(() =>
      state.layout ? restoreLayout(state.layout) : showDefaultApp(),
    );
    const next: ReturnType<typeof pending> = {};
    if (state.graphics) next.graphics = state.graphics;
    else cameras.graphics[1](HOME);
    setPending(next);
    restoreOrbit(state.camera);
    generation = state.generation;
    schedule();
    confirm = await surfaced;
  } catch (reason) {
    fail(reason);
  }
  try {
    // Feiler hentingen, prøves den én gang til: ellers sto det forrige innholdet (en annen
    // oppgaves rader) redigerbart under den nye oppgaven (Codex F2). Hver vellykket henting øker
    // `revision`.
    const before = revision();
    await refresh();
    if (revision() === before) await refresh();
  } finally {
    releaseDrawing(held);
  }
  await confirm();
}

const bounds = (view: ViewId) => {
  const size = sizes[view][0]();
  if (!size || size.width < 1 || size.height < 1 || pending()[view]) return null;
  const { xmin, xmax, ymin, ymax } = viewportOf(
    { ...cameras[view][0](), ratio: ratioOf(view) },
    size,
  );
  return { xmin, xmax, ymin, ymax };
};

/**
 * Send utsnitt og paneler straks, f.eks. før lagring eller bytte av oppgave. Et strekk med hjulet
 * som venter på tidsavbruddet, lagres først, så det hører til oppgaven det ble gjort i.
 */
export async function flushView() {
  try {
    await settleRatios();
  } catch (reason) {
    fail(reason);
  }
  await sendView();
}

async function sendView() {
  unschedule();
  const sent = generation;
  if (sent === undefined) return;
  try {
    const ack = await prefsApi.setViewState({
      generation: sent,
      layout: layoutState(),
      graphics: bounds("graphics"),
      // Et kamera som ikke er flyttet, lagres ikke: da rammes objektene inn når 3D åpnes.
      ...(orbitMoved() && { camera: orbit() }),
    });
    // Motoren har byttet innhold uten at grensesnittet har hentet det ennå.
    if (!ack.accepted && generation === sent) await loadView();
    // Nullpunkter og andre søk uten definisjonsmengde følger utsnittet.
    else if (ack.refresh) await refresh();
  } catch (reason) {
    // Sendt fra oppgaven eller motoren før et bytte (f.eks. «Gjenopprett» i webappen, #120): den som
    // byttet, henter visningen på nytt (`loadView`), så det er ingen feil å melde.
    if (reason instanceof EngineFailure && reason.error.code === "task.notActive") return;
    fail(reason);
  }
}

function schedule() {
  unschedule();
  queued = track();
  timer = setTimeout(() => void sendView(), 200);
}

createRoot(() => {
  createEffect(
    () => {
      // Alt som lagres, leses her, så en endring planlegger en ny sending.
      layoutState();
      bounds("graphics");
      orbit();
      orbitMoves();
    },
    () => schedule(),
  );
});

/**
 * Send valgene. Endrer de aksenavn eller målestokk, er det elevens valg, og sendingen som satte
 * aksene (`axesFrom`, E80) gjelder ikke lenger, med mindre kallet selv er en sending (`sending`).
 */
export async function applySettings(next: DocSettings, sending = false) {
  if (!sending) next = { ...next, graphics: ownAxes(untrack(docSettings).graphics, next.graphics) };
  setDocSettings(await prefsApi.setSettings(next));
  await refresh();
}

/** `next` uten sendingens opphav når aksenavn eller målestokk er endret. */
function ownAxes(before: GraphicsSettings, next: GraphicsSettings): GraphicsSettings {
  const changed =
    before.xLabel !== next.xLabel ||
    before.yLabel !== next.yLabel ||
    before.lockRatio !== next.lockRatio ||
    before.ratio !== next.ratio;
  return changed ? { ...next, axesFrom: undefined } : next;
}

/** Valget som gjaldt før grader, så et bytte tilbake ikke endrer hvordan vinkler vises. */
let radianChoice: Exclude<DocSettings["angleUnit"], "degrees"> = "standard";
// Det hører til dokumentet.
onNewDocument(() => (radianChoice = "standard"));

/** Regner dokumentet i grader? Samme svar i alle delappene. */
export const inDegrees = () => docSettings().angleUnit === "degrees";

export async function setDegrees(on: boolean) {
  const now = docSettings().angleUnit;
  if ((now === "degrees") === on) return;
  if (now !== "degrees") radianChoice = now;
  await applySettings({ ...docSettings(), angleUnit: on ? "degrees" : radianChoice });
}

/** `current`: valgene det bygges på, når de nettopp er satt (Solid 2 viser dem først etter oppdateringen). */
export async function saveAppSettings(
  change: Partial<AppSettings>,
  current = untrack(appSettings),
) {
  if (!current) return;
  const next = { ...current, ...change };
  setAppSettings(next);
  setAppSettings(await prefsApi.setAppSettings(next));
  // Et urørt dokument får nye standardvalg straks.
  await refreshSettings();
}

/** Hent innstillingene på nytt. `how`: de ble endret av Angre eller Gjør om. */
export async function refreshSettings(how?: "undo" | "redo") {
  const { settings } = await prefsApi.viewState();
  takeSettings(settings, how);
  await refresh();
}

/** Vis valg motoren har endret selv, og la utsnittet følge en ny målestokk. */
function takeSettings(settings: DocSettings, how?: "undo" | "redo") {
  const before = untrack(docSettings);
  setDocSettings(settings);
  const was = ratioIn(before, "graphics");
  const now = ratioIn(settings, "graphics");
  if (!same(was, now)) {
    holdAutoRatio("graphics", 1);
    if (how) followHistory("graphics", was, now, how);
  }
}

/**
 * Motoren nullstiller aksenavn og målestokk når objektet som satte dem ved sending, ikke vises
 * lenger (E80, `panels/axes_origin.rs`). Snapshotet har ikke valgene med, så så lenge et opphav
 * står, hentes de etter hver endring som ikke bare er en flytting. Startes fra
 * [`startPreferences`]: ved innlasting av modulen er `calmRevision` ennå ikke klar.
 */
function followAxesOriginAfterChanges() {
  createEffect(
    () => [calmRevision(), docSettings().graphics.axesFrom?.length ?? 0] as const,
    ([, from]) => {
      if (from > 0) void followAxesOrigin().catch(fail);
    },
    { defer: true },
  );
}

async function followAxesOrigin() {
  const { settings } = await prefsApi.viewState();
  if (JSON.stringify(settings) !== JSON.stringify(untrack(docSettings))) takeSettings(settings);
}

/** Lesemodus og storskjerm står som attributter på roten (CSS leser dem); én effekt for alle veier inn. */
createRoot(() => {
  createEffect(
    () => ({
      mathFont: appSettings()?.mathFont ?? "lete",
      dyslexia: appSettings()?.dyslexia ?? false,
      large: appSettings()?.largeScreen ?? false,
    }),
    ({ dyslexia, large, mathFont }) => {
      const root = document.documentElement;
      root.dataset.mathFont = mathFont;
      root.toggleAttribute("data-dysleksi", dyslexia);
      root.toggleAttribute("data-storskjerm", large);
    },
  );
  createEffect(
    () => [fontSize(), appSettings()?.largeScreen ?? false] as const,
    ([size, large]) => {
      setZoom((size + (large ? LARGE_SCREEN_STEP : 0)) / BASE_FONT);
    },
    { defer: true },
  );
});

/** Hent appens valg fra motoren og bruk dem. */
async function readPreferences() {
  try {
    const found = await prefsApi.appSettings();
    setAppSettings(found);
    if (found.language) setLanguage(found.language);
    // Motoren skriver menyen og filvelgerne, så den må kjenne et språk som bare er husket her.
    else if (language() !== "nb") await saveAppSettings({ language: language() }, found);
    if (found.theme) chooseTheme(found.theme);
    if (found.fontSize) setFontSize(found.fontSize);
  } catch (reason) {
    fail(reason);
  }
}

/** Etter en gjenoppretting i webappen: den nye motoren har kopiens appvalg og visning. */
export async function reloadPreferences() {
  await readPreferences();
  await loadView();
}

/** Hent appens valg ved oppstart, og husk senere bytter av språk og tema. */
export async function startPreferences() {
  await readPreferences();
  // Valgene over er satt, men vises først etter oppdateringen i Solid 2. Uten `flush()` ville
  // effekten under starte med de gamle verdiene og lagre én gang for mye ved oppstart.
  flush();
  createRoot(() => {
    createEffect(
      () => [language(), theme()] as const,
      ([language, theme]) => void saveAppSettings({ language, theme }).catch(fail),
      { defer: true },
    );
    followAxesOriginAfterChanges();
  });
  await loadView();
}
