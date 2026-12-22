// Lagring og åpning uten File System Access (Safari og Firefox har det ikke): nedlasting med
// spørsmålet «Ble filen lagret?», og åpning gjennom filvelgeren (`<input type=file>`). Den innebygde
// filvelgeren og lagringsdialogen til nettleseren er native og kan ikke styres gjennom WebDriver;
// testen setter filen på `<input type=file>` selv, og nedlastingen leses fra nedlastingsmappa.
import assert from "node:assert/strict";
import { copyFileSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";
import { helpers } from "./hjelp.mjs";

let t;
let h;

describe("Filer uten File System Access, i ekte nettleser", () => {
  before(
    async () => {
      t = await start({ downloads: true });
      h = helpers(t);
    },
    { timeout: 300_000 },
  );
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(await t.errors(), [], "feil i konsollen");
  });

  const hasPicker = () => t.b.execute(() => typeof window.showSaveFilePicker === "function");
  // Spørsmålet står i en beskjed som ikke stopper arbeidet (E36 (5)), ikke i en dialog.
  const question = () =>
    t.b.$('//*[@role="status"]//*[contains(@class, "toast")][contains(., "Ble filen lagret?")]');
  const yes = (asked) => asked.$('.//button[normalize-space()="Ja, lagret"]');
  const dirty = async () => (await t.rpc("document_state")).dirty;
  /** Teksten på filknappen: «Ikke lagret» til eleven har sagt at filen ble lagret. */
  const status = async () => (await (await t.b.$("button.filknapp .filstatus")).getText()).trim();

  /** Lagre med Ctrl+S, og gi beskjeden som spør om filen ble lagret. */
  async function save() {
    await t.idle();
    await t.b.keys(["Control", "s"]);
    const asked = await question();
    await asked.waitForDisplayed({ timeout: 30_000 });
    return asked;
  }

  /** Gi filen som nedlastingen ble til: ferdig skrevet og med innhold. */
  async function downloaded() {
    let name;
    await t.b.waitUntil(
      () => {
        name = t.newDownloads().find((n) => n.endsWith(".setika"));
        return name !== undefined;
      },
      { timeout: 30_000, timeoutMsg: "nedlastingen kom ikke", interval: 200 },
    );
    return join(t.downloads, name);
  }

  /**
   * Åpne med Ctrl+O og gi filvelgeren filen, som en elev som velger den. Nettleserens egen dialog
   * er native og kan ikke styres: `click()` på filfeltet gjør derfor ingenting her (ellers ville en
   * åpen dialog stått i veien), og filen settes på feltet appen har laget, som WebDriver tillater.
   */
  async function openFile(path) {
    await t.idle();
    await t.b.execute(() => {
      HTMLInputElement.prototype.click = function click() {
        if (this.type === "file") this.dataset.klikket = "true";
        else HTMLElement.prototype.click.call(this);
      };
    });
    await t.b.keys(["Control", "o"]);
    const input = await t.b.$("input[type=file]");
    await input.waitForExist({ timeout: 30_000 });
    await t.b.waitUntil(async () => (await input.getAttribute("data-klikket")) === "true", {
      timeoutMsg: "appen klikket aldri på filfeltet (viste velgeren)",
    });
    // Feltet er skjult (`hidden`), og WebDriver setter bare filer på et synlig felt.
    await t.b.execute((el) => {
      el.hidden = false;
    }, input);
    await input.setValue(path);
    await t.idle();
  }

  it("har ikke File System Access, så lagring er en nedlasting", async () => {
    assert.equal(await hasPicker(), false);
  });

  it("lagrer et dokument som nedlasting, og «Ja» gjør det lagret", async () => {
    await t.rpc("cas_eval", { row: 1, text: "L = {1.5, 2.5, 3.5}", mode: "exact" });
    assert.equal(await dirty(), true, "ulagret før lagring");
    const asked = await save();
    const file = await downloaded();
    assert.match(readFileSync(file, "utf8").slice(0, 400), /./, "filen har innhold");
    assert.equal(await status(), "Ikke lagret", "ulagret til eleven har svart");
    await h.press(await yes(asked));
    await t.until(
      async () => (await status()) !== "Ikke lagret",
      "at dokumentet regnes som lagret",
    );
  });

  it("lukkes beskjeden uten svar, er dokumentet fortsatt ulagret", async () => {
    await t.rpc("cas_eval", { row: 1, text: "k = 4", mode: "exact" });
    const asked = await save();
    await downloaded();
    await h.press(await asked.$('.//button[normalize-space(@aria-label)="Lukk"]'));
    await asked.waitForExist({ reverse: true });
    await t.idle();
    assert.equal(await status(), "Ikke lagret");
  });

  it("åpner det lagrede dokumentet gjennom filvelgeren (<input type=file>)", async () => {
    await t.rpc("cas_eval", { row: 1, text: "L = {1.5, 2.5, 3.5}", mode: "exact" });
    const asked = await save();
    const file = await downloaded();
    // Kopien ligger utenfor nedlastingsmappa, så den består når nedlastingene ryddes.
    const copy = join(t.work, "liste.setika");
    copyFileSync(file, copy);
    await h.press(await yes(asked));
    await t.until(async () => (await status()) !== "Ikke lagret", "lagret");
    // En ny motor og et tomt dokument: siden lastes på nytt (en `new_document` utenom grensesnittet
    // ville latt oppgavelisten stå igjen).
    await t.reset();
    assert.equal((await h.casRows()).length, 0);
    await openFile(copy);
    await t.until(async () => (await h.casRows()).length === 1, "at raden er åpnet igjen");
    assert.equal((await h.casRows())[0].input.replace(/\s/g, ""), "L={1.5,2.5,3.5}");
  });

  it("melder fra om en fil i et format appen ikke kjenner", async () => {
    const bad = join(t.work, "ikke-et-dokument.setika");
    writeFileSync(bad, "dette er ikke et Setika-dokument");
    await openFile(bad);
    const alert = await t.b.$('[role="alert"]');
    await alert.waitForDisplayed({ timeout: 30_000 });
    assert.notEqual((await alert.getProperty("textContent")).trim(), "");
    assert.equal((await h.casRows()).length, 0, "dokumentet er urørt");
  });
});
