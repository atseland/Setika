// Webviewens egen høyreklikkmeny har «Reload», som kaster det eleven har skrevet uten å regne ut
// (#212). Den skal bare vises i felt; F5 og Ctrl+R (⌘R) laster heller ikke.
import assert from "node:assert/strict";
import { after, before, describe, it } from "node:test";
import { casSet, startApp } from "./app.mjs";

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
});
