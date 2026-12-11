// MIDLERTIDIG undersøkelse: hva mattefeltet gir før markøren. Slettes.
import { after, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("probe", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());

  it("probe", async () => {
    await t.casOpen();
    const show = async (label) => {
      await t.idle();
      await t.page.waitForTimeout(400);
      console.log(
        "PROBE",
        label,
        await t.page.evaluate(() => {
          const el = document.querySelector("#cas-ny");
          return JSON.stringify({
            latex: el.value,
            text: el.text,
            pos: el.position,
            ascii: el.getValue(0, el.position, "ascii-math"),
            sel: el.selection,
            exp: el.getAttribute("aria-expanded"),
            opts: document.querySelectorAll('[role="listbox"] [role="option"]').length,
            help: !!document.querySelector('[role="dialog"]'),
          });
        }),
      );
    };
    for (const word of ["Lø", "Mi", "sqr", "Fakt"]) {
      await t.field().focus();
      await t.page.evaluate(() => document.querySelector("#cas-ny").setText(""));
      await t.field().focus();
      await t.page.keyboard.type(word, { delay: 30 });
      await show(word);
    }
    await t.page.keyboard.press("Enter");
    await show("Fakt+Enter");
    await t.page.keyboard.type("x^2", { delay: 30 });
    await show("x^2");
    await t.page.evaluate(() => document.querySelector("#cas-ny").setText("Sirkel(A, B)"));
    await show("Sirkel");
    await t.page.evaluate(() => {
      document.querySelector("#cas-ny").position = 1;
    });
    await t.page.keyboard.press("F1");
    await show("F1");
  });
});
