// Testoppsett: den ekte motoren bak en lokal testserver og en hodeløs nettleser. All inndata går til
// den hodeløse siden; ingenting sendes til skrivebordet.
//
// Nettleseren er Chromium, eller WebKit (nærmest WKWebView, som appen bruker på macOS) når
// E2E_BROWSER=webkit. Begge er de playwright-core forventer
// (`pnpm exec playwright-core install chromium webkit`); CHROME_PATH peker ellers på en Chrome.
//
// Ingen test venter et fast antall millisekunder. Det ventes på motoren (`until`), på det som
// vises (Playwrights lokatorer) og på at grensesnittet er ledig (`idle`).
//
// Miljøvariabler: E2E_CPU_THROTTLE bremser siden så mange ganger (bare Chromium), E2E_SERVER_BIN
// peker på en ferdig bygget testserver (brukt av stress.mjs), E2E_TRACE=0 slår av trace ved feil.
//
// Trace: hver test tas opp med Playwrights tracing, og opptaket lagres i ui/e2e-traces/ bare når
// testen feiler (docs/TESTING.md sier hvordan det åpnes).
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { createRequire } from "node:module";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { chromium, webkit } from "playwright-core";

const ui = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const root = resolve(ui, "..");

const AXE = readFileSync(createRequire(import.meta.url).resolve("axe-core/axe.min.js"), "utf8");

/** Legg axe inn i siden. `evaluate` går utenom sidens CSP; `addScriptTag` gir et inline-skript
 * som CSP-en (`script-src 'self'`) stopper. */
export async function injectAxe(page) {
  if (!(await page.evaluate(() => "axe" in window))) await page.evaluate(AXE);
}

/** Utgangsutsnittet i grafikkvisningen: origo midt i, 60 piksler per enhet. */
const SCALE = 60;

/** Utsnittet testene spør motoren om tegnelisten i. */
export const VIEWPORT = { xmin: -8, xmax: 8, ymin: -6, ymax: 6, widthPx: 960, heightPx: 720 };

export function near(actual, expected, slack = 1e-6) {
  assert.ok(Math.abs(actual - expected) < slack, `${actual} != ${expected}`);
}

/** Tallene i koordinatene til et punkt eller en vektor. */
export const coordinates = (object) =>
  (object.decimalValue?.text ?? object.text.replace(/^.*= /, ""))
    .replace(/^\(|\)$/g, "")
    .split(/[,;] /)
    .map(Number);

/** Lengste ventetid. Romslig, så en travel maskin ikke feller en test. */
const TIMEOUT = 30_000;

/** Trace tas bare opp i en testprosess fra `node --test` (ikke i skjermbilde- og stresskriptene). */
const TRACE = process.env.E2E_TRACE !== "0" && process.env.NODE_TEST_CONTEXT !== undefined;
const TRACES = join(ui, "e2e-traces");
/** `settle` for hvert testoppsett som er i gang, og testen (node:test-konteksten) som går nå. */
const live = new Set();
let running;
if (TRACE) {
  const { beforeEach } = await import("node:test");
  // Testen før gjøres opp her og ikke i en afterEach: feiler en afterEach i testfila (f.eks. «feil i
  // konsollen»), hoppes de neste over. Denne kroken går før testfilas beforeEach, som lukker siden.
  // Den siste testen gjøres opp i `stop`.
  beforeEach(async (test) => {
    for (const settle of live) await settle(running);
    running = test;
  });
}

/** Filnavnet til en trace: testfila og hele testnavnet. */
function traceFile(test) {
  const file = basename(process.argv[1] ?? "e2e", ".test.mjs");
  const browser = BROWSER === "chromium" ? "" : `-${BROWSER}`;
  const name = `${file}-${test.fullName ?? test.name}`
    .replace(/[^\p{L}\p{N}._-]+/gu, "-")
    .slice(0, 150);
  return join(TRACES, `${name}${browser}.zip`);
}

/** WebKits melding om et kall som ble avbrutt fordi siden forlates. */
const CANCELLED = /^(Error: )?Fetch API cannot load .*\/rpc due to access control checks/;

export function buildServer() {
  const built = spawnSync(
    "cargo",
    ["build", "-p", "setika-api", "--example", "e2e_server", "--message-format=json"],
    { cwd: root, encoding: "utf8", maxBuffer: 1 << 28, stdio: ["ignore", "pipe", "inherit"] },
  );
  if (built.status !== 0) throw new Error("kunne ikke bygge testserveren");
  const binary = built.stdout
    .split("\n")
    .filter((line) => line.includes('"e2e_server"'))
    .map((line) => JSON.parse(line).executable)
    .find(Boolean);
  if (!binary) throw new Error("fant ikke testserveren etter bygging");
  return binary;
}

/** Nettleseren testene går i. */
export const BROWSER = process.env.E2E_BROWSER || "chromium";

/**
 * Webappen (W1, docs/webapp.md) i stedet for testserveren: `pnpm smoke:web` og `pnpm e2e:web`.
 * Motoren kjører da som WebAssembly i siden; filvelgeren og lagring er nettleserens.
 */
export const WEB = process.env.E2E_WEB === "1";

/**
 * Utviklingsbygget (`pnpm e2e:dev`, S11): Solid 2 skriver diagnoser som `[STRICT_READ_UNTRACKED] …`
 * til konsollen som advarsler. Da regnes de som feil i konsollen, så testene som sjekker `errors`,
 * feiler på dem.
 */
export const SOLID_DEV = process.env.E2E_SOLID_DEV === "1";
const SOLID_DIAGNOSTIC = /^\[[A-Z][A-Z_]+\] /;

/**
 * `skip` for en test som prøver noe webappen ikke har (se «Virker ikke» i docs/webapp.md): grunnen
 * i webmodus, ellers `false`.
 */
