// Verktøylinja i den ekte appen (WKWebView): menyene flyter over arbeidsflaten (T15), pila
// veksler menyen (T16), valget i menyen blir knappens verktøy (T22), og ikonknappene har tips
// (T17). Vi venter på tilstand (DOM), aldri på tid.
import assert from "node:assert/strict";
import { after, before, describe, it } from "node:test";
import { startApp } from "./app.mjs";

let app;
let b;

const until = (what, check, timeout = 15_000) =>
  b.waitUntil(check, { timeout, timeoutMsg: `ventet på: ${what}`, interval: 100 });
const arrow = (name) => b.$(`.verktoyhode button[aria-label="Flere varianter for ${name}"]`);
const menuOpen = () => b.execute(() => !!document.querySelector('[role="menu"]'));

describe("verktøylinja i den ekte appen (WKWebView)", () => {
  before(
    async () => {
      app = await startApp();
      b = app.browser;
      await (await b.$('[data-cas-row="1"]')).waitForDisplayed({ timeout: 60_000 });
    },
    { timeout: 120_000 },
  );
  after(() => app?.stop());

  it("T15: Graf-menyen flyter over CAS og grafikken og gjør ikke linja høyere", async () => {
    const height = () =>
      b.execute(() => document.querySelector(".verktoyhode.felles").getBoundingClientRect().height);
    const before = await height();
    await (await arrow("Graf")).click();
    await until("Graf-menyen", menuOpen);
    const state = await b.execute(() => {
      const menu = document.querySelector('[role="menu"]');
      const covered = [...menu.querySelectorAll("button")]
        .filter((item) => {
          const r = item.getBoundingClientRect();
          const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
          return !hit || !item.contains(hit);
        })
        .map((item) => item.textContent);
      return { position: getComputedStyle(menu).position, covered };
    });
    assert.equal(await height(), before, "linja er like høy med menyen åpen");
    assert.deepEqual(state, { position: "fixed", covered: [] });
  });

  it("T16: et nytt klikk på pila lukker menyen", async () => {
    if (!(await menuOpen())) await (await arrow("Graf")).click();
    await until("Graf-menyen", menuOpen);
    await (await arrow("Graf")).click();
    await until("menyen er lukket", async () => !(await menuOpen()));
    assert.equal(await (await arrow("Graf")).getAttribute("aria-expanded"), "false");
  });

  it("T22: valget i Kalkulus-menyen blir knappens verktøy", async () => {
    await (await arrow("Kalkulus")).click();
    await until("Kalkulus-menyen", menuOpen);
    const item = await b.$('//*[@role="menuitem"][normalize-space()="Integral"]');
    await item.click();
    await until("menyen er lukket", async () => !(await menuOpen()));
    const title = await b.execute(() =>
      [...document.querySelectorAll(".verktoyhode .verktoyknapp")]
        .find((button) => button.textContent.trim() === "Kalkulus")
        ?.getAttribute("title"),
    );
    assert.equal(title, "Integral");
  });

  it("T17: ikonknappene i halen har tips under knappen, innenfor vinduet", async () => {
    // `moveTo` fra WebDriver ga ingen pointerover i WKWebView (prøvd 2026-12-17), så hendelsen
    // sendes fra siden. Det som prøves her, er plasseringen og at tipset ikke kuttes i WebKit.
    await b.execute(() =>
      document
        .querySelector('.verktoyhode-hale button[aria-label="Steg for steg"]')
        .dispatchEvent(new PointerEvent("pointerover", { bubbles: true })),
    );
    await until("tipset", () =>
      b.execute(() => {
        const tip = document.querySelector(".tips");
        return !!tip && !tip.hidden && tip.textContent === "Steg for steg";
      }),
    );
    const place = await b.execute(() => {
      const tip = document.querySelector(".tips").getBoundingClientRect();
      const button = document
        .querySelector('.verktoyhode-hale button[aria-label="Steg for steg"]')
        .getBoundingClientRect();
      return {
        below: tip.top >= button.bottom,
        inside: tip.left >= 0 && tip.right <= innerWidth,
        position: getComputedStyle(document.querySelector(".tips")).position,
      };
    });
    assert.deepEqual(place, { below: true, inside: true, position: "fixed" });
  });
});
