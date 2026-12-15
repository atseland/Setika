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
  execFileSync(
    "osascript",
    [
      "-e",
      `tell application "System Events" to set frontmost of (first process whose unix id is ${Number(pid)}) to true`,
    ],
    { timeout: 15_000, stdio: "ignore" },
  );
}

/**
 * Start skjermleseren og gi den. Feiler med en tydelig melding om tilgangene mangler. VoiceOver
 * snakker høyt mens den går.
 */
export async function startScreenReader() {
  try {
    await screenReader.start({ capture: false, restoreUserScreenReader: true, timeout: 15_000 });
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
 * Vent til en setning som matcher `pattern` er sagt (VoiceOver snakker etter en liten stund), og gi
 * den. Sjekker teksten som ble sagt, ikke stemmen. Feilen viser de siste setningene.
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
  throw new Error(
    `VoiceOver sa ikke ${what} innen ${timeout} ms. Sist sagt:\n  ${log.slice(-12).join("\n  ") || "(ingenting)"}`,
  );
}

/** Tøm loggen og gjør noe, så `heard` bare ser det som ble sagt etterpå. */
export async function afterClearing(sr, action) {
  await sr.clearSpokenPhraseLog();
  return action();
}

/** Alt som er sagt siden sist tømming, som én tekst (til meldinger og «sa ikke»-sjekker). */
export async function saidSoFar(sr) {
  return (await phrases(sr)).join(" | ");
}

export { sleep };
