// Tekstsvar med matte i besvarelsen (D341): Ctrl+M og «Sett inn matte» lager en formel der markøren
// står, to mellomrom går ut av den, Esc går ett nivå ut, og formlene lagres som LaTeX i teksten.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("Tekstsvar", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const sheet = () => t.page.locator(".answer-sheet");
  const open = async () => {
    await t.page.getByRole("button", { name: "Besvarelse", exact: true }).click();
    await sheet().waitFor();
    await t.idle();
  };
  const field = (letter) =>
    sheet().getByRole("textbox", { name: `Svar på ${letter})`, exact: true });
  const box = (letter) =>
    sheet()
      .locator(".ta-box")
      .filter({
        has: t.page.getByRole("textbox", { name: `Svar på ${letter})`, exact: true }),
      });
  const modeIs = (letter, mode) =>
    t.until(async () => (await box(letter).getAttribute("data-mode")) === mode, `tilstand ${mode}`);
  const stored = async (letter) =>
    (await t.rpc("delivery_view")).tasks[0].sections.find((s) => s.letter === letter)?.answer;
  const storedIs = async (letter, text) => {
    try {
      await t.until(async () => (await stored(letter)) === text, `lagret «${text}»`);
    } catch {
      assert.equal(await stored(letter), text);
    }
  };

  it("Ctrl+M lager en formel, to mellomrom går ut, og svaret lagres som LaTeX", async () => {
    await t.casTypeAll("a)", "2 + 3");
    await open();
    await modeIs("a", "done");
    await field("a").click();
    await modeIs("a", "text");
    await t.page.keyboard.type("Svaret er ");
    await t.page.keyboard.press("ControlOrMeta+m");
    await modeIs("a", "math");
    const hint = sheet().locator(".ta-hint");
    await hint.waitFor();
    assert.match(await hint.innerText(), /mellomrom/);
    await t.page.keyboard.type("x^2");
    await t.page.keyboard.type("  ");
    await modeIs("a", "text");
    await t.page.keyboard.type("og mer.");
    await storedIs("a", "Svaret er \\(x^2\\) og mer.");
    // Esc går ut av teksten; svaret vises ferdig med formelen satt.
    await t.page.keyboard.press("Escape");
    await modeIs("a", "done");
    const math = box("a").locator(".ta-math");
    assert.equal(await math.count(), 1);
    assert.equal(await math.getAttribute("data-latex"), "x^2");
    assert.equal(await math.locator("math").count(), 1, "formelen er satt med MathML");
  });

  it("knappen «Sett inn matte» og Esc går ett nivå ut om gangen", async () => {
    await t.casTypeAll("a)", "1 + 1");
    await open();
    await field("a").click();
    await t.page.keyboard.type("Brøken ");
    await box("a")
      .getByRole("button", { name: /^Sett inn matte/ })
      .click();
    await modeIs("a", "math");
    await box("a").getByRole("button", { name: "Brøk", exact: true }).click();
    await t.page.keyboard.type("1");
    await t.page.keyboard.press("ArrowDown");
    await t.page.keyboard.type("2");
    await t.page.keyboard.press("Escape");
    await modeIs("a", "text");
    // → på slutten av en formel går også ut.
    await t.page.keyboard.press("ControlOrMeta+m");
    await modeIs("a", "math");
    await t.until(
      () => t.page.evaluate(() => document.activeElement?.tagName === "MATH-FIELD"),
      "formelen har fokus",
    );
    await t.page.keyboard.type("y");
    await t.page.keyboard.press("ArrowRight");
    await modeIs("a", "text");
    await t.page.keyboard.press("Escape");
    await modeIs("a", "done");
    await storedIs("a", "Brøken \\(\\frac12\\)\\(y\\)");
  });

  it("Esc på en tom formel lar markøren stå der den var", async () => {
    await t.casTypeAll("a)", "2 + 3");
    await open();
    await field("a").click();
    await t.page.keyboard.type("Svaret er ");
    await t.page.keyboard.press("ControlOrMeta+m");
    await modeIs("a", "math");
    await t.until(
      () => t.page.evaluate(() => document.activeElement?.tagName === "MATH-FIELD"),
      "formelen har fokus",
    );
    await t.page.keyboard.press("Escape");
    await modeIs("a", "text");
    await t.page.keyboard.type("5.");
    await storedIs("a", "Svaret er 5.");
  });

  it("klikk i teksten lukker formelen, og det som skrives, havner der eleven klikket", async () => {
    await t.casTypeAll("a)", "2 + 3");
    await open();
    await field("a").click();
    await t.page.keyboard.type("Svaret er ");
    await t.page.keyboard.press("ControlOrMeta+m");
    await t.until(
      () => t.page.evaluate(() => document.activeElement?.tagName === "MATH-FIELD"),
      "formelen har fokus",
    );
    await t.page.keyboard.type("y");
    await field("a").click({ position: { x: 2, y: 6 } });
    await modeIs("a", "text");
    await t.page.keyboard.type("A");
    await storedIs("a", "ASvaret er \\(y\\)");
  });

  it("tegn skrevet rett etter Ctrl+M havner i formelen", async () => {
    await t.casTypeAll("a)", "2 + 3");
    await open();
    await field("a").click();
    await t.page.keyboard.press("ControlOrMeta+m");
    await t.page.keyboard.type("z");
    await modeIs("a", "math");
    await t.page.keyboard.press("Escape");
    await storedIs("a", "\\(z\\)");
  });

  it("en formel som fantes, og tegn skrevet før MathLive er klar, står når eleven går ut", async () => {
    await t.casTypeAll("a)", "2 + 3");
    await open();
    await field("a").click();
    await t.page.keyboard.type("Svaret er ");
    await t.page.keyboard.press("ControlOrMeta+m");
    await modeIs("a", "math");
    await t.page.keyboard.type("x^2");
    await t.page.keyboard.press("Escape");
    await storedIs("a", "Svaret er \\(x^2\\)");
    // Klikk på formelen, et tegn og fokus ut i samme oppgave: åpningen venter ennå på MathLive.
    const leaveWhileOpening = (typed) =>
      t.page.evaluate((typed) => {
        const edit = document.querySelector(".answer-sheet .ta-edit");
        const span = edit.querySelector(".ta-math");
        span.click();
        for (const data of typed)
          edit.dispatchEvent(
            new InputEvent("beforeinput", {
              inputType: "insertText",
              data,
              bubbles: true,
              cancelable: true,
            }),
          );
        edit.blur();
      }, typed);
    await field("a").click();
    await leaveWhileOpening("");
    await modeIs("a", "done");
    await field("a").click();
    await t.page.keyboard.press("ControlOrMeta+End");
    await t.page.keyboard.type(".");
    await storedIs("a", "Svaret er \\(x^2\\).");
    await field("a").click();
    await leaveWhileOpening("+1");
    await storedIs("a", "Svaret er \\(x^2+1\\).");
  });

  it("en skråstrek i teksten lagres slik at den ikke starter en formel", async () => {
    await t.casTypeAll("a)", "1 + 1");
    await open();
    await field("a").click();
    await t.page.keyboard.type("a\\(b");
    await storedIs("a", "a\\\\(b");
    await t.page.keyboard.press("Escape");
    await modeIs("a", "done");
    assert.equal(await box("a").locator(".ta-math").count(), 0);
    assert.equal(await field("a").innerText(), "a\\(b");
  });

  it("en oppgave uten bokstaver har et eget tekstsvar (PLs valg Q1)", async () => {
    await t.casTypeAll("2 + 3");
    await open();
    const own = sheet().getByRole("textbox", { name: "Tekstsvar til Oppgave 1", exact: true });
    await own.click();
    await t.page.keyboard.type("Fem.");
    await t.until(
      async () => (await t.rpc("delivery_view")).tasks[0].sections[0]?.answer === "Fem.",
      "lagret",
    );
  });

  it("en oppgave som ikke er valgt, kan redigeres uten å bytte fane", async () => {
    await t.casTypeAll("a)", "1 + 1");
    await t.page.getByRole("button", { name: "Ny oppgave", exact: true }).click();
    await t.idle();
    await t.casTypeAll("a)", "2 + 2");
    await open();
    const first = sheet().locator(".answer-task").first();
    await first.getByRole("textbox", { name: "Svar på a)", exact: true }).click();
    await t.page.keyboard.type("Første oppgave.");
    await t.page.keyboard.press("Escape");
    await t.until(
      async () => (await t.rpc("delivery_view")).tasks[0].sections[0]?.answer === "Første oppgave.",
      "lagret i oppgave 1",
    );
    assert.equal((await t.rpc("delivery_view")).tasks[1].sections[0]?.answer, "");
    const selected = t.page
      .getByRole("tablist", { name: "Oppgave", exact: true })
      .getByRole("tab", { name: "Oppgave 2", exact: true });
    assert.equal(await selected.getAttribute("aria-selected"), "true", "fanen er ikke byttet");
  });

  it("en tom besvarelse sier at det ikke er deloppgaver ennå", async () => {
    await open();
    await sheet().getByText("Ingen deloppgaver ennå.", { exact: true }).waitFor();
  });
});
