// Skjermleseren i testene: Guidepup rundt VoiceOver (macOS). Testene bruker bare grensesnittet som
// VoiceOver og NVDA har felles i Guidepup (`start`, `stop`, `press`, `type`, `spokenPhraseLog`,
// `clearSpokenPhraseLog`), så NVDA i Windows-VM-en kan settes inn her uten å skrive om flytene.
import { execFileSync } from "node:child_process";
import { screenReader } from "@guidepup/guidepup";
import { accessMessage } from "./forhandssjekk.mjs";

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** Legger en forklaring foran feilen når den ser ut som manglende tilgang til VoiceOver. */
function explain(error, step) {
  const chain = [];
  for (let e = error; e && chain.length < 6; e = e.cause)
    chain.push(`${e.code ?? ""} ${e.message ?? e}`);
  const text = chain.join(" ");
  const access =
    /EPERM|Failed to mount Guidepup preferences|not allowed|not authorized|assistive|-1743|-25211|-1719|not running|cannot be started|applescript|osascript|System Events/i.test(
      text,
    );
  const wrapped = new Error(
    `${step} feilet: ${error?.message ?? error}${error?.cause ? ` (${error.cause.message ?? error.cause})` : ""}${
      access ? `\n\n${accessMessage()}` : ""
    }`,
    { cause: error },
  );
  wrapped.stack = error?.stack ?? wrapped.stack;
  return wrapped;
}

/** Gjør programmet med denne pid-en til det fremste, så VoiceOver og tastene går dit. */
export function bringToFront(pid) {
  try {
    execFileSync(
      "osascript",
      [
        "-e",
        `tell application "System Events" to set frontmost of (first process whose unix id is ${Number(pid)}) to true`,
      ],
      { timeout: 15_000, stdio: "ignore" },
    );
  } catch (error) {
    throw explain(error, "Å gjøre appen til det fremste vinduet");
  }
}

/**
 * Start skjermleseren og gi den. Feiler med en tydelig melding om tilgangene mangler. VoiceOver
 * snakker høyt mens den går.
 */
export async function startScreenReader() {
  try {
    // `capture: true`: hver kommando (og `capture(...)`) venter til VoiceOver har sagt ferdig og legger
    // det som ble sagt i `spokenPhraseLog`. Uten det blir loggen tom. Guidepup logger bare det som
    // sies under en kommando, så handlinger som går utenom Guidepup (WebDriver) pakkes i `speakDuring`.
    await screenReader.start({ capture: true, restoreUserScreenReader: true, timeout: 15_000 });
  } catch (error) {
    // Start feilet midtveis; la Guidepup rydde (stopp er harmløst når den ikke kjører).
    await screenReader.stop().catch(() => {});
    throw explain(error, "Start av skjermleseren");
  }
  try {
    // Første kommando mot VoiceOver: avslører manglende AppleScript-styring og Automatisering.
    await screenReader.clearSpokenPhraseLog();
    await screenReader.lastSpokenPhrase();
  } catch (error) {
    await screenReader.stop().catch(() => {});
    throw explain(error, "Første kommando til VoiceOver");
  }
  return screenReader;
}

/** Stopp skjermleseren; kan kalles flere ganger og feiler aldri. */
export async function stopScreenReader() {
  try {
    await screenReader.stop();
  } catch {
    // Allerede stoppet.
  }
}

const phrases = async (sr) => (await sr.spokenPhraseLog()).map((p) => String(p));

/**
 * Gjør noe utenom Guidepup (f.eks. gi et felt fokus med WebDriver), og legg det VoiceOver sier mens
 * det skjer og til det er ferdig, i loggen. Loggen tømmes først. Guidepup fyller ellers bare loggen
 * under sine egne kommandoer (`press`, `type`, `next` …).
 */
export async function speakDuring(sr, action) {
  await sr.clearSpokenPhraseLog();
  const { result } = await sr.capture(async () => action());
  return result;
}

/**
 * Vent til en setning som matcher `pattern` er sagt (VoiceOver snakker etter en liten stund), og gi
 * den. Sjekker teksten som ble sagt, ikke stemmen. Feilen skiller tre tilfeller: loggen er tom
 * (VoiceOver når ikke innholdet, eller Guidepup fanger ikke), loggen har annen tekst (feil tekst
 * eller feil sted), eller `itemText` viser hvor VoiceOver-markøren står.
 */
export async function heard(sr, pattern, { timeout = 15_000, what = String(pattern) } = {}) {
  const deadline = Date.now() + timeout;
  let log = [];
  do {
    log = await phrases(sr);
    const hit = log.find((p) => pattern.test(p));
    if (hit) return hit;
    await sleep(250);
  } while (Date.now() < deadline);
  const item = await sr.itemText().catch(() => "(utilgjengelig)");
  throw new Error(
    `VoiceOver sa ikke ${what} innen ${timeout} ms.\n  Sist sagt (${log.length} oppføringer):\n    ${
      log.slice(-8).join("\n    ") || "(ingenting: loggen er tom)"
    }\n  Siste lesing (lastSpokenPhrase): ${JSON.stringify(await sr.lastSpokenPhrase().catch(() => ""))}\n  Teksten under VoiceOver-markøren (itemText): ${JSON.stringify(item)}`,
  );
}

export { sleep };
