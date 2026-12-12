// Egen testprosess fordi lockDown endrer globale API-er permanent.
import assert from "node:assert/strict";
import { test } from "node:test";
import { lockDown } from "../src/python/sandbox.ts";

test("pakken kan lastes lokalt, andre opphav og varige lagre sperres", async () => {
  const location = new URL("https://skolecas.test/worker.js");
  Object.assign(globalThis, {
    self: { location },
    indexedDB: {},
    fetch: async (input) => String(input),
  });
  lockDown();
  assert.equal(await fetch("/pyodide/pakke.whl"), "/pyodide/pakke.whl");
  await assert.rejects(fetch("https://annen.test/"), TypeError);
  assert.equal(globalThis.indexedDB, undefined);
  assert.equal(globalThis.WebSocket, undefined);
});
