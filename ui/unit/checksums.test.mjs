// KR6: sjekksummene (scripts/checksums.mjs) dekker alle filene i bygget, og en kopi som avviker i én
// fil, blir funnet.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, it } from "vitest";
import { sums, verify } from "../scripts/checksums.mjs";

let dir;
afterEach(() => dir && rmSync(dir, { recursive: true, force: true }));

function build() {
  dir = mkdtempSync(join(tmpdir(), "sums-"));
  mkdirSync(join(dir, "engine"));
  writeFileSync(join(dir, "index.html"), "<p>Setika</p>");
  writeFileSync(join(dir, "engine", "motor.wasm"), "wasm");
  writeFileSync(join(dir, "SHA256SUMS"), "gammel");
  return dir;
}

describe("checksums", () => {
  it("lister alle filene sortert, uten SHA256SUMS selv, i shasum-form", () => {
    assert.deepEqual(
      sums(build())
        .trim()
        .split("\n")
        .map((line) => line.split("  ")[1]),
      ["engine/motor.wasm", "index.html"],
    );
    assert.match(sums(dir), /^[0-9a-f]{64} {2}engine\/motor\.wasm\n/);
  });

  it("finner en fil som er ulik eller mangler i en kopi", async () => {
    const list = sums(build());
    const served = { "index.html": "<p>Setika</p>", "engine/motor.wasm": "endret" };
    const get = async (url) => {
      const text = served[url.pathname.slice(1)];
      return text === undefined ? new Response("", { status: 404 }) : new Response(text);
    };
    assert.deepEqual(await verify("http://kopi.test/", list, get), ["engine/motor.wasm: ulik"]);
    delete served["index.html"];
    assert.deepEqual(await verify("http://kopi.test/", list, get), [
      "engine/motor.wasm: ulik",
      "index.html: 404",
    ]);
  });
});
