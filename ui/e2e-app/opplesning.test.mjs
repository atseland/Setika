// B13 (WCAG 3.1.2) og B15 i den ekte appen: formelen i CAS-feltets verdi leses på appens språk av Speech
// Rule Engine, med reglene fra appens eget bygg. Prøver at skriptet og språkfilene lastes i
// webvisningen (WKWebView, WebKitGTK, WebView2) og ikke bare i Chromium (`e2e/a11y.test.mjs`).
import assert from "node:assert/strict";
import { after, before, describe, it } from "node:test";
import { casSet, startApp } from "./app.mjs";

let app;
let b;

describe("Opplesning av formler i appen", () => {
  before(
    async () => {
      app = await startApp();
      b = app.browser;
    },
    { timeout: 600_000 },
  );
  after(() => app?.stop());

  it("leser formelen i feltets verdi på bokmål", async () => {
    await casSet(b, 1, "sqrt(x) + 1");
    let value = "";
    let label = "";
    await b
      .waitUntil(
        async () => {
          // Verdien er teksten i tastemottakeren; navnet er Setikas alene (B15).
          [value, label] = await b.execute(() => {
            const field = document.querySelector('[data-cas-row="1"]');
            field.blur();
            field.focus();
            const sink = field.shadowRoot.querySelector(".ML__keyboard-sink");
            // Et usynlig tegn står sist ved markøren, så NVDA ikke sier «blank» (#116).
            return [sink.textContent.replace(/\u200b$/, ""), sink.getAttribute("aria-label")];
          });
          return value === "kvadratroten av x slutt rot pluss 1" && !label.includes(":");
        },
        { timeout: 30_000, interval: 200 },
      )
      .catch(() => assert.fail(`verdien var «${value}», navnet «${label}»`));
    const offsite = await b.execute(() =>
      performance
        .getEntriesByType("resource")
        .map((entry) => entry.name)
        // Kallene til motoren går til `ipc.localhost` (Tauri), som CSP-en tillater.
        .filter((name) => /^https?:/.test(name) && new URL(name).origin !== location.origin)
        .filter((name) => new URL(name).hostname !== "ipc.localhost"),
    );
    assert.deepEqual(offsite, [], "ingen forespørsel ut av appen");
  });
});
