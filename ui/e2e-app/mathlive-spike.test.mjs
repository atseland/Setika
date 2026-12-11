// SPIKE (MathLive i CAS): midlertidig sjekk i den ekte appen (WKWebView). Fjernes når spiken er
// avgjort. Svarer på: lastes fonter og lyder uten nett, kan MathLives tastatur og meny slås av,
// og virker Enter og fokus i komponisten.
import assert from "node:assert/strict";
import { after, before, describe, it } from "node:test";
import { startApp } from "./app.mjs";

let app;
let b;

const until = (what, check, timeout = 30_000) =>
  b.waitUntil(check, { timeout, timeoutMsg: `ventet på: ${what}`, interval: 100 });

describe("SPIKE: MathLive i den ekte appen", () => {
  before(
    async () => {
      app = await startApp();
      b = app.browser;
      await b.execute(() => {
        location.search = "?mathlive";
      });
      await until("math-feltet i komponisten", () =>
        b.execute(() => !!document.querySelector("math-field#cas-ny")),
      );
    },
    { timeout: 120_000 },
  );
  after(() => app?.stop());

  it("Enter sender, svaret kommer, fokus og tom komponist etterpå", async () => {
    await (await b.$("math-field#cas-ny")).click();
    await until("fokus i feltet", () => b.execute(() => document.activeElement?.id === "cas-ny"));
    await b.keys(["2", "+", "3"]);
    await until("2+3 i feltet", () =>
      b.execute(() => document.getElementById("cas-ny")?.dataset.latex === "2+3"),
    );
    // Hvilke keydown når dokumentet, og med hvilken `key`.
    await b.execute(() => {
      window.__keys = [];
      document.addEventListener("keydown", (e) => window.__keys.push(e.key), true);
    });
    await b.keys("Enter");
    const answered = await until("svaret 5", () =>
      b.execute(
        // Raden viser «=5» i WKWebView (MathML); hele radens tekst sjekkes, ingen feilmelding.
        () => /=\s*5/.test(document.querySelector(".cas-row:not(:has(.error))")?.textContent ?? ""),
      ),
    ).catch(() => false);
    const state = await b.execute(() => ({
      keys: window.__keys,
      rows: document.querySelectorAll(".cas-row").length,
      row: document.querySelector(".cas-row")?.textContent,
      active: document.activeElement?.id,
      value: document.getElementById("cas-ny")?.value,
      name: document.getElementById("cas-ny")?.getAttribute("aria-label"),
    }));
    console.log(`APP-ENTER ${JSON.stringify(state)}`);
    assert.ok(answered, "Enter ga ikke svaret 5");
    assert.equal(state.active, "cas-ny");
    assert.equal(state.value, "");
  });

  it("MathLives tastatur og meny er av", async () => {
    const field = await b.$("math-field#cas-ny");
    await field.click();
    // Høyreklikk (contextmenu) og det MathLive ellers ville vist.
    const ui = await b.execute(() => {
      const f = document.getElementById("cas-ny");
      f.dispatchEvent(
        new MouseEvent("contextmenu", { bubbles: true, composed: true, clientX: 10, clientY: 10 }),
      );
      const part = (name) => {
        const el = f.shadowRoot?.querySelector(`[part~="${name}"]`);
        return el ? getComputedStyle(el).display : "finnes ikke";
      };
      return {
        keyboardVisible: window.mathVirtualKeyboard?.visible ?? null,
        policy: f.mathVirtualKeyboardPolicy,
        menuItems: f.menuItems.length,
        menuToggle: part("menu-toggle"),
        keyboardToggle: part("virtual-keyboard-toggle"),
        menus: document.querySelectorAll(".ui-menu-container, [role=menu]").length,
      };
    });
    console.log(`APP-UI ${JSON.stringify(ui)}`);
    assert.equal(ui.keyboardVisible, false);
    assert.equal(ui.menuItems, 0);
    assert.equal(ui.menuToggle, "none");
    assert.equal(ui.keyboardToggle, "none");
  });

  it("ingen forespørsler ut av appen, ingen CSP-stopp, KaTeX-fontene lastet", async () => {
    // Skriv noe med brøk og rot, så flere fonter tas i bruk, og trykk taster som ville gitt lyd.
    await (await b.$("math-field#cas-ny")).click();
    await b.keys(["1", "/", "2", "ArrowRight", "Backspace", "Space", "x"]);
    await b.execute(() => document.fonts.ready.then(() => true));
    const net = await b.execute(() => ({
      origin: location.origin,
      resources: performance.getEntriesByType("resource").map((r) => r.name),
      blocked: window.__mathliveSpike.blocked,
      fonts: [...document.fonts]
        .filter((f) => f.family.replace(/"/g, "").startsWith("KaTeX"))
        .map((f) => `${f.family} ${f.weight} ${f.style}: ${f.status}`),
    }));
    const outside = net.resources.filter((u) => !u.startsWith(net.origin));
    console.log(`APP-NETT ${JSON.stringify({ ...net, outside })}`);
    assert.deepEqual(net.blocked, []);
    assert.deepEqual(outside, []);
    assert.ok(
      net.fonts.some((f) => f.endsWith("loaded")),
      "ingen KaTeX-font lastet",
    );
    // Kontroll: lytteren fanger et forsøk CSP-en stopper (ellers beviser en tom liste ingenting).
    const control = await b.execute(
      () =>
        new Promise((done) => {
          const img = new Image();
          img.onerror = () => setTimeout(() => done(window.__mathliveSpike.blocked), 200);
          img.src = "https://example.invalid/kontroll.png";
        }),
    );
    console.log(`APP-CSP-KONTROLL ${JSON.stringify(control)}`);
    assert.ok(
      control.some((u) => u.includes("example.invalid")),
      "CSP-lytteren fanget ikke kontrollen",
    );
  });

  it("MathKeyboard skriver i math-feltet (x, a², √) og ⏎", async () => {
    await (await b.$("math-field#cas-ny")).click();
    await b.execute(() => (document.getElementById("cas-ny").value = ""));
    await (await b.$('button[aria-label="Matematisk tastatur"]')).click();
    const key = (name) =>
      b.$(`//section[contains(@class,"keyboard")]//button[normalize-space()="${name}"]`);
    await (await b.$("section.keyboard")).waitForDisplayed();
    const press = async (title) => (await b.$(`section.keyboard button[title="${title}"]`)).click();
    await (await key("x")).click();
    await press("I andre");
    await press("Kvadratrot");
    await b.keys("8");
    const typed = await b.execute(() => ({
      latex: document.getElementById("cas-ny").value,
      active: document.activeElement?.id,
    }));
    await press("Utfør");
    const rows = await b.execute(() => document.querySelectorAll(".cas-row").length);
    console.log(`APP-TASTATUR ${JSON.stringify({ ...typed, radEtterEnterTast: rows })}`);
    assert.match(typed.latex, /^x\^2\\sqrt\{?8\}?$/);
  });
});
