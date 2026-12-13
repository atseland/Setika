// Én eksisterende elevflyt per område. En omdøpt eller hoppet over test skal også gi feil.
import { run } from "node:test";
import { spec } from "node:test/reporters";
import { resolve } from "node:path";
import { globalSetup, CONCURRENCY } from "./global-setup.mjs";
import { WEB } from "./harness.mjs";
const checks = {
  cas: "regner ut CAS-rader",
  numbers: "beholder summen til eleven",
  "cas-tools": "et verktøy valgt fra «Alle verktøy»",
  space: "lar eleven redigere og angre",
  sheet: "skriver, regner ut og fyller formler",
  probability: "binomisk: P",
  "python-runtime": "print vises i rekkefølge",
  settings: "avrunder verdiene som vises",
  files: "lagrer og åpner et dokument med en lang liste",
  shell: "har ikke menyvalget for eksamensmodus",
  a11y: "består axe også med høy kontrast",
};
globalSetup();
// Webappen (`pnpm smoke:web`, E2E_WEB=1) er i fase 1 bare prøvd i Chromium (docs/webapp.md).
for (const browser of WEB ? ["chromium"] : ["chromium", "webkit"]) {
  console.log(browser);
  process.env.E2E_BROWSER = browser;
  const pending = new Set(Object.values(checks));
  const tests = run({
    files: Object.keys(checks).map((f) => resolve("e2e", f + ".test.mjs")),
    testNamePatterns: [...pending].map((name) => new RegExp(name)),
    concurrency: browser === "webkit" ? 2 : CONCURRENCY,
    timeout: 180000,
  });
  tests.on("test:fail", () => {
    process.exitCode = 1;
  });
  tests.on("test:pass", ({ name, skip, todo }) => {
    if (!skip && !todo)
      for (const prefix of pending) if (name.startsWith(prefix)) pending.delete(prefix);
  });
  for await (const line of tests.compose(spec)) process.stdout.write(line);
  if (pending.size) {
    console.error(browser, "mangler", ...pending);
    process.exitCode = 1;
  }
}
