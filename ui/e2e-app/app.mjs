// Starter den ekte Tauri-appen (WKWebView på macOS, WebView2 på Windows) og gir en WebDriver-økt mot den.
// Bygges av `pnpm e2e:app` (se package.json): debug-binær med UI innebygd og featuren
// `e2e-webdriver`, som legger en WebDriver-server i selve appen. Serveren starter bare når
// tjenesten setter `TAURI_WEBDRIVER_PORT`, og bare på 127.0.0.1.
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import net from "node:net";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

// Rolig logg fra webdriverio; må settes før pakken lastes.
process.env.WDIO_LOG_LEVEL ??= "warn";
const { cleanupWdioSession, startWdioSession } = await import("@wdio/tauri-service");

const here = path.dirname(fileURLToPath(import.meta.url));
const WINDOWS = process.platform === "win32";
export const BINARY =
  process.env.E2E_APP_BIN ||
  path.resolve(here, `../../target/debug/setika-app-e2e${WINDOWS ? ".exe" : ""}`);
/** Tasten som markerer alt i et felt sammen med «a». */
export const MOD = process.platform === "darwin" ? "Meta" : "Control";
export const SHOTS = path.resolve(here, "skjermbilder");

/** En ledig port på 127.0.0.1, ny for hver kjøring, så to kjøringer i køen ikke deler port. */
function freePort() {
  return new Promise((resolve, reject) => {
    const server = net.createServer();
    server.once("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const { port } = server.address();
      server.close(() => resolve(port));
    });
  });
}

/**
 * Er prosessen som lytter på `port` appen vi startet? Pluginen logger bare en feil og kjører videre
 * uten server når porten er tatt, og da kunne testen styrt en annen kjørings app. Appen vår har den
 * unike datamappa i miljøet sitt; `ps eww` viser miljøet til egne prosesser.
 */
function listenerPid(port, marker) {
  if (WINDOWS) return windowsListenerPid(port);
  const pids = execFileSync("lsof", ["-nP", `-iTCP:${port}`, "-sTCP:LISTEN", "-t"], {
    encoding: "utf8",
  })
    .split("\n")
    .filter(Boolean);
  const ours =
    pids.length === 1 &&
    execFileSync("ps", ["eww", "-p", pids[0]], { encoding: "utf8" }).includes(marker);
  return ours ? Number(pids[0]) : null;
}

/**
 * Windows: miljøet til en annen prosess kan ikke leses, så sjekken er svakere enn på macOS: én
 * prosess lytter på porten, og den kjører binæren testen startet (bildenavnet). To samtidige
 * kjøringer av samme binær skilles ikke; i VM-en kjøres én om gangen.
 */
function windowsListenerPid(port) {
  // Lyttende TCP-porter har fremmed adresse 0.0.0.0:0; tilstandsordet (LISTENING) er oversatt.
  const pids = new Set(
    execFileSync("netstat", ["-ano", "-p", "TCP"], { encoding: "utf8" })
      .split("\n")
      .map((line) => line.trim().split(/\s+/))
      .filter((cols) => cols[1] === `127.0.0.1:${port}` && cols[2] === "0.0.0.0:0")
      .map((cols) => cols.at(-1)),
  );
  if (pids.size !== 1) return null;
  const [pid] = pids;
  const image = execFileSync("tasklist", ["/FI", `PID eq ${pid}`, "/FO", "CSV", "/NH"], {
    encoding: "utf8",
  });
  return image.toLowerCase().startsWith(`"${path.basename(BINARY).toLowerCase()}"`)
    ? Number(pid)
    : null;
}

