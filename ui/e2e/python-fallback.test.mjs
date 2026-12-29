// Uten COOP/COEP finnes ikke delt minne: Stopp starter Python på nytt, og input() gir en tydelig feil.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { start } from "./python-harness.mjs";

let app;
before(async () => (app = await start({ isolated: false })));
after(() => app?.stop());

test("vinduet er ikke isolert", async () => {
  assert.equal(await app.page.evaluate(() => globalThis.crossOriginIsolated), false);
});

test("print virker", async () => {
  await app.setCode('print("hei")');
  await app.run();
  await app.finished();
  assert.match(await app.output().innerText(), /hei/);
});

test("input() gir en feilmelding i stedet for å henge", async () => {
  await app.setCode('input("Svar: ")');
  await app.run();
  await app.finished();
  await app
    .output()
    .evaluate((el) => el.querySelectorAll("details").forEach((d) => (d.open = true)));
  const text = await app.output().innerText();
  assert.match(text, /Programmet kan ikke spørre om svar her/);
  assert.match(text, /RuntimeError: input\(\) is not available/);
});

test("Stopp starter Python på nytt, og neste kjøring virker", async () => {
  await app.setCode('import sys\nsys._skolepy_merke = 123\nprint("start")\nwhile True:\n    pass');
  await app.run();
  await app.output().getByText("start").waitFor();
  await app.page.getByRole("button", { name: "Stopp", exact: true }).click();
  await app.finished();
  assert.match(await app.output().innerText(), /Stoppet av deg/);
  await app.ready();
  await app.setCode('import sys\nprint("merke", getattr(sys, "_skolepy_merke", None))');
  await app.run();
  await app.finished();
  // Ny Python-tolk: merket fra forrige kjøring er borte.
  assert.match(await app.output().innerText(), /merke None/);
});

// Låser siden seg, svarer den aldri; tidsgrensen gjør det til en feil.
test("en evig løkke med print() lar siden svare, og Stopp virker", {
  timeout: 60_000,
}, async () => {
  await app.setCode('i = 0\nwhile True:\n    i += 1\n    print("x", i)');
  await app.run();
  await app.output().getByText("Eldre utskrift er fjernet.").waitFor();
  const longest = await app.page.evaluate(async () => {
    let longest = 0;
    for (let i = 0; i < 30; i++) {
      const from = performance.now();
      await new Promise((done) => setTimeout(done, 50));
      longest = Math.max(longest, performance.now() - from - 50);
    }
    return longest;
  });
  assert.ok(longest < 1000, `siden stod stille: ${longest} ms`);
  await app.page.getByRole("button", { name: "Stopp", exact: true }).click();
  await app.finished();
  await app.ready();
});
