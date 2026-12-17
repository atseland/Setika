// Gjør Pyodide og Python-pakkene appen har med seg klare, så appen virker uten nett.
//
// Kjernen kommer fra npm-pakken `pyodide`. Pakkene (numpy, matplotlib, scipy og det de trenger)
// lastes ned én gang fra Pyodides CDN og kontrolleres mot sjekksummen i pyodide-lock.json.
// Det ferdige settet (ca. 40 MB) settes sammen i et mellomlager utenfor arbeidstreet, som alle
// arbeidstrær deler. Det ferdige settet kopieres til `<versjon>/<nøkkel>/`, og
// `ui/public/pyodide/<nøkkel>` er en symlenke dit (nøkkelen: se nederst).
// `vite build` kopierer innholdet (ikke lenka) inn i `dist/pyodide/<nøkkel>`, så Tauri-bygget og
// webbygget får filene med, og `vite dev` leser dem gjennom lenka.
//
// Mellomlageret: `$SETIKA_PYODIDE_CACHE` hvis satt, ellers `$XDG_CACHE_HOME/setika/pyodide`,
// ellers `~/Library/Caches/setika/pyodide` (macOS) eller `~/.cache/setika/pyodide`. Én
// undermappe per Pyodide-versjon.
//
// Låsefila skrives på nytt med bare pakkene som er med, så appen aldri prøver å hente noe den ikke
// har.
//
// Hele settet forhåndskompileres til .pyc med `precompile.py` (pyodide-build, kjørt med uv og
// Python 3.14 som Pyodide). Python slipper da å kompilere kilden ved hver import: målt i Node er
// kjernen ca. 4 ganger raskere å starte (stdlib) og numpy, matplotlib og scipy 4 til 5 ganger
// raskere å importere, til ca. 7 MB mer på disk (se docs/python-kjoring.md). py-compile gir
// ren-Python-hjulene nye navn og skriver låsefila på nytt. Uten uv brukes settet ukompilert, med
// en advarsel.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  constants,
  copyFileSync,
  cpSync,
  existsSync,
  lstatSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  readlinkSync,
  renameSync,
  rmSync,
  symlinkSync,
  unlinkSync,
  writeFileSync,
} from "node:fs";
import { homedir, platform } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { CORE_FILES, keyOf } from "./pyodide-dir.mjs";

/** Pakkene elevene kan importere. Avhengighetene tas med automatisk. */
export const PACKAGES = ["numpy", "matplotlib", "scipy", "pandas"];

const ui = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const core = join(ui, "node_modules", "pyodide");
const link = join(ui, "public", "pyodide");

const lock = JSON.parse(readFileSync(join(core, "pyodide-lock.json"), "utf8"));
const version = JSON.parse(readFileSync(join(core, "package.json"), "utf8")).version;
const cdn = `https://cdn.jsdelivr.net/pyodide/v${version}/full/`;

function cacheRoot() {
  if (process.env.SETIKA_PYODIDE_CACHE) return resolve(process.env.SETIKA_PYODIDE_CACHE);
  if (process.env.XDG_CACHE_HOME) return join(process.env.XDG_CACHE_HOME, "setika", "pyodide");
  const base =
    platform() === "darwin" ? join(homedir(), "Library", "Caches") : join(homedir(), ".cache");
  return join(base, "setika", "pyodide");
}

function withDependencies(names) {
  const found = new Set();
  const visit = (name) => {
    if (found.has(name)) return;
    const entry = lock.packages[name];
    if (!entry) throw new Error(`pakken ${name} finnes ikke i Pyodide ${version}`);
    found.add(name);
    entry.depends.forEach(visit);
  };
  names.forEach(visit);
  return [...found].sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
}

const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");
const mb = (n) => `${(n / 1e6).toFixed(1)} MB`;

const names = withDependencies(PACKAGES);
const root = join(cacheRoot(), version);
const wheels = join(root, "wheels");
const site = join(root, "site");
/** pyodide-build for py-compile; fastsatt så settet blir det samme hver gang. */
const BUILD_TOOL = "pyodide-build==0.39.4";
const stamp = JSON.stringify({ version, names, pyc: BUILD_TOOL, separateOutput: true });
const stampFile = join(site, ".complete");

async function wheel(entry) {
  const cached = join(wheels, entry.file_name);
  if (existsSync(cached) && sha256(readFileSync(cached)) === entry.sha256) return cached;
  const response = await fetch(cdn + entry.file_name);
  if (!response.ok) throw new Error(`${entry.file_name}: HTTP ${response.status}`);
  const bytes = Buffer.from(await response.arrayBuffer());
  if (sha256(bytes) !== entry.sha256) throw new Error(`${entry.file_name}: feil sjekksum`);
  // Skrives under et midlertidig navn, så et annet arbeidstre aldri leser en halv fil.
  const part = `${cached}.${process.pid}`;
  writeFileSync(part, bytes);
  renameSync(part, cached);
  return cached;
}

/**
 * Kompiler .py til .pyc i hjulene og stdlib-fila. py-compile skriver om hjulene ett for ett og
 * låsefila til slutt, så den kjøres på en kopi: krasjer den halvveis, ville sjekksummene i
 * låsefila ikke passe med hjulene, og Pyodide nekter å laste dem («Failed to fetch», sett på
 * Windows med contourpy). Feiler det, brukes settet ukompilert.
 */