/** Sletter datamappa; på Windows kan filer i den være låst et øyeblikk etter at appen er stoppet. */
function removeDir(dir) {
  rmSync(dir, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
}

/**
 * Dreper appen og sletter datamappa når node avsluttes (også med SIGTERM/SIGINT fra køen eller et
 * tidsavbrudd), ellers lever appen videre og holder en plass i testkjor-køen. SIGKILL kan ikke fanges.
 * Settes opp idet mappa lages, før appen startes, så et signal under oppstarten også rydder. Appen
 * finnes på datamappa i miljøet sitt (`ps -E`), så pid-en trengs ikke på forhånd. På Windows finnes
 * ikke `ps -E`; der drepes pid-en `startApp` fant (med barneprosessene til WebView2), via funksjonen
 * som returneres. Mappa slettes bare når den er `owned`; ellers eier kalleren den.
 */
function guardLifetime(dir, owned = true) {
  // Vakta dreper prosesser med `dir` i miljøet; en tom sti ville treffe alle prosesser.
  if (!dir) throw new Error("guardLifetime trenger en mappesti");
  const known = new Set();
  const release = () => {
    try {
      if (WINDOWS) {
        for (const pid of known)
          execFileSync("taskkill", ["/PID", String(pid), "/T", "/F"], { stdio: "ignore" });
      } else {
        // macOS: `-E` viser miljøet; procps på Linux har ikke `-E`, der gjør BSD-formen `eww` det.
        const psArgs =
          process.platform === "linux"
            ? ["axeww", "-o", "pid=,command="]
            : ["-A", "-ww", "-E", "-o", "pid=,command="];
        for (const line of execFileSync("ps", psArgs, { encoding: "utf8" }).split("\n")) {
          const pid = Number(line.trim().split(/\s+/)[0]);
          if (pid && pid !== process.pid && line.includes(dir)) process.kill(pid, "SIGKILL");
        }
      }
    } catch {
      // ps/taskkill feilet, eller prosessen er borte eller kan ikke drepes.
    }
    if (owned) removeDir(dir);
  };
  process.once("exit", release);
  for (const signal of ["SIGTERM", "SIGINT", "SIGHUP"]) {
    process.once(signal, () => {
      release();
      process.exit(128);
    });
  }
  // `forget` etter stopp: Windows gjenbruker pid-er, og vakta skal ikke drepe en annen prosess senere.
  return { remember: (pid) => known.add(pid), forget: () => known.clear() };
}

/**
 * Sett nettsiden til `BxH` CSS-piksler (innerWidth x innerHeight): først WebDriver, så Tauri-vinduet
 * selv. Gir faktisk størrelse; skriver en feil i loggen når den ikke ble som ønsket.
 */
export async function resizeWindow(b, spec) {
  const [width, height] = spec.split("x").map(Number);
  const inner = () => b.execute(() => [window.innerWidth, window.innerHeight]);
  const ok = async () => {
    const [w, h] = await inner();
    return Math.abs(w - width) <= 2 && Math.abs(h - height) <= 2;
  };
  try {
    await b.setWindowSize(width, height);
  } catch (error) {
    console.log(`setWindowSize virker ikke: ${error.message}`);
  }
  await b.pause(500);
  // setWindowSize gjelder ytre størrelse (med tittellinje); legg til det som mangler i innerflaten.
  const [iw, ih] = await inner();
  console.log(`etter setWindowSize: ${iw}x${ih}`);
  if (!(await ok())) {
    await b.setWindowSize(width + (width - iw), height + (height - ih));
    await b.pause(500);
  }
  if (!(await ok())) {
    try {
      await b.execute(
        (w, h) =>
          window.__TAURI_INTERNALS__.invoke("plugin:window|set_size", {
            label: window.__TAURI_INTERNALS__.metadata?.currentWindow?.label ?? "main",
            value: { Logical: { width: w, height: h } },
          }),
        width,
        height,
      );
    } catch (error) {
      console.log(`Tauri-vinduet kan ikke endres: ${String(error.message).split("\n")[0]}`);
    }
    await b.pause(800);
  }
  const [w, h] = await inner();
  console.log(
    `vindusstørrelse: ønsket ${width}x${height}, faktisk innerWidth x innerHeight ${w}x${h}`,
  );
  if (!(await ok())) console.error("vindusstørrelsen ble ikke som ønsket");
  return [w, h];
}

/** Venter til prosessen `pid` er borte (låsene den holdt, er da sluppet). */
async function exited(pid, timeout = 15_000) {
  const end = Date.now() + timeout;
  for (;;) {
    try {
      process.kill(pid, 0);
    } catch {
      return;
    }
    if (Date.now() > end) throw new Error(`prosessen ${pid} avsluttet ikke`);
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
}

/**
 * Start appen med en midlertidig datamappe, og gi `{ browser, port, pid, dir, stop, crash }`. `size`
 * (`"1008x536"`, ellers miljøvariabelen E2E_APP_SIZE) setter nettsiden til den størrelsen i CSS-piksler.
 * `env` legges til appens miljø, og `args` er kommandolinjen appen startes med. `dir` er mappa fra
 * en tidligere `startApp` som `crash` lot stå; da eier kalleren den og sletter den selv.
 */
export async function startApp({
  startTimeout = 60_000,
  size = process.env.E2E_APP_SIZE,
  env = {},
  args = [],
  dir: given,
} = {}) {
  const port = await freePort();
  // Appen lager datamappa i denne mappa (selftest::data_dir) og får aldri røre brukerens ekte data.
  // Mappa slettes i `stop`, også når appen avsluttes med signal og ikke rydder selv.
  if (given !== undefined && !given) throw new Error("startApp: dir er tom");
  const dir = given ?? mkdtempSync(path.join(tmpdir(), "setika-app-e2e-"));
  // En mappe kalleren eier, slettes ikke her, heller ikke når node avsluttes.
  const guard = guardLifetime(dir, !given);
  let browser;
  let pid;
  try {
    browser = await startWdioSession({
      browserName: "tauri",
      "tauri:options": { application: BINARY, args },
      "wdio:tauriServiceOptions": {
        appBinaryPath: BINARY,
        driverProvider: "embedded",
        embeddedPort: port,
        startTimeout,
        env: {
          SETIKA_E2E_TEMP_DATA: dir,
          // Uten fokus fra skrivebordet (E2E_APP_FOCUS=1 gir vanlig vindu).
          SETIKA_E2E_BACKGROUND: process.env.E2E_APP_FOCUS === "1" ? "0" : "1",
          ...env,
        },
      },
    });
    pid = listenerPid(port, dir);
    if (!pid) throw new Error(`porten ${port} er ikke bundet av appen testen startet`);
    guard.remember(pid);
    pids.set(browser, pid);
    if (size) await resizeWindow(browser, size);
  } catch (error) {
    if (browser) await cleanupWdioSession(browser).catch(() => {});
    if (!given) removeDir(dir);
    throw error;
  }
  return {
    browser,
    port,
    pid,
    dir,
    async stop() {
      try {
        await cleanupWdioSession(browser);
        guard.forget();
      } finally {
        if (!given) removeDir(dir);
      }
    },
    /**
     * Stopp appen brått, som et krasj: den rydder ingenting, og datamappa blir stående til
     * kalleren sletter den.
     */
    async crash() {
      if (WINDOWS) execFileSync("taskkill", ["/PID", String(pid), "/T", "/F"], { stdio: "ignore" });
      else process.kill(pid, "SIGKILL");
      await exited(pid);
      guard.forget();
      await cleanupWdioSession(browser).catch(() => {});
    },
  };
}

/** Prosess-ID-en til appen bak hver WebDriver-økt. */
const pids = new WeakMap();

/**
 * Feiler tydelig når webviewen er skjult: da kjører ikke requestAnimationFrame, WebGL tegner ikke, og
 * et tomt 3D-lerret ville ellers sett ut som en appfeil. På macOS er den skjult også når andre
 * vinduer dekker hele vinduet, så det hentes fram først.
 */
export async function assertWebviewVisible(browser) {
  const visible = () => browser.execute(() => document.visibilityState === "visible");
  if (await visible()) return;
  const pid = pids.get(browser);
  if (process.platform === "darwin" && pid) {
    const front = `set frontmost of (first process whose unix id is ${pid}) to true`;
    execFileSync("osascript", ["-e", `tell application "System Events" to ${front}`]);
  }
  await browser.waitUntil(visible, {
    timeout: 5_000,
    timeoutMsg:
      "webviewen er skjult, så WebGL tegner ikke: skjermen er låst eller sover, eller vinduet er dekket. Lås opp maskinen og kjør på nytt.",
  });
}

/**
 * CAS-feltet på rad `row`: et mattefelt (`<math-field>`) mens raden redigeres, ellers raden vist
 * som matte. WebDriver sin `setValue`/`getValue` virker ikke på mattefeltet; bruk hjelperne under.
 */
export const casField = (browser, row) => browser.$(`[data-cas-row="${row}"]`);

/** Teksten i CAS-rad `row` slik motoren leser den (utkastet i feltet, eller den lagrede raden). */
export const casValue = (browser, row) =>
  browser.execute((n) => {
    const el = document.querySelector(`[data-cas-row="${n}"]`);
    if (!el) return null;
    return "setText" in el ? el.text : (el.dataset.text ?? "");
  }, row);

/** Gi CAS-rad `row` fokus og vent til den er et mattefelt med fokus. */
export async function casFocus(browser, row) {
  await (await casField(browser, row)).click();
  await browser.waitUntil(
    () =>
      browser.execute((n) => {
        const el = document.activeElement;
        // Tastene når feltet først når MathLives tastemottaker har fokus (ca. 60 ms etter klikket).
        const ready = el?.shadowRoot?.activeElement?.classList.contains("ML__keyboard-sink");
        return (
          el?.localName === "math-field" && el.getAttribute("data-cas-row") === String(n) && ready
        );
      }, row),
    { timeout: 30_000, timeoutMsg: `ventet på mattefeltet på rad ${row}`, interval: 100 },
  );
}

/**
 * Sett teksten i CAS-rad `row` som programmet gjør (som innliming av hele teksten), med fokus i
 * feltet. Tastingen selv prøves med `browser.keys` (se smoke-testen).
 */
export async function casSet(browser, row, text) {
  await casFocus(browser, row);
  await browser.execute((n, t) => document.activeElement.setText(t), row, text);
}
