// SPIKE (MathLive i CAS): midlertidig test, ikke en del av suiten på sikt. Bygger korpuset
// ui/src/cas/mathlive-corpus.json (skrives til MATHLIVE_CORPUS_OUT hvis satt) og sjekker Enter,
// fokus, taster og nettverk i komponisten med `?mathlive`.
import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { after, before, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

/**
 * `text` er dagens tekstsyntaks (fra e2e-filene). `nav` er en tastesekvens med navigasjon der den
 * naive tastingen havner feil: strenger med lengde > 1 er tastenavn, resten skrives.
 */
const CORPUS = [
  { text: "2 + 2" },
  { text: "1/3 + 1/4", nav: ["1", "/", "3", "ArrowRight", "+", "1", "/", "4"] },
  { text: "1/3+1/4" },
  { text: "(x+1)/(x-1)" },
  { text: "x^(n+1)" },
  { text: "x^n+1" },
  { text: "0,5 + 1,25" },
  { text: "Ærlig := 3" },
  { text: "år + måned" },
  { text: "Sum(k, k, 1, 10)" },
  { text: "asin(x)" },
  { text: "kosinus := 1" },
  { text: "x^2 + 1", nav: ["x", "^", "2", "ArrowRight", "+", "1"] },
  { text: "x^2 - 4", nav: ["x", "^", "2", "ArrowRight", "-", "4"] },
  { text: "2x + 1 = 7" },
  { text: "a := 5" },
  { text: "a == 3" },
  { text: "f(x) := 2x + 1" },
  { text: "f(x) := x^2 + 3", nav: ["f(x):=x", "^", "2", "ArrowRight", "+3"] },
  { text: "f'(x)" },
  { text: "f(2)" },
  { text: "Løs(x^2 = 4)", nav: ["Løs(x", "^", "2", "ArrowRight", "=4)"] },
  { text: "Løs(a x = a; x)" },
  { text: "Løs(E = 1/2 m v^2; v)" },
  { text: "Løs(p V = n R T; T)" },
  { text: "Faktoriser(x^2 - 4)" },
  { text: "Utvid((x + 2)^3)" },
  { text: "Deriver(f)" },
  { text: "Integral(x^2, 0, 1)" },
  { text: "Integral(x^x)" },
  { text: "Binomisk(10, 0.5, 3, sann)" },
  { text: "Avstand(A, B)" },
  { text: "Omkrets(T)" },
  { text: "l = {4, 4, 9}" },
  { text: "høyde := 2.5" },
  { text: "lengde · bredde" },
  { text: "x ≈ 1.41" },
  { text: "√8" },
  { text: "sqrt(8)" },
  // `|` skrevet med Shift+Backslash (US-oppsett i Playwright) mot `|` som tekst (insertText).
  { text: "|x - 2| < 3", nav: ["insertText:|", "x-2", "insertText:|", "<3"] },
  { text: "abs(x - 2) <= 3" },
  { text: "P(X ≤ 3)" },
  { text: "a ≠ 0" },
  { text: "x >= 1" },
  { text: "pi r^2" },
  { text: "sin(x)^2 + cos(x)^2" },
  { text: "2^(n + 1)", nav: ["2", "^", "n+1", "ArrowRight"] },
  { text: "$1 + 1" },
  { text: "f(x) := x^2 - 1, x < -1; 1 - x^2, x >= -1" },
];

/** Skriv sekvensen tast for tast i feltet med fokus. Tegn som ikke er på tastaturet går som insertText. */
async function typeKeys(page, keys) {
  for (const key of keys) {
    if (key.startsWith("insertText:")) await page.keyboard.insertText(key.slice(11));
    else if (key.length > 1 && /^[A-Z][a-zA-Z]+$/.test(key)) await page.keyboard.press(key);
    else for (const ch of key) await page.keyboard.type(ch, { delay: 15 });
  }
}

describe("SPIKE: MathLive i CAS-komponisten", () => {
  /** Alle forespørsler siden lastet, så vi kan se at ingenting går ut av appen. */
  const requests = [];
  before(
    async () => {
      t = await start();
      t.page.on("request", (r) => requests.push(r.url()));
      await t.page.goto(`${t.url}/?mathlive`);
      await t.tabs().waitFor();
      await t.app("2D");
      try {
        await t.page.locator("math-field#cas-ny").waitFor({ state: "attached" });
      } catch (error) {
        const info = await t.page.evaluate(() => ({
          url: location.href,
          spike: document.querySelectorAll(".mathlive-spike").length,
          inputs: [...document.querySelectorAll("input[data-math]")].map((i) => i.id),
        }));
        console.log(`FEILSØK ${JSON.stringify({ info, errors: t.errors })}`);
        throw error;
      }
    },
    { timeout: 600_000 },
  );
  after(() => t?.stop());

  it("bygger korpuset tast for tast, med standardinnstillinger og med herdede", async () => {
    const page = t.page;
    // To frittstående felt: MathLives standard og innstillingene spiken bruker (`harden`).
    await page.evaluate(async () => {
      const { load, harden } = window.__mathliveSpike;
      const { MathfieldElement } = await load();
      const box = document.createElement("div");
      box.id = "ml-korpus";
      box.style.cssText =
        "position:fixed;top:0;left:0;width:600px;z-index:99999;background:white;font-size:24px";
      document.body.append(box);
      // Fire felt: MathLives standard, spikens `harden`, `harden` uten smartSuperscript, og
      // `harden` med mellomrom skrevet som `\;`.
      for (const id of ["ml-default", "ml-hard", "ml-nosup", "ml-space"]) {
        const f = new MathfieldElement();
        f.id = id;
        f.style.display = "block";
        box.append(f);
        f.mathVirtualKeyboardPolicy = "manual";
        if (id !== "ml-default") harden(f);
        if (id === "ml-nosup") f.smartSuperscript = false;
        if (id === "ml-space") {
          f.keybindings = [
            ...f.keybindings,
            { key: "[Space]", ifMode: "math", command: ["insert", "\\;"] },
          ];
        }
      }
    });
    const read = async (id, keys) => {
      await page.evaluate((id) => (document.getElementById(id).value = ""), id);
      await page.locator(`#${id}`).click();
      await page.waitForFunction((id) => document.activeElement?.id === id, id);
      await typeKeys(page, keys);
      // MathLive tegner etter tastetrykket; les når verdien har stått stille en stund.
      let last;
      for (;;) {
        await page.waitForTimeout(60);
        const value = await page.evaluate((id) => document.getElementById(id).value, id);
        if (value === last) return value;
        last = value;
      }
    };
    const entries = [];
    for (const { text, nav } of CORPUS) {
      // `typeKeys` skriver teksten ett tegn om gangen.
      const naive = [text];
      const entry = {
        text,
        keys: text,
        latexDefault: await read("ml-default", naive),
        latex: await read("ml-hard", naive),
        latexNoSmartSuperscript: await read("ml-nosup", naive),
        latexSpaceKept: await read("ml-space", naive),
      };
      if (nav) {
        entry.navKeys = nav;
        entry.navLatexDefault = await read("ml-default", nav);
        entry.navLatex = await read("ml-hard", nav);
      }
      entries.push(entry);
    }
    const out = process.env.MATHLIVE_CORPUS_OUT;
    const json = `${JSON.stringify({ mathlive: "0.111.4", entries }, null, 2)}\n`;
    if (out) writeFileSync(out, json);
    console.log(`KORPUS ${json}`);
    await page.evaluate(() => document.getElementById("ml-korpus").remove());
    assert.equal(entries.length, CORPUS.length);
  });

  it("komponisten: Enter sender, svaret kommer, fokus blir i feltet", async () => {
    const page = t.page;
    const field = page.locator("math-field#cas-ny");
    await field.click();
    await page.waitForFunction(() => document.activeElement?.id === "cas-ny");
    await page.keyboard.type("2+3", { delay: 15 });
    await page.waitForFunction(() => document.getElementById("cas-ny").dataset.latex === "2+3");
    await page.keyboard.press("Enter");
    await t.until(async () => (await t.casRows())[0]?.output?.text === "5", "svaret 5");
    const state = await page.evaluate(() => ({
      active: document.activeElement?.localName,
      id: document.activeElement?.id,
      value: document.getElementById("cas-ny")?.value,
      name: document.getElementById("cas-ny")?.getAttribute("aria-label"),
    }));
    console.log(`ETTER-ENTER ${JSON.stringify(state)}`);
  });

  it("taster: Escape, backslash, pil opp og MathKeyboard", async () => {
    const page = t.page;
    const field = page.locator("math-field#cas-ny");
    const latex = () => page.evaluate(() => document.getElementById("cas-ny").value);
    const report = {};
    await field.click();
    await page.evaluate(() => (document.getElementById("cas-ny").value = ""));
    await page.keyboard.type("\\");
    report.backslash = await latex();
    await page.keyboard.press("Escape");
    report.etterEscape = await latex();
    await page.evaluate(() => (document.getElementById("cas-ny").value = "\\frac{1}{2}"));
    await page.keyboard.press("ArrowUp");
    report.pilOppFokus = await page.evaluate(() => ({
      tag: document.activeElement?.localName,
      id: document.activeElement?.id,
      name: document.activeElement?.getAttribute("aria-label"),
    }));
    // Skjermtastaturet: åpne og trykk x, a² og √.
    await field.click();
    await page.evaluate(() => (document.getElementById("cas-ny").value = ""));
    await page.getByRole("button", { name: "Matematisk tastatur" }).first().click();
    const keys = page.locator("section.keyboard[data-keyboard]");
    await keys.waitFor();
    await keys.getByRole("button", { name: "x", exact: true }).click();
    await keys.getByRole("button", { name: "I andre", exact: true }).click();
    await keys.getByRole("button", { name: "Kvadratrot", exact: true }).click();
    await page.keyboard.type("8");
    report.tastatur = await latex();
    report.fokusEtterTastatur = await page.evaluate(() => document.activeElement?.id);
    console.log(`TASTER ${JSON.stringify(report)}`);
    assert.match(report.tastatur, /^x\^2\\sqrt\{?8\}?$/);
  });

  it("norsk tastaturoppsett (CDP), MathLives tastebindinger, fill() og skjermbilde", async () => {
    const page = t.page;
    const report = {};
    // Bindingene MathLive har for taster vi selv bruker, eller som bytter til LaTeX-modus.
    report.bindinger = await page.evaluate(() =>
      document
        .getElementById("cas-ny")
        .keybindings.filter((k) => /enter|escape|alt|cmd|ctrl|backslash|\\|up|down|f2/i.test(k.key))
        .map((k) => `${k.key}${k.ifMode ? `[${k.ifMode}]` : ""} → ${JSON.stringify(k.command)}`),
    );
    // Norsk Mac-oppsett: tegnet (`key`) og den fysiske tasten (`code`) sendes som ekte tastetrykk.
    const NB = [
      ["'", "Backslash"],
      ["*", "Backslash", 8],
      ["+", "Minus"],
      ["-", "Slash"],
      ["<", "Backquote"],
      [">", "Backquote", 8],
      ["|", "Digit7", 1],
      ["/", "Digit7", 8],
      ["(", "Digit8", 8],
      [")", "Digit9", 8],
      ["=", "Digit0", 8],
      ["æ", "Quote"],
      ["ø", "Semicolon"],
      ["å", "BracketLeft"],
    ];
    const cdp = await page.context().newCDPSession(page);
    const field = page.locator("math-field#cas-ny");
    report.norsk = {};
    for (const [key, code, modifiers = 0] of NB) {
      await field.click();
      await page.evaluate(() => (document.getElementById("cas-ny").value = "a"));
      await page.evaluate(() =>
        document.getElementById("cas-ny").executeCommand("moveToMathfieldEnd"),
      );
      await cdp.send("Input.dispatchKeyEvent", {
        type: "keyDown",
        key,
        code,
        text: key,
        modifiers,
      });
      await cdp.send("Input.dispatchKeyEvent", { type: "keyUp", key, code, modifiers });
      await page.keyboard.type("b", { delay: 15 });
      await page.waitForTimeout(60);
      report.norsk[`${key} (${code})`] = await page.evaluate(
        () => document.getElementById("cas-ny").value,
      );
      await page.keyboard.press("Escape");
    }
    // Playwrights fill() mot math-feltet (dagens e2e-hjelper `casEnter` bruker fill).
    await page.evaluate(() => (document.getElementById("cas-ny").value = ""));
    report.fill = await field
      .fill("2+3", { timeout: 3000 })
      .then(() => page.evaluate(() => document.getElementById("cas-ny").value))
      .catch((error) => `feil: ${String(error.message).split("\n")[0]}`);
    // Skjermbilde: en brøk i komponisten under raden med svaret.
    await page.evaluate(
      () => (document.getElementById("cas-ny").value = "\\frac{1}{3}+\\frac{1}{4}"),
    );
    const shot = process.env.MATHLIVE_SHOT;
    if (shot) await page.locator(".cas, main").first().screenshot({ path: shot });
    console.log(`NORSK ${JSON.stringify(report)}`);
  });

  it("ingen forespørsler ut av appen; fonter fra appen", async () => {
    const origin = new URL(t.url).origin;
    const outside = requests.filter((u) => !u.startsWith(origin) && !u.startsWith("data:"));
    const fonts = requests.filter((u) => /KaTeX_|mathlive|\.wav/.test(u));
    console.log(`NETT ${JSON.stringify({ outside, fonts })}`);
    assert.deepEqual(outside, []);
  });
});
