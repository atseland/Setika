import assert from "node:assert/strict";
import { help, needsBrowser, programs } from "./python-examples.mjs";
import { after, before, describe, test } from "node:test";
import { start } from "./python-harness.mjs";

describe("eksemplene kjører", () => {
  let app;
  before(async () => (app = await start()));
  after(() => app?.stop());

  for (const entry of help.entries) {
    for (const [i, example] of entry.examples.entries()) {
      for (const { languages, code } of programs(example)) {
        if (!needsBrowser(example, code)) continue;
        test(`${entry.id} #${i + 1} (${languages})`, async () => {
          await app.setCode(code);
          await app.run();
          for (const answer of example.answers ?? []) {
            const field = app.answerField();
            await field.waitFor();
            await field.fill(answer);
            await field.press("Enter");
            await field.waitFor({ state: "detached" });
          }
          await app.finished();
          const text = await app.output().innerText();
          const phase = await app.page.locator(".python-panel").getAttribute("data-phase");
          assert.notEqual(phase, "error", text);
          assert.equal(phase, "done", text);
          assert.doesNotMatch(text, /Warning/, text);
          if (/\bplt\.show\(\)/.test(code)) {
            assert.ok(
              (await app.output().locator(".python-figure img").count()) > 0,
              "ingen figur",
            );
          }
        });
      }
    }
  }

  test("ingen feil i konsollen", () => {
    assert.deepEqual(app.errors, []);
  });
});
