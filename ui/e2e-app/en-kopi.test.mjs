// Bare én kopi av appen (B28, brukerens valg 2026-12-15, Q22): startes den på nytt mens den kjører,
// med eller uten en fil, avslutter den nye prosessen og gir fila til appen som kjører
// (`src-tauri/src/launch.rs`). Testen gir kopiene en egen identitet (`SETIKA_E2E_INSTANCE`), så de
// aldri finner brukerens egen app eller en annen kjøring.
import assert from "node:assert/strict";
import { execFile, execFileSync, spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { after, before, describe, it } from "node:test";
import { BINARY, casSet, casValue, SHOTS, startApp } from "./app.mjs";

const INSTANCE = `t${process.pid}`;
/** macOS: sokkelen pluginen lytter på; testbygget er et utviklingsbygg (`.dev`). */
const socket = (instance) => `/tmp/no_setika_desktop_dev_${instance}_si.sock`;

let app;
let b;

const until = (what, check, timeout = 30_000) =>
  b.waitUntil(check, { timeout, timeoutMsg: `ventet på: ${what}`, interval: 100 });
const shownName = () => b.execute(() => document.querySelector(".filnavn")?.textContent);
const question = () => b.$('//dialog[@open][.//h2[normalize-space()="Lagre endringene?"]]');
const file = (name) => path.join(app.dir, name);

/** Velg et punkt i Arkiv-menyen. Teksten må stå først: nylige filer viser også mappen, som er tilfeldig. */
async function menu(item) {
  await (await b.$("button.filknapp")).click();
  await (await b.$(`//*[@role="menuitem"][starts-with(normalize-space(), "${item}")]`)).click();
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
  // Med miljøet til alle prosesser blir utskriften fort større enn standardbufferen på 1 MiB
  // (ENOBUFS, P25).
  return execFileSync("ps", [...args, "-o", "pid=,command="], {
    encoding: "utf8",
    maxBuffer: 256 * 1024 * 1024,
  })
    .split("\n")
    .filter((line) => line.trim().split(/\s+/)[1]?.endsWith(image) && line.includes(app.dir))
    .length;
}

/** Miljøet til en ny oppstart med datamappa `dir` og navnet `instance`. */
const envFor = (dir, instance) => ({
  ...process.env,
  SETIKA_E2E_TEMP_DATA: dir,
  SETIKA_E2E_INSTANCE: instance,
  SETIKA_E2E_BACKGROUND: process.env.E2E_APP_FOCUS === "1" ? "0" : "1",
});

/**
 * Start appen en gang til, fra datamappa, og vent til den nye prosessen har avsluttet. Gir
 * utgangskoden. Gjør den ikke det, har den åpnet et eget vindu: den drepes, og testen feiler.
 */
function launch(...args) {
  return new Promise((resolve, reject) => {
    execFile(
      BINARY,
      args,
      { env: envFor(app.dir, INSTANCE), cwd: app.dir, timeout: 20_000, killSignal: "SIGKILL" },
      (error) => (error?.killed ? reject(error) : resolve(error?.code ?? 0)),
    );
  });
}

const windowState = (question) =>
  b.execute(
    (cmd) => window.__TAURI_INTERNALS__.invoke(`plugin:window|${cmd}`, { label: "main" }),
    question,
  );

/** Ny oppstart mens vinduet er minimert: den skal hente det fram. */
async function startAgain(...args) {
  // Wayland lar verken programmet lese om vinduet er minimert eller hente det fram selv.
  const minimize = process.platform !== "linux";
  if (minimize) {
    await b.minimizeWindow();
    await until("vinduet er minimert", () => windowState("is_minimized"));
    // macOS overser en gjenoppretting som kommer midt i minimeringsanimasjonen.
    await b.pause(1000);
  }
  assert.equal(await launch(...args), 0);
  if (minimize) {
    await until(
      "vinduet er framme",
      async () => (await windowState("is_visible")) && !(await windowState("is_minimized")),
    );
  }
}

describe("bare én kopi av den ekte appen", () => {
  before(
    async () => {
      app = await startApp({ env: { SETIKA_E2E_INSTANCE: INSTANCE } });
      b = app.browser;
      await casSet(b, 1, "a = 5");
      await b.keys("Enter");
      await saveAs("første.setika");
      await menu("Ny");
      await until("et nytt dokument", async () => (await shownName()) === "Uten navn");
    },
    { timeout: 120_000 },
  );
  after(async () => {
    await app?.stop();
    // Appen drepes, så sokkelen blir liggende.
    for (const name of [INSTANCE, `${INSTANCE}b`, `${INSTANCE}c`]) {
      rmSync(socket(name), { force: true });
    }
  });

  it("åpner fila fra en ny oppstart i appen som kjører", async () => {
    // Relativ sti, regnet fra mappen den nye prosessen ble startet i.
    await startAgain("første.setika");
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
    await startAgain(file("første.setika"));
    // #121: eleven får vite at fila alt er åpen.
    await until(
      "meldingen om at fila alt er åpen",
      async () => (await b.$$('//*[normalize-space()="Filen er alt åpen."]')).length > 0,
    );
    mkdirSync(SHOTS, { recursive: true });
    await b.saveScreenshot(path.join(SHOTS, "fila-alt-apen.png"));
    await startAgain();
    await b.pause(1500);
    assert.equal(await (await question()).isExisting(), false, "ikke noe spørsmål");
    assert.equal(await casValue(b, 2), "b = 7", "endringen står");
    assert.equal(running(), 1, "fortsatt én prosess");
  });

  it("spør om ulagrede endringer før en annen fil åpnes, og beholder dem ved Avbryt", async () => {
    await saveAs("andre.setika");
    await casSet(b, 3, "c = 9");
    await b.keys("Enter");
    await startAgain(file("første.setika"));
    await (await question()).waitForDisplayed();
    await (await (await question()).$('.//button[normalize-space()="Avbryt"]')).click();
    await until("spørsmålet er borte", async () => !(await (await question()).isExisting()));
    assert.equal(await shownName(), "andre");
    assert.equal(await casValue(b, 3), "c = 9", "endringen står");

    await startAgain(file("første.setika"));
    await (await question()).waitForDisplayed();
    await (await (await question()).$('.//button[normalize-space()="Ikke lagre"]')).click();
    await until("første er åpnet", async () => (await shownName()) === "første");
    assert.equal(running(), 1, "fortsatt én prosess");
  });

  it("åpner fila som ble gitt ved oppstart, når ingen kopi kjører", async () => {
    const other = await startApp({
      args: [file("første.setika")],
      env: { SETIKA_E2E_INSTANCE: `${INSTANCE}b` },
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

  it("lar bare én bli stående av flere som startes samtidig", async () => {
    const dir = mkdtempSync(path.join(tmpdir(), "setika-app-e2e-"));
    const env = envFor(dir, `${INSTANCE}c`);
    const children = Array.from({ length: 4 }, () => spawn(BINARY, [], { env, stdio: "ignore" }));
    const alive = () => children.filter((c) => c.exitCode === null && c.signalCode === null);
    try {
      await until("de andre har avsluttet", () => alive().length <= 1);
      await b.pause(2000);
      assert.equal(alive().length, 1, "én kopi står igjen");
    } finally {
      for (const child of alive()) child.kill("SIGKILL");
      rmSync(dir, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
    }
  });

  // Sist: uten sokkelen kan appen som kjører ikke nås lenger. Låsen, ikke pluginen, stopper da den nye.
  it("lar aldri en ny kopi fortsette, selv om den ikke når den som kjører", {
    skip: process.platform !== "darwin",
  }, async () => {
    assert.ok(existsSync(socket(INSTANCE)), "sokkelen til appen som kjører");
    rmSync(socket(INSTANCE));
    assert.equal(await launch(), 1);
    assert.equal(running(), 1, "fortsatt én prosess");
  });
});
