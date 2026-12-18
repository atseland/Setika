// Klikk på svar (D342): en flate i et CAS-svar setter inn verdien som ren tekst ved markøren, et
// klikk ellers i svaret setter inn hele svaret, og tastaturet (Alt+↑, ←/→, Enter, Esc) gjør det
// samme uten mus. I et tekstsvar blir verdien en ferdig formel.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("Klikk på svar", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const answer = (row) => t.casLine(row).locator(".svar .result-answer").first();
  const flate = (row, n) => answer(row).locator("[data-part]").nth(n);
  const bottom = async () => t.field();
  const announced = (pattern) =>
    t.until(
      async () => pattern.test(await t.page.locator("[data-announcer]").textContent()),
      `opplest ${pattern}`,
    );

  it("flaten setter inn verdien ved markøren, og et klikk ellers hele svaret", async () => {
    await t.casType("Løs(x^2 + x = 0)");
    const field = await bottom();
    await field.fill("2+");
    await flate(1, 0).click();
    let seen;
    await t
      .until(async () => (seen = await field.inputValue()) === "2+-1", "verdien satt inn")
      .catch(() => assert.equal(seen, "2+-1"));
    // Rammen vises bare under pekeren.
    const outline = () =>
      flate(1, 1).evaluate((el) => getComputedStyle(el).outlineStyle !== "none");
    await t.page.mouse.move(0, 0);
    assert.equal(await outline(), false, "ingen ramme uten peker");
    await flate(1, 1).hover();
    assert.equal(await outline(), true, "ramme under pekeren");
    // Klikk på `x =` (ikke en flate) gir hele svaret.
    await field.fill("");
    const box = await answer(1).boundingBox();
    await t.page.mouse.click(box.x + 4, box.y + box.height / 2);
    await t.until(
      async () =>
        (await field.inputValue()) === "x=-1∨x=0" || /x\s*=\s*-1/.test(await field.inputValue()),
      "hele svaret satt inn",
    );
    // Raden som ble klikket, er ikke blitt valgt: feltet nederst er fortsatt i bruk.
    await field.press("Enter");
    await t.until(async () => (await t.casRows()).length === 2, "ny rad fra det innsatte");
    assert.equal((await t.casRows())[1].error, null);
  });

  it("dra markerer tekst uten å sette inn", async () => {
    await t.casType("{1, -2, 3/4}");
    const field = await bottom();
    await field.fill("");
    const box = await answer(1).boundingBox();
    await t.page.mouse.move(box.x + 2, box.y + box.height / 2);
    await t.page.mouse.down();
    await t.page.mouse.move(box.x + box.width - 2, box.y + box.height / 2, { steps: 5 });
    await t.page.mouse.up();
    await t.idle();
    assert.equal(await field.inputValue(), "");
    const selected = await t.page.evaluate(() => document.getSelection()?.toString() ?? "");
    assert.notEqual(selected.trim(), "", "teksten er markert");
  });

  it("tastaturet: Alt+↑, → og Enter, med skjermlesertekst", async () => {
    await t.casType("Løs(x^2 + x = 0)");
    await t.casType("1 + 1");
    const field = await bottom();
    await field.fill("3+");
    await field.press("Alt+ArrowUp");
    // Raden over er rad 2: hele svaret, uten flater.
    await t.until(
      async () => (await t.casLine(2).locator(".svar-markert").count()) === 1,
      "rad 2 markert",
    );
    await announced(/hele svaret/);
    await t.page.keyboard.press("ArrowUp");
    await t.until(
      async () => await answer(1).evaluate((el) => el.classList.contains("svar-markert")),
      "hele svaret på rad 1 markert",
    );
    await t.page.keyboard.press("ArrowRight");
    await t.until(
      async () => await flate(1, 0).evaluate((el) => el.classList.contains("svar-markert")),
      "løsning 1 markert",
    );
    await announced(/løsning 1 av 2/);
    await t.page.keyboard.press("ArrowRight");
    await announced(/løsning 2 av 2/);
    await t.page.keyboard.press("Enter");
    await t.until(async () => (await field.inputValue()) === "3+0", "løsning 2 satt inn");
    assert.equal(await t.page.locator(".svar-markert").count(), 0);
    // Esc avbryter uten å sette inn.
    await field.press("Alt+ArrowUp");
    await t.until(async () => (await t.page.locator(".svar-markert").count()) === 1, "markert");
    await t.page.keyboard.press("Escape");
    assert.equal(await t.page.locator(".svar-markert").count(), 0);
    assert.equal(await field.inputValue(), "3+0");
  });

  it("i et tekstsvar blir verdien en ferdig formel", async () => {
    await t.casTypeAll("a)", "Løs(x^2 = 2)");
    await t.page.getByRole("button", { name: "Besvarelse", exact: true }).click();
    const sheet = t.page.locator(".answer-sheet");
    await sheet.waitFor();
    await t.idle();
    const text = sheet.getByRole("textbox", { name: "Svar på a)", exact: true });
    await text.click();
    await t.page.keyboard.type("Løsningen er ");
    const part = sheet.locator(".d-result [data-part]").nth(1);
    await part.click();
    const stored = async () =>
      (await t.rpc("delivery_view")).tasks[0].sections.find((s) => s.letter === "a")?.answer;
    await t.until(
      async () => (await stored()) === "Løsningen er \\(\\sqrt{2}\\)",
      "formelen er lagret",
    );
    // Alt+↑ i tekstsvaret henter fra raden over i samme deloppgave.
    await text.click();
    await t.page.keyboard.press("End");
    await t.page.keyboard.type(" og ");
    await t.page.keyboard.press("Alt+ArrowUp");
    await t.page.keyboard.press("ArrowRight");
    await t.page.keyboard.press("Enter");
    await t.until(
      async () => /og \\\(-\\sqrt\{2\}\\\)/.test((await stored()) ?? ""),
      "løsning 1 satt inn som formel",
    );
  });

  it("betingelsen under svaret setter ikke inn noe", async () => {
    await t.casType("Løs(x^2 = a; x)");
    const field = await bottom();
    await field.fill("");
    await t.casLine(1).locator(".result-condition").click();
    await t.idle();
    assert.equal(await field.inputValue(), "", "betingelsen satte inn");
    // Løsningen ved siden av er en flate.
    await flate(1, 0).click();
    await t.until(async () => (await field.inputValue()) !== "", "løsningen satt inn");
    assert.doesNotMatch(await field.inputValue(), /gjelder|≥|>=/);
  });

  it("med Lineær matematikk finner klikket og tastaturet svarene", async () => {
    const view = t.page.getByRole("button", { name: "Visning", exact: true });
    const linear = async () => {
      await t.press(view);
      await t.press(t.page.getByRole("switch", { name: "Lineær matematikk" }));
      await t.page.keyboard.press("Escape");
    };
    await linear();
    try {
      await t.casType("Løs(x^2 + x = 0)");
      await t.casType("1 + 1");
      assert.equal(await answer(1).locator(".math").count(), 0, "svaret er tekst");
      const field = await bottom();
      await field.fill("2+");
      await flate(1, 1).click();
      await t.until(async () => (await field.inputValue()) === "2+0", "verdien satt inn");
      await field.press("Alt+ArrowUp");
      await t.page.keyboard.press("ArrowUp");
      await t.page.keyboard.press("ArrowRight");
      await announced(/løsning 1 av 2/);
      await t.page.keyboard.press("Enter");
      await t.until(async () => (await field.inputValue()) === "2+0-1", "løsning 1 satt inn");
      // Betingelsen står etter svaret, utenfor klikkflaten, og «når» bare én gang.
      await t.casType("Løs(x^2 = a; x)");
      const shown = await t.casLine(3).locator(".svar output").innerText();
      assert.match(shown, /gjelder når a/);
      assert.doesNotMatch(shown, /når når/);
      assert.doesNotMatch(await answer(3).innerText(), /gjelder/);
    } finally {
      await linear();
    }
  });

  it("en åpen formel i tekstsvaret får verdien ved klikk, som med tastaturet", async () => {
    await t.casTypeAll("a)", "Løs(x^2 = 2)");
    await t.page.getByRole("button", { name: "Besvarelse", exact: true }).click();
    const sheet = t.page.locator(".answer-sheet");
    await sheet.waitFor();
    await t.idle();
    const text = sheet.getByRole("textbox", { name: "Svar på a)", exact: true });
    await text.click();
    await t.page.keyboard.type("Svar: ");
    await sheet.getByRole("button", { name: /^Sett inn matte/ }).click();
    await sheet.locator("math-field").waitFor();
    await t.page.keyboard.type("x=");
    await sheet.locator(".d-result [data-part]").nth(1).click();
    // Formelen er fortsatt åpen og har fått verdien.
    await t.page.keyboard.press("Escape");
    const stored = async () =>
      (await t.rpc("delivery_view")).tasks[0].sections.find((s) => s.letter === "a")?.answer;
    // MathLive skriver `\sqrt2`; poenget er at det er én formel.
    const one = /^Svar: \\\(x=\\sqrt\{?2\}?\\\)$/;
    let seen;
    await t
      .until(async () => one.test((seen = await stored()) ?? ""), "én formel")
      .catch(() => assert.match(seen ?? "", one));
  });

  it("etter en formel i tekstsvaret går verdien i CAS-feltet", async () => {
    await t.casTypeAll("a)", "Løs(x^2 + x = 0)");
    await t.page.getByRole("button", { name: "Besvarelse", exact: true }).click();
    const sheet = t.page.locator(".answer-sheet");
    await sheet.waitFor();
    await t.idle();
    await sheet.getByRole("textbox", { name: "Svar på a)", exact: true }).click();
    await t.page.keyboard.type("Svar: ");
    await sheet.getByRole("button", { name: /^Sett inn matte/ }).click();
    await sheet.locator("math-field").waitFor();
    await t.page.keyboard.type("x");
    await t.page.keyboard.press("Escape");
    await t.page.getByRole("button", { name: "Arbeid", exact: true }).click();
    await t.idle();
    // Formelen var feltet tastene sist gikk til; verdien skal likevel i CAS-feltet nederst.
    await flate(2, 0).click();
    const field = await bottom();
    let seen;
    await t
      .until(async () => (seen = await field.inputValue()) === "-1", "verdien i CAS-feltet")
      .catch(() => assert.equal(seen, "-1"));
  });

  it("radmenyen fra svaret: «Definisjonsmengde …» gir malen", async () => {
    await t.casTypeAll("f(x):=x^2", "1 + 1");
    await answer(1).click({ button: "right" });
    await t.press(
      t.page
        .getByRole("menu", { name: "Meny for rad 1", exact: true })
        .getByRole("menuitem", { name: "Definisjonsmengde …", exact: true }),
    );
    await t.page.keyboard.type("0");
    await t.page.keyboard.press("Tab");
    await t.page.keyboard.type("5");
    await t.page.keyboard.press("Enter");
    await t.until(async () => /,/.test((await t.casRows())[0]?.input ?? ""), "definisjonsmengden");
    assert.equal((await t.casRows())[0].input, "f(x):=x^2,0≤x≤5");
  });

  // Sist: bytter til grafikkfeltet.
  it("et verktøy som velger rader, bruker hele klikket", async () => {
    await t.app("2D");
    await t.casTypeAll("f(x):=x^2-4", "g(x):=x+2");
    const field = await bottom();
    await field.fill("4+");
    await t.page
      .getByRole("toolbar", { name: "Matematikk og konstruksjon" })
      .getByRole("button", { name: "Flere varianter for Graf", exact: true })
      .click();
    await t.page
      .getByRole("menu", { name: "Graf", exact: true })
      .getByRole("menuitem", { name: "Skjæring", exact: true })
      .click();
    // Klikket på en flate i svaret velger raden og setter ikke inn verdien.
    await flate(2, 0).click();
    await t.idle();
    assert.equal(await field.inputValue(), "4+", "verdien ble satt inn");
    await flate(1, 0).click();
    await t.until(
      async () => /^Skjæring\((f, g|g, f)\)$/.test((await t.casRows())[2]?.input ?? ""),
      "skjæring",
    );
    assert.equal(await (await bottom()).inputValue(), "4+");
  });
});
