// Brukerhjelpen (D356, docs/hjelp.md): panelet ved siden av arbeidet, veiledningen, lenkene mellom
// sidene, «Les mer i hjelpen» fra kommandohjelpen, eksamensmodus, og i webappen eksamensprofilen og
// at panelet virker etter at nettet er borte.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { EXAM_SKIP } from "./exam-off.mjs";
import { BROWSER, start, WEB } from "./harness.mjs";

let t;

describe("Brukerhjelpen", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const panel = () => t.page.getByRole("complementary", { name: "Brukerhjelp" });
  const openPanel = async () => {
    await t.menu("Brukerhjelp");
    await panel().waitFor();
  };

  it("åpner veiledningen i et panel som står åpent mens eleven skriver i CAS", async () => {
    await openPanel();
    await panel().getByRole("heading", { name: "Veiledninger" }).waitFor();
    await panel().getByRole("button", { name: "Løs en andregradslikning i CAS" }).click();
    const title = panel().getByRole("heading", { name: "Løs en andregradslikning i CAS" });
    await title.waitFor();
    // Fokus flyttes til tittelen på den nye siden, i bildet etter at siden er tegnet.
    await t.until(() => title.evaluate((h) => h === document.activeElement), "fokus på tittelen");
    // Inndata og svar står hver for seg; svaret er MathML fra motoren.
    const first = panel().locator(".hjelp-rad").first();
    assert.equal(await first.locator(".hjelp-inndata code").innerText(), "Løs(x^2 - 5x + 6 = 0)");
    assert.equal(await first.locator(".hjelp-svar math").count(), 1);
    assert.equal(await t.page.getByRole("dialog").count(), 0, "panelet er ingen dialog");
    // Arbeidsflaten tar imot inndata mens panelet står åpent.
    await t.casType("Løs(x^2 - 5x + 6 = 0)");
    await t.page.locator('[data-cas-row="1"] math').first().waitFor();
    assert.equal(await panel().isVisible(), true);
    // Lenken til kommandooppslaget åpner det i samme panel.
    await panel().getByRole("link", { name: "kommandooppslaget for Løs" }).click();
    await panel().getByRole("heading", { name: "Løs", exact: true }).waitFor();
    await panel().getByRole("heading", { name: "Begrensninger" }).waitFor();
    // Seksjonene kommer fra hjelp/kommandoer/los.md; lenkene der åpner andre oppslag i panelet.
    await panel().getByRole("heading", { name: "Se også" }).waitFor();
    await panel().getByRole("link", { name: "Nullpunkt" }).click();
    await panel().getByRole("heading", { name: "Nullpunkt", exact: true }).waitFor();
    // Et eksempel som bygger på en annen rad, viser den raden før inndataene.
    const setup = panel().locator(".hjelp-rad").first();
    assert.equal(await setup.locator("p").first().innerText(), "Lager først: f(x) = x^2 - 4");
    assert.equal(await setup.locator(".hjelp-inndata code").innerText(), "Nullpunkt(f)");
    // Tilbake til innholdslista, og lukk.
    await panel().getByRole("button", { name: "Tilbake til Innhold" }).click();
    await panel().getByRole("heading", { name: "Kommandooppslag" }).waitFor();
    await panel().getByRole("button", { name: "Lukk brukerhjelpen" }).click();
    await panel().waitFor({ state: "detached" });
  });

  it("står under arbeidsflaten i full bredde i et smalt vindu", async () => {
    await t.page.setViewportSize({ width: 700, height: 800 });
    await openPanel();
    const box = await panel().boundingBox();
    assert.ok(box && box.width >= 690, `panelet er ${box?.width} px bredt`);
    console.log(
      JSON.stringify(
        await t.page.evaluate(() =>
          [...document.querySelector(".body").children].map((e) => [
            e.className,
            Math.round(e.getBoundingClientRect().y),
            Math.round(e.getBoundingClientRect().height),
            Math.round(e.getBoundingClientRect().width),
          ]),
        ),
      ),
    );
    // Panelet står under arbeidsflaten, som beholder hele bredden, og rulles inn når det åpnes.
    const work = await t.page.locator(".body > .content").boundingBox();
    assert.ok(work && work.width >= 690, `arbeidsflaten er ${work?.width} px bred`);
    assert.ok(box.y >= work.y + work.height - 1, "panelet står under arbeidsflaten");
    await t.until(
      async () => Math.abs((await panel().boundingBox())?.y ?? 999) < 2,
      "panelet rullet inn øverst i vinduet",
    );
    assert.ok(
      (await t.page.evaluate(() => document.documentElement.scrollWidth)) <= 700,
      "siden ruller ikke sidelengs",
    );
    await panel().getByRole("button", { name: "Løs en andregradslikning i CAS" }).click();
    await panel().locator(".hjelp-rad math").first().waitFor();
  });

  it("går fra kommandohjelpen til oppslaget med «Les mer i hjelpen»", async () => {
    await t.casOpen();
    await t.page.keyboard.press("F1");
    const help = t.page.getByRole("dialog", { name: "Kommandohjelp" });
    await help.waitFor();
    await help.getByRole("searchbox").fill("Løs");
    await help.getByRole("button", { name: "Løs", exact: true }).click();
    await help.getByRole("button", { name: "Les mer i hjelpen" }).click();
    await help.waitFor({ state: "detached" });
    await panel().getByRole("heading", { name: "Løs", exact: true }).waitFor();
    await panel().getByRole("heading", { name: "Svaret" }).waitFor();
    // Eksemplene har svaret fra motoren.
    const answers = panel().locator(".hjelp-rad .hjelp-svar");
    assert.equal(await answers.count(), 3);
    assert.match(await answers.nth(2).innerText(), /≈/);
    await panel().getByRole("button", { name: "Lukk brukerhjelpen" }).click();
  });

  // #56: søket i kommandohjelpen viser sidene i brukerhjelpen som har ordet, som lenker under
  // kommandotreffene. Lenkeknappene nås med Tab og åpner siden i panelet. WebKit på macOS tar bare
  // tekstfelt med Tab; Alt+Tab går innom knappene (som i a11y.test.mjs).
  it("viser «Se også» med sidene i brukerhjelpen, og lenken åpner siden med tastaturet", async () => {
    await t.casOpen();
    await t.page.keyboard.press("F1");
    const help = t.page.getByRole("dialog", { name: "Kommandohjelp" });
    await help.waitFor();
    const seeAlso = help.getByRole("list", { name: "Se også i brukerhjelpen" });
    await help.getByRole("searchbox").fill("enhet");
    await seeAlso.getByRole("button", { name: "Mente du … med *?" }).waitFor();
    await help.getByRole("searchbox").fill("diagram");
    const link = seeAlso.getByRole("button", { name: "Lag et diagram i regnearket" });
    await link.waitFor();
    // #139: treffene i «Se også» teller, og dialogen sier ikke at ingenting passer.
    const text = await help.innerText();
    assert.doesNotMatch(text, /\b0 treff|Ingen kommandoer passer/);
    assert.match(text, /[1-9]\d* treff/);
    assert.equal(await seeAlso.getAttribute("lang"), "nb");
    // Et engelsk alias gir ikke kommandotreff på en bokstavfølge («søyle» i StationaryInflection).
    await help.getByRole("searchbox").fill("søyle");
    await seeAlso.getByRole("button", { name: "Lag et diagram i regnearket" }).waitFor();
    const commands = help.getByRole("list", { name: "Kommandoer" });
    assert.equal(await commands.getByRole("button", { name: "Terrassepunkt" }).count(), 0);
    // Uten treff noe sted sier dialogen det.
    await help.getByRole("searchbox").fill("spredning");
    await help.getByText("Ingen kommandoer passer til søket.").waitFor();
    assert.match(await help.innerText(), /\b0 treff/);
    assert.equal(await seeAlso.count(), 0);
    await help.getByRole("searchbox").fill("diagram");
    await link.waitFor();
    // Uten kommandotreff går pil ned fra søkefeltet til den første lenken.
    await help.getByRole("searchbox").focus();
    await t.page.keyboard.press("ArrowDown");
    assert.ok(await link.evaluate((a) => a === document.activeElement), "pil ned når lenken");
    // Fra søkefeltet med Tab til lenken, så Enter.
    await help.getByRole("searchbox").focus();
    for (let i = 0; i < 20 && !(await link.evaluate((a) => a === document.activeElement)); i++)
      await t.page.keyboard.press(BROWSER === "webkit" ? "Alt+Tab" : "Tab");
    assert.ok(await link.evaluate((a) => a === document.activeElement), "lenken nås med Tab");
    await t.page.keyboard.press("Enter");
    await help.waitFor({ state: "detached" });
    await panel().getByRole("heading", { name: "Lag et diagram i regnearket" }).waitFor();
    await panel().getByRole("button", { name: "Lukk brukerhjelpen" }).click();
  });

  it("Escape i panelet lukker panelet og lar verktøyet stå; i arbeidsflaten avbryter den verktøyet", async () => {
    await t.show("Verktøy");
    await t.tool("Linjestykke");
    // Et annet verktøy enn «Flytt» er valgt.
    const move = (pressed) => t.page.getByRole("button", { name: "Flytt", exact: true, pressed });
    await move(false).waitFor();
    // Fokus i panelet: Escape lukker det, gir fokus tilbake, og når ikke snarveiene.
    await openPanel();
    assert.equal(await panel().evaluate((p) => p.contains(document.activeElement)), true);
    await t.page.keyboard.press("Escape");
    await panel().waitFor({ state: "detached" });
    assert.equal(await panel().count(), 0);
    assert.equal(await move(false).count(), 1, "verktøyet står fortsatt");
    assert.equal(
      await t.page.evaluate(() => document.activeElement?.closest(".hjelp-panel") ?? null),
      null,
      "fokus er ute av panelet",
    );
    // Fokus i arbeidsflaten: Escape avbryter verktøyet som før, og panelet står.
    await openPanel();
    await t.page.evaluate(() => /** @type {HTMLElement} */ (document.activeElement).blur());
    await t.page.keyboard.press("Escape");
    await move(true).waitFor();
    assert.equal(await panel().isVisible(), true);
  });

  it("lar ingen lenke i panelet navigere bort fra appen", async () => {
    await openPanel();
    await panel().getByRole("heading", { name: "Veiledninger" }).waitFor();
    const before = t.page.url();
    // Bygget avviser lenker ut av hjelpen; panelet stopper dem likevel, også en ukjent adresse.
    for (const href of ["https://example.com/", "annen-side.html", "#hjelp/side/%E0%A4%A"]) {
      await panel()
        .locator(".hjelp-innhold")
        .evaluate((body, href) => {
          const link = Object.assign(document.createElement("a"), { href, textContent: "prøve" });
          body.prepend(link);
        }, href);
      await panel().getByRole("link", { name: "prøve" }).click();
      await panel()
        .getByRole("link", { name: "prøve" })
        .evaluate((a) => a.remove());
      assert.equal(t.page.url(), before, href);
    }
    assert.equal(await panel().isVisible(), true);
  });

  it("prøver igjen når lastingen feilet, også med en ny adresse", async () => {
    // Lastingen feiler (som uten nett), både bakgrunnslastingen og når panelet åpnes.
    let stoppedCalls = 0;
    const blocked = (route) => {
      stoppedCalls += 1;
      return route.abort("internetdisconnected");
    };
    await t.page.route(/_virtual_hjelp/, blocked);
    await t.reload();
    await openPanel();
    await panel().getByText("Hjelpen kunne ikke lastes.").waitFor();
    await panel().getByRole("button", { name: "Lukk brukerhjelpen" }).click();
    await panel().waitFor({ state: "detached" });
    // Nettet er tilbake: neste gang panelet åpnes, lastes hjelpen.
    await t.page.unroute(/_virtual_hjelp/, blocked);
    // Det nye forsøket går til en ny adresse (`?forsok=n`), som nettleseren ikke har husket.
    const loaded = t.page.waitForResponse(
      (r) => /_virtual_hjelp.*[?&]forsok=\d+/.test(r.url()) && r.ok(),
    );
    await openPanel();
    await loaded;
    await panel().getByRole("heading", { name: "Veiledninger" }).waitFor();
    assert.equal(await panel().getByText("Hjelpen kunne ikke lastes.").count(), 0);
    assert.ok(stoppedCalls > 0, "lastingen feilet først");
    // Meldingene i konsollen om forsøkene som ble stoppet. Chromium melder dem; WebKit melder
    // ingenting for et stoppet modulkall (#134).
    const stopped = (e) =>
      /ERR_INTERNET_DISCONNECTED|dynamically imported module|_virtual_hjelp/.test(e);
    t.errors.splice(0, t.errors.length, ...t.errors.filter((e) => !stopped(e)));
  });

  it("virker i eksamensmodus", { skip: EXAM_SKIP }, async () => {
    await t.rpc("exam_start", { blockPaste: true, candidate: "1001", utcOffsetMinutes: 0 });
    await t.reload();
    await t.page.locator(".exam-banner").waitFor();
    await openPanel();
    await panel().getByRole("button", { name: "Ukjent kommando" }).click();
    await panel().getByText("Ukjent kommando «Lsø».").waitFor();
    await t.rpc("exam_end");
  });
});

