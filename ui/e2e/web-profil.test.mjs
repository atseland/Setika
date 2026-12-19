// Eksamensprofilen i webappen (KR1, KR10, KR11, docs/eksamensmodus.md «Eksamensprofil»):
// `?profil=` låser det som gir tilgang utenfra, og uten den er webappen som før. Kjøres med
// `pnpm -C ui e2e:web e2e/web-profil.test.mjs`; utenfor webmodus hoppes fila over.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start, WEB } from "./harness.mjs";

let t;

describe("Webappen uten ?profil=", { skip: !WEB && "bare i webmodus (E2E_WEB=1)" }, () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  // Flettevilkåret for sporet eksamen: eksamensmodus er slått på (D351), men en elev som ikke har
  // valgt en profil, ser webappen som før.
  it("har filmenyen, panelene og toppfeltet som før", async () => {
    const menu = t.page.getByRole("button", { name: /^(Arkiv|File):/ });
    await menu.click();
    const open = t.page.getByRole("menuitem", { name: "Åpne …", exact: true });
    assert.ok(await open.isEnabled(), "Åpne er tilgjengelig");
    assert.equal(
      await t.page.getByRole("menuitem", { name: /eksamensmodus/i }).count(),
      0,
      "ingen eksamensmodus i menyen",
    );
    await t.page.keyboard.press("Escape");
    assert.equal(
      await t.page.locator(".exam-banner, .exam-profile").count(),
      0,
      "intet eksamensfelt",
    );
    assert.equal(await t.page.getByRole("dialog").count(), 0, "ingen dialog ved oppstart");
    const status = await t.rpc("exam_status");
    assert.equal(status.active, false);
    assert.equal(status.profile ?? null, null);
    assert.deepEqual(
      { read: status.rules.readFiles, steps: status.rules.stepByStep ?? true },
      { read: true, steps: true },
    );
  });
});
