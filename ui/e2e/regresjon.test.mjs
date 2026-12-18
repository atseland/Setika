// Regresjon i CAS-panelet (docs/regresjon.md, D338): måledata skrives i en x/y-tabell og blir raden
// `data := {…}`, modellvalget viser modellene med R², «Velg denne modellen» skriver
// `f(x) := RegLin(data)`, og modellen følger med når et tall rettes. Inngangen er knappen Regresjon
// (knappen «Regresjon …» under en listerad er fjernet, D344). Det som står i tabellen, blir med ved
// oppgavebytte, i besvarelsen og i PDF-en.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("regresjon i CAS", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(async () => {
    await t.reset();
    await t.casOpen();
  });
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const header = () => t.page.locator("#panel-cas .panelhode");
  const panel = () => t.page.locator(".regression-panel");
  const cell = (axis, row) =>
    panel().getByRole("textbox", { name: `${axis} i rad ${row}`, exact: true });
  const result = () => panel().locator(".regression-result");
  const picker = () => panel().locator(".model-picker");
  const option = (kind) => t.page.locator(`.regression-model-list [data-model="${kind}"]`);
  const apply = () => panel().getByRole("button", { name: "Velg denne modellen", exact: true });
  /** R² for den valgte modellen, slik steg 3 viser den. */
  const r2 = () => result().locator(".model-r2").innerText();
  /** Velg modellen `kind` i modellvalget med musa. */
  async function choose(kind) {
    await picker().click();
    await option(kind).click();
    await t.until(
      async () => (await result().getAttribute("data-model")) === kind || undefined,
      kind,
    );
  }
  const inputs = async () => (await t.casRows()).map((r) => r.input);

  async function open() {
    await t.page
      .locator(".verktoyhode")
      .getByRole("button", { name: "Regresjon", exact: true })
      .click();
    await cell("x", 1).waitFor();
  }

  /** Skriv punktene med Tab og Enter, som i et regneark. */
  async function typePoints(points) {
    await cell("x", 1).click();
    for (const [x, y] of points) {
      await t.page.keyboard.type(x);
      await t.page.keyboard.press("Tab");
      await t.page.keyboard.type(y);
      await t.page.keyboard.press("Enter");
    }
  }

  const rowWith = (text) => t.until(async () => (await inputs()).includes(text) || undefined, text);

  it("åpner markerte grafpunkter i regresjon", async () => {
    await t.type("A = (1, 1)");
    await t.type("B = (2, 3)");
    for (const p of [
      [1, 1],
      [2, 3],
    ]) {
      const [x, y] = await t.screen(...p);
      await t.page.mouse.move(x, y);
      await t.page.keyboard.down("ControlOrMeta");
      await t.page.mouse.click(x, y);
      await t.page.keyboard.up("ControlOrMeta");
      await t.idle();
    }
    await open();
    await rowWith("data := {(1, 1), (2, 3)}");
  });

  it("tabellen lager dataraden, modellen tegnes og følger med når et tall rettes", async () => {
    await open();
    await typePoints([
      ["1", "2"],
      ["2", "4.1"],
      ["3", "5.9"],
      ["4", "8.2"],
    ]);
    await rowWith("data := {(1, 2), (2, 4.1), (3, 5.9), (4, 8.2)}");
    assert.equal((await t.casRows()).length, 1, "én rad for dataene");
    // Punktene tegnes, og måledata kan ikke dras (Q7).
    const points = await t.drawn("data");
    assert.ok(points.length >= 4, JSON.stringify(points));
    assert.ok(
      points.every((p) => !p.draggable),
      "punktene kan dras",
    );

    // Lineær er valgt først (fast rekkefølge), med R² med tre desimaler og punktum.
    await t.until(async () => /^0\.99\d$/.test(await r2()) || undefined, "R² for lineær");
    // Uttrykket står som svaret i CAS-raden etterpå.
    const shown = result().locator(".regression-expression");
    const text = await t.until(
      async () => (await shown.getAttribute("data-text")) ?? undefined,
      "uttrykket",
    );
    assert.match(text, /^2\.04\d?\*x/);
    await picker().click();
    assert.match(await option("proportional").innerText(), /gjennom origo/);
    await t.page.keyboard.press("Escape");
    await apply().click();
    await rowWith("f(x) := RegLin(data)");
    // Visningen står åpen etter «Velg», og tilbakepilen lukker.
    assert.equal(await panel().count(), 1);
    await header().getByRole("button", { name: "Tilbake til CAS", exact: true }).click();
    await panel().waitFor({ state: "detached" });

    await t.casType("f(10)");
    const answer = async () => (await t.casRows()).find((r) => r.input === "f(10)")?.output?.text;
    const first = await answer();
    assert.match(first, /^20\.\d/);

    // Et tall rettes i dataraden (inngang B under raden er fjernet, D344).
    const row = (await inputs()).indexOf("data := {(1, 2), (2, 4.1), (3, 5.9), (4, 8.2)}") + 1;
    assert.ok(row > 0, "dataraden");
    await t.casField(row).fill("data := {(1, 2), (2, 5), (3, 5.9), (4, 8.2)}");
    await t.casField(row).press("Enter");
    await rowWith("data := {(1, 2), (2, 5), (3, 5.9), (4, 8.2)}");
    await t.until(
      async () => ((await answer()) !== first ? true : undefined),
      "f(10) følger dataene",
    );
  });

  it("to kolonner kan limes inn, og «+ Nytt» gir data_2", async () => {
    await open();
    await cell("x", 1).click();
    await t.page.evaluate(() => {
      const data = new DataTransfer();
      data.setData("text/plain", "0\t1,5\n1\t3\n2\t6\n3\t12\n");
      document.activeElement.dispatchEvent(
        new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true }),
      );
    });
    await rowWith("data := {(0, 1.5), (1, 3), (2, 6), (3, 12)}");
    // Kommaet fra regnearket er gjort om til punktum, og eleven får vite det.
    assert.equal(await cell("y", 1).inputValue(), "1.5");
    await t.until(
      async () =>
        /Desimalkomma er gjort om til punktum i 1 tall/.test(
          await t.page.locator("body").innerText(),
        ) || undefined,
      "beskjed om komma",
    );
    // Eksponentiell passer eksakt; omvendt proporsjonal er grå med grunnen.
    await picker().click();
    await t.until(
      async () => /1\.000/.test(await option("exponential").innerText()) || undefined,
      "R²",
    );
    assert.equal(await option("inverseProportional").getAttribute("aria-disabled"), "true");
    assert.match(await option("inverseProportional").innerText(), /ingen x-verdi kan være 0/);
    await t.page.keyboard.press("Escape");

    const first = "data := {(0, 1.5), (1, 3), (2, 6), (3, 12)}";
    await panel().getByRole("button", { name: "+ Nytt", exact: true }).click();
    await t.until(async () => (await cell("x", 1).inputValue()) === "" || undefined, "tom tabell");
    // «+ Nytt» lager ingen rad før det står noe i tabellen.
    await t.idle();
    assert.deepEqual(await inputs(), [first]);
    await typePoints([["5", "5"]]);
    await rowWith("data_2 := {(5, 5)}");

    // Bytte datasett i listen rører ingen av dem.
    const choice = panel().getByRole("combobox", { name: "Datasett", exact: true });
    await choice.selectOption({ label: "data" });
    await t.until(
      async () => (await cell("y", 4).inputValue()) === "12" || undefined,
      "data i tabellen",
    );
    await choice.selectOption({ label: "data_2" });
    await t.until(
      async () => (await cell("x", 1).inputValue()) === "5" || undefined,
      "data_2 i tabellen",
    );
    await t.idle();
    assert.deepEqual(await inputs(), [first, "data_2 := {(5, 5)}"]);
  });

  /** Lim inn `text` i feltet som har fokus. */
  const pasteText = (text) =>
    t.page.evaluate((text) => {
      const data = new DataTransfer();
      data.setData("text/plain", text);
      document.activeElement.dispatchEvent(
        new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true }),
      );
    }, text);

  it("et utklipp gjelder som det står: tom y er tom, og en tvetydig linje gjettes ikke", async () => {
    await open();
    await typePoints([
      ["1", "2"],
      ["2", "4"],
    ]);
    await rowWith("data := {(1, 2), (2, 4)}");
    // Mellomrom som tusenskille: tre deler, så ingenting limes inn.
    await cell("x", 1).click();
    await pasteText("1 234,5 6,7\n3 9\n");
    await t.until(
      async () => /Linje 1 i utklippet/.test(await panel().innerText()) || undefined,
      "melding",
    );
    assert.equal(await cell("x", 1).inputValue(), "1");
    // To kolonner med tom y: punktet får ikke beholde den gamle y-en.
    await pasteText("5\t\n");
    await t.until(async () => (await cell("x", 1).inputValue()) === "5" || undefined, "x limt inn");
    assert.equal(await cell("y", 1).inputValue(), "");
    await rowWith("data := {(2, 4)}");
  });

  it("et tall skrevet med komma gir forklaringen og blir ikke en rad", async () => {
    await open();
    await typePoints([["1", "2,5"]]);
    await t.until(
      async () => /Bruk punktum som desimaltegn: 2\.5/.test(await panel().innerText()) || undefined,
      "melding",
    );
    await t.idle();
    assert.deepEqual(await inputs(), []);
    await cell("y", 1).fill("2.5");
    await cell("y", 1).press("Enter");
    await rowWith("data := {(1, 2.5)}");
  });

  // Solid 2-grunnlaget (fase1-funn R1): det som sendes etter «Fjern rad», er tabellen uten raden.
  it("«Fjern rad» sender tabellen uten raden", async () => {
    await open();
    await typePoints([
      ["1", "2"],
      ["2", "4"],
      ["3", "6"],
    ]);
    await rowWith("data := {(1, 2), (2, 4), (3, 6)}");
    await panel().getByRole("button", { name: "Fjern rad 2", exact: true }).click();
    await rowWith("data := {(1, 2), (3, 6)}");
  });

  // Solid 2-grunnlaget (fase1-funn R3): sjekken av om feltene er rene tall, gjelder teksten slik den
  // er etter tastetrykket, så punktene tegnes straks feltet er rettet.
  it("punktene sendes mens eleven skriver, straks et felt er rettet til et tall", async () => {
    await open();
    await cell("x", 1).click();
    await t.page.keyboard.type("1");
    await t.page.keyboard.press("Tab");
    const sent = [];
    const listen = (r) => {
      const body = r.postDataJSON?.();
      if (body?.command === "regression_data_set") sent.push(body.args?.rows);
    };
    t.page.on("request", listen);
    await t.page.keyboard.type("2a");
    await t.page.waitForTimeout(500);
    await t.idle();
    t.page.off("request", listen);
    assert.deepEqual(await inputs(), [], "ingenting lagret med en bokstav i feltet");
    assert.deepEqual(sent, [], "ingenting sendt til motoren med en bokstav i feltet");
    // Feltet beholder fokus: ingen Enter og ingen blur.
    await t.page.keyboard.press("Backspace");
    await rowWith("data := {(1, 2)}");
    assert.equal(await cell("y", 1).evaluate((el) => el === document.activeElement), true);
  });

  it("R² og «Velg denne modellen» venter på svaret for valgene slik de er nå", async () => {
    await open();
    await typePoints([
      ["1", "2"],
      ["2", "4"],
      ["3", "6.5"],
      ["4", "7"],
    ]);
    await rowWith("data := {(1, 2), (2, 4), (3, 6.5), (4, 7)}");
    await choose("polynomial");
    await t.until(async () => (await apply().isEnabled()) || undefined, "Velg er klar");
    // Graden byttes: i samme øyeblikk gjelder ikke svaret lenger.
    const disabled = await t.page.evaluate(() => {
      const degree = document.querySelector(".regression-result select");
      degree.value = "7";
      degree.dispatchEvent(new Event("change", { bubbles: true }));
      return document.querySelector(".regression-actions button").disabled;
    });
    assert.equal(disabled, true, "Velg venter på svaret");
    // Grad 7 passer ikke fire punkter: grunnen står, uten R², og modellen kan ikke velges.
    await t.until(
      async () => (await result().locator(".model-why").count()) > 0 || undefined,
      "grunnen",
    );
    assert.equal(await r2(), "");
    assert.equal(await apply().isDisabled(), true);
    // Grad 3 med fire punkter går gjennom alle: R² sier ingenting og vises som «–».
    await result().locator("select").selectOption("3");
    await t.until(async () => (await r2()) === "–" || undefined, "R² –");
    assert.equal(await apply().isEnabled(), true);
  });

  it("modellvalget: fast rekkefølge, grå modeller med grunn, og forslaget følger lista", async () => {
    await open();
    await typePoints([
      ["0", "1"],
      ["1", "3"],
      ["2", "4"],
      ["3", "4.6"],
    ]);
    await rowWith("data := {(0, 1), (1, 3), (2, 4), (3, 4.6)}");
    await t.until(async () => (await r2()) !== "" || undefined, "R²");
    const asked = [];
    const listen = (r) => {
      const body = r.postDataJSON?.();
      if (body?.command === "regression_overlay") asked.push(body.args?.model);
    };
    t.page.on("request", listen);
    await picker().click();
    const kinds = await t.page
      .locator(".regression-model-list [role=option]")
      .evaluateAll((all) => all.map((o) => o.dataset.model));
    assert.deepEqual(kinds, [
      "linear",
      "polynomial",
      "exponential",
      "power",
      "proportional",
      "inverseProportional",
      "logarithmic",
      "logistic",
      "sine",
      "custom",
    ]);
    // Pil ned: forslaget i grafikkfeltet byttes med en gang, uten Enter.
    await t.page.keyboard.press("ArrowDown");
    await t.until(async () => asked.includes("polynomial") || undefined, "forslag for polynom");
    // En grå modell (x = 0 og ln x) kan nås med tastene, men ikke velges.
    for (let i = 0; i < 4; i++) await t.page.keyboard.press("ArrowDown");
    const active = t.page.locator(".regression-model-list .er-aktiv");
    assert.equal(await active.getAttribute("data-model"), "inverseProportional");
    assert.equal(await active.getAttribute("aria-disabled"), "true");
    await t.page.keyboard.press("Enter");
    assert.equal(await option("linear").count(), 1, "lista står");
    // Esc lukker, og den valgte modellen står.
    await t.page.keyboard.press("Escape");
    await option("linear").waitFor({ state: "detached" });
    t.page.off("request", listen);
    assert.equal(await result().getAttribute("data-model"), "linear");
    // Enter velger.
    await picker().click();
    await t.page.keyboard.press("ArrowDown");
    await t.page.keyboard.press("ArrowDown");
    await t.page.keyboard.press("Enter");
    await t.until(
      async () => (await result().getAttribute("data-model")) === "exponential" || undefined,
      "eksponentiell",
    );
    await result().getByRole("button", { name: "a·eᵏˣ", exact: true }).click();
    await apply().click();
    await rowWith("f(x) := RegEkspE(data)");
  });

  it("første rad står under overskriftene, også med mange rader (T37)", async () => {
    await open();
    const many = Array.from({ length: 12 }, (_, i) => [String(i), String(2 * i + 1)]);
    await typePoints(many);
    await rowWith(`data := {${many.map(([x, y]) => `(${x}, ${y})`).join(", ")}}`);
    const [head, first] = await panel().evaluate((el) => {
      const box = (q) => el.querySelector(q).getBoundingClientRect();
      return [box(".regression-points thead th").bottom, box(".regression-points tbody td").top];
    });
    assert.ok(first >= head - 0.5, `rad 1 (${first}) under overskriften (${head})`);
  });

  it("et avvist punkt stopper oppgavebyttet, og utkastet står", async () => {
    await open();
    await typePoints([["1", "2"]]);
    await rowWith("data := {(1, 2)}");
    await cell("x", 2).click();
    await t.page.keyboard.type("2");
    await t.page.keyboard.press("Tab");
    await t.page.keyboard.type("abc");
    await t.page.getByRole("button", { name: "Ny oppgave", exact: true }).click();
    await t.until(
      async () => (await panel().locator(".error").count()) > 0 || undefined,
      "feilen ved tabellen",
    );
    await t.idle();
    const tabs = t.page.getByRole("tablist", { name: "Oppgave", exact: true }).getByRole("tab");
    assert.equal(await tabs.count(), 1, "ingen ny oppgave");
    // Steg for steg slås på i «Visning» (D344).
    await t.page.getByRole("button", { name: "Visning", exact: true }).click();
    await t.page.getByRole("switch", { name: "Steg for steg" }).click();
    await t.page.keyboard.press("Escape");
    await t.idle();
    assert.ok(await panel().isVisible(), "Steg for steg skal ikke lukke et avvist utkast");
    assert.equal(await cell("y", 2).inputValue(), "abc");
    await panel().getByRole("button", { name: "Forkast utkast" }).click();
    await t.until(async () => (await cell("y", 2).inputValue()) === "", "utkast fjernet");
    assert.equal(await cell("y", 1).inputValue(), "2");
    assert.deepEqual(await inputs(), ["data := {(1, 2)}"]);
    await t.page.getByRole("button", { name: "Ny oppgave", exact: true }).click();
    await t.until(async () => (await tabs.count()) === 2, "bytte tillatt");
    await tabs.first().click();
    await t.until(async () => (await inputs()).length === 1, "tilbake");
    assert.deepEqual(await inputs(), ["data := {(1, 2)}"]);
  });

  it("en tømt tabell holder på datasettet", async () => {
    await open();
    await typePoints([["1", "2"]]);
    await rowWith("data := {(1, 2)}");
    // y rettes: feltet tømmes, eleven tenker seg om, og skriver et nytt tall.
    await cell("y", 1).fill("");
    await rowWith("data := {}");
    await t.page.waitForTimeout(500);
    assert.equal(await cell("x", 1).inputValue(), "1");
    await cell("y", 1).fill("7");
    await rowWith("data := {(1, 7)}");
    assert.equal((await t.casRows()).length, 1);
  });

  it("det som står i tabellen, blir med ved oppgavebytte, i besvarelsen og i PDF-en", async () => {
    await open();
    await typePoints([
      ["1", "1"],
      ["2", "2"],
    ]);
    await rowWith("data := {(1, 1), (2, 2)}");
    await choose("proportional");
    // To punkter gjennom origo: R² er et tall, for y = kx har én konstant.
    await t.until(async () => /^1\.000$/.test(await r2()) || undefined, "R²");
    await apply().click();
    await rowWith("f(x) := RegProp(data)");
    // Et tall skrevet uten Enter sendes før oppgaven byttes.
    await cell("x", 3).click();
    await t.page.keyboard.type("3");
    await t.page.keyboard.press("Tab");
    await t.page.keyboard.type("3");
    await t.page.getByRole("button", { name: "Ny oppgave", exact: true }).click();
    const tab = (name) =>
      t.page
        .getByRole("tablist", { name: "Oppgave", exact: true })
        .getByRole("tab", { name, exact: true });
    await t.until(
      async () => (await tab("Oppgave 2").getAttribute("aria-selected")) === "true" || undefined,
      "oppgave 2",
    );
    await t.idle();
    assert.deepEqual(await inputs(), [], "oppgave 2 er tom");
    await tab("Oppgave 1").click();
    await t.until(
      async () => (await tab("Oppgave 1").getAttribute("aria-selected")) === "true" || undefined,
      "oppgave 1",
    );
    await rowWith("data := {(1, 1), (2, 2), (3, 3)}");
    // Besvarelsen og PDF-en bygger på de samme radene.
    const view = JSON.stringify(await t.rpc("delivery_view"));
    assert.ok(view.includes("data := {(1, 1), (2, 2), (3, 3)}"), view.slice(0, 400));
    assert.ok(view.includes("f(x) := RegProp(data)"));
  });
});
