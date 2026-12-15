// Python som deloppgave: kode og utskrift per bokstav, og at utskriften i besvarelsen og PDF-en
// alltid hører til koden som vises (kjør, endre, kjør på nytt, bytt deloppgave, tøm koden).
import assert from "node:assert/strict";
import { after, before, beforeEach, test } from "node:test";
import { start } from "./python-harness.mjs";

let app;
before(async () => (app = await start()));
after(() => app?.stop());
beforeEach(() => app.fresh());

const page = () => app.page;
const picker = () => page().locator(".python-subtask select");
const chip = () => page().locator(".python-outdated");
const stored = (letter) => app.rpc("python_code", { letter });

/** Kjør og vent til utskriften er lagret i dokumentet. */
async function runAndStore(letter) {
  await app.run();
  await app.finished();
  await app.until(async () => (await stored(letter)).ran, "lagret utskrift");
}

/** Åpne forhåndsvisningen av PDF-en og gi teksten på sidene; tilbake til Python etterpå. */
async function previewText() {
  await app.rpc("answer_attachments", { python: true });
  await page().getByRole("button", { name: "Besvarelse", exact: true }).click();
  await page().getByRole("button", { name: "Forhåndsvis PDF", exact: true }).click();
  await page().locator(".delivery-preview .d-page").first().waitFor();
  await app.idle();
  const text = (await page().locator(".delivery-preview .d-page").allInnerTexts()).join("\n");
  await page().getByRole("button", { name: "Arbeid", exact: true }).click();
  await app.app("Python");
  return text;
}

test("kjør, endre, kjør på nytt: utskriften hører til koden, også i PDF-en", async () => {
  await picker().selectOption("a");
  await app.setCode("print('først')");
  await runAndStore("a");
  assert.equal(await chip().count(), 0);
  let text = await previewText();
  assert.match(text, /print\('først'\)/);
  assert.match(text, /Utskrift/);
  assert.match(text, /først/);
  assert.doesNotMatch(text, /endret etter siste kjøring/);

  // Endret kode uten ny kjøring: utskriften beholdes, men merkes utdatert.
  await app.setCode("print('så')");
  await chip().waitFor();
  await app.until(async () => (await stored("a")).outdated, "utdatert i Rust");
  text = await previewText();
  assert.match(text, /print\('så'\)/);
  assert.match(text, /endret etter siste kjøring/);
  assert.match(text, /først/);

  await runAndStore("a");
  await app.until(async () => (await chip().count()) === 0, "merket borte");
  text = await previewText();
  assert.doesNotMatch(text, /endret etter siste kjøring/);
  assert.match(text, /så/);
});

test("en feil som utskrift: feilmeldingen står i besvarelsen", async () => {
  await picker().selectOption("a");
  await app.setCode("print(1/0)");
  await runAndStore("a");
  const text = await previewText();
  assert.match(text, /ZeroDivisionError/);
});

test("hver deloppgave har sin egen kode, og de byttes uten å miste noe", async () => {
  await picker().selectOption("a");
  await app.setCode("x = 'A'");
  await picker().selectOption("b");
  await app.setCode("x = 'B'");
  await picker().selectOption("a");
  await app.until(
    async () => /x = 'A'/.test(await page().locator(".cm-content").innerText()),
    "a) tilbake",
  );
  assert.equal((await stored("a")).text, "x = 'A'");
  assert.equal((await stored("b")).text, "x = 'B'");
  assert.equal((await stored(null)).text, "");
});

test("tømmer eleven koden, forsvinner programmet og utskriften", async () => {
  await picker().selectOption("a");
  await app.setCode("print('bort')");
  await runAndStore("a");
  await app.setCode("");
  await app.until(async () => (await stored("a")).text === "", "programmet borte");
  assert.equal((await stored("a")).ran, false);
  const text = await previewText();
  assert.doesNotMatch(text, /bort/);
});
