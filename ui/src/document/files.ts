// Dokumentkommandoene: nytt, åpne og lagre, med spørsmål om ulagrede endringer.
import type { MenuAction } from "../generated/contract";
import { createSignal, untrack } from "solid-js";
import { api } from "../backend/api";
import { showAppNotices } from "./appdata";
import { dialogCommand, type AppDialog } from "../state/commands";
import { flushEdits, hasUnsentEdits, settleEdits, whileLeaving } from "../state/documentScope";
import { examRules } from "../state/exam";
import { t } from "../i18n";
import { setTool } from "../state/layout";
import { flushView, holdView, loadView } from "../state/prefs";
import { documentState, fail, followTasks, holdDrawing, pauseAll, refresh } from "../state";
import { inform, warnUser } from "../state/toast";
import { carriesFiles, droppedDocument, type Dropped, pickOpenDocument } from "../web/files";
import {
  downloadCopy,
  EngineFailure,
  EngineUnavailable,
  inWeb,
  launchedFile,
  logError,
  offerDroppedFile,
  openLaunchedFile,
  reasonText,
  webFileAccess,
  webUnconfirmed,
  webUnsaved,
} from "../backend/transport";

/**
 * Si fra om en lagring eller åpning som feilet. En motor som ikke ble lastet, er sagt én gang
 * (`onEngineUnavailable`), så den gjentas ikke her.
 */
function warnFailed(key: "save.failed" | "open.failed", reason: unknown) {
  if (reason instanceof EngineUnavailable) return;
  warnUser(() => t(key, { reason: reasonText(reason) }));
}

/** Handlingen som venter på at brukeren tar stilling til ulagrede endringer. */
export const [waiting, setWaiting] = createSignal<() => Promise<void>>();

/**
 * Webappen: motoren regner dokumentet som lagret når den har laget filen, men filen er ikke på
 * elevens maskin før siden har skrevet den (File System Access) eller eleven har bekreftet
 * nedlastingen. Fra hver lagring av dokumentet starter ([`saveDocument`]: Lagre, Lagre som, Ctrl+S
 * og Lagre før Ny/Åpne) til det er bekreftet, regnes dokumentet som ulagret her: svarer brukeren nei
 * på «Ble filen lagret?», feiler skrivingen til filen, eller lukkes fanen imens, varsles det. Bare en
 * bekreftet lagring eller et faktisk dokumentbytte (`replacing`) fjerner det; et oppgavebytte eller
 * en ny motor gjør det ikke.
 */
const [saveUnconfirmed, setUnconfirmed] = createSignal(false);
/** Webappens lager får det med en gang: kopien i nettleseren er også ulagret til da. */
function setSaveUnconfirmed(value: boolean) {
  setUnconfirmed(value);
  webUnconfirmed(value);
}

/** Ulagret slik eleven ser det: motoren sier det, eller lagringen er ikke bekreftet ennå.
 * Filstatusen, tittelen og spørsmålene før bytte og lukking leser dette. */
export const documentDirty = () => documentState().dirty || saveUnconfirmed();

/** Webappen: spørsmålet «Ble filen lagret?» står åpent; `answer` svarer og lukker det. */
interface DownloadQuestion {
  name: string;
  /** Lagringen kom fra spørsmålet før Ny/Åpne; teksten og nei-knappen sier det. */
  replacing: boolean;
  answer: (saved: boolean) => void;
}
export const [downloadQuestion, setDownloadQuestion] = createSignal<DownloadQuestion>();

const askDownloaded = (name: string, replacing: boolean) =>
  new Promise<boolean>((resolve) =>
    setDownloadQuestion({
      name,
      replacing,
      answer: (saved) => {
        setDownloadQuestion(undefined);
        resolve(saved);
      },
    }),
  );

/** Brukerens svar når fila er endret på disk siden den ble åpnet eller lagret. */
type ChangedChoice = "copy" | "overwrite" | "cancel";

/** Spørsmålet «Filen er endret» står åpent når dette er satt; kallet svarer og lukker det. */
export const [changedAnswer, setChangedAnswer] = createSignal<(choice: ChangedChoice) => void>();

/** Motorens feilkode når lagring ville skrevet over en fil som er endret (`CHANGED_ON_DISK`). */
const isChangedOnDisk = (reason: unknown) =>
  reason instanceof EngineFailure && reason.error.code === "file.changedOnDisk";
export { isChangedOnDisk };

