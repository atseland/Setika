// KR6 og KR5 (docs/udir-krav.md, docs/drift.md): sjekksummer for webappen, så en kopi kan bekreftes lik.
//
//   node scripts/checksums.mjs dist-web            skriver dist-web/versjon.json og dist-web/SHA256SUMS
//                                                  (kjøres sist i `pnpm build:web`)
//   node scripts/checksums.mjs --pakke dist-web    pakker bygget i dist-pakke/setika-web-<commit>.tar.gz
//                                                  (`pnpm pakke:web`, til den som vil hoste en kopi selv)
//   node scripts/checksums.mjs --sjekk <adresse> [SHA256SUMS]
//                                                  henter hver fil fra en kopi som ligger ute (for eksempel
//                                                  https://cas.lektorseland.no/app/) og sammenligner med
//                                                  summene (standard: dist-web/SHA256SUMS)
//
// SHA256SUMS har samme form som `shasum -a 256`, så `cd dist-web && shasum -a 256 -c SHA256SUMS` sjekker
// en mappe uten Node. versjon.json sier hvilken commit og hvilke verktøy bygget kom fra.
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const ui = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const SUMS = "SHA256SUMS";

const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");

function* files(dir, root = dir) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) yield* files(path, root);
    else yield relative(root, path).split(sep).join("/");
  }
}

/** Utdata fra et verktøy, eller null når det mangler. */
function tool(command, args) {
  try {
    return execFileSync(command, args, { cwd: ui, encoding: "utf8" }).trim();
  } catch {
    return null;
  }
}

/** Commit og verktøy bygget kom fra. Ingen tid og ingen maskinnavn, så samme kilde gir samme fil. */
export function buildInfo() {
  const status = tool("git", ["status", "--porcelain"]);
  return {
    commit: tool("git", ["rev-parse", "HEAD"]),
    endret: status === null ? null : status !== "",
    rustc: tool("rustc", ["--version"]),
    node: process.version,
    pnpm: tool("pnpm", ["--version"]),
    "wasm-bindgen": tool("mise", ["exec", "--", "wasm-bindgen", "--version"]),
  };
}

/** Linjene i SHA256SUMS for `dir`, sortert etter sti. */
export function sums(dir) {
  return [...files(dir)]
    .filter((file) => file !== SUMS)
    .sort((a, b) => (a < b ? -1 : 1))
    .map((file) => `${sha256(readFileSync(join(dir, file)))}  ${file}\n`)
    .join("");
}

/** Filene et bygg av webappen alltid har; mangler en av dem i SHA256SUMS, er lista ikke for et helt bygg. */
export const REQUIRED = [
  "index.html",
  "versjon.json",
  "engine/setika_web.js",
  "engine/setika_web_bg.wasm",
  /^pyodide\/[0-9a-f]+\/pyodide\.mjs$/,
];

const LINE = /^([0-9a-f]{64}) {2}((?!\/)(?!\.\.(?:\/|$))(?!.*\/\.\.(?:\/|$))\S(?:.*\S)?)$/;

/**
 * Linjene i en SHA256SUMS-tekst som `{ want, file }`. Kaster når lista er tom, har en linje som ikke
 * er `<sha256>  <sti>` (eller en sti ut av mappa), har samme fil to ganger, eller mangler en fil i
 * REQUIRED: da ville en sjekk ellers si «alle filene er like» om nesten ingenting.
 */
export function parseSums(list) {
  const lines = list.split("\n").filter((line) => line !== "");
  if (!lines.length) throw new Error("SHA256SUMS er tom");
  const entries = lines.map((line, i) => {
    const match = line.match(LINE);
    if (!match) throw new Error(`SHA256SUMS linje ${i + 1} er ugyldig: ${JSON.stringify(line)}`);
    return { want: match[1], file: match[2] };
  });
  const seen = new Set();
  for (const { file } of entries) {
    if (seen.has(file)) throw new Error(`SHA256SUMS har ${file} to ganger`);
    seen.add(file);
  }
  for (const need of REQUIRED)
    if (!entries.some(({ file }) => (typeof need === "string" ? file === need : need.test(file))))
      throw new Error(`SHA256SUMS mangler ${need} og er ikke for et helt bygg`);
  return entries;
}

/** Filene i `list` (SHA256SUMS-tekst) som ikke er like under `base`, med grunn. */
export async function verify(base, list, get = fetch) {
  const wrong = [];
  for (const { want, file } of parseSums(list)) {
    const response = await get(new URL(file, base));
    if (!response.ok) wrong.push(`${file}: ${response.status}`);
    else if (sha256(Buffer.from(await response.arrayBuffer())) !== want)
      wrong.push(`${file}: ulik`);
  }
  return wrong;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const args = process.argv.slice(2);
  if (args[0] === "--sjekk" && args[1]) {
    const base = args[1].endsWith("/") ? args[1] : `${args[1]}/`;
    const list = readFileSync(args[2] ?? join(ui, "dist-web", SUMS), "utf8");
    let count;
    try {
      count = parseSums(list).length;
    } catch (error) {
      console.error(`checksums: ${error.message}`);
      process.exit(1);
    }
    const wrong = await verify(base, list);
    for (const line of wrong) console.error(line);
    if (wrong.length) {
      console.error(`checksums: ${wrong.length} av ${count} filer i ${base} er ikke like`);
      process.exit(1);
    }
    console.log(`checksums: alle ${count} filer i ${base} er like`);
  } else if (args[0] === "--pakke" && args[1]) {
    // Pakken selv blir ikke lik fra bygg til bygg (tar har tider og rekkefølge); innholdet sjekkes med
    // SHA256SUMS i den.
    const dir = resolve(args[1]);
    const { commit } = JSON.parse(readFileSync(join(dir, "versjon.json"), "utf8"));
    const out = join(ui, "dist-pakke");
    mkdirSync(out, { recursive: true });
    const file = join(out, `setika-web-${(commit ?? "ukjent").slice(0, 12)}.tar.gz`);
    execFileSync("tar", ["-czf", file, "-C", dir, "."]);
    console.log(`checksums: ${relative(process.cwd(), file)}`);
  } else if (args[0] && !args[0].startsWith("-")) {
    const dir = resolve(args[0]);
    writeFileSync(join(dir, "versjon.json"), `${JSON.stringify(buildInfo(), null, 2)}\n`);
    const text = sums(dir);
    writeFileSync(join(dir, SUMS), text);
    console.log(`checksums: ${text.split("\n").length - 1} filer i ${args[0]}/${SUMS}`);
  } else {
    console.error(
      "bruk: node scripts/checksums.mjs <byggmappe> | --pakke <byggmappe> | --sjekk <adresse> [SHA256SUMS]",
    );
    process.exit(2);
  }
}
