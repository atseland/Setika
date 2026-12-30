// Radfunksjonene i CAS-flaten (spor 1R): det eleven gjør med et objekt, gjøres fra
// raden som eier objektet: glider, egenskaper, nytt navn og radmenyen (D344 K2).
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("CAS-radene eier objektene sine", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const outputs = async () => (await t.casRows()).map((r) => r.output?.text);
  const expect = (wanted, what) =>
    t.until(async () => JSON.stringify(await outputs()) === JSON.stringify(wanted), what);
  const functions = async () =>
    (await t.objects()).filter((o) => o.kind === "function").map((o) => o.name);

  it("lineær tekst i en lagret rad", async () => {
    const row = await t.casType("1/2");
    const view = t.page.getByRole("button", { name: "Visning", exact: true });
    await t.press(view);
    const toggle = t.page.getByRole("switch", { name: "Lineær matematikk" });
    await t.press(toggle);
    await t.page.keyboard.press("Escape");
    const out = t.casLine(row).locator("output");
    assert.match(await out.innerText(), /1\s*\/\s*2/);
    await t.press(view);
    await t.press(toggle);
    await t.page.keyboard.press("Escape");
  });

  it("utsnitt uten nye rader", async () => {
    await t.casOpen();
    for (const text of ["ZoomInn(2)", "ZoomUt(2)", "Vinduoppsett(-2, 2, -3, 3)"]) {
      await t.casEnter(1, text);
      await t.idle();
      assert.equal((await t.casRows()).length, 0);
    }
  });

  it("siste svar er synlig og kan rulles opp på tavla", async () => {
    for (let i = 1; i <= 12; i++) await t.casType(i + "+1");
    const log = t.page.locator(".cas-rows").first();
    await t.idle();
    const result = await log.evaluate((el) => {
      const answer = el.lastElementChild.querySelector("output");
      const box = answer.getBoundingClientRect();
      const visible = answer.contains(
        document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2),
      );
      el.scrollTop = el.scrollHeight;
      return {
        visible,
        bottom: answer.getBoundingClientRect().bottom - el.getBoundingClientRect().top,
        height: el.clientHeight,
      };
    });
    assert.ok(result.visible, JSON.stringify(result));
    assert.ok(result.bottom <= result.height * 0.55, JSON.stringify(result));
    await t.field().pressSequentially("Løs(x^2 = 4, ");
    const hint = t.page.locator("#completion-hint");
    await hint.waitFor();
    const answer = await t.casLine(12).locator("output").first().boundingBox();
    const help = await hint.boundingBox();
    assert.ok(
      answer.y + answer.height <= help.y ||
        help.y + help.height <= answer.y ||
        answer.x + answer.width <= help.x ||
        help.x + help.width <= answer.x,
      JSON.stringify({ answer, help }),
    );
  });

  it("viser glideren under raden som definerer den, og glideren styrer objektet", async () => {
    const row = await t.casType("a := 2");
    // Uten objekt i grafikken er det ingen glider.
    assert.equal(await t.casLine(row).getByRole("slider").count(), 0);
    await t.casShow(row);
    const slider = t.casLine(row).getByRole("slider", { name: "Glider a" });
    await slider.waitFor();
    // Glideren gir raden én lav linje (32 px) i tillegg til inntasting og svar. Grensen er hevet fra
    // 110 px etter brukerens valg 2026-12-11 (MathLive-rader): målt 113 px med glider, og en brøk i
    // inndataen legger til ca. 37 px. 160 px tåler begge, men fanger dobbel høyde (ca. 227 px).
    const box = await t.casLine(row).boundingBox();
    assert.ok(box.height <= 160, `raden med glider er ${box.height} px høy`);
    await slider.fill("3");
    await t.until(async () => (await t.named("a")).text === "a = 3", "objektet følger glideren");
  });

  it("regner radene som bruker glideren på nytt når den dras", async () => {
    const row = await t.casType("a := 2");
    await t.casShow(row);
    const slider = t.casLine(row).getByRole("slider", { name: "Glider a" });
    await slider.waitFor();
    await t.casType("a^2");
    await expect(["a = 2", "4"], "før glideren dras");
    await slider.fill("3");
    await expect(["a = 3", "9"], "etter glideren");
  });

  it("trekker sammen fortegnet til en negativ glider i definisjonen når den dras (#125)", async () => {
    const row = await t.casType("a := 2");
    await t.casShow(row);
    const slider = t.casLine(row).getByRole("slider", { name: "Glider a" });
    await slider.waitFor();
    const g = await t.casType("g(x) := x + a");
    const k = await t.casType("k(x) := 3a");
    const shown = async () => (await t.casRows()).slice(g - 1, k).map((r) => r.output);
    const steps = [
      {
        value: "0",
        texts: ["g(x) = x + 0", "k(x) = 3*0"],
        latex: ["g(x) = x + 0", "k(x) = 3 \\cdot 0"],
      },
      {
        value: "-2",
        texts: ["g(x) = x - 2", "k(x) = -3*2"],
        latex: ["g(x) = x - 2", "k(x) = {-3 \\cdot 2}"],
      },
    ];
    for (const { value, texts, latex } of steps) {
      await slider.fill(value);
      await t.until(
        async () => (await shown()).map((o) => o?.text).join() === texts.join(),
        `a = ${value}`,
      );
      assert.deepEqual(
        (await shown()).map((o) => o?.latex),
        latex,
      );
    }
    // Det eleven ser: ingen «+ −» eller «(−2)» i svaret.
    const seen = await t.casLine(g).innerText();
    assert.ok(!/\+\s*[−-]|\([−-]2\)/.test(seen), seen);
  });

  it("trekker sammen fortegnet til et negativt svar fra en radreferanse, også når raden skrives om (#141)", async () => {
    await t.casType("-2");
    const g = await t.casType("g(x) := x + $1");
    const h = await t.casType("h(x) := x - $1");
    const shown = async () => (await t.casRows()).slice(g - 1, h).map((r) => r.output?.text);
    const steps = [
      { value: "-2", texts: ["g(x) = x - 2", "h(x) = x + 2"] },
      { value: "2", texts: ["g(x) = x + 2", "h(x) = x - 2"] },
      { value: "-2", texts: ["g(x) = x - 2", "h(x) = x + 2"] },
    ];
    for (const { value, texts } of steps) {
      await t.casEnter(1, value);
      await t.until(async () => (await shown()).join() === texts.join(), `rad 1 = ${value}`);
    }
    // Det eleven ser: ingen «+ −» eller «(−2)» i svaret.
    const seen = await t.casLine(g).innerText();
    assert.ok(!/\+\s*[−-]|\([−-]2\)/.test(seen), seen);
    // Rad 1 slettes: ingen rad viser det gamle tallet.
    await t.page.getByRole("button", { name: "Slett rad 1" }).click();
    await t.until(async () => (await t.casRows()).length === 2, "rad 1 er borte");
    for (const r of await t.casRows()) assert.ok(!/2/.test(r.output?.text ?? ""), r.output?.text);
  });

  it("sletting av raden en graf viser til ($1), tar grafen bort, og angre gir den tilbake (#148)", async () => {
    await t.casType("-2");
    const g = await t.casType("g(x) := x + $1");
    const value = await t.casType("g(1)");
    await t.until(async () => (await t.drawn("g")).length > 0, "g tegnes");
    const { id } = await t.named("g");
    await t.page.getByRole("button", { name: "Slett rad 1" }).click();
    await t.until(async () => (await t.casRows()).length === 2, "rad 1 er borte");
    await t.until(async () => (await t.objects()).length === 0, "g er borte");
    assert.deepEqual(await t.drawn(id), []);
    const rows = await t.casRows();
    assert.equal(rows[g - 2].shown, false);
    // #163: raden står med `$1` slik eleven skrev den, og sier at raden er slettet.
    assert.equal(rows[g - 2].error?.code, "cas.rowDeleted");
    assert.equal(rows[g - 2].input, "g(x) := x + $1");
    await t
      .casLine(g - 1)
      .getByText("$1 viser til en rad som er slettet.")
      .waitFor();
    assert.ok(!(await t.casLine(g - 1).innerText()).includes("$0"));
    assert.ok(rows[value - 2].error, JSON.stringify(rows[value - 2]));
    await t.page.getByRole("button", { name: "Angre" }).click();
    await t.until(async () => (await t.casRows()).length === 3, "rad 1 er tilbake");
    await t.until(async () => (await t.drawn("g")).length > 0, "g tegnes igjen");
    assert.equal((await t.casRows())[value - 1].output?.text, "-1");
  });

  it("tegner x = 5 som en loddrett linje med navn og øyet på, som y = 4 (#77)", async () => {
    const x = await t.casType("x = 5");
    const y = await t.casType("y = 4");
    await t.until(async () => (await t.casRows())[x - 1]?.shown, "x = 5 vises");
    const rows = await t.casRows();
    assert.equal(rows[x - 1].output.text, "l: x = 5");
    assert.equal(rows[y - 1].output.text, "m: y = 4");
    assert.equal(await t.casEye(x).getAttribute("aria-pressed"), "true");
    const [line] = await t.drawn((await t.named("l")).id);
    assert.ok(
      line.points.every(([px]) => Math.abs(px - 5) < 1e-6),
      JSON.stringify(line.points.slice(0, 3)),
    );
    // Løs bruker den som likning.
    const solved = await t.casType("Løs(x = 5)");
    assert.equal((await t.casRows())[solved - 1].output.text, "x = 5");
  });

  it("y = 2x skrevet om til 2x + 3 tegnes ikke lenger, som en ny rad (#144)", async () => {
    const row = await t.casType("y = 2x");
    await t.until(async () => (await t.casRows())[row - 1]?.shown, "linjen vises");
    const { id } = await t.named("l");
    await t.casEnter(row, "2x + 3");
    await expect(["2*x + 3"], "uttrykket uten navn");
    assert.equal((await t.casRows())[row - 1].shown, false);
    assert.deepEqual(await t.objects(), []);
    assert.deepEqual(await t.drawn(id), []);
    // Skrevet tilbake tegnes linjen igjen.
    await t.casEnter(row, "y = 2x");
    await expect(["l: y = 2*x"], "linjen igjen");
    await t.until(async () => (await t.drawn("l")).length > 0, "linjen tegnes");
  });

  it("åpner egenskapene til objektet fra raden og endrer strektykkelsen", async () => {
    const row = await t.casType("f(x) = x^2");
    await t.until(async () => (await t.casRows())[row - 1]?.shown, "funksjonen vises");
    // Rader uten objekt har ingen egenskaper.
    const plain = await t.casType("1 + 1");
    assert.equal(
      await t
        .casLine(plain)
        .getByRole("button", { name: /^Egenskaper/ })
        .count(),
      0,
    );
    const box = await t.casProperties(row);
    assert.match(await box.getAttribute("aria-label"), /^Egenskaper for f/);
    await box.getByRole("tab", { name: "Utseende" }).click();
    const width = box.getByRole("slider", { name: "Strektykkelse" });
    await width.fill("6");
    // Skjermleseren får tallet (#169).
    assert.equal(await width.getAttribute("aria-valuetext"), "6");
    await box.getByRole("button", { name: "Ferdig", exact: true }).click();
    await box.waitFor({ state: "detached" });
    await t.until(async () => (await t.named("f")).lineWidth === 6, "strektykkelsen");
  });

  it("gir objektet nytt navn fra radens meny", async () => {
    const row = await t.casType("f(x) = x^2");
    await t.until(async () => (await t.casRows())[row - 1]?.shown, "funksjonen vises");
    await t.casMenuItem(row, "Gi nytt navn …");
    const dialog = t.page.getByRole("dialog", { name: "Gi f nytt navn" });
    await dialog.getByRole("textbox", { name: "Nytt navn" }).fill("p");
    await dialog.getByRole("button", { name: "Gi nytt navn", exact: true }).click();
    await t.closed(dialog);
    await t.until(async () => (await functions()).includes("p"), "det nye navnet");
    // Raden skrives om med det nye navnet (0R R4).
    await t.until(
      async () => (await t.casRows())[row - 1]?.input.startsWith("p(x)"),
      "raden får navnet",
    );
  });

  const menuItems = (menu) => menu.getByRole("menuitem").allTextContents();
  /** Raden fokus står i (mattefeltet eller visningen av raden). */
  const focusRow = () =>
    t.page.evaluate(() => document.activeElement?.closest("[data-cas-row]")?.dataset.casRow);

  it("radmenyen har bare Definisjonsmengde, Gi nytt navn og Innstillinger, og lukkes med Escape", async () => {
    const f = await t.casType("f(x) := x^2");
    await t.until(async () => (await t.casRows())[f - 1]?.shown, "funksjonen vises");
    const menu = await t.casMenu(f);
    assert.deepEqual(await menuItems(menu), [
      "Definisjonsmengde …",
      "Gi nytt navn …",
      "Innstillinger …",
    ]);
    await t.page.keyboard.press("Escape");
    await menu.waitFor({ state: "detached" });
    // Fokus er tilbake i raden.
    await t.until(async () => (await focusRow()) === String(f), "fokus i raden");
    // Et punkt har ingen definisjonsmengde.
    const p = await t.casType("P := (1, 2)");
    await t.until(async () => (await t.casRows())[p - 1]?.shown, "punktet vises");
    const pointMenu = await t.casMenu(p);
    assert.deepEqual(await menuItems(pointMenu), ["Gi nytt navn …", "Innstillinger …"]);
    await t.page.keyboard.press("Escape");
    await pointMenu.waitFor({ state: "detached" });
    // Innstillinger åpner Egenskaper-dialogen for objektet.
    await t.casMenuItem(f, "Innstillinger …");
    const box = t.properties(/^Egenskaper for f/);
    await box.waitFor();
    await box.getByRole("button", { name: "Ferdig", exact: true }).click();
  });

  it("radmenyen åpnes med Shift+F10, og piltastene flytter mellom valgene", async () => {
    const row = await t.casType("f(x) := x^2");
    await t.until(async () => (await t.casRows())[row - 1]?.shown, "funksjonen vises");
    const menu = await t.casMenu(row, { keys: true });
    const focused = () => t.page.evaluate(() => document.activeElement?.textContent.trim());
    await t.until(async () => (await focused()) === "Definisjonsmengde …", "fokus på første valg");
    await t.page.keyboard.press("ArrowDown");
    assert.equal(await focused(), "Gi nytt navn …");
    await t.page.keyboard.press("ArrowDown");
    assert.equal(await focused(), "Innstillinger …");
    await t.page.keyboard.press("ArrowUp");
    assert.equal(await focused(), "Gi nytt navn …");
    await t.page.keyboard.press("Escape");
    await menu.waitFor({ state: "detached" });
    await t.until(async () => (await focusRow()) === String(row), "fokus i raden");
  });

  it("et svar med flere løsninger brytes mellom løsningene, ikke mellom navn og verdi", async () => {
    const row = await t.casType("Løs((x^2 - 3) * (x^2 - 5) = 0)");
    const splitter = t.page.getByRole("separator", { name: "Bredden på panelet" });
    await splitter.focus();
    await t.page.keyboard.press("Home");
    /** Linjene hver løsning står på, målt i `=`-tegnet og delene rundt. */
    const groups = () =>
      t
        .casLine(row)
        .locator(".math-group")
        .evaluateAll((all) =>
          all.map((group) => {
            const boxes = [...group.querySelectorAll(".math-part")].map((p) =>
              p.getBoundingClientRect(),
            );
            return {
              oneLine:
                Math.max(...boxes.map((b) => b.top)) < Math.min(...boxes.map((b) => b.bottom)),
              top: Math.round(Math.min(...boxes.map((b) => b.top))),
            };
          }),
        );
    await t.until(async () => new Set((await groups()).map((g) => g.top)).size > 1, "flere linjer");
    const found = await groups();
    assert.equal(found.length, 4);
    assert.ok(
      found.every((g) => g.oneLine),
      JSON.stringify(found),
    );
    // En løsning som alene er bredere enn raden, brytes inni seg i stedet for å bli klippet.
    const wide = await t.casType("Løs(sin(x) = 1/2; x)");
    const answer = t.casLine(wide).locator("output");
    await t.until(() => answer.evaluate((e) => e.querySelector(".math-loose") !== null), "brudd");
    assert.equal(await answer.evaluate((e) => e.scrollWidth <= e.clientWidth + 1), true, "klippet");
    await splitter.focus();
    await t.page.keyboard.press("Enter");
  });

  it("langt trykk på øyet eller Slett åpner radmenyen uten å klikke knappen; et kort trykk virker", async () => {
    const row = await t.casType("f(x) := x^2");
    await t.until(async () => (await t.casRows())[row - 1]?.shown, "funksjonen vises");
    /** Et trykk med fingeren på knappen: ned, `ms` millisekunder, opp og klikket som følger. */
    const touch = (selector, ms) =>
      t
        .casLine(row)
        .locator(selector)
        .evaluate(async (button, ms) => {
          const box = button.getBoundingClientRect();
          const at = { clientX: box.left + 4, clientY: box.top + 4, bubbles: true };
          const send = (type) =>
            button.dispatchEvent(
              new PointerEvent(type, { ...at, pointerId: 21, pointerType: "touch" }),
            );
          send("pointerdown");
          await new Promise((done) => setTimeout(done, ms));
          send("pointerup");
          button.click();
        }, ms);
    const menu = t.page.getByRole("menu");
    for (const selector of [".cas-eye", `[aria-label="Slett rad ${row}"]`]) {
      await touch(selector, 650);
      await menu.waitFor();
      await t.idle();
      const rows = await t.casRows();
      assert.equal(rows.length >= row, true, `${selector}: raden ble slettet`);
      assert.equal(rows[row - 1]?.shown, true, `${selector}: øyet skjulte grafen`);
      await t.page.keyboard.press("Escape");
      await menu.waitFor({ state: "detached" });
    }
    // Et kort trykk på øyet skjuler grafen som før.
    await touch(".cas-eye", 30);
    await t.until(async () => (await t.casRows())[row - 1]?.shown === false, "grafen skjules");
  });

  it("en rad uten objekt åpner ingen meny, og det står ingen «Neste steg» under en valgt rad", async () => {
    const row = await t.casType("2 + 3");
    await t.idle();
    await t.casLine(row).locator(".row-body").click({ button: "right" });
    await t.idle();
    assert.equal(await t.page.getByRole("menu").count(), 0, "en meny åpnet");
    await t.casField(row).focus();
    await t.page.keyboard.press("Shift+F10");
    await t.idle();
    assert.equal(await t.page.getByRole("menu").count(), 0, "en meny åpnet med tastaturet");
    // Raden er valgt, men ingen gruppe «Neste steg for rad N» finnes.
    await t.casLine(row).locator(".svar").click();
    assert.equal(await t.page.getByRole("group", { name: /^Neste steg/ }).count(), 0);
  });

  it("«Flere» ved inntastingen har Forenkle, Utvid, Deriver og Bytt, og Forenkle gir en ny rad", async () => {
    await t.casField(1).fill("(x+1)^2 - x^2");
    const menu = await t.composerMore();
    assert.deepEqual(await menuItems(menu), ["Forenkle", "Utvid", "Deriver", "Bytt"]);
    await t.press(menu.getByRole("menuitem", { name: "Forenkle", exact: true }));
    await t.until(async () => (await t.casRows()).length === 1, "den nye raden");
    assert.equal(await t.casAnswer(1), "2*x + 1");
  });

  it("et nytt klikk på «Flere» lukker menyen (T33)", async () => {
    await t.casField(1).fill("x+1");
    const menu = await t.composerMore();
    await t.page
      .getByRole("group", { name: "Hjelpeknapper for inntastingen", exact: true })
      .getByRole("button", { name: "Flere", exact: true })
      .click();
    await t.until(async () => (await menu.count()) === 0, "menyen er lukket");
  });

  it("en figurrad har egenskaper og en meny med bare objektvalgene", async () => {
    const row = await t.casConstruct("Sirkel", [0, 0], [2, 0]);
    await t.until(async () => (await t.casRows())[row - 1]?.shown, "sirkelen vises");
    await t
      .casLine(row)
      .getByRole("button", { name: `Egenskaper for rad ${row}` })
      .waitFor();
    const menu = await t.casMenu(row);
    const items = await menu.getByRole("menuitem").allTextContents();
    assert.deepEqual(items, ["Gi nytt navn …", "Innstillinger …"]);
    await t.page.keyboard.press("Escape");
  });

  it("raden fra glider-verktøyet viser glideren", async () => {
    const row = await t.casConstruct("Glider", [-3, -3]);
    await t
      .casLine(row)
      .getByRole("slider", { name: /^Glider / })
      .waitFor();
  });

  /** Verdien grafen til `name` har i `x`, fra objektet (verditabellen), ikke fra raden. */
  const graphAt = async (name, x) => {
    const id = (await t.named(name)).id;
    const reply = await t.rpc("table_values", { ids: [id], start: x, end: x, step: 1 });
    return reply.table.rows[0].values[0];
  };

  // R-c (brukerens valg 2026-12-09, Q10): endrer eleven en rad, regnes radene under på nytt, og
  // grafen følger svaret.
  it("regner radene under på nytt når en rad endres", async () => {
    await t.casTypeAll("f(x) := x^2", "g(x) := f(x) + 1");
    await expect(["f(x) = x^2", "g(x) = x^2 + 1"], "g med f");
    await t.casEnter(1, "f(x) := x^2 + 3");
    await expect(["f(x) = x^2 + 3", "g(x) = x^2 + 4"], "g med den nye f");
    assert.equal(await graphAt("g", 2), "8");
  });

  // D335 (T9): grafen til `f'(x)` heter `f'` og følger f.
  it("gir grafen til f'(x) navnet f' og lar den følge f", async () => {
    await t.casTypeAll("f(x) := x^2", "f'(x)");
    await expect(["f(x) = x^2", "f'(x) = 2*x"], "f' med f");
    assert.equal(await graphAt("f'", 3), "6");
    await t.casEnter(1, "f(x) := x^3");
    await expect(["f(x) = x^3", "f'(x) = 3*x^2"], "f' med den nye f");
  });

  // R-a: ett navn har én definisjon; raden som definerer det på nytt, får feilen og en knapp.
  it("avviser en ny definisjon av a og lar p følge den første", async () => {
    await t.casTypeAll("a := 3", "p(x) := a x^2");
    const row = await t.casType("a := 5", { rejected: true });
    await t.casLine(row).getByText("a er alt definert i rad 1.").waitFor();
    await t.casLine(row).getByRole("button", { name: "Gå til rad 1" }).waitFor();
    assert.equal(await graphAt("p", 1), "3");
    assert.equal((await t.casRows())[0].output.text, "a = 3");
  });

  // R2 (G1, #142): glideren eies av raden. Et tall under som bygger på f (`f(2)`), viser tallet og
  // følger glideren sammen med grafen til f.
  it("lar et tall under følge glideren sammen med grafen", async () => {
    await t.casTypeWithSliders("f(x) := a x^3");
    // Ingen gliderrad settes inn: raden eier glideren selv.
    assert.deepEqual(
      (await t.casRows()).map((r) => r.defines),
      ["f"],
    );
    const row = await t.casType("f(2)");
    assert.equal(row, 2);
    const at = async () => (await t.casRows())[row - 1].output?.text;
    assert.equal(await at(), "8");
    const slider = t.casLine(1).getByRole("slider", { name: "Glider a" });
    await slider.fill("2");
    await t.until(async () => (await t.rowSlider("a"))?.slider.value === 2, "glideren");
    await t.until(async () => (await graphAt("f", 2)) === "16", "grafen med a = 2");
    await t.until(async () => (await at()) === "16", "tallet med a = 2");
    assert.equal((await t.casRows())[0].output.text, "f(x) = a*x^3");
  });

  // G1: gliderne eies av raden, og angre tar dem bort.
  it("lager gliderne på raden uten nye rader, og angre tar dem bort", async () => {
    await t.casTypeWithSliders("g(x) := m x + 1");
    const rows = await t.casRows();
    assert.deepEqual(
      rows.map((r) => r.defines),
      ["g"],
    );
    assert.ok(!rows[0].error, "definisjonen ser glideren");
    const row = await t.casType("g(2)");
    const slider = t.casLine(1).getByRole("slider", { name: "Glider m" });
    await slider.fill("3");
    await t.until(async () => (await t.rowSlider("m"))?.slider.value === 3, "glideren");
    // Et tall som bygger på g, viser glidertallet som grafen (#142).
    await t.until(async () => (await t.casRows())[row - 1].output?.text === "7", "g(2) med m = 3");
    assert.equal(await graphAt("g", 2), "7");
    // Angre tilbake til før «Lag glidere»: raden eier ingen glidere, og den spør igjen.
    for (let i = 0; i < 6 && (await t.casRows())[0]?.rowSliders?.length; i++) await t.rpc("undo");
    const back = await t.casRows();
    assert.equal(back[0].rowSliders?.length ?? 0, 0);
    assert.deepEqual(back[0].undefinedNames, ["m"]);
  });

  // H2: `f(x) = 2` med f definert over er en likning med den definerte f, ikke en ny definisjon.
  it("leser f(x) = 2 som likning når f er definert over", async () => {
    await t.casType("f(x) := x");
    const row = await t.casType("f(x) = 2");
    const line = (await t.casRows())[row - 1];
    assert.equal(line.definedIn, 1);
    assert.ok(!line.interpretation, "ingen «Definer»-valg");
    assert.equal(line.output?.text, "x = 2");
    await t
      .casLine(row)
      .getByText(/f er definert i rad 1/)
      .waitFor();
  });

  // R3: en kule og et plan svarer med likningen, som en sirkel.
  it("svarer med likningen til en kule og et plan", async () => {
    // Rommet er egen flate: kule og plan skrives i 3D-fanen.
    await t.app("3D");
    await t.show("CAS");
    await t.casTypeAll("k := Kule((0, 0, 0), 2)", "p := Plan((0, 0, 1), (1, 0, 1), (0, 1, 1))");
    await expect(["x^2 + y^2 + z^2 = 4", "z = 1"], "likningene");
  });

  it("CAS-hjelperne finner raden etter inntastingen, og åpner Steg for steg", async () => {
    await t.casView("Steg for steg");
    await t.casView("CAS");
    await t.casType("f(x) = x^2");
    const line = await t.casRowFor("f(x) = x^2");
    await line.getByRole("button", { name: "Egenskaper for rad 1" }).waitFor();
    const box = await t.casProperties("f(x) = x^2");
    await box.getByRole("button", { name: "Ferdig", exact: true }).click();
  });
});