describe("Brukerhjelpen i webappen", { skip: !WEB && "bare i webmodus (E2E_WEB=1)" }, () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  afterEach(() => assert.deepEqual(t.errors, [], "feil i konsollen"));

  it("virker i eksamensprofilen og etter at nettet er borte", async () => {
    const page = t.page;
    // Hjelpen lastes like etter oppstart; deretter trengs ikke nettet. Matematikkskriftene lastes
    // ved første formel (her en CAS-rad) før nettet forsvinner. Pyodide varmes opp i bakgrunnen og
    // er ikke en del av hjelpen; de forespørslene telles for seg.
    const ready = page.waitForResponse((r) => r.url().includes("_virtual_hjelp"), {
      timeout: 30_000,
    });
    const failed = [];
    page.on("requestfailed", (r) => failed.push(r.url()));
    await page.goto(`${t.url.replace(/\/?$/, "/")}?profil=matematikk`);
    const ask = page.getByRole("dialog", { name: "Kandidatnummer", exact: true });
    await ask.getByRole("textbox", { name: "Kandidatnummer" }).fill("1234");
    await ask.getByRole("button", { name: "Fortsett" }).click();
    await ask.waitFor({ state: "hidden" });
    await page.getByRole("region", { name: "Eksamensprofil" }).waitFor();
    await t.casType("Løs(x^2 = 9)");
    await page.locator('[data-cas-row="1"] math').first().waitFor();
    await ready;
    await page.evaluate(() => document.fonts.ready);
    failed.length = 0;
    await t.context.setOffline(true);
    try {
      await page.getByRole("button", { name: /^(Arkiv|File):/ }).click();
      await page.getByRole("menuitem", { name: "Brukerhjelp", exact: true }).click();
      const panel = page.getByRole("complementary", { name: "Brukerhjelp" });
      await panel.getByRole("button", { name: "Løs en andregradslikning i CAS" }).click();
      await panel.getByRole("heading", { name: "Når likningen har én løsning" }).waitFor();
    } finally {
      await t.context.setOffline(false);
    }
    const python = failed.filter((url) => new URL(url).pathname.startsWith("/pyodide/"));
    assert.deepEqual(
      failed.filter((url) => !python.includes(url)),
      [],
      "bare Pyodide trenger nettet",
    );
    // Meldingene i konsollen om Pyodide-filene som ikke kom.
    const offline = (e) => e.includes("ERR_INTERNET_DISCONNECTED");
    assert.equal(t.errors.filter(offline).length, python.length);
    t.errors.splice(0, t.errors.length, ...t.errors.filter((e) => !offline(e)));
  });
});
