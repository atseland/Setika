import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("Sannsynlighet", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const panel = () => t.page.getByRole("region", { name: "Sannsynlighet", exact: true });
  const output = () => panel().locator(".probability-value output");
  const field = (name) => panel().getByRole("textbox", { name, exact: true });
  const open = async () => {
    await t.app("Sannsynlighet");
    await output().waitFor();
  };
  const shows = (text) => t.until(async () => (await output().textContent()) === text, `«${text}»`);
  /** Skriv i et felt og bekreft med linjeskift. */
  const enter = async (name, text) => {
    // Et svar som er underveis, kan skrive feltet på nytt mellom utfylling og linjeskift.
    await t.idle();
    await field(name).fill(text);
    await field(name).press("Enter");
    await t.idle();
  };
  /** Valgene i fanen som vises, slik dokumentet har dem. */
  const stored = async () => {
    const p = await t.rpc("probability_settings");
    return p.tabs.find((tab) => tab.letter === p.selected).settings;
  };
  const bar = () => panel().locator(".deloppgavebar");
  /** Velg en bokstav i lista bak en knapp i deloppgavebaren. */
  const letter = async (button, value) => {
    await bar().getByRole("button", { name: button, exact: true }).click();
    await t.page.locator(`.bokstavliste [data-letter="${value}"]`).click();
    await t.idle();
  };
  const box = (name) =>
    panel()
      .locator(".probability-box > div")
      .filter({ has: t.page.locator("dt", { hasText: new RegExp(`^${name}$`) }) })
      .locator("dd");
  /** Fordelingsvelgeren: en knapp som åpner appens meny (T30). */
  const picker = () => panel().locator("#probability-distribution");
  const menu = () => t.page.getByRole("menu", { name: "Fordeling" });
  const choose = async (name) => {
    await t.idle();
    await picker().click();
    await menu().getByRole("menuitemradio", { name, exact: true }).click();
    await t.idle();
  };
  const mode = async (name) => {
    await t.idle();
    await panel().getByRole("button", { name, exact: true }).click();
    await t.idle();
  };
  /** Sannsynligheten motoren gir for de lagrede innstillingene. */
  const computed = async () =>
    (await t.rpc("probability_compute", { settings: await stored() })).result.probability;

  it("gir fordelingene navn på samme form på alle språk", async () => {
    await open();
    const names = {
      nb: [
        "Binomisk fordeling",
        "Hypergeometrisk fordeling",
        "Poissonfordeling",
        "Normalfordeling",
        "Uniform fordeling",
        "Eksponentialfordeling",
        "Students t-fordeling",
        "Kjikvadratfordeling (χ²)",
      ],
      nn: [
        "Binomisk fordeling",
        "Hypergeometrisk fordeling",
        "Poissonfordeling",
        "Normalfordeling",
        "Uniform fordeling",
        "Eksponentialfordeling",
        "Students t-fordeling",
        "Kjikvadratfordeling (χ²)",
      ],
      en: [
        "Binomial distribution",
        "Hypergeometric distribution",
        "Poisson distribution",
        "Normal distribution",
        "Uniform distribution",
        "Exponential distribution",
        "Student's t distribution",
        "Chi-squared distribution (χ²)",
      ],
    };
    for (const [language, expected] of Object.entries(names)) {
      await t.language(language);
      await t.idle();
      // Panelets navn følger språket; velgeren har samme id på alle.
      await t.page.locator("#probability-distribution").click();
      const items = t.page.getByRole("menu").getByRole("menuitemradio");
      assert.deepEqual(
        (await items.allInnerTexts()).map((text) => text.replace("✓", "").trim()),
        expected,
        language,
      );
      await t.page.keyboard.press("Escape");
      await menu().waitFor({ state: "detached" });
    }
  });

  it("fordelingsvelgeren: grupper, valgt fordeling og tastatur (T30)", async () => {
    await open();
    assert.equal(await picker().getAttribute("aria-haspopup"), "menu");
    assert.match(await picker().innerText(), /Binomisk fordeling/);
    // Med tastaturet: Enter åpner, pil ned flytter, Enter velger, og fokus går tilbake til knappen.
    await picker().focus();
    await t.page.keyboard.press("Enter");
    await menu().waitFor();
    assert.equal(await picker().getAttribute("aria-expanded"), "true");
    const discrete = menu().getByRole("group", { name: "Diskret" });
    const continuous = menu().getByRole("group", { name: "Kontinuerlig" });
    assert.equal(await discrete.getByRole("menuitemradio").count(), 3);
    assert.equal(await continuous.getByRole("menuitemradio").count(), 5);
    assert.equal(
      await discrete
        .getByRole("menuitemradio", { name: "Binomisk fordeling" })
        .getAttribute("aria-checked"),
      "true",
    );
    for (let i = 0; i < 3; i++) await t.page.keyboard.press("ArrowDown");
    assert.equal(
      await t.page.evaluate(() => document.activeElement?.textContent.trim()),
      "Normalfordeling",
    );
    await t.page.keyboard.press("Enter");
    await menu().waitFor({ state: "detached" });
    await t.until(async () => (await stored()).distribution === "normal", "normal valgt");
    assert.match(await picker().innerText(), /Normalfordeling/);
    assert.equal(
      await t.page.evaluate(() => document.activeElement?.id),
      "probability-distribution",
    );
    // Esc lukker uten å endre valget.
    await t.page.keyboard.press("Enter");
    await menu().waitFor();
    await t.page.keyboard.press("Escape");
    await menu().waitFor({ state: "detached" });
    assert.equal((await stored()).distribution, "normal");
    assert.equal(await picker().getAttribute("aria-expanded"), "false");
  });

  it("binomisk: P(X ≤ 3) med n = 10 og p = 0.5", async () => {
    await open();
    // Å bare se på panelet endrer ikke dokumentet.
    assert.equal((await t.rpc("document_state")).dirty, false);
    await enter("n", "10");
    await enter("p", "0.5");
    await enter("Øvre grense b", "3");
    await shows("P(X ≤ 3) ≈ 0.172");
    assert.ok(Math.abs((await computed()) - 0.171875) < 1e-12);
    assert.equal(await panel().locator("[data-moment=mean]").textContent(), "5");
    assert.equal(await panel().locator("[data-moment=variance]").textContent(), "2.5");
    // Resultatet leses opp, bare som desimaltall (D340).
    const live = panel().locator("[aria-live=polite]").filter({ hasText: "P(X ≤ 3)" });
    assert.equal(await live.textContent(), "P(X ≤ 3) ≈ 0.172");
    // Grafikkfeltet: tittelen og kommandoen i CAS.
    assert.equal(
      await panel().locator(".probability-top h2").innerText(),
      "Binomisk fordeling, n = 10, p = 0.5",
    );
    assert.equal(
      await panel().locator(".probability-cas code").textContent(),
      "Binomisk(10, 0.5, 3, sann)",
    );

    await mode("P(X ≥ a)");
    await enter("Nedre grense a", "7");
    await shows("P(X ≥ 7) ≈ 0.172");

    await panel().getByRole("button", { name: "Tabell", exact: true }).click();
    const rows = panel().locator("tbody tr");
    await t.until(async () => (await rows.count()) === 11, "tabellen");
    assert.equal(await panel().locator("tbody tr.selected").count(), 4);
    assert.deepEqual(await panel().locator('tr[data-x="3"] td').allTextContents(), [
      "0.117",
      "0.172",
    ]);
  });

  it("normal: P(-1.96 ≤ Z ≤ 1.96) og den inverse", async () => {
    await open();
    await choose("Normalfordeling");
    await mode("P(a ≤ X ≤ b)");
    await enter("Nedre grense a", "-1.96");
    await enter("Øvre grense b", "1.96");
    await shows("P(-1.96 ≤ X ≤ 1.96) ≈ 0.95");
    assert.ok(Math.abs((await computed()) - 0.95) < 1e-4);
    assert.ok(await panel().getByRole("button", { name: "Tabell", exact: true }).isDisabled());

    // Sannsynlighet til grense.
    await mode("P(X ≤ b)");
    await enter("Sannsynlighet", "0.975");
    await t.idle();
    await shows("P(X ≤ 1.959964) ≈ 0.975");
    assert.equal(await field("Øvre grense b").inputValue(), "1.959964");
    await mode("P(a ≤ X ≤ b)");
    await enter("Sannsynlighet", "95 %");
    await shows("P(-1.959964 ≤ X ≤ 1.959964) ≈ 0.95");
    await t.until(async () => (await stored()).a === "-1.959964", "lagrede grenser");

    await enter("Sannsynlighet", "2");
    await panel().getByRole("alert").getByText("Sannsynligheten må være større enn 0").waitFor();
    // Neste endring rydder bort det avviste tallet.
    await mode("P(X ≤ b)");
    await t.until(async () => (await field("Sannsynlighet").inputValue()) !== "2", "feltet");
    await enter("σ", "0");
    await panel().getByRole("alert").getByText("σ må være større enn 0.").waitFor();
    assert.equal(await field("σ").getAttribute("aria-invalid"), "true");
  });

  it("styrer grensene med tastaturet og viser grafen", async () => {
    await open();
    await enter("Øvre grense b", "3");
    await shows("P(X ≤ 3) ≈ 0.172");
    const chart = panel().getByRole("img", { name: "Graf over fordelingen" });
    await chart.focus();
    await t.page.keyboard.press("ArrowRight");
    await shows("P(X ≤ 4) ≈ 0.377");
    await field("Øvre grense b").press("ArrowDown");
    await shows("P(X ≤ 3) ≈ 0.172");
    // Lerretet tegnes i skjermens oppløsning.
    const sizes = await chart.evaluate((c) => [c.width, c.clientWidth, window.devicePixelRatio]);
    assert.ok(sizes[1] > 200);
    assert.equal(sizes[0], Math.round(sizes[1] * sizes[2]));
    const painted = () =>
      chart.evaluate((c) =>
        c
          .getContext("2d")
          .getImageData(0, 0, c.width, c.height)
          .data.some((v) => v !== 0),
      );
    await t.until(painted, "grafen");
    await chart.hover();
    await panel().locator(".probability-readout").getByText("P(X = x) =").waitFor();

    await panel().getByRole("checkbox", { name: "Normaltilnærming", exact: true }).check();
    await panel().locator("[data-moment=approximation]").waitFor();
    await panel().getByRole("checkbox", { name: "Kumulativ", exact: true }).check();
    await t.until(async () => (await stored()).cumulative === true, "valget");
  });

  it("glideren endrer parameteren, og angring følger med", async () => {
    await open();
    await enter("Øvre grense b", "3");
    const slider = panel().getByRole("slider", { name: "Glider for n" });
    assert.equal(await slider.getAttribute("aria-valuetext"), "10");
    await slider.fill("20");
    await shows("P(X ≤ 3) ≈ 0.001");
    assert.equal(await field("n").inputValue(), "20");
    // Skjermleseren får tallet i feltet (#169).
    assert.equal(await slider.getAttribute("aria-valuetext"), "20");
    await panel().locator(".probability-top h2").click();
    await t.page.keyboard.press("Control+z");
    await shows("P(X ≤ 3) ≈ 0.172");
    assert.equal(await field("n").inputValue(), "10");
    assert.equal(await slider.getAttribute("aria-valuetext"), "10");
    // En verdi mellom to steg på glideren.
    await enter("p", "0.123456");
    const p = panel().getByRole("slider", { name: "Glider for p" });
    assert.equal(await p.getAttribute("aria-valuetext"), "0.123456");
  });

  it("lagrer panelet i dokumentet", async () => {
    await open();
    await choose("Poissonfordeling");
    await enter("λ", "3");
    await enter("Øvre grense b", "4");
    await shows("P(X ≤ 4) ≈ 0.815");
    await t.until(async () => (await t.page.title()).includes("•"), "merket for ulagret");
    await t.rpc("test_set_dialog_path", { name: "sannsynlighet.setika" });
    await t.page.keyboard.press("Control+s");
    await t.until(async () => (await t.page.title()) === "sannsynlighet – Setika", "lagringen");

    await t.page.getByRole("button", { name: "Arkiv" }).click();
    await t.page.getByRole("menuitem", { name: "Ny", exact: true }).click();
    // «Ny» går til CAS; sannsynlighetspanelet står med standardverdiene når det åpnes igjen.
    await open();
    await shows("P(X ≤ 7) ≈ 0.945");
    await t.page.keyboard.press("Control+o");
    await shows("P(X ≤ 4) ≈ 0.815");
    assert.equal(await field("λ").inputValue(), "3");
    assert.equal((await t.rpc("document_state")).dirty, false);
  });

  it("hypotesetest: regner mens eleven skriver, uten «Utfør testen» (D346)", async () => {
    await open();
    await panel().getByRole("tab", { name: "Hypotesetest", exact: true }).click();
    assert.equal(await panel().getByRole("button", { name: "Utfør testen" }).count(), 0);
    const p = panel().locator("output[data-result=p]");
    await field("μ₀").fill("50");
    await field("x̄").fill("52");
    await field("s").fill("sqrt(10)");
    await field("n").fill("10");
    await t.until(async () => (await box("t").textContent()) === "2", "teststatistikken");
    assert.equal(await box("Frihetsgrader").textContent(), "9");
    // Referanse: numerisk integrasjon av t-tettheten med 9 frihetsgrader.
    assert.ok(Math.abs(Number(await p.textContent()) - 0.0765528) < 1e-3);
    await panel().getByText("p-verdi ≥ α: H₀ forkastes ikke").waitFor();
    assert.equal(await panel().getByText("konfidensintervall").count(), 0);

    await panel().getByRole("button", { name: "Høyresidig (>)", exact: true }).click();
    await panel().getByText("p-verdi < α: H₀ forkastes").waitFor();
    await t.until(async () => (await stored()).test.alternative === "greater", "lagringen");

    await panel().getByLabel("Test", { exact: true }).selectOption("chiIndependence");
    await field("Krysstabell, én rad per linje").fill("10 20\n20 10");
    await panel().getByText("Det er en sammenheng mellom variablene").waitFor();
    await t.until(async () => (await box("χ²").textContent()) === "≈ 6.667", "χ²");
    assert.equal(await panel().locator(".probability-expected td").count(), 4);
    await t.until(async () => (await stored()).test.kind === "chiIndependence", "lagringen");
  });

  it("hypotesetest: ingen advarsel før noe er fylt ut, i alle testene", async () => {
    await open();
    await panel().getByRole("tab", { name: "Hypotesetest", exact: true }).click();
    const kinds = panel().getByLabel("Test", { exact: true });
    const alert = panel().getByRole("alert");
    const guide = panel().getByText("Fyll ut feltene til venstre.");
    for (const kind of await kinds
      .locator("option")
      .evaluateAll((all) => all.map((o) => o.value))) {
      await kinds.selectOption(kind);
      await t.idle();
      await guide.waitFor();
      assert.equal(await alert.count(), 0, kind);
      assert.equal(await panel().locator('[aria-invalid="true"]').count(), 0, kind);
      // Ett galt felt gir meldingen, og et tømt skjema er uten igjen.
      const first = panel().locator(".probability-fields").locator("input, textarea").first();
      await first.fill("abc");
      await alert.waitFor();
      await first.fill("");
      await alert.waitFor({ state: "detached" });
    }
    await field("α").fill("abc");
    await field("Krysstabell, én rad per linje").fill("10 20\n20 10");
    await alert.waitFor();
  });

  it("hypotesetest i et lavt vindu: feltene presses ikke inn i utregningen (F3)", async () => {
    await t.page.setViewportSize({ width: 1280, height: 720 });
    try {
      await open();
      await panel().getByRole("tab", { name: "Hypotesetest", exact: true }).click();
      const alpha = await field("α").boundingBox();
      const calc = await panel().locator(".probability-calc").boundingBox();
      assert.ok(alpha && calc);
      assert.ok(alpha.y + alpha.height <= calc.y + 0.5, `α ${alpha.y + alpha.height} > ${calc.y}`);
    } finally {
      await t.page.setViewportSize({ width: 1440, height: 900 });
    }
  });

  it("binomisk test: grafen under H₀, boksen og kommandoen (D346)", async () => {
    await open();
    await panel().getByRole("tab", { name: "Hypotesetest", exact: true }).click();
    await panel().getByLabel("Test", { exact: true }).selectOption("binomial");
    await field("p₀").fill("0.3");
    await field("x").fill("12");
    await field("n").fill("25");
    await panel().getByRole("button", { name: "Høyresidig (>)", exact: true }).click();
    await t.until(
      async () => (await panel().locator("output[data-result=p]").textContent()) === "0.044",
      "p-verdien",
    );
    assert.equal(
      await panel().locator(".probability-top h2").innerText(),
      "Binomisk fordeling under H₀, n = 25, p = 0.3",
    );
    assert.equal(await box("H₀").textContent(), "p = 0.3");
    assert.equal(await box("H₁").textContent(), "p > 0.3");
    assert.equal(await box("α").textContent(), "0.05");
    await panel().getByText("p-verdi < α: H₀ forkastes").waitFor();
    assert.equal(
      await panel().locator(".probability-cas code").textContent(),
      "1 - Binomisk(25, 0.3, 11, sann)",
    );
    const chart = panel().getByRole("img", { name: "Graf over fordelingen" });
    await t.until(
      () =>
        chart.evaluate((c) =>
          c
            .getContext("2d")
            .getImageData(0, 0, c.width, c.height)
            .data.some((v) => v !== 0),
        ),
      "grafen",
    );
  });

  it("hver deloppgave har sin egen fane, og sletting kan angres (D346)", async () => {
    await open();
    // Én fane uten bokstav: baren tilbyr bare «Gjør til deloppgave».
    await bar().getByRole("button", { name: "Gjør til deloppgave", exact: true }).waitFor();
    await letter("Gjør til deloppgave", "a");
    await enter("n", "20");
    await letter("Ny deloppgave", "b");
    // Den nye fanen begynner med det a) viste.
    assert.equal(await field("n").inputValue(), "20");
    await enter("n", "30");
    await panel().getByRole("tab", { name: "Hypotesetest", exact: true }).click();
    await panel().getByLabel("Test", { exact: true }).selectOption("binomial");
    await t.until(async () => (await stored()).test.kind === "binomial", "testen i b)");
    await panel().getByRole("tab", { name: "Fordelinger", exact: true }).click();

    const tab = (value) => bar().locator(`[role="tab"][data-letter="${value}"]`);
    await tab("a").click();
    await t.until(async () => (await field("n").inputValue()) === "20", "a) har sine valg");
    assert.notEqual((await stored()).test.kind, "binomial");
    await tab("b").click();
    await t.until(async () => (await field("n").inputValue()) === "30", "b) har sine valg");

    // Bokstavene i bruk er grå i lista bak ▾, og «Slett deloppgaven» står nederst.
    await tab("b").click();
    const list = t.page.locator(".bokstavliste");
    assert.equal(await list.locator('[data-letter="a"]').getAttribute("aria-disabled"), "true");
    await list.getByRole("menuitem", { name: "Slett deloppgaven" }).click();
    await t.idle();
    assert.deepEqual(
      (await t.rpc("probability_settings")).tabs.map((x) => x.letter),
      ["a"],
    );
    assert.equal(await field("n").inputValue(), "20");
    await t.page.locator(".toast-action", { hasText: "Angre" }).click();
    await t.until(
      async () => (await t.rpc("probability_settings")).tabs.length === 2,
      "fanen er tilbake",
    );
    await t.until(async () => (await field("n").inputValue()) === "30", "med valgene");

    // Lagres og åpnes med fanene.
    await t.rpc("test_set_dialog_path", { name: "faner.setika" });
    await t.rpc("save", { saveAs: true });
    await t.rpc("new_document", {});
    await t.rpc("open", {});
    await t.until(
      async () =>
        JSON.stringify((await t.rpc("probability_settings")).tabs.map((x) => x.letter)) ===
        '["a","b"]',
      "fanene i fila",
    );
  });

  /** Hold igjen motorens utregninger i panelet (`probability_compute`) til `release` kalles. */
  async function holdComputing(command = "probability_compute") {
    let release;
    const gate = new Promise((done) => (release = done));
    await t.page.route("**/rpc", async (route) => {
      if (JSON.parse(route.request().postData()).command === command) await gate;
      await route.continue();
    });
    return async () => {
      release();
      await t.page.unrouteAll({ behavior: "wait" });
      await t.idle();
    };
  }
  const tab = (value) => bar().locator(`[role="tab"][data-letter="${value}"]`);
  /** To faner: a) med n = 10 og b) med n = 30, b) vises. */
  const twoTabs = async () => {
    await open();
    await letter("Gjør til deloppgave", "a");
    await enter("Øvre grense b", "3");
    await letter("Ny deloppgave", "b");
    await enter("n", "30");
    await t.until(async () => (await box("E\\(X\\)").textContent()) === "15", "b) er regnet ut");
  };

  it("bildet viser fanen som vises, også når svaret er underveis (R3)", async () => {
    await twoTabs();
    const insert = panel().getByRole("button", { name: "Sett inn i besvarelsen", exact: true });
    const done = await holdComputing();
    await tab("a").click();
    // Svaret for a) er ikke kommet: det gamle for b) kan ikke settes inn.
    // Grensesnittet blir ikke ledig mens svaret holdes igjen, så siden spørres direkte.
    await t.page.waitForFunction(
      () => document.querySelector(".probability-insert")?.disabled === true,
      null,
      { timeout: 5000 },
    );
    await done();
    await insert.click();
    await t.idle();
    const view = (await t.rpc("delivery_view")).tasks[0];
    const alt = view.sections.find((x) => x.letter === "a").images[0].alt;
    assert.match(alt, /n = 10/);
    assert.match(alt, /E\(X\) = 5/);
  });

  it("grensene fra en sannsynlighet havner i fanen utregningen startet i (R4)", async () => {
    await twoTabs();
    await tab("a").click();
    await t.until(async () => (await field("n").inputValue()) === "10", "a) vises");
    const before = await t.rpc("probability_settings");
    const b = before.tabs.find((x) => x.letter === "b").settings;
    const done = await holdComputing();
    await field("Sannsynlighet").fill("0.5");
    // Feltet mister fokus når b) velges, og utregningen starter i a).
    await tab("b").click();
    await done();
    const after = await t.rpc("probability_settings");
    assert.deepEqual(after.tabs.find((x) => x.letter === "b").settings, b, "b) er urørt");
    const a = after.tabs.find((x) => x.letter === "a").settings;
    assert.notEqual(a.b, "3", "a) fikk grensen som gir 0.5");
  });

  it("et steg med piltasten havner i fanen det ble tatt i (K1)", async () => {
    await open();
    await letter("Gjør til deloppgave", "a");
    await enter("Øvre grense b", "3");
    // b) er en kopi av a), så bare fanen skiller dem.
    await letter("Ny deloppgave", "b");
    await tab("a").click();
    await t.until(async () => (await field("Øvre grense b").inputValue()) === "3", "a) vises");
    const done = await holdComputing("probability_nudge");
    await field("Øvre grense b").press("ArrowUp");
    await tab("b").click();
    await done();
    const after = (await t.rpc("probability_settings")).tabs;
    assert.equal(after.find((x) => x.letter === "b").settings.b, "3", "b) er urørt");
    assert.equal(after.find((x) => x.letter === "a").settings.b, "4", "a) fikk steget");
  });

  it("fordelingene virker som kommandoer i CAS-raden", async () => {
    // Et rent tall uten navn blir et svar i raden, ikke et objekt (én flate, orkestratorens valg).
    const row = await t.casType("Binomial(10, 0.5, 3, true)");
    assert.equal(await t.casAnswer(row), "0.172");
    assert.deepEqual(await t.objects(), [], "et rent tall er ikke et objekt");
    await t.type("q = InversNormal(0, 1, 0.975)");
    await t.type("f(x) = Normal(0, 1, x, false)");
    const all = await t.objects();
    assert.deepEqual(
      all.map((o) => o.kind),
      ["number", "function"],
    );
    assert.equal(all[0].decimalValue.text, "1.96");
    const norwegian = await t.rpc("cas_eval", {
      row: 1,
      text: "Binomisk(10, 0.5, 3, sann)",
      mode: "exact",
    });
    assert.equal(norwegian.row.output.text, "0.172");
  });
});
