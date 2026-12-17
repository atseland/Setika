// Pyodide-settet appen bygges med: nøkkelen skal svare til innholdet, og mappen nøkkelen peker på,
// skal være sin egen (ikke det delte arbeidsområdet `site`, som et annet arbeidstre kan bytte ut).
import assert from "node:assert/strict";
import { realpathSync } from "node:fs";
import { basename } from "node:path";
import { test } from "node:test";
import { keyOf, pyodideDir, pyodideKey } from "./pyodide-dir.mjs";

test("nøkkelen peker på en mappe med det samme innholdet, med nøkkelen som navn", () => {
  const key = pyodideKey();
  const target = realpathSync(pyodideDir());
  assert.equal(basename(target), key);
  assert.equal(keyOf(target), key);
});
