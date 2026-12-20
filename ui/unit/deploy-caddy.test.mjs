// KR5: deploy/Caddyfile (egen vert, docs/drift.md) sender den samme CSP-en som appen har i tauri.conf.json, og de
// headerne webappen trenger for isolering.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { it } from "vitest";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const caddy = readFileSync(join(root, "deploy", "Caddyfile"), "utf8");
const tauri = JSON.parse(readFileSync(join(root, "src-tauri", "tauri.conf.json"), "utf8"));

it("CSP-en i deploy/Caddyfile er lik appens", () => {
  const csp = caddy.match(/Content-Security-Policy "([^"]*)"/)?.[1];
  assert.equal(csp, tauri.app.security.csp);
});

it("deploy/Caddyfile gir isolering", () => {
  assert.match(caddy, /Cross-Origin-Opener-Policy same-origin/);
  assert.match(caddy, /Cross-Origin-Embedder-Policy require-corp/);
});

it("deploy/Caddyfile lar en isolert side på et annet domene vise appen i en ramme (TAO)", () => {
  assert.match(caddy, /Cross-Origin-Resource-Policy cross-origin/);
});
