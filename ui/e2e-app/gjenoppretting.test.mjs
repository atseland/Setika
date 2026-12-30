// Gjenopprettingen etter et krasj i den ekte appen, med flere sikkerhetskopier (E26 (1)), som
// «tilbyr neste kopi …» i `e2e/app.test.mjs`. Hver prosess får ellers en ny, tom datamappe; her
// bruker neste prosess mappa den forrige laget (`SETIKA_E2E_REUSE_DATA`, selftest.rs), og den
// forrige stoppes brått, så kopien og låsen blir liggende som etter et krasj.
import assert from "node:assert/strict";
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdtempSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { after, afterEach, describe, it } from "node:test";
import { casSet, casValue, startApp } from "./app.mjs";

/** En kopi til fra et annet krasj: den eldste, så den tilbys først. Låsfila er ledig. */
const OTHER = "autosave-000000000000001-99999-0";

/** Testmappene, slettet til slutt, også når node avsluttes uten å kjøre `after`. */
const bases = [];
let base;
let data;
let app;
let b;

const until = (what, check, timeout = 30_000) =>
  b.waitUntil(check, { timeout, timeoutMsg: `ventet på: ${what}`, interval: 100 });

const engine = (command, args = {}) =>
  b.execute(
    (command, args) =>
      new Promise((resolve, reject) => {
        const tauri = window.__TAURI_INTERNALS__;
        const id = tauri.transformCallback((raw) => {
          if ("end" in raw) return;
          const m = raw.message;
          if (m.error != null) reject(new Error(JSON.stringify(m.error)));
          else resolve(m.ok ?? null);
        });
        tauri.invoke("engine", { command, args, reply: `__CHANNEL__:${id}` }).catch(reject);
      }),
    command,
    args,
  );

/** Neste fil-dialog svarer `file`, eller «Avbryt» med `null` (testkroken `e2e_next_path`). */
const nextPath = (file) =>
  b.execute((path) => window.__TAURI_INTERNALS__.invoke("e2e_next_path", { path }), file);

const ask = () => b.$('//dialog[@open][.//h2[normalize-space()="Gjenopprette arbeid?"]]');
const button = async (name) => (await ask()).$(`.//button[normalize-space()="${name}"]`);
const copies = () =>
  readdirSync(data)
    .filter((n) => /^autosave-.*\.setika$/.test(n))
    .sort();
const dirty = async () => (await engine("document_state")).dirty;

/** Start appen på datamappa `data` (`false`: en ny), og gi den nye prosessen. */
async function start(reuse) {
  app = await startApp({
    dir: base,
    env: reuse ? { SETIKA_E2E_REUSE_DATA: path.basename(data) } : {},
  });
  b = app.browser;
}

/** Skriv kopien nå, i stedet for å vente på den faste skrivingen. */
async function autosave() {
  await engine("autosave");
}

/** Legg en kopi til fra et annet krasj, med samme innhold som `own`. */
function addOther(own) {
  copyFileSync(path.join(data, own), path.join(data, `${OTHER}.setika`));
  writeFileSync(path.join(data, `${OTHER}.lock`), "");
}

/**
 * Prosess 1 i en ny testmappe lager to kopier, én fra et eldre krasj med «a = 3» og sin egen med
 * «b = 4», og stoppes brått. Gir navnet på sin egen.
 */
async function crashWithTwoCopies() {
  base = mkdtempSync(path.join(tmpdir(), "setika-app-e2e-"));
  bases.push(base);
  await start(false);
  const made = readdirSync(base).filter((n) => n.startsWith("setika-selftest-"));
  assert.equal(made.length, 1, "én datamappe");
  data = path.join(base, made[0]);
  await casSet(b, 1, "a = 3");
  await b.keys("Enter");
  await autosave();
  const [own] = copies();
  assert.ok(own, "kopien ble ikke skrevet");
  addOther(own);
  await casSet(b, 1, "b = 4");
  await b.keys("Enter");
  await until("raden er regnet", async () => (await casValue(b, 1)) === "b = 4");
  await autosave();
  assert.deepEqual(copies(), [`${OTHER}.setika`, own]);
  await app.crash();
  app = undefined;
  return own;
}

