// Verktøyhodet i 2D og 3D (D344): faste grupper (hurtigtast 1–N), forutsigbart klikk med separat
// variantpil, «Alle verktøy» med søk og «Sist brukt», målt innfolding ved smalt vindu, og Steg for
// steg. Det verktøyene lager, blir rader i CAS-loggen.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("verktøyene i CAS-flaten", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(async () => {
    await t.reset();
    await t.page.setViewportSize({ width: 1440, height: 900 });
    await t.app("2D");
  });
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const bar = () => t.page.getByRole("toolbar", { name: "Matematikk og konstruksjon" });
  const button = (name) => bar().getByRole("button", { name, exact: true });
  const allTools = () => t.page.getByRole("dialog", { name: "Alle verktøy", exact: true });
  /** Gruppeknappen `name` er valgt i verktøyhodet. */
  const chosen = (name) =>
    t.until(async () => (await button(name).getAttribute("aria-pressed")) === "true", name);

  it("«Alle verktøy» har verktøyene og søk som treffer vanlige skoleord", async () => {
    await button("Alle verktøy").click();
    const dialog = allTools();
    await dialog.waitFor();
    for (const name of [
      "Punkt på objekt",
      "Skjæringspunkt",
      "Glider",
      "Tekst",
      "Linje",
      "Midtpunkt",
      "Avstand",
    ]) {
      assert.equal(await dialog.getByRole("button", { name, exact: true }).count(), 1, name);
    }
    const search = dialog.getByRole("searchbox");
    await search.fill("vinkelrett");
    await dialog.getByRole("button", { name: "Normal", exact: true }).waitFor();
    await search.fill("bunnpunkt");
    await dialog.getByRole("button", { name: "Ekstremalpunkt", exact: true }).waitFor();
    await search.fill("speil");
    await dialog.getByRole("button", { name: "Speiling", exact: true }).waitFor();
    await dialog.getByRole("button", { name: "Lukk", exact: true }).click();
    await dialog.waitFor({ state: "detached" });
  });

  it("søket i «Alle verktøy» finner også kommandoer og åpner hjelpen for dem", async () => {
    await button("Alle verktøy").click();
    const dialog = allTools();
    await dialog.getByRole("searchbox").fill("følge");
    const commands = dialog.locator("section", {
      has: t.page.getByRole("heading", { name: "Kommandoer", exact: true }),
    });
    await commands.getByRole("button", { name: "Følge", exact: true }).click();
    await dialog.waitFor({ state: "detached" });
    const help = t.page.getByRole("dialog", { name: "Kommandohjelp" });
    await help.locator('[aria-current="true"]', { hasText: "Følge" }).waitFor();
    await t.page.keyboard.press("Escape");
    await help.waitFor({ state: "detached" });
  });

  /** Åpne menyen til gruppen `name` med pila ved siden av knappen. */
  const openMenu = async (name) => {
    await button(`Flere varianter for ${name}`).click();
    const menu = t.page.getByRole("menu", { name, exact: true });
    await menu.waitFor();
    return menu;
  };
  const menuItems = async (menu) =>
    (await menu.locator(".menu-label").allInnerTexts()).map((s) => s.trim());

  it("Algebra, Løs og Kalkulus er delte knapper; Kalkulus har Grense, Derivert og Integral (T14, T22)", async () => {
    // Algebra uten Eksakt, Numerisk og analyse (T11, T14), og uten Behold: den er knappen på
    // CAS-raden (T13, D337).
    let menu = await openMenu("Algebra");
    assert.deepEqual(await menuItems(menu), ["Forenkle", "Faktoriser", "Utvid", "Bytt"]);
    // Et nytt klikk på pila lukker menyen (T16).
    await button("Flere varianter for Algebra").click();
    await menu.waitFor({ state: "detached" });
    menu = await openMenu("Kalkulus");
    assert.deepEqual(await menuItems(menu), ["Grense …", "Derivert", "Integral"]);
    await t.page.keyboard.press("Escape");
    await menu.waitFor({ state: "detached" });
    assert.equal(await button("Analyse").count(), 0);
    assert.equal(await button("Derivert").count(), 0);

    // Valget i menyen blir knappens verktøy: neste klikk på Kalkulus gjør det samme.
    await t.casField(1).fill("x^3");
    await (await openMenu("Kalkulus"))
      .getByRole("menuitem", { name: "Derivert", exact: true })
      .click();
    await t.until(async () => (await t.casRows())[0]?.mode === "derivative", "derivert");
    assert.match((await t.casRows())[0].result[0].value.text, /^3 ?\*? ?x\^2$/);
    assert.equal(await button("Kalkulus").getAttribute("title"), "Derivert");
    await (await openMenu("Kalkulus"))
      .getByRole("menuitem", { name: "Integral", exact: true })
      .click();
    assert.equal(await button("Kalkulus").getAttribute("title"), "Integral");
    // Knappen viser ikonet til verktøyet den velger, det samme som i menyen.
    const mark = (el) =>
      el
        .locator("svg.ik")
        .first()
        .evaluate((svg) => svg.innerHTML);
    const menuMark = await mark(
      (await openMenu("Kalkulus")).getByRole("menuitem", { name: "Integral", exact: true }),
    );
    await t.page.keyboard.press("Escape");
    assert.equal(await mark(button("Kalkulus")), menuMark);
    assert.notEqual(await mark(button("Kalkulus")), await mark(button("Punkt")));
    assert.notEqual(await mark(button("Løs")), await mark(button("Algebra")));
    await t.casField(2).fill("2x");
    await button("Kalkulus").click();
    await t.until(async () => (await t.casRows())[1]?.mode === "integral", "integral");

    // Det samme i kompakt form.
    await t.page.setViewportSize({ width: 900, height: 900 });
    await button("Konstruer").waitFor();
    menu = await openMenu("Kalkulus");
    assert.deepEqual(await menuItems(menu), ["Grense …", "Derivert", "Integral"]);
    await t.page.keyboard.press("Escape");
  });

  it("et nytt klikk på pila lukker menyen, også for geometrigruppene (T16)", async () => {
    for (const name of ["Graf", "Figur", "Linje"]) {
      const menu = await openMenu(name);
      await button(`Flere varianter for ${name}`).click();
      await menu.waitFor({ state: "detached" });
      assert.equal(
        await button(`Flere varianter for ${name}`).getAttribute("aria-expanded"),
        "false",
        name,
      );
    }
    // Figur-menyen: valget blir knappens verktøy og vises som aktivt.
    await (await openMenu("Figur")).getByRole("menuitemradio", { name: "Ellipse" }).click();
    await chosen("Figur");
    assert.match(await button("Figur").getAttribute("title"), /^Ellipse/);
  });

  it("verktøylinja står på én rad i alle bredder og språk, også med «Grader»", async () => {
    const settings = (await t.rpc("view_state")).settings;
    await t.rpc("set_settings", { settings: { ...settings, angleUnit: "degrees" } });
    await t.reload();
    const problems = [];
    for (const language of ["nb", "nn", "en"]) {
      await t.page.setViewportSize({ width: 1440, height: 900 });
      await t.language(language);
      for (const app of ["2D", "3D"]) {
        await t.app(app);
        for (const width of [1050, 1093, 1119, 1130, 1200, 1440]) {
          await t.page.setViewportSize({ width, height: 900 });
          // Linja velger form i neste bilde etter at størrelsen er endret.
          await t.page.waitForFunction(
            () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))),
          );
          const height = await t.page
            .locator(".verktoyhode.felles")
            .evaluate((b) => b.getBoundingClientRect().height);
          if (height > 80) problems.push(`${language} ${app} ${width}: ${height} px`);
        }
      }
    }
    assert.deepEqual(problems, []);
    // Full form står fra 1024 px på bokmål (D344), også med «Grader».
    const forms = [];
    for (const [angleUnit, width] of [
      ["radians", 1024],
      ["degrees", 1024],
    ]) {
      await t.rpc("set_settings", { settings: { ...settings, angleUnit } });
      await t.reload();
      await t.language("nb");
      await t.app("2D");
      await t.page.setViewportSize({ width, height: 768 });
      await t.page.waitForFunction(
        () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))),
      );
      forms.push(
        `${angleUnit} ${await t.page.locator(".verktoyhode.felles").getAttribute("data-form")}`,
      );
    }
    assert.deepEqual(forms, ["radians 1", "degrees 1"]);
    // Under 1024 px står kompakt form, også i 3D der full form ville fått plass (D344). Full form
    // står ved 1024 px (under), så den ville fått plass ved 1023.
    await t.app("3D");
    await t.page.setViewportSize({ width: 1023, height: 768 });
    await button("Konstruer").waitFor();
    assert.equal(await t.page.locator(".verktoyhode.felles").getAttribute("data-form"), "0");
    await t.page.setViewportSize({ width: 1024, height: 768 });
    await t.until(
      async () => (await t.page.locator(".verktoyhode.felles").getAttribute("data-form")) === "1",
      "full form i 3D ved 1024 px",
    );
    await t.app("2D");
    // Skolelaptop med 125 % (ca. 1093 px): full form står, også med «Grader» (D344: fra ca.
    // 1024 px). Smalere samler linja geometrien i Konstruer, og halen står helt innenfor vinduet
    // ned til 800 px. Formen er den samme etter ny last, så den avhenger bare av innholdet (E96).
    await t.language("nb");
    await t.app("2D");
    for (const angleUnit of ["degrees", "radians"]) {
      await t.rpc("set_settings", { settings: { ...settings, angleUnit } });
      await t.reload();
      await t.page.setViewportSize({ width: 1093, height: 614 });
      await button("Punkt").waitFor();
      await button("Kalkulus").waitFor();
      assert.equal(await button("Konstruer").count(), 0, angleUnit);
      for (const width of [900, 800]) {
        await t.page.setViewportSize({ width, height: 614 });
        await button("Konstruer").waitFor();
        assert.equal(await button("Punkt").count(), 0, `${angleUnit} ${width}`);
        const right = await bar()
          .locator(".verktoyhode-hale")
          .evaluate((h) => h.getBoundingClientRect().right);
        assert.ok(right <= width, `${angleUnit} ${width}: halen slutter ved ${right} px`);
      }
    }
  });

  it("verktøylinja velger samme form for samme bredde, uansett vei dit, og går tilbake når innholdet blir smalere (E96)", async () => {
    const bar = t.page.locator(".verktoyhode.felles");
    const settle = () =>
      t.page.waitForFunction(
        () =>
          new Promise((done) =>
            requestAnimationFrame(() => requestAnimationFrame(() => requestAnimationFrame(done))),
          ),
      );
    const form = async () => {
      await settle();
      return Number(await bar.getAttribute("data-form"));
    };
    await t.language("nb");
    await t.app("2D");
    // Rundt grensen mellom full form (1) og kompakt form (0).
    const widths = [];
    for (let w = 700; w <= 1300; w += 25) widths.push(w);
    const seen = new Map();
    for (const width of [...widths, ...widths.toReversed(), ...widths]) {
      await t.page.setViewportSize({ width, height: 800 });
      const now = await form();
      if (seen.has(width)) assert.equal(now, seen.get(width), `${width} px`);
      else seen.set(width, now);
    }
    // Over den smaleste bredden der kompakt form (0) står, gir bredere linje aldri en fattigere form.
    const from = widths.findIndex((w) => seen.get(w) === 0);
    const levels = widths.slice(Math.max(from, 0)).map((w) => seen.get(w));
    assert.deepEqual(
      levels,
      levels.toSorted((a, b) => a - b),
      JSON.stringify([...seen]),
    );
    // Et språkbytte fram og tilbake gir samme form.
    for (const width of [960, 1093]) {
      await t.page.setViewportSize({ width, height: 800 });
      const before = await form();
      await t.language("en");
      await t.language("nb");
      assert.equal(await form(), before, `${width} px etter språkbytte`);
    }
    // Innhold som blir bredere og så smalere igjen (en tekst, en font som lastes), mens linja
    // står på én rad: formen går tilbake.
    await t.page.setViewportSize({ width: 1440, height: 800 });
    const wide = await form();
    // Akkurat så mye bredere at den rikeste formen ikke står, men neste gjør det (linja står
    // fortsatt på én rad, så høyden er den samme).
    let lower = wide;
    for (let extra = 20; lower === wide && extra < 1000; extra += 20) {
      await bar.evaluate((b, px) => {
        let span = document.getElementById("e96-ekstra");
        if (!span) {
          span = document.createElement("span");
          span.id = "e96-ekstra";
          b.querySelector(".alle-verktoy-knapp")?.append(span);
        }
        span.style.cssText = `display:inline-block;width:${px}px`;
      }, extra);
      lower = await form();
    }
    assert.ok(lower < wide);
    await t.page.evaluate(() => document.getElementById("e96-ekstra")?.remove());
    assert.equal(await form(), wide);
  });

  it("«Definisjonsmengde …» i radmenyen til en funksjonsrad gir en mal for definisjonsmengden", async () => {
    await t.casTypeAll("f(x):=x^2");
    await t.casMenuItem(1, "Definisjonsmengde …");
    // De tomme plassene vises som bokser, ikke som LaTeX-tekst.
    const shown = await t.page
      .locator('[data-cas-row="1"]')
      .evaluate((f) => f.shadowRoot?.querySelector(".ML__content")?.textContent ?? "");
    assert.ok(shown.includes("x") && !shown.includes("placeholder"), shown);
    await t.page.keyboard.type("0");
    await t.page.keyboard.press("Tab");
    await t.page.keyboard.type("5");
    await t.page.keyboard.press("Enter");
    await t.until(async () => /,/.test((await t.casRows())[0]?.input ?? ""), "definisjonsmengden");
    assert.equal((await t.casRows())[0].input, "f(x):=x^2,0≤x≤5");

    // Én grense er nok: den tomme siden faller bort (U11 gjaldt x ≥ 0).
    await t.casTypeAll("g(x):=x^3");
    await t.casMenuItem(2, "Definisjonsmengde …");
    await t.page.keyboard.type("0");
    await t.page.keyboard.press("Enter");
    await t.until(
      async () => /,/.test((await t.casRows())[1]?.input ?? ""),
      "den ensidige grensen",
    );
    assert.equal((await t.casRows())[1].input, "g(x):=x^3,0≤x");
    assert.ok(!(await t.casRows())[1].error, "uten feil");

    // Med «Lineær matematikk» er raden det samme mattefeltet, og øvre grense alene virker også (B5).
    const view = t.page.getByRole("button", { name: "Visning", exact: true });
    const linear = t.page.getByRole("switch", { name: "Lineær matematikk" });
    await t.press(view);
    await t.press(linear);
    await t.page.keyboard.press("Escape");
    await t.casTypeAll("h(x):=x^4");
    await t.casMenuItem(3, "Definisjonsmengde …");
    await t.page.keyboard.press("Tab");
    await t.page.keyboard.type("5");
    await t.page.keyboard.press("Enter");
    await t.until(async () => /,/.test((await t.casRows())[2]?.input ?? ""), "den øvre grensen");
    assert.equal((await t.casRows())[2].input, "h(x):=x^4,x≤5");
    assert.ok(!(await t.casRows())[2].error, "uten feil");
    await t.press(view);
    await t.press(linear);
    await t.page.keyboard.press("Escape");
  });

  it("et verktøy valgt fra «Alle verktøy» markerer «Alle verktøy» og gir en rad", async () => {
    assert.equal(await t.casConstruct("Glider", [-3, -3]), 1, "raden fra glideren");
    // Glider ligger utenfor de seks synlige gruppene, så «Alle verktøy» får aktiv markering.
    assert.equal(await button("Alle verktøy").getAttribute("aria-pressed"), "true");
    // Og Glider står øverst under «Sist brukt» i «Alle verktøy».
    await button("Alle verktøy").click();
    const dialog = allTools();
    const recentSection = dialog.locator("section", {
      has: t.page.getByRole("heading", { name: "Sist brukt", exact: true }),
    });
    await recentSection.getByRole("button", { name: "Glider", exact: true }).waitFor();
    await dialog.getByRole("button", { name: "Lukk", exact: true }).click();
    await dialog.waitFor({ state: "detached" });
  });

  it("punkt, avstand og glider gir hver sin rad", async () => {
    assert.equal(await t.casConstruct("Punkt", [1, 1]), 1, "raden fra punktet");
    assert.equal(await t.casConstruct("Punkt", [4, 1]), 2, "raden fra punkt nr. 2");
    assert.equal(await t.casConstruct("Avstand", [1, 1], [4, 1]), 3, "raden fra avstanden");
    assert.equal(await t.casConstruct("Glider", [-3, -3]), 4, "raden fra glideren");
  });

  // T15: menyen står i verktøylinja i DOM-en. Graf-menyen fikk linjas skillestrek-regel for
  // `[data-family="graph"]` (position: relative), så den la seg i linja, gjorde linja høyere og
  // ble kuttet av panelene under.
  it("T15: Graf-menyen flyter over arbeidsflaten og endrer ikke verktøylinja", async () => {
    const line = t.page.locator(".verktoyhode.felles");
    const height = () => line.evaluate((b) => b.getBoundingClientRect().height);
    const before = await height();
    await button("Flere varianter for Graf").click();
    const menu = t.page.getByRole("menu", { name: "Graf" });
    await menu.waitFor();
    assert.equal(await height(), before, "linja er like høy med menyen åpen");
    // Hvert valg er det øverste elementet der det står, ikke dekket av CAS-panelet.
    const covered = await menu.evaluate((m) =>
      [...m.querySelectorAll("button")]
        .filter((b) => {
          const r = b.getBoundingClientRect();
          const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
          return !hit || !b.contains(hit);
        })
        .map((b) => b.textContent),
    );
    assert.deepEqual(covered, []);
    assert.equal(await menu.evaluate((m) => getComputedStyle(m).position), "fixed");
    await t.page.keyboard.press("Escape");
    await menu.waitFor({ state: "detached" });
  });

  it("klikk på gruppeknapp velger uten meny; pilen åpner variantmenyen og husker valget", async () => {
    // Klikk på selve gruppeknappen «Linje» velger standardvarianten uten å åpne meny.
    await button("Linje").click();
    await chosen("Linje");
    assert.equal(await t.page.getByRole("menu").count(), 0, "gruppeknapp åpner ikke meny");

    // Klikk på den separate pilen åpner variantmenyen med både Linjer og Konstruksjoner.
    await button("Flere varianter for Linje").click();
    const menu = t.page.getByRole("menu", { name: "Linje" });
    const mark = (item) =>
      item
        .locator("svg.ik")
        .first()
        .evaluate((el) => [el.innerHTML, getComputedStyle(el).color]);
    const segment = menu.getByRole("menuitemradio", { name: "Linjestykke", exact: true });
    assert.deepEqual(await mark(segment), await mark(button("Linje")));
    await menu.getByRole("menuitemradio", { name: "Linjestykke med lengde" }).click();
    await menu.waitFor({ state: "detached" });
    await chosen("Linje");

    // Pil ned på gruppeknappen åpner også menyen, og valget huskes.
    await button("Linje").focus();
    await t.page.keyboard.press("ArrowDown");
    const again = t.page.getByRole("menu", { name: "Linje" });
    assert.equal(
      await again
        .getByRole("menuitemradio", { name: "Linjestykke med lengde" })
        .getAttribute("aria-checked"),
      "true",
    );
    await t.page.keyboard.press("Escape");
    await again.waitFor({ state: "detached" });
  });

  it("tastene 1–6 velger verktøygrupper, og klikk i CAS endrer ikke aktivt verktøy", async () => {
    await t.page.locator(".graphics canvas").first().focus();
    await t.page.keyboard.press("5");
    await chosen("Figur");
    await t.page.keyboard.press("2");
    await chosen("Punkt");
    // Klikk/fokus i CAS-feltet skal aldri endre aktivt verktøy.
    await t.casField(1).focus();
    await t.page.keyboard.press("3");
    assert.equal(await t.casField(1).inputValue(), "3");
    assert.equal(
      await button("Punkt").getAttribute("aria-pressed"),
      "true",
      "verktøyet er uendret etter fokus i CAS",
    );
    assert.equal(await button("Linje").getAttribute("aria-pressed"), "false");
  });

  it("Løs-knappen heter og gjør Løs, også etter at et annet verktøy er valgt", async () => {
    const solve = async (equation, answer) => {
      assert.equal((await button("Løs").innerText()).trim(), "Løs");
      assert.equal(await button("Løs").getAttribute("aria-haspopup"), null, "uten meny");
      const row = (await t.casRows()).length + 1;
      await t.casField(row).fill(equation);
      await button("Løs").click();
      await t.until(async () => (await t.casRows())[row - 1]?.mode === "solve", equation);
      assert.equal((await t.casRows())[row - 1].result[0].value.text, answer);
    };
    await solve("x^2 = 4", "x = -2 ∨ x = 2");
    await button("Flere varianter for Algebra").click();
    await t.page.getByRole("menuitem", { name: "Forenkle", exact: true }).click();
    await solve("x^2 = 9", "x = -3 ∨ x = 3");
    await button("Punkt").click();
    await solve("x^2 = 16", "x = -4 ∨ x = 4");
    assert.equal(await button("Løs").getAttribute("aria-pressed"), "false");
  });

  it("Forenkle regner ut det skrevne, og «Grense …» fyller inn kommandomalen", async () => {
    await t.casField(1).fill("(x^2 - 1)/(x - 1)");
    await button("Flere varianter for Algebra").click();
    await t.page.getByRole("menuitem", { name: "Forenkle", exact: true }).click();
    await t.until(async () => (await t.casRows())[0]?.mode === "simplify", "forenklet");
    assert.equal((await t.casRows())[0].result[0].value.text, "x + 1");

    await t.casField(2).fill("sin(x)/x");
    await button("Flere varianter for Kalkulus").click();
    await t.page.getByRole("menuitem", { name: "Grense …", exact: true }).click();
    await t.until(
      async () => (await t.casField(2).inputValue()).startsWith("Grense("),
      "malen rundt det skrevne",
    );
    await t.page.keyboard.type("x, 0)");
    await t.page.keyboard.press("Enter");
    await t.until(async () => (await t.casRows()).length === 2, "grensen");
    assert.equal((await t.casRows())[1].result[0].value.text, "1");
  });

  it("en rad redigert uten Enter gir det nye uttrykket til «Grense …» og Forenkle", async () => {
    const limit = async (answer) => {
      const row = (await t.casRows()).length + 1;
      await button("Flere varianter for Kalkulus").click();
      await t.page.getByRole("menuitem", { name: "Grense …", exact: true }).click();
      await t.until(
        async () => (await t.casField(row).inputValue()).startsWith("Grense("),
        "malen nederst",
      );
      await t.page.keyboard.type("x, 0)");
      await t.page.keyboard.press("Enter");
      await t.until(async () => (await t.casRows()).length === row, "grensen");
      assert.equal((await t.casRows())[row - 1].result[0].value.text, answer);
    };
    await t.type("x + 1");
    await t.casField(1).fill("x + 2");
    await limit("2");

    // En redigert funksjonsdefinisjon: høyresiden, ikke den lagrede `f`.
    await t.type("f(x) := x + 3");
    await t.casField(3).fill("f(x) := x + 4");
    await limit("4");

    await t.casField(1).fill("(x^2 - 9)/(x - 3)");
    await button("Flere varianter for Algebra").click();
    await t.page.getByRole("menuitem", { name: "Forenkle", exact: true }).click();
    await t.until(async () => (await t.casRows())[0]?.mode === "simplify", "forenklet");
    // Et uttrykk uten navn er ingen funksjon og får ikke navn (D344 K1).
    assert.equal((await t.casRows())[0].result[0].value.text, "x + 3");
  });

  it("samler grupper i smale vinduer og beholder søket", async () => {
    // Kompakt form med Konstruer ▾ og «Alle verktøy» som ikon (D344).
    await t.page.setViewportSize({ width: 820, height: 640 });
    await button("Algebra").waitFor();
    await button("Løs").waitFor();
    assert.equal(await button("Løs").getAttribute("aria-haspopup"), null, "Løs uten meny");
    await button("Konstruer").waitFor();
    await button("Alle verktøy").waitFor();
    assert.equal((await button("Alle verktøy").innerText()).trim(), "");
    await button("Mål").waitFor();
    await button("Regresjon").waitFor();

    // 3D ved smalt vindu: både «Alle verktøy» og «Kamera» forblir synlige med tekst.
    await t.app("3D");
    await t.page.locator(".space[data-quality]").waitFor();
    await button("Konstruer").waitFor();
    await button("Alle verktøy").waitFor();
    const viewBtn = bar().getByRole("button", { name: "Kamera", exact: true });
    await viewBtn.waitFor();
    assert.equal((await viewBtn.innerText()).trim(), "Kamera");
  });

  it("Steg for steg åpnes i CAS-panelet, og tilbakepilen gir loggen igjen", async () => {
    await t.casConstruct("Punkt", [1, 1]);
    await t.casField(2).fill("1 +");
    const header = t.page.locator("#panel-cas .panelhode");
    // Steg for steg er en bryter i «Visning» (D344).
    await t.page.getByRole("button", { name: "Visning", exact: true }).click();
    await t.page.getByRole("switch", { name: "Steg for steg" }).click();
    await t.page.keyboard.press("Escape");
    await header.locator("h2", { hasText: /^Steg for steg$/ }).waitFor();
    const first = t.page.locator('.protocol-table [data-step="1"] button');
    await first.press("Home");
    await t.idle();
    assert.ok(
      await first.evaluate((el) => el === document.activeElement),
      "Home beholder fokus på første steg",
    );
    await first.press("End");
    await t.idle();
    assert.ok(await first.evaluate((el) => el === document.activeElement), "End beholder fokus");
    assert.equal(await t.page.locator(".cas-panel").isVisible(), false, "loggen er skjult");
    await header.getByRole("button", { name: "Tilbake til CAS", exact: true }).click();
    await t.page.locator(".cas-panel").waitFor();
    assert.equal(await t.casField(2).inputValue(), "1 +", "utkastet står der fortsatt");
  });

  // «Flere» under en CAS-rad prøves ikke: menyen er høyere enn plassen under raden og legger seg
  // over knappen, så knappen kan ikke klikkes igjen.
  it("et nytt klikk på ☰ og på «Kamera» i 3D lukker menyen (T16)", async () => {
    const twice = async (opener, name) => {
      await opener.click();
      const menu = t.page.getByRole("menu", { name, exact: true });
      await menu.waitFor();
      await opener.click();
      await menu.waitFor({ state: "detached" });
      assert.equal(await opener.getAttribute("aria-expanded"), "false", name);
    };
    await twice(t.page.getByRole("button", { name: "Meny", exact: true }), "Arkiv");
    await t.app("3D");
    await twice(button("Kamera"), "Kameravinkler");
  });

  it("Regresjon og Steg for steg viser og skjuler panelet sitt (T19)", async () => {
    await t.casTypeAll("f(x):=x^2");
    const title = (text) =>
      t.page.locator("#panel-cas .panelhode h2", { hasText: new RegExp(`^${text}$`) });
    const graph = await button("Graf").getAttribute("title");
    // Regresjon har fast plass i halen.
    const regression = button("Regresjon");
    for (let round = 0; round < 2; round++) {
      await regression.click();
      await title("Regresjon").waitFor();
      assert.equal(await regression.getAttribute("aria-pressed"), "true", "Regresjon vises");
      await regression.click();
      await title("Regresjon").waitFor({ state: "detached" });
      await t.page.locator(".cas-panel").waitFor();
      assert.equal(await regression.getAttribute("aria-pressed"), "false", "Regresjon er skjult");
    }
    // Regresjon står under «Sist brukt» i «Alle verktøy», uten å ligge i Graf-gruppa.
    await button("Alle verktøy").click();
    const dialog = allTools();
    const recentSection = dialog.locator("section", {
      has: t.page.getByRole("heading", { name: "Sist brukt", exact: true }),
    });
    await recentSection.getByRole("button", { name: "Regresjon", exact: true }).waitFor();
    await dialog.getByRole("button", { name: "Lukk", exact: true }).click();
    await dialog.waitFor({ state: "detached" });
    // Steg for steg er en bryter i «Visning».
    const view = t.page.getByRole("button", { name: "Visning", exact: true });
    const protocol = t.page.getByRole("switch", { name: "Steg for steg" });
    for (let round = 0; round < 2; round++) {
      await view.click();
      await protocol.click();
      await t.page.keyboard.press("Escape");
      await title("Steg for steg").waitFor();
      await view.click();
      assert.equal(await protocol.getAttribute("aria-checked"), "true", "Steg for steg vises");
      await protocol.click();
      await t.page.keyboard.press("Escape");
      await title("Steg for steg").waitFor({ state: "detached" });
      await t.page.locator(".cas-panel").waitFor();
    }
    // Panelknappen i halen gjør ikke Graf-knappen til en panelknapp.
    assert.equal(await button("Graf").getAttribute("title"), graph);
  });

  // F3: menyen åpnet med pil ned på hovedknappen lukkes av et klikk på pila.
  it("pila lukker en meny som ble åpnet med pil ned på gruppeknappen", async () => {
    await button("Algebra").focus();
    await t.page.keyboard.press("ArrowDown");
    const menu = t.page.getByRole("menu", { name: "Algebra" });
    await menu.waitFor();
    await button("Flere varianter for Algebra").click();
    await menu.waitFor({ state: "detached" });
    await t.page.waitForTimeout(200);
    assert.equal(await t.page.getByRole("menu").count(), 0, "menyen åpnes ikke igjen");
  });

  // F4: tipset forsvinner med knappen når linja bytter til kompakt form.
  it("tipset skjules når knappen det hører til skjules", async () => {
    const tip = t.page.locator(".tips");
    // Chromium sender pointerleave selv når knappen skjules under pekeren; det er ikke sikkert at
    // alle nettvisninger gjør det før pekeren flytter seg. Et pointerover uten ekte peker gir den
    // situasjonen her.
    await button("Flere varianter for Punkt").evaluate((b) =>
      b.dispatchEvent(new PointerEvent("pointerover", { bubbles: true })),
    );
    await tip.filter({ hasText: "Flere varianter for Punkt" }).waitFor();
    await t.page.setViewportSize({ width: 900, height: 900 });
    await button("Konstruer").waitFor();
    await tip.waitFor({ state: "hidden" });
  });

  it("ikonknappene i linja har tips ved tastaturfokus og hover (T17)", async () => {
    const tip = t.page.locator(".tips");
    // Piltastene flytter fokus fra «Alle verktøy» til halen, som et tastaturtrykk.
    await button("Alle verktøy").focus();
    await t.page.keyboard.press("ArrowRight");
    const focused = await t.page.evaluate(() => document.activeElement?.getAttribute("aria-label"));
    await tip.filter({ hasText: focused }).waitFor();
    await t.page.keyboard.press("Escape");
    await tip.waitFor({ state: "hidden" });
    await button("Flere varianter for Linje").hover();
    await tip.filter({ hasText: "Flere varianter for Linje" }).waitFor();
    // Tipset står under knappen, ikke kuttet av linja.
    const [arrow, box] = await Promise.all([
      button("Flere varianter for Linje").boundingBox(),
      tip.boundingBox(),
    ]);
    assert.ok(box.y >= arrow.y + arrow.height, JSON.stringify({ arrow, box }));
    await t.page.mouse.move(0, 600);
    await tip.waitFor({ state: "hidden" });
  });

  // WCAG 1.4.13: tipset kan holdes med pekeren og lukkes med Escape mens fokus står et annet sted.
  it("tipset står når pekeren flyttes ned på det, og Escape lukker det", async () => {
    const tip = t.page.locator(".tips");
    await t.field().focus();
    const arrow = button("Flere varianter for Linje");
    await arrow.hover();
    await tip.filter({ hasText: "Flere varianter for Linje" }).waitFor();
    const [from, box] = await Promise.all([arrow.boundingBox(), tip.boundingBox()]);
    // Rett ned fra knappen, gjennom mellomrommet, til midten av tipset.
    await t.page.mouse.move(from.x + from.width / 2, box.y + box.height / 2, { steps: 8 });
    await t.page.waitForTimeout(700);
    assert.ok(await tip.isVisible(), "tipset forsvant da pekeren gikk ned på det");
    await t.page.keyboard.press("Escape");
    await tip.waitFor({ state: "hidden" });
  });

  /** Verktøyet `name` i gruppa Graf. */
  const graphTool = async (name) =>
    (await openMenu("Graf")).getByRole("menuitem", { name, exact: true }).click();
  const yIntercept = () =>
    t.until(async () => (await t.casRows())[1]?.input === "SkjæringYAkse(f)", "SkjæringYAkse");

  // D344: «Skjæring» tar y-aksen som det ene objektet, før eller etter grafen.
  it("Skjæring med y-aksen etter grafen", async () => {
    await t.casTypeAll("f(x):=x^2-4");
    await t.click(1, -3);
    await graphTool("Skjæring");
    await t.page
      .locator(".work-pick")
      .getByText("Velg den andre grafen eller funksjonsraden")
      .waitFor();
    await t.click(0, 2);
    await yIntercept();
    await t.page.locator(".work-pick").waitFor({ state: "hidden" });
  });

  it("Skjæring med y-aksen før grafen", async () => {
    await t.casTypeAll("f(x):=x^2-4");
    await graphTool("Skjæring");
    await t.page.locator(".work-pick").getByText("Velg en funksjon").waitFor();
    await t.click(0, 2);
    await t.page.locator(".work-pick").getByText("Velg en funksjon").waitFor();
    await t.click(1, -3);
    await yIntercept();
  });

  it("Skjæring med y-aksen ved klikk på skjæringspunktet", async () => {
    await t.casTypeAll("f(x):=x^2-4");
    await graphTool("Skjæring");
    await t.click(0, -4);
    await yIntercept();
  });

  it("velger første funksjon i grafen og andre i CAS", async () => {
    await t.casTypeAll("f(x):=x^2-4", "g(x):=x+2");
    await t.casField(3).fill("4 +");
    await t.click(1, -3);
    await graphTool("Skjæring");
    await t.casLine(2).locator(".svar").click();
    await t.until(async () => (await t.casRows())[2]?.input === "Skjæring(f, g)", "skjæring");
    assert.equal(await t.casField(4).inputValue(), "4 +");
  });

  // E85 (2): den lagrede raden har det gamle navnet; Skjæring skal ikke regnes av den.
  it("en første rad som redigeres under valget, er ikke lenger valgt", async () => {
    await t.casTypeAll("f(x):=x^2-4", "g(x):=x+2");
    await t.click(1, -3);
    await graphTool("Skjæring");
    const status = t.page.locator(".work-pick");
    await status.getByText("Velg den andre grafen eller funksjonsraden").waitFor();
    await t.casField(1).fill("h(x):=x^2-1");
    await status.getByText("Velg en funksjon").waitFor();
    await t.casLine(2).locator(".svar").click();
    await status.getByText("Velg den andre grafen eller funksjonsraden").waitFor();
    await t.idle();
    assert.equal((await t.casRows()).length, 2, "ingen Skjæring av det gamle navnet");
  });

  // D344: Tangent i Graf tar ett klikk på grafen og lager punktet og tangenten der.
  it("Tangent fra Graf med ett klikk på grafen", async () => {
    await t.casTypeAll("f(x):=x^2");
    await (await openMenu("Graf"))
      .getByRole("menuitemradio", { name: "Tangent", exact: true })
      .click();
    await t.click(1, 1);
    // Punktet på grafen får sin egen rad over tangenten.
    await t.until(async () => (await t.casRows()).length === 3, "punktet og tangenten");
    const rows = await t.casRows();
    assert.deepEqual(
      rows.map((r) => r.input),
      ["f(x):=x^2", "A := PunktPå(f, 1)", "g := Tangent(A, f)"],
    );
    assert.ok(
      rows.every((r) => !r.error),
      "uten feil",
    );
  });

  // D344 Q57: «Gjør om til punkt/vektor» i Vektor-gruppa lager posisjonsvektoren til et punkt.
  it("Gjør om til punkt/vektor gir posisjonsvektoren til et punkt", async () => {
    await t.casTypeAll("A := (2, 3)");
    await (await openMenu("Vektor"))
      .getByRole("menuitemradio", { name: "Gjør om til punkt/vektor", exact: true })
      .click();
    await t.click(2, 3);
    await t.until(async () => (await t.casRows())[1]?.input === "u := Vektor(A)", "Vektor(A)");
    assert.ok(!(await t.casRows())[1].error, "uten feil");
  });

  it("velger analyse før grafen og lager en navngitt derivert", async () => {
    await t.casTypeAll("f(x):=x^2-4");
    await (await openMenu("Kalkulus"))
      .getByRole("menuitem", { name: "Derivert", exact: true })
      .click();
    await t.click(1, -3);
    await t.until(async () => (await t.casRows())[1]?.defines === "f'", "derivert");
  });

  it("beholder verktøylinjen uten graf og åpner grafen ved konstruksjon", async () => {
    await button("Vis grafikken").click();
    await t.page.locator("#panel-graphics").waitFor({ state: "hidden" });
    await button("Punkt").click();
    await t.page.locator("#panel-graphics").waitFor();
    await chosen("Punkt");
  });
});
