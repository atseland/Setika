// Definisjonsmengden følger med inn i en arealfunksjon (#152, eierens valg 2026-12-24):
// `A(t) := Integral(f; 0, t)` på en avgrenset f har grensene til f, i CAS-raden og i grafen, og
// følger med når f får en ny mengde.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("Definisjonsmengden i en arealfunksjon", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const answer = async (row) => (await t.casRows())[row - 1]?.output?.text;
  /** Den minste og største x-verdien grafen til `name` tegnes for. */
  const range = async (name) => {
    const xs = (await t.drawn(name, "polyline")).flatMap((i) => i.points).map((p) => p[0]);
    return xs.length ? [Math.min(...xs), Math.max(...xs)] : undefined;
  };
  const near = (a, b) => Math.abs(a - b) < 0.02;

  it("A(t) arver grensene til f i raden og i grafen", async () => {
    await t.casType("f(x) := x^2, 0 <= x <= 1");
    await t.casType("A(t) := Integral(f; 0, t)");
    assert.equal(await answer(2), "A(t) = t^3/3, 0 <= t <= 1");
    await t.until(async () => {
      const r = await range("A");
      return r && near(r[0], 0) && near(r[1], 1);
    }, "grafen til A på 0 ≤ t ≤ 1");

    const one = await t.casType("A(1)");
    assert.equal(await answer(one), "1/3");
    const two = await t.casType("A(2)");
    await t.until(
      async () => (await t.casRows())[two - 1]?.error?.code === "cas.undefinedAt",
      "feilen for A(2)",
    );

    // Ny mengde for f gir A ny mengde, i raden og i grafen.
    await t.casEnter(1, "f(x) := x^2, 0 <= x <= 2");
    await t.until(
      async () => (await answer(2)) === "A(t) = t^3/3, 0 <= t <= 2",
      "at A får den nye mengden",
    );
    await t.until(async () => {
      const r = await range("A");
      return r && near(r[0], 0) && near(r[1], 2);
    }, "grafen til A på 0 ≤ t ≤ 2");
    await t.until(async () => (await answer(two)) === "8/3", "at A(2) regnes ut");
  });
});
