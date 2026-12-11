// Skjermbilder av hovedflatene i den ekte appen (WKWebView), lyst tema, standard vindusstørrelse.
// Brukes til UI-review fra bilder (orkestratorens UI-runder). Ikke en test: kjøres gjennom køen med
//   pnpm -C ui skjermbilder:app [mappe]
// Standardmappe: ui/e2e-app/skjermbilder/ui-review/. Samme eksempelinnhold hver gang, så rundene
// kan sammenlignes.
import { mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { assertWebviewVisible, casSet, startApp, SHOTS } from "./app.mjs";

const dir = path.resolve(process.argv[2] ?? path.join(SHOTS, "ui-review"));
mkdirSync(dir, { recursive: true });

const app = await startApp();
const b = app.browser;
const until = (what, check, timeout = 30_000) =>
  b.waitUntil(check, { timeout, timeoutMsg: `ventet på: ${what}`, interval: 100 });
const tab = (name) =>
  b.$(
    `//*[@role="tablist"][@aria-label="Arbeidsområde"]//*[@role="tab"][normalize-space()="${name}"]`,
  );
const savedRows = () =>
  b.execute(() => document.querySelectorAll('[aria-label^="CAS-inntasting for rad "]').length - 1);

async function type(text) {
  const row = (await savedRows()) + 1;
  await casSet(b, row, text);
  await b.keys("Enter");
  await until(`rad ${row} «${text}» lagret`, async () => (await savedRows()) >= row);
}

async function settle() {
  await b.execute(() => document.activeElement?.blur?.());
  // To animasjonsrammer og litt tid til grafikken (3D finjusterer etter en stund).
  await b.execute(
    () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))),
  );
  await b.pause(600);
}

async function shot(name) {
  const file = path.join(dir, `${name}.png`);
  writeFileSync(file, Buffer.from(await b.takeScreenshot(), "base64"));
  console.log(`skjermbilde: ${file}`);
}

/** Kjør ett steg; en feil i ett steg stopper ikke de andre bildene. */
async function step(name, fn) {
  try {
    await fn();
  } catch (error) {
    console.error(`steg ${name} feilet: ${error.message}`);
  }
}

try {
  await (await b.$('[data-cas-row="1"]')).waitForDisplayed({ timeout: 60_000 });
  await assertWebviewVisible(b);
  // Lyst tema er hovedtemaet (mørkt er sekundært); appen følger ellers systemet.
  const scheme = process.env.UI_REVIEW_THEME ?? "light";
  await b.execute((t) => localStorage.setItem("skolecas.theme", t), scheme);
  await b.execute(() => location.reload());
  await b.pause(1500);
  await (await b.$('[data-cas-row="1"]')).waitForDisplayed({ timeout: 60_000 });
  await until("temaet", () =>
    b.execute((t) => document.documentElement.dataset.theme === t, scheme),
  );
  const names = (
    await b.execute(() =>
      [
        ...document.querySelectorAll('[role="tablist"][aria-label="Arbeidsområde"] [role="tab"]'),
      ].map((t) => t.textContent.trim()),
    )
  ).filter(Boolean);
  console.log(`faner: ${names.join(", ")}`);
  const casTab = names[0];

  await step("cas-tom", async () => {
    await settle();
    await shot("01-cas-tom");
  });

  await step("cas", async () => {
    for (const text of [
      "f(x) = x^2 - 2",
      "g(x) = sin(x)",
      "h(x) := x^3 - 3x",
      "Derivert(h)",
      "Løs(h(x) = 0)",
      "A = (1, 2)",
    ])
      await type(text);
    await settle();
    await shot("02-cas");
  });

  await step("cas-aktiv", async () => {
    await (await b.$('[data-cas-row="7"]')).click();
    await b.pause(400);
    await shot("03-cas-skriver");
  });

  for (const [i, name] of names.entries()) {
    if (name === casTab) continue;
    await step(name, async () => {
      await (await tab(name)).click();
      await b.pause(500);
      if (name === "3D") {
        await type("f(x, y) = (x^2 - y^2) / 8 - 2");
        await type("M = (-2, 2, 2)");
        await type("k = Kule(M, 1.5)");
        await b.pause(1500);
      }
      if (name === "Regneark") {
        const cells = [
          ["A1", "x"],
          ["B1", "y"],
          ["A2", "1"],
          ["B2", "3"],
          ["A3", "2"],
          ["B3", "5"],
          ["A4", "3"],
          ["B4", "8"],
          ["A5", "=Sum(B2:B4)"],
        ];
        for (const [cell, text] of cells) {
          await (await b.$(`[data-cell="${cell}"]`)).click();
          await b.keys(text);
          await b.keys("Enter");
        }
      }
      if (name === "Kalkulator") {
        for (const text of ["1/3 + 1/4", "sin(30°)", "2^10"]) {
          await (await b.$("#kalk-inn")).click();
          await b.pause(200);
          await b.keys(text);
          await b.keys("Enter");
          await b.pause(400);
        }
      }
      await settle();
      const slug = name
        .toLowerCase()
        .replace(/æ/g, "ae")
        .replace(/ø/g, "o")
        .replace(/å/g, "a")
        .replace(/[^a-z0-9]+/g, "-");
      await shot(`${String(i + 10).padStart(2, "0")}-${slug}`);
    });
  }
} finally {
  await app.stop();
}
