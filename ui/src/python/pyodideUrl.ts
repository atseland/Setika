// Adressen til Pyodide og pakkene, ved siden av appen (se scripts/fetch-pyodide.mjs).
// Nøkkelen følger innholdet og bygges inn av vite.config.ts, så filene kan hurtigbufres for alltid.
declare const __PYODIDE_KEY__: string;

export const PYODIDE_URL = new URL(`pyodide/${__PYODIDE_KEY__}/`, document.baseURI).href;