/** Webappen fikk ikke skrevet dokumentet til filen eleven valgte (`saveToFile` i `web/engine.ts`). */
const isWebWriteFailure = (reason: unknown) =>
  reason instanceof EngineFailure &&
  (reason.error.code === "file.webWriteFailed" || reason.error.code === "file.webWriteDenied");

const askChanged = () =>
  new Promise<ChangedChoice>((resolve) =>
    setChangedAnswer(() => (choice: ChangedChoice) => {
      setChangedAnswer(undefined);
      resolve(choice);
    }),
  );

/**
 * Spør hva som skal skje med en fil som er endret på disk, og gjør det. `true` hvis dokumentet ble
 * lagret. Kalles fra en lagring som pågår, så den lagrer selv (`runSave`): `saveDocument` ville i
 * webappen ventet på lagringen som spør.
 */
export async function resolveChangedOnDisk(): Promise<boolean> {
  const choice = await askChanged();
  if (choice === "copy") return (await runSave(true, false, true, false)) === "saved";
  if (choice === "overwrite") return (await runSave(false, true, false, false)) === "saved";
  return false;
}

/**
 * Utfallet av en lagring: `saved` er lagret (i webappen: filen er skrevet, eller brukeren har
 * bekreftet nedlastingen),
 * `unconfirmed` er en nedlasting brukeren svarte nei på (webappen), `failed` er avbrutt eller feilet.
 */
export type SaveOutcome = "saved" | "unconfirmed" | "failed";

/** Webappen: lagringen som pågår (dialog, skriving eller spørsmål om nedlastingen); en ny Ctrl+S får samme svar. */
let asking: Promise<SaveOutcome> | undefined;

/**
 * `replacing`: lagringen kommer fra spørsmålet før Ny/Åpne (`CloseDialog`). `copy`: «Lagre som kopi
 * …» fra «Filen er endret»; velgeren foreslår «navn (kopi)».
 */
export function saveDocument(
  saveAs = false,
  overwrite = false,
  { replacing = false, copy = false } = {},
): Promise<SaveOutcome> {
  if (asking) return asking;
  const saving = runSave(saveAs, overwrite, copy, replacing);
  if (!inWeb) return saving;
  asking = saving;
  void saving.finally(() => (asking = undefined));
  return saving;
}

async function runSave(
  saveAs: boolean,
  overwrite: boolean,
  copy: boolean,
  replacing: boolean,
): Promise<SaveOutcome> {
  // Webappen: fra lagringen starter, er dokumentet ulagret til filen er skrevet eller brukeren har
  // bekreftet nedlastingen (også om fanen lukkes mens kallet går). Startet den ikke, gjelder det
  // som gjaldt før.
  const before = untrack(saveUnconfirmed);
  if (inWeb) setSaveUnconfirmed(true);
  let done: boolean;
  try {
    // Det eleven nettopp har skrevet (f.eks. i Python-panelet) skal være med i fila.
    await settleEdits();
    await flushView();
    ({ done } = await api.save(saveAs, overwrite, copy));
    await refresh();
  } catch (reason) {
    // Webappen fikk ikke skrevet til filen eleven valgte: motoren kan ha lagret (navnet er byttet),
    // men på disken er ingenting lagret, så dokumentet forblir ulagret.
    if (isWebWriteFailure(reason)) await refresh().catch(logError);
    else setSaveUnconfirmed(before);
    // Ingenting er skrevet; brukeren velger kopi, overskriving eller avbryt.
    if (isChangedOnDisk(reason)) return (await resolveChangedOnDisk()) ? "saved" : "failed";
    logError(reason);
    warnFailed("save.failed", reason);
    return "failed";
  }
  if (!done) {
    setSaveUnconfirmed(before);
    return "failed";
  }
  const name = documentState().name ?? t("document.untitled");
  if (inWeb) {
    // Med File System Access er filen skrevet når svaret kommer; nedlastingen må eleven bekrefte.
    if (!webFileAccess() && !(await askDownloaded(name, replacing))) return "unconfirmed";
    setSaveUnconfirmed(false);
  }
  // Kvittering: filnavnet øverst er lett å overse.
  inform(() => t("filemenu.saved", { name }));
  return "saved";
}

/** Lagre; `true` når dokumentet er lagret (i webappen: når filen er skrevet eller nedlastingen bekreftet). */
export const save = async (saveAs = false, overwrite = false) =>
  (await saveDocument(saveAs, overwrite)) === "saved";

