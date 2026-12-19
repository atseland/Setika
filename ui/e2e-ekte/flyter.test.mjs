// De elleve elevflytene fra `ui/e2e/smoke.mjs` (`pnpm smoke:web`) i ekte Safari og ekte Firefox.
// Playwright-testene kan ikke kjøres mot WebDriver, så flytene er skrevet på nytt i kortform med
// samme verktøy, tall og forventninger; motoren og tilstanden leses gjennom `window.__setikaRpc`,
// men alt eleven gjør (tastetrykk, klikk, drag) går som ekte inndata gjennom WebDriver.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";
import { distinctColors, helpers, MOD } from "./hjelp.mjs";

let t;
let h;

describe("Elevflytene i ekte nettleser", () => {
  before(
    async () => {
      t = await start();
      h = helpers(t);
    },
    { timeout: 300_000 },
  );
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(await t.errors(), [], "feil i konsollen");
  });

  it("cas: regner ut CAS-rader, og $1 følger raden over", async () => {
    await h.app("2D");
    await h.casEnter(1, "1/3 + 1/4");
    await h.expectOutputs(["7/12"], "rad 1");
    await h.casEnter(2, "12$1");
    await h.expectOutputs(["7/12", "7"], "referansen");
    // Rad 1 redigeres, og rad 2 regnes ut på nytt.
    await h.casFocus(1);
    await t.b.keys([MOD, "a"]);
    await t.b.keys("√8");
    await t.b.keys("Enter");
    await t.idle();
    await h.expectOutputs(["2*sqrt(2)", "24*sqrt(2)"], "at rad 2 følger");
  });

  it("numbers: beholder summen til eleven, og desimalforslaget rettes med ett klikk", async () => {
    await h.app("2D");
    await h.casEnter(1, "Sum(2,5, 4)");
    const offer = await h.button("Mente du Sum(2.5, 4)?");
    await offer.waitForDisplayed({ timeout: 30_000 });
    assert.equal((await h.outputs())[0], "11");
    await h.press(offer);
    await t.until(async () => (await h.outputs())[0] === "6.5", "rettet sum");
  });

  it("cas-tools: et verktøy valgt fra «Alle verktøy» gir en rad ved klikk i grafikken", async () => {
    await h.app("2D");
    await h.press(await h.button("Alle verktøy"));
    const all = await h.dialog("Alle verktøy");
    await all.waitForDisplayed();
    await h.press(
      await all.$(
        './/button[normalize-space(@aria-label)="Glider" or normalize-space(.)="Glider"]',
      ),
    );
    // Verktøyvalget lukker dialogen; ellers lukkes den.
    if (await all.isDisplayed()) await h.press(await all.$('.//button[normalize-space(.)="Lukk"]'));
    const canvas = await t.b.$(".graphics canvas");
    await canvas.waitForDisplayed();
    // Et klikk et stykke fra midten gir en glider.
    await canvas.click({ x: -180, y: 120 });
    await t.until(async () => (await h.casRows()).length === 1, "raden fra glideren");
    assert.deepEqual(
      (await h.objects()).map((o) => o.kind),
      ["number"],
      "glideren er en tallverdi",
    );
  });

  it("space: lar eleven redigere og angre et 3D-aksenavn, og lerretet viser en tegnet flate", async () => {
    await h.app("3D");
    const z = await t.b.$("input.space-axis[aria-label=z]");
    await z.waitForDisplayed();
    await z.setValue("Høyde");
    await t.b.keys("Enter");
    await t.until(
      async () => (await t.rpc("view_state", {})).settings.spaceAxes[2] === "Høyde",
      "lagret navn",
    );
    await t.b.execute(() => document.querySelector(".space canvas")?.focus());
    await t.b.keys(["Control", "z"]);
    await t.until(async () => (await z.getValue()) === "z", "angret navn");
    // Appen selv tegner: en flate skrevet i 3D-raden gir ett nett i full oppløsning, og lerretet
    // (sett fra nettleseren, ikke en ny kontekst) endrer seg og har mange farger.
    const canvas = await t.b.$(".space canvas");
    const before = await canvas.takeScreenshot();
    await h.casEnter(1, "z = x^2 + y^2");
    await t.until(
      () =>
        t.b.execute(() => {
          const space = document.querySelector(".space");
          return space?.dataset.quality === "fine" && space.dataset.meshes === "1";
        }),
      "ett nett tegnet i full oppløsning",
    );
    let after;
    await t.b.waitUntil(
      async () => {
        after = await canvas.takeScreenshot();
        return after !== before && distinctColors(after) >= 8;
      },
      { timeout: 30_000, timeoutMsg: "lerretet viser ingen tegnet flate", interval: 300 },
    );
  });

  it("sheet: skriver, regner ut og fyller formler med relative referanser", async () => {
    await h.app("Regneark");
    const cell = (name) => t.b.$(`[data-cell="${name}"]`);
    const copy = (range, inputs = false) => t.rpc("sheet_copy", { range, inputs });
    await (await cell("A1")).waitForDisplayed();
    await t.idle();
    await (await cell("A1")).click();
    for (const value of ["1", "2", "3"]) {
      await t.b.keys(value);
      await t.b.keys("Enter");
      await t.idle();
    }
    await t.until(async () => (await copy("A1:A3")) === "1\n2\n3", "A1:A3");
    await (await cell("B1")).click();
    await t.b.keys("=A1*10");
    await t.b.keys("Enter");
    await t.until(async () => (await copy("B1")) === "10", "B1");
    // Fyllhåndtaket dras to rader nedover.
    await (await cell("B1")).click();
    const handle = await t.b.$(".sheet-fill");
    await handle.waitForDisplayed();
    await t.b
      .action("pointer", { parameters: { pointerType: "mouse" } })
      .move({ origin: handle })
      .down()
      .move({ origin: await cell("B3") })
      .up()
      .perform();
    await t.until(async () => (await copy("B1:B3")) === "10\n20\n30", "fyllingen");
    assert.equal(await copy("B3", true), "=A3*10");
  });

  it("probability: binomisk P(X ≤ 3) med n = 10 og p = 0.5", async () => {
    await h.app("Sannsynlighet");
    const panel = await t.b.$("#panel-probability");
    const output = await panel.$(".probability-value output");
    await output.waitForDisplayed();
    const enter = async (id, text) => {
      await t.idle();
      const field = await panel.$(`#probability-${id}`);
      await field.setValue(text);
      await t.b.keys("Enter");
      await t.idle();
    };
    await enter("n", "10");
    await enter("p", "0.5");
    await enter("bound-b", "3");
    // Utskriften er skjult for øyet (bare for skjermleseren), så teksten leses fra DOM.
    await t.until(
      async () => (await output.getProperty("textContent")) === "P(X ≤ 3) ≈ 0.172",
      "sannsynligheten",
    );
    assert.equal(await (await panel.$("[data-moment=mean]")).getProperty("textContent"), "5");
    await h.press(await panel.$('.//button[normalize-space()="Tabell"]'));
    await t.until(async () => (await panel.$$("tbody tr")).length === 11, "tabellen");
  });

  it("python: print vises i rekkefølge (Pyodide)", async () => {
    await h.app("Python");
    await t.b
      .$('.python-panel[data-phase="ready"]')
      .then((el) => el.waitForExist({ timeout: 120_000 }));
    // Koden skrives med tastetrykk (innrykk og parenteser som eleven får dem); linjene er uten innrykk.
    await (await t.b.$(".cm-content")).click();
    await t.b.keys([MOD, "a"]);
    await t.b.keys("Delete");
    for (const line of ['print("linje 0")', 'print("linje 1")', 'print("ferdig")']) {
      await t.b.keys(line);
      await t.b.keys("Enter");
    }
    const runs = Number(await (await t.b.$(".python-panel")).getAttribute("data-runs"));
    await h.press(await h.button("Kjør main.py"));
    await (await t.b.$(`.python-panel[data-runs="${runs + 1}"]`)).waitForExist({ timeout: 60_000 });
    const text = await (await t.b.$(".python-console")).getText();
    assert.match(text, /linje 0\s+linje 1\s+ferdig/);
  });

  it("settings: gradmodus i Innstillinger gir sin(30) = 1/2", async () => {
    await h.app("2D");
    await h.casEnter(1, "sin(30)");
    await t.until(async () => (await h.outputs())[0] !== undefined, "svaret");
    assert.notEqual((await h.outputs())[0], "1/2");
    await h.menu("Innstillinger");
    const box = await h.dialog("Innstillinger");
    await box.waitForDisplayed();
    await h.press(await box.$('.//*[@role="tab"][normalize-space()="Regning"]'));
    const unit = await box.$('.//label[starts-with(normalize-space(.), "Vinkelenhet")]//select');
    await unit.selectByVisibleText("Grader overalt");
    await h.press(await box.$('.//button[normalize-space()="Bruk"]'));
    await box.waitForDisplayed({ reverse: true });
    await t.until(async () => (await h.outputs())[0] === "1/2", "sin(30) = 1/2");
  });

  it("shell: menyvalget for eksamensmodus finnes ikke i webappen", async () => {
    await (await t.b.$("button.filknapp")).click();
    await t.b.$('//*[@role="menuitem"]', { strict: false }).then((el) => el.waitForDisplayed());
    assert.equal(
      (
        await t.b.$$(
          '//*[@role="menuitem"][contains(translate(., "EKSAMENSMODUS", "eksamensmodus"), "eksamensmodus")]',
        )
      ).length,
      0,
    );
    await t.b.keys("Escape");
  });

  it("a11y: består axe (WCAG A og AA) med en CAS-rad og en figur", async () => {
    await h.app("2D");
    await h.casEnter(1, "f(x)=x^2-3");
    await t.until(async () => (await h.casRows()).length === 1, "raden");
    assert.deepEqual(await h.axeViolations(), []);
  });
});
