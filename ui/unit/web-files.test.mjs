// Filvelgeren i webappen (ui/src/web/files.ts) mot kontrakten fra motoren.
import assert from "node:assert/strict";
import { afterEach, describe, it, vi } from "vitest";
import { FILE_READS, MAX_FILE_BYTES } from "../src/generated/contract.ts";
import { ACCEPT, pickFile } from "../src/web/files.ts";

/** Et `<input type=file>` uten nettleser: testen sender `change` selv. */
function fakeInput() {
  const listeners = {};
  const input = {
    clicks: 0,
    files: null,
    addEventListener: (type, listener) => (listeners[type] = listener),
    remove: () => {},
    click: () => input.clicks++,
    choose(file) {
      input.files = [file];
      listeners.change();
    },
  };
  return input;
}

/** Siden med brukeraktivering `active` (eller uten `userActivation`). Gir feltet velgeren lager. */
function page(active) {
  const input = fakeInput();
  vi.stubGlobal("document", { createElement: () => input, body: { append: () => {} } });
  vi.stubGlobal("navigator", active === undefined ? {} : { userActivation: { isActive: active } });
  return input;
}

const soon = (promise) =>
  Promise.race([promise, new Promise((done) => setTimeout(() => done("henger"), 200))]);

describe("webappens filvelger", () => {
  afterEach(() => vi.unstubAllGlobals());

  it("har filtyper for nøyaktig de filkommandoene som leser en valgt fil", () => {
    assert.deepEqual(Object.keys(ACCEPT).sort(), [...FILE_READS].sort());
  });

  // R2-WEB L1-C-02: uten brukeraktivering viser nettleseren ingen velger og sender verken `change`
  // eller `cancel`; da ville kallet ventet for alltid og holdt motorkøen.
  it("venter ikke på en velger nettleseren ikke viser", async () => {
    const input = page(false);
    assert.equal(await soon(pickFile(".csv")), "expired");
    assert.equal(input.clicks, 0);
  });

  it("viser velgeren like etter et klikk, og når nettleseren ikke sier noe om aktiveringen", async () => {
    for (const active of [true, undefined]) {
      const input = page(active);
      const picked = pickFile(".csv");
      assert.equal(input.clicks, 1);
      input.choose({
        name: "a.csv",
        size: 3,
        slice: (start, end) => new Blob([new Uint8Array([1, 2, 3]).slice(start, end)]),
      });
      assert.deepEqual(await picked, { name: "a.csv", bytes: new Uint8Array([1, 2, 3]) });
    }
  });

  // R2-WEB L5-G-4: en stor fil leses ikke hele inn før motoren avviser den.
  it("leser høyst grensen pluss én byte av en stor fil", async () => {
    const input = page(true);
    const picked = pickFile(".csv");
    let asked;
    input.choose({
      name: "stor.csv",
      size: 500 * 1024 * 1024,
      arrayBuffer: () => Promise.reject(new Error("leste hele filen")),
      slice: (start, end) => {
        asked = [start, end];
        return { arrayBuffer: () => Promise.resolve(new ArrayBuffer(end - start)) };
      },
    });
    const file = await picked;
    assert.deepEqual(asked, [0, MAX_FILE_BYTES + 1]);
    assert.equal(file.bytes.length, MAX_FILE_BYTES + 1);
  });
});