/**
 * Webappen, fra varselet ved lukking: last ned en egen kopi. Filen dokumentet hører til, røres ikke,
 * og dokumentet regnes fortsatt som ulagret.
 */
export async function downloadDocument() {
  try {
    await settleEdits();
    await flushView();
    const name = await downloadCopy();
    if (name) inform(() => t("web.close.downloaded", { name }));
  } catch (reason) {
    logError(reason);
    warnFailed("save.failed", reason);
  }
}

/** Kjør `action` nå, eller etter spørsmålet hvis noe ville gått tapt. */
export function replacing(action: () => Promise<unknown>) {
  const run = () =>
    whileLeaving(async () => {
      // Hvor markøren stod, før arbeidsflaten eventuelt bygges på nytt.
      const working = document.activeElement?.closest(".content") != null;
      pauseAll();
      holdView();
      // Fra byttet sendes: en tegneliste bedt om nå, hadde gått med den gamle oppgavens id (Codex
      // 4b F1). `loadView` slipper grafikken.
      holdDrawing();
      try {
        const result = await action();
        // Byttet skjedde (Åpne svarer `done: false` når velgeren ble avbrutt): den ubekreftede
        // nedlastingen gjaldt dokumentet som nå er borte.
        if ((result as { done?: boolean } | undefined)?.done !== false) setSaveUnconfirmed(false);
        setTool("move");
      } catch (reason) {
        logError(reason);
        warnFailed("open.failed", reason);
      }
      await followTasks();
      // Henter også innholdet.
      await loadView();
      if (working && document.activeElement === document.body) {
        document
          .querySelector<HTMLElement>(".content :is(input[data-complete], .sheet-editor, canvas)")
          ?.focus();
      }
      await showAppNotices();
    });
  // Det halvskrevne sendes først, så spørsmålet om lagring gjelder det også. Avvises det (f.eks.
  // Python-filer over grensen), byttes ikke dokumentet: utkastet ville gått tapt. Eleven får feilen
  // og må rette den, eller fjerne det som er for stort, først.
  // Fra sendingen til spørsmålet om lagring (eller byttet) tar ikke besvarelsen imot tekst.
  void whileLeaving(async () => {
    await flushEdits();
    // Bare tilstanden, ikke hele øyeblikksbildet (som regner ut CAS-radene): innholdet hentes etter
    // byttet uansett. Har sendingen endret noe som ikke vises ennå, hentes det, så skjermen er
    // riktig om eleven avbryter spørsmålet om lagring.
    const engine = await api.documentState();
    const shown = documentState();
    const keys = Object.keys(engine) as (keyof typeof engine)[];
    if (keys.some((key) => engine[key] !== shown[key])) await refresh();
    // Kan en endring ha kommet etter at tilstanden ble lest (en lagring som pågikk, svarte
    // `dirty: false`), viser den siste hentingen det: spør da heller én gang for mye (Codex F1).
    return engine.dirty || untrack(documentDirty);
  })
    .then(async (dirty) => {
      if (dirty) setWaiting(() => run);
      else await run();
    })
    .catch((reason) => {
      logError(reason);
      warnFailed("open.failed", reason);
    });
}

export const newDocument = () => replacing(api.newDocument);
export const openDocument = (path: string | null = null) => {
  if (!examRules().readFiles) inform(() => t("exam.noOpen"));
  else if (path === null && webFileAccess()) void openPicked();
  else replacing(() => api.open(path));
};

let picking = false;

/**
 * Webappen med File System Access (E39, orkestratorens forslag): filvelgeren vises først, mens
 * klikket på Åpne har brukeraktivering. Først når eleven har valgt en fil, kommer spørsmålet om
 * ulagrede endringer; lagringsdialogen der bruker opp en egen aktivering, så den kan ikke ta
 * velgeren fra Åpne. Valgt fil åpnes som et slipp (`openDropped`). Avbrutt velger gjør ingenting.
 */
async function openPicked() {
  if (picking) return;
  picking = true;
  try {
    const picked = await pickOpenDocument();
    if (picked === "expired")
      inform(() => t("file.pickerExpired"), "error", {
        action: { label: () => t("file.openFile"), run: () => openDocument() },
      });
    else if (picked) openDropped(picked);
  } catch (reason) {
    logError(reason);
    warnFailed("open.failed", reason);
  } finally {
    picking = false;
  }
}

