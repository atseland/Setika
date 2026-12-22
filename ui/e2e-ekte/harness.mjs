// Webappen i ekte Safari (safaridriver) og ekte Firefox (geckodriver) gjennom WebDriver. Playwright
// kan ikke snakke WebDriver (og bruker egne bygg av WebKit og Firefox), så disse testene bruker
// WebdriverIO, som `ui/e2e-app` også gjør. Se «Ekte Safari og Firefox» i docs/TESTING.md.
//
// Webappen serveres av `scripts/serve-web.mjs` (som `smoke:web`), og motoren kalles gjennom
// `window.__setikaRpc` i siden, som i `ui/e2e/harness.mjs`.
//
// Nettleseren velges med E2E_EKTE (safari eller firefox). Safari tillater bare én automatisert økt
// om gangen på maskinen, så testfilene kjøres etter hverandre, og hver fil har én økt.
import { spawn, spawnSync } from "node:child_process";
import { randomUUID } from "node:crypto";
import { once } from "node:events";
import { mkdirSync, mkdtempSync, readdirSync, rmSync } from "node:fs";
import net from "node:net";
import { homedir, tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";

// Rolig logg fra webdriverio; må settes før pakken lastes.
process.env.WDIO_LOG_LEVEL ??= "warn";
const { remote } = await import("webdriverio");

const ui = resolve(dirname(fileURLToPath(import.meta.url)), "..");

export const BROWSER = process.env.E2E_EKTE;
if (BROWSER !== "safari" && BROWSER !== "firefox") {
  throw new Error("E2E_EKTE må være «safari» eller «firefox» (pnpm -C ui e2e:ekte <nettleser>)");
}

/** Lengste ventetid. Romslig, så en travel maskin ikke feller en test. */
export const TIMEOUT = 30_000;
/** Tasten som markerer alt i et felt sammen med «a», og som er Ctrl i nettleseren. */
export const CTRL = "Control";

function freePort() {
  return new Promise((done, failed) => {
    const server = net.createServer();
    server.once("error", failed);
    server.listen(0, "127.0.0.1", () => {
      const { port } = server.address();
      server.close(() => done(port));
    });
  });
}

/** Vent til driveren svarer på `/status`. */
async function driverReady(port, process_) {
  const deadline = Date.now() + 20_000;
  while (Date.now() < deadline) {
    if (process_.exitCode !== null) throw new Error(`driveren avsluttet (${process_.exitCode})`);
    try {
      const reply = await fetch(`http://127.0.0.1:${port}/status`);
      if (reply.status < 500) return;
    } catch {
      // Driveren lytter ikke ennå.
    }
    await new Promise((done) => setTimeout(done, 100));
  }
  throw new Error("driveren svarte ikke");
}

/**
 * safaridriver kan bare styre en Safari den selv har startet. Kjører Safari allerede (brukerens
 * egen), avviser Safari økten («Safari was not launched for automation») og safaridriver gir opp
 * etter 30 s med en uklar feil. Si det rett ut i stedet, uten å røre Safari.
 */
function assertSafariNotRunning() {
  const found = spawnSync("pgrep", ["-f", "Safari\\.app/Contents/MacOS/Safari$"], {
    encoding: "utf8",
  });
  const pids = found.stdout.split("\n").filter(Boolean);
  if (pids.length) {
    throw new Error(
      `Safari kjører allerede (PID ${pids.join(", ")}). safaridriver kan bare styre en Safari den selv starter: avslutt Safari (Cmd-Q) og kjør på nytt. Testen avslutter ikke Safari for deg.`,
    );
  }
}

/** Start driveren på en ledig port. Gir prosessen, så den kan stoppes på PID. */
async function startDriver() {
  if (BROWSER === "safari") assertSafariNotRunning();
  const port = await freePort();
  const command = BROWSER === "safari" ? "safaridriver" : "geckodriver";
  // geckodriver gir Firefox port 9222 til WebDriver BiDi som standard. Lytter en annen nettleser
  // der (fjernfeilsøking i Chromium-baserte nettlesere), starter Firefox uten den og økta faller bort.
  const args =
    BROWSER === "safari"
      ? ["-p", String(port)]
      : ["--port", String(port), "--websocket-port", String(await freePort()), "--log", "error"];
  const driver = spawn(command, args, { stdio: ["ignore", "inherit", "inherit"] });
  try {
    await driverReady(port, driver);
  } catch (error) {
    driver.kill();
    throw error;
  }
  return { driver, port };
}

/**
 * Start webappen og en økt i nettleseren. Gir `{ b, url, work, rpc, idle, until, reset, errors,
 * stop }`; `b` er WebdriverIO-nettleseren. `work` er mappen Firefox laster ned til og testene
 * legger filer i. Safari laster ned til `~/Downloads` og lar seg ikke styre (se TESTING.md).
 */
export async function start({ downloads: wantsDownloads = false } = {}) {
  const work = mkdtempSync(join(tmpdir(), "setika-ekte-"));
  // Firefox laster ned til arbeidsmappen. Safari laster alltid ned til brukerens nedlastingsmappe;
  // testene leser og rydder bare filene med øktens eget navneprefiks (`newDownloads`).
  const downloads =
    BROWSER === "safari" ? join(homedir(), "Downloads") : join(work, "nedlastinger");
  mkdirSync(downloads, { recursive: true });
  // Testen gir hver nedlasting et navn med dette prefikset (se `ready`), og ser bare på og rydder
  // filer med det. Brukerens egne filer i nedlastingsmappa (Safari bruker `~/Downloads`) røres
  // aldri, og en økt uten nedlastinger (`wantsDownloads` av) rydder ikke.
  const prefix = `setika-ekte-${randomUUID().slice(0, 12)}-`;
  const server = spawn(
    process.execPath,
    [join(ui, "scripts/serve-web.mjs"), "--dist", join(ui, "dist-web"), "--port", "0", "--stdin"],
    { stdio: ["pipe", "pipe", "inherit"] },
  );
  let driverProcess;
  let b;
  let stopped = false;

  async function stop() {
    if (stopped) return;
    stopped = true;
    try {
      // Lukker vinduet testen åpnet og avslutter økten; brukerens egne vinduer røres ikke.
      await b?.deleteSession();
    } catch {
      // Økten er borte.
    }
    // Driveren og serveren stoppes på PID. Serveren avslutter når standard inn lukkes.
    if (driverProcess && driverProcess.exitCode === null) {
      const exited = once(driverProcess, "exit");
      driverProcess.kill("SIGTERM");
      const kill = setTimeout(() => driverProcess.kill("SIGKILL"), 5000);
      await exited;
      clearTimeout(kill);
    }
    if (server.exitCode === null && server.signalCode === null) {
      const exited = once(server, "exit");
      server.stdin.end();
      const kill = setTimeout(() => server.kill("SIGKILL"), 5000);
      await exited;
      clearTimeout(kill);
    }
    clearDownloads();
    rmSync(work, { recursive: true, force: true });
  }
  // Ryddes også når køen avslutter oss med et signal.
  const onSignal = () => {
    driverProcess?.kill("SIGKILL");
    server.kill("SIGKILL");
    process.exit(128);
  };
  for (const signal of ["SIGTERM", "SIGINT", "SIGHUP"]) process.once(signal, onSignal);

  let url;
  try {
    url = await new Promise((done, failed) => {
      server.once("error", failed);
      server.once("exit", (code) => failed(new Error(`webserveren avsluttet (${code})`)));
      createInterface({ input: server.stdout }).on("line", (line) => {
        if (line.startsWith("listening ")) done(line.slice("listening ".length));
      });
    });
    const { driver, port } = await startDriver();
    driverProcess = driver;
    const capabilities =
      BROWSER === "safari"
        ? { browserName: "safari", unhandledPromptBehavior: "accept" }
        : {
            browserName: "firefox",
            unhandledPromptBehavior: "accept",
            // Klassisk WebDriver er nok; BiDi gir bare støy i loggen for XPath.
            webSocketUrl: false,
            "moz:firefoxOptions": {
              // Nedlastinger lagres rett i arbeidsmappen, uten spørsmål.
              prefs: {
                "browser.download.folderList": 2,
                "browser.download.dir": downloads,
                "browser.download.useDownloadDir": true,
                "browser.download.alwaysOpenPanel": false,
                "browser.helperApps.neverAsk.saveToDisk":
                  "application/octet-stream,application/x-setika,application/pdf,text/csv,image/png,image/svg+xml",
                "intl.accept_languages": "nb-NO, nb",
              },
              args: process.env.E2E_EKTE_VIS === "1" ? [] : ["-headless"],
            },
          };
    b = await remote({
      hostname: "127.0.0.1",
      port,
      path: "/",
      logLevel: "warn",
      connectionRetryCount: 1,
      capabilities,
    });
    await b.setWindowSize(1440, 900);
    await b.url(url);
    await ready();
  } catch (error) {
    await stop();
    throw error;
  }

  /** Vent til siden har lastet appen og motoren, og lytt etter feil. */
  async function ready() {
    await b.waitUntil(() => b.execute(() => typeof window.__setikaRpc === "function"), {
      timeout: 60_000,
      timeoutMsg: "motoren i siden ble ikke klar",
      interval: 100,
    });
    if (wantsDownloads) {
      // Nedlastingen får et navn som bare denne økten bruker: appen klikker på en `<a download>`.
      await b.execute((pre) => {
        if (window.__ekteNavn) return;
        window.__ekteNavn = true;
        HTMLAnchorElement.prototype.click = function navngi() {
          if (this.hasAttribute("download")) this.download = pre + this.download;
          return HTMLElement.prototype.click.call(this);
        };
      }, prefix);
    }
    // Klassisk WebDriver gir ingen konsoll. Feil fra nå av samles i siden og leses av `errors`.
    await b.execute(() => {
      if (window.__ekteFeil) return;
      window.__ekteFeil = [];
      const log = console.error.bind(console);
      console.error = (...args) => {
        window.__ekteFeil.push(args.map(String).join(" "));
        log(...args);
      };
      window.addEventListener("error", (e) => window.__ekteFeil.push(String(e.message)));
      window.addEventListener("unhandledrejection", (e) =>
        window.__ekteFeil.push(`ubehandlet løfte: ${e.reason}`),
      );
    });
  }

  /** Feil siden har meldt siden forrige `reset`. */
  const errors = () => b.execute(() => window.__ekteFeil ?? []);

  /** Kall en kommando i motoren utenom grensesnittet. */
  async function rpc(command, args = {}) {
    const reply = await b.execute(
      (c, a) =>
        window.__setikaRpc(c, a).then(
          (ok) => ok,
          (e) => ({ error: { message: String(e) } }),
        ),
      command,
      args,
    );
    if (reply?.error !== undefined) {
      throw Object.assign(new Error(reply.error.message), { error: reply.error });
    }
    return reply?.ok ?? reply;
  }

  /** Vent til grensesnittet er ledig: ingen kall underveis, og skjermen tegnet. */
  async function idle(timeout = TIMEOUT) {
    await b.waitUntil(
      () =>
        b.execute(() =>
          window.__setikaIdle
            ? window.__setikaIdle().then(
                () => true,
                () => false,
              )
            : false,
        ),
      { timeout, timeoutMsg: "grensesnittet ble ikke ledig", interval: 50 },
    );
  }

  /** Vent til `probe` gir noe sant, og til grensesnittet har tatt igjen. */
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
      await new Promise((done) => setTimeout(done, 50));
    }
  }

  /** Filene denne økten har lastet ned (navn med øktens prefiks), ferdig skrevet. */
  function newDownloads() {
    if (!wantsDownloads) return [];
    try {
      return readdirSync(downloads).filter(
        (name) => name.startsWith(prefix) && !name.endsWith(".download"),
      );
    } catch {
      return [];
    }
  }

  /** Fjern filene økten lastet ned. Bare navn med øktens eget prefiks og `.setika` slettes. */
  function clearDownloads() {
    for (const name of newDownloads()) {
      if (name.endsWith(".setika")) rmSync(join(downloads, name), { force: true });
    }
  }

  /**
   * En ny, tom motor: siden lastes på nytt (nettleserens spørsmål ved lukking godtas av økten).
   * Dokumentet tømmes først: i Firefox teller ikke `about:blank` i historikken, så `about:blank` og
   * adressen på nytt er «samme adresse på nytt» (docs/webapp.md), og kopien hentes fram igjen.
   */
  async function reset() {
    await rpc("new_document");
    // Kopien tas 300 ms etter siste endring.
    await b.pause(600);
    await b.execute(() => {
      try {
        localStorage.clear();
      } catch {
        // Lageret er ikke tilgjengelig.
      }
    });
    await b.url("about:blank");
    await b.url(url);
    await ready();
    await idle();
    clearDownloads();
  }

  return { b, url, work, downloads, newDownloads, rpc, idle, until, reset, errors, stop, ready };
}
