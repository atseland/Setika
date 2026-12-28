// Besvarelsen (B9 fase 3, D341, docs/besvarelse.md U2, P4, P5, K8, K9): svaret skrives i
// besvarelsesflaten og overlever oppgavebytte uten at feltet forlates, et slettet merke gir «Svar
// uten deloppgave», ●/○ kan angres, og figuren kan justeres.
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { join } from "node:path";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("Besvarelsen", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const sheet = () => t.page.locator(".answer-sheet");
  const openSheet = async () => {
    await t.page.getByRole("button", { name: "Besvarelse", exact: true }).click();
    await sheet().waitFor();
    await t.idle();
  };
  /** Tilbake til «Arbeid»: arbeidet under flaten tar ikke imot noe mens Besvarelse står (inert). */
  const toWork = async () => {
    await t.page.getByRole("button", { name: "Arbeid", exact: true }).click();
    await sheet().waitFor({ state: "detached" });
    await t.idle();
  };
  /** «Juster» på den første figuren, når figuren i dialogen er tegnet (nb, nn eller en). */
  const juster = async () => {
    const figures = sheet().locator(".answer-figure");
    await figures.getByRole("button", { name: /^(Juster|Adjust)$/ }).click();
    const dialog = t.page.locator("dialog.answer-adjust");
    await dialog.locator(".answer-adjust-view img").waitFor();
    await t.idle();
    return dialog;
  };
  /** Svarfeltet til `letter` i oppgave nr. `task` (fra 0); flaten viser alle oppgavene. */
  const field = (letter, task = 0) =>
    sheet()
      .locator(".answer-task")
      .nth(task)
      .getByRole("textbox", { name: `Svar på ${letter})`, exact: true });
  /** Teksten i svarfeltet (et contenteditable-felt, ikke textarea). */
  const shownIn = (letter, task = 0) => field(letter, task).innerText();
  /** Oppgave nr. `task` slik besvarelsen har den (`delivery_view`). */
  const taskView = async (task = 0) => (await t.rpc("delivery_view")).tasks[task];
  const sectionOf = async (letter, task = 0) =>
    (await taskView(task))?.sections.find((s) => s.letter === letter);
  const answerOf = async (letter, task = 0) => (await sectionOf(letter, task))?.answer;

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
  const tabs = () => t.page.getByRole("tablist", { name: "Oppgave", exact: true });
  const tab = (name) => tabs().getByRole("tab", { name, exact: true });
  const dots = (name) => tab(name).locator(".task-missing").count();
  const focused = () =>
    t.page.evaluate(() => document.activeElement?.getAttribute("aria-label") ?? null);

  /**
   * Hold igjen svarene til motoren (`answer_set`) til `release` kalles. `arrived` venter på det
   * første. Mens et kall holdes, blir grensesnittet ikke ledig.
   */
  async function holdAnswers() {
    let release;
    let found;
    const gate = new Promise((done) => (release = done));
    const first = new Promise((done) => (found = done));
    await t.page.route("**/rpc", async (route) => {
      if (JSON.parse(route.request().postData()).command === "answer_set") {
        found();
        await gate;
      }
      await route.continue();
    });
    const arrived = () =>
      Promise.race([
        first,
        new Promise((_, failed) =>
          setTimeout(() => failed(new Error("svaret kom aldri")), 30_000).unref(),
        ),
      ]);
    return { release, arrived };
  }

  it("feltet står og beholder fokus mens svaret sendes", async () => {
    await t.casTypeAll("a)", "2 + 3");
    await openSheet();
    await field("a").click();
    await t.page.keyboard.type("Summen");
    // Lenger enn pausen før sending; flaten henter besvarelsen på nytt etterpå.
    await t.until(async () => (await answerOf("a")) === "Summen", "sendt");
    await t.idle();
    await t.page.keyboard.type(" er 5.");
    assert.equal(await shownIn("a"), "Summen er 5.");
    assert.equal(
      await t.page.evaluate(() => document.activeElement?.getAttribute("aria-label")),
      "Svar på a)",
      "markøren er i feltet",
    );
  });

  // E26: feilen under feltet er motorens melding på norsk, aldri «[object Object]».
  const answerError = () => sheet().locator(".answer-error");

  it("et svar motoren avviser, får motorens melding under feltet", async () => {
    await t.casTypeAll("a)", "2 + 3");
    await openSheet();
    await field("a").fill("x".repeat(20_001));
    await answerError().waitFor();
    assert.match(await answerError().innerText(), /^Svaret er for langt, høyst 20\D?000 tegn$/);
    // Rettet svar sendes og fjerner meldingen; ellers venter et utkast som stopper neste test.
    await field("a").fill("Kort");
    await t.until(async () => (await answerOf("a")) === "Kort", "sendt");
    await answerError().waitFor({ state: "detached" });
  });

  it("en avvisning uten kjent form gir den generelle meldingen, ikke «[object Object]»", async () => {
    await t.casTypeAll("a)", "2 + 3");
    await openSheet();
    await t.page.route("**/rpc", async (route) => {
      if (JSON.parse(route.request().postData()).command !== "answer_set") return route.fallback();
      await route.fulfill({ json: { error: { reason: "ukjent" } } });
    });
    try {
      await field("a").fill("Svar");
      await answerError().waitFor();
      const text = await answerError().innerText();
      assert.doesNotMatch(text, /object/);
      assert.match(text, /^Noe gikk galt i Setika/);
    } finally {
      await t.page.unrouteAll({ behavior: "wait" });
    }
    await field("a").fill("Svar.");
    await t.until(async () => (await answerOf("a")) === "Svar.", "sendt");
    await answerError().waitFor({ state: "detached" });
  });

  it("svaret som ikke er sendt ennå, kommer med i fila som lagres", async () => {
    await t.casTypeAll("a)", "2 + 3");
    await openSheet();
    await t.rpc("test_set_dialog_path", { name: "svar.setika" });
    const held = await holdAnswers();
    await field("a").click();
    await t.page.keyboard.type("Lagret svar");
    // Rett til lagring fra feltet; svaret er ennå ikke hos motoren.
    await t.page.keyboard.press("Control+s");
    await held.arrived();
    assert.equal(existsSync(join(t.work, "svar.setika")), false, "lagringen venter på svaret");
    held.release();
    await t.until(async () => existsSync(join(t.work, "svar.setika")), "fila");
    await t.until(async () => !(await t.rpc("document_state")).dirty, "lagret");
    // Fila åpnes i et nytt dokument; svaret i feltet kommer derfra, ikke fra økta.
    await t.page.unrouteAll({ behavior: "ignoreErrors" });
    await t.rpc("new_document");
    await t.reload();
    await t.page.keyboard.press("Control+o");
    await t.until(async () => (await sectionOf("a")) !== undefined, "fila er åpnet");
    if (!(await sheet().count())) await openSheet();
    await t.until(async () => (await shownIn("a")) === "Lagret svar", "svaret fra fila");
  });

  it("tekst skrevet mens et oppgavebytte venter på svaret, går ikke tapt", async () => {
    await t.casTypeAll("a)", "2 + 3");
    await openSheet();
    const held = await holdAnswers();
    await field("a").click();
    await t.page.keyboard.type("Først");
    await t.page.getByRole("button", { name: "Ny oppgave", exact: true }).click();
    await held.arrived();
    // Byttet venter på svaret; feltet tar ikke imot mer så lenge.
    assert.equal(
      await field("a").getAttribute("contenteditable"),
      "false",
      "feltet er stengt under byttet",
    );
    // Feltet kan ikke få fokus nå; tegnene skal ikke treffe «Ny oppgave», som har fokus etter klikket.
    await t.page.evaluate(() => document.activeElement?.blur?.());
    await field("a").focus();
    await t.page.keyboard.type(" og mer");
    const shown = await shownIn("a");
    held.release();
    await t.until(async () => (await tabs().getByRole("tab").count()) === 2, "den nye oppgaven");
    await t.idle();
    await tab("Oppgave 1").click();
    await t.idle();
    // Det feltet viste før byttet, er det som står i oppgaven.
    await t.until(async () => (await shownIn("a")) === shown, "svaret tilbake");
    assert.equal(await answerOf("a"), shown);
    assert.equal(shown, "Først");
  });

  it("besvarelsen legger seg over arbeidet i alle arbeidsområdene", async () => {
    await t.casTypeAll("a)", "1 + 1");
    await openSheet();
    const work = t.page.locator(".body > .content");
    for (const name of ["3D", "Regneark", "Python", "Sannsynlighet", "Kalkulator", "2D"]) {
      await t.app(name);
      await t.idle();
      assert.ok(await sheet().isVisible(), `besvarelsen i ${name}`);
      assert.ok(await field("a").isVisible(), `svarfeltet i ${name}`);
      assert.equal(await work.getAttribute("inert"), "", `arbeidet under er inert i ${name}`);
    }
    // «Arbeid» lukker den overalt.
    await toWork();
    assert.equal(await work.getAttribute("inert"), null, "arbeidet tar imot igjen");
  });

  it("svaret står der etter oppgavebytte, også når feltet ikke ble forlatt", async () => {
    await t.casTypeAll("a)", "2 + 3");
    await openSheet();
    await t.until(async () => (await dots("Oppgave 1")) === 1, "prikken på fanen");
    assert.match(await sheet().locator(".delivery-missing").innerText(), /Oppgave 1: mangler a\)/);
    await sheet().locator(".answer-task").first().locator(".answer-missing").waitFor();
    await field("a").click();
    await t.page.keyboard.type("Summen er 5.");
    // Rett til en ny oppgave, før svaret er sendt av seg selv.
    await t.page.getByRole("button", { name: "Ny oppgave", exact: true }).click();
    await t.until(async () => (await tabs().getByRole("tab").count()) === 2, "den nye oppgaven");
    await t.idle();
    // Flaten viser begge oppgavene; den nye har ingen deloppgaver.
    const fresh = sheet().locator(".answer-task").nth(1);
    await fresh.locator(".answer-none").waitFor();
    assert.equal(await fresh.locator(".answer-section:not([data-letter=''])").count(), 0);
    await tab("Oppgave 1").click();
    await t.idle();
    await t.until(async () => (await shownIn("a")) === "Summen er 5.", "svaret tilbake");
    assert.equal(await dots("Oppgave 1"), 0, "ingen prikk når svaret står");
    assert.equal(await sheet().locator(".answer-missing").count(), 0, "ikke «Mangler svar»");
    assert.equal(await answerOf("a"), "Summen er 5.");
  });

  it("et slettet merke gir «Svar uten deloppgave», som kan slettes og angres", async () => {
    await t.casTypeAll("a)", "1 + 1");
    await openSheet();
    await field("a").fill("To.");
    await t.idle();
    await t.until(async () => (await answerOf("a")) === "To.", "svaret i motoren");
    // Merket slettes i motoren; neste rad (skrevet i «Arbeid») henter det nye bildet.
    await t.rpc("cas_delete", { row: 1 });
    await toWork();
    await t.casType("2 + 2");
    await openSheet();
    const orphan = sheet().locator(".answer-orphan");
    await orphan.waitFor();
    const said = await orphan.innerText();
    assert.match(said, /Svar uten deloppgave \(a\)/);
    assert.match(said, /^To\.$/m, "svaret står under overskriften");
    await orphan.getByRole("button", { name: "Slett", exact: true }).click();
    await t.until(async () => (await orphan.count()) === 0, "svaret er slettet");
    await t.page.locator(".toast-action", { hasText: "Angre" }).click();
    await t.idle();
    await t.until(async () => (await taskView()).orphans.length === 1, "svaret tilbake i motoren");
    await orphan.waitFor();
  });

  it("«Angre» etter sletting trekkes når noe nytt er skrevet for bokstaven", async () => {
    await t.casTypeAll("a)", "1 + 1");
    await openSheet();
    await field("a").fill("Gammelt");
    await t.idle();
    await t.until(async () => (await answerOf("a")) === "Gammelt", "svaret i motoren");
    await t.rpc("cas_delete", { row: 1 });
    await toWork();
    await t.casType("2 + 2");
    await openSheet();
    const orphan = sheet().locator(".answer-orphan");
    await orphan.getByRole("button", { name: "Slett", exact: true }).click();
    const undo = t.page.locator(".toast-action", { hasText: "Angre" });
    await undo.waitFor();
    // Merket kommer tilbake, og eleven skriver et nytt svar før beskjeden er borte.
    await toWork();
    await t.casType("a)");
    await openSheet();
    assert.equal(await undo.count(), 1, "tilbudet står ennå");
    await field("a").fill("Nytt");
    await t.until(async () => (await answerOf("a")) === "Nytt", "det nye svaret i motoren");
    // Beskjeden ville ellers stått i over 10 s; tilbudet er trukket med en gang.
    assert.equal(await undo.count(), 0, "tilbudet er trukket");
  });

  it("feltet følger bokstaven: får plassen en annen bokstav, står ikke markøren der", async () => {
    await t.casTypeAll("a)", "1 + 1", "b)", "2 + 2");
    await openSheet();
    const held = await holdAnswers();
    await field("a").click();
    await t.page.keyboard.type("Svar");
    await held.arrived();
    // Merket får en annen bokstav mens svaret er underveis; svaret hører fortsatt til a.
    await t.rpc("cas_eval", { row: 1, text: "c)", mode: "exact" });
    held.release();
    await sheet().locator(".answer-orphan").waitFor();
    await t.idle();
    assert.notEqual(await focused(), "Svar på c)", "markøren står ikke i c-feltet");
    const view = await taskView();
    assert.deepEqual(
      view.orphans.map((o) => [o.letter, o.text]),
      [["a", "Svar"]],
    );
    assert.equal(view.sections.find((s) => s.letter === "c")?.answer, "");
  });

  it("●/○ endres med ett klikk og kan angres", async () => {
    await t.casTypeAll("1 + 1", "1/0");
    await openSheet();
    const toggles = sheet().locator(".answer-toggle");
    const pressed = async () =>
      Promise.all([0, 1].map((i) => toggles.nth(i).getAttribute("aria-pressed")));
    const pressedAre = (wanted, what) =>
      t.until(async () => JSON.stringify(await pressed()) === JSON.stringify(wanted), what);
    // Regelen: rader med feil er ute, resten inne.
    await pressedAre(["true", "false"], "regelen");
    await toggles.nth(0).click();
    await pressedAre(["false", "false"], "rad 1 ute");
    // Ctrl+Z og Ctrl+Y angrer i Besvarelse også, med fokus på knappen (E122).
    await toggles.nth(0).focus();
    await t.page.keyboard.press("Control+z");
    await pressedAre(["true", "false"], "angret");
    await t.page.keyboard.press("Control+y");
    await pressedAre(["false", "false"], "gjort om");
    // Med tastaturet står fokus på knappen etter trykket.
    await toggles.nth(1).focus();
    await t.page.keyboard.press("Enter");
    await pressedAre(["false", "true"], "rad 2 inne");
    await t.idle();
    assert.equal(await focused(), "Ta rad 2 ut av besvarelsen", "fokus på knappen");
    // Raden viser det nye når den er skrevet om.
    await toWork();
    await t.casField(1).fill("3 + 3");
    await t.casField(1).press("Enter");
    await t.until(async () => (await t.casRows())[0]?.output?.text === "6", "rad 1 regnet");
    await openSheet();
    const first = sheet().locator(".d-row").first();
    await t.until(
      async () =>
        /3\s*\+\s*3/.test(await first.innerText()) && (await first.innerText()).includes("6"),
      "rad 1 skrevet om",
    );
  });

  it("figuren vises for deloppgaven, og utsnittet kan justeres og lagres", async () => {
    await t.casTypeAll("a)", "A := (1, 2)", "b)", "3 + 4");
    await openSheet();
    const figures = sheet().locator(".answer-figure");
    await t.until(async () => (await figures.count()) === 1, "én figur");
    await sheet()
      .locator('.answer-section[data-letter="a"] .answer-figure .d-figure[role=img] > svg')
      .waitFor();
    await figures.getByRole("button", { name: "Juster", exact: true }).click();
    const dialog = t.page.getByRole("dialog", { name: "Juster figuren til a)" });
    await dialog.waitFor();
    await dialog.locator(".answer-adjust-view img").waitFor();
    // #61: figurfeltet står helt inne i dialogen, med figurens sideforhold 340 × 255.
    const view = dialog.locator(".answer-adjust-view");
    const [outer, inner] = [await dialog.boundingBox(), await view.boundingBox()];
    assert.ok(
      inner.x >= outer.x && inner.x + inner.width <= outer.x + outer.width + 0.5,
      `${JSON.stringify(inner)} i ${JSON.stringify(outer)}`,
    );
    assert.ok(Math.abs(inner.width / inner.height - 340 / 255) < 0.02, JSON.stringify(inner));
    // Et drag på en fjerdedel av utsnittets bredde flytter utsnittet en fjerdedel av bredden.
    // Utsnittet (340 px) står i feltet med en ramme på 24 px på hver side (#108).
    const plot = (inner.width * 340) / 388;
    const before = await t.rpc("answer_figure", { letter: "a", widthPx: 340, heightPx: 255 });
    const span = before.bounds.xmax - before.bounds.xmin;
    const at = { x: inner.x + inner.width / 2, y: inner.y + inner.height / 2 };
    await t.page.mouse.move(at.x, at.y);
    await t.page.mouse.down();
    await t.page.mouse.move(at.x + plot / 4, at.y, { steps: 4 });
    await t.page.mouse.up();
    await dialog.getByRole("button", { name: "Ferdig", exact: true }).click();
    await t.idle();
    const dragged = await t.rpc("answer_figure", { letter: "a", widthPx: 340, heightPx: 255 });
    const moved = before.bounds.xmin - dragged.bounds.xmin;
    assert.ok(Math.abs(moved - span / 4) < span * 0.03, `${moved} av ${span}`);
    await figures.getByRole("button", { name: "Juster", exact: true }).click();
    await dialog.locator(".answer-adjust-view img").waitFor();
    await dialog.getByRole("button", { name: "Zoom ut", exact: true }).click();
    await t.idle();
    await dialog.getByRole("button", { name: "Ferdig", exact: true }).click();
    await t.idle();
    const figure = await t.rpc("answer_figure", { letter: "a", widthPx: 132, heightPx: 104 });
    assert.equal(figure.adjusted, true, "utsnittet er lagret");
  });

  // #108: grafen i «Juster» følger musen nøyaktig ved drag, og punktet under musen står stille ved
  // rullezoom, både når figuren har marg rundt utsnittet og når den ikke har det.
  it("grafen i «Juster» følger musen, med og uten marg", async () => {
    await t.page.setViewportSize({ width: 1280, height: 800 });
    await t.casTypeAll("a)", "f(x) := x^2");
    await openSheet();
    /** Skjermposisjonen til y-aksen i figuren som vises: SVG-en legges oppå bildet og måles. */
    const axisX = (dialog) =>
      dialog.locator(".answer-adjust-view img").evaluate((img) => {
        const box = img.getBoundingClientRect();
        const copy = document.createElement("div");
        copy.style.cssText = `position:fixed;left:${box.left}px;top:${box.top}px;width:${box.width}px;height:${box.height}px;opacity:0;pointer-events:none`;
        copy.innerHTML = decodeURIComponent(img.src.slice(img.src.indexOf(",") + 1));
        const svg = copy.querySelector("svg");
        svg.setAttribute("width", "100%");
        svg.setAttribute("height", "100%");
        document.body.append(copy);
        const axis = [...copy.querySelectorAll('path[stroke="#152936"]')].find((path) =>
          /^M([\d.]+) [\d.-]+L\1 /.test(path.getAttribute("d")),
        );
        const r = axis.getBoundingClientRect();
        copy.remove();
        return {
          x: r.x + r.width / 2,
          box: svg.getAttribute("viewBox"),
          framed: !svg.getAttribute("viewBox").startsWith("0 0 "),
        };
      });
    const changed = async (dialog, from) => {
      await t.until(async () => (await axisX(dialog)).x !== from, "figuren er tegnet på nytt");
      await t.idle();
      return axisX(dialog);
    };
    for (const [bounds, framed] of [
      [{ xmin: -7, xmax: 7, ymin: -1.6, ymax: 5.05 }, true],
      [{ xmin: -9, xmax: 9, ymin: -7, ymax: 7 }, false],
    ]) {
      await t.rpc("answer_set_figure", { letter: "a", bounds });
      await t.reload();
      await openSheet();
      const dialog = await juster();
      const view = await dialog.locator(".answer-adjust-view").boundingBox();
      const start = await axisX(dialog);
      assert.equal(start.framed, framed, JSON.stringify(bounds));
      const y = view.y + view.height / 2;
      await t.page.mouse.move(start.x - 40, y);
      await t.page.mouse.down();
      await t.page.mouse.move(start.x + 40, y, { steps: 4 });
      await t.page.mouse.up();
      const dragged = await changed(dialog, start.x);
      assert.ok(Math.abs(dragged.x - start.x - 80) < 1, `drag 80 px: ${start.x} → ${dragged.x}`);
      // Rull ut 120 px til høyre for aksen: avstanden til aksen blir 1.1 ganger kortere.
      const mouse = dragged.x + 120;
      await t.page.mouse.move(mouse, y);
      await t.page.mouse.wheel(0, 100);
      const zoomed = await changed(dialog, dragged.x);
      assert.ok(
        Math.abs(mouse - zoomed.x - 120 / 1.1) < 1,
        `zoom om ${mouse}: aksen ${dragged.x} → ${zoomed.x}, ${dragged.box} → ${zoomed.box}`,
      );
      await t.page.keyboard.press("Escape");
      await dialog.waitFor({ state: "detached" });
    }
  });

  // #108, #110: aksetallene i figuren vises helt og står ikke oppå «y», i besvarelsen og i
  // «Juster» (samme figur som PDF-en, `answer_figure`).
  it("aksetallene i figuren vises helt og står ikke oppå aksenavnet", async () => {
    await t.page.setViewportSize({ width: 1280, height: 800 });
    await t.casTypeAll("a)", "f(x) := x^2");
    await openSheet();
    const inline = sheet().locator('.answer-section[data-letter="a"] .d-figure[role=img] > svg');
    await inline.waitFor();
    /** Tekstene i SVG-en (målt i nettleseren, i viewBox-enheter) som ikke står helt inne eller står
     * oppå et aksenavn. */
    const crowded = (svg) => {
      const view = svg.viewBox.baseVal;
      const boxes = [...svg.querySelectorAll("text")].map((el) => ({
        text: el.textContent,
        box: (({ x, y, width, height }) => ({ x, y, width, height }))(el.getBBox()),
      }));
      const names = boxes.filter((b) => /^[a-z]$/.test(b.text) && b.text !== "f");
      const numbers = boxes.filter((b) => /^[−-]?[\d.·^]+$/.test(b.text));
      const apart = (a, b) =>
        a.x + a.width <= b.x ||
        b.x + b.width <= a.x ||
        a.y + a.height <= b.y ||
        b.y + b.height <= a.y;
      // Sifrene har ingen nedstrek: boksen er skriftens, så bunnen kan gå litt under bildet. Et tall
      // ved kanten får marg: viewBoxen er større enn utsnittet.
      const whole = ({ x, y, width, height }) =>
        x >= view.x &&
        y >= view.y &&
        x + width <= view.x + view.width &&
        y + height * 0.8 <= view.y + view.height;
      const wrong = numbers
        .filter((n) => !whole(n.box) || names.some((name) => !apart(name.box, n.box)))
        .map((n) => `${n.text} ${JSON.stringify(n.box)}`);
      // Med marg står utsnittet (det indre bildet) i 340 × 255 viewBox-enheter, så rutenettet
      // står ved tallene sine.
      const inner = svg.querySelector(":scope > svg");
      if (inner) {
        const [outer, plot] = [svg.getBoundingClientRect(), inner.getBoundingClientRect()];
        // `meet`: viewBoxen er avrundet, så den minste skalaen gjelder.
        const scale = Math.min(outer.width / view.width, outer.height / view.height);
        if (Math.abs(plot.width - 340 * scale) > 0.5 || Math.abs(plot.height - 255 * scale) > 0.5)
          wrong.push(`utsnittet er ${plot.width} × ${plot.height}, ikke 340 × 255 · ${scale}`);
      }
      return wrong;
    };
    assert.deepEqual(await inline.evaluate(crowded), [], "besvarelsen");
    // D386: 5 er eneste tall på y-aksen og ville stått oppå «y», som går til andre siden.
    const bounds = { xmin: -3.5, xmax: 3.5, ymin: -1.6, ymax: 5.56 };
    await t.rpc("answer_set_figure", { letter: "a", bounds });
    const five = (svg) => [...svg.querySelectorAll("text")].some((el) => el.textContent === "5");
    await t.until(() => inline.evaluate(five), "5 på y-aksen");
    assert.deepEqual(await inline.evaluate(crowded), [], "besvarelsen, ett tall på y-aksen");

    const dialog = await juster();
    // Figuren i «Juster» er et bilde; SVG-en settes inn i siden for å måles.
    await dialog.locator(".answer-adjust-view img").evaluate((img) => {
      const box = document.createElement("div");
      box.id = "maal-figur";
      box.style.cssText = "position:fixed;left:0;top:0;opacity:0;pointer-events:none";
      box.innerHTML = decodeURIComponent(img.src.slice(img.src.indexOf(",") + 1));
      document.body.append(box);
    });
    const copy = t.page.locator("#maal-figur > svg");
    const shown = await copy.evaluate(crowded);
    await copy.evaluate((svg) => svg.parentElement.remove());
    assert.deepEqual(shown, [], "«Juster»");
  });

  // #110: knappene i «Juster» står på én linje ved 1280 piksler, på bokmål, nynorsk og engelsk og
  // med dysleksiskrift.
  it("knappene i «Juster» står på én linje", async () => {
    await t.page.setViewportSize({ width: 1280, height: 800 });
    await t.casTypeAll("a)", "f(x) := x^2");
    await openSheet();
    let dialog = await juster();
    const oneLine = () =>
      dialog
        .locator(".answer-adjust-actions button")
        .evaluateAll((all) => all.map((b) => Math.round(b.getBoundingClientRect().top)));
    const same = (tops) => tops.length === 6 && tops.every((top) => Math.abs(top - tops[0]) <= 2);
    assert.ok(same(await oneLine()), `nb: ${await oneLine()}`);
    await t.page.evaluate(() => document.documentElement.toggleAttribute("data-dysleksi", true));
    assert.ok(same(await oneLine()), `nb med dysleksiskrift: ${await oneLine()}`);
    await t.page.evaluate(() => document.documentElement.toggleAttribute("data-dysleksi", false));
    await t.page.keyboard.press("Escape");
    await dialog.waitFor({ state: "detached" });
    for (const id of ["nn", "en"]) {
      await t.language(id);
      dialog = await juster();
      assert.ok(same(await oneLine()), `${id}: ${await oneLine()}`);
      await t.page.keyboard.press("Escape");
      await dialog.waitFor({ state: "detached" });
    }
    await t.language("nb");
  });

  // D340, D346, D341 Q26–27: «Sett inn i besvarelsen» i sannsynlighetspanelet legger grafikkfeltet
  // som et bilde i deloppgaven fanen hører til. Bildene står i fila, og står når fanen slettes.
  it("bilder fra sannsynlighetspanelet står i deloppgavene og i fila", async () => {
    const probability = () => t.page.getByRole("region", { name: "Sannsynlighet", exact: true });
    const enter = async (name, text) => {
      await t.idle();
      const input = probability().getByRole("textbox", { name, exact: true });
      await input.fill(text);
      await input.press("Enter");
      await t.idle();
    };
    const mode = async (name) => {
      await t.idle();
      await probability().getByRole("button", { name, exact: true }).click();
      await t.idle();
    };
    const insert = async (shown) => {
      await t.until(
        async () =>
          (await probability().locator(".probability-value output").textContent()) === shown,
        `«${shown}»`,
      );
      await probability()
        .getByRole("button", { name: "Sett inn i besvarelsen", exact: true })
        .click();
      await t.page.getByText("Bildet er satt inn i besvarelsen.").first().waitFor();
      await t.idle();
    };
    const bar = () => probability().locator(".deloppgavebar");
    const pick = async (button, letter) => {
      await bar().getByRole("button", { name: button, exact: true }).click();
      await t.page.locator(`.bokstavliste [data-letter="${letter}"]`).click();
      await t.idle();
    };
    /** Bildene per deloppgave slik besvarelsen har dem: alternativteksten. */
    const images = async () =>
      (await taskView()).sections
        .filter((s) => s.images.length)
        .map((s) => [s.letter, s.images.map((i) => i.alt.split(". ")[1])]);
    const expected = [
      ["a", ["P(X ≥ 8) ≈ 0.228"]],
      ["b", ["P(3 ≤ X ≤ 6) ≈ 0.573", "P(3 ≤ X ≤ 5) ≈ 0.381"]],
    ];

    await t.app("Sannsynlighet");
    await probability().locator(".probability-value output").waitFor();
    await pick("Gjør til deloppgave", "a");
    await enter("n", "20");
    await enter("p", "0.3");
    await mode("P(X ≥ a)");
    await enter("Nedre grense a", "8");
    await insert("P(X ≥ 8) ≈ 0.228");
    await pick("Ny deloppgave", "b");
    await mode("P(a ≤ X ≤ b)");
    await enter("Nedre grense a", "3");
    await enter("Øvre grense b", "6");
    await insert("P(3 ≤ X ≤ 6) ≈ 0.573");
    // Flere innsettinger i samme deloppgave er lov.
    await enter("Øvre grense b", "5");
    await insert("P(3 ≤ X ≤ 5) ≈ 0.381");
    await t.until(async () => (await images()).length === 2, "to deloppgaver");
    assert.deepEqual(await images(), expected);

    // Besvarelsen viser bildene.
    await openSheet();
    await sheet().locator('.answer-section[data-letter="a"] .answer-image img').waitFor();
    assert.equal(
      await sheet().locator('.answer-section[data-letter="b"] .answer-image').count(),
      2,
    );
    // Og PDF-en.
    const printed = await pdfPages((pages) =>
      pages.locator("img").evaluateAll((all) => all.map((img) => img.alt)),
    );
    for (const text of expected.flatMap(([, alts]) => alts)) {
      assert.ok(
        printed.some((alt) => alt.includes(text)),
        `${text} i PDF-en: ${printed.join(" | ")}`,
      );
    }
    await toWork();

    // Lagret og åpnet fra grensesnittet, så det kjenner oppgaven når fanen slettes under.
    await t.rpc("test_set_dialog_path", { name: "bilder.setika" });
    await t.page.keyboard.press("Control+s");
    await t.until(async () => (await t.page.title()) === "bilder – Setika", "lagringen");
    await t.page.getByRole("button", { name: "Arkiv" }).click();
    await t.page.getByRole("menuitem", { name: "Ny", exact: true }).click();
    await t.until(async () => (await images()).length === 0, "nytt dokument");
    await t.page.keyboard.press("Control+o");
    await t.until(async () => (await images()).length === 2, "fila er åpnet");
    assert.deepEqual(await images(), expected);

    // «Slett deloppgaven» tar fanen, ikke bildene som er satt inn.
    await t.app("Sannsynlighet");
    // Fila husker at b) var valgt; et klikk på den valgte fanen åpner lista.
    const tabB = bar().locator('[role="tab"][data-letter="b"]');
    assert.equal(await tabB.getAttribute("aria-selected"), "true");
    await tabB.click();
    await t.page.getByRole("menuitem", { name: "Slett deloppgaven" }).click();
    await t.until(
      async () => (await t.rpc("probability_settings")).tabs.length === 1,
      "fanen er slettet",
    );
    assert.deepEqual(await images(), expected);
  });
});
