// Hvilke filer Python-workeren henter fra Pyodide-settet. Delt mellom workeren (worker.ts) og
// webappens forhåndshenting (web/pyodidePrefetch.ts), så de ber om nøyaktig de samme adressene.
// Uten `document`, så både workeren og enhetstestene kan bruke den.

/**
 * Pakkene workeren laster i bakgrunnen når kjernen er klar, i denne rekkefølgen. scipy (16 MB, nesten
 * halvparten) er ikke med: den lastes når koden importerer den (KR13, docs/udir-krav.md).
 */
export const PRELOAD = ["numpy", "matplotlib"];

/**
 * Kjernefilene `loadPyodide` henter, i den rekkefølgen den henter dem. Samme liste som `CORE_FILES` i
 * scripts/pyodide-dir.mjs (enhetstesten sjekker det).
 */
export const CORE_FILES = [
  "pyodide.mjs",
  "pyodide.asm.mjs",
  "pyodide.asm.wasm",
  "python_stdlib.zip",
];

/** Det fra `pyodide-lock.json` som trengs for å finne hjulene. */
export interface PyodideLock {
  packages: Partial<Record<string, { file_name: string; depends: string[] }>>;
}

/**
 * Hjulene `names` trenger, med avhengigheter, i lasterekkefølge: avhengigheter før pakken, og hver
 * fil én gang. Kaster når låsefila mangler en pakke.
 */
export function wheelFiles(lock: PyodideLock, names: readonly string[]): string[] {
  const files: string[] = [];
  const seen = new Set<string>();
  const visit = (name: string) => {
    if (seen.has(name)) return;
    seen.add(name);
    const entry = lock.packages[name];
    if (!entry) throw new Error(`pyodide-lock.json mangler pakken ${name}`);
    for (const dependency of entry.depends) visit(dependency);
    files.push(entry.file_name);
  };
  for (const name of names) visit(name);
  return files;
}

/** Alle adressene workeren ber om for kjernen og `PRELOAD`, med settet under `baseUrl`. */
export function preloadUrls(baseUrl: string, lock: PyodideLock): string[] {
  return [...CORE_FILES, "pyodide-lock.json", ...wheelFiles(lock, PRELOAD)].map(
    (file) => `${baseUrl}${file}`,
  );
}

let started = false;
/** Python-workeren er startet; da henter den filene selv (runner.ts). */
export const markPythonStarted = () => {
  started = true;
};
export const pythonStarted = () => started;
