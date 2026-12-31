import assert from "node:assert/strict";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start, WEB, webSkip } from "./harness.mjs";

let t;

describe("Regneark, statistikk og verditabell i nettleseren", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const panel = (name) => t.show(name);
  const cell = (name) => t.page.locator(`[data-cell="${name}"]`);
  const editor = () => t.page.locator(".sheet-editor");
  const formula = () => t.page.getByRole("combobox", { name: "Formellinje" });
  const address = () => t.page.getByRole("textbox", { name: "Celle eller område" });
  /** En tast sendes først når det er avgjort om forslagslisten er framme og tar den. */
  const key = async (name) => {
    await t.idle();
    await t.page.keyboard.press(name);
  };
  const copy = (range, inputs = false) => t.rpc("sheet_copy", { range, inputs });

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
  const expect = (range, wanted) =>
    t.until(async () => (await copy(range)) === wanted, `${range} = ${JSON.stringify(wanted)}`);
  const shows = (name, text) =>
    t.until(async () => (await cell(name).textContent()) === text, `at ${name} viser «${text}»`);
  /** «Fil ▾» har import og de to eksportformatene. */
  const exportAs = async (format) => {
    await t.page.getByRole("button", { name: "Fil", exact: true }).click();
    await t.page.getByRole("menuitem", { name: `Eksporter ${format} …`, exact: true }).click();
  };
  const open = async () => {
    await t.idle();
    // Dokumentet kan alt ha regnearket framme etter en omlasting; da gjør fanen ingenting.
    await panel("Regneark");
    await cell("A1").waitFor();
    await t.idle();
  };
  const goTo = async (range) => {
    await t.idle();
    await address().fill(range);
    await address().press("Enter");
    await t.idle();
  };
  const paste = async (at, text) => {
    await t.rpc("sheet_paste", { cell: at, text });
    // Åpne panelet på nytt etter direkte motorkall. Webmotoren tilhører siden og
    // mister hele arket hvis siden lastes på nytt.
    if (WEB) await t.app("2D");
    else await t.reload();
    await open();
  };
  const menu = async (name, item) => {
    // En oppdatering som kommer etterpå, lukker menyen.
    await t.idle();
    await cell(name).click({ button: "right" });
    await t.page.getByRole("menuitem", { name: item, exact: true }).click();
    await t.idle();
  };
  const graphicsView = async () => (await t.rpc("view_state")).settings.graphics;
  const named = async () => (await t.objects()).map((o) => o.name);
  const gallery = () => t.page.locator(".sheet-gallery");
  const card = (kind) => gallery().locator(`.sheet-gallery-card[data-kind="${kind}"]`);
  /** «Diagram ▾» med `range` markert, og kortet for `kind` i galleriet (D339). */
  const makeChart = async (range, kind) => {
    await goTo(range);
    await t.page.getByRole("button", { name: "Diagram", exact: true }).click();
    await card(kind).click();
    await gallery().waitFor({ state: "detached" });
    await t.page.locator(".sheet-chart").first().waitFor();
    await t.idle();
  };
  /** Et valg i menyen ⋯ på diagram `n`. */
  const chartMenu = async (item, n = 0) => {
    const chart = t.page.locator(".sheet-chart").nth(n);
    await chart.getByRole("button", { name: "Diagramvalg" }).click();
    await t.page.locator(`[role="menu"] [data-item="${item}"]`).click();
    await t.idle();
  };
  const points = async (id) =>
    (await t.drawList()).filter((i) => i.type === "point" && i.object === id).map((i) => i.pos);

  it("E44 prosent ved inntasting, formatering og uendret redigering", async () => {
    await paste("A1", "0.25");
    await goTo("A1:A3");
    await t.page.getByRole("button", { name: "Prosent", exact: true }).click();
    await shows("A1", "25%");
    await cell("A1").dblclick();
    await editor().waitFor();
    assert.equal(await editor().inputValue(), "25%");
    await key("Enter");
    await shows("A1", "25%");
    await expect("A1", "0.25");
    for (const [name, raw] of [
      ["A2", "10"],
      ["A3", "0.1"],
    ]) {
      await cell(name).click();
      await t.page.keyboard.type(raw);
      await key("Enter");
      await shows(name, "10%");
    }
  });

  it("E38 (11) Flere og Færre desimaler starter fra det cellen viser nå", async () => {
    await paste("A1", "0.5");
    await goTo("A1");
    const more = t.page.getByRole("button", { name: "Flere desimaler", exact: true });
    const fewer = t.page.getByRole("button", { name: "Færre desimaler", exact: true });
    await more.click();
    await shows("A1", "0.50");
    await more.click();
    await shows("A1", "0.500");
    await fewer.click();
    await shows("A1", "0.50");
    await fewer.click();
    await shows("A1", "0.5");
    await fewer.click();
    await shows("A1", "1");
    assert.equal(await fewer.isDisabled(), true, "ingen færre enn 0 desimaler");
    // «Automatisk antall desimaler» gir desimalene motoren velger, også for et nytt tall (R5).
    const auto = t.page.getByRole("button", { name: "Automatisk antall desimaler", exact: true });
    await auto.click();
    await shows("A1", "0.5");
    assert.equal(await auto.isDisabled(), true, "automatisk fra før");
    await more.click();
    await shows("A1", "0.50");
    assert.equal(await auto.isDisabled(), false);
  });

  it("en feilcelle forklarer koden i verktøytipset og for skjermleseren (E154)", async () => {
    await paste("B1", "=B1+1");
    await shows("B1", "#SIRKEL");
    const title = await cell("B1").getAttribute("title");
    assert.match(title, /viser til seg selv/);
    assert.match(title, /=B1\+1/);
    assert.match(await cell("B1").getAttribute("aria-description"), /viser til seg selv/);
  });

  it("et tall som ikke får plass, vises som ###, ikke avkortet (E128)", async () => {
    await paste("A1", "1234567.5");
    await paste("A2", "0.5");
    await goTo("A1");
    const more = t.page.getByRole("button", { name: "Flere desimaler", exact: true });
    for (let i = 0; i < 8; i++) await more.click();
    await t.idle();
    const wide = (name) => cell(name).evaluate((e) => e.hasAttribute("data-for-bredt"));
    assert.equal(await wide("A1"), true, await cell("A1").innerText());
    assert.equal(await wide("A2"), false);
    // Tallet står i cellen for skjermleseren, og ### er det som vises.
    assert.match(await cell("A1").innerText(), /^1.?234.?567\.50*$/);
    const shown = await cell("A1").evaluate((e) => getComputedStyle(e, "::after").content);
    assert.match(shown, /###/);
    // Ingen ellipseprikker oppå ### (#135), så det ikke kan leses som `##.#`.
    const overflow = await cell("A1").evaluate((e) => getComputedStyle(e).textOverflow);
    assert.equal(overflow, "clip");
  });

  it("et tall på sju tegn med tre desimaler får plass i standardbredden (#67)", async () => {
    await paste("C1", "=1000/7");
    await paste("C2", "347.81926");
    await paste("C3", "812.346");
    await shows("C1", "142.857");
    await t.idle();
    for (const name of ["C1", "C2", "C3"]) {
      const wide = await cell(name).evaluate((e) => e.hasAttribute("data-for-bredt"));
      assert.equal(wide, false, `${name}: ${await cell(name).innerText()}`);
    }
  });

  it("«Automatisk» runder av etter kolonnebredden før tierpotens og ### (#67)", async () => {
    await paste("A1", "275431.6\n=5000/3\n-275431.6\n7654321\n0.5");
    const wide = (name) => cell(name).evaluate((e) => e.hasAttribute("data-for-bredt"));
    // Standardbredden: færre desimaler i stedet for tierpotens eller ###.
    await shows("A1", "275432");
    await shows("A2", "1666.67");
    await shows("A3", "-275432");
    await shows("A4", "7654321");
    await shows("A5", "0.5");
    for (const name of ["A1", "A2", "A3", "A4", "A5"]) assert.equal(await wide(name), false, name);
    // Kolonnen gjøres bredere og så smalere: flere desimaler igjen (høyst tre), så færre.
    const drag = async (dx) => {
      const grip = await t.page.locator(".sheet-columns .sheet-resize").first().boundingBox();
      await t.page.mouse.move(grip.x + grip.width / 2, grip.y + grip.height / 2);
      await t.page.mouse.down();
      await t.page.mouse.move(grip.x + grip.width / 2 + dx, grip.y + grip.height / 2, { steps: 4 });
      await t.page.mouse.up();
      await t.idle();
    };
    await drag(60);
    await shows("A1", "275431.6");
    await shows("A2", "1666.667");
    await shows("A3", "-275431.6");
    await drag(-90);
    // 56 px: 1667 får plass, men verken 275432 eller 3·10^5 gjør det.
    await shows("A2", "1667");
    assert.equal(await wide("A2"), false);
    for (const name of ["A1", "A3", "A4"]) assert.equal(await wide(name), true, name);
    assert.equal(await wide("A5"), false);
    // Redigert til et kortere og et lengre tall i standardbredden.
    await drag(30);
    await goTo("A1");
    await t.page.keyboard.type("12.5");
    await key("Enter");
    await shows("A1", "12.5");
    await goTo("A1");
    await t.page.keyboard.type("98765432.1");
    await key("Enter");
    // Heltallsdelen får ikke plass: tierpotens med så mange siffer som får plass.
    await shows("A1", "1·10^8");
    await drag(200);
    await shows("A1", "98765432.1");
    // Negativt tall som blir 0 med tre desimaler, og tom celle.
    await goTo("A1");
    await t.page.keyboard.type("-0.0001234");
    await key("Enter");
    await shows("A1", "-1.23·10^-4");
    await goTo("A1");
    await key("Delete");
    await shows("A1", "");
    assert.equal(await wide("A1"), false);
  });

  it("et tall med fet skrift og kantlinje avkortes aldri når kolonnen smalner (#67, E128)", async () => {
    await paste("A1", "275431.6\n=5000/3");
    await goTo("A1:A2");
    await t.page.getByRole("button", { name: "Fet skrift", exact: true }).click();
    await t.page.getByRole("button", { name: "Kantlinjer", exact: true }).click();
    await t.idle();
    /** Uten ### får teksten plass i cellen; med ### er den for bred. */
    const honest = (name) =>
      cell(name).evaluate((e) =>
        e.hasAttribute("data-for-bredt")
          ? e.scrollWidth > e.clientWidth
          : e.scrollWidth <= e.clientWidth,
      );
    const grip = await t.page.locator(".sheet-columns .sheet-resize").first().boundingBox();
    const y = grip.y + grip.height / 2;
    let x = grip.x + grip.width / 2;
    await t.page.mouse.move(x, y);
    await t.page.mouse.down();
    for (let step = 0; step < 40; step++) {
      x -= 1;
      await t.page.mouse.move(x, y);
      await t.page.mouse.up();
      await t.idle();
      for (const name of ["A1", "A2"]) {
        assert.equal(await honest(name), true, `${name} ved ${step + 1} px smalere`);
      }
      await t.page.mouse.down();
    }
    await t.page.mouse.up();
  });

  it("«Automatisk» velger samme skrivemåte med CSS-zoom som webappen setter (#67)", async () => {
    // Webappen skalerer med CSS-zoom på <html> (setZoom); cellen og målet må måles likt.
    const zoom = (factor) =>
      t.page.evaluate((f) => {
        document.documentElement.style.zoom = f === 1 ? "" : String(f);
      }, factor);
    const wide = (name) => cell(name).evaluate((e) => e.hasAttribute("data-for-bredt"));
    /** Uten ### får teksten plass i cellen; med ### er den for bred. */
    const honest = (name) =>
      cell(name).evaluate((e) =>
        e.hasAttribute("data-for-bredt")
          ? e.scrollWidth > e.clientWidth
          : e.scrollWidth <= e.clientWidth,
      );
    await open();
    try {
      // Tall ingen annen test har målt, så målene ikke kommer fra en annen zoom.
      const cases = [
        { factor: 1.25, col: "D", input: ["375431.6", "=7000/3"], shown: ["375432", "2333.33"] },
        { factor: 0.8, col: "E", input: ["475431.6", "=8000/3"], shown: ["475432", "2666.67"] },
      ];
      for (const { factor, col, input, shown } of cases) {
        await zoom(factor);
        for (const [i, text] of input.entries()) {
          await goTo(`${col}${i + 1}`);
          await t.page.keyboard.type(text);
          await key("Enter");
        }
        for (const [i, text] of shown.entries()) {
          const name = `${col}${i + 1}`;
          await shows(name, text);
          assert.equal(await wide(name), false, `${name} ved zoom ${String(factor)}`);
          assert.equal(await honest(name), true, `${name} ved zoom ${String(factor)}`);
        }
      }
    } finally {
      await zoom(1);
    }
  });

  it("verktøylinja står på én rad, og det som ikke får plass, ligger i «⋯» (D339)", async () => {
    await open();
    const bar = t.page.locator(".sheet-tools");
    const more = bar.getByRole("button", { name: "Flere verktøy", exact: true });
    const splitter = t.page.getByRole("separator", { name: "Bredden på panelet" });
    /** Gruppene står på samme linje, og ingenting stikker ut av linja. */
    const oneRow = () =>
      bar.evaluate((el) => {
        const tops = [...el.querySelectorAll(":scope > .sheet-group")].map((g) => g.offsetTop);
        return new Set(tops).size === 1 && el.scrollWidth <= el.clientWidth;
      });
    await splitter.focus();
    await t.page.keyboard.press("Enter");
    assert.equal(Number(await splitter.getAttribute("aria-valuenow")), 750);
    await t.until(oneRow, "én rad ved 750 px");
    assert.equal(await more.count(), 0, "alt får plass ved 750 px");
    const button = (scope, name) => scope.getByRole("button", { name, exact: true });
    // Smalere panel: formateringen flyttes til «⋯» før Diagram, Statistikk og grafikknappen.
    await splitter.focus();
    for (let i = 0; i < 3; i++) await t.page.keyboard.press("Shift+ArrowLeft");
    assert.equal(Number(await splitter.getAttribute("aria-valuenow")), 510);
    await more.waitFor();
    await t.until(oneRow, "én rad ved 510 px");
    for (const name of ["Fil", "Diagram", "Statistikk", "Vis grafikken"])
      assert.equal(await button(bar, name).isVisible(), true, `${name} ved 510 px`);
    const menu = t.page.locator(".sheet-more-menu");
    await more.click();
    await button(menu, "Vis formler").waitFor();
    assert.equal(await button(menu, "Statistikk").count(), 0);
    await t.page.keyboard.press("Escape");
    await menu.waitFor({ state: "detached" });
    // Det smaleste panelet: også Diagram og Statistikk ligger i «⋯».
    await splitter.focus();
    await t.page.keyboard.press("Home");
    await t.until(oneRow, "én rad i det smaleste panelet");
    assert.equal(await button(bar, "Vis grafikken").isVisible(), true);
    await more.click();
    await button(menu, "Statistikk").waitFor();
    await button(menu, "Diagram").waitFor();
    await t.page.keyboard.press("Escape");
    await menu.waitFor({ state: "detached" });
    await splitter.focus();
    await t.page.keyboard.press("Enter");
    await more.waitFor({ state: "detached" });
    await t.until(oneRow, "én rad igjen ved 750 px");
    // Merket for grader kommer til mens linja står der, og tar plass fra formateringen.
    const settings = (await t.rpc("view_state")).settings;
    await t.rpc("set_settings", { settings: { ...settings, angleUnit: "degrees" } });
    await t.reload();
    await t.page.locator(".sheet-tools .angle-badge").waitFor();
    await t.until(oneRow, "én rad med merket for grader");
    // Et språkbytte måler linja på nytt mens grupper er foldet bort.
    for (const language of ["en", "nb"]) {
      await t.language(language);
      await t.until(oneRow, `én rad med merket for grader på ${language}`);
    }
    assert.equal(await button(bar, "Vis grafikken").isVisible(), true);
  });

  it("langt trykk åpner menyen og beholder markeringen; en finger som flytter seg, gjør det ikke", async () => {
    await open();
    // Ekte berøring: rutenettet fanger pekeren, og det går ikke med et laget `PointerEvent`.
    const cdp = await t.page.context().newCDPSession(t.page);
    const send = (type, touchPoints) => cdp.send("Input.dispatchTouchEvent", { type, touchPoints });
    /** Fingeren ned på cellen, eventuelt flyttet `dx` px, og opp etter 650 ms. */
    const touch = async (name, dx = 0) => {
      const box = await cell(name).boundingBox();
      const at = { x: box.x + 10, y: box.y + 10 };
      await send("touchStart", [at]);
      if (dx) await send("touchMove", [{ ...at, x: at.x + dx }]);
      await t.page.waitForTimeout(650);
      await send("touchEnd", []);
    };
    const popup = t.page.getByRole("menu");
    await goTo("A1:B3");
    await touch("A2");
    await popup.waitFor();
    assert.equal(await address().inputValue(), "A1:B3");
    await t.page.keyboard.press("Escape");
    await popup.waitFor({ state: "detached" });
    await touch("A2", 40);
    await t.idle();
    assert.equal(await popup.count(), 0, "menyen åpnet mens fingeren flyttet seg");
    await touch("D4");
    await popup.waitFor();
    assert.equal(await address().inputValue(), "D4");
  });

  it("E44 åpning uten celleinnhold lager ikke et angresteg for skillet", async () => {
    await open();
    await menu("A1", "Deloppgave over raden");
    await t.page.locator(".sheet-divider").waitFor();
    await t.rpc("test_set_dialog_path", { name: "skille.setika" });
    assert.equal((await t.rpc("save", {})).done, true);
    await t.rpc("new_document");
    await t.rpc("open", {});
    const markers = async () =>
      (await t.rpc("sheet_view", { row: 0, rows: 1, col: 0, cols: 1 })).markers;
    assert.deepEqual(await markers(), [[0, "a"]]);
    assert.equal(await t.rpc("undo"), false);
    assert.deepEqual(await markers(), [[0, "a"]]);
  });

  it("viser formler, låser med F4 og legger inn skille uten å flytte celler", async () => {
    await open();
    await formula().fill("=B1");
    await formula().press("F4");
    await formula().press("Enter");
    await t.idle();
    assert.equal(await copy("A1", true), "=$B$1");
    await t.page.getByRole("button", { name: "Vis formler" }).click();
    await shows("A1", "=$B$1");
    await menu("A1", "Deloppgave over raden");
    await t.page.locator(".sheet-divider").waitFor();
    await shows("A1", "=$B$1");
  });
  it("tegner histogram med riktige klassebredder", async () => {
    await paste("A1", "[0, 5>\t10\n[5, 15>\t10");
    await makeChart("A1:B2", "histogram");
    const bars = t.page.locator(".sheet-chart rect");
    await bars.first().waitFor();
    const [a, b] = await bars.evaluateAll((nodes) =>
      nodes.map((n) => n.getBoundingClientRect().toJSON()),
    );
    assert.ok(Math.abs(b.width / a.width - 2) < 0.01 && Math.abs(a.height / b.height - 2) < 0.01);
  });

  const headerButton = (name) => t.page.locator("header").getByRole("button", { name });

  // #223: de tomme feltene viser hva de er, og teksten kuttes ikke, på alle tre språk.
  it("de tomme tekstfeltene på diagrammet viser hele teksten", async () => {
    await paste("A1", "N\tV\np\t1\nq\t2");
    await makeChart("A1:B3", "column");
    const chart = t.page.locator(".sheet-chart");
    await chart.waitFor();
    try {
      for (const language of ["nb", "nn", "en"]) {
        await t.language(language);
        const fields = await chart.evaluate((el) =>
          ["title", "x", "y"].map((which) => {
            const input = el.querySelector(`.sheet-chart-${which}`);
            const was = input.value;
            // Bredden av teksten, målt som verdi: Chromium regner ikke plassholderen med i `scrollWidth`.
            input.value = input.value || input.placeholder;
            const cut = input.scrollWidth - input.clientWidth;
            input.value = was;
            const box = input.getBoundingClientRect();
            const frame = el.getBoundingClientRect();
            return {
              text: was || input.placeholder,
              cut,
              inside: box.left >= frame.left && box.right <= frame.right,
            };
          }),
        );
        for (const field of fields) {
          assert.ok(field.cut <= 0, `${language}: ${JSON.stringify(field)}`);
          assert.ok(field.inside, `${language}: ${JSON.stringify(field)}`);
        }
      }
    } finally {
      await t.language("nb");
    }
  });

  // #109: feltet for navnet på y-aksen begynner til høyre for aksetallene, også når de er brede
  // (sju siffer, `1e-101`), i alle diagramtypene med akser.
  it("aksenavnfeltet ligger ikke oppå aksetallene i diagrammet", async () => {
    const cases = [
      ["A1", "N\tV\np\t1234567\nq\t2345678\nr\t3456789", "A1:B4", "line"],
      ["D1", "N\tV\np\t-1234567\nq\t2345678\nr\t3456789", "D1:E4", "column"],
      ["G1", "N\tU\tV\np\t1234567\t2345678\nq\t3456789\t1234567", "G1:I3", "stacked"],
      ["K1", "N\tV\np\t=10^-101\nq\t=3*10^-101", "K1:L3", "line"],
      ["N1", "[0, 3>\t6000000\n[3, 8>\t20000000", "N1:O2", "histogram"],
    ];
    for (const [at, text, range, kind] of cases) {
      await paste(at, text);
      const before = await t.page.locator(".sheet-chart").count();
      await makeChart(range, kind);
      await t.until(
        async () => (await t.page.locator(".sheet-chart").count()) === before + 1,
        `diagrammet for ${range}`,
      );
    }
    const charts = await t.page.locator(".sheet-chart").evaluateAll((all) =>
      all.map((chart) => {
        const box = (el) => {
          const { left, right, top, bottom } = el.getBoundingClientRect();
          return { left, right, top, bottom, text: el.value ?? el.textContent };
        };
        return {
          kind: chart.dataset.kind,
          name: box(chart.querySelector(".sheet-chart-y")),
          numbers: [...chart.querySelectorAll(".sheet-axis-number")].map(box),
        };
      }),
    );
    assert.deepEqual(
      charts.map((c) => c.kind),
      cases.map((c) => c[3]),
    );
    for (const { kind, name, numbers } of charts) {
      assert.ok(numbers.length > 1, `${kind}: aksetallene`);
      for (const n of numbers) {
        const apart =
          Math.min(name.right, n.right) <= Math.max(name.left, n.left) ||
          Math.min(name.bottom, n.bottom) <= Math.max(name.top, n.top);
        assert.ok(
          apart,
          `${kind}: «${name.text}» ${JSON.stringify(name)} oppå ${JSON.stringify(n)}`,
        );
      }
    }
  });

  // #186: ved 1280 px stakk diagrammet ut av panelet. Det krymper nå ved cellen sin, og flyttes mot
  // venstre bare når det ikke holder, også når vinduet blir smalere; aksetallene står inni.
  it("diagrammet holder seg inni regnearkpanelet ved 1280 px og i smalere vinduer (#186)", async () => {
    await t.page.setViewportSize({ width: 1280, height: 800 });
    await paste("A1", "N\tV\np\t3\nq\t5\nr\t2");
    await makeChart("A1:B4", "column");
    const measure = () =>
      t.page.evaluate(() => {
        const body = document.querySelector(".sheet-body");
        const chart = document.querySelector(".sheet-chart").getBoundingClientRect();
        const b = body.getBoundingClientRect();
        const numbers = [...document.querySelectorAll(".sheet-chart .sheet-axis-number")].map((n) =>
          n.getBoundingClientRect(),
        );
        return {
          chart: { left: chart.left, right: chart.right, width: chart.width },
          body: { left: b.left, right: b.left + body.clientWidth },
          columnB: document.querySelector('[data-cell="B1"]').getBoundingClientRect().right,
          numbers: numbers.map((n) => ({ left: n.left, right: n.right })),
        };
      });
    const inside = (m, label) => {
      assert.ok(m.chart.left >= m.body.left - 0.5, `${label}: ${JSON.stringify(m)}`);
      assert.ok(m.chart.right <= m.body.right + 0.5, `${label}: ${JSON.stringify(m)}`);
      assert.ok(m.numbers.length > 1, `${label}: aksetallene`);
      for (const n of m.numbers)
        assert.ok(
          n.left >= m.chart.left && n.right <= m.chart.right,
          `${label}: ${JSON.stringify(n)}`,
        );
    };
    const wide = await measure();
    inside(wide, "1280 px");
    // Det er plass ved siden av dataene, så diagrammet dekker ikke kolonne B.
    assert.ok(wide.chart.left >= wide.columnB - 0.5, JSON.stringify(wide));
    for (const width of [900, 400]) {
      await t.page.setViewportSize({ width, height: 800 });
      await t.until(async () => {
        const m = await measure();
        return m.chart.right <= m.body.right + 0.5;
      }, `diagrammet inni panelet ved ${width} px`);
      inside(await measure(), `${width} px`);
    }
    // Et klikk uten drag flytter ikke cellen diagrammet står ved, selv om det vises klemt inn.
    const anchor = async () =>
      (await t.rpc("sheet_view", { row: 0, rows: 1, col: 0, cols: 1 })).charts[0].col;
    await t.page.setViewportSize({ width: 900, height: 800 });
    const col = await anchor();
    await t.page
      .locator(".sheet-chart svg")
      .first()
      .click({ position: { x: 200, y: 150 } });
    await t.idle();
    assert.equal(await anchor(), col, "klikket flyttet diagrammet");
    // Står cellen utenfor synet, står diagrammet ved den og dras ikke inn i panelet.
    await t.page.setViewportSize({ width: 1280, height: 800 });
    await paste("K1", "N\tV\np\t3\nq\t5");
    await makeChart("K1:L3", "column");
    await t.until(
      async () => (await t.page.locator(".sheet-chart").count()) === 2,
      "to diagrammer",
    );
    await t.page.locator(".sheet-body").evaluate((body) => (body.scrollLeft = 0));
    const far = () =>
      t.page
        .locator(".sheet-chart")
        .nth(1)
        .evaluate((chart) => {
          const body = document.querySelector(".sheet-body");
          const box = chart.getBoundingClientRect();
          return {
            left: box.left,
            width: box.width,
            right: body.getBoundingClientRect().left + body.clientWidth,
          };
        });
    await t.until(async () => (await far()).left >= (await far()).right, "diagrammet ved K-L");
    assert.equal((await far()).width, 480, JSON.stringify(await far()));
  });

  /** Et diagram ved `cell` i et regnearkpanel litt bredere enn diagrammet (480 px). */
  const chartInNarrowPanel = async (cell) => {
    await paste("D1", "N\tV\np\t3\nq\t5");
    await makeChart("D1:E3", "column");
    const panel = () =>
      t.page.evaluate(() => {
        const body = document.querySelector(".sheet-body");
        const a = document.querySelector('[data-cell="A1"]').getBoundingClientRect();
        const b = document.querySelector('[data-cell="B1"]').getBoundingClientRect();
        return { width: body.clientWidth, a: a.left, b: b.left };
      });
    // Let etter vindusbredden som gir et slikt panel.
    const fits = (p) => p.width > 480 && p.width < p.b - p.a + 470;
    let target;
    for (let width = 400; width <= 1600 && target === undefined; width += 20) {
      await t.page.setViewportSize({ width, height: 800 });
      await t.page.evaluate(() => new Promise((done) => requestAnimationFrame(() => done())));
      if (fits(await panel())) target = width;
    }
    assert.ok(target, "fant ingen vindusbredde med et panel litt over 480 px");
    await t.page.locator(".sheet-body").evaluate((body) => (body.scrollLeft = 0));
    const at = await panel();
    assert.ok(fits(at), JSON.stringify({ target, at }));
    await t.rpc("sheet_style", { range: cell, property: "moveChart", value: "0" });
    if (WEB) await t.app("2D");
    else await t.reload();
    await open();
    await t.page.setViewportSize({ width: target, height: 800 });
    return { column: at.b - at.a };
  };
  const chartAnchor = async () => {
    const { col, row } = (await t.rpc("sheet_view", { row: 0, rows: 1, col: 0, cols: 1 }))
      .charts[0];
    return { col, row };
  };
  /** Dra diagrammet `dx`, `dy` piksler fra midten, i små steg. */
  const dragChart = async (dx, dy) => {
    const box = await t.page.locator(".sheet-chart").first().boundingBox();
    const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
    await t.page.mouse.move(x, y);
    await t.page.mouse.down();
    await t.page.mouse.move(x + dx / 2, y + dy / 2, { steps: 4 });
    await t.page.mouse.move(x + dx, y + dy, { steps: 4 });
    await t.page.mouse.up();
  };

  // Under et drag regnes bredden fra der pekeren foreslår, ikke fra cellen diagrammet stod ved. I et
  // panel litt bredere enn diagrammet ble det ellers klemt tilbake og lagret ved A1 igjen.
  it("diagrammet kan dras én kolonne mot høyre i et smalt panel og krymper der (#186)", async () => {
    const { column } = await chartInNarrowPanel("A1");
    assert.equal((await chartAnchor()).col, 0);
    await dragChart(column + 8, 0);
    await t.until(async () => (await chartAnchor()).col === 1, "diagrammet lagret ved B1");
    const after = await t.page
      .locator(".sheet-chart")
      .first()
      .evaluate((el) => {
        const body = document.querySelector(".sheet-body");
        const c = el.getBoundingClientRect();
        const b = document.querySelector('[data-cell="B1"]').getBoundingClientRect();
        return {
          left: c.left,
          right: c.right,
          width: c.width,
          b: b.left,
          edge: body.getBoundingClientRect().left + body.clientWidth,
        };
      });
    assert.ok(Math.abs(after.left - after.b) <= 1, JSON.stringify(after));
    assert.ok(after.right <= after.edge + 0.5, JSON.stringify(after));
    assert.ok(after.width >= 400 && after.width < 480, JSON.stringify(after));
  });

  // Et diagram ved C1 vises klemt mot venstre i et smalt panel. Et rent loddrett drag skal beholde
  // kolonnen, ikke lagre kolonnen den klemte visningen står over.
  it("et loddrett drag beholder kolonnen til et klemt diagram (#186)", async () => {
    await chartInNarrowPanel("C1");
    const before = await chartAnchor();
    assert.equal(before.col, 2);
    const shown = await t.page.evaluate(() => ({
      chart: document.querySelector(".sheet-chart").getBoundingClientRect().left,
      c: document.querySelector('[data-cell="C1"]').getBoundingClientRect().left,
    }));
    assert.ok(shown.chart < shown.c - 1, `diagrammet er klemt: ${JSON.stringify(shown)}`);
    await dragChart(0, 90);
    await t.until(async () => (await chartAnchor()).row > before.row, "diagrammet flyttet ned");
    assert.equal((await chartAnchor()).col, 2, "kolonnen endret seg");
  });

  it("sender linjediagrammet til grafikken, koblet til cellene (B30 Q49)", async () => {
    await paste("A1", "Uke\tElever\n1\t20\n2\t35\n4\t30");
    await makeChart("A1:B4", "line");
    await chartMenu("Send til grafikk");
    await t.until(async () => (await named()).join() === "data1,data1Linje", "punktene og linjen");
    await t.idle();
    const view = await graphicsView();
    assert.equal(view.xLabel, "Uke");
    assert.equal(view.yLabel, "Elever");
    const id = (await t.objects())[0].id;
    await t.until(async () => (await points(id)).length > 0, "punktene tegnes");
    await t.rpc("sheet_set", { cell: "B3", text: "50" });
    assert.match((await t.objects())[0].decimalValue?.text ?? "", /50/);
    // En funksjon oppå er et eget steg; så tar ett «Angre» linjen, punktene og aksenavnene.
    assert.equal((await t.eval("f(x) = 10 + 5x")).status, "ok");
    // Webappen mister angrehistorikken ved omlasting (docs/webapp.md); der åpnes panelet bare igjen.
    if (WEB) await t.app("2D");
    else await t.reload();
    await open();
    await headerButton("Angre").click();
    await t.until(async () => !(await named()).includes("f"), "funksjonen angret");
    await headerButton("Angre").click();
    await headerButton("Angre").click();
    await t.until(async () => (await named()).length === 0, "sendingen angret");
    assert.equal((await graphicsView()).xLabel, "");
    assert.equal((await graphicsView()).yLabel, "");
  });

  it("linjediagram med tekst på x-aksen sendes ikke, med melding om cellen (B30 Q49)", async () => {
    await paste("A1", "Dag\tElever\nmandag\t4\ntirsdag\t5");
    await makeChart("A1:B3", "line");
    await chartMenu("Send til grafikk");
    await t.page
      .getByText(/med tall på x-aksen\. A2 er ikke et tall/)
      .first()
      .waitFor();
    assert.deepEqual(await named(), []);
  });

  it("kopierer histogrammet som relativ frekvenstetthet, lagrer det og viser det i PDF-en (B30 Q49)", async () => {
    await paste("A1", "[0, 3>\t6\n[3, 8>\t20\n[8, 10>\t4");
    await makeChart("A1:B3", "histogram");
    const copy = { click: () => chartMenu("Send til grafikk: relativ frekvenstetthet") };
    await copy.click();
    await t.until(async () => (await named()).join() === "histogram1", "histogrammet");
    await t.idle();
    assert.equal((await graphicsView()).yLabel, "Relativ frekvenstetthet");
    // Kvitteringens «Angre» tar alt, også aksenavnet; så sendes det igjen.
    await t.page
      .getByText("Histogrammet er kopiert til grafikken.")
      .first()
      .locator("..")
      .getByRole("button", { name: "Angre" })
      .click();
    await t.until(async () => (await named()).length === 0, "kopien angret");
    assert.equal((await graphicsView()).yLabel, "");
    await copy.click();
    await t.until(async () => (await named()).length === 1, "histogrammet igjen");
    // Kopien følger ikke cellene.
    await t.rpc("sheet_set", { cell: "B1", text: "60" });
    const histogram = (await t.rpc("cas_rows"))[0].input;
    assert.match(histogram, /Histogram\(\{0, 3, 8, 10\}; \{6\/30, 20\/30, 4\/30\}, frekvenser\)/);
    const curve = "f(x) = 1 / (2 sqrt(2 pi)) e^(-(x - 5)^2 / 8)";
    assert.equal((await t.eval(curve)).status, "ok");

    await t.rpc("test_set_dialog_path", { name: "histogram.setika" });
    await t.page.keyboard.press("Control+s");
    await t.page
      .getByRole("status")
      .getByText(/^Lagret «/)
      .waitFor();
    await t.rpc("new_document");
    await t.rpc("open", {});
    await t.reload();
    await open();
    assert.deepEqual(await named(), ["histogram1", "f"]);
    assert.equal((await graphicsView()).yLabel, "Relativ frekvenstetthet");

    // Søylene står i figuren i PDF-en: tre stykker med bredde 3, 5 og 2 og høyde som 1, 2 og 1.
    const id = (await t.objects()).find((o) => o.name === "histogram1").id;
    const { label, bars, height } = await pdfPages((pages) =>
      pages
        .locator(".d-figure")
        .first()
        .evaluate((node, object) => {
          const svg = node.querySelector("svg");
          const bars = [...svg.querySelectorAll(`path[data-object="${object}"]`)].map((path) => {
            const box = path.getBBox();
            return { x: box.x, width: box.width, height: box.height };
          });
          return { label: node.textContent, bars, height: svg.viewBox.baseVal.height };
        }, id),
    );
    assert.ok(label.includes("Relativ frekvenstetthet"), "aksenavnet i figuren i PDF-en");
    assert.equal(bars.length, 3, JSON.stringify(bars));
    bars.sort((a, b) => a.x - b.x);
    const [first, middle, last] = bars;
    const about = (value, wanted) => assert.ok(Math.abs(value / wanted - 1) < 0.02, `${value}`);
    about(middle.width / first.width, 5 / 3);
    about(last.width / first.width, 2 / 3);
    about(middle.x, first.x + first.width);
    about(last.x, middle.x + middle.width);
    about(middle.height / first.height, 2);
    about(last.height / first.height, 1);
    assert.ok(middle.height > height / 4, `søylene er flate: ${middle.height} av ${height}`);
  });

  const axes = async () => {
    const { lockRatio, ratio, xLabel, yLabel } = await graphicsView();
    return { lockRatio, ratio, xLabel, yLabel };
  };

  it("tilpasser aksene i oppgaven og lar dem stå når oppgaven har figurer (E80)", async () => {
    assert.equal((await t.eval("Sirkel((0, 0), 1)")).status, "ok");
    const circle = await axes();
    const tab = (name) => t.page.getByRole("tab", { name, exact: true });
    await t.page.getByRole("button", { name: "Ny oppgave", exact: true }).click();
    await open();
    await paste("A1", "[0, 3>\t6\n[3, 8>\t20\n[8, 10>\t4");
    await makeChart("A1:B3", "histogram");
    const copy = { click: () => chartMenu("Send til grafikk: relativ frekvenstetthet") };
    await copy.click();
    await t.until(async () => (await named()).join() === "histogram1", "histogrammet");
    await t.idle();
    // Sirkelen i oppgave 1 hindrer ikke at aksene tilpasses her.
    const sent = await axes();
    assert.equal(sent.yLabel, "Relativ frekvenstetthet");
    assert.equal(sent.lockRatio, false);
    await tab("Oppgave 1").click();
    await t.until(async () => (await named()).join() !== "histogram1", "oppgave 1");
    await t.idle();
    assert.deepEqual(await axes(), circle);
    // Grafikken på skjermen viser oppgavens egne navn.
    const yName = t.page.getByRole("button", { name: /^Navn på y-aksen: / });
    await t.until(async () => (await yName.innerText()) === "y", "navnet i oppgave 1");
    await tab("Oppgave 2").click();
    await t.until(async () => (await named()).join() === "histogram1", "oppgave 2");
    await t.idle();
    assert.deepEqual(await axes(), sent);
    await t.until(async () => (await yName.innerText()) === sent.yLabel, "navnet i oppgave 2");
    // Nå har oppgaven en figur, så en kopi til lar aksene stå.
    await open();
    await copy.click();
    await t.page
      .getByText(/Aksene er ikke tilpasset.*i oppgaven/)
      .first()
      .waitFor();
    assert.deepEqual(await axes(), sent);
    // Histogrammet har bildetekst, så den sier hva søylene viser i PDF-en.
    const captions = await pdfPages((pages) =>
      pages.locator(".d-figure svg text").filter({ hasText: "Relativ frekvenstetthet" }).count(),
    );
    assert.ok(captions > 0, "bildeteksten i figuren i PDF-en");
  });

  it("aksene går tilbake til x og y når histogrammet skjules, og kommer igjen ved angre (E80)", async () => {
    await paste("A1", "[0, 3>\t6\n[3, 8>\t20\n[8, 10>\t4");
    await makeChart("A1:B3", "histogram");
    await chartMenu("Send til grafikk: relativ frekvenstetthet");
    await t.until(async () => (await named()).join() === "histogram1", "histogrammet");
    await t.idle();
    const sent = await axes();
    assert.equal(sent.lockRatio, false);
    await panel("CAS");
    await t.page
      .locator(".cas-row")
      .last()
      .getByRole("button", { name: /Vis i grafikk/ })
      .click();
    const yName = t.page.getByRole("button", { name: /^Navn på y-aksen: / });
    await t.until(async () => (await yName.innerText()) === "y", "y-aksen heter y");
    const plain = await axes();
    assert.deepEqual(
      { ...plain, ratio: undefined },
      { lockRatio: true, ratio: undefined, xLabel: "", yLabel: "" },
    );
    await t.page.getByRole("button", { name: "Angre", exact: true }).click();
    await t.until(async () => (await yName.innerText()) === sent.yLabel, "navnet er tilbake");
    assert.deepEqual(await axes(), sent);
  });

  it("aksenavnet eleven skriver selv, står når histogrammet skjules (E80)", async () => {
    await paste("A1", "[0, 3>\t6\n[3, 8>\t20\n[8, 10>\t4");
    await makeChart("A1:B3", "histogram");
    await chartMenu("Send til grafikk: frekvenstetthet");
    await t.until(async () => (await named()).join() === "histogram1", "histogrammet");
    await t.idle();
    const yName = t.page.getByRole("button", { name: /^Navn på y-aksen: / });
    await yName.click();
    const box = t.page.getByRole("textbox", { name: "Navn på y-aksen", exact: true });
    await box.fill("Tetthet");
    await box.press("Enter");
    await t.until(async () => (await axes()).yLabel === "Tetthet", "navnet er lagret");
    await panel("CAS");
    await t.page
      .locator(".cas-row")
      .last()
      .getByRole("button", { name: /Vis i grafikk/ })
      .click();
    await t.idle();
    assert.equal((await axes()).yLabel, "Tetthet");
    await t.until(async () => (await yName.innerText()) === "Tetthet", "navnet står");
  });

  it("galleriet sier fra når tall i første rad leses som data (#90)", async () => {
    await paste("A1", "Navn\t1\t2\t3\np\t4\t5\t6\nq\t7\t8\t9");
    await goTo("A1:D3");
    await t.page.getByRole("button", { name: "Diagram", exact: true }).click();
    await gallery().getByText("Første rad er lest som data.", { exact: false }).waitFor();
    await t.page.keyboard.press("Escape");
    await gallery().waitFor({ state: "detached" });
    // Overskrifter skrevet som tekst er overskrifter, og da står det ingenting.
    await paste("B1", "'1\t'2\t'3");
    await goTo("A1:D3");
    await t.page.getByRole("button", { name: "Diagram", exact: true }).click();
    await gallery().getByText("Diagram med de markerte dataene. Klikk for å sette inn.").waitFor();
    assert.equal(
      await gallery().getByText("Første rad er lest som data.", { exact: false }).count(),
      0,
    );
    await t.page.keyboard.press("Escape");
  });

  it("kortene for stolpe og sektor sier at tall i første kolonne blir navn (#55)", async () => {
    await paste("A1", "Lag 1\tLag 2\n4\t5\n6\t5\n6\t8\n7\t3\n9\t9");
    await goTo("A1:B6");
    await t.page.getByRole("button", { name: "Diagram", exact: true }).click();
    await gallery().getByText("Diagram med de markerte dataene. Klikk for å sette inn.").waitFor();
    // Stolpe og sektor kan velges, med linja; skjermleseren får den som beskrivelse.
    const column = card("column");
    await column.getByText("Første kolonne blir navn på x-aksen.").waitFor();
    await card("pie").getByText("Første kolonne blir navn på sektorene.").waitFor();
    assert.equal(await column.getAttribute("aria-disabled"), "false");
    const described = await column.getAttribute("aria-describedby");
    assert.match(await t.page.locator(`[id="${described}"]`).innerText(), /x-aksen/);
    assert.equal(await card("line").locator(".sheet-gallery-why").count(), 0);
    await card("grouped").getByText("trenger en kolonne med navn og to tallkolonner").waitFor();
    await t.page.keyboard.press("Escape");
    await gallery().waitFor({ state: "detached" });
  });

  it("galleriet viser de markerte dataene og gråer ut typene som ikke passer (D339)", async () => {
    await paste("A1", "Transport\tAntall\nBuss\t12\nBil\t7\nSykkel\t5");
    await goTo("A1:B4");
    await t.page.getByRole("button", { name: "Diagram", exact: true }).click();
    await gallery().getByText("Diagram med de markerte dataene. Klikk for å sette inn.").waitFor();
    const cards = gallery().locator(".sheet-gallery-card");
    await t.until(async () => (await cards.count()) === 6, "seks kort");
    const kinds = await cards.evaluateAll((all) =>
      all.map((n) => [n.dataset.kind, n.getAttribute("aria-disabled")]),
    );
    assert.deepEqual(kinds, [
      ["column", "false"],
      ["line", "false"],
      ["pie", "false"],
      ["grouped", "true"],
      ["stacked", "true"],
      ["histogram", "true"],
    ]);
    // Grunnen står på kortet, og et grått kort setter ikke inn noe.
    await card("grouped").getByText("trenger en kolonne med navn og to tallkolonner").waitFor();
    await card("histogram").getByText("trenger intervaller som [0, 5>").waitFor();
    assert.equal((await card("column").locator("rect").count()) >= 3, true, "forhåndsvisningen");
    // `aria-disabled`: knappen tar klikket, men gjør ingenting.
    await card("grouped").dispatchEvent("click");
    await t.idle();
    assert.equal(await gallery().isVisible(), true);
    assert.equal(await t.page.locator(".sheet-chart").count(), 0);
    // Esc lukker galleriet.
    await t.page.keyboard.press("Escape");
    await gallery().waitFor({ state: "detached" });
    // Åpnet med tastaturet får første kort som kan brukes, fokus når kortene har kommet (R6).
    await t.page.getByRole("button", { name: "Diagram", exact: true }).focus();
    await t.page.keyboard.press("Enter");
    await t.until(
      () => card("column").evaluate((n) => n === document.activeElement),
      "fokus på Stolpe",
    );
    await t.page.keyboard.press("Enter");
    await gallery().waitFor({ state: "detached" });
    await t.page.locator(".sheet-chart").first().waitFor();
  });

  it("galleriet ruller i et lavt vindu, så alle kortene kan nås", async () => {
    await paste("A1", "Transport\tAntall\nBuss\t12\nBil\t7\nSykkel\t5");
    const before = t.page.viewportSize();
    try {
      await t.page.setViewportSize({ width: 844, height: 390 });
      await goTo("A1:B4");
      await t.page.getByRole("button", { name: "Diagram", exact: true }).click();
      await card("histogram").waitFor();
      await card("histogram").scrollIntoViewIfNeeded();
      // Det siste kortet treffes der det står, også nederst, ikke bare i DOM-en.
      const hit = await card("histogram").evaluate((n) => {
        const box = n.getBoundingClientRect();
        return n.contains(document.elementFromPoint(box.left + box.width / 2, box.bottom - 6));
      });
      assert.ok(hit, "histogramkortet er klippet");
      await t.page.keyboard.press("Escape");
    } finally {
      await t.page.setViewportSize(before);
    }
  });

  it("tittel og akser skrives rett på diagrammet, og typen byttes fra galleriet (D339)", async () => {
    await paste("A1", "År\tElever\n2020\t1200\n2021\t1500");
    await makeChart("A1:B3", "column");
    const chart = t.page.locator(".sheet-chart");
    const field = (name) => chart.getByRole("textbox", { name, exact: true });
    // Aksenavnene er foreslått fra overskriftene, og diagrammet er markert.
    assert.equal(await field("Vannrett akse").inputValue(), "År");
    assert.equal(await field("Loddrett akse").inputValue(), "Elever");
    assert.match((await chart.getAttribute("class")) ?? "", /er-valgt/);
    await field("Tittel").fill("Elever per år");
    await field("Tittel").press("Enter");
    await field("Loddrett akse").fill("Elever (stk)");
    await field("Loddrett akse").press("Tab");
    const stored = async () =>
      (await t.rpc("sheet_view", { row: 0, rows: 1, col: 0, cols: 1 })).charts[0];
    await t.until(async () => (await stored()).y === "Elever (stk)", "aksenavnet er lagret");
    assert.equal((await stored()).title, "Elever per år");
    // Esc angrer det som er skrevet i feltet.
    await field("Tittel").fill("Feil");
    await field("Tittel").press("Escape");
    assert.equal(await field("Tittel").inputValue(), "Elever per år");
    // «Vis verdier» i menyen ⋯.
    await chartMenu("Vis verdier");
    const values = chart.locator("text.sheet-value");
    await values.first().waitFor();
    assert.deepEqual(await values.allTextContents(), ["1200", "1500"]);
    // Med diagrammet markert bytter galleriet typen, og tekstene blir stående.
    await chart.click({ position: { x: 240, y: 150 } });
    await t.page.getByRole("button", { name: "Diagram", exact: true }).click();
    await gallery().getByText("Klikk for å bytte type på det markerte diagrammet.").waitFor();
    await card("line").click();
    await t.until(async () => (await stored()).kind === "line", "linjediagram");
    assert.equal((await stored()).title, "Elever per år");
    assert.equal(await t.page.locator(".sheet-chart").count(), 1);
    const undo = t.page.locator("header").getByRole("button", { name: "Angre" });
    await undo.click();
    await t.until(async () => (await stored()).kind === "column", "angret");
    await chartMenu("Fjern diagram");
    await chart.waitFor({ state: "detached" });
  });

  // iPad sender ikke `contextmenu` ved langt trykk (#259).
  it("langt trykk på et diagram åpner diagrammenyen; et kort trykk og et drag gjør det ikke", async () => {
    await paste("A1", "K\tAntall\nA\t9\nB\t10");
    await makeChart("A1:B3", "column");
    const chart = t.page.locator(".sheet-chart");
    /** En finger på diagrammet: ned, flytt `dx`, vent `ms`, opp og klikket som følger. */
    const touch = (dx, ms) =>
      chart.evaluate(
        async (el, [dx, ms]) => {
          // Nettleseren kjenner ikke en finger testen har laget, og kan ikke fange den.
          el.setPointerCapture = () => {};
          const box = el.getBoundingClientRect();
          const send = (type, x) =>
            el.dispatchEvent(
              new PointerEvent(type, {
                clientX: box.left + 100 + x,
                clientY: box.top + 120,
                bubbles: true,
                pointerId: 21,
                pointerType: "touch",
              }),
            );
          send("pointerdown", 0);
          if (dx) send("pointermove", dx);
          await new Promise((done) => setTimeout(done, ms));
          send("pointerup", dx);
          el.click();
          delete el.setPointerCapture;
        },
        [dx, ms],
      );
    const before = await chartAnchor();
    const menu = t.page.getByRole("menu", { name: "Diagramvalg" });
    await touch(0, 30);
    await t.idle();
    assert.equal(await menu.count(), 0, "et kort trykk åpnet menyen");
    // Et skjelv på 3 px er fortsatt et langt trykk, og diagrammet blir stående.
    await touch(3, 650);
    await menu.waitFor();
    await t.idle();
    assert.deepEqual(await chartAnchor(), before);
    await t.page.keyboard.press("Escape");
    await menu.waitFor({ state: "detached" });
    // Et langsomt drag på noen få piksler er et drag fra diagrammet har begynt å flytte seg.
    await touch(6, 650);
    await t.idle();
    assert.equal(await menu.count(), 0, "et langsomt drag åpnet menyen");
    await touch(200, 650);
    await t.until(async () => (await chartAnchor()).col > before.col, "diagrammet er flyttet");
    assert.equal(await menu.count(), 0, "et drag åpnet menyen");
    await touch(0, 650);
    await t.page.locator('[role="menu"] [data-item="Fjern diagram"]').click();
    await chart.waitFor({ state: "detached" });
  });

  it("holder tallene klar av hverandre i stablede søyler, linjer og sektor", async () => {
    await paste("A1", "K\tEn\tTo\tTre\nA\t90\t1\t2\nB\t10\t10.5\t11");
    for (const [range, kind] of [
      ["A1:D3", "stacked"],
      ["A1:D3", "line"],
      ["A1:D3", "grouped"],
      ["A1:B3", "pie"],
    ])
      await t.rpc("sheet_chart", {
        range,
        kind,
        title: "",
        x: "",
        y: "",
        showValues: true,
        frequency: false,
        valueNote: "",
      });
    if (WEB) await t.app("2D");
    else await t.reload();
    await open();
    const charts = t.page.locator(".sheet-chart");
    await t.until(async () => (await charts.count()) === 4, "fire diagrammer");
    // Den hvite bunnen er plassen tallet tar.
    for (const i of [0, 1, 2]) {
      const boxes = await charts
        .nth(i)
        .locator(".sheet-value-bg")
        .evaluateAll((all) => all.map((n) => n.getBoundingClientRect().toJSON()));
      assert.equal(boxes.length, 6, `diagram ${i}`);
      for (const [j, a] of boxes.entries())
        for (const b of boxes.slice(j + 1))
          assert.ok(
            a.right <= b.left + 0.5 ||
              b.right <= a.left + 0.5 ||
              a.bottom <= b.top + 0.5 ||
              b.bottom <= a.top + 0.5,
            `tall dekker hverandre i diagram ${i}: ${JSON.stringify([a, b])}`,
          );
    }
    const legend = await charts.nth(3).locator("text").allTextContents();
    assert.ok(legend.includes("A · 90%") && legend.includes("B · 10%"), legend.join());
  });

  // Solid 2-grunnlaget (fase1-funn R4): dobbeltklikk redigerer cellen som ble klikket, også med Skift
  // holdt nede (da står den forrige aktive cellen igjen etter pekertrykket).
  it("Skift+dobbeltklikk redigerer cellen som ble klikket", async () => {
    await open();
    await cell("A1").click();
    await t.page.keyboard.type("5");
    await key("Enter");
    await expect("A1", "5");
    await cell("A1").click();
    await t.idle();
    await cell("C3").dblclick({ modifiers: ["Shift"] });
    await editor().waitFor();
    await t.page.keyboard.type("7");
    await key("Enter");
    await expect("C3", "7");
    assert.equal(await copy("A1"), "5", "A1 er urørt");
  });

  it("skriver, regner ut og fyller formler med relative referanser", async () => {
    await open();
    await cell("A1").click();
    for (const value of ["1", "2", "3"]) {
      await t.page.keyboard.type(value);
      await key("Enter");
    }
    await expect("A1:A3", "1\n2\n3");
    await goTo("B1");
    await t.page.keyboard.type("=A1*10");
    await key("Enter");
    await shows("B1", "10");

    // Fyllhåndtaket dras to rader nedover.
    await cell("B1").click();
    const handle = await t.page.locator(".sheet-fill").boundingBox();
    const target = await cell("B3").boundingBox();
    await t.page.mouse.move(handle.x + handle.width / 2, handle.y + handle.height / 2);
    await t.page.mouse.down();
    await t.page.mouse.move(target.x + target.width / 2, target.y + target.height / 2, {
      steps: 4,
    });
    await t.page.mouse.up();
    await expect("B1:B3", "10\n20\n30");
    assert.equal(await copy("B3", true), "=A3*10");
    await shows("B3", "30");

    await goTo("B1:D3");
    await key("Control+r");
    await expect("D1:D3", "1000\n2000\n3000");
    assert.equal(await copy("D3", true), "=C3*10");

    // Formellinjen viser råteksten, F2 redigerer, og Escape forkaster.
    await cell("B2").click();
    await t.until(async () => (await formula().inputValue()) === "=A2*10", "formellinjen");
    await key("F2");
    await t.page.keyboard.type("+1");
    await key("Escape");
    await key("F2");
    await t.page.keyboard.type("+5");
    await key("Enter");
    await shows("B2", "25");

    // Angre virker fra rutenettet.
    await key("Control+z");
    await shows("B2", "20");

    // Merking med tastaturet, Delete tømmer.
    await goTo("A1");
    await key("Shift+ArrowDown");
    await key("Shift+ArrowRight");
    assert.equal(await address().inputValue(), "A1:B2");
    await key("Delete");
    await expect("A1:B3", "\t\n\t\n3\t30");
  });

  it("setter inn referanser ved klikk, og Tab går mot høyre", async () => {
    await open();
    await cell("A1").click();
    await t.page.keyboard.type("4");
    await key("Tab");
    await t.page.keyboard.type("5");
    await key("Tab");
    await t.page.keyboard.type("=");
    await cell("A1").click();
    await t.page.keyboard.type("+");
    await cell("B1").click();
    await key("Enter");
    await shows("C1", "9");
    assert.equal(await copy("C1", true), "=A1+B1");
  });

  const active = (name) =>
    t.until(async () => (await address().inputValue()) === name, `${name} er aktiv celle`);

  it("Enter etter en Tab-rekke går til startkolonnen på neste rad (#62)", async () => {
    await open();
    await cell("B2").click();
    for (const text of ["1", "2", "3"]) {
      await t.page.keyboard.type(text);
      await key("Tab");
    }
    await active("E2");
    await t.page.keyboard.type("4");
    await key("Enter");
    await active("B3");
    assert.equal(await copy("B2:E2"), "1\t2\t3\t4");
    // Neste rad starter en ny rekke fra samme kolonne; Skift+Tab, F2 og Esc hører til den.
    await t.page.keyboard.type("5");
    await key("Tab");
    await key("Tab");
    await key("Shift+Tab");
    await active("C3");
    await key("F2");
    await t.page.keyboard.type("9");
    await key("Escape");
    await t.page.keyboard.type("6");
    await key("Enter");
    await active("B4");
    assert.equal(await copy("B3:C3"), "5\t6");
    // Uten rekke går Enter rett ned, og Skift+Enter opp.
    await key("Enter");
    await active("B5");
    await key("Shift+Enter");
    await active("B4");
  });

  it("piltaster og klikk avslutter en Tab-rekke, også tilbake til samme celle (#62)", async () => {
    await open();
    await cell("A1").click();
    await key("Tab");
    await key("ArrowDown");
    await key("ArrowUp");
    await active("B1");
    await key("Enter");
    await active("B2");
    await cell("A3").click();
    await key("Tab");
    await cell("B3").click();
    await key("Enter");
    await active("B4");
    // Pil under inntasting sender cellen og avslutter rekka.
    await cell("A5").click();
    await key("Tab");
    await t.page.keyboard.type("7");
    await key("ArrowRight");
    await active("C5");
    await key("Enter");
    await active("C6");
    assert.equal(await copy("B5"), "7");
    // Formellinja følger rekka.
    await cell("A7").click();
    await key("Tab");
    await formula().click();
    await t.page.keyboard.type("8");
    await key("Enter");
    await active("A8");
    assert.equal(await copy("B7"), "8");
  });

  it("å slette eller sette inn rader og kolonner avslutter en Tab-rekke (#62)", async () => {
    await open();
    for (const name of ["Slett rad", "Sett inn rad over", "Slett kolonne"]) {
      await cell("A1").click();
      await key("Tab");
      await active("B1");
      await key("Shift+F10");
      await t.page.getByRole("menuitem", { name, exact: true }).click();
      await key("Enter");
      await active("B2");
    }
  });

  it("adressefeltet markeres ved klikk og beholder en ugyldig adresse, med beskjed (#62)", async () => {
    await open();
    const problem = () => t.page.getByRole("alert").filter({ hasText: "Finner ikke" });
    const selected = () =>
      address().evaluate((el) => el.value.slice(el.selectionStart, el.selectionEnd));
    await cell("C4").click();
    await address().click();
    assert.equal(await selected(), "C4");
    await address().click();
    assert.equal(await selected(), "", "neste klikk setter markøren");
    await cell("C4").click();
    await address().click();
    await t.page.keyboard.type("tull");
    await key("Enter");
    await problem().waitFor();
    assert.match(await problem().textContent(), /«tull»/);
    assert.equal(await address().inputValue(), "tull");
    assert.equal(await address().getAttribute("aria-invalid"), "true");
    assert.ok(await address().evaluate((el) => el === document.activeElement));
    // Teksten står også når fokus går ut av feltet, og beskjeden går når den rettes.
    await key("Tab");
    assert.equal(await address().inputValue(), "tull");
    await address().click();
    await t.page.keyboard.type("B2:C3");
    await problem().waitFor({ state: "detached" });
    await key("Enter");
    await active("B2:C3");
    // Esc gir adressen tilbake og cellen fokus.
    await address().fill("A0");
    await key("Enter");
    await problem().waitFor();
    await key("Escape");
    await problem().waitFor({ state: "detached" });
    await active("B2:C3");
    // En annen celle: feltet viser den.
    await address().fill("A0");
    await key("Enter");
    await problem().waitFor();
    await cell("D5").click();
    await problem().waitFor({ state: "detached" });
    await active("D5");
    // Et tomt felt er ingen feil.
    await address().fill("");
    await key("Enter");
    await active("D5");
    assert.equal(await problem().count(), 0);
  });

  it("lar celler følge glidere, og objekter følge celler", async () => {
    await t.type("a = 2");
    await open();
    await cell("A1").click();
    await t.page.keyboard.type("=a*10");
    await key("Enter");
    await shows("A1", "20");

    await panel("CAS");
    await t.page.getByRole("slider", { name: "Glider a" }).fill("3");
    await t.type("b = A1 + 1");
    assert.equal((await t.named("b")).decimalValue.text, "31");
    await open();
    await shows("A1", "30");

    // Cellen endres, og objektet følger. En sirkel gjennom begge avvises.
    await cell("A1").click();
    await t.page.keyboard.type("=b");
    await key("Enter");
    await t.page.getByRole("alert").getByText("sirkel").waitFor();
    await shows("A1", "30");
    await cell("A1").click();
    await t.page.keyboard.type("7");
    await key("Enter");
    await t.until(async () => (await t.named("b")).decimalValue.text === "8", "b = 8");
    assert.equal((await t.rpc("document_state")).dirty, true);
  });

  it("lager punkter av to kolonner og tegner dem", async () => {
    await open();
    await paste("A1", "1\t2\n2\t3\n3\t5");
    await goTo("A1:B3");
    await menu("B2", "Lag liste med punkter");
    const list = await t.until(async () => (await t.named("liste1")) ?? false, "listen");
    assert.deepEqual(await points(list.id), [
      [1, 2],
      [2, 3],
      [3, 5],
    ]);
    // Punktene følger cellene.
    await cell("B3").click();
    await t.page.keyboard.type("-1");
    await key("Enter");
    await t.until(async () => (await points(list.id))[2][1] === -1, "det flyttede punktet");

    await goTo("A1:A3");
    await menu("A2", "Lag liste");
    await t.until(
      async () => (await t.named("liste2"))?.decimalValue?.text === "{1, 2, 3}",
      "tallisten",
    );
  });

  it("viser kontaktfeil i statistikkdialogen og kan hente tall igjen", {
    skip: webSkip("motoren kjører lokalt uten HTTP-kall til /rpc"),
  }, async () => {
    await open();
    await paste("A1", "0\t1\n1\t3\n2\t5\n3\t7");
    await goTo("A1:B4");
    const intercept = async (route) => {
      const { command } = route.request().postDataJSON();
      if (command === "stats_one")
        return route.fulfill({ json: { error: { code: "offline", message: "Frakoblet" } } });
      return route.continue();
    };
    await t.page.route("**/rpc", intercept);
    const dialog = t.page.getByRole("dialog");
    const data = dialog.getByRole("combobox", { name: "Data" });
    try {
      await menu("A1", "Statistikk og regresjon");
      await dialog.getByRole("alert").filter({ hasText: "Frakoblet" }).waitFor();
      await data.selectOption("A1:A4");
      await t.idle();
      assert.match(await dialog.getByRole("alert").innerText(), /Frakoblet/);
    } finally {
      await t.page.unroute("**/rpc", intercept);
    }
    await data.selectOption("B1:B4");
    await dialog.locator('[data-stat="mean"]').waitFor();
    assert.equal(await dialog.getByRole("alert").count(), 0);
  });

  it("sender tallparene til regresjonsflaten, uten egen regresjon i dialogen (D348)", async () => {
    await open();
    // Overskriftene og raden uten tall i begge kolonnene blir ikke med.
    await paste("A1", "x\ty\n0\t1\n1\t3\n2\t5\n3\t7\n4\t");
    await goTo("A1:B6");
    await menu("A1", "Statistikk og regresjon");
    const dialog = t.page.getByRole("dialog");
    // Dialogen viser y-kolonnen for seg, og ingen modell, formel eller kopi til grafikken.
    await t.until(
      async () =>
        (await dialog
          .locator('[data-stat="mean"] dd')
          .textContent()
          .catch(() => "")) === "4",
      "gjennomsnittet av y",
    );
    assert.equal(await dialog.getByRole("combobox", { name: "Data" }).inputValue(), "B1:B6");
    assert.equal(await dialog.getByRole("combobox", { name: "Modell" }).count(), 0);
    assert.equal(await dialog.getByRole("button", { name: "Kopier til grafikk" }).count(), 0);
    assert.equal(await dialog.locator("[data-formula]").count(), 0);
    await dialog.getByRole("button", { name: "Regresjon …", exact: true }).click();
    await dialog.waitFor({ state: "detached" });
    await t.page.locator(".regression-panel").waitFor();
    await t.until(
      async () =>
        (await t.casRows()).some((r) => r.input === "data := {(0, 1), (1, 3), (2, 5), (3, 7)}"),
      "datasettet",
    );
    assert.equal((await t.objects()).filter((o) => o.kind === "function").length, 0);
    // To kolonner uten et eneste tallpar gir en forklaring, ingen tom regresjon.
    await paste("D1", "Buss\t12\nBil\t7");
    await goTo("D1:E2");
    await menu("D1", "Statistikk og regresjon");
    await dialog.getByRole("button", { name: "Regresjon …", exact: true }).click();
    await dialog.getByRole("alert").getByText("Merk to kolonner").waitFor();
  });

  it("legger grafikken rundt tallparene som sendes til regresjonsflaten (E130)", async () => {
    await open();
    await paste("A1", "1\t2.1\n2\t4.3\n3\t6.0\n4\t8.2\n5\t10.1\n6\t12.2");
    await goTo("A1:B6");
    await menu("A1", "Statistikk og regresjon");
    const dialog = t.page.getByRole("dialog");
    await dialog.getByRole("button", { name: "Regresjon …", exact: true }).click();
    await t.page.locator(".regression-panel").waitFor();
    const inside = (b) => b && b.xmin < 1 && b.xmax > 6 && b.ymin < 2.1 && b.ymax > 12.2;
    await t.until(
      async () => inside((await t.rpc("view_state")).graphics),
      "alle punktene i utsnittet",
    );
  });

  it("viser statistikk for én variabel", async () => {
    await open();
    await paste("A1", "2\n4\n4\n4\n5\n5\n7\n9");
    // Kolonneoverskriften merker den brukte delen av kolonnen.
    await t.page.getByRole("columnheader", { name: "A", exact: true }).click();
    await t.page
      .getByRole("toolbar", { name: "Regnearkverktøy" })
      .getByRole("button", { name: "Statistikk" })
      .click();
    const dialog = t.page.getByRole("dialog");
    const value = (name) => dialog.locator(`[data-stat="${name}"] dd`).textContent();
    await dialog.locator('[data-stat="mean"]').waitFor();
    assert.deepEqual(
      await Promise.all(["n", "mean", "median", "stdPopulation", "q1", "q3"].map(value)),
      ["8", "5", "4.5", "2", "4", "6"],
    );
    const histogram = dialog.getByRole("img", { name: "Histogram" });
    await histogram.waitFor();
    // Den felles dialogbredden (520 px) krympet diagrammene til en tredjedel; de skal ha full bredde.
    if (t.page.viewportSize().width >= 800)
      assert.equal(Math.round((await histogram.boundingBox()).width), 352);
    await dialog.getByRole("button", { name: "Lukk" }).last().click();
  });

  it("kopierer og limer inn, setter inn rader og endrer kolonnebredden", async () => {
    await open();
    await paste("A1", "1\t=A1*2\n5");
    // Utklippstavlen etterlignes i siden, så skrivebordets utklippstavle ikke røres.
    const clipboard = async (type, text) => {
      // Det merkede hentes på forhånd; kopiering før det er hentet går en annen vei.
      await t.idle();
      const result = await t.page.evaluate(
        ([type, text]) => {
          const data = new DataTransfer();
          if (text !== null) data.setData("text/plain", text);
          const target = document.querySelector(".sheet-editor");
          target.dispatchEvent(
            new ClipboardEvent(type, { clipboardData: data, bubbles: true, cancelable: true }),
          );
          return data.getData("text/plain");
        },
        [type, text ?? null],
      );
      await t.idle();
      return result;
    };
    await cell("B1").click();
    const wanted = "2";
    const taken = await t.until(async () => (await clipboard("copy")) || false, "kopien");
    assert.equal(taken, wanted);
    await cell("B2").click();
    await clipboard("paste", taken);
    // Innliming fra arket selv flytter referansene.
    await t.until(async () => (await copy("B2", true)) === "=A2*2", "den flyttede formelen");
    await shows("B2", "10");
    // Tekst utenfra limes inn som den står.
    await cell("D1").click();
    // Et tall med desimalkomma blir tekst, med en forklaring og en knapp som gjør det om.
    await clipboard("paste", "x\ty\r\n1,5\t2\r\n");
    await expect("D1:E2", "x\ty\n1,5\t2");
    await t.page.getByText("Tall satt inn som tekst: 1.").waitFor();
    await t.press(t.page.getByRole("button", { name: "Gjør om til tall med punktum" }));
    await expect("D1:E2", "x\ty\n1.5\t2");

    await menu("A1", "Sett inn rad over");
    await expect("A1:B3", "\t\n1\t2\n5\t10");
    assert.equal(await copy("B2", true), "=A2*2");
    await menu("A1", "Slett rad");
    await expect("A1:B2", "1\t2\n5\t10");

    const before = await cell("B1").boundingBox();
    const grip = await t.page.locator(".sheet-columns .sheet-resize").first().boundingBox();
    await t.page.mouse.move(grip.x + grip.width / 2, grip.y + grip.height / 2);
    await t.page.mouse.down();
    await t.page.mouse.move(grip.x + grip.width / 2 + 40, grip.y + grip.height / 2, { steps: 4 });
    await t.page.mouse.up();
    await t.until(async () => (await cell("B1").boundingBox()).x === before.x + 40, "bredden");
    assert.deepEqual((await t.rpc("sheet_view", { row: 0, rows: 1, col: 0, cols: 1 })).widths, [
      [0, 126],
    ]);
  });

  it("holder rutenettet virtuelt og flytter utsnittet til cellen", async () => {
    await open();
    const rows = Array.from({ length: 3000 }, (_, i) => String(i + 1)).join("\n");
    await paste("A1", rows);
    assert.ok((await t.page.locator(".sheet-cell").count()) < 3000);
    await goTo("A3000");
    await shows("A3000", "3000");
    assert.equal(await cell("A1").count(), 0);
    await key("Control+ArrowUp");
    await shows("A1", "1");
  });

  it("E44 varsler hvilke formler som ikke ble med ved eksport", async () => {
    await paste("A1", "=Hvis(1>0;sin(1);0)\t=1+2\t=cos(1)");
    await t.rpc("test_set_dialog_path", { name: "formler.xlsx" });
    await exportAs("XLSX");
    await t.page.getByText(/ble ikke med i Excel-filen.*: A1, C1/).waitFor();
    // I webappen kommer meldingen før nettleseren har skrevet nedlastingen til disk.
    await t.until(() => existsSync(join(t.work, "formler.xlsx")), "Excel-filen");
  });

  it("eksporterer og åpner XLSX med formler", async () => {
    await paste("A1", "4\t=A1*3");
    const tools = t.page.getByRole("toolbar", { name: "Regnearkverktøy" });
    await t.rpc("test_set_dialog_path", { name: "ut.xlsx" });
    await exportAs("XLSX");
    await t.until(() => existsSync(join(t.work, "ut.xlsx")), "Excel-filen");
    assert.equal(readFileSync(join(t.work, "ut.xlsx")).subarray(0, 2).toString(), "PK");
    await goTo("A4");
    await tools.getByRole("button", { name: "Fil", exact: true }).click();
    await t.page.getByRole("menuitem", { name: "Importer CSV / XLSX …" }).click();
    await shows("B4", "12");
    assert.equal(await copy("B4", true), "=A4*3");
  });

  it("fullt ark: alle celler følger A1, og markering og rulling går uten Solid-diagnoser (S11)", async () => {
    // `e2e:dev` gjør HUGE_FAN_OUT og andre diagnoser til feil; arket fyller hele vinduet.
    await t.page.setViewportSize({ width: 2560, height: 1440 });
    await open();
    const line = (r) =>
      Array.from({ length: 40 }, (_, c) => (r === 0 && c === 0 ? "1" : `=$A$1+${r * 40 + c}`));
    await paste("A1", Array.from({ length: 300 }, (_, r) => line(r).join("\t")).join("\n"));
    await shows("B1", "2");
    await cell("A1").click();
    await formula().fill("2");
    await key("Enter");
    await shows("B1", "3");
    await key("Control+a");
    await goTo("AN300");
    await shows("AN300", String(2 + 299 * 40 + 39));
    await key("Control+Home");
    await shows("A1", "2");
  });

  it("leser CSV med semikolon, skriver med komma og punktum, og lagrer arket i dokumentet", async () => {
    writeFileSync(join(t.work, "inn.csv"), "navn;verdi\r\npi;3.14\r\n");
    await open();
    const tools = t.page.getByRole("toolbar", { name: "Regnearkverktøy" });
    await t.rpc("test_set_dialog_path", { name: "inn.csv" });
    await tools.getByRole("button", { name: "Fil", exact: true }).click();
    await t.page.getByRole("menuitem", { name: "Importer CSV / XLSX …" }).click();
    await shows("B2", "3.14");
    await t.rpc("test_set_dialog_path", { name: "ut.csv" });
    assert.equal(await t.page.getByRole("button", { name: "Vis grafikken" }).count(), 1);
    await exportAs("CSV");
    // Filen leses først når kommandoen er ferdig, så den ikke leses halvskrevet.
    await t.until(() => existsSync(join(t.work, "ut.csv")), "filen");
    const written = readFileSync(join(t.work, "ut.csv"), "utf8");
    assert.equal(written, "﻿navn,verdi\r\npi,3.14\r\n");

    await t.rpc("test_set_dialog_path", { name: "ark.setika" });
    assert.equal((await t.rpc("save", {})).done, true);
    await t.rpc("new_document");
    assert.equal(await copy("A1:B2"), "\t\n\t");
    await t.rpc("open", {});
    assert.equal(await copy("A1:B2"), "navn\tverdi\npi\t3.14");
  });

  // R7: én kolonne med desimalkomma uten overskrift leses som to kolonner, men det er en melding
  // og ikke en feil, og knappen leser kommaet som desimaltegn.
  it("leser komma som desimaltegn fra meldingen om delte tall", async () => {
    writeFileSync(join(t.work, "komma.csv"), "5,5\r\n6,05\r\n");
    await open();
    const tools = t.page.getByRole("toolbar", { name: "Regnearkverktøy" });
    await t.rpc("test_set_dialog_path", { name: "komma.csv" });
    await tools.getByRole("button", { name: "Fil", exact: true }).click();
    await t.page.getByRole("menuitem", { name: "Importer CSV / XLSX …" }).click();
    await shows("B2", "5");
    const notice = t.page.locator(".sheet p.hint[role=status]");
    await notice.waitFor();
    assert.equal(await t.page.locator(".sheet p.error").count(), 0);
    await notice.getByRole("button", { name: "Les komma som desimaltegn" }).click();
    await shows("A2", "6.05");
    assert.equal(await copy("A1:B2"), "5.5\t\n6.05\t");
    await notice.waitFor({ state: "detached" });
  });

  // R3 T1-G-1/T3-G-1: det som står i formellinjen uten Enter, skal med i fila ved Ctrl+S.
  it("lagrer det som står i formellinjen uten Enter", async () => {
    await open();
    await cell("A1").click();
    await formula().click();
    await formula().fill("731");
    await t.idle();
    await t.rpc("test_set_dialog_path", { name: "formellinje.setika" });
    await t.page.keyboard.press("Control+s");
    // Kvitteringen, ikke tittelen: webappen gir ikke dokumentet navnet på fila (V2).
    await t.page
      .getByRole("status")
      .getByText(/^Lagret «/)
      .waitFor();
    assert.equal((await t.rpc("document_state")).dirty, false, "lagret etter Ctrl+S");
    // Markøren står fortsatt i formellinjen, og det som skrives videre, kommer med, også i
    // webappen, der spørsmålet om nedlastingen er en beskjed som ikke tar fokus (E36 (5)).
    await formula().pressSequentially("5");
    await key("Enter");
    await expect("A1", "7315");
    // Fila har det som stod i formellinjen ved Ctrl+S.
    await t.rpc("new_document");
    await t.rpc("open", {});
    assert.equal(await copy("A1"), "731");
  });

  // R3 T1-G-1: et lagret dokument lukkes rett ut av skallet, med mindre grensesnittet skal sjekkes.
  it("lukking med en celle som ikke er sendt: cellen sendes først, og spørsmålet kommer", {
    skip: webSkip("lukking er nettleserens beforeunload"),
  }, async () => {
    await open();
    assert.equal(await t.rpc("test_close_check"), true, "skallet sjekker grensesnittet");
    await cell("A1").click();
    await formula().click();
    await formula().fill("42");
    await t.idle();
    assert.equal((await t.rpc("document_state")).dirty, false);
    // Som skallet ber om lukking når dokumentet i motoren er lagret (`on_close` i src-tauri).
    await t.page.evaluate(() =>
      window.dispatchEvent(new CustomEvent("setika:close-requested", { detail: { verify: true } })),
    );
    const ask = t.page.getByRole("dialog", { name: "Lagre endringene?" });
    await ask.waitFor();
    await expect("A1", "42");
    await ask.getByRole("button", { name: "Avbryt", exact: true }).click();
  });

  it("lager verditabell for f(x) = x^2 og følger glidere", async () => {
    await t.type("f(x) = x^2");
    await t.typeWithSliders("g(x) = a x");
    await panel("Verditabell");
    const table = t.page.getByRole("table", { name: "Verditabell" });
    const rows = () =>
      table
        .locator("tbody tr")
        .evaluateAll((all) =>
          all.map((row) => [...row.children].map((c) => c.textContent).join(" ")),
        );
    const expectRows = (wanted, what) =>
      t.until(async () => JSON.stringify(await rows()) === JSON.stringify(wanted), what);
    await t.page.getByRole("textbox", { name: "Start" }).fill("-2");
    await t.page.getByRole("textbox", { name: "Slutt" }).fill("2");
    await expectRows(["-2 4 -2", "-1 1 -1", "0 0 0", "1 1 1", "2 4 2"], "tabellen");
    const a = await t.rowSlider("a");
    await t.rpc("set_slider", { id: a.id, value: 3, gesture: null });
    // Glideren flyttes utenom grensesnittet; en ny verdi i feltet henter tabellen på nytt.
    await t.page.getByRole("textbox", { name: "Steg" }).fill("2");
    await expectRows(["-2 4 -6", "0 0 0", "2 4 6"], "glideren");
    await t.page.getByRole("checkbox", { name: "g(x)" }).uncheck();
    await expectRows(["-2 4", "0 0", "2 4"], "bare f");
  });

  it("oppdaterer regnearket og tabellen mens glideren flyttes", async () => {
    await t.type("fart := 2");
    await t.type("g(x) = fart*x");
    await open();
    await cell("A1").click();
    await t.page.keyboard.type("=fart*10");
    await key("Enter");
    await shows("A1", "20");
    await panel("Verditabell");
    const table = t.page.getByRole("table", { name: "Verditabell" });
    const last = () => table.locator("tbody tr").last().locator("td").textContent();
    await t.until(async () => (await last()) === "10", "g(5) = 10");
    // Glideren står i CAS-loggen; regnearket og tabellen følger den når de kommer fram igjen.
    await panel("CAS");
    await t.page.getByRole("slider", { name: "Glider fart" }).fill("3");
    await panel("Verditabell");
    await t.until(async () => (await last()) === "15", "g(5) = 15");
    await open();
    await shows("A1", "30");
  });

  it("tegner punktene i den manuelle tabellen", async () => {
    await panel("Verditabell");
    await t.page.getByRole("button", { name: "Punkter", exact: true }).click();
    const field = (axis, row) => t.page.getByRole("textbox", { name: `${axis} i rad ${row}` });
    await field("x", 1).fill("1");
    await field("y", 1).fill("2.5");
    await field("y", 1).press("Enter");
    const list = await t.until(async () => (await t.named("liste1")) ?? false, "listen");
    assert.deepEqual(await points(list.id), [[1, 2.5]]);
    await field("x", 2).fill("-2");
    await field("y", 2).fill("1");
    await field("y", 2).press("Enter");
    await t.until(async () => (await points(list.id)).length === 2, "to punkter");
    await t.page.getByRole("button", { name: "Fjern rad 1" }).click();
    await t.until(async () => (await points(list.id)).length === 1, "ett punkt");
    // Angring i dokumentet vises i tabellen.
    await t.page.locator("header").getByRole("button", { name: "Angre" }).click();
    await t.until(async () => (await field("x", 1).inputValue()) === "1", "angringen");
  });
});
