// Bygger motoren som WebAssembly og legger den i `dist-web/engine/`.
// Kjøres av `pnpm build:web` etter `vite build --mode web --outDir dist-web`
// (vite tømmer mappa, så motoren må komme etterpå). Se docs/webapp.md.
import { spawnSync } from "node:child_process";
import { readdirSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ui = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const root = resolve(ui, "..");
const out = join(ui, "dist-web", "engine");
// KR6: motoren skal bli lik uansett hvem som bygger. Panikkmeldingene fra avhengighetene har den
// absolutte stien til Cargos lager (`~/.cargo/registry/…`); den skrives om til `/cargo`, så bare
// innholdet teller. (`trim-paths` i Cargo er ikke stabil i 1.100.)
const cargoHome = process.env.CARGO_HOME ?? join(homedir(), ".cargo");
// JSON.stringify gir en gyldig TOML-streng, også for Windows-stier (`C:\Users\…`).
const remap = `target.wasm32-unknown-unknown.rustflags=[${JSON.stringify(`--remap-path-prefix=${cargoHome}=/cargo`)}]`;

const cargo = spawnSync(
  "cargo",
  [
    "build",
    "-p",
    "setika-web",
    "--target",
    "wasm32-unknown-unknown",
    "--profile",
    "web",
    "--message-format=json-render-diagnostics",
    "--config",
    remap,
  ],
  { cwd: root, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"], maxBuffer: 1 << 28 },
);
if (cargo.status !== 0) process.exit(cargo.status ?? 1);

let wasm;
for (const line of cargo.stdout.split("\n")) {
  if (!line.startsWith("{")) continue;
  const message = JSON.parse(line);
  if (message.reason !== "compiler-artifact" || message.target?.name !== "setika_web") continue;
  wasm = message.filenames.find((name) => name.endsWith(".wasm")) ?? wasm;
}
if (!wasm) {
  console.error("fant ikke setika_web.wasm i utdata fra cargo");
  process.exit(1);
}

// wasm-bindgen må ha samme versjon som craten (mise.toml i rota). Uten mise
// prøves en wasm-bindgen på PATH.
const args = ["--target", "web", "--no-typescript", "--out-dir", out, wasm];
let bindgen = spawnSync("mise", ["exec", "--", "wasm-bindgen", ...args], {
  cwd: root,
  stdio: "inherit",
});
if (bindgen.error) bindgen = spawnSync("wasm-bindgen", args, { cwd: root, stdio: "inherit" });
if (bindgen.status !== 0) process.exit(bindgen.status ?? 1);

for (const name of readdirSync(out)) {
  const bytes = statSync(join(out, name)).size;
  console.log(`engine/${name}: ${(bytes / 1e6).toFixed(2)} MB`);
}
