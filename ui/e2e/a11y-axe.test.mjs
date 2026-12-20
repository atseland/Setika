// Universell utforming: axe-core (WCAG 2.1 A og AA) på alle visninger og dialoger i begge temaer.
// Tilstandene og oppsettet er felles med `a11y.test.mjs` (`a11y-scenarios.mjs`).
import { before, describe, it } from "node:test";
import { EXAM_SKIP } from "./exam-off.mjs";
import { SCENARIOS, suite, t } from "./a11y-scenarios.mjs";
import { WEB } from "./harness.mjs";

import assert from "node:assert/strict";
const small = () =>
  t.page.evaluate(() => {
    const found = [];
    const all = document.querySelectorAll(
      'button, a[href], select, input, summary, [role="slider"], [role="separator"][tabindex]',
    );
    for (let e of all) {
      // Delelinjen (12 px) står alene i mellomrommet mellom panelene, så WCAG 2.5.8 sitt unntak for avstand gjelder.
      if (e.matches(".sheet-editor, .skip-link, .panel-splitter")) continue;
      if (e.matches('input[type="checkbox"], input[type="radio"]')) e = e.closest("label") ?? e;
      const box = e.getBoundingClientRect();
      // Skjulte og visuelt skjulte elementer har ingen trykkflate.
      if (box.width <= 1 || box.height <= 1) continue;
      if (getComputedStyle(e).visibility === "hidden") continue;
      if (box.width < 23.5 || box.height < 23.5) {
        found.push(`${e.outerHTML.slice(0, 90)} ${box.width.toFixed(0)}×${box.height.toFixed(0)}`);
      }
    }
    return found;
  });
const measure = new Set([
  "CAS med figur",
  "Verktøy",
  "3D",
  "CAS",
  "Sannsynlighet",
  "Kalkulator",
  "Regneark",
  "Verditabell",
  "Dialog innstillinger",
  "Dialog egenskaper",
]);
suite(() => {
  for (const theme of ["light", "dark"]) {
    describe(`axe, ${theme}`, () => {
      before(() => t.emulateMedia({ colorScheme: theme, reducedMotion: null, contrast: null }));
      for (const [name, scenario] of Object.entries(SCENARIOS)) {
        // Webappen har ingen omstart i samme fane; gjenopprettingen der prøves i `a11y-web.test.mjs`.
        const skip =
          (name === "Dialog eksamen" && EXAM_SKIP) ||
          (name === "Dialog gjenoppretting" && WEB && "webappen: se a11y-web.test.mjs");
        it(name, { skip }, async () => {
          await scenario(`${theme}: ${name}`);
          if (theme === "light" && measure.has(name)) assert.deepEqual(await small(), []);
        });
      }
    });
  }
});
