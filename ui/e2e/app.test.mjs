import assert from "node:assert/strict";
import { copyFileSync, existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { BROWSER, start } from "./harness.mjs";

let t;

/** WebKit oppgir pekeren i hele piksler, så der treffer et klikk opptil halvannen piksel unna. */
const WHOLE_PIXELS = BROWSER === "webkit";
const SLACK = WHOLE_PIXELS ? 1.5 / 60 : 0.005;

describe("Setika i nettleseren", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const summary = async () =>
    (await t.objects()).map((o) => [o.name, o.kind, o.text, o.decimalValue?.text, o.visible]);

  it("tegner funksjoner, likninger og kurver som skrives inn", async () => {
    await t.type("f(x) = x^2 - 2");
    await t.type("y = 2x + 1");
    await t.type("x^2 + y^2 = 4");
    await t.type("Kurve(3cos(t), sin(t), t, 0, 2π)");
    const all = await t.objects();
    assert.deepEqual(
      all.map((o) => o.kind),
      // En andregradslikning er et kjeglesnitt.
      ["function", "equation", "conic", "curve"],
    );
    for (const o of all) assert.ok((await t.drawn(o.id)).length > 0, o.text);
    assert.equal(await t.page.locator(".cas-row").count(), 4);
    // Feil i inntastingen (som `g(x) = Q(x)`, der Q ikke er en funksjon, G4) dekkes i layout-ux.
  });

  it("lager glidere for frie parametre, og grafen følger dem", async () => {
    await t.typeWithSliders("f(x) = a x + b");
    assert.deepEqual(
      (await t.objects()).map((o) => o.text),
      ["f(x) = a*x + b"],
    );
    await t.page.getByRole("slider", { name: "Glider a" }).fill("2");
    await t.until(async () => (await t.rowSlider("a"))?.slider.value === 2, "glideren");
    const [line] = await t.drawn((await t.named("f")).id);
    const [x, y] = line.points[0];
    assert.ok(Math.abs(y - (2 * x + 1)) < 1e-9);
  });

  // Glidere lages ikke ved Enter (S1, docs/en-flate.md): CAS lagrer raden, og raden spør med «Lag
  // glidere». Skift+Enter trykker knappen fra raden eller fra det tomme feltet under, som feilen i
  // Utforsk gjorde.
  /** Knappen «Lag glider(e) …» på rad `row`. */
  const makeSliders = (row, name) => t.casLine(row).getByRole("button", { name, exact: true });

  it("lager glidere for navn som ikke er definert bare når eleven ber om det", async () => {
    const field = t.field();
    await field.fill("f(x) = a x^2 + b");
    await t.idle();
    // Uten en rad som spør, gjør Skift+Enter det Enter gjør: raden lagres, ingenting tegnes.
    await field.press("Shift+Enter");
    const button = makeSliders(1, "Lag glidere a, b");
    await button.waitFor();
    assert.equal(await field.inputValue(), "");
    assert.equal((await t.objects()).length, 0);
    // Tasten står i hintet på knappen.
    assert.equal(await button.getAttribute("title"), "Skift+Enter i feltet");
    assert.equal(await button.getAttribute("aria-keyshortcuts"), "Shift+Enter");
    // Skift+Enter i det tomme feltet under lager gliderne uten at markøren forlater det.
    await field.press("Shift+Enter");
    await t.until(async () => !!(await t.rowSlider("b")), "tasten laget gliderne");
    assert.equal(await field.evaluate((el) => el === document.activeElement), true);
    assert.deepEqual(
      (await t.objects()).map((o) => o.text),
      ["f(x) = a*x^2 + b"],
    );
    // Ett angresteg tar bort både funksjonen og gliderne.
    await t.rpc("undo");
    assert.equal((await t.objects()).length, 0);
  });

  // WebKit på macOS hopper over knapper med Tab som standard (som Safari); der er hurtigtasten
  // veien til glidere, og her sjekkes bare at knappen kan nås der Tab tar knapper.
  it("når knappen på raden med Tab fra raden, og lager glidere med Enter", {
    skip: BROWSER === "webkit",
  }, async () => {
    const field = t.field();
    await field.fill("f(x) = a x^2 + b");
    await t.idle();
    await field.press("Enter");
    const button = makeSliders(1, "Lag glidere a, b");
    await button.waitFor();
    // Pil opp går til raden. Knappen står under svaret, så Tab når den etter knappene i svarlinjen.
    await field.press("ArrowUp");
    await t.until(() => t.casField(1).evaluate((el) => el === document.activeElement), "raden");
    const reached = () => button.evaluate((el) => el === document.activeElement);
    for (let i = 0; i < 3 && !(await reached()); i++) await t.page.keyboard.press("Tab");
    assert.equal(await reached(), true);
    await t.page.keyboard.press("Enter");
    await t.until(async () => !!(await t.rowSlider("b")), "knappen laget gliderne");
    // Knappen forsvinner, så fokus går til den første glideren og ikke til ingenting.
    await t.until(
      () => t.page.evaluate(() => document.activeElement?.type === "range"),
      "fokus på glideren",
    );
  });

  it("Skift+Enter virker ikke etter at teksten er endret, og gjelder den nye raden", async () => {
    const field = t.field();
    await field.fill("f(x) = a x");
    await t.idle();
    await field.press("Enter");
    await makeSliders(1, "Lag glider a").waitFor();
    // Knappen gjaldt raden slik den stod; endres den, er knappen borte, og tasten er vanlig Enter.
    const edit = t.casField(1);
    await edit.fill("f(x) = a x + b");
    await makeSliders(1, "Lag glider a").waitFor({ state: "detached" });
    await t.idle();
    await edit.press("Shift+Enter");
    await makeSliders(1, "Lag glidere a, b").waitFor();
    assert.equal((await t.objects()).length, 0);
    await field.press("Shift+Enter");
    await t.until(async () => !!(await t.rowSlider("b")), "begge gliderne");
  });

  it("lager glidere med knappen også når verktøyene er valgt", async () => {
    await t.show("Verktøy");
    const label = await t.typeWithSliders("g(x) = c x + d");
    assert.equal(label, "Lag glidere c, d");
    assert.deepEqual(
      (await t.objects()).map((o) => o.name),
      ["g"],
    );
  });

  // En redigert rad som trenger glidere, lagres og spør med «Lag glider». Som i et nytt dokument er det
  // ingen graf før eleven ber om gliderne (D366); da kommer den samme grafen tilbake.
  it("spør før en redefinisjon som trenger glidere, og tar grafen ut til de er laget", async () => {
    await t.type("f(x) = x^2");
    const [graph] = await t.objects();
    // I CAS redigeres raden i sitt eget felt.
    const edit = t.casField(1);
    await edit.fill("f(x) = a x^2");
    await t.idle();
    await edit.press("Enter");
    const button = makeSliders(1, "Lag glider a");
    await button.waitFor();
    assert.deepEqual(await t.objects(), []);
    await button.click();
    await t.until(
      async () => (await t.objects()).map((o) => o.text).join("|") === "f(x) = a*x^2",
      "redefinisjonen med glideren",
    );
    assert.equal((await t.objects())[0].id, graph.id);
  });

  it("lager glidere med Skift+Enter når en rad redigeres", async () => {
    await t.type("f(x) = x^2");
    const edit = t.casField(1);
    await edit.fill("f(x) = a x^2 + b");
    await t.idle();
    // Uten en rad som spør, er Skift+Enter vanlig Enter.
    await edit.press("Shift+Enter");
    await makeSliders(1, "Lag glidere a, b").waitFor();
    assert.deepEqual(await t.objects(), []);
    await edit.press("Shift+Enter");
    await t.until(
      async () => (await t.objects()).map((o) => o.text).join("|") === "f(x) = a*x^2 + b",
      "redefinisjonen med gliderne",
    );
    // Ett angresteg fjerner gliderne, og ett til tar tilbake omskrivingen.
    await t.rpc("undo");
    assert.deepEqual(await t.objects(), []);
    await t.rpc("undo");
    assert.deepEqual(
      (await t.objects()).map((o) => o.text),
      ["f(x) = x^2"],
    );
  });

  it("bygger en trekant med verktøyene", async () => {
    await t.show("Verktøy");
    await t.tool("Mangekant");
    for (const [x, y] of [
      [0, 0],
      [3, 0],
      [0, 2],
    ])
      await t.click(x, y);
    assert.equal((await t.objects()).length, 0, "klikkene venter");
    // Gummistrikken følger pekeren: nær førstepunktet vises mangekanten som vil bli laget.
    const near = await t.screen(0.02, 0.02);
    // Bare svaret for det siste pekerstedet teller, ikke et underveis.
    const preview = t.page.waitForResponse((r) => {
      const { command, args } = JSON.parse(r.request().postData() ?? "{}");
      return command === "tool_preview" && Math.hypot(args.x - 0.02, args.y - 0.02) < SLACK;
    });
    await t.page.mouse.move(...near, { steps: 3 });
    const { ok } = await (await preview).json();
    assert.ok(ok.items.some((i) => i.type === "polygon" || i.type === "polyline"));
    await t.click(0, 0);
    await t.until(async () => (await t.objects()).length === 7, "trekanten");
    const kinds = (await t.objects()).map((o) => o.kind);
    assert.deepEqual(kinds, [
      "point",
      "point",
      "point",
      "polygon",
      "segment",
      "segment",
      "segment",
    ]);
    assert.equal((await t.named("trekant1")).decimalValue.text, "3");

    // Escape avbryter et påbegynt verktøy; neste Escape går tilbake til «Flytt».
    await t.tool("Linjestykke");
    await t.click(4, 1);
    await t.page.keyboard.press("Escape");
    await t.idle();
    await t.click(4, 2);
    assert.equal((await t.objects()).length, 7);
    await t.page.keyboard.press("Escape");
    await t.page.keyboard.press("Escape");
    await t.page.getByRole("button", { name: "Flytt", exact: true, pressed: true }).waitFor();
  });

  it("spør om tallet et verktøy trenger", async () => {
    await t.show("Verktøy");
    await t.tool("Sirkel med radius");
    await t.click(1, 1);
    const dialog = t.page.getByRole("dialog", { name: "Sirkel med radius" });
    await dialog.getByRole("textbox").fill("2");
    await dialog.getByRole("button", { name: "Bruk" }).click();
    await t.until(async () => (await t.objects()).some((o) => o.kind === "circle"), "sirkelen");
    const equation = (await t.named("c")).decimalValue.text;
    if (!WHOLE_PIXELS) return assert.equal(equation, "(x - 1)^2 + (y - 1)^2 = 4");
    const found = /^\(x - ([\d.]+)\)\^2 \+ \(y - ([\d.]+)\)\^2 = 4$/.exec(equation);
    assert.ok(found, equation);
    for (const centre of found.slice(1)) assert.ok(Math.abs(centre - 1) < SLACK, equation);
  });

  it("drar punkter og figurer, og funksjoner av punktet følger med", async () => {
    await t.type("A = (1, 1)");
    await t.type("B = (3, 1)");
    await t.type("f(x) = x(A)*x");
    await t.type("s_1 = Linjestykke(A, B)");
    const f = (await t.named("f")).id;
    await t.drag([1, 1], [-2, 2]);
    await t.until(async () => (await t.named("A")).text === "A = (-2, 2)", "at A flyttes");
    const [line] = await t.drawn(f);
    const [x, y] = line.points[0];
    assert.ok(Math.abs(y - -2 * x) < 1e-9);

    // Hele dragingen er ett angresteg.
    await t.page.getByRole("button", { name: "Angre" }).click();
    await t.until(async () => (await t.named("A")).text === "A = (1, 1)", "angringen");

    await t.drag([2, 1], [2, -1]);
    await t.until(async () => (await t.named("B")).text === "B = (3, -1)", "linjestykket");
    assert.equal((await t.named("A")).text, "A = (1, -1)");
  });

  it("lagrer, lukker og åpner et dokument uten å miste noe", async () => {
    await t.show("Verktøy");
    await t.tool("Mangekant");
    for (const [x, y] of [
      [0, 0],
      [3, 0],
      [0, 2],
      [0, 0],
    ])
      await t.click(x, y);
    await t.until(async () => (await t.objects()).length === 7, "trekanten");
    await t.show("CAS");
    // Uten glidere: en udefinert a står uregnet i CAS og blir ikke noe objekt før «Lag glidere» (S1).
    await t.type("f(x) = 2 x^2 + y(C)");
    await t.type("L = {(1, 1), (2, 3)}");
    const before = await summary();
    const rows = (await t.casRows()).length;
    await t.until(async () => (await t.page.title()).includes("•"), "merket for ulagret");

    // Avbrutt filvelger skriver ingenting.
    await t.page.keyboard.press("Control+s");
    await t.idle();
    assert.equal((await t.rpc("document_state")).dirty, true);

    await t.rpc("test_set_dialog_path", { name: "rundtur.setika" });
    await t.page.keyboard.press("Control+s");
    await t.until(async () => (await t.page.title()) === "rundtur – Setika", "lagringen");
    assert.ok(existsSync(join(t.work, "rundtur.setika")));

    await t.page.getByRole("button", { name: "Arkiv" }).click();
    await t.page.getByRole("menuitem", { name: "Ny", exact: true }).click();
    await t.until(async () => (await t.objects()).length === 0, "et tomt dokument");

    await t.page.keyboard.press("Control+o");
    await t.until(async () => (await t.objects()).length === before.length, "åpningen");
    assert.deepEqual(await summary(), before);
    assert.equal((await t.casRows()).length, rows);
    await t.page
      .locator(".cas-row")
      .nth(rows - 1)
      .waitFor();

    // Nylig brukte filer kan åpnes fra menyen, med spørsmål når noe ville gått tapt.
    await t.type("q = 7");
    await t.page.getByRole("button", { name: "Arkiv" }).click();
    await t.page.getByRole("menuitem", { name: "Åpne «rundtur»" }).click();
    const ask = t.page.getByRole("dialog", { name: "Lagre endringene?" });
    await ask.getByRole("button", { name: "Ikke lagre" }).click();
    await t.until(async () => (await t.objects()).length === before.length, "gjenåpningen");
  });

  it("lagrer fra spørsmålet når vinduet lukkes", async () => {
    await t.type("a = 3");
    const ask = t.page.getByRole("dialog", { name: "Lagre endringene?" });
    await t.page.evaluate(() => window.dispatchEvent(new CustomEvent("setika:close-requested")));
    // Avbrytes filvelgeren, blir spørsmålet stående.
    await ask.getByRole("button", { name: "Lagre …", exact: true }).click();
    await t.idle();
    assert.ok(await ask.isVisible());
    await t.rpc("test_set_dialog_path", { name: "lukket.setika" });
    await ask.getByRole("button", { name: "Lagre …", exact: true }).click();
    await ask.waitFor({ state: "detached" });
    assert.ok(existsSync(join(t.work, "lukket.setika")));
    assert.equal((await t.rpc("document_state")).dirty, false);
  });

  it("tilbyr gjenoppretting etter en avbrutt økt", async () => {
    await t.typeWithSliders("f(x) = m x");
    await t.rpc("autosave");
    await t.rpc("test_restart");
    assert.equal((await t.objects()).length, 0);
    await t.reload();
    const ask = t.page.getByRole("dialog", { name: "Gjenopprette arbeid?" });
    await ask.waitFor();
    // Spørsmålet kan ikke lukkes uten svar.
    await t.page.keyboard.press("Escape");
    await t.page.keyboard.press("Escape");
    await t.idle();
    assert.ok(await ask.isVisible());
    await ask.getByRole("button", { name: "Gjenopprett" }).click();
    await t.until(async () => (await t.objects()).length === 1, "gjenopprettingen");
    await t.page.locator(".cas-row").first().waitFor();
    assert.equal((await t.rpc("document_state")).dirty, true);
  });

  it("tilbyr neste sikkerhetskopi etter «Forkast» (E26 (1))", async () => {
    await t.type("a = 3");
    await t.rpc("autosave");
    // En kopi til fra et annet krasj: en prosess som ikke kjører (PID over macOS-grensen), uten lås.
    const data = join(t.work, "data");
    const own = readdirSync(data).find((n) => /^autosave-.*\.setika$/.test(n));
    assert.ok(own, "kopien ble ikke skrevet");
    copyFileSync(join(data, own), join(data, "autosave-000000000000001-99999-0.setika"));
    await t.rpc("test_restart");
    await t.reload();
    const ask = t.page.getByRole("dialog", { name: "Gjenopprette arbeid?" });
    await ask.waitFor();
    // Forkastingen må bekreftes: «Forkast …» sletter ingenting, og «Behold» går tilbake.
    const start = ask.getByRole("button", { name: "Forkast …", exact: true });
    const copies = () => readdirSync(data).filter((n) => n.startsWith("autosave-")).length;
    const before = copies();
    await start.press("Enter");
    const keep = ask.getByRole("button", { name: "Behold", exact: true });
    await t.until(() => keep.evaluate((el) => el === document.activeElement), "fokus på «Behold»");
    assert.equal(await ask.getByRole("button", { name: "Gjenopprett" }).count(), 0);
    assert.equal(copies(), before);
    await keep.press("Enter");
    await t.until(() => start.evaluate((el) => el === document.activeElement), "fokus tilbake");
    await start.click();
    await ask.getByRole("button", { name: "Forkast", exact: true }).click();
    await t.idle();
    // Neste kopi spørres det om fra begynnelsen.
    await start.waitFor();
    await start.click();
    await ask.getByRole("button", { name: "Forkast", exact: true }).click();
    await ask.waitFor({ state: "detached" });
    await t.idle();
    assert.equal(await ask.count(), 0);
    assert.equal(readdirSync(data).filter((n) => n.startsWith("autosave-")).length, 0);
  });

  it("tilbyr neste kopi etter «Gjenopprett», og lagrer det gjenopprettede først (E26 (1))", async () => {
    await t.type("a = 3");
    await t.rpc("autosave");
    const data = join(t.work, "data");
    const own = readdirSync(data).find((n) => /^autosave-.*\.setika$/.test(n));
    assert.ok(own, "kopien ble ikke skrevet");
    copyFileSync(join(data, own), join(data, "autosave-000000000000001-99999-0.setika"));
    await t.rpc("test_restart");
    await t.reload();
    const ask = t.page.getByRole("dialog", { name: "Gjenopprette arbeid?" });
    await ask.getByRole("button", { name: "Gjenopprett", exact: true }).click();
    await t.idle();
    // Neste kopi tilbys med en gang, og det gjenopprettede lagres før den erstatter det.
    const both = ask.getByRole("button", { name: "Lagre og gjenopprett", exact: true });
    await both.waitFor();
    assert.ok(await ask.getByText(/er ikke lagret/).isVisible());
    // Avbrytes lagringen, står spørsmålet og arbeidet.
    await t.rpc("test_set_dialog_path", { name: null });
    await both.click();
    await t.idle();
    await both.waitFor();
    assert.equal((await t.rpc("document_state")).dirty, true);
    await t.rpc("test_set_dialog_path", { name: "gjenopprettet.setika" });
    await both.click();
    await ask.waitFor({ state: "detached" });
    await t.idle();
    assert.ok(existsSync(join(t.work, "gjenopprettet.setika")), "det første ble ikke lagret");
    assert.equal((await t.named("a"))?.text, "a = 3");
    assert.equal((await t.rpc("document_state")).dirty, true, "den andre kopien er ulagret");
  });

  describe("startdelapp", () => {
    const apps = () => t.tabs().getByRole("tab");
    const current = async () =>
      (await apps().evaluateAll(
        (all) => all.find((b) => b.ariaSelected === "true")?.textContent,
      )) ?? "";
    const newDocument = async () => {
      const before = (await t.rpc("document_state")).generation;
      await t.page.keyboard.press("Control+n");
      const discard = t.page.getByRole("dialog").getByRole("button", { name: "Ikke lagre" });
      if (await discard.count()) await discard.click();
      await t.until(
        async () => (await t.rpc("document_state")).generation !== before,
        "nytt dokument",
      );
    };

    it("starter i 2D, med 2D først i fanene", async () => {
      await t.reset({ start: null });
      assert.deepEqual(await apps().allTextContents(), [
        "2D",
        "3D",
        "Regneark",
        "Python",
        "Sannsynlighet",
        "Kalkulator",
      ]);
      assert.equal(await current(), "2D");
      await t.casField(1).waitFor();
    });

    // Før: lagret i Graf og åpnet i Graf. Graf er fjernet, så 3D er delappen dokumentet lagres i.
    it("gir 2D ved «Nytt», men åpner et dokument lagret i 3D i 3D", async () => {
      await t.app("3D");
      assert.equal(await current(), "3D");
      await t.type("a = 1");
      await t.rpc("test_set_dialog_path", { name: "rom.setika" });
      assert.deepEqual(await t.rpc("save", { saveAs: true }), { done: true });
      await newDocument();
      await t.until(async () => (await current()) === "2D", "2D etter «Nytt»");
      await t.page.keyboard.press("Control+o");
      await t.until(async () => (await current()) === "3D", "3D, slik dokumentet ble lagret");
      await t.until(() => t.named("a"), "objektet i dokumentet");
    });

    // Testen av navnet «Utforsk» er fjernet: Utforsk finnes ikke lenger, heller ikke i 3D.
  });
});
