// Forhåndssjekk for skjermlesertestene (`pnpm -C ui a11y:voiceover`). Kjøres før appen bygges, så en
// maskin uten tilgangene stopper med en tydelig melding i stedet for etter et langt bygg.
//
// Sjekker bare det som kan sjekkes uten å endre noe og uten å starte VoiceOver:
//   1. macOS (NVDA i Windows-VM-en er ikke koblet til ennå).
//   2. Programmet som kjører testen har tilgangen Tilgjengelighet.
//   3. VoiceOver kjører ikke allerede (en som kjører er brukerens egen, og den avsluttes ikke av testen).
// «Tillat at VoiceOver styres med AppleScript» og Automatisering kan ikke leses sikkert utenfra på
// nyere macOS, så de prøves på ekte i `voiceover.mjs` (første lesing fra VoiceOver), og feilen forklares der.
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { voiceOverPids } from "./prosess.mjs";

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

/** Teksten brukeren får når en tilgang mangler. Samme tekst brukes av `voiceover.mjs`. */
export function accessMessage(program = responsibleProgram()) {
  return [
    "Skjermlesertesten kan ikke styre VoiceOver ennå. Slå på dette (én gang):",
    "",
    "  1. VoiceOver-verktøyet (VoiceOver Utility): åpne det med Spotlight, velg «Generelt» og kryss av for",
    "     «Tillat at VoiceOver styres med AppleScript» (engelsk: «Allow VoiceOver to be controlled with",
    "     AppleScript»). Macen ber om administratorpassord.",
    `  2. Systeminnstillinger → Personvern og sikkerhet → Tilgjengelighet: slå på ${program}`,
    "     (programmet som kjører testen; legg det til med + hvis det ikke står der).",
    "  3. Første kjøring viser spørsmål om at dette programmet vil styre «VoiceOver», og senere «System Events»",
    "     (Automatisering). Svar «Tillat» innen ca. 45 sekunder; testen venter på svaret mens VoiceOver snakker",
    "     spørsmålet høyt. Kan også slås på under Personvern og sikkerhet → Automatisering. Ikke slå av SIP.",
    "     Full diskilgang trengs ikke.",
    "  4. Viser VoiceOver en velkomstskjerm når testen starter den, huk av «Ikke vis dette igjen» der, én gang.",
    "",
    "Lås opp Macen og la den stå: VoiceOver snakker høyt og tar tastaturet mens testen går.",
  ].join("\n");
}

export function preflight() {
  if (process.platform !== "darwin") {
    return `Skjermlesertesten støtter bare VoiceOver på macOS ennå (NVDA i Windows-VM-en er neste steg). Denne maskinen er ${process.platform}.`;
  }
  if (!accessibilityTrusted()) {
    return `Tilgjengelighet er ikke slått på for programmet som kjører testen.\n\n${accessMessage()}`;
  }
  let running;
  try {
    running = voiceOverPids();
  } catch (error) {
    return `Kan ikke avgjøre om VoiceOver kjører (${error.message}).`;
  }
  if (running.length > 0) {
    return `VoiceOver kjører allerede (pid ${running.join(", ")}). Slå den av med ⌘F5 og kjør på nytt; testen starter og stopper sin egen og rører ikke en som allerede går.`;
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
    "forhåndssjekk: Tilgjengelighet er på og VoiceOver er av. «Styres med AppleScript» og Automatisering prøves når testen starter VoiceOver.",
  );
}
