// Stitabellen til `pnpm -C ui affected` (e2e/affected-rules.mjs): ingen e2e-fil kan være stille
// uoppnåelig, og ingen regel peker på en fil som ikke finnes.
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { describe, it } from "vitest";
import { NOT_ROUTED, routedNames, testsFor } from "../e2e/affected-rules.mjs";

const e2e = new URL("../e2e/", import.meta.url);
const existing = readdirSync(e2e)
  .filter((f) => f.endsWith(".test.mjs"))
  .map((f) => f.slice(0, -".test.mjs".length));

describe("affected-rules", () => {
  it("hver e2e-fil står i en regel eller i NOT_ROUTED", () => {
    const routed = routedNames();
    const missing = existing.filter((n) => !routed.has(n) && !(n in NOT_ROUTED));
    assert.deepEqual(missing, [], "e2e-filer uten regel i e2e/affected-rules.mjs");
  });

  it("hver regel peker på en e2e-fil som finnes", () => {
    const gone = [...routedNames()].filter((n) => !existing.includes(n));
    assert.deepEqual(gone, [], "regler som peker på filer som ikke finnes");
  });

  it("NOT_ROUTED peker på filer som finnes", () => {
    for (const name of Object.keys(NOT_ROUTED)) assert.ok(existing.includes(name), name);
  });

  it("en Python-sti uten spesifikk regel gir alle python-testene", () => {
    const all = existing.filter((n) => n.startsWith("python-"));
    const got = testsFor("ui/src/python/ukjent_ny_fil.ts");
    for (const name of all) assert.ok(got.includes(name), name);
  });

  it("Python-stier gir de rette filene", () => {
    assert.ok(testsFor("ui/src/python/sandbox.ts").includes("python-sandbox"));
    assert.ok(testsFor("ui/src/python/store.ts").includes("python-save"));
    assert.ok(testsFor("ui/src/components/python/PythonTurtle.tsx").includes("python-turtle"));
  });
});