/**
 * Webappen: åpne et dokument eleven slapp på siden, som Fil > Åpne: samme eksamensregel, spørsmål
 * om ulagrede endringer og `open` i motoren; filvelgeren hoppes over. Tilbudet gis først når
 * åpningen skjer, etter spørsmålet, og tas tilbake om den ikke kom så langt.
 */
export function openDropped(dropped: Dropped) {
  if (!examRules().readFiles) inform(() => t("exam.noOpen"));
  else
    replacing(async () => {
      await offerDroppedFile(dropped);
      try {
        return await api.open(null);
      } finally {
        await offerDroppedFile(null);
      }
    });
}

/**
 * Ved oppstart venter en fil systemet ga, til spørsmålet om sikkerhetskopien er besvart (`open`
 * fjerner kopien) og innstillingene og visningen er lastet (`startPreferences`, som ellers kunne
 * lastet visningen av det tomme dokumentet etter fila).
 */
const launchHolds = new Set<"recovery" | "preferences">(["recovery", "preferences"]);

/**
 * Åpne fila systemet ba appen åpne (dobbeltklikk, «Åpne med», se `src-tauri/src/launch.rs`), som
 * Åpne: samme eksamensregel, spørsmål om ulagrede endringer og `open` i motoren. Er appen alt i
 * gang, skjer det i vinduet som er åpent.
 */
export function openLaunched() {
  if (launchHolds.size > 0) return;
  launchedFile()
    .then((waiting) => {
      if (!waiting) return;
      if (!examRules().readFiles) inform(() => t("exam.noOpen"));
      else replacing(openLaunchedFile);
    })
    .catch(logError);
}

/** Det oppstarten venter på, er ferdig; når begge er det, åpnes en fil fra systemet. */
export function releaseLaunched(hold: "recovery" | "preferences") {
  launchHolds.delete(hold);
  openLaunched();
}

/** Menyvalg og hurtigtaster. */
export function fileCommand(id: MenuAction | AppDialog) {
  if (dialogCommand(id)) return;
  if (id === "new") newDocument();
  else if (id === "open") openDocument();
  else if (id === "save") void save();
  else if (id === "saveAs") void save(true);
}

/**
 * Webappen: eleven ble stående da nettleseren spurte før lukking, så siden tilbyr å laste ned
 * dokumentet (`CloseOfferDialog`). Nettleserens eget spørsmål kan ikke ha knapper eller egen tekst.
 */
export const [closeOffer, setCloseOffer] = createSignal(false);

// Lukker brukeren fanen i webappen mens noe kan gå tapt, spør nettleseren først (siden kan ikke vise
// egen tekst). Det leses med en gang: motorens svar på siste kall, kall og sendinger underveis,
// utkast som ikke er sendt, og en nedlasting som ikke er bekreftet. Velger eleven å bli, kjører
// tidtakeren etterpå (nettleseren holder siden mens spørsmålet står) og tilbyr nedlasting; velger
// hen å lukke, er siden borte. Lukkes fanen, slettes kopien i nettleseren (`web/persist.ts`).
if (inWeb) {
  window.addEventListener("beforeunload", (event) => {
    if (!(webUnsaved() || hasUnsentEdits() || untrack(documentDirty))) return;
    event.preventDefault();
    if (event.isTrusted) setTimeout(() => setCloseOffer(true), 0);
  });
}

// Et dokument som slippes på siden, åpnes (`openDropped`). Uten dette åpner nettleseren filen selv
// og forlater appen. Andre filer og slipp mens et spørsmål står, avvises.
if (inWeb) {
  window.addEventListener("dragover", (event) => {
    if (!carriesFiles(event.dataTransfer)) return;
    event.preventDefault();
    if (event.dataTransfer) event.dataTransfer.dropEffect = "copy";
  });
  window.addEventListener("drop", (event) => {
    if (!event.dataTransfer || !carriesFiles(event.dataTransfer)) return;
    event.preventDefault();
    // Mens et spørsmål står, er det spørsmålet som skal besvares.
    if (untrack(waiting) || untrack(downloadQuestion) || untrack(changedAnswer)) return;
    const dropped = droppedDocument(event.dataTransfer);
    if (!dropped) return void inform(() => t("file.dropNotDocument"));
    dropped.then(openDropped, (reason) => {
      logError(reason);
      warnFailed("open.failed", reason);
    });
  });
}

/** Nylig brukte filer. Webappen har ingen: filene den åpnet, kan ikke åpnes igjen uten velgeren. */
export const recentFiles = () =>
  inWeb ? Promise.resolve([]) : api.recentFiles().catch((reason) => (fail(reason), []));
