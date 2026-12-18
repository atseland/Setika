// Eksportnavnet til et Python-program (D343): etter oppgaven og deloppgaven.
import assert from "node:assert/strict";
import { describe, it } from "vitest";
import { programFile, programStem } from "../src/python/fileName";

/** Samme regel som `setika_doc::valid_python_file_name` for stammen. */
const valid = (stem: string) => /^[\p{L}\p{N}_ -]{1,40}$/u.test(stem);

describe("eksportnavnet til programmet", () => {
  it("følger oppgaven og deloppgaven", () => {
    assert.equal(programFile("Oppgave 1", "d"), "oppgave1-d.py");
    assert.equal(programFile("Oppgave 1", ""), "oppgave1.py");
    assert.equal(programFile("Øving 3b", "a"), "øving3b-a.py");
  });

  it("tåler ethvert oppgavenavn", () => {
    for (const name of [
      "",
      "   ",
      "../../etc",
      "a/b\\c:d",
      "😀",
      "x".repeat(80),
      "Oppg. 2 (del 1)",
    ]) {
      for (const letter of ["", "h"]) {
        const stem = programStem(name, letter);
        assert.ok(valid(stem), `${JSON.stringify(name)} ga ${stem}`);
        assert.ok(stem.endsWith(letter === "" ? "" : "-h"));
      }
    }
    assert.equal(programStem("../..", ""), "program");
    assert.equal(programStem("x".repeat(80), "h").length, 40);
  });
});
