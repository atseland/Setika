// Dokumentkommandoene: nytt, åpne og lagre, med spørsmål om ulagrede endringer.
import { inTao, taoUnsaved } from "../web/tao";
import type { MenuAction } from "../generated/contract";
import { createSignal, untrack } from "solid-js";
import { api } from "../backend/api";
import { rowsSettled, uncomputedNote, uncomputedRows, type UncomputedRow } from "../cas/drafts";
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
  copyBeforeReload,
  downloadCopy,
  EngineFailure,
  EngineUnavailable,
  inWeb,
  launchedFile,
  logError,
  forgetPick,
  offerDroppedFile,
  openLaunchedFile,
  pickBeforeQueue,
  reasonText,
  webFileAccess,
  webDownloaded,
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

/** Handlingen som venter på at brukeren tar stilling til det som ville gått tapt. */
export interface Waiting {
  run: () => Promise<void>;
  /** Dokumentet er lagret, men eleven har rader som ikke er regnet ut (D396). */
  rowsOnly: boolean;
}
export const [waiting, setWaiting] = createSignal<Waiting>();

/** `text`, og hvilke rader (`rows`) som ikke ble med fordi de ikke er regnet ut (D396). */
function withUncomputed(rows: UncomputedRow[], text: () => string) {
  return () => (rows.length > 0 ? `${text()} ${uncomputedNote(rows)}` : text());
}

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
/**
 * Webappen: siste lagring ble en nedlasting som eleven ikke har bekreftet. Bare da tilbys
 * bekreftelsen; feilet skrivingen til en valgt fil, er dokumentet ulagret uten noe å bekrefte.
 */
const [downloadPending, setDownloadPending] = createSignal(false);
/** Webappens lager får det med en gang: kopien i nettleseren er også ulagret til da. */
function setSaveUnconfirmed(value: boolean) {
  setUnconfirmed(value);
  webUnconfirmed(value);
  if (!value) setDownloadPending(false);
}

/** Ulagret slik eleven ser det: motoren sier det, eller lagringen er ikke bekreftet ennå.
 * Filstatusen, tittelen og spørsmålene før bytte og lukking leser dette. */
export const documentDirty = () => documentState().dirty || saveUnconfirmed();

