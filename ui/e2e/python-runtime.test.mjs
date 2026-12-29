// Python-kjøringen ende til ende: utskrift, input(), Stopp, plott, feil og pakker.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { start } from "./python-harness.mjs";

let app;
before(async () => (app = await start()));
after(() => app?.stop());

/** Utskriften med den tekniske feilmeldingen åpnet (den ligger bak «Vis feilmeldingen fra Python»). */
async function fullText() {
  await app
    .output()
    .evaluate((el) => el.querySelectorAll("details").forEach((d) => (d.open = true)));
  return app.output().innerText();
}

async function runCode(code) {
  await app.setCode(code);
  await app.run();
  await app.finished();
  return fullText();
}

test("vinduet er isolert, så delt minne finnes", async () => {
  assert.equal(await app.page.evaluate(() => globalThis.crossOriginIsolated), true);
});

test("print vises i rekkefølge", async () => {
  const text = await runCode('for i in range(3):\n    print("linje", i)\nprint("ferdig")');
  assert.match(text, /linje 0\nlinje 1\nlinje 2\nferdig/);
});

test("hver kjøring starter med tomt navnerom", async () => {
  await runCode("hemmelig = 42");
  const text = await runCode("print(hemmelig)");
  assert.match(text, /NameError/);
});

test("utskrift på stdout og stderr, figurer og input() kommer i programmets rekkefølge", async () => {
  await app.setCode(
    `import sys
import matplotlib.pyplot as plt
print("en")
print("to", file=sys.stderr)
print("tre")
plt.plot([1, 2])
plt.show()
print("fire")
navn = input("fem? ")
print("seks")`,
  );
  await app.run();
  const field = app.page.getByRole("textbox", { name: "fem?" });
  await field.fill("svar");
  await field.press("Enter");
  await app.finished();
  const parts = await app
    .output()
    .evaluate((el) =>
      [...el.querySelectorAll(".python-stdout, .python-stderr, img")].map((e) =>
        e.tagName === "IMG" ? "figur" : e.textContent.trim(),
      ),
    );
  assert.deepEqual(parts.slice(0, 5), ["en", "to", "tre", "figur", "fire\nfem?"]);
  assert.equal(parts.at(-1), "seks");
});

test("en evig løkke med print() lar siden svare, og Stopp virker raskt", async () => {
  await app.setCode('i = 0\nwhile True:\n    i += 1\n    print("x", i)');
  await app.run();
  await app.output().getByText("Eldre utskrift er fjernet.").waitFor();
  // Siden svarer mens programmet skriver.
  const waits = await app.page.evaluate(async () => {
    const waits = [];
    for (let i = 0; i < 30; i++) {
      const from = performance.now();
      await new Promise((done) => setTimeout(done, 50));
      waits.push(performance.now() - from - 50);
    }
    return waits;
  });
  assert.ok(Math.max(...waits) < 1000, `siden stod stille: ${Math.max(...waits)} ms`);
  const from = Date.now();
  await app.page.getByRole("button", { name: "Stopp", exact: true }).click();
  await app.finished();
  const took = Date.now() - from;
  // Under grensen der workeren startes på nytt (2 s): Python ble avbrutt, og alt er vist.
  assert.ok(took < 2000, `Stopp tok ${took} ms`);
  // Utskriften er kuttet foran, ved en hel linje, og henger sammen til slutten.
  const { lines, chars } = await app.output().evaluate((el) => {
    const text = [...el.querySelectorAll(".python-stdout")].map((e) => e.textContent).join("");
    return { lines: text.trimEnd().split("\n"), chars: text.length };
  });
  assert.ok(chars <= 200_000, `${chars} tegn`);
  const numbers = lines.map((line) => Number(/^x (\d+)$/.exec(line)?.[1]));
  // Den siste linjen kan være avbrutt.
  for (let k = 1; k < numbers.length - 1; k++) assert.equal(numbers[k], numbers[k - 1] + 1);
});

test("det som er skrevet før en stille løkke, vises med en gang", async () => {
  await app.setCode('print("start")\nwhile True:\n    pass');
  await app.run();
  await app.output().getByText("start", { exact: true }).waitFor({ timeout: 5000 });
  await app.page.getByRole("button", { name: "Stopp", exact: true }).click();
  await app.finished();
});

test("input() venter på svar fra eleven", async () => {
  await app.setCode('navn = input("Hva heter du? ")\nprint("Hei,", navn)');
  await app.run();
  const field = app.page.getByRole("textbox", { name: "Hva heter du?" });
  await field.fill("Ada");
  await field.press("Enter");
  await app.finished();
  const text = await app.output().innerText();
  assert.match(text, /Hva heter du\?\s*\n\s*Ada\s*\n+\s*Hei, Ada/);
});

