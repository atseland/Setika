// TAO-inngangen i webappen (KR15, docs/tao.md «Setika i en QTI-oppgave»): med `?tao=1` i en ramme
// eier siden rundt (PCI-en) tilstanden og får besvarelsen; uten parameteren er webappen som før.
// Siden rundt her spiller PCI-en (qti/setika-pci/) på en annen opprinnelse (localhost mot 127.0.0.1).
// Kjøres med `pnpm -C ui e2e:web e2e/web-tao.test.mjs`; utenfor webmodus hoppes fila over.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync } from "node:fs";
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
   * slik PCI-en gjør (etter `delay` ms), samler alt Setika sender i `window.mottatt`, og kvitterer
   * med «lagret» for siste tilstand når testen kaller `window.lagre()` (som `getState()` i PCI-en).
   * `opprinnelser` er det verten godkjenner i `tao.json`; `null` gir fila fra bygget (tom liste).
   * @param {string} query
   * @param {{ tilstand?: string | null, delay?: number, opprinnelser?: string[] | null }} [options]
   */
  async function prove(
    query,
    { tilstand = null, delay = 0, opprinnelser = ["http://localhost:9"] } = {},
  ) {
    const page = await t.context.newPage();
    if (opprinnelser !== null)
      await page.route("**/tao.json", (route) =>
        route.fulfill({ contentType: "application/json", body: JSON.stringify({ opprinnelser }) }),
      );
    await page.route(PROVE, (route) =>
      route.fulfill({
        contentType: "text/html",
        body: `<!doctype html><meta charset="utf-8"><body style="margin:0">
<iframe id="s" src="${t.url.replace(/\/?$/, "/")}${query}" style="border:0;width:100vw;height:100vh"></iframe>
<script>
window.mottatt = [];
const tilstand = ${JSON.stringify(tilstand)};
const s = document.getElementById("s");
let nr = 0;
let fra = null;
window.lagre = () => s.contentWindow.postMessage({ setika: "lagret", nr }, fra);
addEventListener("message", (e) => {
  if (e.source !== s.contentWindow) return;
  window.mottatt.push({ ...e.data, origin: e.origin });
  fra = e.origin;
  if (typeof e.data?.nr === "number") nr = e.data.nr;
  if (e.data && e.data.setika === "klar")
    setTimeout(() => s.contentWindow.postMessage({ setika: "start", tilstand }, e.origin), ${delay});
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
    return { page, frame, handle, rpc, mottatt };
  }

  const last = (sent, kind) => sent.filter((m) => m.setika === kind).at(-1);

  /** SHA-256 av dokumentet i en tilstand, som `levert` i web/tao.ts. */
  const digest = (tilstand) =>
    createHash("sha256")
      .update(Buffer.from(JSON.parse(tilstand).document, "base64"))
      .digest("hex");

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

    const again = await prove("?tao=1", { tilstand });
    await until(async () => (await again.rpc("cas_rows")).length === 1, "raden er tilbake");
    const [row] = await again.rpc("cas_rows");
    assert.equal(row.output?.text, "a = 5");
    assert.equal(await again.frame.getByRole("dialog").count(), 0, "ingen gjenopprettingsdialog");
    // Ingen lenke ut av prøven: «Send tilbakemelding» står ikke i Arkiv (FileMenu.tsx).
    await again.frame.getByRole("button", { name: "Arkiv" }).click();
    await again.frame.getByRole("menuitem", { name: "Om Setika" }).waitFor();
    assert.equal(
      await again.frame.getByRole("menuitem", { name: "Send tilbakemelding" }).count(),
      0,
    );
  });

  it("uten godkjent opprinnelse i tao.json starter ikke Setika i prøven, og ingenting sendes", async () => {
    const { frame, mottatt } = await prove("?tao=1", { opprinnelser: null });
    await frame.getByRole("dialog", { name: /prøven|test/i }).waitFor({ timeout: 10_000 });
    assert.deepEqual(await mottatt(), [], "ikke engang «klar»");
  });

  it("en side som ikke er godkjent, får ikke tilstanden", async () => {
    const { rpc, mottatt } = await prove("?tao=1", { opprinnelser: ["https://annen.example"] });
    await rpc("cas_eval", { row: 1, text: "a:=5", mode: "exact", request: 1 });
    await new Promise((r) => setTimeout(r, 1500));
    assert.deepEqual(
      (await mottatt()).map((m) => m.setika),
      ["klar"],
      "bare «klar», uten innhold",
    );
  });

  it("et sent svar fra prøven etter tidsavbruddet låser ingenting og blir ikke skrevet over", async () => {
    const lagret = JSON.stringify({
      versjon: 1,
      document: "",
      settings: "{}",
      extras: "{}",
      title: "",
      active: 0,
      levert: null,
    });
    const { rpc, mottatt } = await prove("?tao=1", { tilstand: lagret, delay: 11_000 });
    await new Promise((r) => setTimeout(r, 12_000));
    await rpc("cas_eval", { row: 1, text: "a:=5", mode: "exact", request: 1 });
    await new Promise((r) => setTimeout(r, 1500));
    assert.deepEqual(
      (await mottatt()).map((m) => m.setika),
      ["klar"],
      "den tomme motoren sender ingen tilstand",
    );
  });

  it("PDF-en hører til dokumentet som ble eksportert, også rett etter en endring", async () => {
    const { frame, rpc, mottatt } = await prove("?tao=1");
    await rpc("cas_eval", { row: 1, text: "a:=5", mode: "exact", request: 1 });
    // Ingen venting på kopien: eksporten kommer før pausen i motoren er over.
    await frame.getByRole("button", { name: /^Eksporter PDF/ }).click();
    await until(async () => (await mottatt()).some((m) => m.setika === "svar"), "PDF-en");
    await until(async () => {
      const sent = await mottatt();
      return (
        sent.findLastIndex((m) => m.setika === "tilstand") >
        sent.findIndex((m) => m.setika === "svar")
      );
    }, "tilstanden med levert");
    await new Promise((r) => setTimeout(r, 1000));
    const sent = await mottatt();
    const state = last(sent, "tilstand").tilstand;
    assert.equal(JSON.parse(state).levert, digest(state), "levert er dokumentet i tilstanden");
    assert.ok(!sent.some((m) => m.setika === "utdatert"), "PDF-en er ikke utdatert");
  });

  it("etter omlasting gjør en endring den leverte PDF-en utdatert", async () => {
    const first = await prove("?tao=1");
    await first.rpc("cas_eval", { row: 1, text: "a:=5", mode: "exact", request: 1 });
    await first.frame.getByRole("button", { name: /^Eksporter PDF/ }).click();
    await until(async () => {
      const sent = await first.mottatt();
      return (
        sent.findLastIndex((m) => m.setika === "tilstand") >
          sent.findIndex((m) => m.setika === "svar") && sent.some((m) => m.setika === "svar")
      );
    }, "PDF-en og tilstanden med levert");
    const tilstand = last(await first.mottatt(), "tilstand").tilstand;
    assert.ok(JSON.parse(tilstand).levert, "tilstanden har levert");
    await first.page.close();

    const again = await prove("?tao=1", { tilstand });
    await until(async () => (await again.rpc("cas_rows")).length === 1, "raden er tilbake");
    await again.rpc("cas_eval", { row: 2, text: "b:=7", mode: "exact", request: 2 });
    await until(
      async () => (await again.mottatt()).some((m) => m.setika === "utdatert"),
      "«utdatert»",
    );
    assert.equal(JSON.parse(last(await again.mottatt(), "tilstand").tilstand).levert, null);
  });

  it("nettleseren spør før lukking til prøven har hentet siste endring", async () => {
    const { page, frame, rpc, mottatt } = await prove("?tao=1");
    // Nettleseren viser spørsmålet bare etter at eleven har brukt rammen.
    await frame.getByRole("button", { name: /^Eksporter PDF/ }).hover();
    await frame.locator("body").click({ position: { x: 5, y: 5 } });
    await rpc("cas_eval", { row: 1, text: "a:=5", mode: "exact", request: 1 });
    await until(async () => (await mottatt()).some((m) => m.setika === "tilstand"), "tilstanden");
    const asked = async () => {
      const dialog = page.waitForEvent("dialog", { timeout: 3000 }).then(
        async (d) => (await d.dismiss(), d.type()),
        () => null,
      );
      await page
        .evaluate(() => {
          // Rammen lastes på nytt fra siden rundt (en annen opprinnelse kan ikke kalle reload()).
          const frame = document.getElementById("s");
          frame.setAttribute("src", frame.src);
        })
        .catch(() => undefined);
      return dialog;
    };
    assert.equal(await asked(), "beforeunload", "spør mens tilstanden ikke er hentet");
    await page.evaluate(() => window.lagre());
    await new Promise((r) => setTimeout(r, 300));
    assert.equal(await asked(), null, "spør ikke når prøven har hentet den");
  });

  /** Laster rammen på nytt fra siden rundt og gir typen dialog nettleseren viste, eller `null`. */
  async function reloadAsks(page, selector = "#s") {
    const dialog = page.waitForEvent("dialog", { timeout: 3000 }).then(
      async (d) => (await d.dismiss(), d.type()),
      () => null,
    );
    await page
      .evaluate((s) => {
        const frame = document.querySelector(s);
        frame.setAttribute("src", frame.src);
      }, selector)
      .catch(() => undefined);
    return dialog;
  }

  /** Nettleseren viser spørsmålet ved lukking bare etter at eleven har brukt rammen. */
  async function touch(frame) {
    await frame.getByRole("button", { name: /^Eksporter PDF/ }).hover();
    await frame.locator("body").click({ position: { x: 5, y: 5 } });
  }

  it("besvarelsen alene gir spørsmål ved lukking til prøven har kvittert for den", async () => {
    const { page, frame, rpc, mottatt } = await prove("?tao=1");
    await touch(frame);
    await rpc("cas_eval", { row: 1, text: "a:=5", mode: "exact", request: 1 });
    await until(async () => (await mottatt()).some((m) => m.setika === "tilstand"), "tilstanden");
    await new Promise((r) => setTimeout(r, 500));
    await page.evaluate(() => window.lagre());
    // Ingen endring etter kvitteringen: bare eksporten.
    await frame.getByRole("button", { name: /^Eksporter PDF/ }).click();
    await until(async () => {
      const sent = await mottatt();
      return (
        sent.some((m) => m.setika === "svar") &&
        sent.findLastIndex((m) => m.setika === "tilstand") >
          sent.findIndex((m) => m.setika === "svar")
      );
    }, "PDF-en og tilstanden etter den");
    assert.equal(await reloadAsks(page), "beforeunload", "besvarelsen er ikke kvittert");
    await page.evaluate(() => window.lagre());
    await new Promise((r) => setTimeout(r, 300));
    assert.equal(await reloadAsks(page), null, "kvittert");
  });

  it("en lagret besvarelse som bare åpnes, gir ikke spørsmål ved lukking", async () => {
    const first = await prove("?tao=1");
    await first.rpc("cas_eval", { row: 1, text: "a:=5", mode: "exact", request: 1 });
    await until(
      async () => (await first.mottatt()).some((m) => m.setika === "tilstand"),
      "tilstanden",
    );
    const tilstand = last(await first.mottatt(), "tilstand").tilstand;
    await first.page.close();

    const again = await prove("?tao=1", { tilstand });
    await until(async () => (await again.rpc("cas_rows")).length === 1, "raden er tilbake");
    await touch(again.frame);
    await new Promise((r) => setTimeout(r, 1000));
    assert.equal(await reloadAsks(again.page), null, "ingenting er endret");
  });

  it("med PCI-en: kvitteringen virker også etter at bare Setika-rammen er lastet på nytt", async () => {
    const pci = readFileSync(
      fileURLToPath(new URL("../../qti/setika-pci/setika/runtime/setika.js", import.meta.url)),
      "utf8",
    );
    const page = await t.context.newPage();
    await page.route("**/tao.json", (route) =>
      route.fulfill({
        contentType: "application/json",
        body: JSON.stringify({ opprinnelser: ["http://localhost:9"] }),
      }),
    );
    await page.route("http://localhost:9/setika.js", (route) =>
      route.fulfill({ contentType: "text/javascript", body: pci }),
    );
    // Siden rundt gir PCI-en IMS-grensesnittet (`define` og `register`), slik en EPS gjør.
    await page.route(PROVE, (route) =>
      route.fulfill({
        contentType: "text/html",
        body: `<!doctype html><meta charset="utf-8"><body style="margin:0"><div class="setika-ramme"></div>
<script>
window.define = (deps, factory) => factory({
  register: (pci) => pci.getInstance(document.body, {
    properties: { url: ${JSON.stringify(t.url.replace(/\/?$/, "/"))} },
    onready: (instance) => { window.pci = instance; },
  }, null),
});
</script><script src="/setika.js"></script>`,
      }),
    );
    await page.goto(PROVE);
    const frame = page.frameLocator("iframe");
    const ready = async () => {
      await frame
        .getByRole("tablist", { name: /^(Arbeidsområde|Workspace)$/ })
        .waitFor({ timeout: 60_000 });
      const handle = page.frames().find((f) => f !== page.mainFrame());
      await handle.waitForFunction(() => window.__setikaRpc);
      return (row, text) =>
        handle.evaluate(
          ([r, x]) =>
            window.__setikaRpc("cas_eval", { row: r, text: x, mode: "exact", request: r }),
          [row, text],
        );
    };
    const state = () => page.evaluate(() => window.pci.getState().tilstand);

    let rad = await ready();
    await rad(1, "a:=5");
    await until(async () => (await state()) !== null, "tilstanden hos PCI-en");
    await new Promise((r) => setTimeout(r, 500));
    await state(); // plattformen henter den: «lagret»
    await new Promise((r) => setTimeout(r, 300));
    assert.equal(await reloadAsks(page, "iframe"), null, "kvittert før omlasting");

    rad = await ready();
    const before = await state();
    await touch(frame);
    await rad(2, "b:=7");
    await until(async () => (await state()) !== before, "ny tilstand etter omlastingen");
    await new Promise((r) => setTimeout(r, 500));
    await state();
    await new Promise((r) => setTimeout(r, 300));
    assert.equal(await reloadAsks(page, "iframe"), null, "kvittert etter omlasting");
  });

  it("lar kopien seg ikke ta ved eksporten, leveres ingen PDF, og eleven får beskjed", async () => {
    // Motoren lappes så kopien feiler rett etter eksporten, som når filgrensen er nådd.
    await t.context.route("**/engine/setika_web.js", async (route) => {
      const response = await route.fetch();
      const body = (await response.text())
        .replace("export function call_file(", "function callFileReal(")
        .replace("export function snapshot(", "function snapshotReal(")
        .concat(`
export function call_file(command, ...rest) {
  if (command === "export_pages_pdf") globalThis.kopiFeiler = true;
  return callFileReal(command, ...rest);
}
export function snapshot() {
  if (!globalThis.kopiFeiler) return snapshotReal();
  globalThis.kopiFeiler = false;
  return { error: JSON.stringify({ code: "test.kopi", message: "kopien feilet i testen" }) };
}
`);
      await route.fulfill({ response, body });
    });
    try {
      const { frame, rpc, mottatt } = await prove("?tao=1");
      await rpc("cas_eval", { row: 1, text: "a:=5", mode: "exact", request: 1 });
      await until(async () => (await mottatt()).some((m) => m.setika === "tilstand"), "tilstanden");
      await frame.getByRole("button", { name: /^Eksporter PDF/ }).click();
      await frame.getByText(/PDF-en ble ikke levert/).waitFor({ timeout: 20_000 });
      await new Promise((r) => setTimeout(r, 1000));
      assert.ok(!(await mottatt()).some((m) => m.setika === "svar"), "ingen PDF til prøven");
    } finally {
      await t.context.unroute("**/engine/setika_web.js");
    }
  });
});
