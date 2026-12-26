// Skjermleseren i testene: en liten egen modul rundt VoiceOver på macOS, uten Guidepup.
//
// Den gjør bare tre ting: starter VoiceOver (`open -a`), leser det VoiceOver sa sist («last phrase» i
// VoiceOver sin AppleScript-ordbok) fortløpende og fører en logg over endringene, og avslutter
// VoiceOver igjen (AppleScript, så signal på PID). Den rører bare VoiceOver-prosessen den selv startet,
// og den eneste innstillingen den skriver er velkomstskjermnøkkelen, som settes tilbake (se tilstand.mjs). Handlingene (fokus, tastetrykk)
// gjøres av WebDriver (se app.mjs); VoiceOver leser det som skjer, og testen sjekker teksten.
//
// NVDA i Windows-VM-en trenger en egen modul med samme grensesnitt: `startVoiceOver()` → `{ pid,
// clear(), heard(), log(), itemText(), stop() }`.
import { execFile, execFileSync, spawn } from "node:child_process";
import { createInterface } from "node:readline";
import { promisify } from "node:util";
import { accessMessage } from "./forhandssjekk.mjs";
import { holdsLock } from "./laas.mjs";
import { alive, sleep, startTime, stopVoiceOverPid, voiceOverPids } from "./prosess.mjs";
import { disableSplash, readSplash, restoreAndClear, writeRecord } from "./tilstand.mjs";

const run = promisify(execFile);
const VOICEOVER_APP = "/System/Library/CoreServices/VoiceOver.app";

const lastPhraseScript =
  'tell application "VoiceOver"\nwith transaction\nreturn content of last phrase\nend transaction\nend tell';
// Lesingen i `startPolling`: én JXA-prosess som spør VoiceOver hele tiden og skriver hver ny setning
// som en JSON-linje. Et nytt `osascript` per lesing tok 50–100 ms, og VoiceOver erstatter en setning
// raskere enn det (navnet på feltet med «collapsed», #170), så setninger gikk tapt. Den spør aldri en
// VoiceOver som ikke kjører (det ville startet den), og stopper når VoiceOver er borte.
const pollScript = `
ObjC.import("Foundation");
const out = $.NSFileHandle.fileHandleWithStandardOutput;
const write = (o) => out.writeData($(JSON.stringify(o) + "\\n").dataUsingEncoding($.NSUTF8StringEncoding));
const vo = Application("VoiceOver");
let last = null;
while (vo.running()) {
  let text;
  try {
    text = vo.lastPhrase.content();
  } catch (e) {
    if (e.errorNumber !== -1728) write({ error: String(e) });
    text = "";
  }
  if (text !== last) {
    last = text;
    write({ text });
  }
  delay(0.1);
}
`;
const itemTextScript =
  'tell application "VoiceOver"\nwith transaction\nreturn text under cursor of vo cursor\nend transaction\nend tell';

/** Legger forklaringen om tilganger bak feilen når den ser ut som manglende tilgang. */
function explain(error, step) {
  const text = `${error?.message ?? error} ${error?.stderr ?? ""}`;
  const timedOut = error?.killed === true || error?.signal === "SIGTERM";
  const access =
    timedOut ||
    /not allowed|not authorized|assistive|-1743|-25211|-1719|-600\b|isn.t running|AppleScript|System Events/i.test(
      text,
    );
  const wrapped = new Error(
    `${step} feilet: ${String(error?.stderr || error?.message || error).trim()}${
      timedOut
        ? "\n\nVoiceOver svarte ikke på AppleScript. Trolig venter macOS på at du svarer på spørsmålet «… vil styre VoiceOver» (Automatisering): trykk Tillat, eller slå det på under Systeminnstillinger → Personvern og sikkerhet → Automatisering."
        : ""
    }${access ? `\n\n${accessMessage()}` : ""}`,
    { cause: error },
  );
  return wrapped;
}

/**
 * Det VoiceOver sier om systemet, ikke om appen: et vindu som dukker opp (et varsel, en dialog fra et
 * annet program) og tar VoiceOver-markøren (#170). Slike setninger teller ikke som lest.
 */
const SYSTEM_PHRASE = /^system has new window$/i;

