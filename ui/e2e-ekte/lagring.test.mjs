// Lagring per fane («Lagring per fane» i docs/webapp.md) i ekte Safari og ekte Firefox: omlasting,
// ny fane, samme adresse på nytt, bort og tilbake, lukking og fullt `localStorage`. Playwright-
// testene av det samme (`e2e/web-lagring.test.mjs`) kjører bare i Chromium og Playwrights WebKit.
// Motoren og lageret leses gjennom siden (`window.__setikaRpc`, IndexedDB), men navigasjonen,
// fanene og lukkingen er nettleserens egne gjennom WebDriver.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";
import { helpers } from "./hjelp.mjs";

let t;
let h;

describe("Lagring per fane i ekte nettleser", () => {
  before(
    async () => {
      t = await start();
      h = helpers(t);
    },
    { timeout: 300_000 },
  );
  after(() => t?.stop());
  let main;
  beforeEach(async () => {
    main ??= await t.b.getWindowHandle();
    // `reset` tømmer `localStorage`, også lukkemerkene til faner fra forrige test; uten merke ser
    // kopiene deres ut som et krasj og tilbys. Alle kopier slettes derfor først.
    await t.b.execute(
      () =>
        new Promise((done) => {
          const opening = indexedDB.open("setika-web");
          opening.onerror = () => done();
          opening.onsuccess = () => {
            const db = opening.result;
            const clearing = db.transaction("copies", "readwrite").objectStore("copies").clear();
            clearing.onsuccess = clearing.onerror = () => {
              db.close();
              done();
            };
          };
        }),
    );
    await t.reset();
  });
  afterEach(async () => {
    // Faner testen åpnet, lukkes; testen fortsetter i den første.
    for (const handle of await t.b.getWindowHandles()) {
      if (handle === main) continue;
      await t.b.switchToWindow(handle);
      await t.b.closeWindow();
    }
    await t.b.switchToWindow(main);
    await t.idle();
    assert.deepEqual(await t.errors(), [], "feil i konsollen");
  });

  /** Skriv en CAS-rad som siste rad, utenom grensesnittet. Gir tidspunktet i siden etter svaret. */
  async function enter(text) {
    const row = (await h.casRows()).length + 1;
    await t.rpc("cas_eval", { row, text, mode: "exact", request: 100 + row });
    return t.b.execute(() => Date.now());
  }
  /** Kopiene i lageret nå: nøkkel, fane og tidspunkt. */
  const stored = () =>
    t.b.execute(
      () =>
        new Promise((done, failed) => {
          const opening = indexedDB.open("setika-web");
          opening.onerror = () => failed(String(opening.error));
          opening.onsuccess = () => {
            const db = opening.result;
            const all = db.transaction("copies").objectStore("copies").getAll();
            all.onerror = () => failed(String(all.error));
            all.onsuccess = () => {
              db.close();
              done(
                all.result
                  .filter((r) => !r.rescue)
                  .map((r) => ({ key: r.key, tab: r.tab, savedAt: r.savedAt })),
              );
            };
          };
        }),
    );
  const tabId = () => t.b.execute(() => sessionStorage.getItem("setika.tab"));
  /** Vent til fanen har en kopi skrevet etter `since` (motoren tar den 300 ms etter siste endring). */
  async function kept(since, what = "kopien") {
    const tab = await tabId();
    await t.until(
      async () => (await stored()).some((r) => r.key === tab && r.savedAt > since),
      what,
    );
  }
  const navigation = () =>
    t.b.execute(() => performance.getEntriesByType("navigation")[0]?.type ?? null);
  const recoverDialog = async () => (await h.dialog("Gjenopprette arbeid?")).isExisting();
  /** Last adressen i fanen og vent til appen og motoren er klare. */
  async function load(address = t.url) {
    await t.b.url(address);
    await t.ready();
    await t.idle();
  }
  /** Åpne en ny fane med appen (nettleserens egen, ikke `window.open`) og gå til den. */
  async function newTab() {
    const { handle } = await t.b.createWindow("tab");
    await t.b.switchToWindow(handle);
    await load();
    return handle;
  }

  it("gir tilbake dokumentet etter omlasting, uten dialog", async () => {
    await enter("a := 5");
    await kept(await enter("b := a + 1"));
    const tab = await tabId();
    await t.b.refresh();
    await t.ready();
    await t.idle();
    assert.equal(await navigation(), "reload");
    assert.equal(await tabId(), tab, "samme fane-id");
    await h.expectOutputs(["a = 5", "b = 6"], "dokumentet etter omlasting");
    assert.equal(await recoverDialog(), false, "ingen gjenopprettingsdialog");
  });

  it("gir en ny fane et tomt dokument, og hver fane sitt eget gjennom omlasting", async () => {
    await kept(await enter("a := 1"), "kopien i fane 1");
    const first = await tabId();
    const second = await newTab();
    assert.notEqual(await tabId(), first, "ny fane, ny id");
    assert.deepEqual(await h.outputs(), [], "den nye fanen starter tom");
    await kept(await enter("b := 2"), "kopien i fane 2");
    await t.b.refresh();
    await t.ready();
    await h.expectOutputs(["b = 2"], "fane 2 etter omlasting");
    await t.b.switchToWindow(main);
    await t.b.refresh();
    await t.ready();
    await h.expectOutputs(["a = 1"], "fane 1 etter omlasting");
    assert.equal((await stored()).length, 2, "to kopier, én per fane");
    for (const handle of [second, main]) {
      await t.b.switchToWindow(handle);
      assert.equal(await recoverDialog(), false);
    }
  });

  // Safe Exam Browser laster på nytt med `load(url)`; Enter i adressefeltet gjør det samme.
  it("henter arbeidet fram når samme adresse lastes på nytt i fanen", async () => {
    await kept(await enter("a := 5"));
    await load();
    assert.equal(await navigation(), "navigate", "ikke en omlasting for nettleseren");
    await h.expectOutputs(["a = 5"], "dokumentet etter ny lasting");
  });

  it("sletter kopien når eleven går til en annen side og tilbake", async () => {
    await kept(await enter("a := 5"));
    // En annen side fra samme tjener: den får et eget innslag i historikken.
    await t.b.url(new URL("favicon.svg", t.url).href);
    await load();
    assert.equal(await navigation(), "navigate");
    assert.deepEqual(await h.outputs(), [], "tomt dokument");
    assert.equal(await recoverDialog(), false, "ingenting tilbys");
  });

  // Etter «tilbake» kappes historikken foran, og lengden står stille.
  it("sletter kopien også når eleven har gått tilbake i historikken først", async () => {
    const other = new URL("favicon.svg", t.url).href;
    await t.b.url(other);
    await load();
    await t.b.back();
    await t.b.back();
    await t.ready();
    await kept(await enter("a := 5"));
    const before = await t.b.execute(() => history.length);
    await t.b.url(other);
    await load();
    assert.equal(await t.b.execute(() => history.length), before, "lengden står stille");
    assert.deepEqual(await h.outputs(), [], "tomt dokument");
    assert.equal(await recoverDialog(), false, "ingenting tilbys");
  });

  // Safari holder den gamle siden i hurtigbufferen, med dokumentet, også når kopien er slettet.
  it("har kopien igjen når eleven går helt tilbake til den gamle siden", async (test) => {
    if (process.env.E2E_EKTE !== "safari") return test.skip("bare Safari holder siden her");
    await kept(await enter("a := 5"));
    await t.b.url(new URL("favicon.svg", t.url).href);
    await load();
    await t.b.back();
    const now = await t.b.execute(() => Date.now());
    await t.b.back();
    await h.expectOutputs(["a = 5"], "den gamle siden");
    await kept(now - 1);
    await t.b.refresh();
    await t.ready();
    await h.expectOutputs(["a = 5"], "etter omlasting");
  });

  it("merker en lukket fane, og en ny fane sletter kopien uten å tilby den", async () => {
    await newTab();
    // Ekte tastetrykk gir siden brukeraktivering, så nettleseren spør ved lukking (godtas av økten).
    await h.app("2D");
    await h.casEnter(1, "a := 5");
    await h.expectOutputs(["a = 5"], "rad 1 i fane 2");
    await kept(0, "kopien i fane 2");
    const tab = await tabId();
    await t.b.closeWindow();
    await t.b.switchToWindow(main);
    // `localStorage` er felles for fanene: den første ser markøren den lukkede skrev i `pagehide`.
    const marker = await t.b.execute((id) => localStorage.getItem(`setika.closed.${id}`), tab);
    assert.ok(marker && /[^0]/.test(marker), `lukketidspunktet er skrevet (${marker})`);
    const now = await t.b.execute(() => Date.now());
    assert.ok(Math.abs(now - Number(marker)) < 120_000, "tidspunktet er nå");
    assert.ok(
      (await stored()).some((r) => r.tab === tab),
      "kopien står til en ny fane rydder",
    );
    // Betenkningstiden (60 s) ventes ikke ut: markøren eldes i stedet, med samme lengde.
    await t.b.execute(
      (id, old) => localStorage.setItem(`setika.closed.${id}`, old),
      tab,
      String(Number(marker) - 3_600_000),
    );
    await newTab();
    await t.until(async () => (await stored()).every((r) => r.tab !== tab), "kopien slettet");
    assert.equal(await recoverDialog(), false, "ingenting tilbys");
    assert.deepEqual(await h.outputs(), []);
  });

  it("gir tilbake dokumentet etter omlasting når localStorage er fullt", async () => {
    await kept(await enter("a := 5"));
    const filled = await t.b.execute(() => {
      const chunk = "x".repeat(256 * 1024);
      let n = 0;
      for (let size = chunk.length; size >= 16; ) {
        try {
          localStorage.setItem(`fyll.${n}`, chunk.slice(0, size));
          n += 1;
        } catch {
          size = Math.floor(size / 2);
        }
      }
      try {
        localStorage.setItem("fyll.siste", "y");
        return -1;
      } catch {
        return n;
      }
    });
    assert.ok(filled > 0, "lageret ble fullt");
    try {
      await t.b.refresh();
      await t.ready();
      await t.idle();
      await h.expectOutputs(["a = 5"], "dokumentet etter omlasting");
      assert.equal(await recoverDialog(), false);
    } finally {
      await t.b.execute(() => {
        for (const key of Object.keys(localStorage)) {
          if (key.startsWith("fyll.")) localStorage.removeItem(key);
        }
      });
    }
  });
});
