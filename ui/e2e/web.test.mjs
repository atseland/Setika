// Det bare webappen har (W1, docs/webapp.md): motoren i en Web Worker og avbrudd gjennom delt minne.
// Kjøres med `pnpm -C ui e2e:web e2e/web.test.mjs`; utenfor webmodus hoppes fila over.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start, WEB } from "./harness.mjs";

let t;

describe("Webappen", { skip: !WEB && "bare i webmodus (E2E_WEB=1)" }, () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  /** Et polynom av grad 59 som tar rundt ett sekund å faktorisere; `k` gir et nytt hver gang. */
  const slow = (k) =>
    `Faktoriser(${Array.from({ length: 60 }, (_, i) => `${((i * 7919 + k) % 23) + 1}*x^${i}`).join("+")})`;

  /** Regn ut `text` som jobb `request` og avbryt etter `after` ms, som Avbryt-knappen gjør. */
  const cancelled = (text, request, after) =>
    t.page.evaluate(
      async ([text, request, after]) => {
        const started = performance.now();
        const reply = window.__skolecasRpc("cas_eval", { row: 1, text, mode: "exact", request });
        setTimeout(() => void window.__skolecasCancel(request), after);
        const { ok } = await reply;
        return { code: ok.code, ms: performance.now() - started };
      },
      [text, request, after],
    );

  it("avbryter en lang CAS-utregning, og motoren regner videre etterpå", async () => {
    const { code, ms } = await cancelled(slow(1), 1, 50);
    assert.equal(code, "cas.cancelled");
    assert.ok(ms < 500, `svaret kom etter ${Math.round(ms)} ms`);
    assert.equal((await t.casRows()).length, 0, "den avbrutte raden er ikke lagret");
    const reply = await t.rpc("cas_eval", { row: 1, text: "1/3 + 1/4", mode: "exact", request: 2 });
    assert.equal(reply.row.output.text, "7/12");
  });
});