function precompile(dir) {
  const copy = `${dir}.pyc`;
  rmSync(copy, { recursive: true, force: true });
  cpSync(dir, copy, { recursive: true });
  try {
    execFileSync(
      "uv",
      [
        "run",
        "--no-project",
        "--python",
        "3.14",
        "--with",
        BUILD_TOOL,
        "python",
        join(ui, "scripts", "precompile.py"),
        dir,
        copy,
      ],
      {
        stdio: ["ignore", "pipe", "pipe"],
      },
    );
  } catch (error) {
    rmSync(copy, { recursive: true, force: true });
    const output = `${error.stdout ?? ""}\n${error.stderr ?? ""}`;
    const stderr = output.trim().split("\n").slice(-8).join("\n");
    console.warn(
      `Advarsel: py-compile feilet, pakkene brukes ukompilert (${String(error.message).split("\n")[0]})`,
    );
    if (stderr) console.warn(stderr);
    return;
  }
  rmSync(dir, { recursive: true, force: true });
  renameSync(copy, dir);
}

async function assemble() {
  mkdirSync(wheels, { recursive: true });
  const tmp = `${site}.tmp-${process.pid}`;
  rmSync(tmp, { recursive: true, force: true });
  mkdirSync(tmp, { recursive: true });
  for (const file of CORE_FILES) copyFileSync(join(core, file), join(tmp, file));
  let bytes = 0;
  for (const name of names) {
    const entry = lock.packages[name];
    const source = await wheel(entry);
    copyFileSync(source, join(tmp, entry.file_name));
    bytes += readFileSync(source).length;
  }
  const packages = Object.fromEntries(names.map((name) => [name, lock.packages[name]]));
  writeFileSync(join(tmp, "pyodide-lock.json"), JSON.stringify({ ...lock, packages }));
  writeFileSync(join(tmp, ".complete"), stamp);
  precompile(tmp);
  const coreBytes = CORE_FILES.reduce((sum, f) => sum + readFileSync(join(tmp, f)).length, 0);
  // Byttes inn i ett steg; mister et annet arbeidstre kappløpet, brukes det som kom først.
  rmSync(site, { recursive: true, force: true });
  try {
    renameSync(tmp, site);
  } catch {
    rmSync(tmp, { recursive: true, force: true });
  }
  console.log(
    `Pyodide ${version}: kjerne ${mb(coreBytes)}, ${names.length} pakker ${mb(bytes)} (${names.join(", ")}) i ${site}`,
  );
}

if (!(existsSync(stampFile) && readFileSync(stampFile, "utf8") === stamp)) await assemble();

// Nøkkelen er en kort sjekksum av filene slik appen får dem (etter py-compile; `keyOf` i
// pyodide-dir.mjs). Samme innhold gir samme adresse, så nettleseren kan holde filene for alltid
// (docs/webapp.md); nytt innhold gir ny adresse. `site` er et arbeidsområde som et annet arbeidstre
// med en annen pakkeliste kan bytte ut, så settet kopieres til `<versjon>/<nøkkel>/`, som skrives
// ferdig én gang og aldri røres igjen. Kopien kontrolleres mot nøkkelen før den tas i bruk, og
// vite.config.ts kontrollerer den igjen når appen bygges.
const key = keyOf(site);
const keyed = join(root, key);
if (!existsSync(keyed)) {
  const tmp = `${keyed}.tmp-${process.pid}`;
  rmSync(tmp, { recursive: true, force: true });
  mkdirSync(tmp);
  for (const name of readdirSync(site)) {
    if (name.startsWith(".")) continue;
    copyFileSync(join(site, name), join(tmp, name), constants.COPYFILE_FICLONE);
  }
  if (keyOf(tmp) !== key) {
    rmSync(tmp, { recursive: true, force: true });
    throw new Error(`${site} ble endret mens settet ble kopiert; kjør \`pnpm pyodide\` igjen`);
  }
  try {
    renameSync(tmp, keyed);
  } catch {
    // Et annet arbeidstre skrev den samme nøkkelen først; innholdet er det samme.
    rmSync(tmp, { recursive: true, force: true });
  }
}

// ui/public/pyodide/<nøkkel> skal peke på den mappen.
// Lenker fjernes med unlinkSync, aldri rekursivt gjennom lenka: da ville mellomlageret som andre
// arbeidstrær bruker, blitt slettet.
const removeEntry = (path) => {
  if (lstatSync(path).isSymbolicLink()) unlinkSync(path);
  else rmSync(path, { recursive: true, force: true });
};
if (isLink(link) || (existsSync(link) && !lstatSync(link).isDirectory())) removeEntry(link);
mkdirSync(link, { recursive: true });
for (const name of readdirSync(link)) if (name !== key) removeEntry(join(link, name));
const target = join(link, key);
if (!(isLink(target) && readlinkSync(target) === keyed)) {
  if (existsSync(target) || isLink(target)) removeEntry(target);
  symlinkSync(keyed, target, "dir");
}

function isLink(path) {
  try {
    return lstatSync(path).isSymbolicLink();
  } catch {
    return false;
  }
}