/** PID-en til programmet som er fremst nå, eller `undefined` når System Events ikke svarer. */
function frontPid() {
  try {
    const out = execFileSync(
      "osascript",
      [
        "-e",
        'tell application "System Events" to unix id of first process whose frontmost is true',
      ],
      { timeout: 10_000, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] },
    );
    return Number(out.trim());
  } catch {
    return undefined;
  }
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

class VoiceOver {
  constructor(pid, record) {
    this.pid = pid;
    this.record = record;
    this.running = true;
    this.entries = [];
    this.last = "";
    this.lastError = null;
    this.loop = null;
    this.onSignal = null;
  }

  /** Én lesing av det VoiceOver sa sist. Spør aldri en VoiceOver som ikke kjører (AppleScript ville startet den). */
  async read(script, timeout = 5000) {
    if (!alive(this.pid)) throw new Error("VoiceOver kjører ikke lenger");
    try {
      const { stdout } = await run("osascript", ["-e", script], { timeout });
      return stdout.replace(/\r?\n$/, "");
    } catch (error) {
      // -1728: VoiceOver har ikke sagt noe ennå, så «last phrase» finnes ikke. Det er ikke en feil.
      if (script === lastPhraseScript && /\(-1728\)/.test(String(error?.stderr))) return "";
      throw error;
    }
  }

  /** Første lesing, med gjentakelse mens VoiceOver starter. Avslører manglende AppleScript-styring. */
  async first(timeout = 60_000) {
    const deadline = Date.now() + timeout;
    for (;;) {
      try {
        // Første kall kan bli stående til brukeren svarer på macOS-spørsmålet om Automatisering (VoiceOver
        // svarer ikke på AppleScript før det er besvart), så det får lang tid.
        this.last = await this.read(lastPhraseScript, 45_000);
        return;
      } catch (error) {
        if (Date.now() > deadline || !alive(this.pid)) {
          throw explain(error, "Første lesing fra VoiceOver");
        }
        await sleep(500);
      }
    }
  }

  startPolling() {
    const reader = spawn("osascript", ["-l", "JavaScript", "-e", pollScript], {
      stdio: ["ignore", "pipe", "pipe"],
    });
    this.reader = reader;
    createInterface({ input: reader.stdout }).on("line", (line) => {
      const message = JSON.parse(line);
      if (message.error !== undefined) {
        this.lastError = message.error;
        return;
      }
      this.lastError = null;
      if (message.text !== this.last) {
        this.last = message.text;
        if (message.text) this.entries.push({ at: Date.now(), text: message.text });
      }
    });
    reader.stderr.on("data", (data) => {
      this.lastError = String(data).trim();
    });
    this.loop = new Promise((resolve) => reader.on("exit", resolve)).then(() => {
      if (this.running) this.lastError = "VoiceOver-lesingen stoppet";
    });
  }

  /**
   * Tøm loggen. Kall den før hver handling som skal høres (F5), så en gammel setning ikke kan telle
   * som svar. Den siste setningen VoiceOver sa regnes som sett: sier VoiceOver nøyaktig det samme én
   * gang til etter tømmingen, ser testen ingen endring og feiler (heller enn å passere på gammel tekst).
   */
  clear() {
    this.entries = [];
  }

  /** Det som er sagt siden `clear()`, uten VoiceOvers meldinger om systemet. */
  log() {
    return this.entries.map((entry) => entry.text).filter((text) => !SYSTEM_PHRASE.test(text));
  }

  /**
   * Tok et annet vindu VoiceOver siden `clear()`? Da meldte VoiceOver et nytt systemvindu, eller
   * programmet med `pid` er ikke fremst lenger, og det appen sa, nådde ikke VoiceOver (#170).
   */
  interrupted(pid) {
    if (this.entries.some((entry) => SYSTEM_PHRASE.test(entry.text))) return true;
    const front = frontPid();
    return front !== undefined && front !== Number(pid);
  }

  async itemText() {
    try {
      return await this.read(itemTextScript);
    } catch (error) {
      return `(utilgjengelig: ${String(error?.message ?? error)})`;
    }
  }

