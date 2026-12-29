// Stitabellen til `pnpm -C ui affected` (e2e/affected-rules.mjs): ingen e2e-fil kan være stille
// uoppnåelig, og ingen regel peker på en fil som ikke finnes.
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { describe, it } from "vitest";
import { appRun, NOT_ROUTED, routedNames, RUST_ONLY, testsFor } from "../e2e/affected-rules.mjs";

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

  it("flyten, rutenettet, SVG-en og motorkallene har regler", () => {
    for (const path of [
      "crates/setika-api/src/flow.rs",
      "crates/setika-api/src/render/grid.rs",
      "crates/setika-api/src/render/svg.rs",
      "crates/setika-api/src/render/raster.rs",
      "crates/setika-api/src/render/region.rs",
      "ui/src/backend/api.ts",
    ])
      assert.ok(testsFor(path).length > 0, path);
    assert.ok(testsFor("crates/setika-api/src/render/svg.rs").includes("besvarelse"));
    assert.ok(testsFor("crates/setika-api/src/props.rs").includes("layout-ux"));
  });

  it("en endret testfil gir seg selv", () => {
    for (const name of existing.filter((n) => !(n in NOT_ROUTED)))
      assert.deepEqual(testsFor(`ui/e2e/${name}.test.mjs`), [name]);
  });

  it("en Python-sti uten spesifikk regel gir alle python-testene", () => {
    const all = existing.filter((n) => n.startsWith("python-"));
    const got = testsFor("ui/src/python/ukjent_ny_fil.ts");
    for (const name of all) assert.ok(got.includes(name), name);
  });

  it("hver fil i mattefeltets komponenter har en regel (#100)", () => {
    const dir = new URL("../src/components/math/", import.meta.url);
    for (const file of readdirSync(dir)) {
      const path = `ui/src/components/math/${file}`;
      assert.ok(testsFor(path).length > 0, path);
    }
  });

  it("Hypotesetest gir sannsynlighetstestene", () => {
    assert.ok(testsFor("crates/setika-api/src/hypothesis.rs").includes("probability"));
  });

  it("Python-stier gir de rette filene", () => {
    assert.ok(testsFor("ui/src/python/sandbox.ts").includes("python-sandbox"));
    assert.ok(testsFor("ui/src/python/store.ts").includes("python-save"));
    assert.ok(testsFor("ui/src/components/python/PythonTurtle.tsx").includes("python-turtle"));
  });

  // Den ekte appen leser svar og meldinger (cas3 endret en Løs-merknad som
  // ui/e2e-app/gjennomgang.test.mjs sjekker, uten at `affected` sa fra).
  it("CAS-svar, meldinger, skallet og app-testene ber om e2e:app", () => {
    for (const path of [
      "src-tauri/src/lib.rs",
      "ui/e2e-app/gjennomgang.test.mjs",
      "crates/setika-cas/src/solve.rs",
      "crates/setika-api/src/solve_note.rs",
      "crates/setika-api/src/cas/rows/run.rs",
      "crates/setika-geo/src/lists.rs",
      "crates/setika-geo/src/symbolic/evaluator.rs",
      "crates/setika-geo/src/construction/state.rs",
      "crates/setika-api/src/commands.rs",
      "ui/src/i18n/errors/nb.json",
      "ui/src/space/scene.ts",
    ])
      assert.deepEqual(appRun([path]), ["pnpm -C ui e2e:app"], path);
    for (const path of ["ui/src/components/sheet/SheetGrid.tsx", "docs/inntasting.md"])
      assert.deepEqual(appRun([path]), [], path);
    assert.deepEqual(appRun(["ui/e2e-app/linux/kjor.sh"]), ["sh ui/e2e-app/linux/kjor.sh"]);
  });

  it("eksporten og navnene i figuren har regler (#206)", () => {
    for (const path of [
      "crates/setika-api/src/render/export.rs",
      "crates/setika-doc/src/export.rs",
    ]) {
      for (const name of ["settings", "layout-ux", "geometry-dynamics"])
        assert.ok(testsFor(path).includes(name), `${path}: ${name}`);
    }
    assert.ok(testsFor("crates/setika-api/src/render/labels.rs").includes("graph-search"));
  });

  it("en endring i DTO-ene peker ut filene som bruker dem (E109)", () => {
    for (const path of ["crates/setika-api/src/dto.rs", "ui/src/generated/dto.ts"]) {
      const got = testsFor(path);
      for (const name of ["cas", "cas-rows", "graph-search", "document-state"])
        assert.ok(got.includes(name), `${path}: ${name}`);
    }
  });

  it("Løs-merknadene har e2e-regel, og Rust-tester trenger ingen", () => {
    assert.ok(testsFor("crates/setika-api/src/solve_note.rs").includes("cas"));
    assert.ok(RUST_ONLY.test("crates/setika-cas/tests/solve.rs"));
    assert.ok(RUST_ONLY.test("crates/setika-api/tests/it/cas.rs"));
    assert.ok(!RUST_ONLY.test("crates/setika-cas/src/solve.rs"));
  });
});
