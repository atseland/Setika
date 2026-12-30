// Grensesnittet: tilstander, kjørestripe, skjermleserkanal, tastatur, feilkort og navneforslag.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { start } from "./python-harness.mjs";

let app;
before(async () => (app = await start({ editorClock: true })));
after(() => app?.stop());

const panel = () => app.page.locator(".python-panel");
const runButton = () => app.runButton();
const stopButton = () => app.page.getByRole("button", { name: "Stopp", exact: true });
const phase = () => panel().getAttribute("data-phase");

async function runCode(code) {
  await app.setCode(code);
  await app.run();
  await app.finished();
}

/** Skriv i editoren som en elev, tegn for tegn. */
async function type(text) {
  await app.page.keyboard.type(text, { delay: 20 });
}

// D343: ▶ og ■ er kvadratiske ikonknapper først i kodehodet; ■ er grå når ingenting kjører, og
// resultathodet har bare status og Tøm.
test("▶ og ■ først i kodehodet: ■ virker bare mens programmet går; Tøm er aria-disabled uten utskrift", async () => {
  assert.equal(await phase(), "ready");
  const head = app.page.locator(".python-head");
  const first = head.locator("button").first();
  assert.equal(await first.getAttribute("aria-label"), "Kjør");
  assert.match(await first.getAttribute("title"), /^Kjør \(.+\)$/);
  assert.equal(await head.locator("button").nth(1).getAttribute("aria-label"), "Stopp");
  assert.equal(await runButton().getAttribute("aria-disabled"), "false");
  assert.equal(await stopButton().getAttribute("aria-disabled"), "true");
  // «Kjør main.py» er borte fra resultathodet.
  assert.equal(await app.page.locator(".python-strip").getByRole("button").count(), 1);
  assert.equal(await app.page.getByText("main.py").count(), 0);
  assert.match(await app.output().innerText(), /Trykk ▶ eller .+ for å kjøre programmet\./s);
  assert.equal(
    await app.page.getByRole("button", { name: "Tøm", exact: true }).getAttribute("aria-disabled"),
    "true",
  );
  await app.setCode('print("start")\nwhile True:\n    pass');
  await app.run();
  await app.output().getByText("start").waitFor();
  assert.equal(await phase(), "running");
  assert.equal(await runButton().getAttribute("aria-disabled"), "true");
  assert.equal(await stopButton().getAttribute("aria-disabled"), "false");
  await stopButton().click();
  await app.finished();
  assert.equal(await phase(), "stopped");
  assert.equal(await stopButton().getAttribute("aria-disabled"), "true");
  assert.equal(await app.page.locator(".python-phase-text").innerText(), "Stoppet på linje 3");
});

test("sluttlinjen sier hvor lang tid kjøringen tok", async () => {
  await runCode('print("hei")');
  assert.equal(await phase(), "done");
  assert.match(await app.output().innerText(), /Ferdig på \d+(\.\d)? s/);
});

test("resultatfeltet er ikke en live region; skjermleseren får en dosert kanal", async () => {
  assert.equal(await app.output().getAttribute("aria-live"), null);
  assert.equal(await app.output().getAttribute("role"), "region");
  await runCode('print("en")\nprint("to")');
  await app
    .spoken()
    .filter({ hasText: /Ferdig\. 2 linjer\./ })
    .waitFor();
});

test("mye utskrift oppsummeres for skjermleseren", async () => {
  await app.setCode('for i in range(50):\n    print("linje", i)\nimport time\ntime.sleep(1)');
  await app.run();
  await app
    .spoken()
    .filter({ hasText: /50 nye linjer\. Siste: linje 49/ })
    .waitFor();
  await app.finished();
});

test("feil leses som varsel, og Gå til linje flytter markøren dit", async () => {
  await runCode("radius = 2\nprint(3.14 * raduis**2)");
  assert.equal(await phase(), "error");
  await app
    .alerted()
    .filter({ hasText: /Feil på linje 2\. Python kjenner ikke navnet «raduis»/ })
    .waitFor();
  const text = await app.output().innerText();
  assert.match(text, /Mente du radius\?/);
  await app.page.getByRole("button", { name: "Gå til linje 2" }).click();
  assert.equal(await app.page.locator(".cm-activeLine").innerText(), "print(3.14 * raduis**2)");
  assert.ok(await app.page.locator(".cm-content").evaluate((el) => el === document.activeElement));
});

test("feil i en fil programmet selv har skrevet, har ingen «Gå til linje» eller rettknapp", async () => {
  await runCode(
    'with open("hjelp.py", "w") as f:\n    f.write("radius = 2\\nprint(raduis)\\n")\nimport hjelp',
  );
  assert.equal(await phase(), "error");
  const card = app.page.locator(".python-error");
  assert.match(await card.innerText(), /Mente du radius\?/);
  assert.equal(await card.getByRole("button").count(), 0);
});

test("smalt vindu: kortene stables og er aldri bredere enn panelet", async () => {
  try {
    await app.page.setViewportSize({ width: 820, height: 900 });
    await runCode(
      'import matplotlib.pyplot as plt\nplt.plot([1, 2])\nplt.show()\nprint("lang" * 400)',
    );
    const boxes = await app.page.evaluate(() =>
      [".python-panel", ".python-code-card", ".python-result-card", ".python-run"].map((s) => {
        const { left, right, top } = document.querySelector(s).getBoundingClientRect();
        return { left, right, top };
      }),
    );
    const [whole, code, result, run] = boxes;
    for (const box of [code, result, run]) {
      assert.ok(box.left >= whole.left - 1 && box.right <= whole.right + 1, JSON.stringify(boxes));
    }
    assert.ok(result.top > code.top, "resultatet står under koden");
  } finally {
    await app.page.setViewportSize({ width: 1440, height: 900 });
  }
});

