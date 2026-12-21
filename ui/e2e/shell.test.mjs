// Skallet og eksamensmodus: en panic i motoren, loggen etter en omstart og lukking under eksamen.
import assert from "node:assert/strict";
import { after, before, beforeEach, describe, it } from "node:test";
import { start, WEB } from "./harness.mjs";
import { EXAM_SKIP } from "./exam-off.mjs";

describe("skallet", () => {
  let t;
  before(async () => {
    t = await start();
  });
  after(async () => {
    await t?.stop();
  });
  beforeEach(async () => {
    await t.reset();
  });

  /** Bytt ut neste kall til `command` med en panic i motoren. */
  async function panicOnNext(command, during) {
    let used = false;
    await t.page.route("**/rpc", async (route) => {
      const request = JSON.parse(route.request().postData());
      if (used || request.command !== command) return route.fallback();
      used = true;
      await route.continue({
        postData: JSON.stringify({ command: "test_panic", args: { during } }),
      });
    });
  }

  it("melder fra om en panic i motoren og arbeider videre", async () => {
    // I CAS blir rene tall ikke objekter, så testen bruker punkter.
    await t.type("A = (1, 1)");
    for (const during of ["transaction", "gesture"]) {
      await panicOnNext("cas_eval", during);
      const field = t.casField(2);
      await t.casEnter(2, "B = (2, 2)");
      const alert = t.page.getByRole("alert").filter({ hasText: "Noe gikk galt i Setika" });
      await alert.waitFor();
      await t.idle();
      // Inntastingen står igjen, og ingenting halvferdig er blitt til.
      assert.equal(await field.inputValue(), "B = (2, 2)");
      assert.deepEqual(
        (await t.objects()).map((o) => o.name),
        ["A"],
      );
      await t.page.unroute("**/rpc");
      await alert.getByRole("button", { name: "Lukk" }).click();
    }
    await t.type("C = A + [1, 0]");
    assert.equal((await t.objects()).length, 2);
    assert.deepEqual(t.errors, []);
  });

  // Eksamensmodus er slått på i appen (D351); webappen har ikke menyvalget (`web-profil.test.mjs`).
  it("menyvalget for eksamensmodus finnes ikke i webappen", { skip: !WEB }, async () => {
    await t.page.getByRole("button", { name: "Arkiv" }).click();
    await t.page.getByRole("menuitem", { name: "Om Setika" }).waitFor();
    assert.equal(await t.page.getByRole("menuitem", { name: /eksamensmodus/i }).count(), 0);
    await t.page.keyboard.press("Escape");
  });

  it("menyvalget for eksamensmodus finnes i appen", { skip: EXAM_SKIP }, async () => {
    await t.page.getByRole("button", { name: "Arkiv" }).click();
    await t.page.getByRole("menuitem", { name: "Start eksamensmodus …" }).waitFor();
    await t.page.keyboard.press("Escape");
    assert.equal((await t.rpc("exam_status")).active, false);
  });

  // «Send tilbakemelding» åpner skjemaet på landingssiden (`ui/src/shared/feedback.ts`); under eksamen
  // er det borte (KR1). Appen klikkes ikke her: skallet ville åpnet nettleseren (`allowed_link` i
  // `src-tauri/src/lib.rs` har testen). Eksamensprofilen i webappen: `web-profil.test.mjs`.
  it("«Send tilbakemelding» står i Arkiv, men ikke under eksamen", {
    skip: WEB ? "webappen: neste test og web-profil.test.mjs" : EXAM_SKIP,
  }, async () => {
    const item = t.page.getByRole("menuitem", { name: "Send tilbakemelding" });
    await t.page.getByRole("button", { name: "Arkiv" }).click();
    await item.waitFor();
    await t.page.keyboard.press("Escape");
    await t.rpc("exam_start", { blockPaste: false, candidate: "1001", utcOffsetMinutes: 0 });
    await t.reload();
    await t.page.locator(".exam-banner").waitFor();
    await t.page.getByRole("button", { name: "Arkiv" }).click();
    await t.page.getByRole("menuitem", { name: "Om Setika" }).waitFor();
    assert.equal(await item.count(), 0);
    await t.page.keyboard.press("Escape");
    await t.rpc("exam_end");
  });

  it("«Send tilbakemelding» åpner skjemaet i en ny fane i webappen", { skip: !WEB }, async () => {
    const context = t.page.context();
    // Skjemaet hentes ikke fra nettet i testen.
    await context.route("https://cas.lektorseland.no/**", (route) =>
      route.fulfill({ contentType: "text/html", body: "<title>skjema</title>" }),
    );
    await t.page.getByRole("button", { name: "Arkiv" }).click();
    const [tab] = await Promise.all([
      context.waitForEvent("page"),
      t.page.getByRole("menuitem", { name: "Send tilbakemelding" }).click(),
    ]);
    await tab.waitForURL("https://cas.lektorseland.no/**");
    assert.equal(tab.url(), "https://cas.lektorseland.no/tilbakemelding/?fra=webapp");
    await tab.close();
    await context.unroute("https://cas.lektorseland.no/**");
    assert.deepEqual(t.errors, []);
  });

  it("viser eksamensloggen igjen etter en omstart til den er lukket", {
    skip: EXAM_SKIP,
  }, async () => {
    await t.rpc("exam_start", { blockPaste: false, candidate: "1001", utcOffsetMinutes: 0 });
    await t.rpc("exam_event", { kind: "focusLost" });
    // Under eksamen kan vinduet ikke lukkes.
    await assert.rejects(t.rpc("close_window", { save: false }), /eksamensmodus/);
    // En filvelger under eksamen står i loggen.
    await t.rpc("test_set_dialog_path", { name: "svar.setika" });
    await t.rpc("save", {});
    await t.rpc("exam_end");
    await t.rpc("test_restart");
    await t.reload();

    const summary = t.dialog("Eksamensmodus er avsluttet");
    await summary.waitFor();
    const value = (term) =>
      summary
        .locator("dt", { hasText: new RegExp(`^${term}`) })
        .locator("+ dd")
        .innerText();
    assert.equal(await value("Fokus tapt$"), "1");
    assert.equal(await value("Forsøk på å lukke"), "1");
    assert.equal(await value("Filvelger framme"), "1");
    await summary.getByRole("button", { name: "Lukk", exact: true }).click();
    await t.until(async () => !(await t.rpc("exam_status")).logPending, "at loggen er sett");

    await t.reload();
    assert.equal(await summary.count(), 0);
    await t.menu("Siste eksamenslogg …", { exact: false });
    await summary.waitFor();
    assert.deepEqual(t.errors, []);
  });
});
