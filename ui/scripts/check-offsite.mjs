// KR3 (docs/udir-krav.md): bygget skal ikke be om noe fra et annet domene. Leser tekstfilene i et
// ferdig bygg (`dist` eller `dist-web`) og feiler når en adresse til en annen vert står der en
// nettleser kan hente den: som en egen streng i JS og JSON (fetch, import, script, Pyodide-pakker)
// og i HTML-attributter, eller i `url(...)` og `@import` i CSS (stilark, fonter, bilder).
//
//   node scripts/check-offsite.mjs dist-web        (kjøres av `pnpm build` og `pnpm build:web`)
//
// En adresse midt i en lengre tekst (lisensene i «Om Setika») er ikke en forespørsel og telles ikke.
// Binærfilene (.wasm, .whl, .zip, fonter) leses ikke; e2e/web-domene.test.mjs fanger det de ber om
// mens appen kjører, og CSP-en (`default-src 'self'`) stopper det i nettleseren.
import { readdirSync, readFileSync } from "node:fs";
import { extname, join, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

const TEXT = new Set([".html", ".js", ".mjs", ".css", ".json", ".svg", ".webmanifest", ".txt"]);

/**
 * Adresser som står i bygget uten å bli hentet. Hver gjelder bare filene `file` treffer, så samme
 * vert et annet sted (for eksempel en `<script src>`) fortsatt feiler.
 */
export const ALLOWED = [
  {
    host: "www.w3.org",
    file: /\.(js|mjs|html|svg)$/,
    why: "navnerom i XML og SVG (xmlns), et navn og ikke en adresse som hentes",
  },
  {
    host: "crates.io",
    file: /^assets\/AboutDialog-[\w-]+\.js$/,
    why: "kilden til en lisens, vist som tekst i «Om Setika»",
  },
  {
    host: "www.npmjs.com",
    file: /^assets\/AboutDialog-[\w-]+\.js$/,
    why: "kilden til en lisens, vist som tekst i «Om Setika»",
  },
  {
    host: "esm.run",
    file: /^assets\/mathlive\.min-[\w-]+\.js$/,
    why: "MathLives standardmappe for fonter og lyder; slått av i src/cas/mathlive.ts (fontsDirectory og soundsDirectory = null)",
  },
  {
    host: "cdn.jsdelivr.net",
    file: /^pyodide\/[0-9a-f]+\/pyodide\.mjs$/,
    why: "Pyodides standard-CDN; workeren gir indexURL og lockFileURL i eget domene (src/python/worker.ts), og CSP-en stopper resten",
  },
  {
    host: "example.com",
    file: /^assets\/run-[\w-]+\.js$/,
    why: "selvtesten (src/selftest/run.ts) viser at et kall ut av domenet blir stoppet",
  },
];

// En adresse rett etter et anførselstegn, `url(` eller `@import`: der står den alene og kan hentes.
const ADDRESS =
  /(?:["'`]|url\(\s*["']?|@import\s+["']?)((?:https?:)?\/\/([A-Za-z0-9.-]+)[^\s"'`)]*)/g;

function* files(dir, root = dir) {
  for (const entry of readdirSync(dir, { withFileTypes: true }).sort((a, b) =>
    a.name < b.name ? -1 : 1,
  )) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) yield* files(path, root);
    else if (TEXT.has(extname(entry.name))) yield relative(root, path).split(sep).join("/");
  }
}

/** Adressene i `dir` som peker ut av domenet, som `{ file, url }`. */
export function findOffsite(dir) {
  const found = [];
  for (const file of files(dir)) {
    const text = readFileSync(join(dir, file), "utf8");
    for (const [, url, host] of text.matchAll(ADDRESS)) {
      if (ALLOWED.some((a) => a.host === host && a.file.test(file))) continue;
      found.push({ file, url });
    }
  }
  return found;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const dir = process.argv[2];
  if (!dir) {
    console.error("bruk: node scripts/check-offsite.mjs <byggmappe>");
    process.exit(2);
  }
  const found = findOffsite(dir);
  for (const { file, url } of found) console.error(`${dir}/${file}: ${url}`);
  if (found.length) {
    console.error(
      `check-offsite: ${found.length} adresse(r) ut av domenet (KR3). Bygget skal bare hente fra eget domene; ` +
        "står adressen der uten å bli hentet, legg den i ALLOWED i scripts/check-offsite.mjs med grunnen.",
    );
    process.exit(1);
  }
  console.log(`check-offsite: ${dir} henter ingenting fra andre domener`);
}