/** Webappen: spørsmålet «Ble filen lagret?» står åpent; `answer` svarer og lukker det. */
interface DownloadQuestion {
  name: string;
  /** Lagringen kom fra spørsmålet før Ny/Åpne (bare da spørres det i en dialog, E36 (5)). */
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

/**
 * Webappen uten File System Access, etter Lagre, Lagre som og Ctrl+S: beskjeden spør om filen ble
 * lagret og tilbyr å laste ned på nytt. Til eleven svarer ja, regnes dokumentet som ulagret, og
 * lukking av fanen advarer. Beskjeden trekkes når det ikke lenger gjelder (bekreftet eller byttet).
 */
function offerDownloaded(name: string, left: UncomputedRow[]): SaveOutcome {
  setDownloadPending(true);
  inform(
    withUncomputed(left, () => t("save.downloadStarted", { name })),
    "info",
    {
      action: { label: () => t("save.downloadConfirm"), run: confirmDownload },
      second: { label: () => t("save.downloadAgain"), run: () => void save() },
      valid: () => downloadPending() && saveUnconfirmed(),
    },
  );
  return "unconfirmed";
}

/**
 * Webappen: nedlastingen etter en lagring er ikke bekreftet. Beskjeden kan være avløst av en annen,
 * så Fil-menyen tilbyr bekreftelsen så lenge dette er sant.
 */
export const downloadUnconfirmed = () => inWeb && downloadPending() && saveUnconfirmed() && !asking;

/** Eleven bekrefter at filen fra nedlastingen er lagret. */
export function confirmDownload() {
  setSaveUnconfirmed(false);
  inform(() => t("filemenu.saved", { name: documentState().name ?? t("document.untitled") }));
}

/** Webappen fikk ikke skrevet dokumentet til filen eleven valgte (`saveToFile` i `web/engine.ts`). */
const isWebWriteFailure = (reason: unknown) =>
  reason instanceof EngineFailure &&
  (reason.error.code === "file.webWriteFailed" || reason.error.code === "file.webWriteDenied");

/**
 * Utfallet av en lagring: `saved` er lagret (i webappen: filen er skrevet, eller brukeren har
 * bekreftet nedlastingen),
 * `unconfirmed` er en nedlasting brukeren svarte nei på (webappen), `failed` er avbrutt eller feilet.
 */
export type SaveOutcome = "saved" | "unconfirmed" | "failed";

/** Webappen: lagringen som pågår (dialog, skriving eller spørsmål om nedlastingen); en ny Ctrl+S får samme svar. */
let asking: Promise<SaveOutcome> | undefined;

/** `replacing`: lagringen kommer fra spørsmålet før Ny/Åpne (`CloseDialog`). */
export function saveDocument(saveAs = false, { replacing = false } = {}): Promise<SaveOutcome> {
  if (asking) return asking;
  const saving = runSave(saveAs, replacing);
  if (!inWeb) return saving;
  asking = saving;
  void saving.finally(() => (asking = undefined));
  return saving;
}

/** En lagring som ikke startet eller ble avbrutt: det som gjaldt før, gjelder. */
function restore(unconfirmed: boolean, pending: boolean) {
  setSaveUnconfirmed(unconfirmed);
  setDownloadPending(unconfirmed && pending);
}

async function runSave(saveAs: boolean, replacing: boolean): Promise<SaveOutcome> {
  // Webappen: fra lagringen starter, er dokumentet ulagret til filen er skrevet eller brukeren har
  // bekreftet nedlastingen (også om fanen lukkes mens kallet går). Startet den ikke, gjelder det
  // som gjaldt før.
  const before = untrack(saveUnconfirmed);
  const pendingBefore = untrack(downloadPending);
  if (inWeb) {
    setSaveUnconfirmed(true);
    setDownloadPending(false);
  }
  // Lagringsdialogen åpnes nå, ikke når køen kommer til lagringen: er motoren opptatt i mer enn
  // noen sekunder, har klikket mistet brukeraktiveringen (E36 (4)).
  if (inWeb) {
    const name = untrack(() => documentState().name) ?? t("document.untitled");
    pickBeforeQueue("save", { saveAs }, `${name}.setika`);
  }
  let done: boolean;
  let left: UncomputedRow[];
  try {
    // Det eleven alt har sendt med Enter, skal være med. Kvitteringen sier hvilke rader som ikke er
    // det, slik det står når dokumentet lagres.
    await rowsSettled();
    // Det eleven nettopp har skrevet (f.eks. i Python-panelet) skal være med i fila.
    await settleEdits();
    await flushView();
    left = uncomputedRows();
    ({ done } = await api.save(saveAs));
    await refresh();
  } catch (reason) {
    // Webappen fikk ikke skrevet til filen eleven valgte: motoren kan ha lagret (navnet er byttet),
    // men på disken er ingenting lagret, så dokumentet forblir ulagret.
    if (isWebWriteFailure(reason)) await refresh().catch(logError);
    else restore(before, pendingBefore);
    logError(reason);
    warnFailed("save.failed", reason);
    return "failed";
  } finally {
    forgetPick();
  }
  if (!done) {
    restore(before, pendingBefore);
    return "failed";
  }
  const name = documentState().name ?? t("document.untitled");
  if (inWeb && !webFileAccess()) {
    // Nedlastingen må eleven bekrefte. Før Ny/Åpne spørres det før dokumentet byttes ut; ellers
    // står spørsmålet som en beskjed som ikke stopper arbeidet (E36 (5)).
    if (!replacing) return offerDownloaded(name, left);
    if (!(await askDownloaded(name, true))) {
      setDownloadPending(true);
      return "unconfirmed";
    }
  }
  if (inWeb) setSaveUnconfirmed(false);
  // Kvittering: filnavnet øverst er lett å overse.
  const receipt = () => t("filemenu.saved", { name });
  // Før Ny og Åpne har spørsmålet alt sagt hvilke rader som ikke blir med.
  inform(replacing ? receipt : withUncomputed(left, receipt));
  return "saved";
}

/** Lagre; `true` når dokumentet er lagret (i webappen: når filen er skrevet eller nedlastingen bekreftet). */
export const save = async (saveAs = false) => (await saveDocument(saveAs)) === "saved";

/**
 * Webappen, fra varselet ved lukking: last ned en egen kopi. Filen dokumentet hører til, røres ikke,
 * og dokumentet regnes fortsatt som ulagret.
 */
export async function downloadDocument() {
  try {
    await rowsSettled();
    await settleEdits();
    await flushView();
    const left = uncomputedRows();
    const name = await downloadCopy();
    if (name) inform(withUncomputed(left, () => t("web.close.downloaded", { name })));
  } catch (reason) {
    logError(reason);
    warnFailed("save.failed", reason);
  }
}

/**
 * Eleven har valgt å laste siden på nytt likevel; `beforeunload` spør da ikke (T31). Unntaket
 * gjelder én gang: `beforeunload` bruker det opp, og det oppheves om omlastingen ikke startet.
 */
let reloadChosen = false;

/**
 * Webappen, fra varselet ved lukking (`CloseOfferDialog`): last siden på nytt likevel. Det eleven
 * har skrevet, sendes, og en kopi tas og skrives i nettleseren før omlastingen, så den henter fram
 * alt (`web/persist.ts`). Kan ikke kopien stoles på, blir siden stående med en melding. Dokumentet
 * er fortsatt ikke lagret som fil, og angrehistorikken er borte.
 */
export async function reloadAnyway() {
  try {
    await settleEdits();
    await flushView();
    if (!(await copyBeforeReload())) return void warnUser(() => t("web.close.reloadFailed"));
  } catch (reason) {
    logError(reason);
    return void warnUser(() => t("web.close.reloadFailed"));
  }
  reloadChosen = true;
  location.reload();
  // Nettleseren sender `beforeunload` mens omlastingen starter; kom den ikke, gjelder unntaket ikke.
  setTimeout(() => (reloadChosen = false), 0);
}

/** Så lenge får det halvskrevne på seg når grensesnittet har stoppet; da kan en kø vente for alltid. */
const SETTLE_AFTER_CRASH_MS = 3000;

/**
 * Last siden på nytt etter at grensesnittet stoppet (`shared/crash.ts`). I appen har motoren
 * dokumentet. I webappen må kopien være skrevet først; `false` når den ikke kan stoles på, og da er
 * dokumentet lastet ned i stedet, og siden står. Bruker ikke Solid: varsler vises ikke lenger.
 */
export async function reloadStopped(): Promise<boolean> {
  await Promise.race([
    settleEdits().catch(logError),
    new Promise((done) => setTimeout(done, SETTLE_AFTER_CRASH_MS)),
  ]);
  if (inWeb && !inTao && !(await copyBeforeReload().catch(() => false))) {
    await downloadCopy();
    return false;
  }
  reloadChosen = true;
  location.reload();
  setTimeout(() => (reloadChosen = false), 0);
  return true;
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
    await rowsSettled();
    // Kan en endring ha kommet etter at tilstanden ble lest (en lagring som pågikk, svarte
    // `dirty: false`), viser den siste hentingen det: spør da heller én gang for mye (Codex F1).
    return engine.dirty || untrack(documentDirty);
  })
    .then(async (dirty) => {
      if (dirty || uncomputedRows().length > 0) setWaiting({ run, rowsOnly: !dirty });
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
 * gang, skjer det i vinduet som er åpent. Er fila alt åpen, sies det bare fra.
 */
export function openLaunched() {
  if (launchHolds.size > 0) return;
  launchedFile()
    .then((waiting) => {
      // Vinduet er hentet fram (`arrived`); eleven får vite hvorfor ingenting annet skjer (#121).
      if (waiting === "alreadyOpen") inform(() => t("file.alreadyOpen"));
      else if (waiting === "none") return;
      else if (!examRules().readFiles) inform(() => t("exam.noOpen"));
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
export const [closeOffer, setCloseOffer] = createSignal<Pick<Waiting, "rowsOnly">>();

// Lukker brukeren fanen i webappen mens noe kan gå tapt, spør nettleseren først (siden kan ikke vise
// egen tekst). Det leses med en gang: motorens svar på siste kall, kall og sendinger underveis,
// utkast som ikke er sendt, og en nedlasting som ikke er bekreftet. Velger eleven å bli, kjører
// tidtakeren etterpå (nettleseren holder siden mens spørsmålet står) og tilbyr nedlasting; velger
// hen å lukke, er siden borte. Lukkes fanen, slettes kopien i nettleseren (`web/persist.ts`).
// Har eleven lastet ned dokumentet slik det er nå («Last ned dokumentet»), går ingenting tapt, og
// siden lukkes eller lastes på nytt uten spørsmål til neste endring (T31). Dokumentet er likevel ulagret.
// Velger eleven «Last inn siden på nytt» i appens dialog, er kopien skrevet, og siden spør ikke (`reloadAnyway`).
// I en prøve i TAO har prøven tilstanden (`web/tao.ts`): nettleseren spør bare mens noe eleven har
// gjort, ikke er hentet av prøven ennå (eller kontakten mangler). Nedlasting tilbys ikke der.
if (inWeb && inTao) {
  window.addEventListener("beforeunload", (event) => {
    if (hasUnsentEdits() || taoUnsaved()) event.preventDefault();
  });
}
if (inWeb && !inTao) {
  window.addEventListener("beforeunload", (event) => {
    if (reloadChosen) return void (reloadChosen = false);
    if (!(webUnsaved() || hasUnsentEdits() || untrack(documentDirty))) return;
    if (!hasUnsentEdits() && webDownloaded()) return;
    event.preventDefault();
    if (!event.isTrusted) return;
    setTimeout(() => {
      const unsaved = webUnsaved() || untrack(documentDirty);
      setCloseOffer({ rowsOnly: !unsaved && uncomputedRows().length > 0 });
    }, 0);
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
    if (untrack(waiting) || untrack(downloadQuestion)) return;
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
