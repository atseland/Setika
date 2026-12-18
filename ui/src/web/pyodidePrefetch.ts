// Webappen henter Pyodide og pakkene i bakgrunnen etter oppstart (D336, docs/python.md), så første
// «Kjør» i Python ikke venter på nedlastingen. Bare filene hentes, til nettleserens hurtiglager
// (tjeneren sender `immutable` under `pyodide/<nøkkel>/`); Python-workeren startes ikke. Adressene er
// de workeren selv ber om (python/pyodideFiles.ts), så den treffer de samme oppføringene.
//
// Tilstanden står i `data-pyodide-prefetch` på <html> (e2e/web-pyodide.test.mjs leser den):
// waiting, fetching, done, skipped (sparemodus), stopped (Python startet først) eller failed.
import { PYODIDE_URL } from "../python/pyodideUrl";
import { type PyodideLock, preloadUrls, pythonStarted } from "../python/pyodideFiles";

/** Så lenge venter hentingen etter at siden er lastet, så oppstarten får nettet og maskinen først. */
const DELAY_MS = 3000;

type State = "waiting" | "fetching" | "done" | "skipped" | "stopped" | "failed";

const setState = (state: State) => {
  document.documentElement.dataset.pyodidePrefetch = state;
  if (state === "done" || state === "failed" || state === "stopped")
    document.documentElement.dataset.pyodidePrefetchMs = String(Math.round(performance.now()));
};

/** Hent én fil og les den ferdig (uten å holde den i minnet), så den blir lagret i hurtiglageret. */
async function fetchFile(url: string): Promise<Response> {
  const response = await fetch(url, { priority: "low" });
  if (!response.ok) throw new Error(`${response.status} ${url}`);
  return response;
}

async function drain(response: Response) {
  const reader = response.body?.getReader();
  if (!reader) return;
  while (!(await reader.read()).done);
}

async function run() {
  setState("fetching");
  const lockUrl = `${PYODIDE_URL}pyodide-lock.json`;
  const lock = (await (await fetchFile(lockUrl)).json()) as PyodideLock;
  for (const url of preloadUrls(PYODIDE_URL, lock)) {
    if (url === lockUrl) continue;
    if (pythonStarted()) return setState("stopped");
    await drain(await fetchFile(url));
  }
  setState("done");
}

/** Start forhåndshentingen når siden er lastet og i ro. Feil er stille (bare debug-logg). */
export function prefetchPyodide() {
  const connection = (navigator as Navigator & { connection?: { saveData?: boolean } }).connection;
  if (connection?.saveData) return setState("skipped");
  setState("waiting");
  const start = () =>
    setTimeout(() => {
      const go = () =>
        void run().catch((error: unknown) => {
          setState("failed");
          console.debug("forhåndshenting av Pyodide feilet:", error);
        });
      if ("requestIdleCallback" in window) requestIdleCallback(go, { timeout: 5000 });
      else go();
    }, DELAY_MS);
  if (document.readyState === "complete") start();
  else window.addEventListener("load", start, { once: true });
}
