// Hvor Pyodide-settet ligger i `ui/public`: `public/pyodide/<nøkkel>/`, laget av fetch-pyodide.mjs.
// Brukes av vite.config.ts (nøkkelen bygges inn i appen) og skriptene som kjører Pyodide i Node.
import { existsSync, readdirSync } from "node:fs";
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
