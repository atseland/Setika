// B1 på Linux (WebKitGTK, Wayland): vindusbytte midt i inntastingen med ekte vindusbytte og ekte
// tastetrykk. `vindusbytte.test.mjs` sender bytte-hendelsene selv; her tar et annet vindu (zenity)
// fokus fra appen i en headless mutter, og tastene kommer fra et virtuelt tastatur (linux/tastatur.py).
// Testen kjører bare under `sh e2e-app/linux/e2e.sh`, som setter opp mutter, tastaturet og E2E_LINUX_TASTER.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { appendFileSync } from "node:fs";
import { after, before, describe, it } from "node:test";
import { MOD, startApp } from "./app.mjs";

const FIFO = process.env.E2E_LINUX_TASTER;
const skip = process.platform !== "linux" || !FIFO ? "bare under e2e-app/linux/e2e.sh" : false;

let app;
let b;

const until = (what, check, timeout = 30_000) =>
  b.waitUntil(check, { timeout, timeoutMsg: `ventet på: ${what}`, interval: 100 });
const tab = (name) => b.$(`//*[@role="tab"][normalize-space()="${name}"]`);
const output = () =>
  b.execute(() =>
    (document.querySelector(".probability-value output")?.textContent ?? "").replace(/\s/g, ""),
  );
const hasFocus = () => b.execute(() => document.hasFocus());
/** Ekte tastetrykk fra det virtuelle tastaturet (tegn, eller `key <navn>`). */
const typeReal = (text) => appendFileSync(FIFO, `type ${text}\n`);
const keyReal = (name) => appendFileSync(FIFO, `key ${name}\n`);

/** Logger bytte-hendelsene som nettsiden ser, i rekkefølge, med hva de gjelder. */
const startLog = () =>
  b.execute(() => {
    window.__log = [];
    if (window.__logOn) return;
    window.__logOn = true;
    const who = (t) =>
      t === window ? "window" : t === document ? "document" : t.id || t.localName || "?";
    for (const type of ["change", "blur", "focus", "focusin", "focusout"])
      window.addEventListener(type, (e) => window.__log.push(`${type}:${who(e.target)}`), true);
    document.addEventListener("visibilitychange", () =>
      window.__log.push(`visibilitychange:${document.visibilityState}`),
    );
  });
const readLog = () => b.execute(() => window.__log.slice());

let other;
/** Et ekte vindu fra et annet program tar fokus fra appen. */
async function switchAway() {
  await startLog();
  other = spawn("zenity", ["--info", "--text=Et annet vindu", "--timeout=120"], {
    stdio: "ignore",
  });
  await until("appen mister fokus", async () => !(await hasFocus()));
}
/** Det andre vinduet lukkes, og fokus går tilbake til appen. */
async function switchBack() {
  other.kill();
  await until("appen får fokus tilbake", hasFocus);
  // `focus` på feltet kommer litt etter `focus` på vinduet.
  await b.pause(300);
}

describe("vindusbytte med ekte vindu og ekte taster (WebKitGTK på Linux)", { skip }, () => {
  before(
    async () => {
      app = await startApp();
      b = app.browser;
      await until("appen har fokus", hasFocus);
    },
    { timeout: 120_000 },
  );
  after(() => {
    other?.kill();
    return app?.stop();
  });

  it("aksenavnet blir stående i boksen ved vindusbytte og lagres med Enter", async () => {
    const box = await b.$('.axis-name[data-axis="x"] button');
    await box.waitForDisplayed();
    await box.click();
    await (await b.$('.axis-name[data-axis="x"] input')).waitForDisplayed();
    typeReal("tid");
    await until(
      "teksten står i boksen",
      async () => (await (await b.$('.axis-name[data-axis="x"] input')).getValue()) === "tid",
    );
    await switchAway();
    const during = await readLog();
    console.log("aksenavn, bytte bort:", JSON.stringify(during));
    assert.equal(await (await b.$('.axis-name[data-axis="x"] input')).getValue(), "tid");
    assert.ok(
      !during.some((e) => e.startsWith("change")),
      `vindusbyttet ga change: ${during.join(", ")}`,
    );
    await switchBack();
    console.log("aksenavn, hele rekkefølgen:", JSON.stringify(await readLog()));
    assert.equal(await (await b.$('.axis-name[data-axis="x"] input')).getValue(), "tid");
    keyReal("Enter");
    await until(
      "navnet lagres",
      async () => (await (await b.$('.axis-name[data-axis="x"] button')).getText()) === "tid",
    );
  });

  it("sannsynlighetsfeltet beholder teksten ved vindusbytte og sender inn med Enter", async () => {
    await (await tab("Sannsynlighet")).click();
    const field = await b.$("#probability-n");
    await field.waitForDisplayed();
    await until("svaret vises", async () => (await output()) !== "");
    const before = await output();
    await field.click();
    await b.keys([MOD, "a"]);
    typeReal("17");
    await until("17 står i feltet", async () => (await field.getValue()) === "17");
    await switchAway();
    const during = await readLog();
    console.log("sannsynlighet, bytte bort:", JSON.stringify(during));
    assert.equal(await output(), before, "vindusbyttet sendte inn parameteren");
    assert.equal(await field.getValue(), "17");
    assert.ok(!during.some((e) => e.startsWith("change")), `change: ${during.join(", ")}`);
    await switchBack();
    console.log("sannsynlighet, hele rekkefølgen:", JSON.stringify(await readLog()));
    assert.equal(await output(), before, "retur sendte inn parameteren");
    assert.equal(await field.getValue(), "17");
    assert.equal(await b.execute(() => document.activeElement?.id), "probability-n");
    keyReal("Enter");
    await until("Enter sender inn", async () => (await output()) !== before);
  });

  it("en regnearkcelle beholder halvferdig tekst ved vindusbytte", async () => {
    await (await tab("Regneark")).click();
    const cell = await b.$('[data-cell="A1"]');
    await cell.waitForDisplayed();
    await cell.click();
    typeReal("=12+");
    await until(
      "teksten står i cellen",
      async () => (await b.execute(() => document.activeElement.value)) === "=12+",
    );
    await switchAway();
    console.log("regneark, bytte bort:", JSON.stringify(await readLog()));
    assert.equal(await b.execute(() => document.activeElement.value), "=12+");
    await switchBack();
    console.log("regneark, hele rekkefølgen:", JSON.stringify(await readLog()));
    assert.equal(await b.execute(() => document.activeElement.value), "=12+");
    typeReal("3");
    keyReal("Enter");
    await until("cellen viser 15", async () => (await cell.getText()) === "15");
  });
});
