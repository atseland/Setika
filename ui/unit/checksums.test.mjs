// KR6: sjekksummene (scripts/checksums.mjs) dekker alle filene i bygget, og en kopi som avviker i én
// fil, blir funnet.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, it } from "vitest";
import { parseSums, sums, verify } from "../scripts/checksums.mjs";

let dir;
afterEach(() => dir && rmSync(dir, { recursive: true, force: true }));

function build() {
  dir = mkdtempSync(join(tmpdir(), "sums-"));
  mkdirSync(join(dir, "engine"));
  mkdirSync(join(dir, "pyodide", "0123abcd"), { recursive: true });
  writeFileSync(join(dir, "index.html"), "<p>Setika</p>");
  writeFileSync(join(dir, "versjon.json"), "{}");
  writeFileSync(join(dir, "engine", "setika_web.js"), "js");
  writeFileSync(join(dir, "engine", "setika_web_bg.wasm"), "wasm");
  writeFileSync(join(dir, "pyodide", "0123abcd", "pyodide.mjs"), "py");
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
      [
        "engine/setika_web.js",
        "engine/setika_web_bg.wasm",
        "index.html",
        "pyodide/0123abcd/pyodide.mjs",
        "versjon.json",
      ],
    );
    assert.match(sums(dir), /^[0-9a-f]{64} {2}engine\/setika_web\.js\n/);
  });

  it("finner en fil som er ulik eller mangler i en kopi", async () => {
    const list = sums(build());
    const served = {
      "index.html": "<p>Setika</p>",
      "versjon.json": "{}",
      "engine/setika_web.js": "js",
      "engine/setika_web_bg.wasm": "endret",
      "pyodide/0123abcd/pyodide.mjs": "py",
    };
    const get = async (url) => {
      const text = served[url.pathname.slice(1)];
      return text === undefined ? new Response("", { status: 404 }) : new Response(text);
    };
    assert.deepEqual(await verify("http://kopi.test/", list, get), [
      "engine/setika_web_bg.wasm: ulik",
    ]);
    delete served["index.html"];
    assert.deepEqual(await verify("http://kopi.test/", list, get), [
      "engine/setika_web_bg.wasm: ulik",
      "index.html: 404",
    ]);
  });

  it("avviser en tom, ugyldig eller ufullstendig liste i stedet for å si at alt er likt", async () => {
    const list = sums(build());
    const never = async () => assert.fail("ingen fil skal hentes");
    for (const [bad, why] of [
      ["", /tom/],
      ["\n\n", /tom/],
      ["ikke en sjekksum\n", /ugyldig/],
      [`${"a".repeat(64)}  ../hemmelig\n${list}`, /ugyldig/],
      [`${"a".repeat(64)}  /etc/passwd\n${list}`, /ugyldig/],
      [`${list}${list.split("\n")[0]}\n`, /to ganger/],
      [
        list
          .split("\n")
          .filter((line) => !line.endsWith("index.html"))
          .join("\n"),
        /index\.html/,
      ],
      [
        list
          .split("\n")
          .filter((line) => !line.includes("pyodide/"))
          .join("\n"),
        /pyodide/,
      ],
    ]) {
      assert.throws(() => parseSums(bad), why);
      await assert.rejects(verify("http://kopi.test/", bad, never), why);
    }
  });
});
