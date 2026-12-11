// Mattefeltet i CAS (B15): piltastene ved kantene av bokser og brøk. KARTLEGGING (midlertidig):
// skriver hva MathLive gjør, før testen får faste svar.
import { after, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("mattefeltet i CAS", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());

  it("kartlegger piltastene", async () => {
    await t.app("2D");
    await t.field().focus();
    const probe = async (latex, marked, key) =>
      t.page.evaluate(
        async ([latex, marked, key]) => {
          const el = document.querySelector("#cas-ny");
          const outs = [];
          el.addEventListener("move-out", (e) => outs.push(e.detail.direction));
          let found = -1;
          for (let p = 0; p <= 40; p++) {
            el.setValue(latex, { silenceNotifications: true });
            if (p > el.lastOffset) break;
            el.position = p;
            el.insert("Q", { silenceNotifications: true });
            if (el.getValue("latex") === marked) {
              found = p;
              break;
            }
          }
          el.setValue(latex, { silenceNotifications: true });
          if (found < 0) return { latex, marked, key, error: "fant ikke plassen" };
          el.position = found;
          return { found };
        },
        [latex, marked, key],
      );
    const cases = [
      ["x^{23}", "x^{23Q}", "ArrowRight"],
      ["x^{23}", "x^{Q23}", "ArrowLeft"],
      ["x_{23}", "x_{23Q}", "ArrowRight"],
      ["\\sqrt{23}", "\\sqrt{23Q}", "ArrowRight"],
      ["\\sqrt{23}", "\\sqrt{Q23}", "ArrowLeft"],
      ["\\left|23\\right|", "\\left|23Q\\right|", "ArrowRight"],
      ["\\frac{12}{34}", "\\frac{12Q}{34}", "ArrowRight"],
      ["\\frac{12}{34}", "\\frac{12}{Q34}", "ArrowLeft"],
      ["\\frac{12}{34}", "\\frac{12}{34Q}", "ArrowRight"],
      ["\\frac{12}{34}", "\\frac{Q12}{34}", "ArrowLeft"],
      ["\\frac{12}{34}", "\\frac{1Q2}{34}", "ArrowDown"],
      ["\\frac{12}{34}", "\\frac{12}{3Q4}", "ArrowUp"],
      ["\\frac{12}{34}", "\\frac{12}{3Q4}", "ArrowDown"],
      ["\\frac{12}{34}", "\\frac{1Q2}{34}", "ArrowUp"],
      ["1+2", "1+2Q", "ArrowDown"],
      ["1+2", "1Q+2", "ArrowDown"],
      ["1+2", "1Q+2", "ArrowUp"],
    ];
    for (const [latex, marked, key] of cases) {
      const placed = await probe(latex, marked, key);
      if (placed.error) {
        console.log(JSON.stringify(placed));
        continue;
      }
      await t.page.evaluate(() => {
        const el = document.querySelector("#cas-ny");
        window.__outs = [];
        el.addEventListener("move-out", (e) => window.__outs.push(e.detail.direction), {
          once: true,
        });
      });
      await t.page.keyboard.press(key);
      const result = await t.page.evaluate(() => {
        const el = document.querySelector("#cas-ny");
        el.insert("Q", { silenceNotifications: true });
        return { value: el.getValue("latex"), outs: window.__outs };
      });
      console.log(JSON.stringify({ from: marked, key, to: result.value, moveOut: result.outs }));
    }
  });
});
