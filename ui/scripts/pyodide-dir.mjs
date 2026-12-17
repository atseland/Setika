// Hvor Pyodide-settet ligger i `ui/public`: `public/pyodide/<nøkkel>/`, laget av fetch-pyodide.mjs.
// Brukes av vite.config.ts (nøkkelen bygges inn i appen) og skriptene som kjører Pyodide i Node.
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const publicDir = join(resolve(dirname(fileURLToPath(import.meta.url)), ".."), "public", "pyodide");

/** Nøkkelen til settet som ligger klart, eller `null` når `pnpm pyodide` ikke er kjørt. */
export function pyodideKey() {
  if (!existsSync(publicDir)) return null;
  const keys = readdirSync(publicDir).filter((name) => !name.startsWith("."));
  if (keys.length > 1) throw new Error(`flere Pyodide-sett i ${publicDir}: ${keys.join(", ")}`);
  return keys[0] ?? null;
}

/** Mappen med settet (med skråstrek til slutt). Feiler når `pnpm pyodide` ikke er kjørt. */
export function pyodideDir() {
  const key = pyodideKey();
  if (key === null)
    throw new Error(`fant ikke Pyodide i ${publicDir}; kjør \`pnpm pyodide\` først`);
  return `${join(publicDir, key)}/`;
}

/** Kjernefilene fra npm-pakken `pyodide` som følger med settet. */
export const CORE_FILES = [
  "pyodide.mjs",
  "pyodide.asm.mjs",
  "pyodide.asm.wasm",
  "python_stdlib.zip",
];

/**
 * Nøkkelen til innholdet i en mappe: de 16 første tegnene i en sha256 av låsefila (som har
 * sjekksummen til hvert hjul) og kjernefilene.
 */
export function keyOf(dir) {
  const hash = createHash("sha256");
  for (const file of ["pyodide-lock.json", ...CORE_FILES]) {
    hash.update(file);
    hash.update(readFileSync(join(dir, file)));
  }
  return hash.digest("hex").slice(0, 16);
}
