// Etter skjermlesertestene: sjekk at VoiceOver er av og at Guidepup sin profil er frakoblet, også når
// testen krasjet eller ble avbrutt. Drepes på PID (aldri på navn). Feiler hvis noe ikke lot seg rydde.
//
// VoiceOver som kjører uten at Guidepup sin profil er montert, er brukerens egen (Guidepup starter den
// igjen etter testen); den røres ikke.
import { execFileSync } from "node:child_process";

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const run = (cmd, args, input) =>
  execFileSync(cmd, args, { encoding: "utf8", input, stdio: ["pipe", "pipe", "ignore"] });

/** Bilder Guidepup har montert: `{ dev, mounts }`. */
function guidepupImages() {
  try {
    const json = run(
      "plutil",
      ["-convert", "json", "-o", "-", "-"],
      run("hdiutil", ["info", "-plist"]),
    );
    return (JSON.parse(json).images ?? [])
      .filter((image) => String(image["image-path"]).includes("guidepup-voiceover-preferences"))
      .map((image) => ({
        dev: image["system-entities"]?.[0]?.["dev-entry"],
        mounts: (image["system-entities"] ?? []).map((e) => e["mount-point"]).filter(Boolean),
      }));
  } catch {
    return [];
  }
}

/** PID-ene til VoiceOver (selve programmet, ikke verktøyet). */
function voiceOverPids() {
  try {
    return run("pgrep", ["-f", "VoiceOver.app/Contents/MacOS/VoiceOver"])
      .split("\n")
      .filter(Boolean)
      .map(Number);
  } catch {
    return [];
  }
}

function signalAll(signal) {
  for (const pid of voiceOverPids()) {
    try {
      process.kill(pid, signal);
    } catch {
      // Borte.
    }
  }
}

if (process.platform !== "darwin") process.exit(0);

let problem = null;
const images = guidepupImages();
if (images.length > 0) {
  // Økten vår ble ikke ryddet av Guidepup: stopp VoiceOver, og koble fra profilen.
  signalAll("SIGTERM");
  await sleep(2000);
  signalAll("SIGKILL");
  for (const { dev, mounts } of images) {
    for (const mount of mounts) {
      try {
        run("/sbin/umount", [mount]);
      } catch {
        // Allerede frakoblet.
      }
    }
    try {
      run("/usr/bin/hdiutil", ["detach", dev, "-force"]);
    } catch {
      // Sjekkes under.
    }
  }
  console.error("rydd: Guidepup sin VoiceOver-økt var ikke avsluttet; ryddet etter den.");
  if (guidepupImages().length > 0) {
    problem = "profilen til Guidepup er fortsatt montert (hdiutil info)";
  } else if (voiceOverPids().length > 0) {
    problem = "VoiceOver kjører fortsatt";
  }
}
if (problem) {
  console.error(`rydd: ${problem}. Slå av VoiceOver med ⌘F5 og koble fra profilen i Finder.`);
  process.exit(1);
}
console.log(
  voiceOverPids().length > 0
    ? "rydd: VoiceOver kjører (brukerens egen, ikke Guidepup sin); den er ikke rørt."
    : "rydd: VoiceOver er av og Guidepup sin profil er frakoblet.",
);
