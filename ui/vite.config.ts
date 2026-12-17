import { defineConfig, searchForWorkspaceRoot } from "vite";
import solid from "@solidjs/vite-plugin";
import { keyOf, pyodideDir, pyodideKey } from "./scripts/pyodide-dir.mjs";

// Python-delappen bruker delt minne (input() og Stopp), som krever at siden er
// cross-origin-isolert. Appen (tauri.conf.json) og e2e-testserveren sender de samme headerne.
const isolation = {
  "Cross-Origin-Opener-Policy": "same-origin",
  "Cross-Origin-Embedder-Policy": "require-corp",
};

// `--mode web` bygger webappen (`pnpm build:web`, docs/webapp.md): relative stier, så den kan
// ligge i hvilken som helst mappe på en statisk server.
export default defineConfig(({ command, mode }) => ({
  base: mode === "web" ? "./" : "/",
  plugins: [solid()],
  // Pyodide ligger under `pyodide/<nøkkel>/`, der nøkkelen følger innholdet (scripts/fetch-pyodide.mjs),
  // så filene kan hurtigbufres for alltid. Enhetstestene (vitest) trenger ikke settet.
  define: { __PYODIDE_KEY__: JSON.stringify(requirePyodideKey(command, mode)) },
  clearScreen: false,
  // Porten må stemme med devUrl i src-tauri/tauri.conf.json.
  server: {
    port: 1420,
    strictPort: true,
    headers: isolation,
    // «Om Setika» leser NOTICE, LICENSE og lisensene fra repo-rota (se AboutDialog.tsx). Første
    // oppføring er Vites standard, som `allow` ellers erstatter.
    fs: {
      allow: [
        searchForWorkspaceRoot(process.cwd()),
        "../NOTICE",
        "../LICENSE",
        "../docs/lisenser-skrifter.md",
        "../docs/lisenser-python.md",
        "../docs/lisenser",
      ],
    },
  },
  preview: { headers: isolation },
  worker: { format: "es" },
}));

function requirePyodideKey(command: string, mode: string): string {
  const key = pyodideKey();
  if (key === null) {
    if (mode === "test") return "";
    throw new Error("Fant ikke Pyodide i public/pyodide/. Kjør `pnpm pyodide` først.");
  }
  // Filene hurtigbufres for alltid under nøkkelen, så bygget må ha nøyaktig det innholdet nøkkelen sier.
  if (command === "build" && keyOf(pyodideDir()) !== key)
    throw new Error(
      `Pyodide i public/pyodide/${key}/ stemmer ikke med nøkkelen. Kjør \`pnpm pyodide\`.`,
    );
  return key;
}
