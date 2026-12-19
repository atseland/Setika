// KR3 og KR9 (docs/udir-krav.md): webappen henter ingenting fra andre domener og setter ingen
// informasjonskapsler, fra sidelast gjennom en CAS-rad, Python med numpy, matplotlib og scipy, og
// Pyodides forhåndshenting. Byggesjekken (scripts/check-offsite.mjs) leser tekstfilene; denne ser
// det nettleseren faktisk ber om, også fra .wasm og .whl.
// Bygget serveres under `/v/V26/`, som en låst versjon (KR4, D353), så testen viser også at alt
// hentes relativt til siden: ingen forespørsel går utenfor den stien.
// Kjøres med `pnpm -C ui e2e:web e2e/web-domene.test.mjs`; utenfor webmodus hoppes fila over.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { after, before, describe, it } from "node:test";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";
import { WEB } from "./harness.mjs";

const ui = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const BASE = "/v/V26/";

describe("Webappen holder seg i eget domene", {
  skip: !WEB && "bare i webmodus (E2E_WEB=1)",
}, () => {
  let server;
  let url;

  before(async () => {
    const dist = process.env.E2E_DIST ?? join(ui, "dist-web");
    server = spawn(
      process.execPath,
      [join(ui, "scripts/serve-web.mjs"), "--dist", dist, "--port", "0", "--stdin", "--base", BASE],
      { stdio: ["pipe", "pipe", "inherit"] },
    );
    url = await new Promise((done, failed) => {
      server.once("error", failed);
      createInterface({ input: server.stdout }).on("line", (line) => {
        if (line.startsWith("listening ")) done(line.slice("listening ".length));
      });
    });
  });
  after(() => server?.stdin.end());

  it("ingen forespørsel ut av domenet eller ut av /v/V26/, og ingen informasjonskapsler", async () => {
    const browser = await chromium.launch({
      headless: true,
      executablePath: process.env.CHROME_PATH || undefined,
    });
    try {
      const context = await browser.newContext({ locale: "nb-NO" });
      const origin = new URL(url).origin;
      const offsite = [];
      const cookies = [];
      const outside = [];
      context.on("request", (request) => {
        const target = request.url();
        if (/^(data|blob):/.test(target)) return;
        const { origin: from, pathname } = new URL(target);
        if (from !== origin) offsite.push(target);
        else if (!pathname.startsWith(BASE)) outside.push(pathname);
      });
      context.on("response", async (response) => {
        if ((await response.headerValue("set-cookie")) !== null) cookies.push(response.url());
      });
      const page = await context.newPage();
      const errors = [];
      page.on("pageerror", (e) => errors.push(String(e)));
      // Det CSP-en stopper, når aldri nettet og gir ingen forespørsel; nettleseren melder det i konsollen.
      page.on("console", (m) => {
        if (/Content Security Policy/.test(m.text())) offsite.push(m.text());
      });
      await page.goto(url);
      await page.getByRole("tablist").first().waitFor();
      await page.waitForFunction(() => window.__setikaIdle);
      await page.evaluate(() => window.__setikaIdle());

      const row = await page.evaluate(() =>
        window.__setikaRpc("cas_eval", { row: 1, text: "Løs(x^2 = 4)", mode: "exact", request: 1 }),
      );
      assert.ok(JSON.stringify(row).includes("2"), JSON.stringify(row));

      await page.getByRole("tab", { name: "Python", exact: true }).click();
      await page.locator('.python-panel[data-phase="ready"]').waitFor({ timeout: 120_000 });
      await page.locator(".cm-content").click();
      await page.evaluate((text) => {
        const data = new DataTransfer();
        data.setData("text/plain", text);
        document
          .querySelector(".cm-content")
          .dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true }));
      }, "import numpy, scipy.stats\nimport matplotlib.pyplot as plt\nplt.plot([1, 2])\nplt.show()\nprint('ferdig', scipy.stats.norm.cdf(0))");
      await page.locator(".python-head").getByRole("button", { name: "Kjør", exact: true }).click();
      await page.locator(".python-console").getByText("ferdig 0.5").waitFor({ timeout: 180_000 });
      // Forhåndshentingen (web/pyodidePrefetch.ts) er ferdig eller stoppet når Python er startet.
      await page.waitForFunction(
        () =>
          /^(done|stopped|failed)$/.test(document.documentElement.dataset.pyodidePrefetch ?? ""),
        null,
        { timeout: 120_000 },
      );

      assert.deepEqual(offsite, [], "forespørsler ut av domenet");
      assert.deepEqual(outside, [], `forespørsler utenfor ${BASE}`);
      assert.deepEqual(cookies, [], "svar med Set-Cookie");
      assert.deepEqual(await context.cookies(), [], "informasjonskapsler i nettleseren");
      assert.equal(await page.evaluate(() => document.cookie), "");
      assert.deepEqual(errors, [], "feil i siden");
    } finally {
      await browser.close();
    }
  });
});