const removeBases = () => {
  for (const dir of bases.splice(0)) {
    rmSync(dir, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
};
process.once("exit", removeBases);

describe("gjenoppretting med flere kopier i den ekte appen", () => {
  // Hver test stopper sin egen prosess, også når den feiler, før neste test starter en ny.
  afterEach(async () => {
    await app?.stop().catch(() => {});
    app = undefined;
  });
  after(removeBases);

  it("tilbyr neste kopi etter «Gjenopprett», og lagrer det gjenopprettede først", {
    timeout: 180_000,
  }, async () => {
    const own = await crashWithTwoCopies();

    // Prosess 2 på samme datamappe.
    await start(true);
    await (await ask()).waitForDisplayed({ timeout: 30_000 });
    await (await button("Gjenopprett")).click();
    await until(
      "den eldste kopien er gjenopprettet",
      async () => (await casValue(b, 1)) === "a = 3",
    );
    // Neste kopi tilbys med en gang, og det gjenopprettede lagres før den erstatter det.
    await until("«Lagre og gjenopprett»", async () =>
      (await button("Lagre og gjenopprett")).isExisting(),
    );
    assert.match(await (await ask()).getText(), /er ikke lagret/);
    // Avbrytes lagringen, står spørsmålet og arbeidet.
    await nextPath(null);
    await (await button("Lagre og gjenopprett")).click();
    await b.pause(1000);
    await until("spørsmålet igjen", async () =>
      (await button("Lagre og gjenopprett")).isExisting(),
    );
    assert.equal(await dirty(), true);
    assert.equal(await casValue(b, 1), "a = 3");

    const saved = path.join(base, "gjenopprettet.setika");
    await nextPath(saved);
    await (await button("Lagre og gjenopprett")).click();
    // Spørsmålet lukkes mens lagringen pågår; den andre kopien kommer etter den.
    await until("det første er lagret", () => existsSync(saved));
    await until("den andre kopien", async () => (await casValue(b, 1)) === "b = 4");
    assert.equal(await (await ask()).isExisting(), false, "ingen flere kopier å tilby");
    assert.equal(await dirty(), true, "den andre kopien er ulagret");
    // Kopiene som er brukt, er borte: igjen står bare den andre, nå denne øktens egen.
    const left = copies();
    assert.equal(left.length, 1, `kopier igjen: ${left.join(", ")}`);
    assert.ok(
      !left.includes(`${OTHER}.setika`) && !left.includes(own),
      `kopier igjen: ${left.join(", ")}`,
    );
    await app.stop();
    app = undefined;
  });

  it("sier fra én gang når sikkerhetskopien feiler, og igjen først når den har virket", {
    timeout: 120_000,
    // Windows har ikke skrivesperre på mapper.
    skip: process.platform === "win32",
  }, async () => {
    base = mkdtempSync(path.join(tmpdir(), "setika-app-e2e-"));
    bases.push(base);
    await start(false);
    const made = readdirSync(base).filter((n) => n.startsWith("setika-selftest-"));
    assert.equal(made.length, 1, "én datamappe");
    data = path.join(base, made[0]);
    const warnings = () =>
      b.execute(() => [...document.querySelectorAll(".toast.error-toast")].map((e) => e.innerText));
    const warned = async () => (await warnings()).join().includes("ikke lagret sikkerhetskopien");
    const dismiss = async () => {
      await b.$(".toast.error-toast .ikonknapp").click();
      await until("varselet er lukket", async () => (await warnings()).length === 0);
    };

    try {
      chmodSync(data, 0o500);
      await casSet(b, 1, "a = 3");
      await b.keys("Enter");
      await until("raden er regnet", dirty);
      await autosave().catch(() => undefined);
      await until("varselet", warned);
      assert.deepEqual(copies(), []);
      assert.equal((await warnings()).length, 1);
      await dismiss();
      await autosave().catch(() => undefined);
      await b.pause(500);
      assert.equal(await warned(), false, "det samme varselet kom igjen");

      // Kopien virker igjen, og feiler så på nytt.
      chmodSync(data, 0o700);
      await autosave();
      assert.equal(copies().length, 1);
      chmodSync(data, 0o500);
      await casSet(b, 1, "b = 4");
      await b.keys("Enter");
      await until("raden er regnet", async () => (await casValue(b, 1)) === "b = 4");
      await autosave().catch(() => undefined);
      await until("varselet igjen", warned);
    } finally {
      // Ellers kan mappa ikke ryddes.
      chmodSync(data, 0o700);
    }
  });

  it("tilbyr neste kopi etter «Forkast», og rydder dem bort", { timeout: 180_000 }, async () => {
    const discard = async () => {
      await (await button("Forkast …")).click();
      await (await button("Forkast")).waitForDisplayed();
      await (await button("Forkast")).click();
    };
    await crashWithTwoCopies();

    await start(true);
    await (await ask()).waitForDisplayed({ timeout: 30_000 });
    await discard();
    await until(
      "neste kopi tilbys",
      async () => copies().length === 1 && (await button("Forkast …")).isExisting(),
    );
    await discard();
    await until("kopiene er borte", () => copies().length === 0);
    await b.pause(500);
    assert.equal(await (await ask()).isExisting(), false);
    assert.deepEqual(copies(), []);
    assert.deepEqual(
      readdirSync(data).filter((n) => n.startsWith("autosave-")),
      [],
      "ingen låsfiler igjen etter en forkastet kopi",
    );
    assert.equal(await dirty(), false);
  });
});
