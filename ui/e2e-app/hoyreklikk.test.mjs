// Webviewens egen høyreklikkmeny har «Reload», som kaster det eleven har skrevet uten å regne ut
// (#212). Den skal bare vises i felt; F5 og Ctrl+R (⌘R) laster heller ikke.
import assert from "node:assert/strict";
import { after, before, describe, it } from "node:test";
import { assertWebviewVisible, casSet, startApp } from "./app.mjs";

describe("webviewens høyreklikkmeny", () => {
  let app;
  let b;
  before(
    async () => {
      app = await startApp();
      b = app.browser;
    },
    { timeout: 120_000 },
  );
  after(() => app?.stop());

  it("viser aldri «Reload», men gir klipp og lim i felt", async () => {
    await casSet(b, 1, "2+2");
    await b.keys("Enter");
    await b.waitUntil(() => b.execute(() => !!document.querySelector(".cas-row output")), {
      timeout: 30_000,
      timeoutMsg: "ventet på raden",
    });
    const stopped = await b.execute(() => {
      const send = (at, event) => !at.dispatchEvent(event);
      const menu = (selector) => {
        const at = document.querySelector(selector);
        if (!at) return `finner ikke ${selector}`;
        return send(at, new MouseEvent("contextmenu", { bubbles: true, cancelable: true }));
      };
      const key = (init) =>
        send(
          document.body,
          new KeyboardEvent("keydown", { ...init, bubbles: true, cancelable: true }),
        );
      const out = {
        row: menu(".cas-row output"),
        header: menu("header"),
        field: menu("#cas-ny"),
        f5: key({ key: "F5" }),
        ctrlR: key({ key: "r", ctrlKey: true }),
        plainR: key({ key: "r" }),
      };
      getSelection().selectAllChildren(document.querySelector(".cas-row output"));
      out.selected = menu(".cas-row output");
      getSelection().removeAllRanges();
      return out;
    });
    assert.deepEqual(stopped, {
      row: true,
      header: true,
      field: false,
      f5: true,
      ctrlR: true,
      plainR: false,
      selected: true,
    });
  });

  // Sist: eksamensmodus gir et nytt dokument og fullskjerm.
  it("viser den heller ikke i felt i eksamensmodus, der macOS har søk på nett og KI (#217)", async () => {
    await assertWebviewVisible(b);
    const click = async (xpath) => {
      const found = await b.$(xpath);
      await found.waitForClickable({ timeout: 30_000 });
      await found.click();
    };
    const button = (name) => `//button[normalize-space()="${name}"]`;
    // Eksamensstarten laster siden på nytt. WebDriver-serveren legger svaret på et kall i siden og henter
    // det etterpå, så et kall som er underveis da, får aldri svar og bruker hele skripttiden (30 s som
    // standard, like lenge som ventingen). Med kort skripttid spør `waitUntil` igjen (#259).
    await b.setTimeout({ script: 2_000 });
    const examining = async (on) => {
      try {
        await b.waitUntil(
          () => b.execute((is) => !!document.querySelector(".app.examining #cas-ny") === is, on),
          { timeout: 30_000 },
        );
      } catch (reason) {
        const seen = await b.execute(() => ({
          synlighet: document.visibilityState,
          lasting: document.readyState,
          app: document.querySelector(".app")?.className ?? null,
          dialog: document.querySelector("dialog[open]")?.innerText ?? null,
          varsler: [...document.querySelectorAll("[role=alert], [role=status]")]
            .map((node) => node.textContent.trim())
            .filter(Boolean),
        }));
        throw new Error(
          `ventet på eksamensmodus ${on ? "på" : "av"}; vinduet viste ${JSON.stringify(seen)}`,
          { cause: reason },
        );
      }
    };
    await click('//button[contains(normalize-space(),"Ikke lagret")]');
    await click('//*[@role="menuitem"][starts-with(normalize-space(),"Start eksamensmodus")]');
    await (await b.$("dialog[open] input[inputmode=numeric]")).setValue("1001");
    await click(`//dialog${button("Start eksamensmodus")}`);
    const save = await b.$(`//dialog${button("Ikke lagre")}`);
    await b.waitUntil(
      async () => (await save.isDisplayed()) || (await b.$(".app.examining").isExisting()),
    );
    if (await save.isDisplayed()) await save.click();
    await examining(true);
    const stopped = await b.execute(
      () =>
        !document
          .querySelector("#cas-ny")
          .dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true })),
    );
    await click(button("Avslutt eksamensmodus"));
    await click(`//dialog${button("Avslutt eksamensmodus")}`);
    await examining(false);
    assert.equal(stopped, true);
  });
});
