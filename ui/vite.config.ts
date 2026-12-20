import { readdirSync } from "node:fs";
import { join } from "node:path";
import { defineConfig, searchForWorkspaceRoot, type Plugin } from "vite";
import solid from "@solidjs/vite-plugin";
import { generatedFile, loadHelp, sourceDir } from "./scripts/hjelp.mjs";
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
  plugins: [solid(), userHelp()],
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

/** Brukerhjelpen (docs/hjelp.md) som modulen `virtual:hjelp`: markdown i `hjelp/` blir HTML her,
    når appen bygges. Lenkene peker inn i hjelpepanelet (`HelpPanel.tsx`). */
function userHelp(): Plugin {
  const id = "virtual:hjelp";
  const resolved = `\0${id}`;
  // `virtual:hjelp-adresse` er adressen til chunken med hjelpen, så panelet kan prøve igjen med en
  // ny URL når lastingen feilet (nettlesere kan huske en mislykket modulimport). I dev finnes den
  // ikke (emitFile virker bare i bygget), og da prøver panelet `virtual:hjelp` på nytt.
  const address = "virtual:hjelp-adresse";
  const resolvedAddress = `\0${address}`;
  let building = false;
  let chunk: string | undefined;
  return {
    name: "setika-hjelp",
    configResolved: (config) => void (building = config.command === "build"),
    buildStart() {
      if (building) chunk = this.emitFile({ type: "chunk", id });
    },
    resolveId: (source) =>
      source === id ? resolved : source === address ? resolvedAddress : undefined,
    load(source) {
      if (source === resolvedAddress)
        return chunk
          ? `export default import.meta.ROLLDOWN_FILE_URL_${chunk};`
          : "export default undefined;";
      if (source !== resolved) return undefined;
      this.addWatchFile(generatedFile);
      for (const dir of [sourceDir, join(sourceDir, "kommandoer")])
        for (const file of readdirSync(dir))
          if (file.endsWith(".md")) this.addWatchFile(join(dir, file));
      const guide = loadHelp({
        links: {
          page: (page) => `#hjelp/side/${page}`,
          command: (command) => `#hjelp/kommando/${encodeURIComponent(command.id)}`,
        },
        // Panelet har h2 og sidetittelen h3; `##` i teksten blir h4.
        headingOffset: 2,
      });
      return `export default ${JSON.stringify(guide)};`;
    },
  };
}
