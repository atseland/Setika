// Webappen henter Pyodide og pakkene i bakgrunnen etter oppstart (web/pyodidePrefetch.ts), så når
// eleven åpner Python, kommer filene fra nettleserens hurtiglager og ikke fra nettet.
// Kjøres med `pnpm -C ui e2e:web e2e/web-pyodide.test.mjs`; utenfor webmodus hoppes fila over.
//
// Egen nettleser med lager på disk (`launchPersistentContext`): en vanlig kontekst har bare et lite
// hurtiglager i minnet, som ikke tar vare på de største filene (scipy, pyodide.asm.wasm), mens elevens
// nettleser har det på disk. Tjeneren (scripts/serve-web.mjs --log) melder hver forespørsel, så testen
// ser hva som faktisk ble hentet fra nettet. `page.route` brukes ikke: den slår av hurtiglageret.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { after, before, describe, it } from "node:test";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";
import { WEB } from "./harness.mjs";

const ui = resolve(dirname(fileURLToPath(import.meta.url)), "..");

describe("Pyodide hentes på forhånd i webappen", {
  skip: !WEB && "bare i webmodus (E2E_WEB=1)",
}, () => {
  let server;
  let url;
  /** Stiene tjeneren har fått forespørsler om, i rekkefølge. */
  const requests = [];

  before(async () => {
    const dist = process.env.E2E_DIST ?? join(ui, "dist-web");
    server = spawn(
      process.execPath,
      [join(ui, "scripts/serve-web.mjs"), "--dist", dist, "--port", "0", "--stdin", "--log"],
      { stdio: ["pipe", "pipe", "inherit"] },
    );
    url = await new Promise((done, failed) => {
      server.once("error", failed);
      createInterface({ input: server.stdout }).on("line", (line) => {
        if (line.startsWith("listening ")) done(line.slice("listening ".length));
        else if (line.startsWith("GET "))
          requests.push(new URL(line.slice(4), "http://x").pathname);
      });
    });
  });
  after(() => server?.stdin.end());

  /**
   * Åpne webappen i en ny nettleser med tomt lager på disk, gjør `before` og åpne Python. Gir
   * Pyodide-filene som ble hentet fra tjeneren etter at Python ble åpnet.
   */
  async function openPython({ saveData = false, before: prepare = async () => {} } = {}) {
    const profile = mkdtempSync(join(tmpdir(), "setika-pyodide-"));
    const context = await chromium.launchPersistentContext(profile, {
      headless: true,
      executablePath: process.env.CHROME_PATH || undefined,
      locale: "nb-NO",
      viewport: { width: 1440, height: 900 },
    });
    const errors = [];
    try {
      if (saveData)
        await context.addInitScript(() =>
          Object.defineProperty(navigator, "connection", { value: { saveData: true } }),
        );
      const page = context.pages()[0] ?? (await context.newPage());
      page.on("pageerror", (e) => errors.push(String(e)));
      page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
      await page.goto(url);
      await page.getByRole("tablist").first().waitFor();
      // Appen er ferdig startet (som `idle()` i harness.mjs) før Python åpnes.
      await page.waitForFunction(() => window.__setikaIdle);
      await page.evaluate(() => window.__setikaIdle());
      await prepare(page);
      const from = requests.length;
      await page.getByRole("tab", { name: "Python", exact: true }).click();
      await page
        .locator('.python-panel[data-phase="ready"]')
        .waitFor({ timeout: 120_000 })
        .catch(async (error) => {
          const phase = await page.locator(".python-panel").getAttribute("data-phase");
          throw new Error(`Python ble ikke klar (${phase}): ${errors.join("; ")}`, {
            cause: error,
          });
        });
      // Pakkene lastes i bakgrunnen etter at Python er klar; vent til de er lastet.
      await page.waitForFunction(
        () => {
          const loaded =
            document.querySelector(".python-panel")?.getAttribute("data-packages") ?? "";
          return ["numpy", "matplotlib"].every((name) => loaded.split(",").includes(name));
        },
        null,
        { timeout: 120_000 },
      );
      assert.deepEqual(errors, [], "feil i konsollen");
      return requests.slice(from).filter((path) => path.includes("/pyodide/"));
    } finally {
      await context.close();
      rmSync(profile, { recursive: true, force: true });
    }
  }

  it("åpnes Python etter forhåndshentingen, hentes ingen Pyodide-filer fra nettet", async () => {
    let ms;
    const fetched = await openPython({
      before: async (page) => {
        const html = page.locator("html");
        await page.waitForFunction(
          () => document.documentElement.dataset.pyodidePrefetch === "done",
          null,
          { timeout: 120_000 },
        );
        ms = Number(await html.getAttribute("data-pyodide-prefetch-ms"));
      },
    });
    console.log(`forhåndshentingen var ferdig ${ms} ms etter sidelast`);
    assert.deepEqual(fetched, [], "hentet fra nettet etter forhåndshentingen");
  });

  // Kontrollen: uten forhåndshenting (sparemodus) henter Python filene fra nettet, så målingen over
  // ser forskjellen.
  it("i sparemodus hentes ingenting på forhånd, og Python henter filene selv", async () => {
    const fetched = await openPython({
      saveData: true,
      before: async (page) => {
        await page.waitForFunction(
          () => document.documentElement.dataset.pyodidePrefetch === "skipped",
        );
      },
    });
    for (const file of ["pyodide.asm.wasm", "python_stdlib.zip", "matplotlib-"])
      assert.ok(
        fetched.some((path) => path.includes(file)),
        `${file} ble ikke hentet: ${fetched.join(", ")}`,
      );
    // scipy hentes først når koden importerer den (KR13).
    assert.ok(!fetched.some((path) => path.includes("scipy-")), fetched.join(", "));
  });
});
