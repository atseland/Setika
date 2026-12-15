// Kjøres av køskriptet (se package.json): webappen i ekte Safari eller ekte Firefox gjennom
// WebDriver. Første argument er nettleseren, resten er testfiler (ellers alle i denne mappa).
// Filene kjøres etter hverandre: Safari tillater bare én automatisert økt om gangen (TESTING.md).
import { spawnSync } from "node:child_process";
import { readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const [browser, ...named] = process.argv.slice(2);
if (browser !== "safari" && browser !== "firefox") {
  console.error("første argument må være safari eller firefox");
  process.exit(2);
}
const files = named.length
  ? named.map((f) => resolve(f))
  : readdirSync(here)
      .filter((f) => f.endsWith(".test.mjs"))
      .sort()
      .map((f) => join(here, f));

console.log(`ekte ${browser}: ${files.length} filer`);
const run = spawnSync(
  process.execPath,
  ["--test", "--test-concurrency=1", "--test-timeout=300000", ...files],
  { stdio: "inherit", env: { ...process.env, E2E_EKTE: browser } },
);
process.exit(run.status ?? 1);
