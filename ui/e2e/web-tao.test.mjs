// TAO-inngangen i webappen (KR15, docs/tao.md «Setika i en QTI-oppgave»): med `?tao=1` i en ramme
// eier siden rundt (PCI-en) tilstanden og får besvarelsen; uten parameteren er webappen som før.
// Siden rundt her spiller PCI-en (qti/setika-pci/) på en annen opprinnelse (localhost mot 127.0.0.1).
// Kjøres med `pnpm -C ui e2e:web e2e/web-tao.test.mjs`; utenfor webmodus hoppes fila over.
import assert from "node:assert/strict";
import { mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start, WEB } from "./harness.mjs";

const PROVE = "http://localhost:9/prove.html";

/** Med `SKJERMBILDER=1` legges bildene i `kjoring/skjermbilder/KR15/` (lyst tema). */
async function shot(page, name) {
  if (process.env.SKJERMBILDER !== "1") return;
  const dir = fileURLToPath(new URL("../../kjoring/skjermbilder/KR15/", import.meta.url));
  mkdirSync(dir, { recursive: true });
  await page.screenshot({ path: `${dir}${name}` });
}

let t;

describe("Webappen i en ramme, med og uten ?tao=1", {
  skip: !WEB && "bare i webmodus (E2E_WEB=1)",
}, () => {
  // Siden rundt kommer fra `page.route` og har ingen adresse, så Chromiums Local Network Access-sjekk
  // ville stoppe rammen fra 127.0.0.1. En ekte prøve og Setika ligger begge på nettet.
  before(async () => (t = await start({ args: ["--disable-features=LocalNetworkAccessChecks"] })), {
    timeout: 600_000,
  });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    for (const page of t.context.pages()) {
      if (page !== t.page && !page.isClosed()) await page.close().catch(() => undefined);
    }
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  /**
   * En side på en annen opprinnelse med Setika i en ramme. Siden svarer på «klar» med `tilstand`,
   * slik PCI-en gjør, og samler alt Setika sender i `window.mottatt`.
   */
  async function prove(query, tilstand = null) {
    const page = await t.context.newPage();
    await page.route(PROVE, (route) =>
      route.fulfill({
        contentType: "text/html",
        body: `<!doctype html><meta charset="utf-8"><body style="margin:0">
<iframe id="s" src="${t.url.replace(/\/?$/, "/")}${query}" style="border:0;width:100vw;height:100vh"></iframe>
<script>
window.mottatt = [];
const tilstand = ${JSON.stringify(tilstand)};
const s = document.getElementById("s");
addEventListener("message", (e) => {
  if (e.source !== s.contentWindow) return;
  window.mottatt.push({ ...e.data, origin: e.origin });
  if (e.data && e.data.setika === "klar") s.contentWindow.postMessage({ setika: "start", tilstand }, e.origin);
});
</script>`,
      }),
    );
    await page.goto(PROVE);
    const frame = page.frameLocator("#s");
    await frame
      .getByRole("tablist", { name: /^(Arbeidsområde|Workspace)$/ })
      .waitFor({ timeout: 60_000 });
    const handle = page.frames().find((f) => f !== page.mainFrame());
    await handle.waitForFunction(() => window.__setikaRpc);
    const rpc = async (command, args = {}) => {
      const reply = await handle.evaluate(([c, a]) => window.__setikaRpc(c, a), [command, args]);
      if (reply.error) throw new Error(reply.error.message);
      return reply.ok;
    };
    const mottatt = () => page.evaluate(() => window.mottatt);
    return { page, frame, rpc, mottatt };
  }

  const until = async (check, what, ms = 20_000) => {
    const end = Date.now() + ms;
    while (!(await check())) {
      if (Date.now() > end) throw new Error(`venter fortsatt: ${what}`);
      await new Promise((r) => setTimeout(r, 100));
    }
  };

  it("uten ?tao=1 sender Setika ingenting til siden rundt", async () => {
    const { rpc, mottatt } = await prove("");
    await rpc("cas_eval", { row: 1, text: "a:=5", mode: "exact", request: 1 });
    await new Promise((r) => setTimeout(r, 1000));
    assert.deepEqual(await mottatt(), []);
  });

  it("med ?tao=1 får prøven tilstanden, og Setika tar den tilbake etter omlasting", async () => {
    const first = await prove("?tao=1");
    await first.rpc("cas_eval", { row: 1, text: "a:=5", mode: "exact", request: 1 });
    await until(
      async () => (await first.mottatt()).some((m) => m.setika === "tilstand"),
      "tilstanden etter raden",
    );
    const sent = await first.mottatt();
    assert.equal(sent[0].setika, "klar", "først «klar»");
    assert.ok(
      sent.every((m) => m.origin === new URL(t.url).origin),
      "alt kommer fra Setikas opprinnelse",
    );
    const tilstand = sent.filter((m) => m.setika === "tilstand").at(-1).tilstand;
    await shot(first.page, "tao-ramme-rad.png");
    await first.page.close();

    const again = await prove("?tao=1", tilstand);
    await until(async () => (await again.rpc("cas_rows")).length === 1, "raden er tilbake");
    const [row] = await again.rpc("cas_rows");
    assert.equal(row.output?.text, "a = 5");
    assert.equal(await again.frame.getByRole("dialog").count(), 0, "ingen gjenopprettingsdialog");
  });
});
