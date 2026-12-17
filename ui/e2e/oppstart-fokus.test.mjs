// E103: CAS-feltet har fokus når appen starter og når et dokument er laget eller åpnet, så det
// eleven skriver først, havner i feltet og ikke velger et verktøy (sifrene 1–6 er hurtigtaster
// for verktøygruppene når fokus står i grafikken).
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start, WEB } from "./harness.mjs";

let t;

describe("fokus ved oppstart", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const bar = () => t.page.getByRole("toolbar", { name: "Matematikk og konstruksjon" });
  const pressed = (name) =>
    bar().getByRole("button", { name, exact: true }).getAttribute("aria-pressed");
  /** Inntastingen nederst i CAS har fokus. */
  const focused = () =>
    t.until(
      () =>
        t.page.evaluate(() => {
          const field = document.querySelector("#cas-ny");
          return (
            !!field && (field === document.activeElement || field.contains(document.activeElement))
          );
        }),
      "fokus i CAS-feltet",
    );
  /** Et siffer skrevet rett etter at fokus er satt, havner i feltet; verktøyet er uendret. */
  const digitGoesToTheField = async () => {
    await t.page.keyboard.press("4");
    await t.until(async () => (await t.field().inputValue()) === "4", "4 i CAS-feltet");
    assert.equal(await pressed("Punkt"), "false", "4 valgte ikke Punkt");
  };

  it("CAS-feltet har fokus når appen starter", async () => {
    await focused();
    await digitGoesToTheField();
    await t.reload();
    await focused();
  });

  it("tar ikke fokuset tilbake når eleven klikker i grafikken mens feltet lastes", async () => {
    // MathLive holdes tilbake, så feltet ikke finnes ennå når eleven klikker.
    let release;
    const held = new Promise((resolve) => (release = resolve));
    await t.page.route(/mathlive\.min-[^/]*\.js$/, async (route) => {
      await held;
      await route.continue();
    });
    try {
      await t.page.reload();
      const canvas = t.page.locator(".graphics canvas").first();
      await canvas.waitFor();
      await canvas.click({ position: { x: 20, y: 20 } });
      release();
      await t.page.locator("#cas-ny").waitFor();
      await t.idle();
      const inField = await t.page.evaluate(() => {
        const field = document.querySelector("#cas-ny");
        return field === document.activeElement || !!field?.contains(document.activeElement);
      });
      assert.equal(inField, false, "fokuset ble tatt tilbake etter klikket");
    } finally {
      release();
      await t.page.unrouteAll({ behavior: "wait" });
    }
  });

  it("CAS-feltet har fokus etter Ny og etter at et dokument er åpnet", async () => {
    await t.casTypeAll("1 + 1");
    // Lagring og åpning gjennom testens fildialog finnes bare i skrivebordsappen.
    if (!WEB) {
      await t.rpc("test_set_dialog_path", { name: "fokus.setika" });
      await t.page.keyboard.press("Control+s");
      await t.until(async () => (await t.page.title()) === "fokus – Setika", "lagringen");
    }
    const canvas = t.page.locator(".graphics canvas").first();

    await canvas.focus();
    await t.page.getByRole("button", { name: "Arkiv" }).click();
    await t.page.getByRole("menuitem", { name: "Ny", exact: true }).click();
    // Webappen spør om det ulagrede skal forkastes.
    const ask = t.page.getByRole("dialog", { name: "Lagre endringene?" });
    if (WEB) await ask.getByRole("button", { name: "Ikke lagre" }).click();
    await t.until(async () => (await t.casRows()).length === 0, "et tomt dokument");
    await focused();
    await digitGoesToTheField();
    if (WEB) return;

    await canvas.focus();
    // Utkastet i feltet gjør ikke dokumentet ulagret, så det åpnes uten spørsmål.
    await t.page.keyboard.press("Control+o");
    await t.until(async () => (await t.casRows()).length === 1, "åpningen");
    await focused();
  });
});
