// VoiceOver-prosesser, funnet og stoppet på PID. Ingen søk på kommandolinjen (`pgrep -f`) og ingen
// `killall`/`pkill`: `pgrep -x` matcher bare prosessnavnet «VoiceOver», og hver PID kontrolleres mot
// den kjørbare filen og eieren før noe sendes til den.
import { execFileSync } from "node:child_process";

const VOICEOVER_SUFFIX = "/VoiceOver.app/Contents/MacOS/VoiceOver";

export const sleepSync = (ms) => execFileSync("sleep", [String(ms / 1000)]);
export const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

export function alive(pid) {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return error?.code === "EPERM";
  }
}

/**
 * Er `pid` fortsatt VoiceOver-programmet, og eid av oss? Beskytter mot gjenbrukte PID-er. `ps`
 * svarer 1 når prosessen ikke finnes; feiler den på annen måte, kastes det, så en kontrollfeil ikke
 * leses som «VoiceOver er stoppet» og PID-filen slettes mens VoiceOver kjører (E67).
 */
export function isVoiceOver(pid) {
  let out;
  try {
    out = execFileSync("ps", ["-o", "uid=,comm=", "-p", String(pid)], {
      encoding: "utf8",
    }).trim();
  } catch (error) {
    if (error?.status === 1) return false;
    throw new Error(`ps feilet: ${error?.message ?? error}`);
  }
  const m = out.match(/^(\d+)\s+(.*)$/);
  return !!m && Number(m[1]) === process.getuid() && m[2].endsWith(VOICEOVER_SUFFIX);
}

/** Starttidspunktet til prosessen (ps lstart), brukt for å kjenne igjen akkurat den vi startet. */
export function startTime(pid) {
  try {
    return execFileSync("ps", ["-o", "lstart=", "-p", String(pid)], { encoding: "utf8" }).trim();
  } catch {
    return null;
  }
}

/**
 * PID-ene til VoiceOver som kjører for denne brukeren. Kaster hvis `pgrep` feiler på annen måte enn
 * «ingen funnet» (kode 1), så en kontrollfeil ikke leses som «VoiceOver er av».
 */
export function voiceOverPids() {
  let out;
  try {
    out = execFileSync("pgrep", ["-x", "VoiceOver"], { encoding: "utf8" });
  } catch (error) {
    if (error?.status === 1) return [];
    throw new Error(`pgrep feilet: ${error?.message ?? error}`);
  }
  return out.split("\n").filter(Boolean).map(Number).filter(isVoiceOver);
}

/** Be VoiceOver avslutte seg selv (AppleScript), og stopp så PID-en hvis den ikke gjør det. */
export function stopVoiceOverPid(pid) {
  if (!alive(pid) || !isVoiceOver(pid)) return true;
  try {
    execFileSync("osascript", ["-e", 'tell application "VoiceOver" to quit'], {
      timeout: 10_000,
      stdio: "ignore",
    });
  } catch {
    // SIGTERM under.
  }
  const waitGone = (ms) => {
    for (let waited = 0; waited < ms && alive(pid) && isVoiceOver(pid); waited += 250) {
      sleepSync(250);
    }
    return !alive(pid) || !isVoiceOver(pid);
  };
  if (waitGone(5000)) return true;
  process.kill(pid, "SIGTERM");
  if (waitGone(4000)) return true;
  process.kill(pid, "SIGKILL");
  return waitGone(3000);
}
