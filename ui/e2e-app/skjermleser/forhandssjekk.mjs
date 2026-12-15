// Forhåndssjekk for skjermlesertestene (`pnpm -C ui a11y:voiceover`). Kjøres før appen bygges, så en
// maskin uten tilgangene stopper med en tydelig melding i stedet for etter et langt bygg.
//
// Sjekker det som kan sjekkes uten å starte VoiceOver:
//   1. macOS (NVDA i Windows-VM-en er ikke koblet til ennå).
//   2. VoiceOver-profilen til Guidepup er hentet (bare nedlasting fra GitHub; endrer ikke maskinen).
//   3. Programmet som kjører testen har tilgangen Tilgjengelighet.
//   4. VoiceOver har kjørt én gang på maskinen (Guidepup trenger filen com.apple.VoiceOver4.local.plist).
//      Mangler den, startes og stoppes VoiceOver én gang her, slik `guidepup setup` gjør det.
// «Tillat at VoiceOver styres med AppleScript» kan ikke leses sikkert utenfra på nyere macOS, så den
// prøves på ekte i `skjermleser.mjs` (første kommando til VoiceOver), og feilen forklares der.
import { execFileSync } from "node:child_process";
import { existsSync, symlinkSync, unlinkSync } from "node:fs";
import { homedir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const ui = path.resolve(here, "../..");

/** Programmet som eier prosesstreet vårt: det ytterste `.app` over node, ellers det ytterste programmet. */
export function responsibleProgram() {
  let pid = process.ppid;
  let found = null;
  for (let i = 0; i < 30 && pid > 1; i++) {
    let line;
    try {
      line = execFileSync("ps", ["-o", "ppid=,comm=", "-p", String(pid)], { encoding: "utf8" });
    } catch {
      break;
    }
    const m = line.trim().match(/^(\d+)\s+(.*)$/);
    if (!m) break;
    const command = m[2];
    const app = command.match(/^(.*?\.app)\//);
    if (app) found = app[1];
    else found ??= command;
    pid = Number(m[1]);
  }
  return found ?? "programmet som starter testen (terminalen eller T3 Code)";
}

/** Har prosessen vår (via ansvarlig program) tilgangen Tilgjengelighet? */
function accessibilityTrusted() {
  try {
    const out = execFileSync(
      "osascript",
      ["-l", "JavaScript", "-e", 'ObjC.import("ApplicationServices"); $.AXIsProcessTrusted()'],
      { encoding: "utf8", timeout: 10_000 },
    );
    return out.trim() === "true";
  } catch {
    return false;
  }
}

/** Henter VoiceOver-profilen til Guidepup hvis den mangler. Bare nedlasting; sjekksum kontrolleres. */
function ensurePreferences() {
  const guidepup = path.join(ui, "node_modules/@guidepup/setup/bin/guidepup");
  if (!existsSync(guidepup)) {
    return "Guidepup er ikke installert. Kjør `pnpm -C ui install`.";
  }
  try {
    execFileSync(process.execPath, [guidepup, "install", "voiceover"], {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "pipe"],
      timeout: 300_000,
    });
  } catch (error) {
    return `Fikk ikke hentet VoiceOver-profilen til Guidepup (trenger nett mot github.com): ${error.message}`;
  }
  return null;
}

/** Kan programmet vårt skrive i VoiceOver sin gruppemappe? Det er der Guidepup lager lenkene sine. */
function groupContainerWritable() {
  const dir = path.join(
    homedir(),
    "Library/Group Containers/group.com.apple.VoiceOver/Library/Preferences",
  );
  const link = path.join(dir, `.skolecas-probe-${process.pid}`);
  try {
    symlinkSync("/nonexistent", link);
    unlinkSync(link);
    return true;
  } catch (error) {
    // Mappa finnes ikke før VoiceOver har kjørt; det tar `ensureLocalPreferences`.
    return error?.code === "ENOENT";
  }
}

const voiceOverPids = () => {
  try {
    return execFileSync("pgrep", ["-f", "VoiceOver.app/Contents/MacOS/VoiceOver"], {
      encoding: "utf8",
    })
      .split("\n")
      .filter(Boolean)
      .map(Number);
  } catch {
    return [];
  }
};
const sleepSync = (ms) => execFileSync("sleep", [String(ms / 1000)]);

/**
 * Sørger for at VoiceOver har laget sin lokale innstillingsfil. Uten den får ikke Guidepup montert
 * profilen sin. Starter VoiceOver (den snakker et øyeblikk) og stopper den igjen.
 */
function ensureLocalPreferences() {
  const plist = path.join(
    homedir(),
    "Library/Group Containers/group.com.apple.VoiceOver/Library/Preferences/com.apple.VoiceOver4.local.plist",
  );
  if (existsSync(plist)) return null;
  console.log(
    "forhåndssjekk: VoiceOver har ikke kjørt på denne Macen; starter den én gang for å lage innstillingsfilen.",
  );
  // Uten velkomstskjermen (som guidepup setup også slår av), så den ikke stjeler tastaturet.
  execFileSync("defaults", [
    "write",
    "com.apple.VoiceOverTraining",
    "doNotShowSplashScreen",
    "-bool",
    "true",
  ]);
  try {
    execFileSync("open", ["-a", "/System/Library/CoreServices/VoiceOver.app"], { timeout: 10_000 });
    for (let i = 0; i < 40 && !existsSync(plist); i++) sleepSync(500);
  } finally {
    stopVoiceOver();
  }
  return existsSync(plist)
    ? null
    : "VoiceOver lagde ikke innstillingsfilen. Slå på VoiceOver med ⌘F5, vent noen sekunder, slå den av med ⌘F5 og kjør på nytt.";
}

/** Stopper VoiceOver på PID (⌘F5 først, så SIGTERM). */
function stopVoiceOver() {
  if (voiceOverPids().length === 0) return;
  try {
    execFileSync(
      "osascript",
      ["-e", 'tell application "System Events" to key code 96 using {command down}'],
      {
        timeout: 10_000,
        stdio: "ignore",
      },
    );
  } catch {
    // Prøver SIGTERM under.
  }
  for (let i = 0; i < 10 && voiceOverPids().length > 0; i++) sleepSync(500);
  for (const pid of voiceOverPids()) process.kill(pid, "SIGTERM");
  for (let i = 0; i < 10 && voiceOverPids().length > 0; i++) sleepSync(500);
}

/** Teksten brukeren får når en tilgang mangler. Samme tekst brukes av `skjermleser.mjs`. */
export function accessMessage(program = responsibleProgram()) {
  return [
    "Skjermlesertesten kan ikke styre VoiceOver ennå. Slå på dette (én gang):",
    "",
    "  1. VoiceOver-verktøyet (VoiceOver Utility): åpne det med Spotlight, velg «Generelt» og kryss av for",
    "     «Tillat at VoiceOver styres med AppleScript» (engelsk: «Allow VoiceOver to be controlled with",
    "     AppleScript»). Macen ber om administratorpassord.",
    `  2. Systeminnstillinger → Personvern og sikkerhet → Tilgjengelighet: slå på ${program}`,
    "     (programmet som kjører testen; legg det til med + hvis det ikke står der).",
    `  3. Bare hvis forhåndssjekken melder EPERM: Systeminnstillinger → Personvern og sikkerhet → Full diskilgang`,
    `     (Full Disk Access): slå på ${program}. Guidepup skriver i`,
    "     ~/Library/Group Containers/group.com.apple.VoiceOver, og macOS nekter andre programmer det (EPERM).",
    "     Full diskilgang gir alt som kjører i programmet lesetilgang til hele disken; et alternativ er å",
    "     kjøre `pnpm -C ui a11y:voiceover` fra Terminal.app og gi tilgangene til den i stedet.",
    "  4. Første kjøring kan vise spørsmål om at dette programmet vil styre «VoiceOver» og «System Events»",
    "     (Automatisering). Svar «Tillat». Ikke slå av SIP.",
    "",
    "Lås opp Macen og la den stå: VoiceOver snakker høyt og tar tastaturet mens testen går.",
  ].join("\n");
}

export function preflight() {
  if (process.platform !== "darwin") {
    return `Skjermlesertesten støtter bare VoiceOver på macOS ennå (NVDA i Windows-VM-en er neste steg). Denne maskinen er ${process.platform}.`;
  }
  const prefs = ensurePreferences();
  if (prefs) return prefs;
  if (!accessibilityTrusted()) {
    return `Tilgjengelighet er ikke slått på for programmet som kjører testen.\n\n${accessMessage()}`;
  }
  const prefs2 = ensureLocalPreferences();
  if (prefs2) return prefs2;
  if (!groupContainerWritable()) {
    return `${responsibleProgram()} får ikke skrive i VoiceOver sin innstillingsmappe (EPERM fra macOS; trolig Full diskilgang, ikke bekreftet).\n\n${accessMessage()}`;
  }
  return null;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const problem = preflight();
  if (problem) {
    console.error(`\na11y:voiceover stoppet før bygget:\n\n${problem}\n`);
    process.exit(1);
  }
  console.log(
    "forhåndssjekk: profilen er hentet, Tilgjengelighet er på. «Styres med AppleScript» prøves når testen starter VoiceOver.",
  );
}
