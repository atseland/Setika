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

  // En panic stopper hele WebAssembly-instansen. Release-bygget har ingen kommando som gir panic, så
  // testen sender workerens melding om det selv; siden skal starte en ny motor fra kopien.
  it("starter motoren på nytt fra kopien når den har stoppet", async () => {
    await t.show("CAS");
    await t.casEnter(1, "a := 5");
    await t.until(async () => (await t.casRows()).length === 1, "rad 1");
    await t.idle();
    // Kopien tas 300 ms etter siste endring.
    await t.page.waitForTimeout(600);
    const engine = t.page.workers().find((w) => w.url().includes("engine.worker"));
    assert.ok(engine, "fant ikke motorens worker");
    await engine.evaluate(() => self.postMessage({ type: "crashed", reason: "test" }));
    await t.until(
      async () => (await t.casRows())[0]?.output?.text === "a = 5",
      "rad 1 i den nye motoren",
    );
    await t.casEnter(2, "a + 1");
    await t.until(
      async () => (await t.casRows())[1]?.output?.text === "6",
      "rad 2 i den nye motoren",
    );
    // Meldingen om stoppet motor er ventet her.
    const stopped = t.errors.filter((e) => e.includes("motoren stoppet"));
    assert.equal(stopped.length, 1);
    t.errors.splice(0, t.errors.length, ...t.errors.filter((e) => !stopped.includes(e)));
  });

  // En ekte panic skjer midt i et kall. Her svarer workeren «stoppet» på neste kall i stedet for å
  // regne, to ganger på rad innen to sekunder: hver nye motor har andre oppgave-id-er.
  it("regner videre når et kall stopper motoren, også to ganger på rad", async () => {
    await t.show("CAS");
    await t.casEnter(1, "a := 5");
    await t.until(async () => (await t.casRows()).length === 1, "rad 1");
    await t.idle();
    await t.page.waitForTimeout(600);
    let before;
    for (const round of [1, 2]) {
      const engine = await t.until(
        () => t.page.workers().find((w) => w.url().includes("engine.worker") && w !== before),
        `motor ${round}`,
      );
      before = engine;
      await engine.evaluate(() =>
        self.addEventListener(
          "message",
          (event) => {
            event.stopImmediatePropagation();
            self.postMessage({ type: "crashed", reason: "test" });
          },
          { capture: true, once: true },
        ),
      );
      await t.casEnter(2, `a + ${round}`);
      await t.idle();
    }
    await t.casEnter(2, "a + 1");
    await t.until(
      async () => (await t.casRows())[1]?.output?.text === "6",
      "rad 2 i den tredje motoren",
    );
    assert.equal((await t.casRows())[0]?.output?.text, "a = 5");
    const stopped = t.errors.filter((e) => e.includes("motoren stoppet"));
    assert.equal(stopped.length, 2, t.errors.join("\n"));
    t.errors.splice(0, t.errors.length, ...t.errors.filter((e) => !stopped.includes(e)));
  });
});
