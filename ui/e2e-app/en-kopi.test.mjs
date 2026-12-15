// Bare én kopi av appen (B28, brukerens valg 2026-12-15, Q22): startes den på nytt mens den kjører,
// med eller uten en fil, avslutter den nye prosessen og gir fila til appen som kjører
// (`src-tauri/src/launch.rs`). Testen gir kopiene en egen identitet (`SKOLECAS_E2E_INSTANCE`), så de
// aldri finner brukerens egen app eller en annen kjøring.
import assert from "node:assert/strict";
import { execFile, execFileSync } from "node:child_process";
import { existsSync } from "node:fs";
import path from "node:path";
import { after, before, describe, it } from "node:test";
import { BINARY, casSet, casValue, startApp } from "./app.mjs";

const INSTANCE = `t${process.pid}`;

let app;
let b;

const until = (what, check, timeout = 30_000) =>
  b.waitUntil(check, { timeout, timeoutMsg: `ventet på: ${what}`, interval: 100 });
const shownName = () => b.execute(() => document.querySelector(".filnavn")?.textContent);
const question = () => b.$('//dialog[@open][.//h2[normalize-space()="Lagre endringene?"]]');
const file = (name) => path.join(app.dir, name);

/** Velg et punkt i Arkiv-menyen. */
async function menu(item) {
  await (await b.$("button.filknapp")).click();
  await (await b.$(`//*[@role="menuitem"][contains(normalize-space(), "${item}")]`)).click();
}

async function saveAs(name) {
  await b.execute(
    (p) => window.__TAURI_INTERNALS__.invoke("e2e_next_path", { path: p }),
    file(name),
  );
  await menu("Lagre som");
  await until(`${name} er lagret`, () => existsSync(file(name)));
  await until(`navnet ${name}`, async () => (await shownName()) === path.parse(name).name);
}

/** Appens prosesser: de som kjører binæren med denne kjøringens datamappe i miljøet. */
function running() {
  const image = path.basename(BINARY);
  if (process.platform === "win32") {
    // Windows viser ikke miljøet; i VM-en kjøres én testfil om gangen.
    const list = execFileSync("tasklist", ["/FI", `IMAGENAME eq ${image}`, "/FO", "CSV", "/NH"], {
      encoding: "utf8",
    });
    return list.split("\n").filter((line) => line.startsWith(`"${image}"`)).length;
  }
  const args = process.platform === "linux" ? ["axeww"] : ["-A", "-ww", "-E"];
  return execFileSync("ps", [...args, "-o", "pid=,command="], { encoding: "utf8" })
    .split("\n")
    .filter((line) => line.trim().split(/\s+/)[1]?.endsWith(image) && line.includes(app.dir))
    .length;
}

/**
 * Start appen en gang til, fra datamappa, og vent til den nye prosessen har avsluttet. Gjør den ikke
 * det, har den åpnet et eget vindu: den drepes, og testen feiler.
 */
function startAgain(...args) {
  const env = {
    ...process.env,
    SKOLECAS_E2E_TEMP_DATA: app.dir,
    SKOLECAS_E2E_INSTANCE: INSTANCE,
    SKOLECAS_E2E_BACKGROUND: process.env.E2E_APP_FOCUS === "1" ? "0" : "1",
  };
  return new Promise((resolve, reject) => {
    execFile(
      BINARY,
      args,
      { env, cwd: app.dir, timeout: 20_000, killSignal: "SIGKILL" },
      (error) => (error ? reject(error) : resolve()),
    );
  });
}

describe("bare én kopi av den ekte appen", () => {
  before(
    async () => {
      app = await startApp({ env: { SKOLECAS_E2E_INSTANCE: INSTANCE } });
      b = app.browser;
      await casSet(b, 1, "a = 5");
      await b.keys("Enter");
      await saveAs("første.skcas");
      await menu("Ny");
      await until("et nytt dokument", async () => (await shownName()) === "Uten navn");
    },
    { timeout: 120_000 },
  );
  after(() => app?.stop());

  it("åpner fila fra en ny oppstart i appen som kjører", async () => {
    // Relativ sti, regnet fra mappen den nye prosessen ble startet i.
    await startAgain("første.skcas");
    await until("fila er åpnet", async () => (await shownName()) === "første");
    await until("raden fra fila", async () => (await casValue(b, 1)) === "a = 5");
    assert.equal(running(), 1, "fortsatt én prosess");
  });

  it("henter bare fram vinduet når fila alt er åpen, uten spørsmål om ulagrede endringer", async () => {
    await casSet(b, 2, "b = 7");
    await b.keys("Enter");
    await until("ulagret", async () =>
      (await (await b.$(".filstatus")).getText()).includes("Ikke lagret"),
    );
    await startAgain(file("første.skcas"));
    await startAgain();
    await b.pause(1500);
    assert.equal(await (await question()).isExisting(), false, "ikke noe spørsmål");
    assert.equal(await casValue(b, 2), "b = 7", "endringen står");
    assert.equal(running(), 1, "fortsatt én prosess");
  });

  it("spør om ulagrede endringer før en annen fil åpnes, og beholder dem ved Avbryt", async () => {
    await saveAs("andre.skcas");
    await casSet(b, 3, "c = 9");
    await b.keys("Enter");
    await startAgain(file("første.skcas"));
    await (await question()).waitForDisplayed();
    await (await (await question()).$('.//button[normalize-space()="Avbryt"]')).click();
    await until("spørsmålet er borte", async () => !(await (await question()).isExisting()));
    assert.equal(await shownName(), "andre");
    assert.equal(await casValue(b, 3), "c = 9", "endringen står");

    await startAgain(file("første.skcas"));
    await (await question()).waitForDisplayed();
    await (await (await question()).$('.//button[normalize-space()="Ikke lagre"]')).click();
    await until("første er åpnet", async () => (await shownName()) === "første");
    assert.equal(running(), 1, "fortsatt én prosess");
  });

  it("åpner fila som ble gitt ved oppstart, når ingen kopi kjører", async () => {
    const other = await startApp({
      args: [file("første.skcas")],
      env: { SKOLECAS_E2E_INSTANCE: `${INSTANCE}b` },
    });
    try {
      const c = other.browser;
      await c.waitUntil(async () => (await casValue(c, 1)) === "a = 5", {
        timeout: 30_000,
        timeoutMsg: "ventet på raden fra fila",
      });
      assert.equal(
        await c.execute(() => document.querySelector(".filnavn")?.textContent),
        "første",
      );
    } finally {
      await other.stop();
    }
  });
});
