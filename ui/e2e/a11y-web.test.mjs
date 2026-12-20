// Universell utforming i webappen (KR7): eksamensprofilen (`?profil=`, KR1) og gjenopprettingen etter et
// krasj, som bare finnes der. axe i begge temaer, smal skjerm (320 px, WCAG 1.4.10) og fokus.
// Kjøres med `pnpm -C ui e2e:web e2e/a11y-web.test.mjs`; utenfor webmodus hoppes fila over.
import assert from "node:assert/strict";
import { mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { describe, it } from "node:test";
import { check, suite, t } from "./a11y-scenarios.mjs";
import { WEB } from "./harness.mjs";

/** Med `SKJERMBILDER=1` legges bildene i `kjoring/skjermbilder/KR7/` (lyst tema). */
async function shot(name) {
  if (process.env.SKJERMBILDER !== "1") return;
  const dir = fileURLToPath(new URL("../../kjoring/skjermbilder/KR7/", import.meta.url));
  mkdirSync(dir, { recursive: true });
  await t.page.screenshot({ path: `${dir}${name}` });
}
const dialog = (page, name) => page.getByRole("dialog", { name, exact: true });
const open = async (page, query) => {
  await page.goto(`${t.url.replace(/\/?$/, "/")}${query}`);
  await page.getByRole("tablist", { name: "Arbeidsområde" }).waitFor();
};
const giveCandidate = async (page, candidate) => {
  const ask = dialog(page, "Kandidatnummer");
  await ask.getByRole("textbox", { name: "Kandidatnummer" }).fill(candidate);
  await ask.getByRole("button", { name: "Fortsett" }).click();
  await ask.waitFor({ state: "hidden" });
};
/** Vannrett rulling på siden, i CSS-piksler. */
const overflow = () =>
  t.page.evaluate(() => document.scrollingElement.scrollWidth - window.innerWidth);
const focused = () =>
  t.page.evaluate(() => {
    const e = document.activeElement;
    return e === document.body ? "body" : (e?.getAttribute("aria-label") ?? e?.textContent ?? "");
  });

/** Et krasj i en annen fane: siden lukkes uten å si fra, så kopien blir liggende (som web-profil). */
async function crashWith(candidate) {
  await t.context.addInitScript(() =>
    addEventListener(
      "pagehide",
      (event) => {
        if (window.name === "krasjer") event.stopImmediatePropagation();
      },
      true,
    ),
  );
  const first = await t.context.newPage();
  await open(first, "?profil=matematikk");
  await giveCandidate(first, candidate);
  // En kopi fra et tidligere krasj tilbys også denne fanen; «Ikke nå» lar den ligge.
  const offer = dialog(first, "Gjenopprette arbeid?");
  await first.waitForTimeout(500);
  if (await offer.count()) await offer.getByRole("button", { name: "Ikke nå" }).click();
  await first.evaluate(async () => {
    const rows = (await window.__setikaRpc("cas_rows")).ok.length;
    await window.__setikaRpc("cas_eval", { row: rows + 1, text: "a := 7", mode: "exact" });
  });
  await t.until(
    () => first.evaluate(async () => (await window.__setikaRpc("document_state")).ok.dirty),
    "ulagret rad",
  );
  // Kopien skrives etter en kort pause (som i web-profil.test.mjs).
  await new Promise((done) => setTimeout(done, 800));
  await first.evaluate(() => {
    window.name = "krasjer";
  });
  await first.close({ runBeforeUnload: false });
}

suite(() => {
  describe("webappen", { skip: !WEB && "bare i webmodus (E2E_WEB=1)" }, () => {
    for (const theme of ["light", "dark"]) {
      it(`eksamensprofilen består axe (${theme})`, async () => {
        await t.emulateMedia({ colorScheme: theme, reducedMotion: null, contrast: null });
        await open(t.page, "?profil=matematikk");
        await dialog(t.page, "Kandidatnummer").waitFor();
        await check(`${theme}: profil, kandidatnummer`);
        await giveCandidate(t.page, "1001");
        await t.page.getByRole("region", { name: "Eksamensprofil" }).waitFor();
        await check(`${theme}: profil, toppfeltet`);
        // Profilen står gjennom omlasting i samme fane, så den ukjente prøves i en ny.
        await t.reset();
        await t.emulateMedia({ colorScheme: theme, reducedMotion: null, contrast: null });
        await t.page.goto(`${t.url.replace(/\/?$/, "/")}?profil=ukjent`);
        await dialog(t.page, "Eksamensprofilen virker ikke").waitFor();
        await check(`${theme}: profil som ikke finnes`);
      });
    }

    it("viser kandidatnummeret og toppfeltet uten vannrett rulling ved 320 px", async () => {
      await t.emulateMedia({ colorScheme: "light", reducedMotion: null, contrast: null });
      await t.page.setViewportSize({ width: 320, height: 640 });
      await open(t.page, "?profil=matematikk");
      const ask = dialog(t.page, "Kandidatnummer");
      const box = await ask.boundingBox();
      assert.ok(box.x >= 0 && box.x + box.width <= 320, "dialogen får plass i bredden");
      await giveCandidate(t.page, "1001");
      const bar = t.page.getByRole("region", { name: "Eksamensprofil" });
      const top = await bar.boundingBox();
      assert.ok(top.x >= 0 && top.x + top.width <= 321, "toppfeltet får plass");
      assert.ok((await overflow()) <= 1, `${await overflow()} px vannrett rulling`);
      await t.page.evaluate(() => window.scrollTo(0, 0));
      await shot("profil-320px.png");
    });

    it("knytter feilen i kandidatnummeret til feltet (B12)", async () => {
      await open(t.page, "?profil=matematikk");
      const ask = dialog(t.page, "Kandidatnummer");
      const field = ask.getByRole("textbox", { name: "Kandidatnummer" });
      await field.fill("1".repeat(500));
      await ask.getByRole("button", { name: "Fortsett" }).click();
      const error = ask.getByRole("alert");
      await error.waitFor();
      assert.equal(await field.getAttribute("aria-invalid"), "true");
      const id = await field.getAttribute("aria-describedby");
      assert.ok(id, "feltet peker på feilen");
      assert.equal(await error.getAttribute("id"), id);
      await check("kandidatnummer med feil");
    });

    for (const theme of ["light", "dark"]) {
      it(`gjenopprettingen består axe, og gjentatt Enter forkaster ikke (${theme})`, async () => {
        await t.emulateMedia({ colorScheme: theme, reducedMotion: null, contrast: null });
        await crashWith("1234");
        await open(t.page, "?profil=matematikk");
        await giveCandidate(t.page, "1234");
        const offer = dialog(t.page, "Gjenopprette arbeid?");
        await offer.waitFor();
        await check(`${theme}: gjenoppretting med profil`);
        // Statusområdet for nedlastingen står før teksten kommer, og tar ikke plass (B6, 4.1.3).
        const status = offer.locator('[role="status"]');
        assert.equal(await status.count(), 1, "statusområdet står før teksten");
        assert.ok((await status.boundingBox()).height <= 1, "det tomme statusområdet tar plass");
        await offer.getByRole("button", { name: "Forkast …" }).focus();
        await t.page.keyboard.press("Enter");
        await offer.getByRole("button", { name: "Forkast", exact: true }).waitFor();
        assert.equal(await focused(), "Behold", "fokus på «Behold», ikke på bekreftelsen");
        await check(`${theme}: bekreft forkasting`);
        if (theme === "light") await shot("gjenoppretting-fokus-paa-behold.png");
        // Enter som repeteres: «Behold», så «Forkast …» igjen, aldri «Forkast» (review F1).
        await t.page.keyboard.press("Enter");
        await offer.getByRole("button", { name: "Forkast …" }).waitFor();
        assert.equal(await focused(), "Forkast …", "fokus tilbake på «Forkast …»");
        await t.page.keyboard.press("Enter");
        await t.page.keyboard.press("Enter");
        await offer.getByRole("button", { name: "Forkast …" }).waitFor();
        assert.equal(
          await offer.getByRole("button", { name: "Forkast …" }).count(),
          1,
          "kopien står",
        );
      });
    }

    it("holder fokus i gjenopprettingen når én av to kopier forkastes", async () => {
      await crashWith("1234");
      await crashWith("1234");
      await open(t.page, "?profil=matematikk");
      await giveCandidate(t.page, "1234");
      const offer = dialog(t.page, "Gjenopprette arbeid?");
      await t.until(
        async () => (await offer.getByRole("button", { name: "Forkast …" }).count()) === 2,
        "to kopier",
      );
      await offer.getByRole("button", { name: "Forkast …" }).first().click();
      await offer.getByRole("button", { name: "Forkast", exact: true }).click();
      await t.until(
        async () => (await offer.getByRole("button", { name: "Forkast …" }).count()) === 1,
        "én kopi igjen",
      );
      assert.notEqual(await focused(), "body", "fokus falt ut av dialogen");
    });
  });
});