export const webSkip = (reason) => WEB && `webappen: ${reason} (docs/webapp.md)`;

/**
 * Hvor langt et klikk i grafikkfeltet kan havne fra målet, i enheter: WebKit oppgir pekeren i hele
 * piksler, så der er det opptil halvannen piksel.
 */
export const CLICK_ERROR = BROWSER === "webkit" ? 1.5 / SCALE : 1e-6;

function launch(args) {
  if (BROWSER === "webkit") return webkit.launch({ headless: true });
  if (BROWSER !== "chromium") throw new Error(`ukjent nettleser «${BROWSER}»`);
  return chromium.launch({
    headless: true,
    executablePath: process.env.CHROME_PATH || undefined,
    args,
  });
}

// WebGL i programvare, så 3D-testene ikke avhenger av en grafikkprosessor.
export const GL = ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"];

/** `args` er flagg til Chromium; andre nettlesere får dem ikke. */
export async function start({ args = [], editorClock = false } = {}) {
  const work = mkdtempSync(join(tmpdir(), "setika-e2e-"));
  // Port 0: hver server får sin egen ledige port, så flere arbeidstrær kan teste samtidig.
  // E2E_DIST lar to agenter i samme mappe teste hvert sitt bygg (`vite build --outDir`).
  // I webmodus (E2E_WEB=1) er det webappen (`pnpm build:web`) bak en statisk server; motoren
  // kjører i siden.
  const dist = process.env.E2E_DIST ?? join(ui, WEB ? "dist-web" : "dist");
  const server = WEB
    ? spawn(
        process.execPath,
        [join(ui, "scripts/serve-web.mjs"), "--dist", dist, "--port", "0", "--stdin"],
        {
          stdio: ["pipe", "pipe", "inherit"],
        },
      )
    : spawn(process.env.E2E_SERVER_BIN || buildServer(), ["--dist", dist, "--work", work], {
        stdio: ["pipe", "pipe", "inherit"],
      });
  /** Webmodus: filen «brukeren velger» i neste filvelger, og nedlastinger som ikke er lagret ennå. */
  let chosen = null;
  const downloads = new Set();
  let browser;
  let context;
  let page;
  let media = {};
  const errors = [];
  /**
   * Solid-diagnoser siden sist. Med `SOLID_DEV` feiler neste `reset` og `stop` på dem, så også
   * filene som ikke sjekker `errors` selv, fanger dem.
   */
  const diagnostics = [];
  const noDiagnostics = (found = diagnostics.splice(0)) => {
    if (found.length > 0) throw new Error(`Solid-diagnoser i forrige test:\n${found.join("\n")}`);
  };
  /** Tas konteksten opp nå? Testen som gikk da oppsettet startet, hører ikke til det. */
  let tracing = false;
  const born = running;

  /**
   * Avslutt opptaket for `test`: lagre det hvis testen feilet, ellers kast det, og ta opp videre i
   * samme kontekst. En trace skal aldri felle en test, så feil her svelges.
   */
  async function settle(test) {
    if (!tracing || !test || test === born) return;
    tracing = false;
    try {
      const path = test.passed ? undefined : traceFile(test);
      if (path) mkdirSync(TRACES, { recursive: true });
      await context.tracing.stopChunk({ path });
      if (path) console.log(`trace: ${path}`);
      await context.tracing.startChunk();
      tracing = true;
    } catch {
      // Konteksten er lukket eller tracing er ikke i gang.
    }
  }

  live.add(settle);

  async function stop() {
    live.delete(settle);
    await settle(running);
    try {
      await browser?.close();
    } finally {
      // Serveren avslutter når standard inn lukkes; gjør den ikke det, drepes den.
      if (server.pid !== undefined && server.exitCode === null && server.signalCode === null) {
        const exited = once(server, "exit");
        server.stdin.end();
        const kill = setTimeout(() => server.kill("SIGKILL"), 5000);
        await exited;
        clearTimeout(kill);
      }
      rmSync(work, { recursive: true, force: true });
    }
    // Diagnosene feller testen først når nettleser og server er ryddet bort.
    noDiagnostics();
  }

  /** Webappens spørsmål om nedlastingen av dokumentet ble lagret. */
  const downloadQuestion = () =>
    page.getByRole("dialog", { name: "Ble filen lagret?", exact: true });

  /** Webmodus: testen svarer selv på «Ble filen lagret?» til neste `reset`, både i dialogen (før
   * Ny/Åpne) og i beskjeden etter en vanlig lagring. */
  const answerDownloads = async () => {
    await page.evaluate(() => sessionStorage.setItem("e2e-svarer-selv", "1"));
    await page.removeLocatorHandler(downloadQuestion());
  };

  /** En ny nettleserkontekst: tomt lager, ingen tidtakere eller kall fra før. */
  async function open() {
    context = await browser.newContext({
      viewport: { width: 1440, height: 900 },
      locale: "nb-NO",
      colorScheme: "light",
    });
    if (TRACE) {
      tracing = await context.tracing.start({ screenshots: true, snapshots: true }).then(
        () => true,
        () => false,
      );
    }
    // Et avbrutt kall er bare ventet når siden faktisk forlates rett etterpå.
    let cancelled = [];
    const report = (text) => {
      errors.push(text);
      if (BROWSER === "webkit" && CANCELLED.test(text)) cancelled.push({ text, at: Date.now() });
    };
    // Hver side i konteksten melder feil, også sider testen åpner selv med `newPage()`.
    context.on("page", (opened) => {
      opened.on("pageerror", (e) => report(String(e)));
      opened.on("console", (m) => {
        if (m.type() === "error") report(m.text());
        else if (SOLID_DEV && m.type() === "warning" && SOLID_DIAGNOSTIC.test(m.text())) {
          report(m.text());
          diagnostics.push(m.text());
        }
      });
      // Konsollen sier bare «404», ikke hva som manglet.
      opened.on("response", (r) => r.status() >= 400 && console.log(`${r.status()}: ${r.url()}`));
    });
    page = await context.newPage();
    if (SOLID_DEV) {
      // En diagnose fra en effekt sier ikke hvor lesingen skjedde; stakken (umasert dev-bygg) gjør det.
      await context.addInitScript(() => {
        const warn = console.warn.bind(console);
        console.warn = (first, ...rest) =>
          typeof first === "string" && /^\[[A-Z][A-Z_]+\] /.test(first)
            ? warn(`${first}\n${new Error().stack?.split("\n").slice(2, 14).join("\n")}`, ...rest)
            : warn(first, ...rest);
      });
    }
    if (WEB) {
      // Chromium har File System Access (B19), men Playwright kan ikke styre dialogene. Testene går
      // derfor reserveveien andre nettlesere tar (filvelger og nedlasting), med mindre testen setter
      // inn velgere i minnet selv (`e2e/web.test.mjs`).
      await context.addInitScript(() => {
        window.showSaveFilePicker = undefined;
        window.showOpenFilePicker = undefined;
      });
      // Filvelgeren og lagringen er nettleserens: filen testen har «valgt» (`test_set_dialog_path`)
      // gis til velgeren, og nedlastinger lagres i arbeidsmappen under samme navn.
      page.on("download", (download) => {
        const saved = download.saveAs(join(work, chosen ?? download.suggestedFilename()));
        downloads.add(saved);
        void saved.finally(() => downloads.delete(saved));
      });
      page.on("filechooser", async (chooser) => {
        await Promise.all(downloads);
        await chooser.setFiles(chosen ? [join(work, chosen)] : []);
      });
      // Spørsmålet ved lukking med ulagrede endringer (`beforeunload`): siden lastes på nytt som i
      // appen, der testserveren ikke spør. Andre dialoger avvises, som uten lytter.
      page.on("dialog", (dialog) =>
        dialog.type() === "beforeunload" ? dialog.accept() : dialog.dismiss(),
      );
      // Etter hver lagring av dokumentet spør webappen om nedlastingen ble lagret (R2-WEB). Testene
      // svarer ja, som brukeren gjør når filen ligger der, med mindre testen svarer selv
      // (`answerDownloads`).
      await page.addLocatorHandler(downloadQuestion(), (question) =>
        question.getByRole("button", { name: "Ja, filen er lagret", exact: true }).click(),
      );
      // Etter Lagre og Ctrl+S står spørsmålet i en beskjed som ikke stopper noe (E36 (5)), så en
      // lokatorhåndterer slår ikke til. Siden svarer ja selv når beskjeden kommer.
      await context.addInitScript(() => {
        new MutationObserver(() => {
          // Sider som about:blank har ikke sessionStorage.
          if (location.protocol === "about:" || sessionStorage.getItem("e2e-svarer-selv")) return;
          for (const button of document.querySelectorAll(".toast-action")) {
            if (button.textContent === "Ja, lagret") button.click();
          }
        }).observe(document, { childList: true, subtree: true });
      });
    }
    if (editorClock) await page.clock.install();
    page.setDefaultTimeout(TIMEOUT);
    await page.emulateMedia(media);
    const current = page;
    page.on("framenavigated", (frame) => {
      if (frame !== current.mainFrame()) return;
      for (const { text, at } of cancelled) {
        const found = errors.indexOf(text);
        if (found >= 0 && Date.now() - at < 1000) errors.splice(found, 1);
      }
      cancelled = [];
    });
    const throttle = Number(process.env.E2E_CPU_THROTTLE || 1);
    // Bremsingen går gjennom DevTools-protokollen, som bare Chromium har.
    if (throttle > 1 && BROWSER === "chromium") {
      const cdp = await context.newCDPSession(page);
      await cdp.send("Emulation.setCPUThrottlingRate", { rate: throttle });
    }
  }

  let url;
  try {
    url = await new Promise((done, failed) => {
      server.once("error", failed);
      server.once("exit", (code) => failed(new Error(`testserveren avsluttet (${code})`)));
      createInterface({ input: server.stdout }).on("line", (line) => {
        if (line.startsWith("listening ")) done(line.slice("listening ".length));
      });
    });
    browser = await launch(args);
    await open();
  } catch (error) {
    await stop();
    throw error;
  }

  async function httpRpc(command, args) {
    const response = await fetch(`${url}/rpc`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ command, args }),
    });
    return response.json();
  }

  /**
   * Webmodus: motoren er i siden (`window.__setikaRpc`, se ui/src/backend/transport.ts). Testserverens
   * egne kommandoer gjøres her: en ny kontekst (`reset`) er allerede en tom motor.
   */
  async function webRpc(command, args) {
    if (command === "test_reset") return { ok: null };
    if (command === "test_set_dialog_path") {
      chosen = args.name ?? null;
      return { ok: null };
    }
    if (command === "test_restart" || command === "test_close_check") {
      throw new Error(`${command} finnes ikke i webmodus`);
    }
    await page.waitForFunction(() => window.__setikaRpc);
    return page.evaluate(([c, a]) => window.__setikaRpc(c, a), [command, args]);
  }

  /** Kall en kommando i motoren utenom grensesnittet. */
  async function rpc(command, args = {}) {
    const reply = WEB ? await webRpc(command, args) : await httpRpc(command, args);
    // Motorens feil er en kode med parametre; meldingen er teksten på bokmål.
    if (reply.error !== undefined) {
      throw Object.assign(new Error(reply.error.message), { error: reply.error });
    }
    return reply.ok;
  }

  const objects = async () => (await rpc("ui_snapshot")).objects.items;
  /** Skriv teksten som ny CAS-rad nederst og vis den; svarer som inntastingen: `{ status, object }`. */
  const evalText = async (text) => {
    const at = (await rpc("cas_rows")).length + 1;
    const made = await rpc("cas_eval", { row: at, text, mode: "exact" });
    if (made.status !== "ok") return made;
    let row = made.row;
    if (!row.error && (row.object === null || row.object === undefined)) {
      row = (await rpc("cas_show", { row: at, shown: true })).row;
    }
    if (row.error) return { status: "error", ...row.error };
    const object = (await objects()).find((o) => o.id === row.object);
    return { status: "ok", object, row };
  };
  const named = async (name) => (await objects()).find((o) => o.name === name);
  /** Velg flaten motoren arbeider på: «plane» (2D) eller «space» (3D). Svaret er dokumenttilstanden. */
  const setSurface = (surface) => rpc("set_surface", { surface });

  /**
   * Vent til grensesnittet er ledig: ingen kall eller utsatte sendinger underveis, og skjermen
   * tegnet (`window.__setikaIdle`, se ui/src/backend/transport.ts).
   */
  async function idle(timeout = TIMEOUT) {
    const deadline = Date.now() + timeout;
    const left = () => Math.max(1, deadline - Date.now());
    for (;;) {
      try {
        await page.waitForFunction(() => window.__setikaIdle, null, { timeout: left() });
        await page.evaluate(
          (ms) =>
            Promise.race([
              window.__setikaIdle(),
              new Promise((_, failed) =>
                setTimeout(() => failed(new Error("grensesnittet ble ikke ledig")), ms),
              ),
            ]),
          left(),
        );
        return;
      } catch (error) {
        // Siden lastes på nytt mens det ventes; da ventes det på den nye.
        const navigated = /context was destroyed|navigation/i.test(String(error));
        if (!navigated || Date.now() >= deadline) throw error;
      }
    }
  }

  /**
   * Vent til `probe` gir noe sant, og til grensesnittet har tatt igjen: motoren er ofte foran
   * det som vises.
   */
  async function until(probe, what) {
    const deadline = Date.now() + TIMEOUT;
    for (;;) {
      let result;
      let failure;
      try {
        result = await probe();
      } catch (error) {
        failure = error;
      }
      if (result) {
        await idle();
        return result;
      }
      if (Date.now() > deadline) throw new Error(`ventet forgjeves på ${what}`, { cause: failure });
      await new Promise((done) => setTimeout(done, 30));
    }
  }

  const canvas = () => page.locator(".graphics canvas").first();

  /** Skjermpunktet til et punkt i koordinatsystemet, med utgangsutsnittet. */
  async function screen(x, y) {
    await idle();
    // Under 900 px ruller siden; flaten må være i synet for at musen treffer.
    await canvas().scrollIntoViewIfNeeded();
    const box = await canvas().boundingBox();
    return [box.x + box.width / 2 + x * SCALE, box.y + box.height / 2 - y * SCALE];
  }

  async function click(x, y) {
    const [sx, sy] = await screen(x, y);
    await page.mouse.move(sx, sy);
    await page.mouse.click(sx, sy);
    await idle();
  }

  /**
   * Dra fra `from` til `to`. Motoren får bare det nyeste pekerstedet når den henger etter; med
   * `every` ventes det på den etter hvert steg, så alle stedene når fram.
   */
  async function drag(from, to, { every = false } = {}) {
    const start = await screen(...from);
    const end = await screen(...to);
    await page.mouse.move(...start);
    await idle();
    await page.mouse.down();
    // Motoren spørres om hva som ligger under pekeren; bevegelser før svaret går tapt.
    await idle();
    if (every) {
      for (let i = 1; i <= 8; i++) {
        await page.mouse.move(...start.map((v, axis) => v + ((end[axis] - v) * i) / 8));
        await idle();
      }
    } else await page.mouse.move(...end, { steps: 8 });
    await page.mouse.up();
    await idle();
  }

  /** Inntastingen nederst i CAS-loggen (mattefeltet, se `casInput`). */
  const field = () => casInput("#cas-ny");
  /**
   * Teksten i den siste feilen fra inntastingen: i feilkortet under feltet, eller i raden CAS
   * lagret med feilen (en utregning motoren ikke får til, lagres som feilrad).
   */
  const inputError = () =>
    page
      .locator('[id^="cas-error-"] .feil-innhold > p:first-child, #panel-cas .cas-row p.error')
      .last();

  /**
   * Skriv en inntasting som en ny rad i CAS-loggen og vent til den er godtatt (`casType`, som
   * feiler om raden avvises). I CAS blir rene tall, matriser og tallister ikke objekter ved Enter;
   * definerer raden et navn, vises den derfor med øyet, så navnet blir et objekt testene kan lese
   * med `named`.
   */
  async function type(text) {
    await idle();
    const row = await casType(text);
    const saved = (await casRows())[row - 1];
    if (saved?.defines && !saved.shown && !saved.error && (await casEye(row).count())) {
      await casShow(row);
    }
  }

  /**
   * Skriv en inntasting med navn som ikke er definert: den avvises, og knappen i feilen lager
   * gliderne og objektet. Gir teksten på knappen.
   */
  async function typeWithSliders(text) {
    await idle();
    return casTypeWithSliders(text);
  }

  async function press(button) {
    await idle();
    await button.click();
    await idle();
  }
  /** Fanene i toppfeltet: arbeidsområdene. Ordet «Arbeidsområde» er navnet på listen på bokmål. */
  const tabs = () => page.getByRole("tablist", { name: /^(Arbeidsområde|Workspace)$/ });
  const app = (name) => press(tabs().getByRole("tab", { name, exact: true }));
  /**
   * Velg et verktøy: direkte fra verktøyhodet når knappen står der (klikk på gruppeknappen velger
   * uten å åpne meny), ellers fra «Alle verktøy».
   */
  const tool = async (name) => {
    if (name === "Sirkel") name = "Sirkel med sentrum og punkt";
    await idle();
    const direct = page.locator(".verktoyhode").getByRole("button", { name, exact: true });
    if (await direct.count()) {
      await press(direct.first());
      return;
    }
    const all = page.getByRole("dialog", { name: "Alle verktøy", exact: true });
    if (!(await all.count())) {
      await press(page.getByRole("button", { name: "Alle verktøy", exact: true }));
    }
    return press(all.getByRole("button", { name, exact: true }).first());
  };
  /**
   * Velg `item` i Analyser-menyen til CAS-raden som definerer objektet `name` (`casAnalyse`). Har
   * en senere rad tatt over objektet, er det den raden.
   */
  const analyse = async (name, item) => {
    await idle();
    const at = await until(
      async () => (await rowDefining(name)) || undefined,
      `CAS-raden som definerer ${name}`,
    );
    return casAnalyse(at, item);
  };
  /**
   * Nummeret på CAS-raden som definerer `name`: raden som viser objektet når en rad gjør det
   * (en eldre rad med samme navn kan være erstattet), ellers den første. 0 når ingen gjør det.
   */
  const rowDefining = async (name) => {
    const rows = (await casRows()).filter((r) => r.defines === name);
    return (rows.find((r) => r.object !== undefined) ?? rows[0])?.row ?? 0;
  };
  /**
   * Vis et panel. «Verktøy» og «CAS» gir CAS-loggen (med verktøykolonnen utenfor 3D),
   * «Regneark» regnearket. «Steg for steg» og «Verditabell» åpnes i
   * stedet for loggen (tilbakepilen går tilbake); Verditabell er hele tabellen med valg av
   * funksjoner og «Punkter», og uten funksjon lages `f(x) = x` først. Står det alt framme, skjer
   * ingenting. Tabellen under én CAS-rad er `casView("Verditabell")`.
   */
  const show = async (name) => {
    await idle();
    if (name === "Regneark") return app(name);
    if (name === "Verktøy" || name === "CAS") return casView("CAS");
    if (name === "Steg for steg") return casView(name);
    if (name === "Verditabell") {
      await casOpen();
      const header = page.locator("#panel-cas .panelhode");
      if (await header.locator("h2", { hasText: /^Verditabell$/ }).count()) return;
      if (!(await objects()).some((o) => o.kind === "function" && o.name)) {
        await type("f(x) = x");
        await until(
          async () => (await objects()).some((o) => o.kind === "function" && o.name),
          "funksjonen",
        );
      }
      await press(page.locator(".verktoyhode").getByRole("button", { name, exact: true }));
      return header.locator("h2", { hasText: /^Verditabell$/ }).waitFor();
    }
    throw new Error(`show(«${name}») finnes ikke`);
  };
  /** Bytt språk i Innstillinger → Generelt (språkvelgeren i toppfeltet er borte), og bruk valget. */
  async function language(id) {
    await idle();
    await page.keyboard.press("Control+,");
    const box = page.getByRole("dialog");
    await box.waitFor();
    await box.locator("select").first().selectOption(id);
    await box.locator("button[type=submit]").click();
    await closed(box);
  }

  async function typeAll(...texts) {
    for (const text of texts) await type(text);
  }

  // CAS-flaten: loggen med rader og grafikken ved siden av. Rad n er 1-basert; inntastingen nederst
  // er rad `antall rader + 1`. Svarene leses fra motoren (`cas_rows`), ikke fra skjermen.

  /** Radene i CAS-loggen, slik motoren har dem. */
  const casRows = () => rpc("cas_rows");
  /** Inntastingsfeltet på rad `row` (også inntastingen nederst). */
  const casField = (row) => casInput(`[data-cas-row="${row}"]`);

  // CAS-feltet er et mattefelt (`<math-field>`, B15), der Playwrights `fill` ikke skriver og
  // `inputValue` ikke finnes (F6). Hjelperne under setter teksten gjennom appen (`setText`, samme
  // vei som når hjelpen setter inn et eksempel) og leser tekstformen motoren får. En lagret rad som
  // ikke redigeres, vises som matte med teksten i `data-text`; fokus gjør den til et felt.

  /**
   * Gi CAS-feltet `selector` fokus, og vent til det er et mattefelt med fokus. Venter ikke på at
   * grensesnittet er ledig, så det virker også mens en test holder et kall igjen (som `focus`).
   */
  async function casFocus(selector) {
    await page.locator(selector).first().focus();
    await page.waitForFunction(
      (s) => {
        const el = document.querySelector(s);
        if (el?.localName !== "math-field" || !("setText" in el)) return false;
        // Tastene går til MathLives tastemottaker, som får fokus ca. 60 ms etter feltet. Står den
        // ikke aktiv (en vist rad som nettopp ble et felt, eller MathLive som ga opp), prøves igjen.
        const ready = el.shadowRoot?.activeElement?.classList.contains("ML__keyboard-sink");
        if (document.activeElement === el && ready) return true;
        el.focus();
        return false;
      },
      selector,
      { timeout: TIMEOUT, polling: 100 },
    );
  }

  /**
   * Sett `text` i CAS-feltet `selector` (rad eller `#cas-ny`), som om den var limt inn hel. Utkastet
   * er satt straks; deretter ventes det til feltet viser teksten som matte, men høyst 2 s: motoren
   * tar kallene etter hverandre, og holder en test et kall igjen, kommer omformingen først etterpå.
   */
  async function casSet(selector, text) {
    await casFocus(selector);
    await page
      .locator(selector)
      .first()
      .evaluate(
        (el, t) => Promise.race([el.setText(t), new Promise((done) => setTimeout(done, 2000))]),
        text,
      );
  }

  /** Teksten i CAS-feltet `selector`: utkastet i feltet, eller den lagrede raden når den vises som matte. */
  async function casValue(selector) {
    await idle();
    return page
      .locator(selector)
      .first()
      .evaluate((el) => (el.localName === "math-field" ? el.text : (el.dataset.text ?? "")));
  }

  /** Markørens plass i CAS-feltet: stykket før markøren som tekst (MathLives ascii-math). */
  async function casCaret(selector) {
    await idle();
    return (
      page
        .locator(selector)
        .first()
        // Uten mellomrommene ascii-math setter mellom bokstaver, som `textAround` i appen.
        .evaluate((el) =>
          el.getValue(0, el.position, "ascii-math").replace(/(?<=\p{L}) (?=\p{L})/gu, ""),
        )
    );
  }

  /**
   * En lokator for CAS-feltet `selector` der `fill`, `inputValue`, `focus`, `press` og
   * `pressSequentially` går gjennom hjelperne over. Alt annet er Playwrights egen lokator.
   */
  function casInput(selector) {
    const own = {
      selector,
      fill: (text) => casSet(selector, text),
      inputValue: () => casValue(selector),
      caret: () => casCaret(selector),
      focus: () => casFocus(selector),
      press: async (key) => {
        await casFocus(selector);
        await page.keyboard.press(key);
      },
      pressSequentially: async (text, options) => {
        await casFocus(selector);
        await page.keyboard.type(text, options);
      },
    };
    return new Proxy(own, {
      get(target, prop) {
        if (prop in target) return target[prop];
        const locator = page.locator(selector).first();
        const value = locator[prop];
        return typeof value === "function" ? value.bind(locator) : value;
      },
    });
  }
  /** Listepunktet for den lagrede raden `row`. */
  const casLine = (row) => page.locator(".cas-row").nth(row - 1);
  /** Svaret på rad `row` som tekst fra motoren, eller `undefined`. */
  const casAnswer = async (row) => (await casRows())[row - 1]?.output?.text;
  /** Feilen under rad `row` (eller under inntastingen nederst). */
  const casError = (row) => page.locator(`#cas-error-${row}`);
  /** Øyet («Vis i grafikk») på rad `row`. Det står bare på lagrede rader som kan vises. */
  const casEye = (row) => casLine(row).getByRole("button", { name: /^Vis i grafikk/ });

  /** Gå til CAS-flaten om den ikke står framme. */
  async function casOpen() {
    await idle();
    if (!(await page.locator(".cas-panel").count())) await app("2D");
  }

  /** Skriv `text` på rad `row` og trykk `key`. Venter ikke på svaret. */
  async function casEnter(row, text, key = "Enter") {
    await casSet(`[data-cas-row="${row}"]`, text);
    // Forslagslisten kommer etter en kort pause, og tar da Enter; ventes den inn, er det avgjort.
    await idle();
    await page.keyboard.press(key);
  }

  /**
   * Skriv en ny rad i inntastingen nederst, og vent til motoren har lagret den. Gir radnummeret.
   * «Lagret» er ikke det samme som at et objekt finnes (slik `type` venter på): raden kan være en
   * feilrad, vente på tolkning (Definisjon/Likning) eller ikke vises. Vent på objektet selv ved behov.
   * Avvises inntastingen (feil under feltet), feiler hjelperen, med mindre `rejected: true`; da gis
   * radnummeret når feilen står.
   */
  async function casType(text, { rejected = false } = {}) {
    await casOpen();
    const row = (await casRows()).length + 1;
    await casEnter(row, text);
    const outcome = await until(async () => {
      if (await casError(row).count()) return "rejected";
      return (await casRows()).length >= row ? "saved" : undefined;
    }, `CAS-rad ${row} «${text}»`);
    if (outcome === "rejected" && !rejected) {
      throw new Error(`CAS-rad ${row} «${text}» ble avvist: ${await casError(row).innerText()}`);
    }
    return row;
  }

  async function casTypeAll(...texts) {
    for (const text of texts) await casType(text);
  }

  /**
   * Vis rad `row` i grafikken (`shown = false` skjuler) med øyet, og vent til motoren har gjort det
   * eller feilen står under raden (f.eks. knappen som lager glidere).
   */
  async function casShow(row, shown = true) {
    await idle();
    const eye = casEye(row);
    if ((await eye.getAttribute("aria-pressed")) !== String(shown)) await press(eye);
    await until(
      async () => (await casRows())[row - 1]?.shown === shown || (await casError(row).count()) > 0,
      `at rad ${row} ${shown ? "vises" : "skjules"}`,
    );
  }

  /**
   * Skriv en rad med navn som ikke er definert, og lag gliderne med «Lag glidere»-knappen på raden
   * (raden lagres og spør, brukerens valg S1). Gliderne eies av raden (G1): de står under den og
   * er ikke objekter i listen. Gir teksten på knappen, eller `undefined` når raden ikke spør
   * (navnene finnes alt). Avvises inntastingen, feiler hjelperen.
   */
  async function casTypeWithSliders(text) {
    const row = await casType(text);
    if (!(await casRows())[row - 1]?.undefinedNames?.length) return undefined;
    const button = casLine(row)
      .locator(".cas-make-sliders")
      .getByRole("button", { name: /^Lag glider/ });
    await button.waitFor();
    const label = await button.textContent();
    await press(button);
    await until(
      async () => ((await casRows())[row - 1]?.rowSliders?.length ?? 0) > 0,
      `glidere for rad ${row}`,
    );
    return label;
  }

  /**
   * Glideren `name` som en CAS-rad eier (G1): `{ id, name, slider }`, eller `undefined`. Radglidere
   * står ikke i objektlisten.
   */
  async function rowSlider(name) {
    return (await casRows()).flatMap((r) => r.rowSliders ?? []).find((s) => s.name === name);
  }

  /**
   * Velg verktøyet `name` i CAS-flaten og klikk punktene (koordinater i grafikken). Venter til
   * verktøyet har laget en ny rad, og gir nummeret på den siste nye raden.
   */
  async function casConstruct(name, ...points) {
    await casOpen();
    const before = (await casRows()).length;
    await tool(name);
    for (const [x, y] of points) await click(x, y);
    return until(async () => {
      const now = (await casRows()).length;
      return now > before ? now : undefined;
    }, `en rad fra verktøyet ${name}`);
  }

  /**
   * Åpne menyen til rad `row` («Flere» under raden) og gi den. Raden må være lagret og regnet ut;
   * knappen står bare under raden som er valgt, så feltet får fokus først.
   */
  async function casMenu(row) {
    await idle();
    await casField(row).focus();
    const steps = page.getByRole("group", { name: `Neste steg for rad ${row}`, exact: true });
    await press(steps.getByRole("button", { name: "Flere", exact: true }));
    const menu = page.getByRole("menu", { name: "Flere", exact: true });
    await menu.waitFor();
    return menu;
  }

  /** Velg `item` i menyen til rad `row`. */
  async function casMenuItem(row, item) {
    const menu = await casMenu(row);
    await press(menu.getByRole("menuitem", { name: item, exact: true }));
  }

  // Hjelperne for CAS-flaten. Raden eier objektet: alt åpnes fra raden.

  /**
   * Nummeret på den lagrede raden med inntastingen `text`, når den finnes. Venter på den.
   */
  const casRowNumber = (text) =>
    until(async () => {
      const index = (await casRows()).findIndex((r) => r.input === text);
      return index >= 0 ? index + 1 : undefined;
    }, `CAS-raden «${text}»`);

  /** Listepunktet for CAS-raden med inntastingen `text` Venter på raden. */
  const casRowFor = async (text) => casLine(await casRowNumber(text));

  /**
   * Åpne egenskapene til objektet rad `row` eier (knappen ved siden av Slett), og gi visningen
   * (CAS-versjonen av `properties`). `row` kan også være inntastingen på raden.
   */
  async function casProperties(row) {
    await idle();
    const at = typeof row === "number" ? row : await casRowNumber(row);
    await press(casLine(at).getByRole("button", { name: `Egenskaper for rad ${at}`, exact: true }));
    const box = properties();
    await box.waitFor();
    await idle();
    return box;
  }

  /**
   * Velg `item` (f.eks. «Topp- og bunnpunkt», «Verditabell») i menyen til raden som eier
   * funksjonen (CAS-versjonen av `analyse`). `row` er radnummeret eller inntastingen på raden.
   */
  /**
   * ARIA der skjermleseren står: i mattefeltet MathLives tastemottaker i skyggetreet, ellers feltet
   * (E74). ID-referanser er satt som elementer der (ID-er når ikke inn i skyggetreet) og leses som ID-er.
   */
  function aria(field, name) {
    return field.evaluate((f, name) => {
      const at =
        f.localName === "math-field" ? f.shadowRoot.querySelector(".ML__keyboard-sink") : f;
      const refs = {
        "aria-describedby": "ariaDescribedByElements",
        "aria-activedescendant": "ariaActiveDescendantElement",
        "aria-controls": "ariaControlsElements",
      };
      if (at === f || !(name in refs)) return at.getAttribute(name);
      const value = at[refs[name]];
      const all = value == null ? [] : Array.isArray(value) ? value : [value];
      return all.length ? all.map((e) => e.id).join(" ") : null;
    }, name);
  }

  async function casAnalyse(row, item) {
    const at = typeof row === "number" ? row : await casRowNumber(row);
    await casMenuItem(at, item);
    await idle();
  }

  /**
   * CAS-versjonen av `show`: «CAS» og «Verktøy» går til CAS-flaten (med
   * verktøykolonnen), «Regneark» til regnearket, «Steg for steg» åpner den i CAS-panelet, og
   * «Verditabell» åpner tabellen under første funksjonsrad (lager `f(x) = x` om det ikke finnes
   * en). Gir listepunktet for raden med tabellen ved «Verditabell». Tabellen viser bare den ene
   * funksjonen, uten valg av funksjoner og uten «Punkter».
   */
  async function casView(name) {
    await idle();
    if (name === "CAS" || name === "Verktøy") {
      await casOpen();
      // Står Steg for steg framme, gir tilbakepilen loggen igjen.
      const back = page.getByRole("button", { name: "Tilbake til CAS", exact: true });
      if (await back.count()) await press(back);
      return;
    }
    if (name === "Regneark") return app(name);
    if (name === "Steg for steg") {
      await casOpen();
      const header = page.locator("#panel-cas .panelhode");
      if (await header.locator("h2", { hasText: /^Steg for steg$/ }).count()) return;
      await press(page.locator(".verktoyhode").getByRole("button", { name, exact: true }));
      return header.locator("h2", { hasText: /^Steg for steg$/ }).waitFor();
    }
    if (name === "Verditabell") {
      await casOpen();
      const fn = async () => {
        const all = await objects();
        const rows = await casRows();
        const index = rows.findIndex(
          (r) =>
            r.shown && r.defines && all.some((o) => o.kind === "function" && o.name === r.defines),
        );
        return index >= 0 ? index + 1 : undefined;
      };
      let row = await fn();
      if (!row) {
        await casType("f(x) = x");
        row = await until(fn, "funksjonsraden");
      }
      if (!(await casLine(row).locator(".cas-row-table").count()))
        await casAnalyse(row, "Verditabell");
      await casLine(row).locator(".cas-row-table").waitFor();
      return casLine(row);
    }
    throw new Error(`casView(«${name}») finnes ikke`);
  }

  /** Tegnelisten motoren gir for `view` i utsnittet `VIEWPORT`. */
  const drawList = async (view = "graphics") =>
    (await rpc("draw_list", { view, viewport: VIEWPORT })).items;
  /** Det som tegnes for objektet (navn eller id), eventuelt bare elementer av én type. */
  async function drawn(object, kind) {
    const id = typeof object === "string" ? (await named(object)).id : object;
    return (await drawList()).filter((i) => i.object === id && (!kind || i.type === kind));
  }

  const dialog = (name) => page.getByRole("dialog", { name });
  /** Egenskapene til et objekt: dialogen «Egenskaper …». */
  const properties = (name = /^Egenskaper/) => page.getByRole("region", { name });
  /** Vent til dialogen er borte og det den satte i gang, er ferdig. */
  async function closed(box) {
    await box.waitFor({ state: "detached" });
    await idle();
  }

  /** Velg i Arkiv-menyen. */
  async function menu(item, { exact = true } = {}) {
    await idle();
    await page.getByRole("button", { name: /^(Arkiv|File):/ }).click();
    await page.getByRole("menuitem", { name: item, exact }).click();
    await idle();
  }

  /** Åpne Visning (om den ikke står åpen) og gi flaten. */
  async function view() {
    const box = page.getByRole("dialog", { name: /^(Visning|View)$/ });
    if (!(await box.count())) await press(page.getByRole("button", { name: /^(Visning|View)/ }));
    await box.waitFor();
    return box;
  }

  /** Velg fargetema i Visning: `Lyst`, `Mørkt` eller `Som systemet`. */
  async function chooseTheme(name) {
    const box = await view();
    await press(box.getByRole("button", { name, exact: true }));
    await idle();
  }

  /** Utfør `action`, som lagrer til filen `name` gjennom filvelgeren, og gi innholdet. */
  async function written(name, action) {
    // Utsnitt og paneler som er på vei til motoren, skal med i det som lagres.
    await idle();
    await rpc("test_set_dialog_path", { name });
    await action();
    const path = join(work, name);
    // Filen leses først når kommandoen er ferdig, så den ikke leses halvskrevet.
    await until(() => existsSync(path), `filen ${name}`);
    return readFileSync(path);
  }

  /** Etterlign brukerens medievalg (tema, kontrast, bevegelse). Gjelder til det endres. */
  async function emulateMedia(change) {
    media = { ...media, ...change };
    await page.emulateMedia(change);
    // «Som systemet» løses i appen (state/theme.ts) når nettleseren melder at fargevalget er endret; vent
    // til roten har fått det nye temaet, så neste lesing ikke ser det gamle.
    if (
      change.colorScheme &&
      change.colorScheme !== "no-preference" &&
      page.url().startsWith(url)
    ) {
      await page
        .waitForFunction(
          (scheme) => {
            const chosen = localStorage.getItem("setika.theme");
            return (
              (chosen && chosen !== "system") || document.documentElement.dataset.theme === scheme
            );
          },
          change.colorScheme,
          { timeout: 5000 },
        )
        .catch(() => undefined);
    }
  }

  /** Last siden på nytt og vent til oppstarten er ferdig. */
  async function reload() {
    await idle();
    // Webappen tar kopien av økten 300 ms etter siste endring (`web/engine.worker.ts`); en
    // omlasting før den er skrevet, mister endringen.
    if (WEB) await page.waitForTimeout(600);
    await page.reload();
    await idle();
  }

  /**
   * Tom motor, tom arbeidsmappe og en ny side. Appen starter i CAS, og der står den til testen
   * velger noe annet; `start` velger en annen delapp med en gang.
   * @param {{ start?: string | null }} [options]
   */
  async function reset({ start = null } = {}) {
    // Det forrige siden holder på med, skal ikke treffe den nye motoren. En side som aldri blir
    // ledig etter en feilet test, lukkes likevel.
    if (page.url().startsWith(url)) await idle(5000).catch(() => undefined);
    // Opptaket av den gamle konteksten kastes; `open` starter et nytt.
    tracing = false;
    await context.close();
    await rpc("test_reset");
    await rpc("test_set_dialog_path", { name: null });
    for (const name of readdirSync(work)) {
      if (name !== "data") rmSync(join(work, name), { recursive: true, force: true });
    }
    errors.length = 0;
    // Den nye siden er klar før feilen meldes, så neste test kan gå.
    const earlier = diagnostics.splice(0);
    await open();
    await page.goto(url);
    await tabs().waitFor();
    await idle();
    if (start) {
      await app(start);
      // Fokus blir ikke stående på knappen som ble klikket.
      await page.evaluate(() => document.activeElement?.blur?.());
    }
    noDiagnostics(earlier);
  }

  return {
    /** Siden byttes ut av `reset`. */
    get page() {
      return page;
    },
    /** Konteksten byttes ut av `reset`; faner i samme kontekst deler lager (webappens lagring per fane). */
    get context() {
      return context;
    },
    url,
    work,
    errors,
    rpc,
    objects,
    named,
    eval: evalText,
    setSurface,
    idle,
    until,
    press,
    show,
    properties,
    analyse,
    language,
    tabs,
    canvas,
    screen,
    click,
    drag,
    type,
    typeWithSliders,
    rowSlider,
    typeAll,
    field,
    inputError,
    casRows,
    casSet: (row, text) => casSet(`[data-cas-row="${row}"]`, text),
    casValue: (row) => casValue(`[data-cas-row="${row}"]`),
    casCaret: (row) => casCaret(`[data-cas-row="${row}"]`),
    casFocus: (row) => casFocus(`[data-cas-row="${row}"]`),
    rowDefining,
    casField,
    casLine,
    casAnswer,
    casError,
    casEye,
    casOpen,
    casEnter,
    casType,
    casTypeAll,
    casShow,
    casTypeWithSliders,
    casConstruct,
    casMenu,
    casMenuItem,
    casRowFor,
    casProperties,
    casAnalyse,
    aria,
    casView,
    drawList,
    drawn,
    dialog,
    closed,
    menu,
    view,
    chooseTheme,
    written,
    answerDownloads,
    app,
    tool,
    emulateMedia,
    reload,
    reset,
    stop,
  };
}
