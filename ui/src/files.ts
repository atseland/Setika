// Dokumentkommandoene: nytt, åpne og lagre, med spørsmål om ulagrede endringer.
import type { MenuAction } from "./generated/contract";
import { createSignal } from "solid-js";
import { api } from "./api";
import { showAppNotices } from "./appdata";
import { dialogCommand, type AppDialog } from "./commands";
import { flushEdits, hasUnsentEdits, settleEdits, whileLeaving } from "./documentScope";
import { examRules } from "./exam";
import { t } from "./i18n";
import { setTool } from "./layout";
import { flushView, holdView, loadView } from "./prefs";
import { documentState, fail, followTasks, holdDrawing, pauseAll, refresh } from "./state";
import { inform, warnUser } from "./toast";
import {
  EngineFailure,
  inWeb,
  launchedFile,
  logError,
  openLaunchedFile,
  reasonText,
  webUnsaved,
} from "./transport";

/** Handlingen som venter på at brukeren tar stilling til ulagrede endringer. */
export const [waiting, setWaiting] = createSignal<() => Promise<void>>();

/**
 * Webappen: lagring er en nedlasting, og siden får ikke vite om filen ble lagret. Fra nedlastingen
 * før Ny/Åpne starter (`CloseDialog`) til brukeren svarer ja på at filen ble lagret, regnes
 * dokumentet som ulagret her, selv om motoren regner det som lagret: svarer brukeren nei, eller
 * lukker fanen mens spørsmålet står åpent, varsles det. Bare et ja eller et faktisk dokumentbytte
 * (`replacing`) fjerner det; et oppgavebytte, en vanlig lagring eller en ny motor gjør det ikke.
 */
let downloadUnconfirmed = false;
export const setDownloadUnconfirmed = (unconfirmed: boolean) =>
  void (downloadUnconfirmed = unconfirmed);
export const isDownloadUnconfirmed = () => downloadUnconfirmed;

/** Brukerens svar når fila er endret på disk siden den ble åpnet eller lagret. */
type ChangedChoice = "copy" | "overwrite" | "cancel";

/** Spørsmålet «Filen er endret» står åpent når dette er satt; kallet svarer og lukker det. */
export const [changedAnswer, setChangedAnswer] = createSignal<(choice: ChangedChoice) => void>();

/** Motorens feilkode når lagring ville skrevet over en fil som er endret (`CHANGED_ON_DISK`). */
const isChangedOnDisk = (reason: unknown) =>
  reason instanceof EngineFailure && reason.error.code === "file.changedOnDisk";
export { isChangedOnDisk };

const askChanged = () =>
  new Promise<ChangedChoice>((resolve) =>
    setChangedAnswer(() => (choice: ChangedChoice) => {
      setChangedAnswer(undefined);
      resolve(choice);
    }),
  );

/** Spør hva som skal skje med en fil som er endret på disk, og gjør det. `true` hvis dokumentet ble lagret. */
export async function resolveChangedOnDisk(): Promise<boolean> {
  const choice = await askChanged();
  if (choice === "copy") return save(true);
  if (choice === "overwrite") return save(false, true);
  return false;
}

export async function save(saveAs = false, overwrite = false): Promise<boolean> {
  try {
    // Det eleven nettopp har skrevet (f.eks. i Python-panelet) skal være med i fila.
    await settleEdits();
    await flushView();
    const { done } = await api.save(saveAs, overwrite);
    await refresh();
    // Kvittering: filnavnet øverst er lett å overse.
    if (done) {
      const name = documentState().name ?? "";
      inform(() => t("filemenu.saved", { name }));
    }
    return done;
  } catch (reason) {
    // Ingenting er skrevet; brukeren velger kopi, overskriving eller avbryt.
    if (isChangedOnDisk(reason)) return resolveChangedOnDisk();
    logError(reason);
    warnUser(() => t("save.failed", { reason: reasonText(reason) }));
    return false;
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
        if ((result as { done?: boolean } | undefined)?.done !== false) downloadUnconfirmed = false;
        setTool("move");
      } catch (reason) {
        logError(reason);
        warnUser(() => t("open.failed", { reason: reasonText(reason) }));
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
    return engine.dirty || documentState().dirty || downloadUnconfirmed;
  })
    .then(async (dirty) => {
      if (dirty) setWaiting(() => run);
      else await run();
    })
    .catch((reason) => {
      logError(reason);
      warnUser(() => t("open.failed", { reason: reasonText(reason) }));
    });
}

export const newDocument = () => replacing(api.newDocument);
export const openDocument = (path: string | null = null) => {
  if (!examRules().readFiles) inform(() => t("exam.noOpen"));
  else replacing(() => api.open(path));
};

/** Til spørsmålet om sikkerhetskopien er besvart, venter en fil systemet ga: `open` fjerner kopien. */
let launchHeld = true;

/**
 * Åpne fila systemet ba appen åpne (dobbeltklikk, «Åpne med», se `src-tauri/src/launch.rs`), som
 * Åpne: samme eksamensregel, spørsmål om ulagrede endringer og `open` i motoren. Er appen alt i
 * gang, skjer det i vinduet som er åpent.
 */
export function openLaunched() {
  if (launchHeld) return;
  launchedFile()
    .then((waiting) => {
      if (!waiting) return;
      if (!examRules().readFiles) inform(() => t("exam.noOpen"));
      else replacing(openLaunchedFile);
    })
    .catch(logError);
}

/** Spørsmålet om sikkerhetskopien er besvart, eller det fantes ingen: en fil fra systemet kan åpnes. */
export function releaseLaunched() {
  launchHeld = false;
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

// Lukker brukeren fanen i webappen mens noe kan gå tapt, spør nettleseren først (siden kan ikke vise
// egen tekst). Det leses med en gang: motorens svar på siste kall, kall og sendinger underveis,
// utkast som ikke er sendt, og en nedlasting som ikke er bekreftet.
if (inWeb) {
  window.addEventListener("beforeunload", (event) => {
    if (webUnsaved() || hasUnsentEdits() || documentState().dirty || downloadUnconfirmed)
      event.preventDefault();
  });
}

/** Nylig brukte filer. Webappen har ingen: filene den åpnet, kan ikke åpnes igjen uten velgeren. */
export const recentFiles = () =>
  inWeb ? Promise.resolve([]) : api.recentFiles().catch((reason) => (fail(reason), []));