test("vanlige feil får norsk forklaring; ukjente bare Pythons melding", async () => {
  await runCode(
    'alder = input("Alder? ") if False else "15"\nprint("Om ett år: " + int(alder) + 1)',
  );
  assert.match(await app.output().innerText(), /Tekst og tall kan ikke legges sammen/);
  await runCode('raise LookupError("noe rart")');
  const text = await app.output().innerText();
  assert.match(text, /Feil på linje 1/);
  await app.page.getByText("Vis feilmeldingen fra Python").click();
  assert.match(await app.output().innerText(), /LookupError: noe rart/);
});

test("arket merkes når koden endres etter en kjøring", async () => {
  await runCode('print("a")');
  assert.equal(await app.page.locator(".python-stale").count(), 0);
  await app.page.locator(".cm-content").click();
  await app.page.keyboard.press("End");
  await type(" ");
  await app.page.locator(".python-stale").waitFor();
});

test("tastatur: Ctrl/⌘+Enter kjører, Ctrl/⌘+. stopper", async () => {
  await app.setCode('print("start")\nwhile True:\n    pass');
  const runs = Number(await panel().getAttribute("data-runs"));
  await app.page.keyboard.press("ControlOrMeta+Enter");
  await app.output().getByText("start").waitFor();
  await app.page.keyboard.press("ControlOrMeta+Period");
  await panel()
    .and(app.page.locator(`[data-runs="${runs + 1}"]`))
    .waitFor();
  assert.equal(await phase(), "stopped");
});

test("tastatur: F6 går mellom editor, ▶ og resultat; Alt+F8 til feillinjen", async () => {
  await runCode("x = 1\ny = x +\nprint(y)");
  await app.page.locator(".cm-content").click();
  await app.page.keyboard.press("F6");
  assert.equal(
    await app.page.evaluate(() => document.activeElement?.classList.contains("python-run")),
    true,
  );
  await app.page.keyboard.press("F6");
  assert.equal(
    await app.page.evaluate(() => document.activeElement?.classList.contains("python-console")),
    true,
  );
  await app.page.keyboard.press("F6");
  assert.ok(await app.page.locator(".cm-content").evaluate((el) => el === document.activeElement));
  await app.page.keyboard.press("Shift+F6");
  assert.equal(
    await app.page.evaluate(() => document.activeElement?.classList.contains("python-console")),
    true,
  );
  await app.page.keyboard.press("Alt+F8");
  assert.equal(await app.page.locator(".cm-activeLine").innerText(), "y = x +");
});

test("Escape og deretter Tab flytter fokus ut av editoren; ellers gir Tab innrykk", async () => {
  await app.setCode("if True:\nprint(1)");
  await app.page.locator(".cm-line").nth(1).click();
  await app.page.keyboard.press("Home");
  await app.page.keyboard.press("Tab");
  assert.equal(await app.page.locator(".cm-line").nth(1).innerText(), "    print(1)");
  await app.page.keyboard.press("Escape");
  await app.page.keyboard.press("Tab");
  assert.equal(
    await app.page.locator(".cm-content").evaluate((el) => el === document.activeElement),
    false,
  );
});

test("navneforslag kommer etter en pause; Enter gir ny linje, Tab velger", async () => {
  await app.setCode("");
  await app.page.locator(".cm-content").click();
  await type("pri");
  const list = app.page.locator(".cm-tooltip-autocomplete");
  await list.waitFor();
  assert.match(await list.innerText(), /print/);
  await app.page.keyboard.press("Enter");
  const lines = (await app.page.locator(".cm-line").allInnerTexts()).map((l) => l.trim());
  assert.deepEqual(lines, ["pri", ""]);
  // Enter lukker lista; vent på det, så ventingen under ikke treffer den gamle lista.
  await list.waitFor({ state: "detached" });
  await type("pri");
  await list.getByText("print").first().waitFor();
  // CodeMirror godtar ikke et forslag de første 75 ms etter at lista åpnes (interactionDelay).
  await app.page.clock.runFor(150);
  await app.page.keyboard.press("Tab");
  assert.equal(await app.page.locator(".cm-line").nth(1).innerText(), "print");
});

test("navneforslag: elevens egne navn, Escape lukker til neste ord", async () => {
  await app.setCode("");
  await app.page.locator(".cm-content").click();
  await type("hastighet = 3\nhas");
  const list = app.page.locator(".cm-tooltip-autocomplete");
  await list.waitFor();
  assert.match(await list.innerText(), /hastighet/);
  await app.page.keyboard.press("Escape");
  await type("t");
  await app.page.clock.runFor(500);
  assert.equal(await list.count(), 0);
});

test("navneforslag foreslår aldri kodemaler", async () => {
  await app.setCode("");
  await app.page.locator(".cm-content").click();
  await type("fo");
  const list = app.page.locator(".cm-tooltip-autocomplete");
  await list.waitFor();
  const options = await list.locator("li").allInnerTexts();
  assert.ok(
    options.every((o) => !o.includes("in ") && !o.includes(":")),
    options.join(" | "),
  );
});

test("skriftstørrelsen i kode og resultat følger den globale tekststørrelsen", async () => {
  const size = (sel) =>
    app.page
      .locator(sel)
      .first()
      .evaluate((el) => getComputedStyle(el).fontSize);
  assert.equal(
    await panel().evaluate((el) => getComputedStyle(el).getPropertyValue("--code-size").trim()),
    "17px",
  );
  assert.equal(await size(".cm-content"), "17px");
  assert.equal(await size(".python-console"), "17px");
});

test("ingen feil i konsollen", () => {
  assert.deepEqual(app.errors, []);
});
