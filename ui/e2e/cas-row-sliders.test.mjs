// Glidere som en CAS-rad eier (G1, brukerens valg 2026-12-14): de står under raden med navnet, bare
// den radens graf følger dem, rader under står symbolsk unntatt definisjoner, tall, punkter og
// kommandoer med tall eller punkt som svar (#124, #142, #149), en fri a og en parameter a holdes atskilt fra glideren (#154, #158), og «Bruk verdiene» legger raden med verdiene
// i inntastingsfeltet uten å kjøre den.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { BROWSER, start } from "./harness.mjs";

let t;

describe("glidere som raden eier", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const outputs = async () => (await t.casRows()).map((r) => r.output?.text);

  /**
   * PDF-sidene finnes bare under eksporten: «Eksporter PDF …» legger dem i `.delivery-print` og
   * kaller så `export_pdf`. Kallet holdes til `read` har lest sidene, og svarer at ingenting ble
   * lagret. Mens kallet holdes, blir grensesnittet ikke ledig: `read` bruker bare lokatorer (CSS,
   * ikke roller: kopien er `aria-hidden`) og `t.rpc`, ikke `t.idle`/`t.until`.
   */
  async function pdfPages(read) {
    let release;
    let asked;
    const gate = new Promise((done) => (release = done));
    const printing = new Promise((done) => (asked = done));
    await t.idle();
    await t.page.route("**/rpc", async (route) => {
      if (JSON.parse(route.request().postData() ?? "{}").command !== "export_pdf")
        return route.fallback();
      asked();
      await gate;
      await route.fulfill({ json: { ok: { done: false } } });
    });
    let result;
    try {
      await t.page.getByRole("button", { name: "Eksporter PDF …", exact: true }).click();
      await Promise.race([
        printing,
        new Promise((_, failed) =>
          setTimeout(() => failed(new Error("eksporten kom aldri til export_pdf")), 30_000).unref(),
        ),
      ]);
      result = await read(t.page.locator(".delivery-print .d-page"));
    } finally {
      release();
      await t.page.unrouteAll({ behavior: "wait" });
    }
    await t.page.locator(".delivery-print").waitFor({ state: "detached" });
    await t.idle();
    return result;
  }

  it("dras under raden, raden under står symbolsk, og «Bruk verdiene» fyller feltet", async () => {
    assert.equal(await t.casTypeWithSliders("f(x) := a x^2"), "Lag glider a");
    // Ingen nye rader, og glideren står under raden med navnet foran.
    assert.equal((await t.casRows()).length, 1);
    const slider = t.casLine(1).getByRole("slider", { name: "Glider a" });
    await slider.waitFor();
    // Navnet står sammen med verdien (visningsnavnet a, ikke det skjulte).
    await t
      .casLine(1)
      .locator(".slider-navn", { hasText: /^a = 1$/ })
      .waitFor();
    const row = await t.casType("Løs(f(x) = 0; x)");
    const before = (await outputs())[row - 1];
    assert.ok(before?.includes("0"), before);

    await slider.fill("3");
    await t.until(async () => (await t.rowSlider("a"))?.slider.value === 3, "glideren");
    await t
      .casLine(1)
      .locator(".slider-navn", { hasText: /^a = 3$/ })
      .waitFor();
    // Grafen til f følger glideren; raden under og definisjonen står symbolsk.
    const [line] = await t.drawn((await t.named("f")).id);
    const [x, y] = line.points[0];
    assert.ok(Math.abs(y - 3 * x * x) < 1e-4, `grafen ved ${x}: ${y}`);
    assert.equal((await outputs())[row - 1], before);
    assert.equal((await outputs())[0], "f(x) = a*x^2");
    assert.deepEqual(
      (await t.objects()).map((o) => o.text),
      ["f(x) = a*x^2"],
    );

    // «Bruk verdiene» legger teksten i feltet nederst; raden kjøres ikke.
    const rows = (await t.casRows()).length;
    await t.casLine(1).getByRole("button", { name: "Bruk verdiene" }).click();
    await t.until(
      async () => /Bytt\(f\(x\)\s*;\s*a\s*=\s*3\)/.test(await t.field().inputValue()),
      "feltet",
    );
    assert.match(
      await t.field().inputValue(),
      /^[a-z]\(x\)\s*:=\s*Bytt\(f\(x\)\s*;\s*a\s*=\s*3\)$/,
    );
    assert.equal((await t.casRows()).length, rows, "teksten ble ikke kjørt");

    // Å slette raden tar glideren med seg.
    await t.page.getByRole("button", { name: "Slett rad 1" }).click();
    await t.until(async () => !(await t.rowSlider("a")), "glideren er borte");
    await t.until(async () => (await t.objects()).length === 0, "objektene er borte");
  });

  it("en definisjon under raden viser glidertallet og følger glideren, også gjennom 0 (#124)", async () => {
    await t.casTypeWithSliders("f(x) := a x^2");
    const slider = t.casLine(1).getByRole("slider", { name: "Glider a" });
    await slider.waitFor();
    const g = await t.casType("g(x) := f(x) + 1");
    const free = await t.casType("a + 1");
    for (const [value, text] of [
      ["3", "g(x) = 3*x^2 + 1"],
      ["0", "g(x) = 1"],
      ["-2", "g(x) = 1 - 2*x^2"],
    ]) {
      await slider.fill(value);
      await t.until(async () => (await outputs())[g - 1] === text, `a = ${value}`);
      // Figuren følger også.
      const [line] = await t.drawn((await t.named("g")).id);
      const [x, y] = line.points[0];
      assert.ok(Math.abs(y - (Number(value) * x * x + 1)) < 1e-4, `grafen ved ${x}: ${y}`);
    }
    // En rad som skriver navnet selv, står med a (D14).
    assert.equal((await outputs())[free - 1], "a + 1");
  });

  it("punkter og tall under raden viser glidertallet og følger glideren, også gjennom 0 (#142)", async () => {
    await t.casTypeWithSliders("f(x) := a x^2");
    const slider = t.casLine(1).getByRole("slider", { name: "Glider a" });
    await slider.waitFor();
    const p = await t.casType("P := (1, f(1))");
    await t.casType("b := f(2)");
    const c = await t.casType("b + 1");
    const free = await t.casType("a + 1");
    const solve = await t.casType("Løs(f(x) = 4)");
    const shown = async () => (await outputs()).slice(p - 1, c);
    for (const { value, texts } of [
      { value: "3", texts: ["P = (1, 3)", "b = 12", "13"] },
      { value: "0", texts: ["P = (1, 0)", "b = 0", "1"] },
      { value: "-2", texts: ["P = (1, -2)", "b = -8", "-7"] },
    ]) {
      await slider.fill(value);
      await t.until(async () => (await shown()).join() === texts.join(), `a = ${value}`);
      // Punktet i figuren står der raden sier.
      const point = await t.named("P");
      assert.equal(point.decimalValue?.text, texts[0].slice(4), `P ved a = ${value}`);
    }
    // En rad som skriver navnet selv, og en løsning, står med a (D14).
    const rows = await outputs();
    assert.equal(rows[free - 1], "a + 1");
    assert.match(rows[solve - 1], /a/);
    // Det eleven ser, har aldri det skjulte navnet.
    assert.ok(!JSON.stringify(await t.casRows()).includes("_r1"), "skjult navn i radene");
  });

  it("kommandoer med tall eller punkt under raden følger glideren, også gjennom 0 (#149)", async () => {
    await t.casTypeWithSliders("f(x) := a x^2 + x");
    const slider = t.casLine(1).getByRole("slider", { name: "Glider a" });
    await slider.waitFor();
    const area = await t.casType("Integral(f(x); 0, 1)");
    await t.casType("Ekstremalpunkt(f)");
    const general = await t.casType("Integral(f)");
    const shown = async () => (await outputs()).slice(area - 1, area + 1);
    for (const { value, texts } of [
      { value: "3", texts: ["3/2", "{Bunnpunkt = (-1/6, -1/12)}"] },
      { value: "0", texts: ["1/2", "{}"] },
      { value: "-2", texts: ["-1/6", "{Toppunkt = (1/4, 1/8)}"] },
    ]) {
      await slider.fill(value);
      await t.until(async () => (await shown()).join() === texts.join(), `a = ${value}`);
    }
    // Punktet i figuren står der raden sier.
    assert.equal((await t.named("A")).decimalValue?.text, "(0.25, 0.125)");
    // Ubestemt integral står med a.
    assert.match((await outputs())[general - 1], /a/);
    assert.ok(!JSON.stringify(await t.casRows()).includes("_r1"), "skjult navn i radene");
  });

  it("et punkt på grafen med en glider som parameter følger glideren og dras ikke selv (#185)", async () => {
    await t.casType("f(x) := x^2");
    await t.casTypeWithSliders("P := PunktPå(f, a)");
    const row = (await t.casRows()).length;
    const slider = t.casLine(row).getByRole("slider", { name: "Glider a" });
    await slider.waitFor();
    for (const { value, text } of [
      { value: "2", text: "(2, 4)" },
      { value: "-1", text: "(-1, 1)" },
    ]) {
      await slider.fill(value);
      await t.until(
        async () => (await t.named("P"))?.decimalValue?.text === text,
        `P ved a = ${value}`,
      );
      assert.equal((await outputs())[row - 1], text, `raden ved a = ${value}`);
    }
    // Kontroll: et punkt med et fast tall dras langs grafen.
    await t.casType("Q := PunktPå(f, 2)");
    await t.show("Verktøy");
    await t.tool("Flytt");
    await t.drag([2, 4], [1, 1]);
    await t.until(async () => (await t.named("Q"))?.decimalValue?.text !== "(2, 4)", "Q flyttet");
    // Punktet følger glideren: et drag i punktet flytter det ikke, og koblingen står.
    await t.drag([-1, 1], [1, 3]);
    assert.equal((await t.named("P")).decimalValue?.text, "(-1, 1)");
    assert.equal((await t.casRows())[row - 1].input, "P := PunktPå(f, a)");
    await slider.fill("1");
    await t.until(async () => (await t.named("P"))?.decimalValue?.text === "(1, 1)", "P ved a = 1");
  });

  it("en a eleven skriver selv under raden, slås aldri sammen med glideren a (#154)", async () => {
    await t.casTypeWithSliders("f(x) := a x");
    const slider = t.casLine(1).getByRole("slider", { name: "Glider a" });
    await slider.waitFor();
    const row = await t.casType("f(1) - a");
    for (const value of ["2", "3"]) {
      await slider.fill(value);
      await t.until(async () => (await outputs())[row - 1] === `${value} - a`, `a = ${value}`);
    }
    // Kan raden ikke holde dem atskilt, sier den det.
    const solve = await t.casType("Løs(f(x) = a)");
    assert.equal((await t.casRows())[solve - 1].error?.code, "cas.sliderNameFree");
    assert.match(
      await t.casLine(solve).innerText(),
      /både en glider på en rad over og et annet navn/,
    );
  });

  it("en parameter med glidernavnet slås aldri sammen med glideren (#158)", async () => {
    await t.casTypeWithSliders("f(x) := a x");
    const slider = t.casLine(1).getByRole("slider", { name: "Glider a" });
    await slider.waitFor();
    await slider.fill("2");
    await t.until(async () => (await t.rowSlider("a"))?.slider.value === 2, "a = 2");
    const h = await t.casType("h(a) := f(a) + a");
    assert.equal((await t.casRows())[h - 1].error?.code, "cas.sliderNameFree");
    assert.match(await t.casLine(h).innerText(), /Bruk et annet navn\./);
    // Radene under får aldri svaret der a-ene er slått sammen (`t = -3 ∨ t = 2`).
    const solve = await t.casType("Løs(h(t) = 6)");
    assert.ok((await t.casRows())[solve - 1].error, "Løs gir en feil");
    // Med et annet navn står funksjonen og følger glideren.
    const u = await t.casType("g(u) := f(u) + u");
    for (const value of ["2", "3"]) {
      await slider.fill(value);
      await t.until(
        async () => (await outputs())[u - 1] === `g(u) = ${Number(value) + 1}*u`,
        `a = ${value}`,
      );
    }
  });

  it("glideren kan spilles av og få nye grenser, og skriver ikke det skjulte navnet", async () => {
    await t.casTypeWithSliders("f(x) := a x^2");
    const line = t.casLine(1);
    // Mens glideren går, er grensesnittet aldri ledig; vent på knappen i stedet.
    await line.getByRole("button", { name: "Start animasjon av a" }).click();
    const stop = line.getByRole("button", { name: "Stopp animasjon av a" });
    await stop.waitFor();
    await t.page.waitForTimeout(500);
    await stop.click();
    await t.until(
      async () => (await t.rowSlider("a"))?.slider.value !== 1,
      "glideren har beveget seg",
    );
    await line.getByRole("button", { name: "Intervall og steg" }).click();
    const max = line.getByRole("textbox", { name: "Største verdi" });
    await max.fill("20");
    await max.press("Enter");
    await t.until(async () => (await t.rowSlider("a"))?.slider.max === 20, "ny øvre grense");
    assert.ok(!JSON.stringify(await t.casRows()).includes("_r1"), "skjult navn i radene");
    // Å skrive det skjulte navnet gir «Ukjent navn».
    const hidden = await t.casType("a_r1 + 1", { rejected: true });
    assert.match(await t.casError(hidden).innerText(), /Ukjent navn/);
  });

  // Chromium lagrer tallet til en glider (valuenow) som 32-bits flyttall: tilgjengelighetstreet
  // har 1.100000023841858 der eleven ser a = 1.1 (#157). Den verdien kan ikke siden endre;
  // aria-valuetext gir plattformene teksten eleven ser, og den leser skjermleserne når den finnes.
  it("skjermleseren får tallet eleven ser, ikke flyttallstøy (#157)", {
    skip: BROWSER !== "chromium" && "tilgjengelighetstreet leses med CDP",
  }, async () => {
    await t.casTypeWithSliders("f(x) := a x^2");
    const slider = t.casLine(1).getByRole("slider", { name: "Glider a" });
    await slider.focus();
    await t.page.keyboard.press("ArrowRight");
    await t.until(
      async () => Math.abs((await t.rowSlider("a")).slider.value - 1.1) < 1e-9,
      "a = 1.1",
    );
    const cdp = await t.page.context().newCDPSession(t.page);
    try {
      const spoken = async () => {
        const { nodes } = await cdp.send("Accessibility.getFullAXTree");
        const node = nodes.find(
          (n) => n.role?.value === "slider" && n.name?.value === "Glider a" && !n.ignored,
        );
        return node?.properties?.find((p) => p.name === "valuetext")?.value?.value;
      };
      assert.equal(await slider.getAttribute("aria-valuetext"), "1.1");
      await t
        .until(async () => (await spoken()) === "1.1", "skjermleseren leser 1.1")
        .catch(async () => assert.equal(await spoken(), "1.1"));
    } finally {
      await cdp.detach();
    }
  });

  // Steget til glideren er 0.1, og nettleseren runder `value` til det; skjermleseren får radens tall.
  it("skjermleseren får verdien i raden, ikke gliderens steg (#128)", async () => {
    await t.type("a := 1.23456");
    await t.rpc("cas_show", { row: 1, shown: true, createSliders: false });
    await t.reload();
    const slider = t.page.getByRole("slider", { name: "Glider a" }).first();
    await slider.waitFor();
    const text = () => slider.getAttribute("aria-valuetext");
    const value = async () => String(Number((await t.named("a")).slider.value.toPrecision(12)));
    assert.equal(await text(), "1.23456");
    // Objektlisten over grafen har sin egen glider.
    await t.canvas().focus();
    await t.page.keyboard.press("Enter");
    const listed = t.page.locator('.a11y-navigator.open [role="slider"]');
    await listed.waitFor();
    assert.match(await listed.getAttribute("aria-valuetext"), /^Glider a er lik 1\.23456,/);
    await t.page.keyboard.press("Escape");
    // Omskriving, dra og avspilling.
    await t.casField(1).fill("a := 2.34567");
    await t.casField(1).press("Enter");
    await t.until(async () => (await text()) === "2.34567", "verdien etter omskriving");
    await slider.fill("3");
    await t.idle();
    assert.equal(await text(), await value());
    assert.notEqual(await text(), "2.34567");
    await t.page.getByRole("button", { name: "Start animasjon av a" }).first().click();
    await t.page.waitForTimeout(500);
    await t.page.getByRole("button", { name: "Stopp animasjon av a" }).first().click();
    await t.idle();
    assert.equal((await text()).replace("−", "-"), await value());
  });

  it("et drag i flere steg med musa avbrytes ikke, og grensefeltene blir åpne", async () => {
    await t.casTypeWithSliders("f(x) := a x^2");
    const line = t.casLine(1);
    await line.getByRole("button", { name: "Intervall og steg" }).click();
    const max = line.getByRole("textbox", { name: "Største verdi" });
    await max.waitFor();
    const slider = line.getByRole("slider", { name: "Glider a" });
    // Elementet merkes, så det synes om øyeblikksbildet bytter det ut midt i draget.
    await slider.evaluate((el) => {
      el.dataset.keep = "ja";
    });
    const start = (await t.rowSlider("a")).slider.value;
    const box = await slider.boundingBox();
    const y = box.y + box.height / 2;
    await t.page.mouse.move(box.x + box.width * ((start + 5) / 10), y);
    await t.idle();
    await t.page.mouse.down();
    for (let i = 1; i <= 8; i++) {
      await t.page.mouse.move(box.x + box.width * (0.6 + (0.38 * i) / 8), y);
      await t.page.waitForTimeout(60);
    }
    await t.page.mouse.up();
    await t.idle();
    const end = (await t.rowSlider("a")).slider.value;
    assert.ok(end - start >= 2, `verdien gikk fra ${start} til ${end}`);
    assert.equal(await slider.getAttribute("data-keep"), "ja", "glideren ble byttet ut");
    assert.ok(await max.isVisible(), "grensefeltet lukket seg");
  });

  // Radgliderne har ingen egen rad, så verdiene står under eierraden i besvarelsen, PDF-en og
  // utskriften. Svaret står symbolsk.
  it("viser gliderverdiene under raden i besvarelsen, PDF-en og utskriften", async () => {
    await t.casTypeWithSliders("f(x) := a x^2 + b");
    await t.casLine(1).getByRole("slider", { name: "Glider a" }).fill("3");
    await t.until(async () => (await t.rowSlider("a"))?.slider.value === 3, "glideren");
    await t.page.getByRole("button", { name: "Besvarelse", exact: true }).click();
    const answer = t.page.locator(".answer-sheet .d-row").first();
    await answer.getByText("a = 3, b = 1", { exact: true }).waitFor();
    assert.ok(!(await answer.innerText()).includes("_r"), "skjult navn i besvarelsen");
    // PDF-en.
    const inPdf = await pdfPages((pages) =>
      pages.first().getByText("a = 3, b = 1", { exact: true }).count(),
    );
    assert.equal(inPdf, 1, "verdiene på PDF-siden");
    await t.page.getByRole("button", { name: "Arbeid", exact: true }).click();
    // Utskriften.
    await t.menu("Skriv ut …");
    await t.page.locator(".print-view ol").getByText("a = 3, b = 1", { exact: true }).waitFor();
    await t.press(t.page.locator(".print-actions").getByRole("button", { name: "Lukk" }));
    await t.page.locator(".print-view").waitFor({ state: "detached" });
  });

  // #126: å skjule og vise en rad endrer aldri hva raden betyr. Glideren a står skjult fordi f
  // bygger på den, og raden tar den tilbake når den vises igjen (ga «Navnet a er allerede i bruk»).
  it("skjul og vis en gliderrad gir ingen feil", async () => {
    await t.casType("a := 2");
    const eye = t.casEye(1);
    await t.press(eye);
    await t.until(async () => (await eye.getAttribute("aria-pressed")) === "true", "vist");
    await t.casType("f(x) := a x^2");
    for (const shown of ["false", "true", "false", "true"]) {
      await t.press(eye);
      await t.until(async () => (await eye.getAttribute("aria-pressed")) === shown, shown);
      await t.idle();
      assert.ok(!(await t.casRows())[0].error, `rad 1 etter ${shown}`);
      assert.equal(await t.casError(1).count(), 0);
    }
    assert.deepEqual(await outputs(), ["a = 2", "f(x) = 2*x^2"]);
  });
});
