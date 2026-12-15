// Det testen endrer midlertidig på maskinen, og hvordan det rettes tilbake.
//
// VoiceOver på macOS 27 avslutter oppstartsprosessen sin etter ca. 10 sekunder og viser i stedet
// velkomstskjermen («VoiceOver Quickstart») hvis nøkkelen `doNotShowSplashScreen` ikke er satt. Testen
// må derfor sette den mens den kjører. Det er den eneste innstillingen testen skriver (F6): den gamle
// verdien noteres FØR skrivingen i `voiceover.pid` (utenfor låsmappa), og `rydd.mjs` setter den
// tilbake (sletter nøkkelen hvis den ikke fantes), også etter et krasj.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { pidFile } from "./laas.mjs";

const DOMAIN = "com.apple.VoiceOverTraining";
const KEY = "doNotShowSplashScreen";

/** Nåværende verdi: «absent», «true» eller «false». Kaster ved annen feil enn at nøkkelen mangler. */
export function readSplash() {
  try {
    const out = execFileSync("defaults", ["read", DOMAIN, KEY], {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "pipe"],
    }).trim();
    return out === "1" || out === "true" ? "true" : "false";
  } catch (error) {
    if (/does not exist|could not find key/i.test(String(error?.stderr))) return "absent";
    throw new Error(`kan ikke lese ${DOMAIN} ${KEY}: ${error?.stderr || error?.message}`);
  }
}

function writeSplash(value) {
  if (value === "absent") {
    try {
      execFileSync("defaults", ["delete", DOMAIN, KEY], { stdio: "ignore" });
    } catch {
      // Fantes ikke.
    }
  } else {
    execFileSync("defaults", ["write", DOMAIN, KEY, "-bool", value], { stdio: "ignore" });
  }
}

export function readRecord() {
  const file = pidFile();
  if (!existsSync(file)) return null;
  const record = JSON.parse(readFileSync(file, "utf8"));
  const pidOk = record.pid === null || Number.isInteger(record.pid);
  if (!pidOk || !["absent", "true", "false"].includes(record.splash)) {
    throw new Error("feil form");
  }
  return record;
}

export function writeRecord(record) {
  writeFileSync(pidFile(), JSON.stringify(record));
}

/** Sett velkomstskjermnøkkelen på, etter at den gamle verdien er notert i `record`. */
export function disableSplash(record) {
  writeRecord(record);
  if (record.splash !== "true") writeSplash("true");
}

/** Sett nøkkelen tilbake til verdien i `record` og fjern fila. Kaster hvis det ikke gikk. */
export function restoreAndClear(record) {
  writeSplash(record.splash);
  if (readSplash() !== record.splash) {
    throw new Error(`fikk ikke satt ${KEY} tilbake til «${record.splash}»`);
  }
  rmSync(pidFile(), { force: true });
}
