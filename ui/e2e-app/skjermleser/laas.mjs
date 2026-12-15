// Eksklusiv lås for skjermlesertestene: VoiceOver er én på maskinen, og to kjøringer (to worktrees)
// må aldri styre den samtidig. Låsen er mappa `<git-common-dir>/testkjor/voiceover.lock` (`mkdir` er
// atomisk) og holdes av skallet i `start.sh` fra før forhåndssjekken til etter oppryddingen.
//
//   node laas.mjs ta <pid>     tar låsen for <pid>; feiler hvis en levende kjøring har den
//   node laas.mjs slipp <pid>  slipper den hvis <pid> eier den
//
// En lås der eieren er død, tas over.
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { alive } from "./prosess.mjs";

const ui = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

export function lockDir() {
  const common = execFileSync("git", ["rev-parse", "--git-common-dir"], {
    cwd: ui,
    encoding: "utf8",
  }).trim();
  return path.join(path.resolve(ui, common), "testkjor", "voiceover.lock");
}

/** Fila der testen noterer VoiceOver-prosessen den startet. Ligger utenfor låsmappa, så den overlever en overtatt lås. */
export function pidFile() {
  return path.join(path.dirname(lockDir()), "voiceover.pid");
}

/** Holder en levende kjøring fra denne worktreen låsen nå? Testen nekter å starte VoiceOver uten. */
export function holdsLock() {
  const owner = readOwner(lockDir());
  return !!owner && alive(owner.pid) && owner.worktree === ui;
}

const ownerFile = (dir) => path.join(dir, "eier.json");

function readOwner(dir) {
  try {
    return JSON.parse(readFileSync(ownerFile(dir), "utf8"));
  } catch {
    return null;
  }
}

export function acquire(pid) {
  const dir = lockDir();
  mkdirSync(path.dirname(dir), { recursive: true });
  for (let attempt = 0; attempt < 2; attempt++) {
    try {
      mkdirSync(dir);
      writeFileSync(ownerFile(dir), JSON.stringify({ pid, worktree: ui, since: Date.now() }));
      return dir;
    } catch (error) {
      if (error?.code !== "EEXIST") throw error;
      const owner = readOwner(dir);
      if (owner && alive(owner.pid)) {
        throw new Error(
          `en annen skjermlesertest kjører (pid ${owner.pid}, ${owner.worktree}). VoiceOver kan bare styres av én kjøring om gangen; vent til den er ferdig.`,
        );
      }
      // Eieren er død (eller låsen er halvlaget): ta den over.
      rmSync(dir, { recursive: true, force: true });
    }
  }
  throw new Error(`fikk ikke tatt låsen ${dir}`);
}

export function release(pid) {
  const dir = lockDir();
  const owner = readOwner(dir);
  if (owner?.pid === pid) rmSync(dir, { recursive: true, force: true });
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [command, pidText] = process.argv.slice(2);
  const pid = Number(pidText);
  try {
    if (command === "ta" && pid > 0) console.log(acquire(pid));
    else if (command === "slipp" && pid > 0) release(pid);
    else throw new Error("bruk: laas.mjs ta|slipp <pid>");
  } catch (error) {
    console.error(`a11y:voiceover: ${error.message}`);
    process.exit(1);
  }
}