  /**
   * Vent til en setning som matcher `pattern` er sagt etter siste `clear()`, og gi den. Sjekker teksten,
   * ikke stemmen. Feilen skiller: loggen er tom (VoiceOver når ikke innholdet, eller lesingen feiler),
   * eller den har annen tekst (feil tekst eller feil sted).
   */
  async heard(pattern, { timeout = 15_000, what = String(pattern) } = {}) {
    const deadline = Date.now() + timeout;
    do {
      const hit = this.log().find((text) => pattern.test(text));
      if (hit) return hit;
      await sleep(100);
    } while (Date.now() < deadline);
    const log = this.entries.map((entry) => entry.text);
    throw new Error(
      `VoiceOver sa ikke ${what} innen ${timeout} ms.\n  Sagt siden forrige tømming (${log.length}):\n    ${
        log.slice(-8).join("\n    ") || "(ingenting)"
      }\n  Siste setning VoiceOver sa: ${JSON.stringify(this.last)}\n  Teksten under VoiceOver-markøren: ${JSON.stringify(
        await this.itemText(),
      )}\n  Siste lesefeil: ${this.lastError ?? "(ingen)"}`,
    );
  }

  /** Avslutt VoiceOver (bare vår egen prosess) og fjern PID-filen. Kan kalles flere ganger. Kaster hvis den ikke gikk av. */
  async stop() {
    this.running = false;
    // Lesingen er vår egen barneprosess (PID-en står i `reader`).
    if (this.reader?.exitCode === null) this.reader.kill();
    await this.loop?.catch(() => {});
    this.loop = null;
    if (!stopVoiceOverPid(this.pid)) {
      throw new Error(`VoiceOver (pid ${this.pid}) lot seg ikke avslutte.`);
    }
    restoreAndClear(this.record);
    for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) process.off(signal, this.onSignal);
    process.off("exit", this.onExit);
  }
}

/**
 * Start VoiceOver og gi tilbake lesing og styring. Krever låsen fra `start.sh`, og at VoiceOver ikke
 * allerede kjører (den som kjører er brukerens egen, og den skal ikke avsluttes av testen).
 */
export async function startVoiceOver() {
  if (!holdsLock()) {
    throw new Error(
      "Skjermlesertesten må startes med `pnpm -C ui a11y:voiceover` (den tar låsen som hindrer at to kjøringer styrer VoiceOver samtidig).",
    );
  }
  if (voiceOverPids().length > 0) {
    throw new Error(
      "VoiceOver kjører allerede. Slå den av med ⌘F5 og kjør på nytt; testen starter og stopper sin egen.",
    );
  }
  // Velkomstskjermen må av mens VoiceOver kjører, ellers avslutter VoiceOver etter ca. 10 sekunder.
  // Gammel verdi noteres først, og `rydd.mjs` setter den tilbake om vi dør underveis.
  const record = { pid: null, startTime: null, splash: readSplash() };
  disableSplash(record);
  let pid;
  try {
    execFileSync("open", ["-a", VOICEOVER_APP], { timeout: 15_000 });
    for (let waited = 0; !pid && waited < 20_000; waited += 250) {
      pid = voiceOverPids()[0];
      if (!pid) await sleep(250);
    }
    if (!pid) throw new Error("VoiceOver startet ikke innen 20 sekunder.");
  } catch (error) {
    restoreAndClear(record);
    throw error;
  }
  // PID og starttidspunkt noteres så `rydd.mjs` kan stoppe akkurat denne prosessen om testen krasjer.
  record.pid = pid;
  record.startTime = startTime(pid);
  writeRecord(record);
  const sr = new VoiceOver(pid, record);
  // Synkron nedstenging på exit og signaler, så VoiceOver ikke blir stående når testen dør (F8).
  sr.onExit = () => {
    try {
      stopVoiceOverPid(pid);
      if (!alive(pid)) restoreAndClear(record);
    } catch {
      // `rydd.mjs` tar resten.
    }
  };
  sr.onSignal = (signal) => {
    sr.onExit();
    process.exit(128 + (signal === "SIGINT" ? 2 : signal === "SIGHUP" ? 1 : 15));
  };
  process.once("exit", sr.onExit);
  for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) process.once(signal, sr.onSignal);
  try {
    await sr.first();
  } catch (error) {
    await sr.stop().catch(() => {});
    throw error;
  }
  sr.startPolling();
  return sr;
}

export { sleep };
