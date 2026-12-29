// Felles oppsett for `pnpm e2e`, `pnpm e2e:files` og `pnpm e2e:web` (`--test-global-setup`):
// testserveren bygges én gang per kjøring, ikke én gang per fil (3 s per fil selv uten endringer,
// målt 2026-12-08). Testfilene kjøres i egne prosesser og arver miljøet.
import { constants, cpSync, existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { buildServer, WEB } from "./harness.mjs";

/** Hvor mange testfiler som kjøres samtidig. Hver fil har egen server, port og nettleser. */
export const CONCURRENCY = Number(process.env.E2E_CONCURRENCY ?? 5);

const ui = resolve(dirname(fileURLToPath(import.meta.url)), "..");
let copy;

export function globalSetup() {
  // Webappen (E2E_WEB=1) har motoren i nettleseren og trenger ingen testserver.
  if (!WEB) process.env.E2E_SERVER_BIN ||= buildServer();
  // Bygget siden lastes fra, kopieres unna: `pnpm build` og `pnpm build:web` tømmer mappen først,
  // og en side som åpnes mens et bygg i samme mappe pågår, får 404 (#58, som #45 i stress.mjs).
  // På APFS er kopien en klon og tar ikke plass.
  const served = resolve(ui, process.env.E2E_DIST ?? (WEB ? "dist-web" : "dist"));
  copy = mkdtempSync(join(tmpdir(), "setika-e2e-dist-"));
  // `smoke.mjs`, `shard.mjs` og `webkit.mjs` kaller globalSetup selv uten teardown: kopien ryddes
  // også når prosessen avslutter, med og uten feil, og også når kopieringen feiler.
  process.once("exit", globalTeardown);
  cpSync(served, copy, { recursive: true, mode: constants.COPYFILE_FICLONE });
  // Tømte et samtidig bygg mappen mens den ble kopiert, ville hver test ventet 30 s på en tom side.
  if (!existsSync(join(copy, "index.html"))) {
    throw new Error(`${served} mangler index.html: bygg ferdig før testene startes`);
  }
  process.env.E2E_DIST = copy;
}

export function globalTeardown() {
  if (copy) rmSync(copy, { recursive: true, force: true });
  copy = undefined;
}
