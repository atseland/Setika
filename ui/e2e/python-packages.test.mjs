// Pakkene lastes i bakgrunnen når Python er klar; en kjøring som trenger en pakke som ikke er
// lastet ennå, venter synlig på den, og Stopp virker under ventingen.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { start } from "./python-harness.mjs";

let app;
before(async () => (app = await start()));
after(() => app?.stop());

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
const packages = async () => ((await app.panel().getAttribute("data-packages")) ?? "").split(",");
const status = () => app.page.locator(".python-phase-text");

/** Siden på nytt, med scipy-hjulet bremset så ventingen er lett å treffe. */
async function slowScipy(wait = () => sleep(3000)) {
  await app.page.route("**/scipy-*.whl", async (route) => {
    await wait();
    await route.continue();
  });
  await app.page.reload();
  await app.idle();
  await app.app("Python");
  await app.ready();
}

test("numpy, matplotlib og scipy lastes i bakgrunnen uten at noen trykker Kjør", async () => {
  await app.page.waitForFunction(
    () =>
      ["numpy", "matplotlib", "scipy"].every((p) =>
        document.querySelector(".python-panel")?.dataset.packages?.split(",").includes(p),
      ),
    null,
    { timeout: 120_000 },
  );
  assert.equal(app.errors.length, 0);
});

test("oppvarmingen av matplotlib synes ikke og lekker ikke inn i elevens kjøring", async () => {
  await app.page.locator('.python-panel[data-warmed="true"]').waitFor({ timeout: 120_000 });
  await app.setCode(
    'import matplotlib\nimport matplotlib.pyplot as plt\nprint("figurer", plt.get_fignums())\nprint("rc", matplotlib.rcParams["lines.linewidth"] == matplotlib.rcParamsDefault["lines.linewidth"])',
  );
  await app.run();
  await app.finished();
  const text = await app.output().innerText();
  assert.match(text, /figurer \[\]/);
  assert.match(text, /rc True/);
  assert.equal(await app.output().locator(".python-figure").count(), 0);
  assert.equal(app.errors.length, 0);
});

test("en kjøring som kommer mens matplotlib varmes opp, venter og kan stoppes", async () => {
  await app.page.reload();
  await app.idle();
  await app.app("Python");
  await app.ready();
  await app.setCode('import sys\nprint("start")\nwhile True:\n    pass');
  // Kjør så snart matplotlib er lastet: oppvarmingen går da i workeren, og kjøringen står bak den.
  await app.page.waitForFunction(
    () =>
      document.querySelector(".python-panel")?.dataset.packages?.split(",").includes("matplotlib"),
    null,
    { timeout: 120_000 },
  );
  await app.run();
  await app.page.getByRole("button", { name: "Stopp", exact: true }).click();
  await app.finished();
  assert.equal(await app.panel().getAttribute("data-phase"), "stopped");
  await app.page.locator('.python-panel[data-warmed="true"]').waitFor({ timeout: 120_000 });
  await app.setCode(
    'import matplotlib.pyplot as plt\nplt.plot([1, 2], [1, 4])\nplt.show()\nprint("etter")',
  );
  await app.run();
  await app.finished();
  assert.match(await app.output().innerText(), /etter/);
  assert.equal(await app.output().locator(".python-figure").count(), 1);
});

test("Kjør før pakken er lastet viser «Laster scipy …» og gir så riktig resultat", async () => {
  await slowScipy();
  await app.setCode(
    "from scipy.stats import linregress\nprint(round(linregress([1, 2, 3], [2, 4, 6]).slope, 3))",
  );
  await app.run();
  await status()
    .filter({ hasText: /Laster .*scipy/ })
    .waitFor({ timeout: 10_000 });
  await app.finished();
  assert.match(await app.output().innerText(), /2\.0/);
  assert.ok((await packages()).includes("scipy"));
  assert.doesNotMatch(await status().innerText(), /Laster/);
});

test("Stopp av elevkode under bakgrunnslasting lar scipy fullføre", async () => {
  await slowScipy();
  await app.setCode('print("start")\nwhile True:\n    pass');
  await app.run();
  await app.output().getByText("start", { exact: false }).first().waitFor();
  await app.page.getByRole("button", { name: "Stopp", exact: true }).click();
  await app.finished();
  await app.setCode("import scipy, numpy, packaging.version\nprint('klar')");
  await app.run();
  await app.finished();
  assert.match(await app.output().innerText(), /^klar/m);
});

test("pandas kan lese og summere en tabell uten nett", async () => {
  await app.setCode("import pandas as pd\nprint(pd.DataFrame({'pris': [5, 7]})['pris'].sum())");
  await app.run();
  await app.finished();
  assert.match(await app.output().innerText(), /^12\s/);
});

test("Stopp mens kjøringen venter på en pakke", async () => {
  const gate = Promise.withResolvers();
  await slowScipy(() => gate.promise);
  await app.setCode('import scipy\nprint("skal ikke vises")');
  await app.run();
  await status()
    .filter({ hasText: /Laster .*scipy/ })
    .waitFor({ timeout: 10_000 });
  try {
    await app.page.getByRole("button", { name: "Stopp", exact: true }).click();
    await app.finished();
  } finally {
    gate.resolve();
  }
  assert.match(await app.output().innerText(), /Stoppet/);
  // Koden kjøres ikke når pakken er ferdig, og en ny kjøring virker.
  await app.page.waitForFunction(
    () => document.querySelector(".python-panel")?.dataset.packages?.split(",").includes("scipy"),
    null,
    { timeout: 120_000 },
  );
  assert.doesNotMatch(await app.output().innerText(), /skal ikke vises/);
  await app.setCode("import scipy\nprint('ok')");
  await app.run();
  await app.finished();
  assert.match(await app.output().innerText(), /^ok/m);
});
