// Eksamensprofilen i webappen (KR1, KR10, KR11, docs/eksamensmodus.md «Eksamensprofil»):
// `?profil=` låser det som gir tilgang utenfra, og uten den er webappen som før. Kjøres med
// `pnpm -C ui e2e:web e2e/web-profil.test.mjs`; utenfor webmodus hoppes fila over.
import assert from "node:assert/strict";
import { mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start, WEB } from "./harness.mjs";

/** Med `SKJERMBILDER=1` legges bildene i `kjoring/skjermbilder/<krav>/` (lyst tema). */
async function shot(page, requirement, name) {
  if (process.env.SKJERMBILDER !== "1") return;
  const dir = fileURLToPath(new URL(`../../kjoring/skjermbilder/${requirement}/`, import.meta.url));
  mkdirSync(dir, { recursive: true });
  await page.screenshot({ path: `${dir}${name}` });
}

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
    await t.page.getByRole("menuitem", { name: "Send tilbakemelding" }).waitFor();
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
  // «Send tilbakemelding» (`ui/src/shared/feedback.ts`); i profilen er det borte (testen under).
  it("«Send tilbakemelding» åpner skjemaet i en ny fane", async () => {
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
});

describe("Webappen med ?profil=", { skip: !WEB && "bare i webmodus (E2E_WEB=1)" }, () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    for (const page of t.context.pages()) {
      if (page !== t.page && !page.isClosed()) await page.close().catch(() => undefined);
    }
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const ready = (page) =>
    page.getByRole("tablist", { name: /^(Arbeidsområde|Workspace)$/ }).waitFor();
  const open = async (page, query) => {
    await page.goto(`${t.url.replace(/\/?$/, "/")}${query}`);
    await ready(page);
  };
  const call = async (page, command, args = {}) => {
    await page.waitForFunction(() => window.__setikaRpc);
    const reply = await page.evaluate(([c, a]) => window.__setikaRpc(c, a), [command, args]);
    if (reply.error)
      throw Object.assign(new Error(reply.error.message), { code: reply.error.code });
    return reply.ok;
  };
  const dialog = (page, name) => page.getByRole("dialog", { name, exact: true });
  const giveCandidate = async (page, candidate) => {
    const ask = dialog(page, "Kandidatnummer");
    await ask.getByRole("textbox", { name: "Kandidatnummer" }).fill(candidate);
    await ask.getByRole("button", { name: "Fortsett" }).click();
    await ask.waitFor({ state: "hidden" });
  };
  /** Kopiene i lageret med eksamensmerket. */
  const copies = (page) =>
    page.evaluate(
      () =>
        new Promise((done, failed) => {
          const opening = indexedDB.open("setika-web");
          opening.onerror = () => failed(opening.error);
          opening.onsuccess = () => {
            const db = opening.result;
            const all = db.transaction("copies").objectStore("copies").getAll();
            all.onsuccess = () => {
              db.close();
              done(
                all.result.map((r) => ({
                  key: r.key,
                  exam: r.copy.exam ?? null,
                  dirty: r.copy.dirty,
                  savedAt: r.savedAt,
                })),
              );
            };
          };
        }),
    );
  const until = async (check, what, timeout = 20_000) => {
    const end = Date.now() + timeout;
    while (!(await check())) {
      if (Date.now() > end) throw new Error(`ventet forgjeves på ${what}`);
      await new Promise((done) => setTimeout(done, 100));
    }
  };
  const keptFor = (page, candidate) =>
    until(
      async () => (await copies(page)).some((c) => c.exam?.candidate === candidate),
      `kopien til kandidat ${candidate}`,
    );
  /**
   * Et krasj: fanen forsvinner uten at `pagehide` når appen (som `web-lagring.test.mjs`). Lytteren
   * må stå før appens egen, så den settes inn før siden lastes.
   */
  const crashable = () =>
    t.context.addInitScript(() =>
      addEventListener(
        "pagehide",
        (event) => {
          if (window.name === "krasjer") event.stopImmediatePropagation();
        },
        true,
      ),
    );
  const crash = async (page) => {
    await page.evaluate(() => {
      window.name = "krasjer";
    });
    await page.close({ runBeforeUnload: false });
  };
  const newPage = async () => {
    const page = await t.context.newPage();
    page.setDefaultTimeout(30_000);
    return page;
  };

  // KR1 og KR10: profilen stenger filene og Steg for steg, ber om kandidatnummeret, viser begge for
  // eksamensvakten og står gjennom omlasting, også uten `?profil=` i adressen.
  it("låser økten, ber om kandidatnummeret og holder profilen gjennom omlasting", async () => {
    const page = t.page;
    await open(page, "?profil=matematikk-uten-steg");
    await dialog(page, "Kandidatnummer").waitFor();
    await shot(page, "KR10", "kandidatnummer-ved-start.png");
    await giveCandidate(page, "1234");
    const bar = page.getByRole("region", { name: "Eksamensprofil" });
    await bar.getByText("Matematikk uten Steg for steg").waitFor();
    await bar.getByText("Kandidatnr. 1234").waitFor();
    const status = await call(page, "exam_status");
    assert.equal(status.profile, "matematikkUtenSteg");
    assert.equal(status.active, false, "ikke eksamensmodus");
    assert.deepEqual(
      [status.rules.readFiles, status.rules.stepByStep, status.rules.close],
      [false, false, true],
    );
    await assert.rejects(call(page, "protocol"), /Steg for steg/);
    await page.getByRole("button", { name: /^(Arkiv|File):/ }).click();
    assert.equal(await page.getByRole("menuitem", { name: "Åpne …", exact: true }).count(), 0);
    // Ingen lenke ut av appen i profilen: «Send tilbakemelding» er borte.
    await page.getByRole("menuitem", { name: "Om Setika" }).waitFor();
    assert.equal(await page.getByRole("menuitem", { name: "Send tilbakemelding" }).count(), 0);
    await shot(page, "KR1", "profil-meny-uten-apne.png");
    // Ingen lenker ut av appen: adressene i «Om Setika» står bare som tekst.
    await page.getByRole("menuitem", { name: "Om Setika" }).click();
    const about = dialog(page, "Om Setika");
    await about.locator(".about-url").first().waitFor();
    assert.equal(await about.locator("a[href^='http']").count(), 0, "ingen lenker ut");
    await page.keyboard.press("Escape");
    await about.waitFor({ state: "hidden" });

    await keptFor(page, "1234");
    await open(page, "");
    const again = await call(page, "exam_status");
    assert.equal(again.profile, "matematikkUtenSteg", "profilen er festet i fanen");
    assert.equal(again.candidate, "1234");
    assert.equal(await dialog(page, "Kandidatnummer").count(), 0);
    await shot(page, "KR1", "profil-toppfelt.png");

    // R5: retter eleven nummeret i besvarelsen, følger toppfeltet med; tomt godtas ikke.
    await page.getByRole("button", { name: "Besvarelse", exact: true }).click();
    const field = page.getByRole("textbox", { name: "Kandidatnummer", exact: true });
    await field.fill("5678");
    await page
      .getByRole("region", { name: "Eksamensprofil" })
      .getByText("Kandidatnr. 5678")
      .waitFor();
    await field.fill("");
    await page
      .getByText("Skriv inn kandidatnummeret ditt før du leverer besvarelsen.")
      .first()
      .waitFor();
    assert.equal((await call(page, "exam_status")).candidate, "5678");
    await field.fill("5678");
  });

  it("stopper en profil som ikke finnes", async () => {
    const page = await newPage();
    await page.goto(`${t.url.replace(/\/?$/, "/")}?profil=ukjent`);
    const refused = dialog(page, "Eksamensprofilen virker ikke");
    await refused.getByText(/«ukjent» finnes ikke/).waitFor();
    assert.equal(await dialog(page, "Kandidatnummer").count(), 0);
  });

  // KR2: under SEB viser toppfeltet de første 8 tegnene av Config Key, lest etter `updateKeys`
  // (SEBs API er etterliknet; ekte SEB er ikke prøvd før utrulling, se seb/README.md).
  it("viser SEB-kontrollkoden i toppfeltet", async () => {
    const page = await newPage();
    await page.addInitScript(() => {
      const security = { configKey: "" };
      security.updateKeys = (done) =>
        setTimeout(() => {
          security.configKey = "3f9a1c7be2d04a55aa";
          done();
        }, 50);
      window.SafeExamBrowser = { security };
    });
    await open(page, "?profil=matematikk");
    await giveCandidate(page, "1001");
    const bar = page.getByRole("region", { name: "Eksamensprofil" });
    await bar.getByText("3f9a1c7b", { exact: true }).waitFor();
    await shot(page, "KR2", "kontrollkode-i-toppfeltet.png");
    await page.close();
  });

  // KR11 (PLs avgjørelse): etter et krasj tilbys kopien bare til samme profil og samme
  // kandidatnummer, aldri uten profil, og kopier eldre enn 12 timer slettes.
  // Under SEB (etterliknet), der Setika ellers aldri tilbyr en kopi fra en annen fane.
  it("tilbyr kopien etter krasj bare til samme kandidat, og sletter gamle kopier", async () => {
    await t.context.addInitScript(() => {
      window.SafeExamBrowser = { security: {} };
    });
    await crashable();
    const first = t.page;
    await open(first, "?profil=matematikk");
    await giveCandidate(first, "1234");
    const row = (await call(first, "cas_rows")).length + 1;
    await call(first, "cas_eval", { row, text: "a := 7", mode: "exact", request: 7 });
    await until(
      async () =>
        (await copies(first)).some((c) => c.exam?.candidate === "1234") &&
        (await call(first, "document_state")).dirty,
      "kopien med raden",
    );
    await new Promise((done) => setTimeout(done, 800));
    const crashed = await first.evaluate(() => sessionStorage.getItem("setika.tab"));
    await crash(first);

    const plain = await newPage();
    await open(plain, "");
    assert.equal(await dialog(plain, "Gjenopprette arbeid?").count(), 0, "ikke uten profil");
    await plain.close();

    const other = await newPage();
    await open(other, "?profil=matematikk");
    await giveCandidate(other, "9999");
    await other.waitForTimeout(500);
    assert.equal(await dialog(other, "Gjenopprette arbeid?").count(), 0, "ikke til en annen");
    await other.close();

    const same = await newPage();
    await open(same, "?profil=matematikk");
    await giveCandidate(same, " 1234 ");
    const offer = dialog(same, "Gjenopprette arbeid?");
    await offer.waitFor();
    assert.equal(await offer.getByRole("button", { name: "Åpne en fil …" }).count(), 0);
    await shot(same, "KR11", "kopien-tilbys-samme-kandidat.png");
    await offer.getByRole("button", { name: "Gjenopprett" }).click();
    await offer.waitFor({ state: "hidden" });
    await until(
      async () => (await call(same, "cas_rows")).some((r) => r.output?.text === "a = 7"),
      "raden fra kopien",
    );
    assert.equal((await call(same, "exam_status")).candidate, "1234");
    // #120: nummeret står i kopien, så eleven spørres ikke igjen, og det kommer ikke noe motorvarsel.
    await same.waitForTimeout(1000);
    assert.equal(await dialog(same, "Kandidatnummer").count(), 0, "spurt om nummeret igjen");
    assert.equal(await same.getByText("Oppgaven ble byttet").count(), 0, "motorvarselet kom");
    await same.close();

    // En kopi eldre enn 12 timer: slettes ved neste oppstart.
    const aging = await newPage();
    await open(aging, "");
    await aging.evaluate(
      () =>
        new Promise((done) => {
          const opening = indexedDB.open("setika-web");
          opening.onsuccess = () => {
            const db = opening.result;
            const store = db.transaction("copies", "readwrite").objectStore("copies");
            const all = store.getAll();
            all.onsuccess = () => {
              for (const r of all.result) {
                if (r.copy.exam) store.put({ ...r, savedAt: Date.now() - 13 * 3600 * 1000 });
              }
              store.transaction.oncomplete = () => (db.close(), done());
            };
          };
        }),
    );
    await aging.close();
    const late = await newPage();
    await open(late, "?profil=matematikk");
    await until(
      async () => !(await copies(late)).some((c) => c.key === crashed),
      "at den gamle kopien fra krasjet er slettet",
    );
  });
});
