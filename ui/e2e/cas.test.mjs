import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { BROWSER, CLICK_ERROR, start, VIEWPORT } from "./harness.mjs";

let t;

describe("CAS og kalkulator i nettleseren", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  // Hjelperne for CAS-flaten ligger i harness.mjs (t.cas*).
  const rows = () => t.casRows();
  const outputs = async () => (await rows()).map((r) => r.output?.text);
  const field = (row) => t.casField(row);
  const line = (row) => t.casLine(row);
  /** Hjelpeknappene over inntastingen (Løs, Faktoriser, Integral, «Flere»); de virker på teksten i feltet. */
  const mode = (name) =>
    t.page
      .getByRole("group", { name: "Hjelpeknapper for inntastingen", exact: true })
      .getByRole("button", { name, exact: true });
  /** Et valg under «Flere» ved inntastingen. */
  const more = async (name) => {
    await (await t.composerMore()).getByRole("menuitem", { name, exact: true }).click();
  };
  const expect = (wanted, what) =>
    t.until(async () => JSON.stringify(await outputs()) === JSON.stringify(wanted), what);
  const focused = () => t.page.evaluate(() => document.activeElement?.getAttribute("aria-label"));

  /** Skriv i en CAS-rad og trykk en tast. */
  const enter = (row, text, key = "Enter") => t.casEnter(row, text, key);
  /**
   * WebKit gir pekeren i hele piksler, så et klikk kan havne `CLICK_ERROR` fra målet (origo ligger
   * på en halv piksel). Der flyttes punktene verktøyet laget, til målet, så svarene er eksakte (#177).
   * Chromium treffer målet og lar dem stå.
   */
  const onTarget = async (points) => {
    if (BROWSER !== "webkit") return;
    for (const [name, x, y] of points) {
      const [px, py] = (await t.drawn(name)).find((i) => i.type === "point").pos;
      assert.ok(Math.hypot(px - x, py - y) < CLICK_ERROR, `${name} = (${px}, ${py})`);
      await t.rpc("move_point", { id: (await t.named(name)).id, x, y, unitsPerPx: 0.02 });
    }
    await t.idle();
  };

  for (const space of [false, true]) {
    const surface = space ? "3D" : "2D";
    it(`matrise flytter punkt og vektor i ${surface} ved redigering`, async () => {
      await t.app(surface);
      const a = space ? "A:=[[0,-1,0],[1,0,0],[0,0,1]]" : "A:=[[0,-1],[1,0]]";
      const p = space ? "P:=(2,3,4)" : "P:=(2,3)";
      for (const [i, input] of [
        a,
        p,
        "Q:=A*P",
        "v:=Vektor(P)",
        "w:=A*v",
        "Element(A;1,2)",
      ].entries()) {
        await enter(i + 1, input);
      }
      const check = async (point, entry) => {
        const vector = "[" + point.slice(1, -1) + "]";
        await t.until(async () => {
          const out = await outputs();
          return out[2] === "Q = " + point && out[4] === "w = " + vector && out[5] === entry;
        }, "svar på matriseprodukt og element");
        const objects = await t.objects();
        assert.equal(objects.find((o) => o.name === "Q")?.kind, space ? "point3" : "point");
        assert.equal(objects.find((o) => o.name === "w")?.kind, space ? "vector3" : "vector");
      };
      await check(space ? "(-3, 2, 4)" : "(-3, 2)", "-1");
      await enter(1, space ? "A:=[[1,0,0],[0,1,0],[0,0,1]]" : "A:=[[1,0],[0,1]]");
      await check(space ? "(2, 3, 4)" : "(2, 3)", "0");
    });
  }

  it("viser konvergensvilkåret for en rekke med ukjent kvotient", async () => {
    await t.app("2D");
    await enter(1, "Rekke(r^k; k,0,∞)");
    await expect(["-1/(r - 1) når |r| < 1"], "symbolsk sum");
    await line(1).locator("output math").first().waitFor();
  });

  it("regner ut CAS-rader, og $1 følger raden over", async () => {
    await t.app("2D");
    await enter(1, "1/3 + 1/4");
    await expect(["7/12"], "rad 1");
    await t.until(async () => (await focused()) === "CAS-inntasting for rad 2", "neste rad");
    await enter(2, "12$1");
    await expect(["7/12", "7"], "referansen");
    await line(2).locator("output math").first().waitFor();

    // Rad 1 redigeres, og rad 2 regnes ut på nytt.
    await enter(1, "√8");
    await expect(["2*sqrt(2)", "24*sqrt(2)"], "at rad 2 følger");

    // Tastaturet: piltaster bytter rad, Ctrl+Enter gir desimaltall, Alt+Enter beholder.
    await field(3).focus();
    // Den lagrede raden blir et mattefelt når den får fokus; fokus står der når feltet er laget.
    await field(3).press("ArrowUp");
    await t.until(async () => (await focused()) === "CAS-inntasting for rad 2", "rad 2");
    await field(2).press("ArrowDown");
    await t.until(async () => (await focused()) === "CAS-inntasting for rad 3", "rad 3");
    await enter(3, "1/4", "Control+Enter");
    await expect(["2*sqrt(2)", "24*sqrt(2)", "0.25"], "desimaltallet");
    await enter(4, "2 + 2", "Alt+Enter");
    await expect(["2*sqrt(2)", "24*sqrt(2)", "0.25", "2 + 2"], "uregnet inntasting");

    // Radnummeret setter inn en referanse i den tomme raden.
    await t.page.getByRole("button", { name: "Sett inn $3" }).click();
    assert.equal(await field(5).inputValue(), "$3");

    await t.page.getByRole("button", { name: "Angre" }).click();
    await expect(["2*sqrt(2)", "24*sqrt(2)", "0.25"], "angringen");
  });

  it("merker raden «Definisjon» eller «Likning», uten forklaringstekst under svaret", async () => {
    await t.app("2D");
    const tag = (row) => line(row).locator(".cas-tag");
    await enter(1, "f(x) := 2x + 1");
    await tag(1).waitFor();
    assert.equal(await tag(1).innerText(), "Definisjon");
    await enter(2, "2x + 1 = 7");
    await tag(2).waitFor();
    assert.equal(await tag(2).innerText(), "Likning");
    await enter(3, "f(2)");
    await line(3).locator("output").waitFor();
    assert.equal(await tag(3).count(), 0, "et uttrykk får ingen lapp");
  });

  it("spør «Mente du:» for et nytt navn, og husker valget gjennom lagring", async () => {
    await t.app("2D");
    const ask = (row) => line(row).getByRole("group", { name: "Mente du:" });
    await enter(1, "a = 3");
    await enter(2, "a + 1");
    // a er definert i rad 1: ingen spørsmål, raden er nektet med lenke til rad 1 og en knapp som
    // sjekker i stedet (R-a, Q10, brukerens valg 2026-12-09; Q13, brukerens valg 2026-12-09).
    await enter(3, "a = 5");
    await line(3)
      .getByText(/^a er definert i rad 1\./)
      .waitFor();
    await line(3).getByRole("button", { name: "Gå til rad 1" }).waitFor();
    assert.equal(await ask(3).count(), 0, "ingen valg når navnet er definert over");
    assert.equal(await line(3).locator("output").count(), 0, "den nektede raden gir ikke svar");
    await expect(["a = 3", "4", undefined], "den nektede raden endrer ikke a");
    await line(3).getByRole("button", { name: "Sjekk i stedet om a = 5", exact: true }).click();
    await line(3).locator("output").getByText("usann").first().waitFor();
    await expect(["a = 3", "4", "false"], "sjekken svarer usann og endrer ikke a");
    assert.equal((await rows())[2].input, "a == 5");
    // Q11 (brukerens valg 2026-12-09): `a = 3` med nytt a spør også. Til eleven har valgt, regnes
    // raden som definisjon (Q12), så radene under har a.
    await ask(1).waitFor();
    assert.equal((await line(1).locator(".cas-tag").innerText()).trim(), "Uklart");
    assert.equal((await rows())[0].interpretation?.reading, "ask");
    await ask(1).getByRole("button", { name: "Definer a = 3", exact: true }).click();
    await t.until(
      async () => (await rows())[0].interpretation?.reading === "definition",
      "a er definert",
    );
    assert.equal(await ask(1).count(), 0, "spørsmålet er besvart");
    await expect(["a = 3", "4", "false"], "valget endrer ikke svarene");

    // D367: x, y og z er koordinater og spør aldri; et nytt navn med et tall gjør det.
    await enter(4, "b = 5");
    await ask(4).waitFor();
    assert.equal((await line(4).locator(".cas-tag").innerText()).trim(), "Uklart");
    assert.equal(await line(4).getByText("usann").count(), 0, "uklar rad viser ikke «usann»");
    await ask(4).getByRole("button", { name: "Likning i b", exact: true }).click();
    await t.until(async () => (await rows())[3].interpretation?.reading === "equation", "likning");
    await line(4)
      .getByRole("button", { name: /^Likning/ })
      .click();
    await t.page.getByRole("menuitemradio", { name: "Definisjon", exact: true }).click();
    await t.until(async () => (await rows())[3].interpretation?.reading === "definition", "valget");
    assert.equal(await ask(4).count(), 0, "spørsmålet er besvart");
    assert.equal((await rows())[3].input, "b = 5", "inntastingen er uendret");
    await enter(5, "b + 1");
    await t.until(async () => (await outputs())[4] === "6", "b er definert");

    await t.rpc("test_set_dialog_path", { name: "tolkning.setika" });
    await t.rpc("save", { saveAs: true });
    await t.rpc("new_document", {});
    await t.rpc("open", {});
    await t.until(async () => (await rows()).length === 5, "filen er åpnet");
    assert.equal((await rows())[3].interpretation?.reading, "definition");
    assert.deepEqual((await outputs()).slice(3), ["b = 5", "6"]);
  });

  // Q13 (2026-12-09): `==` skrevet for hånd er sjekken; `=` på en lukket likning er nektet.
  it("beholder ny tekst mens Sjekk i stedet venter", async () => {
    await t.app("2D");
    await enter(1, "a = 3");
    await enter(2, "a = 5");
    // Hold bare svaret tilbake. Motoren mottar samme kall som ved et vanlig klikk.
    await t.page.evaluate(() => {
      const send = window.fetch;
      window.fetch = async (url, options) => {
        const response = await send(url, options);
        if (url === "/rpc" && JSON.parse(options.body).command === "cas_check") {
          window.fetch = send;
          await new Promise((resolve) => {
            window.releaseCasCheck = resolve;
          });
        }
        return response;
      };
    });
    await line(2)
      .getByRole("button", { name: /Sjekk i stedet/ })
      .click();
    await t.page.waitForFunction(() => !!window.releaseCasCheck);
    try {
      await field(2).fill("a + 9");
    } finally {
      await t.page.evaluate(() => {
        window.releaseCasCheck();
        delete window.releaseCasCheck;
      });
    }
    await t.idle();
    assert.equal((await rows())[1].input, "a == 5");
    assert.equal(await field(2).inputValue(), "a + 9");
  });

  // Med synlige rullefelt (Windows) fikk brøken et lite loddrett felt: matematikken er 1 px høyere enn raden.
  it("lar ikke inntastingen i en rad rulle loddrett", async () => {
    await enter(1, "2/3");
    const shown = line(1).locator(".cas-input-vist");
    await shown.locator("math").waitFor();
    assert.equal(await shown.evaluate((e) => getComputedStyle(e).overflowY), "hidden");
  });

  it("== svarer sann eller usann, og = på en lukket likning nektes med «Sjekk i stedet»", async () => {
    await t.app("2D");
    await enter(1, "a := 5");
    await enter(2, "a == 3");
    await line(2).locator("output").getByText("usann").first().waitFor();
    assert.equal((await rows())[1].inputDisplay, "a ≟ 3");
    await line(2).locator(".cas-input-vist math").waitFor();
    assert.equal(
      await line(2).locator(".cas-tag").count(),
      0,
      "en avgjort sjekk har ikke lappen «Likning»",
    );
    await enter(3, "1/3 + 1/4 = 7/12");
    await line(3)
      .getByText(/^= definerer et navn eller løser en likning/)
      .waitFor();
    assert.equal(await line(3).locator("output").count(), 0, "den nektede raden gir ikke svar");
    await line(3)
      .getByRole("button", { name: "Sjekk i stedet om 1/3 + 1/4 = 7/12", exact: true })
      .click();
    await line(3).locator("output").getByText("sann").first().waitFor();
    assert.equal((await rows())[2].input, "1/3 + 1/4 == 7/12");
    assert.equal((await rows())[2].boolean, true);
    // Ett angresteg gir den nektede raden tilbake.
    await t.rpc("undo");
    await t.until(async () => (await rows())[2].input === "1/3 + 1/4 = 7/12", "angret");
  });

  it("lappen byttes mellom definisjon og likning, og kan nås med tastatur", async () => {
    await t.app("2D");
    await enter(1, "a = 3");
    await enter(2, "a + 1");
    // Raden spør først (Q11); eleven velger Definer, og lappen kan så byttes.
    await line(1)
      .getByRole("group", { name: "Mente du:" })
      .getByRole("button", { name: "Definer a = 3", exact: true })
      .click();
    await expect(["a = 3", "4"], "før byttet");
    const tag = line(1).getByRole("button", { name: /^Definisjon/ });
    assert.equal(await tag.getAttribute("aria-haspopup"), "menu");
    const box = await tag.boundingBox();
    assert.ok(box.width >= 24 && box.height >= 24, "trykkflate på minst 24 × 24");
    await tag.focus();
    await t.page.keyboard.press("Enter");
    await t.page.getByRole("menu", { name: "Hvordan raden leses" }).waitFor();
    await t.page.getByRole("menuitemradio", { name: "Likning", exact: true }).click();
    await t.until(async () => (await rows())[0].interpretation?.reading === "equation", "byttet");
    assert.equal((await line(1).locator(".cas-tag").innerText()).trim(), "Likning");
    await expect(["a == 3", "a + 1"], "a er ikke lenger definert");
    await line(1)
      .getByRole("button", { name: /^Likning/ })
      .click();
    await t.page.getByRole("menuitemradio", { name: "Definisjon", exact: true }).click();
    await expect(["a = 3", "4"], "tilbake til definisjon");
  });

  it("husker definisjoner, løser andregradslikningen og substituerer", async () => {
    await t.app("2D");
    await enter(1, "a := 5");
    await expect(["a = 5"], "definisjonen");
    await field(2).fill("x^2 - a x + 6 = 0");
    await mode("Løs").click();
    await expect(["a = 5", "x = 2 ∨ x = 3"], "løsningene");
    await line(2).locator("output math").first().waitFor();
    await enter(1, "a := 7");
    await expect(["a = 7", "x = 1 ∨ x = 6"], "at løsningene følger a");

    await enter(3, "x^2 + 1");
    // Et uttrykk uten navn er ingen funksjon og får ikke navn (D344 K1).
    await expect(["a = 7", "x = 1 ∨ x = 6", "x^2 + 1"], "uttrykket");
    // Bytt virker på teksten i inntastingen (rad 4) og gir en ny rad.
    await field(4).fill("x^2 + 1");
    await more("Bytt");
    const dialog = t.page.getByRole("dialog", { name: "Bytt" });
    await dialog.getByRole("textbox", { name: "Verdi" }).fill("3");
    await dialog.getByRole("textbox", { name: "Verdi" }).press("Enter");
    await expect(["a = 7", "x = 1 ∨ x = 6", "x^2 + 1", "10"], "innsettingen");

    await enter(5, "x^x");
    // Svaret flytter markøren til rad 6; først da flyttes den tilbake.
    await t.until(async () => (await focused()) === "CAS-inntasting for rad 6", "rad 6");
    await field(5).focus();
    // Integral i verktøylinja fører svaret på rad 5 videre i en ny rad.
    await t.page
      .locator(".verktoyhode")
      .getByRole("button", { name: "Flere varianter for Kalkulus", exact: true })
      .click();
    await t.page.getByRole("menuitem", { name: "Integral", exact: true }).click();
    await line(6)
      .getByText(/antiderivert/)
      .waitFor();
  });

  it("øyet på en rad med navn som mangler, sier hva som mangler, og lager glidere bare når knappen trykkes", async () => {
    await t.app("2D");
    await enter(1, "q(x) := a x^2 + b");
    await expect(["q(x) = a*x^2 + b"], "definisjonen");
    await line(1)
      .getByRole("button", { name: /Vis i grafikk/ })
      .click();
    // Raden er riktig, den mangler bare en verdi å tegne med: ikke feilkortet, men en rolig linje,
    // og fokus på knappen som gir verdien (D403).
    await line(1).getByText("Graf kan ikke vises, a, b er ikke definert.").waitFor();
    assert.equal(await t.casError(1).count(), 0, "feilkortet vises");
    const button = line(1).getByRole("button", { name: "Lag glidere a, b" });
    await t.until(() => button.evaluate((el) => el === document.activeElement), "fokus på knappen");
    assert.equal(
      await button.evaluate((el) =>
        document.getElementById(el.getAttribute("aria-describedby"))?.textContent.trim(),
      ),
      "Graf kan ikke vises, a, b er ikke definert.",
    );
    assert.equal((await t.objects()).length, 0);
    await button.click();
    await t.until(
      async () =>
        (await t.objects()).map((o) => o.name).join(",") === "q" && !!(await t.rowSlider("b")),
      "funksjonen og gliderne",
    );
  });

  it("øyet på en figur med et navn som mangler, sier det samme (D403)", async () => {
    await t.app("2D");
    await enter(1, "Sirkel((0, 0), r)");
    await line(1).getByRole("button", { name: "Lag glider r" }).waitFor();
    await line(1)
      .getByRole("button", { name: /Vis i grafikk/ })
      .click();
    await line(1).getByText("Figur kan ikke vises, r er ikke definert.").waitFor();
    assert.equal(await t.casError(1).count(), 0, "feilkortet vises");
    // Teksten går når raden endres.
    await field(1).fill("Sirkel((0, 0), 2)");
    await t.until(
      async () => (await line(1).locator(".cas-unplotted").count()) === 0,
      "teksten er borte",
    );
  });

  it("feilen på en endret rad vises, også når den gamle raden manglet en verdi (D403)", async () => {
    await t.app("2D");
    await t.casTypeWithSliders("f(x) := a x");
    await enter(2, "g(x) := b x");
    await line(2).getByRole("button", { name: "Lag glider b" }).waitFor();
    // Glideren hører til rad 1, så navnet er ukjent i rad 2.
    await field(2).fill("a_r1 + 1");
    await field(2).press("Enter");
    await t.casError(2).waitFor();
    assert.equal(await line(2).locator(".cas-unplotted").count(), 0);
  });

  it("en definisjon i Egenskaper med en ny bokstav trenger en verdi, den er ikke feil (D403)", async () => {
    await t.app("2D");
    await t.casType("f(x) := x^2");
    const dialog = await t.casProperties(1);
    const definition = dialog.getByRole("textbox", { name: "Definisjon" });
    const kept = await definition.inputValue();
    await definition.fill("a x^2");
    await definition.press("Tab");
    await dialog.getByText("Trenger en verdi for a.").waitFor();
    await definition.fill(kept);
    await definition.press("Tab");
    await dialog.getByText("Trenger en verdi for a.").waitFor({ state: "detached" });
    await dialog.getByRole("button", { name: "Ferdig" }).click();
    assert.equal((await t.casRows())[0].input, "f(x) := x^2");
  });

  it("definisjonen øverst i Egenskaper følger endringen, også når navnet byttes (#280)", async () => {
    await t.app("2D");
    await t.casType("k := 2");
    await t.casType("A := (k, 1)");
    const dialog = await t.casProperties(2);
    const heading = dialog.locator("p.mat");
    const shows = (text) =>
      t.until(async () => (await heading.textContent()) === text, `overskriften er ${text}`);
    await shows("A = (k, 1)");
    const definition = dialog.getByRole("textbox", { name: "Definisjon" });
    // En definisjon som ikke godtas, endrer ikke objektet, og da ikke overskriften.
    await definition.fill("(3, ");
    await definition.press("Tab");
    await dialog.getByRole("alert").waitFor();
    await shows("A = (k, 1)");
    await definition.fill("(3, 1)");
    await definition.press("Tab");
    await shows("A = (3, 1)");
    assert.equal(await definition.inputValue(), "(3, 1)");
    const name = dialog.getByRole("textbox", { name: "Navn" });
    await name.fill("B");
    await name.press("Tab");
    await shows("B = (3, 1)");
    if (process.env.S82_BILDE) await t.page.screenshot({ path: process.env.S82_BILDE });
    await dialog.getByRole("button", { name: "Ferdig" }).click();
    await t.until(async () => (await t.named("B"))?.name === "B", "punktet heter B");
  });

  it("en rad med navn som mangler, spør med «Lag glidere» uten at øyet trykkes (S1)", async () => {
    await t.app("2D");
    await enter(1, "q(x) := a x^2 + b");
    await expect(["q(x) = a*x^2 + b"], "definisjonen");
    assert.equal((await t.objects()).length, 0);
    await line(1).getByRole("button", { name: "Lag glidere a, b" }).click();
    await t.until(
      async () =>
        (await t.objects()).map((o) => o.name).join(",") === "q" && !!(await t.rowSlider("b")),
      "funksjonen og gliderne",
    );
    await t.until(
      async () =>
        (await line(1)
          .getByRole("button", { name: /Lag glidere/ })
          .count()) === 0,
      "knappen er borte",
    );
  });

  it("hjelperne for CAS-flaten: glidere fra øyet, og en avvist inntasting", async () => {
    assert.equal(await t.casTypeWithSliders("q(x) := a x^2 + b"), "Lag glidere a, b");
    await t.until(
      async () =>
        (await t.objects()).map((o) => o.name).join(",") === "q" && !!(await t.rowSlider("b")),
      "funksjonen og gliderne",
    );
    // Gliderne eies av raden (G1) og har ingen egne rader, så neste rad er 2.
    assert.equal(await t.casType("1 +", { rejected: true }), 2);
    await t.casError(2).waitFor();
    assert.equal((await rows()).length, 1);
  });

  it("lager glidere av en CAS-rad med Skift+Enter, fra avkrysningsboksen og fra feltet", async () => {
    await t.app("2D");
    await enter(1, "q(x) := a x^2 + b");
    await expect(["q(x) = a*x^2 + b"], "definisjonen");
    // Enter lager ingen glidere (S1); raden spør med knappen og sier hvilken tast som trykker den.
    assert.equal((await t.objects()).length, 0);
    await line(1).getByRole("button", { name: "Lag glidere a, b" }).waitFor();
    const box = line(1).getByRole("button", { name: /Vis i grafikk/ });
    // Fra feltet: raden vises, og gliderne lages.
    await field(1).focus();
    await field(1).press("Shift+Enter");
    await t.until(
      async () =>
        (await t.objects()).map((o) => o.name).join(",") === "q" && !!(await t.rowSlider("b")),
      "funksjonen og gliderne",
    );
    // Én angring tar bort funksjonen og gliderne; boksen følger.
    await t.page.getByRole("button", { name: "Angre" }).click();
    await t.until(async () => (await t.objects()).length === 0, "angringen");
    await t.until(
      async () => (await box.getAttribute("aria-pressed")) === "false",
      "knappen følger angringen",
    );
    // Fra avkrysningsboksen: øyet sier hva som mangler, og Skift+Enter svarer der.
    await box.click();
    await line(1).getByText("Graf kan ikke vises, a, b er ikke definert.").waitFor();
    assert.equal((await t.objects()).length, 0);
    await box.focus();
    await box.press("Shift+Enter");
    await t.until(
      async () => (await t.objects()).map((o) => o.name).join(",") === "q",
      "funksjonen fra boksen",
    );
  });

  // Med en rad per objekt (0R) har nesten alle navn en rad. Punktene et verktøy lager («Nye
  // punkter» under raden), har ingen egen rad, og en rad som bruker dem, merkes «Fra figuren» (B1).
  it("merker CAS-svar som bruker punkter fra figuren, også når punktet flyttes", async () => {
    await t.app("2D");
    assert.equal(await t.casConstruct("Sirkel", [0, 0], [2, 0]), 1, "raden fra sirkelverktøyet");
    await onTarget([
      ["A", 0, 0],
      ["B", 2, 0],
    ]);
    await enter(2, "Avstand(A, B)");
    const second = (wanted, what) => t.until(async () => (await outputs())[1] === wanted, what);
    await second("2", "avstanden");
    await line(2)
      .getByText(/^Fra figuren:/)
      .waitFor();
    const marked = async (row) => (await rows())[row - 1].fromFigure?.message;
    assert.equal(await marked(2), "Fra figuren: A, B");
    // Rad 1 eier punktene og merkes ikke.
    assert.equal(await marked(1), undefined);
    // Flyttes punktet, følger svaret.
    await t.rpc("move_point", { id: (await t.named("B")).id, x: 3, y: 0, unitsPerPx: 0.02 });
    await second("3", "etter flyttingen");
    // Skjermleseren får merket sammen med svaret.
    await enter(3, "$2 + 1");
    await t.until(
      async () =>
        /Rad 3: 4.*Fra figuren/.test(await t.page.locator("[data-announcer]").textContent()),
      "kunngjøringen",
    );
    assert.equal(await marked(3), "Fra figuren: A, B");
    // Utskriften har merket også, på hver rad som har det.
    await t.menu("Skriv ut …");
    const view = t.dialog("Utskrift");
    await view.locator(".cas-figure").first().waitFor();
    const wanted = (await rows()).filter((r) => r.fromFigure).length;
    assert.equal(wanted, 2, "rad 2 og raden som arver");
    assert.equal(await view.locator(".cas-figure").count(), wanted);
    await t.page.keyboard.press("Escape");
    await t.closed(view);
  });

  it("viser en funksjon i grafikken med en gang, og den følger raden", async () => {
    await t.app("2D");
    await enter(1, "p(x) := x^2 - 1");
    await expect(["p(x) = x^2 - 1"], "definisjonen");
    // Uten at eleven trykker vis.
    await t.until(async () => (await t.named("p"))?.text === "p(x) = x^2 - 1", "objektet");
    const eye = t.casEye(1);
    assert.equal(await eye.getAttribute("aria-pressed"), "true");
    await enter(1, "p(x) := x^2 - 4");
    await t.until(async () => (await t.named("p")).text === "p(x) = x^2 - 4", "at objektet følger");
    // Øyet skjuler den, og valget huskes når raden endres.
    await t.casShow(1, false);
    await t.until(async () => (await t.objects()).length === 0, "at objektet fjernes");
    await enter(1, "p(x) := x^2 - 5");
    await expect(["p(x) = x^2 - 5"], "den endrede definisjonen");
    assert.equal((await t.objects()).length, 0);
    assert.equal(await eye.getAttribute("aria-pressed"), "false");
    await eye.click();
    await t.until(
      async () => (await t.named("p"))?.text === "p(x) = x^2 - 5",
      "at den vises igjen",
    );
  });

  // En definisjon under en «Lag glidere»-rad viser glidertallet og følger glideren, i teksten og i
  // grafen (#124, eierens valg 2026-12-24).
  it("lar en derivert funksjon følge glideren i grafen og i teksten", async () => {
    await t.typeWithSliders("f(x) = a x^2");
    await t.type("g(x) = Derivative(f)");
    const g = () => t.named("g");
    /** Det første punktet på grafen til g. */
    const first = async () => {
      const list = await t.rpc("draw_list", { view: "graphics", viewport: VIEWPORT });
      const id = (await g()).id;
      return list.items.find((i) => i.object === id).points[0];
    };
    const follows = async (rule) => {
      const [x, y] = await first();
      return Math.abs(y - rule(x)) < 1e-4;
    };
    const answer = async () => (await t.casRows())[1].output.text;
    assert.equal(await answer(), "g(x) = 2*x");
    await t.page.getByRole("slider", { name: "Glider a" }).fill("3");
    await t.until(async () => (await t.rowSlider("a"))?.slider.value === 3, "glideren");
    await t.until(() => follows((x) => 6 * x), "at grafen til g følger glideren");
    await t.until(async () => (await answer()) === "g(x) = 6*x", "at teksten følger glideren");

    // Endres rad 1, endres f, og g under den følger (R-c, brukerens valg 2026-12-09, Q10).
    await t.casEnter(1, "f(x) = a x^3");
    await t.until(() => follows((x) => 9 * x * x), "at g følger f");
    await t.until(async () => (await answer()) === "g(x) = 9*x^2", "at teksten til g følger f");

    // Eksakt er standard; ≈ er dekket av svarformtesten (D337).
    await t.type("Løs(x^2 = 4)");
    await t.type("√8");
    const answers = (await t.casRows()).slice(-2).map((r) => r.output?.text);
    assert.deepEqual(answers, ["x = -2 ∨ x = 2", "2*sqrt(2)"]);
  });

  // Maks og Min av en funksjon gir det samme i grafikken som i CAS, og følger funksjonen (#138).
  it("gir Maks av en funksjon som objekt i grafikken, og verdien følger funksjonen", async () => {
    await t.app("2D");
    await t.type("h(x) = 1 - x^2");
    await t.type("m = Maks(h)");
    await t.type("n = Maks(h(x))");
    const value = async (name) => {
      const o = await t.named(name);
      return (o?.exactValue ?? o?.decimalValue)?.text;
    };
    assert.equal(await value("m"), "1");
    assert.equal(await value("n"), "1");
    await t.casEnter(1, "h(x) = 4 - x^2");
    await t.until(async () => (await value("m")) === "4", "at m følger h");
    await t.until(async () => (await value("n")) === "4", "at n følger h");
  });

  it("regner eksakt i kalkulatoren", async () => {
    await t.app("Kalkulator");
    const input = t.page.getByRole("combobox", { name: "Regnestykke" });
    const answers = () => t.page.locator(".calc-row output");
    /** En tast sendes først når det er avgjort om forslagslisten er framme og tar den. */
    const press = async (key) => {
      await t.idle();
      await input.press(key);
    };
    const answer = async (n, kind = "exact") => {
      await answers().nth(n).waitFor();
      return answers().nth(n).getAttribute(`data-${kind}`);
    };
    await input.fill("1/3+1/4");
    await press("Enter");
    assert.equal(await answer(0), "7/12");
    assert.equal(await answer(0, "decimal"), "0.583");

    // En regneoperasjon først fortsetter fra forrige svar.
    await input.pressSequentially("*");
    assert.equal(await input.inputValue(), "ans*");
    await input.pressSequentially("12");
    await press("Enter");
    assert.equal(await answer(1), "7");

    await t.page.getByRole("button", { name: "Grader", exact: true }).click();
    await input.fill("sin(30) + nCr(5, 2) + 3!");
    await press("Enter");
    assert.equal(await answer(2), "33/2");

    // Piltastene henter tidligere inntastinger; Ctrl+Enter veksler til desimaltall.
    await press("ArrowUp");
    await press("ArrowUp");
    assert.equal(await input.inputValue(), "ans*12");
    await press("Escape");
    // Utkastet kommer tilbake nederst, og Pil ned uten blading rører det ikke.
    await input.fill("5+");
    await press("ArrowDown");
    assert.equal(await input.inputValue(), "5+");
    await press("ArrowUp");
    await press("ArrowUp");
    await press("ArrowDown");
    await press("ArrowDown");
    assert.equal(await input.inputValue(), "5+");
    // En endret, hentet regning er det eleven skriver nå.
    await press("ArrowUp");
    await input.pressSequentially("+1");
    await press("ArrowDown");
    assert.equal(await input.inputValue(), "sin(30) + nCr(5, 2) + 3!+1");
    await press("Escape");
    await press("Control+Enter");
    await t.page.getByRole("button", { name: "Desimaltall", exact: true, pressed: true }).waitFor();

    await input.fill("1/0");
    await press("Enter");
    await t.page.getByRole("alert").waitFor();
    assert.equal(await answers().count(), 3);
    // Et svar med vilkår hentes frem av `ans` slik det står, og en utregning med det avslås.
    await input.fill("Løs(sqrt(x) = a)");
    await press("Enter");
    assert.equal(await answer(3), "{x = a^2 når a ≥ 0}");
    await input.fill("ans");
    await press("Enter");
    assert.equal(await answer(4), "{x = a^2 når a ≥ 0}");
    await input.fill("sqrt(ans)");
    await press("Enter");
    await t.page
      .getByRole("alert")
      .getByText(/«ans» gjelder bare med et vilkår/)
      .waitFor();

    // Bare vinkelenheten hører til dokumentet; utregningene lagres ikke.
    assert.equal((await t.rpc("view_state")).settings.angleUnit, "degrees");
    await t.page.getByRole("button", { name: "Radianer", exact: true }).click();
    await t.page.getByRole("button", { name: "Radianer", exact: true, pressed: true }).waitFor();
    assert.equal((await t.rpc("view_state")).settings.angleUnit, "standard");
  });

  // Solid 2-grunnlaget S7: historikken ruller til det nye svaret, ikke til forrige bunn.
  it("ruller kalkulatorens historikk ned til det nyeste svaret", async () => {
    // Nok historikk til at listen ruller, hentet når panelet først vises.
    for (let i = 1; i <= 30; i++) await t.rpc("calc_run", { text: `${i} + 1` });
    await t.app("Kalkulator");
    const input = t.page.getByRole("combobox", { name: "Regnestykke" });
    const log = t.page.locator(".kalk-historikk");
    await t.until(async () => (await t.page.locator(".calc-row").count()) === 30, "historikken");
    assert.ok(await log.evaluate((el) => el.scrollHeight > el.clientHeight + 100), "listen ruller");
    await input.fill("100 + 1");
    await t.idle();
    await input.press("Enter");
    await t.until(async () => (await t.page.locator(".calc-row").count()) === 31, "det nye svaret");
    const gap = await log.evaluate((el) => el.scrollHeight - el.scrollTop - el.clientHeight);
    assert.ok(gap < 2, `listen står ${gap} px over bunnen`);
  });

  it("viser en delt forskrift med krøllparentes, og f(a) velger biten", async () => {
    await t.app("2D");
    await enter(1, "f(x) := x^2 - 1, x < -1; 1 - x^2, -1 <= x < 1; x^2 - 1, x >= 1");
    await t.until(
      async () => (await rows()).length >= 1 && (await rows())[0].status === "ok",
      "rad 1",
    );
    const shown = line(1).locator("output math");
    await shown.first().waitFor();
    // Tre biter står under hverandre i en tabell med krøllparentes foran.
    assert.ok((await shown.first().locator("mtable").count()) > 0);
    assert.ok((await shown.first().textContent()).includes("{"));
    await enter(2, "f(0)");
    await t.until(async () => (await outputs())[1] === "1", "bit to");
  });

  it("viser et likningssett med klamme og betingelsen for parameteren", async () => {
    await t.app("2D");
    await enter(1, "Løs(a x + y = 2, x - y = 0; x, y)");
    await t.until(
      async () => (await rows()).length >= 1 && (await rows())[0].status === "ok",
      "rad 1",
    );
    const set = line(1).locator(".cas-input-vist math");
    await set.first().waitFor();
    const shown = await set.first().textContent();
    assert.ok(shown.includes("ax+y=2") || shown.includes("a x+y=2"), shown);
    assert.ok((await set.first().locator("mtable").count()) > 0);
    assert.equal(
      (await outputs())[0],
      "{{x = 2/(a + 1), y = 2/(a + 1)} når a ≠ -1, {} når a = -1}",
    );
    // Nullraden `0 = 2 − a` gir to tilfeller; den frie ukjente uttrykkes ved den andre.
    await enter(2, "Løs(x + y = 2, x + y = a; x, y)");
    await t.until(
      async () => (await rows()).length >= 2 && (await rows())[1].status === "ok",
      "rad 2",
    );
    assert.equal((await outputs())[1], "{x = 2 - y når a = 2, {} når a ≠ 2}");
    // Én likning med parameter har samme tilfeller; alle x når a = 0.
    await enter(3, "Løs(a x = a; x)");
    await t.until(
      async () => (await rows()).length >= 3 && (await rows())[2].status === "ok",
      "rad 3 (a x = a)",
    );
    assert.equal((await outputs())[2], "{x = 1 når a ≠ 0, x ∈ ℝ når a = 0}");
    // Flere parametre: det generelle svaret med betingelser, ikke full drøfting.
    await enter(4, "Løs(p*V = n*R*T; T)");
    await t.until(
      async () => (await rows()).length >= 4 && (await rows())[3].status === "ok",
      "rad 4",
    );
    assert.equal((await outputs())[3], "{T = p*V/(n*R) når n ≠ 0 og R ≠ 0}");
    // Felles betingelse står én gang på egen linje under svaret; ulike betingelser blir stående.
    const condition = (row) => line(row).locator(".result-condition annotation");
    assert.equal(await condition(1).count(), 0);
    const below = await condition(4).first().textContent();
    assert.ok(below.includes("gjelder når") && below.includes("n \\neq 0"), below);
    assert.ok(
      !(await line(4).locator("output .result-line annotation").first().textContent()).includes(
        "når",
      ),
    );
    // En enkelt likning har ingen klamme (inndataen vises som matte, uten tabell).
    await enter(5, "Løs(x^2 = 4)");
    await t.until(
      async () => (await rows()).length >= 5 && (await rows())[4].status === "ok",
      "rad 5",
    );
    assert.equal(await line(5).locator(".cas-input-vist mtable").count(), 0);
    await enter(6, "Løs(E = 1/2 m*v^2; v)");
    await t.until(
      async () => (await rows()).length >= 6 && (await rows())[5].status === "ok",
      "rad 6",
    );
    assert.ok((await condition(6).first().textContent()).includes("m \\neq 0"));
  });

  it("sirkelverktøyet i grafikken gir én rad som eier sirkelen, og slettes raden, går sirkelen", async () => {
    await t.app("2D");
    const toolbar = t.page.getByRole("toolbar", { name: "Matematikk og konstruksjon" });
    await toolbar.getByRole("button", { name: "Alle verktøy", exact: true }).waitFor();
    assert.equal(await t.casConstruct("Sirkel", [0, 0], [2, 0]), 1, "raden fra sirkelverktøyet");
    await onTarget([
      ["A", 0, 0],
      ["B", 2, 0],
    ]);
    const [row] = await rows();
    // Verktøyrader skrives med `:=`, så de leses inn igjen som definisjon (V3 i en-flate.md).
    assert.equal(row.input, "c := Sirkel(A, B)");
    assert.ok(row.shown, "raden viser sirkelen");
    assert.deepEqual((await t.objects()).map((o) => o.name).sort(), ["A", "B", "c"]);
    // Punktene som ble klikket inn, står under raden.
    assert.match(row.newPoints?.message ?? "", /^Punkter: A = \(.+\), B = \(.+\)$/);
    // Raden svarer med likningen til sirkelen, uten merkelapp. Sentrum (0, 0) og radius 2.
    assert.equal(row.figure, true);
    assert.equal(row.result[0].value.text, "x^2 + y^2 = 4");
    await line(1).locator(".svar output").waitFor();
    assert.equal(await line(1).locator(".cas-tag").count(), 0);
    await line(1)
      .locator(".cas-new-points")
      .getByText(/^Punkter:/)
      .waitFor();

    await t.page.getByRole("button", { name: "Slett rad 1" }).click();
    await t.until(async () => (await rows()).length === 0, "raden er borte");
    await t.until(async () => (await t.objects()).length === 0, "sirkelen og punktene er borte");
  });

  it("Slett er synlig på alle lagrede rader, også med uferdig redigering", async () => {
    await t.casTypeAll("1 + 1", "2 + 2");
    assert.equal(await t.casAnswer(2), "4");
    await expect(["2", "4"], "to rader");
    await field(1).fill("3 + 3");
    await t.page.getByRole("button", { name: "Slett rad 1" }).click();
    await t.until(async () => (await rows()).length === 1, "én rad igjen");
    assert.deepEqual(await outputs(), ["4"]);
  });

  it("IntegralMellom, SumUnder og erf gir svar på CAS-raden (#20)", async () => {
    await t.casTypeAll(
      "f(x) := x^2",
      "IntegralMellom(x + 2, f; -1, 2)",
      "SumUnder(x^2; 0, 4, 4)",
      "Deriver(erf(x))",
    );
    await expect(["f(x) = x^2", "9/2", "14", "2*e^-x^2/sqrt(π)"], "svarene");
  });

  it("Invers gir den omvendte funksjonen på verdimengden, og g kan defineres med den (#20)", async () => {
    await t.casTypeAll("f(x) := 2x + 3, 0 <= x <= 1", "Invers(f)", "g(x) := Invers(f)", "g(4)");
    await expect(
      [
        "f(x) = 2*x + 3, 0 <= x <= 1",
        "x/2 - 3/2, 3 <= x <= 5",
        "g(x) = x/2 - 3/2, 3 <= x <= 5",
        "1/2",
      ],
      "svarene",
    );
  });

  it("et langt svar står som desimaltall, og det eksakte på én linje som ruller (#230, #244)", async () => {
    await t.app("2D");
    await enter(1, "Trapesmetoden(sin(x); 0, 2, 20)");
    await enter(2, "Trapesmetoden(sin(x); 0, 2, 10)");
    await t.until(async () => (await rows()).length === 2, "to rader");
    await line(1).locator("output math").first().waitFor();
    assert.match(await line(1).locator("output").innerText(), /^\s*≈\s*1[.,]415\s*$/);
    const form = line(1).locator(".cas-form");
    assert.equal(await form.textContent(), "≈");
    // ≈ → ✓ → =
    await form.click();
    await t.until(async () => (await rows())[0].mode === "keep", "beholdt");
    await form.click();
    await t.until(async () => /sin/.test((await rows())[0].result[0].value.text), "eksakt");
    await t.idle();
    const box = await line(1).evaluate((row) => {
      const output = row.querySelector("output");
      const button = row.querySelector(".cas-form").getBoundingClientRect();
      return {
        parts: output.querySelectorAll(".math-part").length,
        scrolls: output.scrollWidth > output.clientWidth + 100,
        focusable: output.tabIndex === 0,
        buttonInside: button.right <= row.getBoundingClientRect().right,
      };
    });
    assert.deepEqual(box, { parts: 0, scrolls: true, focusable: true, buttonInside: true });

    // Også som tekst, med «Lineær matematikk».
    const linear = async () => {
      await t.press(t.page.getByRole("button", { name: "Visning", exact: true }));
      await t.press(t.page.getByRole("switch", { name: "Lineær matematikk" }));
      await t.page.keyboard.press("Escape");
    };
    await linear();
    try {
      const text = line(1).locator("output .kode");
      await text.waitFor();
      const { heights, scrolls } = await text.evaluate((code) => ({
        // Det eksakte svaret og ≈-linja under.
        heights: [...code.querySelectorAll(".result-line")].map((l) => Math.round(l.offsetHeight)),
        scrolls: code.closest("output").scrollWidth > code.closest("output").clientWidth + 100,
      }));
      assert.equal(heights.length, 2);
      assert.ok(Math.abs(heights[0] - heights[1]) <= 2, `høyder: ${heights}`);
      assert.ok(scrolls);
    } finally {
      await linear();
    }
    await line(1).locator("output math").first().waitFor();

    // Ti ledd brytes over flere linjer, med luft mellom blekket på linjene og før ≈-linja.
    const gaps = await line(2).evaluate((row) => {
      const lines = [];
      for (const math of row.querySelectorAll("output math")) {
        const { top, bottom } = math.getBoundingClientRect();
        const style = getComputedStyle(math);
        const ink = [
          top + Number.parseFloat(style.paddingTop),
          bottom - Number.parseFloat(style.paddingBottom),
        ];
        const middle = (ink[0] + ink[1]) / 2;
        const same = lines.find((l) => middle > l[0] && middle < l[1]);
        if (same) {
          same[0] = Math.min(same[0], ink[0]);
          same[1] = Math.max(same[1], ink[1]);
        } else lines.push(ink);
      }
      return lines.slice(1).map((l, i) => l[0] - lines[i][1]);
    });
    assert.ok(gaps.length >= 2, `linjer: ${gaps.length + 1}`);
    assert.ok(Math.min(...gaps) >= 4, `luft mellom linjene: ${gaps.map((g) => g.toFixed(1))}`);
  });

  it("svarformknappen går rundt = ≈ ✓, hopper over former raden ikke har, og angre virker (D337)", async () => {
    await t.app("2D");
    // Tre desimaler, så 11.211 er svaret i desimalform.
    const before = (await t.rpc("view_state")).settings;
    await t.rpc("set_settings", {
      settings: { ...before, rounding: { mode: "decimals", digits: 3 } },
    });
    for (const text of ["A = (0, 0)", "B = (4, 0)", "C = (2, 3)", "T = Mangekant(A, B, C)"]) {
      await t.type(text);
    }
    await enter(5, "Omkrets(T)");
    await t.until(async () => (await rows()).length === 5, "rad 5");
    const form = (row) => line(row).locator(".cas-form");
    const flip = form(5);
    await flip.waitFor();
    assert.equal(await flip.textContent(), "=");
    assert.equal(
      await flip.getAttribute("aria-label"),
      "Svarform, rad 5: Eksakt. Klikk for desimaltall.",
    );
    assert.equal(await flip.getAttribute("aria-disabled"), "false");
    const answer = async () => (await rows())[4].result[0];
    assert.equal((await answer()).sign, "equals");
    assert.match((await answer()).value.text, /sqrt\(13\)/);
    // Raden blir ikke høyere av knappen.
    const height = () => line(5).evaluate((el) => el.getBoundingClientRect().height);
    const withButton = await height();
    await flip.evaluate((el) => (el.style.display = "none"));
    assert.equal(withButton, await height(), "knappen gjør ikke raden høyere");
    await flip.evaluate((el) => (el.style.display = ""));

    // = → ≈: desimalformen. Knappen viser formen, og ≈ står også foran svaret (D374).
    await flip.click();
    await t.until(async () => (await answer()).value.text === "11.211", "desimalformen");
    assert.equal(await flip.textContent(), "≈");
    assert.match(await flip.getAttribute("data-tips"), /^Desimaltall\. Klikk for å beholde/);
    await line(5).locator("output math").first().waitFor();
    const output = await line(5).locator("output").innerText();
    assert.match(output, /11[.,]211/);
    assert.match(output, /≈/);
    // Skjermleseren sier «omtrent», som tegnet.
    assert.match(
      (await line(5).locator("output [role=math]").first().getAttribute("aria-label")) ?? "",
      /omtrent/,
    );

    // ≈ → ✓: raden beholdes uregnet.
    await flip.click();
    await t.until(async () => (await rows())[4].mode === "keep", "beholdt");
    assert.equal(await flip.textContent(), "✓");
    assert.match(await flip.getAttribute("data-tips"), /Klikk for å regne ut/);
    assert.doesNotMatch(await line(5).locator("output").innerText(), /✓/);

    // ✓ → =: eksakt igjen.
    await flip.click();
    await t.until(async () => (await rows())[4].mode === "exact", "regnet ut");
    await t.until(async () => /sqrt\(13\)/.test((await answer()).value.text), "eksakt");
    assert.equal(await flip.textContent(), "=");

    // Hvert klikk er ett angresteg.
    await t.rpc("undo");
    await t.until(async () => (await rows())[4].mode === "keep", "angret til beholdt");

    // Dokumentets svarform er desimal: fra ✓ blir svaret likevel eksakt.
    const { settings } = await t.rpc("view_state");
    await t.rpc("set_settings", { settings: { ...settings, answerForm: "decimal" } });
    await flip.click();
    await t.until(async () => /sqrt\(13\)/.test((await answer()).value.text), "eksakt via knappen");
    await t.rpc("set_settings", { settings: { ...settings, answerForm: "exact" } });

    // Et tall uten annen desimalform går = → ✓ → =, og har ikke øye.
    await enter(6, "6");
    await t.until(async () => (await rows()).length === 6, "rad 6");
    assert.equal(await form(6).textContent(), "=");
    assert.match(await form(6).getAttribute("data-tips"), /Klikk for å beholde/);
    assert.equal(await line(6).locator(".cas-eye").count(), 0, "tallsvar har ikke øye");

    // En definisjon har bare én form: grå knapp, og et klikk endrer ingenting.
    await enter(7, "f(x) := x^3 - 2x");
    await t.until(async () => (await rows()).length === 7, "rad 7");
    assert.equal(await form(7).getAttribute("aria-disabled"), "true");
    assert.equal(await form(7).textContent(), "=");
    assert.match(await form(7).getAttribute("data-tips"), /^Eksakt\. Kan ikke byttes/);
    await form(7).click({ force: true });
    await t.idle();
    assert.equal((await rows())[6].mode, "exact");

    // En numerisk løsning: rav ≈, forklaringen i hintet og ingen merknad under svaret.
    await enter(8, "Løs(cos(x) = x)");
    await t.until(async () => (await rows()).length === 8, "rad 8");
    const numeric = form(8);
    assert.equal(await numeric.textContent(), "≈");
    assert.match((await numeric.getAttribute("class")) ?? "", /tilnaermet/);
    assert.match(
      await numeric.getAttribute("data-tips"),
      /^Numerisk løsning\. Det kan finnes flere/,
    );
    assert.equal(await line(8).locator(".cas-note").count(), 0, "merknaden er borte");
    const amber = await numeric.evaluate((el) => getComputedStyle(el).backgroundColor);
    assert.notEqual(amber, "rgba(0, 0, 0, 0)", "rav bakgrunn");
    // ≈ → ✓ → ≈: eksakt hoppes over.
    await numeric.click();
    await t.until(async () => (await rows())[7].mode === "keep", "numerisk beholdt");
    assert.equal(await numeric.textContent(), "✓");
    await numeric.click();
    await t.until(async () => (await rows())[7].mode === "exact", "numerisk igjen");
    await t.until(async () => (await numeric.textContent()) === "≈", "≈ igjen");
  });
});