test("«Ferdig på» regner ikke med tiden programmet venter på svar", async () => {
  await app.setCode('navn = input("Navn: ")\nprint("Hei,", navn)');
  await app.run();
  const field = app.page.getByRole("textbox", { name: "Navn:" });
  await field.waitFor();
  await new Promise((done) => setTimeout(done, 2500));
  await field.fill("Ada");
  await field.press("Enter");
  await app.finished();
  const took = (await app.output().innerText()).match(/Ferdig på ([\d,.]+) s/);
  assert.ok(took, "fant ikke «Ferdig på»");
  assert.ok(Number(took[1].replace(",", ".")) < 1, `Ferdig på ${took[1]} s`);
});

test("Stopp avbryter en uendelig løkke uten å starte Python på nytt", async () => {
  // Et merke på sys-modulen overlever bare hvis det er samme Python-tolk etter Stopp.
  await app.setCode('import sys\nsys._skolepy_merke = 123\nprint("start")\nwhile True:\n    pass');
  await app.run();
  await app.output().getByText("start").waitFor();
  await app.page.getByRole("button", { name: "Stopp", exact: true }).click();
  await app.finished();
  assert.match(await app.output().innerText(), /Stoppet av deg på linje [45]/);
  assert.match(
    await runCode('import sys\nprint("merke", getattr(sys, "_skolepy_merke", None))'),
    /merke 123/,
  );
});

test("Stopp mens programmet venter på input()", async () => {
  await app.setCode('input("Svar: ")\nprint("skal ikke vises")');
  await app.run();
  await app.answerField().waitFor();
  await app.page.getByRole("button", { name: "Stopp", exact: true }).click();
  await app.finished();
  const text = await app.output().innerText();
  assert.match(text, /Stoppet av deg på linje 1/);
  assert.doesNotMatch(text, /skal ikke vises/);
});

test("feil viser linjen i elevens kode", async () => {
  const text = await runCode("a = 1\nb = 2\nprint(c)");
  assert.match(text, /Python kjenner ikke navnet «c»/);
  assert.match(text, /Gå til linje 3/);
  assert.match(text, /NameError: name 'c' is not defined/);
  assert.doesNotMatch(text, /_skolepy|pyodide/);
  assert.equal(await app.page.locator(".cm-error-line").count(), 1);
  assert.equal(await app.page.locator(".cm-error-line").innerText(), "print(c)");
});

test("syntaksfeil markerer riktig linje", async () => {
  const text = await runCode('print("ok")\nif True\n    print(1)');
  assert.match(text, /Det mangler et kolon/);
  assert.match(text, /SyntaxError: expected ':'/);
  assert.equal(await app.page.locator(".cm-error-line").innerText(), "if True");
});

test("matplotlib gir ett bilde per show(), mellom utskriftene", async () => {
  await runCode(
    [
      "import matplotlib.pyplot as plt",
      'print("før")',
      "plt.plot([1, 2, 3], [1, 4, 9])",
      "plt.show()",
      'print("mellom")',
      "plt.plot([1, 2, 3], [3, 2, 1])",
    ].join("\n"),
  );
  const images = app.output().locator(".python-figure img");
  assert.equal(await images.count(), 2);
  const order = await app
    .output()
    .evaluate((el) =>
      [...el.querySelectorAll(".python-el, .python-figure")].map((c) =>
        c.tagName === "FIGURE" ? "FIG" : c.textContent.trim(),
      ),
    );
  assert.deepEqual(order.slice(0, 4), ["før", "FIG", "mellom", "FIG"]);
  const loaded = await images.first().evaluate((img) => img.complete && img.naturalWidth > 0);
  assert.ok(loaded);
});

test("pakker som ikke er med, gir en vanlig ModuleNotFoundError", async () => {
  const text = await runCode("import sklearn");
  assert.match(text, /Modulen «sklearn» finnes ikke her/);
  assert.match(text, /ModuleNotFoundError/);
});

test("feil som først kommer når figuren tegnes, gir et vanlig feilkort", async () => {
  await app.setCode(
    'import matplotlib.pyplot as plt\nplt.plot([1, 2], [1, 2])\nplt.title("$x^$")\nprint("før")',
  );
  await app.run();
  await app.finished();
  assert.equal(await app.page.locator(".python-panel").getAttribute("data-phase"), "error");
  const text = await fullText();
  assert.match(text, /før/);
  assert.match(text, /ParseSyntaxException|ValueError/);
  assert.doesNotMatch(text, /PythonError/);
});

test("savefig gir ingen advarsler eleven ikke kan gjøre noe med", async () => {
  await app.setCode(
    'import matplotlib.pyplot as plt\nplt.plot([1, 2], [1, 2])\nplt.title("Graf")\nplt.savefig("g.png")\nprint("ok")',
  );
  await app.run();
  await app.finished();
  const text = await app.output().innerText();
  assert.doesNotMatch(text, /Warning/);
  assert.match(text, /ok/);
});

test("ingen feil i konsollen", () => {
  assert.deepEqual(app.errors, []);
});
