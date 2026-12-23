// Import og eksport uten File System Access i ekte Safari og ekte Firefox (docs/webapp.md: «Import av
// CSV, egne verktøy og Python-filer går samme vei, men er ikke prøvd»): CSV til regnearket og et
// Python-program inn gjennom filvelgeren (`<input type=file>`), og programmet ut som nedlasting.
// Nettleserens egen filvelger er native; filen settes på feltet appen lager, som i filer.test.mjs.
import assert from "node:assert/strict";
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";
import { helpers } from "./hjelp.mjs";

let t;
let h;

describe("Import og eksport uten File System Access, i ekte nettleser", () => {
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

  /** Gjør `click()` på filfelt til en no-op, så den native velgeren ikke åpnes. */
  const muteFilePicker = () =>
    t.b.execute(() => {
      HTMLInputElement.prototype.click = function click() {
        if (this.type === "file") this.dataset.klikket = "true";
        else HTMLElement.prototype.click.call(this);
      };
    });
  /** Gi filfeltet appen nettopp viste, filen `path`, som en elev som velger den. */
  async function choose(path) {
    const input = await t.b.$("input[type=file][data-klikket=true]");
    await input.waitForExist({ timeout: 30_000, timeoutMsg: "appen viste aldri filvelgeren" });
    // Feltet er skjult, og WebDriver setter bare filer på et synlig felt.
    await t.b.execute((el) => {
      el.hidden = false;
    }, input);
    await input.setValue(path);
    await t.idle();
  }
  /** Et menyvalg (starten av navnet; «…» har et spesialmellomrom). */
  const menuItem = (start) =>
    t.b.$(`//*[@role="menuitem"][starts-with(normalize-space(.), "${start}")]`);
  /** Velg et menyvalg som åpner filvelgeren. Uten `idle` etterpå: valget venter på filen og teller
   * som arbeid til den er gitt. */
  const openPicker = async (start) => {
    const item = await menuItem(start);
    await item.waitForClickable({ timeout: 30_000 });
    await item.click();
  };
  const cell = async (name) => (await t.rpc("sheet_cell", { cell: name })).input;

  it("importerer en CSV-fil til regnearket", async () => {
    const file = join(t.work, "maalinger.csv");
    writeFileSync(file, "tid;lengde\n1;2.5\n2;4\n");
    await h.app("Regneark");
    await muteFilePicker();
    await h.press(
      await t.b.$(
        '//*[@role="toolbar"][@aria-label="Regnearkverktøy"]//button[normalize-space()="Fil" or @aria-label="Fil"]',
      ),
    );
    await openPicker("Importer CSV / XLSX");
    await choose(file);
    await t.until(async () => (await cell("B2")) === "2.5", "B2 fra CSV-fila");
    assert.equal(await cell("A1"), "tid");
    assert.equal(await cell("B3"), "4");
  });

  it("åpner et Python-program fra fil og eksporterer det som nedlasting", async () => {
    const file = join(t.work, "eget.py");
    writeFileSync(file, 'print("fra fil")\n');
    await h.app("Python");
    await muteFilePicker();
    const program = await h.button("Program: åpne, eksporter og del");
    await h.press(program);
    await openPicker("Åpne .py");
    await choose(file);
    await t.until(
      async () => (await t.rpc("python_code")).text === 'print("fra fil")\n',
      "programmet fra fila",
    );
    await h.press(program);
    await h.press(await menuItem("Eksporter som .py"));
    let name;
    await t.b.waitUntil(
      () => {
        name = t.newDownloads().find((n) => n.endsWith(".py"));
        return name !== undefined;
      },
      { timeout: 30_000, timeoutMsg: "nedlastingen kom ikke", interval: 200 },
    );
    const path = join(t.downloads, name);
    try {
      assert.equal(readFileSync(path, "utf8"), 'print("fra fil")\n');
    } finally {
      // Navnet har øktens prefiks; i Safari ligger fila i brukerens nedlastingsmappe.
      rmSync(path, { force: true });
    }
  });
});
