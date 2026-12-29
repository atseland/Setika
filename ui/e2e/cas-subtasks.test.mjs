// Deloppgavemerker i CAS (B9 fase 2, docs/besvarelse.md P3 og P6, D347): `b)` alene på en rad er
// en overskrift uten svar, samme bokstav to ganger gir en melding, og Alt+D eller «Start deloppgave»
// over feltet åpner bokstavlista, der valgt bokstav legges nederst. Merkene følger angring og
// oppgavebytte.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("Deloppgavemerker i CAS", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const inputs = async () => (await t.casRows()).map((r) => r.input);
  const rowsAre = (wanted, what) =>
    t.until(async () => JSON.stringify(await inputs()) === JSON.stringify(wanted), what);
  const chip = () => t.page.locator(".cas-new-subtask");
  const list = () => t.page.getByRole("menu", { name: "Deloppgave", exact: true });
  const focusedLetter = () =>
    t.page.evaluate(
      () =>
        document.activeElement?.closest(".bokstavliste") && document.activeElement.dataset.letter,
    );
  /** Lista er åpen med `letter` markert (standardbokstaven). */
  const marked = (letter) =>
    t.until(async () => (await focusedLetter()) === letter, `${letter}) markert i lista`);
  /** Åpne lista fra knappen og se hvilken bokstav som er markert, så lukk den. */
  const chipSays = async (letter) => {
    await chip().click();
    await marked(letter);
    await t.page.keyboard.press("Escape");
    await list().waitFor({ state: "detached" });
  };
  /** Åpne lista med Alt+D fra feltet og velg standardbokstaven med Enter. */
  const altD = async (field = composer()) => {
    await field.press("Alt+KeyD");
    await list().waitFor();
    await t.page.keyboard.press("Enter");
    await list().waitFor({ state: "detached" });
  };
  const composer = () => t.field();
  /**
   * Fokuset ut av feltet, så tastene går til appen. Det ligger i mattefeltets skyggetre
   * (tastemottakeren), og MathLive gir feltet det på nytt 60 ms etter `focus()`: det slippes til
   * det har vært borte lenger enn det.
   */
  const leaveField = () =>
    t.until(
      () =>
        t.page.evaluate(async () => {
          let el = document.activeElement;
          while (el?.shadowRoot?.activeElement) el = el.shadowRoot.activeElement;
          el?.blur?.();
          await new Promise((done) => setTimeout(done, 100));
          return document.activeElement === document.body;
        }),
      "fokuset ute av feltet",
    );
  const inComposer = () =>
    t.until(
      () => t.page.evaluate(() => document.activeElement?.id === "cas-ny"),
      "markøren i feltet nederst",
    );
  it("et merke er en overskrift uten svar, og samme bokstav to ganger gir en melding", async () => {
    await t.casTypeAll("a)", "1 + 1", "A)");
    const rows = await t.casRows();
    assert.deepEqual(
      rows.map((r) => [r.subtask ?? null, r.error ?? null]),
      [
        ["a", null],
        [null, null],
        ["a", null],
      ],
    );
    assert.equal(rows[1].output.text, "2", "radene mellom regnes som før");
    for (const row of [1, 3]) {
      await t.page
        .locator(".cas-row.cas-merke")
        .nth(row === 1 ? 0 : 1)
        .waitFor();
      assert.equal(await t.casEye(row).count(), 0, `rad ${row} har ikke øye`);
      assert.equal(await t.casLine(row).locator(".svar").count(), 0, `rad ${row} har ikke svar`);
    }
    // Radnummeret teller merkene med.
    assert.equal(await t.casLine(3).locator(".nr").innerText(), "3");
    assert.match(
      await t.casLine(3).locator(".cas-subtask-again").innerText(),
      /^a\) står allerede i rad 1\./,
    );
    assert.equal(await t.casLine(1).locator(".cas-subtask-again").count(), 0);
    if (process.env.SHOTS)
      await t.page.locator(".cas-panel").screenshot({ path: process.env.SHOTS });
  });

  it("Enter rett etter valget i lista legger raden under merket, ikke over det", async () => {
    await t.casType("x + 1");
    await composer().fill("x + 2");
    await composer().press("Alt+KeyD");
    await marked("a");
    // Enter i feltet sendes rett etter valget, før motoren har svart; ingen taster går tapt.
    await t.page.keyboard.press("Enter");
    await t.page.keyboard.press("Enter");
    await rowsAre(["x + 1", "a)", "x + 2"], "merket og så raden");
    // Med musen, uten markør i en rad: feltet nederst tar tastene rett etter valget.
    await leaveField();
    await chip().click();
    await list().locator('[data-letter="b"]').click();
    await t.page.keyboard.type("1+1");
    await t.page.keyboard.press("Enter");
    await rowsAre(["x + 1", "a)", "x + 2", "b)", "1+1"], "merket b) og så raden");
    // Et nytt klikk på knappen lukker lista, og fokus går tilbake til feltet (review F3).
    await composer().press("Alt+KeyD");
    await list().waitFor();
    await chip().click();
    await list().waitFor({ state: "detached" });
    await t.page.keyboard.type("3");
    await t.until(async () => (await composer().inputValue()) === "3", "3 i feltet nederst");
  });

  it("knappen og Alt+D åpner bokstavlista: standardbokstaven, i bruk, bokstavtaster og Esc", async () => {
    await t.casOpen();
    assert.equal((await chip().innerText()).startsWith("Start deloppgave"), true);
    await chipSays("a");
    await t.casType("x + 1");
    // Et utkast i feltet nederst blir stående under merket.
    await composer().fill("2 + 2");
    await altD();
    await rowsAre(["x + 1", "a)"], "merket a)");
    assert.equal(await composer().inputValue(), "2 + 2", "utkastet");
    await inComposer();
    // a–c på papir, d i CAS: bokstavtasten velger d; etterpå er e markert og a grå «i bruk».
    await composer().press("Alt+KeyD");
    await marked("b");
    await t.page.keyboard.press("d");
    await rowsAre(["x + 1", "a)", "d)"], "d) fra bokstavtasten");
    await chip().click();
    await marked("e");
    const a = list().locator('[data-letter="a"]');
    assert.equal(await a.getAttribute("aria-disabled"), "true");
    assert.match(await a.innerText(), /i bruk/);
    assert.equal(await list().locator('[data-letter="b"]').getAttribute("aria-disabled"), null);
    assert.equal(await list().getByRole("menuitem").count(), 0, "ingen «Slett» i CAS");
    assert.equal(await list().getByText("Ingen deloppgave").count(), 0);
    // Klikk på en bokstav i bruk gjør ingenting; piltaster og Enter velger en annen.
    await a.click({ force: true });
    await marked("a");
    assert.equal(await list().count(), 1, "lista er fortsatt åpen");
    await t.page.keyboard.press("ArrowDown");
    await marked("b");
    await t.page.keyboard.press("ArrowDown");
    await marked("c");
    await t.page.keyboard.press("Enter");
    await rowsAre(["x + 1", "a)", "d)", "c)"], "c) med piltastene");
    // Esc lukker uten merke, og markøren er i feltet igjen.
    await composer().press("Alt+KeyD");
    await list().waitFor();
    await t.page.keyboard.press("Escape");
    await list().waitFor({ state: "detached" });
    await inComposer();
    assert.equal(await composer().inputValue(), "2 + 2");
    // Fra en lagret rad virker tasten også, og merket kommer nederst.
    await altD(t.casField(1));
    await rowsAre(["x + 1", "a)", "d)", "c)", "e)"], "merket fra rad 1");
  });

  it("`k)` skrevet på en rad virker etter h, og da er første ledige markert", async () => {
    await t.casTypeAll("h)", "1 + 1", "k)");
    const rows = await t.casRows();
    assert.deepEqual(
      rows.map((r) => r.subtask ?? null),
      ["h", null, "k"],
    );
    await composer().press("Alt+KeyD");
    await marked("a");
    await t.page.keyboard.press("Escape");
  });

  it("feilen på utkastet i feltet nederst flytter ned med utkastet (review F4)", async () => {
    await t.casType("x + 1");
    const row = await t.casType("x +", { rejected: true });
    assert.equal(row, 2);
    await altD();
    await rowsAre(["x + 1", "a)"], "merket");
    await t.until(async () => (await t.casError(3).count()) === 1, "feilen under feltet nederst");
    assert.equal(await t.casError(2).count(), 0, "ikke på overskriften");
    assert.equal(await composer().inputValue(), "x +");
  });

  it("utkastet i en tom logg står under merket etter angre og gjør om (review F6)", async () => {
    await t.casOpen();
    await composer().fill("2 + 2");
    await chip().click();
    await marked("a");
    await t.page.keyboard.press("Enter");
    await rowsAre(["a)"], "merket");
    assert.equal(await composer().inputValue(), "2 + 2");
    await leaveField();
    await t.page.keyboard.press("Control+z");
    await rowsAre([], "angret");
    await t.until(
      async () => (await composer().inputValue()) === "2 + 2",
      "utkastet tilbake på rad 1",
    );
    await t.page.keyboard.press("Control+y");
    await rowsAre(["a)"], "gjort om");
    await t.until(async () => (await composer().inputValue()) === "2 + 2", "utkastet under merket");
    assert.equal(await t.casField(1).inputValue(), "a)", "merket står");
    await composer().press("Enter");
    await rowsAre(["a)", "2 + 2"], "raden under merket");
  });

  it("merkene følger angring, oppgavebytte og 3D", async () => {
    await t.casTypeAll("a)", "1 + 2");
    await chipSays("b");
    await leaveField();
    await t.page.keyboard.press("Control+z");
    await t.page.keyboard.press("Control+z");
    await rowsAre([], "angret");
    await chipSays("a");
    // Esc ga feltet fokus igjen, og der er Ctrl+Y feltets egen.
    await leaveField();
    await t.page.keyboard.press("Control+y");
    await rowsAre(["a)"], "gjort om");
    await chipSays("b");
    // En ny oppgave begynner på a), og den første har fortsatt sitt.
    await t.page.getByRole("button", { name: "Ny oppgave", exact: true }).click();
    const tabs = t.page.getByRole("tablist", { name: "Oppgave", exact: true });
    await t.until(async () => (await tabs.getByRole("tab").count()) === 2, "den nye oppgaven");
    await t.idle();
    await chipSays("a");
    await altD();
    await rowsAre(["a)"], "a) i oppgave 2");
    await tabs.getByRole("tab", { name: "Oppgave 1", exact: true }).click();
    await t.idle();
    await chipSays("b");
    // Bokstavene i 3D teller med: neste i 2D kommer etter dem. (Raden i 3D skrives rett i motoren;
    // neste rad i 2D henter det nye bildet.)
    await t.rpc("cas_eval", { row: 1, text: "c)", mode: "exact", surface: "space" });
    await t.casType("1 + 1");
    await chipSays("d");
    // c) i 3D er i bruk også i 2D (C1).
    await chip().click();
    await marked("d");
    assert.equal(
      await list().locator('[data-letter="c"]').getAttribute("aria-disabled"),
      "true",
      "c) fra 3D er grå",
    );
    await t.page.keyboard.press("Escape");
  });
});
