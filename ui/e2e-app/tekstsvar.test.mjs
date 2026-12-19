// ⌘M i tekstsvaret i den ekte appen (D341): menylinjen har «Minimer» på ⌘M, så tasten sendes som
// et ekte tastetrykk fra System Events (WebDriver går utenom menyen). Tasten skal lage en formel og
// ikke minimere vinduet. Bare macOS; trenger tilgang til tilgjengelighet for den som kjører testen.
// Kommer appen ikke foran (noen bruker macen), hoppes testen over i stedet for å feile, og ingen
// tast sendes: tastetrykket ville gått til vinduet som står foran (brukerens valg 2026-12-19, Q7).
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { after, before, describe, it } from "node:test";
import { casSet, startApp } from "./app.mjs";

const MAC = process.platform === "darwin";
let app;
let b;

const until = (what, check, timeout = 30_000) =>
  b.waitUntil(check, { timeout, timeoutMsg: `ventet på: ${what}`, interval: 100 });
const events = (script) =>
  execFileSync("osascript", ["-e", `tell application "System Events" to ${script}`], {
    encoding: "utf8",
  }).trim();
const ours = () => `(first process whose unix id is ${app.pid})`;

describe("Tekstsvar i appen", { skip: !MAC && "bare macOS har ⌘M i menylinjen" }, () => {
  before(
    async () => {
      app = await startApp();
      b = app.browser;
    },
    { timeout: 600_000 },
  );
  after(() => app?.stop());

  it("⌘M lager en formel og minimerer ikke vinduet", async (t) => {
    await casSet(b, 1, "a)");
    await b.keys("Enter");
    await until("rad 2", () =>
      b.execute(() => !!document.querySelector('[aria-label="CAS-inntasting for rad 2"]')),
    );
    const segment = await b.$('//div[@role="group"]//button[normalize-space()="Besvarelse"]');
    await segment.click();
    const field = await b.$('[role="textbox"][aria-label="Svar på a)"]');
    await field.waitForDisplayed({ timeout: 30_000 });
    await field.click();
    const mode = () =>
      b.execute(() => document.querySelector(".ta-box")?.getAttribute("data-mode"));
    await until("tekst", async () => (await mode()) === "text");
    events(`set frontmost of ${ours()} to true`);
    const front = () => events(`frontmost of ${ours()}`) === "true";
    try {
      await until("appen foran", async () => front(), 5_000);
    } catch {
      t.skip("appen kom ikke foran; macen er i bruk");
      return;
    }
    // System Events kan et øyeblikk melde null vinduer (sett 2026-12-19). Én spørring om alle vinduene,
    // gjentatt til lista ikke er tom, så det ikke blir et kappløp mellom å telle og å lese vindu 1.
    const minimized = async () => {
      let svar = "";
      await until(
        "vinduet synlig for System Events",
        async () => {
          try {
            svar = events(`value of attribute "AXMinimized" of every window of ${ours()}`);
          } catch {
            svar = "";
          }
          return svar !== "";
        },
        5_000,
      );
      return svar.split(", ").includes("true") ? "true" : "false";
    };
    events('keystroke "m" using command down');
    await until("formel", async () => (await mode()) === "math");
    assert.equal(await minimized(), "false");
    // Esc går ut igjen; vinduet står.
    events("key code 53");
    await until("tekst igjen", async () => (await mode()) === "text");
    assert.equal(await minimized(), "false");
  });
});
