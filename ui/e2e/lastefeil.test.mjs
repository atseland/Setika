// En del av appen som ikke lar seg laste (nettet falt ut, eller fila er borte etter en utrulling):
// beskjeden står der delen skulle vært, «Prøv igjen» virker, og resten av appen svarer. Går både mot
// testserveren og i webappen (`pnpm -C ui e2e:web e2e/lastefeil.test.mjs`).
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { GL, start, WEB } from "./harness.mjs";

let t;

describe("en del som ikke lar seg laste", () => {
  before(async () => (t = await start({ args: GL })), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.page.context().unrouteAll({ behavior: "ignoreErrors" });
    // Meldingene om filene som ble stoppet, er ventet; andre er det ikke.
    const stopped = (e) => /ERR_FAILED|dynamically imported module|Importing a module/.test(e);
    const left = t.errors.splice(0).filter((e) => !stopped(e));
    assert.deepEqual(left, [], "feil i konsollen");
  });

  const block = (file) => t.page.context().route(file, (route) => route.abort());
  const unblock = (file) => t.page.context().unroute(file);
  const button = (name, inside = t.page) => inside.getByRole("button", { name, exact: true });
  const FAILED = "Setika fikk ikke vist denne delen.";

  it("3D: resten av appen svarer, og et nytt forsøk viser rommet", async () => {
    const file = /SpaceView-.*\.js/;
    await block(file);
    await t.app("3D");
    const panel = t.page.locator("#panel-graphics3d");
    const alert = panel.getByRole("alert");
    await alert.filter({ hasText: FAILED }).waitFor();
    // CAS ved siden av regner og tegner svaret.
    await t.show("CAS");
    await t.casEnter(1, "2+3");
    await t.casLine(1).getByText("5").first().waitFor();
    // Nettet er fortsatt borte: beskjeden står, og fokus blir på knappen.
    await button("Prøv igjen", panel).focus();
    await t.page.keyboard.press("Enter");
    await alert.filter({ hasText: "Prøver igjen" }).waitFor({ state: "detached" });
    await alert.filter({ hasText: FAILED }).waitFor();
    assert.equal(await t.page.evaluate(() => document.activeElement?.textContent), "Prøv igjen");
    if (WEB) await button("Last inn siden på nytt", panel).waitFor();
    else assert.equal(await button("Last inn siden på nytt", panel).count(), 0);
    await unblock(file);
    await t.page.keyboard.press("Enter");
    await t.page.locator(".space[data-quality]").waitFor();
    assert.equal(await alert.count(), 0);
    await t.page.waitForFunction(() => document.activeElement?.closest("#panel-graphics3d"));
  });

  it("«Om Setika»: dialogen sier fra, kan lukkes og virker etterpå", async () => {
    const file = /AboutDialog-.*\.js/;
    await block(file);
    await t.menu("Om Setika");
    const box = t.dialog("Om Setika");
    await box.getByRole("alert").filter({ hasText: FAILED }).waitFor();
    await t.page.keyboard.press("Escape");
    await box.waitFor({ state: "detached" });
    await t.menu("Om Setika");
    await box.getByRole("alert").filter({ hasText: FAILED }).waitFor();
    await unblock(file);
    await button("Prøv igjen", box).click();
    await box.getByText("versjon").first().waitFor();
    await t.page.keyboard.press("Escape");
    await box.waitFor({ state: "detached" });
  });

  it("mattefeltet i CAS: «Prøv igjen» gir feltet", async () => {
    const file = /mathlive.*\.js/;
    await block(file);
    await t.page.reload();
    const panel = t.page.locator("#panel-cas");
    await panel.getByRole("alert").filter({ hasText: "Mattefeltet ble ikke lastet." }).waitFor();
    await unblock(file);
    await button("Prøv igjen", panel).focus();
    await t.page.keyboard.press("Enter");
    await panel.locator(".inntasting math-field").waitFor();
    // Knappen er borte, og fokus er i feltet som kom.
    await t.page.waitForFunction(() => document.activeElement?.matches(".inntasting math-field"));
    await t.casEnter(1, "2+3");
    await t.casLine(1).getByText("5").first().waitFor();
  });

  /** Bytt ut koden med én linje (eksemplet spør om et svar). */
  async function setCode(code) {
    await t.page.locator(".cm-content").click();
    await t.page.keyboard.press("ControlOrMeta+a");
    await t.page.keyboard.insertText(code);
  }

  it("Python: «Prøv igjen» starter Python etter en feilet oppstart", async () => {
    const file = /pyodide\.mjs/;
    await block(file);
    await t.page.reload();
    await t.app("Python");
    const panel = t.page.locator(".python-panel");
    await panel.getByRole("alert").filter({ hasText: "Python kunne ikke starte." }).waitFor();
    await panel.locator('.python-phase[data-phase="failed"]').waitFor();
    await unblock(file);
    await button("Prøv igjen", panel).click();
    await t.page.locator('.python-panel[data-phase="ready"]').waitFor({ timeout: 120_000 });
    assert.equal(await button("Prøv igjen", panel).count(), 0);
    await setCode("print(1)");
    await button("Kjør", t.page.locator(".python-head")).click();
    await t.page.locator('.python-panel[data-runs="1"]').waitFor();
    await panel.locator('.python-phase[data-phase="done"]').waitFor();
  });

  it("omlastingen beholder dokumentet", { skip: !WEB && "bare webappen" }, async () => {
    await t.casEnter(1, "a := 5");
    await t.casLine(1).getByText("5").first().waitFor();
    const file = /AboutDialog-.*\.js/;
    await block(file);
    await t.menu("Om Setika");
    const box = t.dialog("Om Setika");
    await button("Prøv igjen", box).click();
    const loaded = t.page.waitForEvent("load");
    await button("Last inn siden på nytt", box).click();
    await loaded;
    await t.idle();
    assert.equal((await t.casRows())[0]?.input, "a := 5");
  });

  it("en feil som stopper grensesnittet, gir en beskjed, og omlastingen beholder dokumentet", async () => {
    await t.casEnter(1, "a := 5");
    await t.casLine(1).getByText("5").first().waitFor();
    // En vanlig feil utenfor Solid sier ingenting til eleven.
    await t.page.evaluate(() => window.dispatchEvent(new ErrorEvent("error", { message: "løs" })));
    await new Promise((done) => setTimeout(done, 1500));
    assert.equal(await t.page.locator("[data-stopped]").count(), 0);
    // Feilen kommer mens en dialog uten feilgrense vises.
    await t.page.evaluate(() => {
      // Feiler én gang.
      const { prototype } = HTMLDialogElement;
      const found = Object.getOwnPropertyDescriptor(prototype, "showModal");
      Object.defineProperty(prototype, "showModal", {
        configurable: true,
        value() {
          Object.defineProperty(prototype, "showModal", found);
          throw new Error("prøvefeil");
        },
      });
    });
    await t.menu("Innstillinger …").catch(() => undefined);
    const box = t.page.locator("[data-stopped][role=alert]");
    await box.filter({ hasText: "Setika svarer ikke lenger" }).waitFor();
    const loaded = t.page.waitForEvent("load");
    await button("Last inn på nytt", box).click();
    await loaded;
    await t.idle();
    assert.equal((await t.casRows())[0]?.input, "a := 5");
    // Feilen vi laget, og det Solid sier om den.
    const own = (e) => /prøvefeil|løs|REACTIVITY_HALTED/.test(e);
    t.errors.splice(0, t.errors.length, ...t.errors.filter((e) => !own(e)));
  });
});
