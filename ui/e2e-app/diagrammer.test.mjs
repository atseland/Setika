// Diagrammene i regnearket i den ekte appen (WKWebView, WebView2, WebKitGTK): søyle, sektor, linje
// og histogram tegnes med riktige mål, og «Fil → Eksporter XLSX …» skriver ett Excel-diagram per
// diagram. Samme test kjøres i Windows-VM-en (windows/kjor.sh) og på hermes (linux/kjor.sh), der
// diagrammene ellers ikke er prøvd. Skjermbildet `skjermbilder/diagrammer.png` er til å se på.
import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { after, before, describe, it } from "node:test";
import { SHOTS, startApp } from "./app.mjs";

let app;
let b;
let out;

const until = (what, check, timeout = 30_000) =>
  b.waitUntil(check, { timeout, timeoutMsg: `ventet på: ${what}`, interval: 100 });

/** En motorkommando gjennom skallets kø, som i pdf.test.mjs. */
const engine = (command, args = {}) =>
  b.execute(
    (command, args) =>
      new Promise((resolve, reject) => {
        const tauri = window.__TAURI_INTERNALS__;
        const id = tauri.transformCallback((raw) => {
          if ("end" in raw) return;
          const m = raw.message;
          if (m.error != null) reject(new Error(JSON.stringify(m.error)));
          else resolve(m.ok ?? null);
        });
        tauri.invoke("engine", { command, args, reply: `__CHANNEL__:${id}` }).catch(reject);
      }),
    command,
    args,
  );

/** Neste fil-dialog svarer `file` (testkroken `e2e_next_path`, bare i debug-bygget). */
const nextPath = (file) =>
  b.execute((path) => window.__TAURI_INTERNALS__.invoke("e2e_next_path", { path }), file);

/** Målene på det diagram `n` har tegnet: søyler (med verktøytips), sektorer og linjer. */
const drawn = (n) =>
  b.execute((n) => {
    const chart = document.querySelectorAll(".sheet-chart")[n];
    const box = (el) => {
      const r = el.getBoundingClientRect();
      return { w: r.width, h: r.height };
    };
    return {
      bars: [...chart.querySelectorAll("rect")].filter((r) => r.querySelector("title")).map(box),
      slices: chart.querySelectorAll("path").length,
      lines: chart.querySelectorAll("polyline").length,
    };
  }, n);

const near = (a, b, what) => assert.ok(Math.abs(a / b - 1) < 0.02, `${what}: ${a} mot ${b}`);

describe("diagrammene i regnearket i den ekte appen", () => {
  before(
    async () => {
      out = mkdtempSync(path.join(tmpdir(), "setika-diagram-"));
      app = await startApp();
      b = app.browser;
    },
    { timeout: 120_000 },
  );
  after(async () => {
    await app?.stop();
    if (out) rmSync(out, { recursive: true, force: true });
  });

  it("tegner søyle, sektor, linje og histogram, og eksporterer dem til XLSX", async () => {
    await engine("sheet_paste", { cell: "A1", text: "Klasse\tAntall\nA\t3\nB\t5\nC\t2" });
    await engine("sheet_paste", { cell: "D1", text: "[0, 5>\t10\n[5, 15>\t10" });
    for (const kind of ["column", "pie", "line"]) {
      await engine("sheet_chart", { range: "A1:B4", kind });
    }
    await engine("sheet_chart", { range: "D1:E2", kind: "histogram" });
    // Panelet leser arket og diagrammene når det åpnes.
    await (await b.$('//*[@role="tab"][normalize-space()="Regneark"]')).click();
    await until("fire diagrammer", async () => (await b.$$(".sheet-chart")).length === 4);

    // Søylene står i forholdet 3 : 5 : 2, like brede.
    const column = await drawn(0);
    assert.equal(column.bars.length, 3, "tre søyler");
    near(column.bars[1].h / column.bars[0].h, 5 / 3, "B mot A");
    near(column.bars[2].h / column.bars[0].h, 2 / 3, "C mot A");
    near(column.bars[1].w, column.bars[0].w, "bredden");
    assert.equal((await drawn(1)).slices, 3, "tre sektorer");
    assert.equal((await drawn(2)).lines, 1, "én linje");
    // Histogrammet: klassen [5, 15> er dobbelt så bred og halvparten så høy som [0, 5>.
    const [a, c] = (await drawn(3)).bars;
    near(c.w / a.w, 2, "klassebredden");
    near(a.h / c.h, 2, "tettheten");

    mkdirSync(SHOTS, { recursive: true });
    await b.saveScreenshot(path.join(SHOTS, "diagrammer.png"));

    const file = path.join(out, "diagrammer.xlsx");
    await nextPath(file);
    await (
      await b.$(
        '//*[@role="toolbar"][@aria-label="Regnearkverktøy"]//button[normalize-space()="Fil" or @aria-label="Fil"]',
      )
    ).click();
    await (await b.$('//*[@role="menuitem"][normalize-space()="Eksporter XLSX …"]')).click();
    await until("Excel-filen", async () => existsSync(file) && statSync(file).size > 0);
    const bytes = readFileSync(file);
    assert.equal(bytes.subarray(0, 2).toString(), "PK", "en zip-fil");
    // Hvert diagram er en egen del i pakken (histogrammet med heltallsgrenser er et Excel-diagram).
    const charts = new Set(bytes.toString("latin1").match(/xl\/charts\/chart\d+\.xml/g));
    assert.equal(charts.size, 4, [...charts].join(", "));
  });
});
