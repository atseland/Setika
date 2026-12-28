// Tastene i CAS-feltet slik eleven trykker dem, ett og ett: Enter etter en eksponent (#155), raske
// piltaster (#166) og parentesene feltet lukker (#47). Tastene sendes gjennom nettleseren, aldri limt inn.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start, webSkip } from "./harness.mjs";

let t;

const NAMED = new Set(["Enter", "Backspace", "Home", "End", "ArrowLeft", "ArrowRight"]);

describe("inntasting i CAS-feltet", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const list = () => t.page.getByRole("listbox", { name: "Forslag" });
  /** LaTeX-en i feltet nederst med `|` ved markøren, uten å endre feltet. */
  const shape = () =>
    t.page.evaluate(() => {
      const el = document.querySelector("#cas-ny");
      const [value, at] = [el.value, el.position];
      el.insert("Q", { silenceNotifications: true });
      const marked = el.value.replace("Q", "|").replaceAll("\\placeholder{}", "□");
      el.setValue(value, { silenceNotifications: true });
      el.position = at;
      return marked
        .replaceAll(" ", "")
        .replaceAll("\\left(", "(")
        .replace(/\\frac(\d)(\d)/g, "\\frac{$1}{$2}");
    });
  /** Tøm feltet nederst og trykk tastene; `keys` er tegn, eller navn på taster. */
  async function press(...keys) {
    await t.field().fill("");
    await t.field().focus();
    // `type` skriver også tegn tastaturet i testen ikke har (ø).
    for (const key of keys.flat().flatMap((k) => (NAMED.has(k) ? [k] : k.split(""))))
      await (NAMED.has(key) ? t.page.keyboard.press(key) : t.page.keyboard.type(key));
    await t.idle();
  }
  /** Teksten uten mellomrom, med `*` for gangeprikken feltet viser. */
  const plain = (text) => text.replace(/\s/g, "").replaceAll("·", "*");
  const inputs = async () => (await t.casRows()).map((r) => plain(r.input));
  const activeRow = () =>
    t.page.evaluate(() => document.activeElement?.closest("[data-cas-row]")?.dataset.casRow);

  it("Enter regner et helt uttrykk, også med markøren i en eksponent, brøk eller indeks (#155)", async () => {
    await t.casOpen();
    const cases = [
      ["k(x):=e^x", "k(x):=e^x"],
      ["m(x):=x*e^x", "m(x):=x*e^x"],
      ["n(x):=ex", "n(x):=ex"],
      [["x_max", "ArrowRight", ":=3"], "x_{max}:=3"],
      ["2^x", "2^x"],
      ["e^(2x)", "e^((2x))"],
      ["1/x", "1/x"],
      ["2e", "2e"],
    ];
    for (const [i, [text, want]] of cases.entries()) {
      await press(text);
      await t.page.keyboard.press("Enter");
      await t.until(async () => (await inputs()).length === i + 1, `rad ${i + 1}`);
      const row = (await t.casRows())[i];
      assert.equal(plain(row.input), want);
      assert.equal(row.error ?? null, null, text);
    }
  });

  it("fullføringen virker fortsatt, også i en eksponent og en brøk, og ikke i en indeks (#155)", async () => {
    await t.casOpen();
    for (const [text, want] of [
      ["Nullp", "Nullpunkt(|)"],
      ["2^sqr", "2^{sqrt(|)}"],
      ["1/sqr", "\\frac{1}{sqrt(|)}"],
      ["Løs(Nullp", "Løs(Nullpunkt(|))"],
    ]) {
      await press(text);
      await list().waitFor();
      await t.page.keyboard.press("Enter");
      await t.idle();
      assert.equal(await shape(), want, text);
    }
    await press("x_ma");
    assert.equal(await list().isVisible(), false, "x_ma er starten på et navn");
  });

  it("to raske piltaster går to rader, og tegn rett etter en piltast går ikke tapt (#166)", async () => {
    for (const text of ["1+1", "2+2", "3+3", "4+4"]) await t.type(text);
    for (const [keys, row] of [
      [["ArrowUp", "ArrowUp"], "3"],
      [["ArrowUp", "ArrowUp", "ArrowUp"], "2"],
      [["ArrowUp", "ArrowUp", "ArrowDown"], "4"],
    ]) {
      await t.field().focus();
      await t.idle();
      // Alle tastene sendes uten å vente på svar imellom.
      await Promise.all(keys.map((key) => t.page.keyboard.press(key)));
      await t.idle();
      assert.equal(await activeRow(), row, keys.join(" "));
    }
    await t.field().focus();
    await t.idle();
    await Promise.all(
      ["ArrowUp", "ArrowUp", "*", "5", "Enter"].map((k) => t.page.keyboard.press(k)),
    );
    await t.until(async () => (await inputs())[2] === "3+3*5", "tegnene i rad 3");
    assert.deepEqual(await inputs(), ["1+1", "2+2", "3+3*5", "4+4"]);
    assert.equal(await t.field().inputValue(), "");
  });

  it("siste tegn går ikke tapt når en piltast kommer rett etter det (#166)", async () => {
    for (const text of ["1+1", "2+2"]) await t.type(text);
    /**
     * Ekte taster mens tidtakerne i siden er forsinket, som på en opptatt maskin: MathLive sender
     * `input` fra en tidtaker, og piltasten kommer da alltid før den.
     */
    const burst = async (...keys) => {
      await t.page.evaluate(() => {
        window.realTimeout = window.setTimeout;
        window.setTimeout = (run, ms = 0, ...rest) => window.realTimeout(run, ms + 300, ...rest);
      });
      for (const key of keys) await t.page.keyboard.press(key);
      await t.page.evaluate(() => {
        window.setTimeout = window.realTimeout;
        return new Promise((done) => window.setTimeout(done, 400));
      });
    };
    // Feltet nederst.
    await t.field().focus();
    await t.idle();
    await burst("7", "ArrowUp");
    await t.idle();
    assert.equal(await activeRow(), "2");
    assert.equal(plain(await t.field().inputValue()), "7");
    // En lagret rad, opp og ned.
    await t.page.keyboard.press("End");
    for (const [key, digit, want] of [
      ["ArrowUp", "3", "2+23"],
      ["ArrowDown", "4", "2+234"],
    ]) {
      await burst(digit, key);
      await t.idle();
      assert.notEqual(await activeRow(), "2");
      await t.page.keyboard.press(key === "ArrowUp" ? "ArrowDown" : "ArrowUp");
      await t.idle();
      assert.equal(await activeRow(), "2");
      assert.equal(await t.page.evaluate(() => document.activeElement.value), want);
      await t.page.keyboard.press("End");
    }
  });

  /** Tidtakerne i siden forsinkes mens `run` går, så MathLives `input` alltid kommer etter neste tast. */
  const slowTimers = async (run) => {
    await t.page.evaluate(() => {
      window.realTimeout = window.setTimeout;
      window.setTimeout = (run, ms = 0, ...rest) => window.realTimeout(run, ms + 300, ...rest);
    });
    await run();
    await t.page.evaluate(() => {
      window.setTimeout = window.realTimeout;
      return new Promise((done) => window.setTimeout(done, 400));
    });
    await t.idle();
  };
  /** Teksten i feltet på rad `row`; en lagret rad uten felt har den i `data-text`. */
  const inRow = async (row) =>
    plain(
      await t.page.evaluate((row) => {
        const field = document.querySelector(`[data-cas-row="${row}"]`);
        return field.dataset.text ?? field.text;
      }, row),
    );
  /** Holder igjen den første gjøringen fra LaTeX til tekst mens `run` går. */
  const holdFirst = async (run) => {
    let release;
    let asked;
    let count = 0;
    const gate = new Promise((done) => (release = done));
    const first = new Promise((done) => (asked = done));
    const hold = async (route) => {
      const { command } = JSON.parse(route.request().postData() ?? "{}");
      if (command === "latex_to_input" && count++ === 0) {
        asked();
        await gate;
      }
      await route.fallback();
    };
    await t.page.route("**/rpc", hold);
    try {
      await run(first);
    } finally {
      release();
      await t.idle();
      await t.page.unroute("**/rpc", hold);
    }
  };

  it("en gjøring som er på vei når eleven går til en annen rad, skriver aldri over nyere tekst", {
    skip: webSkip("holder igjen kallet til testserveren"),
  }, async () => {
    for (const text of ["1+1", "2+2"]) await t.type(text);
    await t.casFocus(2);
    await t.page.keyboard.press("End");
    await t.idle();
    await holdFirst(async (first) => {
      await t.page.keyboard.press("3");
      await first;
      await t.page.keyboard.press("ArrowUp");
      await t.page.waitForFunction(() => document.activeElement?.dataset.casRow === "1");
      await t.page.keyboard.press("ArrowDown");
      await t.page.waitForFunction(() => document.activeElement?.dataset.casRow === "2");
      await t.page.keyboard.press("End");
      await t.page.keyboard.press("4");
      // Teksten med 4 er ferdig før gjøringen som holdes, slippes.
      await t.page.waitForTimeout(500);
    });
    assert.equal(await inRow(2), "2+234");
    assert.equal(await t.page.evaluate(() => document.activeElement.value), "2+234");
    await t.page.keyboard.press("Enter");
    await t.until(async () => (await inputs())[1] === "2+234", "raden regnes med begge tegnene");
    assert.deepEqual(await inputs(), ["1+1", "2+234"]);
  });

  it("tegn går ikke tapt når eleven klikker på en annen rad, eller går opp og ned, rett etter dem", async () => {
    for (const text of ["1+1", "2+2"]) await t.type(text);
    await t.casFocus(2);
    await t.page.keyboard.press("End");
    await t.idle();
    await slowTimers(async () => {
      await t.page.keyboard.press("3");
      await t.page.locator('[data-cas-row="1"]').click();
    });
    assert.equal(await activeRow(), "1");
    assert.equal(await inRow(2), "2+23");
    await t.casFocus(2);
    await t.page.keyboard.press("End");
    await t.idle();
    await slowTimers(async () => {
      for (const key of ["4", "ArrowUp", "ArrowDown", "End", "5"]) await t.page.keyboard.press(key);
    });
    assert.equal(await inRow(2), "2+2345");
    // Sletting, og tilbake til den lagrede raden.
    await slowTimers(async () => {
      for (const key of ["Backspace", "ArrowUp", "ArrowDown", "End", "Backspace"])
        await t.page.keyboard.press(key);
    });
    assert.equal(await inRow(2), "2+23");
    await t.page.keyboard.press("Escape");
    await t.idle();
    assert.equal(await inRow(2), "2+2");
    await t.page.keyboard.press("ArrowUp");
    await t.idle();
    assert.equal(await inRow(2), "2+2");
  });

  /** Skriv tegn til slutt i rad `row` uten Enter. */
  const writeIn = async (row, keys) => {
    await t.casFocus(row);
    await t.page.keyboard.press("End");
    await t.page.keyboard.type(keys);
    await t.idle();
  };
  const deleteButton = (row) =>
    t.page.getByRole("button", { name: `Slett rad ${row}`, exact: true });

  it("sletting av en rad tar bare med seg den raden, ikke det eleven har skrevet i de andre (#216)", async () => {
    for (const text of ["1+1", "2+2", "4+4"]) await t.type(text);
    await writeIn(1, "9");
    await writeIn(2, "3");
    // Skrevet, men uten mening for motoren: teksten finnes bare som LaTeX i feltet.
    await writeIn(3, "+");
    await t.page.evaluate(() => document.activeElement.insert("\\overline{7}"));
    await t.idle();
    const broken = await t.page.evaluate(() => document.activeElement.value);
    await writeIn(4, "7+7");
    await deleteButton(1).click();
    await t.until(async () => (await inputs()).length === 2, "raden er slettet");
    assert.deepEqual([await inRow(1), await inRow(3)], ["2+23", "7+7"]);
    await t.casFocus(2);
    await t.idle();
    assert.equal(await t.page.evaluate(() => document.activeElement.value), broken);
    // Angre: raden kommer tilbake uten det forkastede, og resten følger med igjen.
    await t.page
      .getByRole("button", { name: /^Angre/ })
      .first()
      .click();
    await t.until(async () => (await inputs()).length === 3, "angret");
    assert.deepEqual([await inRow(1), await inRow(2), await inRow(4)], ["1+1", "2+23", "7+7"]);
    // Raden med utkastet, og så feltet nederst: Enter regner det som sto der.
    await deleteButton(2).click();
    await t.until(async () => (await inputs()).length === 2, "slettet igjen");
    assert.equal(await inRow(3), "7+7");
    await t.casFocus(3);
    await t.page.keyboard.press("Enter");
    await t.until(async () => (await inputs()).length === 3, "feltet nederst regnes");
    assert.deepEqual(await inputs(), ["1+1", "4+4", "7+7"]);
    assert.equal(await inRow(4), "");
  });

  it("sletting av to like rader og av en rad med andre rader på flytter utkastene riktig (#216)", async () => {
    for (const text of ["5", "5", "A = (1, 2)", "6+6", "s = Linje(A, (3, 4))", "8+8"])
      await t.type(text);
    await writeIn(2, "1");
    await writeIn(4, "2");
    await writeIn(6, "3");
    await writeIn(7, "7");
    // To slettinger rett etter hverandre: den andre går først når den første er vist.
    await deleteButton(1).click();
    await t.until(async () => (await inputs()).length === 5, "den første");
    assert.deepEqual([await inRow(1), await inRow(3), await inRow(6)], ["51", "6+62", "7"]);
    await deleteButton(2).click();
    await t.until(async () => (await inputs()).length === 3, "punktet og det som bygget på det");
    assert.deepEqual(
      [await inRow(1), await inRow(2), await inRow(3), await inRow(4)],
      ["51", "6+62", "8+83", "7"],
    );
    await t.page
      .getByRole("button", { name: /^Angre/ })
      .first()
      .click();
    await t.until(async () => (await inputs()).length === 5, "angret");
    assert.deepEqual(
      [await inRow(1), await inRow(3), await inRow(5), await inRow(6)],
      ["51", "6+62", "8+83", "7"],
    );
  });

  it("feilet sletting, og sletting mens teksten gjøres om, mister ingenting (#216)", {
    skip: webSkip("holder igjen kallet til testserveren"),
  }, async () => {
    for (const text of ["1+1", "2+2"]) await t.type(text);
    await writeIn(3, "7+7");
    await t.casFocus(2);
    await t.page.keyboard.press("End");
    await t.idle();
    await holdFirst(async (first) => {
      await t.page.keyboard.press("3");
      await first;
      await deleteButton(1).click();
    });
    await t.until(async () => (await inputs()).length === 1, "raden er slettet");
    assert.deepEqual([await inRow(1), await inRow(2)], ["2+23", "7+7"]);
    const refuse = async (route) => {
      const { command } = JSON.parse(route.request().postData() ?? "{}");
      if (command === "cas_delete") await route.abort();
      else await route.fallback();
    };
    await t.page.route("**/rpc", refuse);
    await deleteButton(1).click();
    await t.idle();
    await t.page.unroute("**/rpc", refuse);
    t.errors.length = 0;
    assert.deepEqual([await inRow(1), await inRow(2)], ["2+23", "7+7"]);
    assert.deepEqual(await inputs(), ["2+2"]);
  });

  /** Holder igjen alle kall til `command` mens `run` går, så motoren er treg. */
  const holdCalls = async (command, run) => {
    let release;
    const gate = new Promise((done) => (release = done));
    const hold = async (route) => {
      if (JSON.parse(route.request().postData() ?? "{}").command === command) await gate;
      await route.fallback();
    };
    await t.page.route("**/rpc", hold);
    try {
      await run();
    } finally {
      release();
      await t.idle();
      await t.page.unroute("**/rpc", hold);
    }
  };
  const typeKeys = async (...keys) => {
    for (const key of keys)
      await (NAMED.has(key) ? t.page.keyboard.press(key) : t.page.keyboard.type(key));
  };
  /** Det feltet eleven står i, viser nå, uten å vente på motoren. */
  const inFocus = async () =>
    plain(await t.page.evaluate(() => document.activeElement.value ?? "")).replaceAll(
      "\\cdot",
      "*",
    );
  const slowEngine = { skip: webSkip("holder igjen kallet til testserveren") };

  it("det som skrives etter Enter før motoren er lastet, havner i neste rad (#211)", async () => {
    // Dokumentet har en rad fra før, som ikke skal bli skrevet over.
    await t.type("9+9");
    let release;
    const held = new Promise((resolve) => (release = resolve));
    const hold = async (route) => {
      await held;
      await route.fallback();
    };
    await t.page.route("**/rpc", hold);
    await t.page.route(/\.wasm$/, hold);
    try {
      await t.page.reload();
      await t.page.waitForFunction(() => document.activeElement?.id === "cas-ny");
      await typeKeys("1+1", "Enter");
      // Det sendte står til eleven skriver videre.
      assert.equal(await inFocus(), "1+1");
      await typeKeys("2+2", "Enter", "3+3", "Enter", "4+4");
      assert.equal(await inFocus(), "4+4");
    } finally {
      release();
      await t.page.unrouteAll({ behavior: "wait" });
    }
    await t.until(async () => (await inputs()).length === 4, "tre rader til");
    assert.deepEqual(await inputs(), ["9+9", "1+1", "2+2", "3+3"]);
    assert.deepEqual([await activeRow(), await inRow(5)], ["5", "4+4"]);
    await typeKeys("Enter");
    await t.until(async () => (await inputs()).length === 5, "rad 5");
    assert.deepEqual([(await inputs())[4], await inRow(6)], ["4+4", ""]);
  });

  it(
    "Enter henter radene på nytt når hentingen ved oppstart feilet (#211)",
    slowEngine,
    async () => {
      // Dokumentet har en rad fra før, som ikke skal bli skrevet over.
      await t.type("9+9");
      const refuse = async (route) => {
        const { command } = JSON.parse(route.request().postData() ?? "{}");
        if (!["ui_snapshot", "task_list"].includes(command)) return route.fallback();
        await held;
        await route.abort();
      };
      /** Hentingen feiler først når denne er ferdig. */
      let held;
      const alerts = t.page.locator(".toasts [role=alert]");
      /** Lukk varslene, så det neste som vises, er nytt. */
      const closeAlerts = async () => {
        while ((await alerts.count()) > 0) {
          await alerts.first().getByRole("button", { name: "Lukk" }).click();
          await t.idle();
        }
      };
      await t.page.route("**/rpc", refuse);
      try {
        await t.page.reload();
        await t.page.waitForFunction(() => document.activeElement?.id === "cas-ny");
        await alerts.first().waitFor();
        await t.idle();
        await closeAlerts();
        await t.page.locator("#cas-ny").click();
        await t.page.waitForFunction(() => document.activeElement?.id === "cas-ny");
        // Motoren svarer fortsatt ikke: eleven får en feil, og det skrevne står.
        await typeKeys("1+1", "Enter");
        await alerts.first().waitFor();
        await t.idle();
        assert.equal(await inFocus(), "1+1");
        // Også når eleven har skrevet videre før feilen kommer.
        let release;
        held = new Promise((done) => (release = done));
        await typeKeys("Enter", "2+2", "Enter");
        release();
        await t.until(
          async () => (await inFocus()) === "1+1",
          "den første raden får feltet tilbake",
        );
      } finally {
        await t.page.unroute("**/rpc", refuse);
        t.errors.length = 0;
      }
      await typeKeys("Enter");
      await t.until(async () => (await inputs()).length === 2, "rad 2");
      assert.deepEqual([await inputs(), await inRow(3)], [["9+9", "1+1"], "2+2"]);
      await typeKeys("Enter");
      await t.until(async () => (await inputs()).length === 3, "rad 3");
      assert.deepEqual(await inputs(), ["9+9", "1+1", "2+2"]);
    },
  );

  it(
    "det som skrives etter Enter mens raden regnes, havner i neste rad (#211)",
    slowEngine,
    async () => {
      await t.casOpen();
      for (const command of ["cas_eval", "latex_to_input"]) {
        await t.reset();
        await t.casOpen();
        await holdCalls(command, async () => {
          await typeKeys(
            "1+1",
            "Enter",
            "Enter",
            "(2",
            "End",
            "*3",
            "Enter",
            "5",
            "Backspace",
            "6",
          );
          assert.equal(await inFocus(), "6");
        });
        await t.until(async () => (await inputs()).length === 2, "to rader");
        assert.deepEqual(await inputs(), ["1+1", "(2)*3"], command);
        assert.deepEqual([await activeRow(), await inRow(3)], ["3", "6"], command);
      }
    },
  );

  /** Lim inn i feltet eleven står i, med det utklippstavlen har av hver type. */
  const pasteNow = (types) =>
    t.page.evaluate((types) => {
      const data = new DataTransfer();
      for (const [type, text] of Object.entries(types)) data.setData(type, text);
      document.activeElement.shadowRoot.activeElement.dispatchEvent(
        new ClipboardEvent("paste", {
          clipboardData: data,
          bubbles: true,
          cancelable: true,
          composed: true,
        }),
      );
    }, types);

  it(
    "det som limes inn etter Enter mens raden regnes, havner i neste rad (#211)",
    slowEngine,
    async () => {
      const formula = { "application/x-latex": "\\frac{1}{2}", "text/plain": "\\frac{1}{2}" };
      for (const [types, want, twice] of [
        [formula, "1/2", "(1/2)(1/2)"],
        [{ "application/x-latex": "\\frac{1}{2}" }, "1/2", "(1/2)(1/2)"],
        [{ "text/plain": "3+3" }, "3+3", "3+33+3"],
      ]) {
        // Nederst, og på en lagret rad med en rad under.
        await t.reset();
        await t.casOpen();
        await holdCalls("cas_eval", async () => {
          await typeKeys("2+2", "Enter");
          await pasteNow(types);
        });
        await t.until(async () => (await inputs()).length === 1, "raden");
        await typeKeys("Enter");
        await t.until(async () => (await inputs()).length === 2, "det innlimte");
        assert.deepEqual(await inputs(), ["2+2", want], JSON.stringify(types));
        await t.casFocus(1);
        await typeKeys("End", "3");
        await t.idle();
        await holdCalls("cas_eval", async () => {
          await typeKeys("Enter");
          await pasteNow(types);
          assert.equal(await activeRow(), "2");
        });
        await typeKeys("Enter");
        await t.until(async () => (await inputs())[1] !== want, "raden under");
        assert.deepEqual(await inputs(), ["2+23", twice], JSON.stringify(types));
      }
    },
  );

  it(
    "klipp ut og angre etter Enter mens raden regnes, rører ikke det sendte (#211)",
    slowEngine,
    async () => {
      const copied = () => t.page.evaluate(() => window.__copied);
      /** Husk formelen som legges på utklippstavlen. */
      const keepCopied = () =>
        t.page.evaluate(() => {
          const clipboard = DataTransfer.prototype;
          const own = Object.getOwnPropertyDescriptor(clipboard, "setData").value;
          clipboard.setData = function (type, text) {
            if (type === "application/x-latex") window.__copied = text;
            own.call(this, type, text);
          };
        });
      await t.casOpen();
      await keepCopied();
      await holdCalls("cas_eval", async () => {
        await typeKeys("2+2", "Enter");
        await t.page.keyboard.press("Shift+ArrowLeft");
        await t.page.keyboard.press("ControlOrMeta+x");
        // Som med en motor som svarer straks: raden er sendt, og feltet er neste rad.
        assert.equal(await inFocus(), "");
      });
      await t.until(async () => (await inputs()).length === 1, "raden");
      assert.deepEqual([await inputs(), await inRow(2), await copied()], [["2+2"], "", "2"]);
      // Uten Enter klippes det ut som før.
      await typeKeys("7+8");
      await t.page.keyboard.press("Shift+ArrowLeft");
      await t.page.keyboard.press("ControlOrMeta+x");
      await t.idle();
      assert.deepEqual([await inRow(2), await copied()], ["7+", "8"]);
      // Angre i feltet virker som når svaret er kommet: på neste rad, ikke på det sendte.
      await t.field().fill("3+3");
      await t.idle();
      await holdCalls("cas_eval", async () => {
        await typeKeys("Enter");
        await t.page.keyboard.press("ControlOrMeta+z");
        assert.notEqual(await inFocus(), "3+");
        await t.page.keyboard.press("ControlOrMeta+a");
        await typeKeys("Backspace", "5");
      });
      await t.until(async () => (await inputs()).length === 2, "rad 2");
      assert.deepEqual([await inputs(), await inRow(3)], [["2+2", "3+3"], "5"]);
    },
  );

  it(
    "Enter på en lagret rad som regnes, flytter det neste tegnet til raden under (#211)",
    slowEngine,
    async () => {
      for (const text of ["1+1", "2+2"]) await t.type(text);
      await t.casFocus(1);
      await typeKeys("End", "3");
      await t.idle();
      await holdCalls("cas_eval", async () => {
        await typeKeys("Enter", "4", "Enter", "(", "7");
        assert.equal(await activeRow(), "3");
      });
      await t.until(async () => (await inputs())[1] === "2+24", "begge radene er regnet");
      assert.deepEqual(await inputs(), ["1+13", "2+24"]);
      assert.deepEqual([await activeRow(), await inRow(3)], ["3", "(7)"]);
    },
  );

  it(
    "feiler raden, står den med feilen, og det som ble skrevet etterpå, kommer etter den (#211)",
    slowEngine,
    async () => {
      for (const [bad, command] of [
        ["1+", "cas_eval"],
        ["1+", "latex_to_input"],
        ["\\overline{7}", "latex_to_input"],
      ]) {
        await t.reset();
        await t.casOpen();
        const card = t.page.locator("#cas-error-1");
        await holdCalls(command, async () => {
          if (bad.startsWith("\\"))
            await t.page.evaluate((latex) => document.activeElement.insert(latex), bad);
          else await typeKeys(bad);
          await typeKeys("Enter", "2+2", "Enter", "3+3");
        });
        await card.waitFor();
        assert.deepEqual(await inputs(), [], bad);
        assert.equal(await activeRow(), "1");
        assert.equal(await inFocus(), bad);
        // Raden rettes: resten kommer fram etter tur.
        await t.field().fill("");
        await typeKeys("1+1", "Enter");
        await t.until(async () => (await inputs()).length === 1, "rad 1");
        assert.deepEqual([await activeRow(), await inRow(2)], ["2", "2+2"]);
        await typeKeys("Enter");
        await t.until(async () => (await inputs()).length === 2, "rad 2");
        // En tømt rad slipper den neste fram.
        assert.equal(await inRow(3), "3+3");
      }
    },
  );

  it(
    "en rad som feiler mens eleven skriver, får ingen av tegnene, og en tømt rad slipper den neste fram (#211)",
    slowEngine,
    async () => {
      await t.casOpen();
      await holdCalls("cas_eval", () => typeKeys("1+", "Enter", "2", "+", "2"));
      assert.equal(await inFocus(), "1+");
      await holdCalls("cas_eval", async () => {
        await typeKeys("Enter", "4+4", "Enter", "5");
      });
      assert.deepEqual(await inputs(), []);
      assert.equal(await inFocus(), "1+");
      await t.field().fill("");
      await t.idle();
      for (const want of ["4+4", "5", "2+2"]) {
        await typeKeys("Enter");
        await t.idle();
        assert.equal(await inRow(1), want);
        await t.field().fill("");
        await t.idle();
      }
    },
  );

  it(
    "en kommando for visningen tar ingen rad, og det som skrives etterpå, regnes (#211)",
    slowEngine,
    async () => {
      await t.casOpen();
      await holdCalls("latex_to_input", () => typeKeys("ZoomInn()", "Enter", "1+1", "Enter", "2"));
      await t.until(async () => (await inputs()).length === 1, "raden etter kommandoen");
      assert.deepEqual([await inputs(), await activeRow(), await inRow(2)], [["1+1"], "2", "2"]);
    },
  );

  it(
    "et verktøy på en lagret rad lar det eleven skriver nederst, stå under den nye raden (#211)",
    slowEngine,
    async () => {
      await t.type("x-4");
      const solve = () => t.page.getByRole("button", { name: "Løs", exact: true }).first().click();
      const writeWhile = async (digit) => {
        await solve();
        await t.page.locator("#cas-ny").click();
        await t.page.waitForFunction(() => document.activeElement?.id === "cas-ny");
        await typeKeys("End", digit);
      };
      await writeIn(2, "7");
      await t.casFocus(1);
      await holdCalls("cas_eval", () => writeWhile("8"));
      await t.until(async () => (await inputs()).length === 2, "den nye raden");
      assert.deepEqual(await inputs(), ["x-4", "$1=0"]);
      assert.equal(await inRow(3), "78");
      // Kallet feiler: ingen ny rad, og teksten står.
      const refuse = async (route) => {
        const { command } = JSON.parse(route.request().postData() ?? "{}");
        await (command === "cas_eval" ? route.abort() : route.fallback());
      };
      await t.casFocus(1);
      await t.page.route("**/rpc", refuse);
      await writeWhile("9");
      await t.idle();
      await t.page.unroute("**/rpc", refuse);
      t.errors.length = 0;
      assert.equal((await inputs()).length, 2);
      assert.equal(await inRow(3), "789");
    },
  );

  it("skjermtastaturet skriver også i neste rad etter Enter (#211)", slowEngine, async () => {
    await t.casOpen();
    await t.page
      .locator(".komponist")
      .getByRole("button", { name: /tastatur/i })
      .click();
    const key = (name) =>
      t.page.locator("[data-keyboard]").getByRole("button", { name, exact: true }).first();
    await key("7").waitFor();
    await holdCalls("cas_eval", async () => {
      await typeKeys("1+1", "Enter");
      await key("7").click();
      await key("8").click();
      assert.equal(await inFocus(), "78");
    });
    await t.until(async () => (await inputs()).length === 1, "rad 1");
    assert.deepEqual([(await inputs())[0], await inRow(2)], ["1+1", "78"]);
  });

  it("en parentes lukkes med markøren mellom, og ) går forbi den (#47)", async () => {
    await t.casOpen();
    for (const [keys, want] of [
      [["2*("], "2\\cdot(|)"],
      [["Løs("], "Løs(|)"],
      [["2*(x+1)"], "2\\cdot(x+1)|"],
      [["2*(x+1)*3"], "2\\cdot(x+1)\\cdot3|"],
      [["((1+2)*3)"], "((1+2)\\cdot3)|"],
      [["1/("], "\\frac{1}{(|)}"],
      [["1/(x+1)"], "\\frac{1}{(x+1)|}"],
      [["f(1/2)"], "f(\\frac{1}{2})|"],
      [["f(1/2,3)"], "f(\\frac{1}{2},3)|"],
      [["2^("], "2^{(|)}"],
      [["5^(11)+2"], "5^{(11)}+2|"],
      [["2^(f(x))+1"], "2^{(f(x))}+1|"],
      // Tomt par, også nøstet.
      [["2*(", "Backspace"], "2\\cdot|"],
      [["f((", "Backspace"], "f(|)"],
      [["(x", "Backspace", "Backspace"], "|"],
      [["(x", "ArrowLeft", "Backspace"], "|x)"],
      // Innhold til høyre: eleven setter parentes rundt noe som finnes.
      [["x+1", "Home", "("], "(|x+1"],
      [["x+1", "Home", "(", "End", ")"], "(x+1)|"],
      [["x+1)", "Home", "("], "(|x+1)"],
      [["f(,2)", "Home", "ArrowRight", "ArrowRight", "("], "f((|),2)"],
      // De andre klammene er som før.
      [["[1"], "[1|"],
      [["(1,2)"], "(1,2)|"],
    ]) {
      await press(keys);
      const got = await shape();
      assert.equal(got, want, keys.join(" "));
    }
    // Markert tekst får parentesen rundt seg.
    await press("x+1");
    await t.page.keyboard.press("Shift+ArrowLeft");
    await t.page.keyboard.press("Shift+ArrowLeft");
    await t.page.keyboard.press("Shift+ArrowLeft");
    await t.page.keyboard.press("(");
    assert.equal(await shape(), "(x+1)|");
  });

  it("angre, innliming, svar i parentesen, punkt og tomt par følger det eleven skrev (#47)", async () => {
    await t.casOpen();
    await press("2*(");
    assert.equal(plain(await t.field().inputValue()), "2*()");
    await t.page.keyboard.press("ControlOrMeta+z");
    await t.idle();
    assert.equal(await shape(), "2\\cdot|");

    // Skjermleseren leser verdien i tastemottakeren.
    const said = () =>
      t.page.evaluate(() =>
        document
          .querySelector("#cas-ny")
          .shadowRoot.activeElement.textContent.replace(/\u200b/g, "")
          .trim(),
      );
    await press("2*(x+1");
    assert.equal(await said(), "2 ganger venstre parentes x pluss 1 høyre parentes");

    // Innlimt tekst får ingen ekstra parentes, heller ikke inni et par eleven har åpnet.
    const paste = async (text) => {
      await t.page.evaluate((text) => {
        const data = new DataTransfer();
        data.setData("text/plain", text);
        document.querySelector("#cas-ny").shadowRoot.activeElement.dispatchEvent(
          new ClipboardEvent("paste", {
            clipboardData: data,
            bubbles: true,
            cancelable: true,
            composed: true,
          }),
        );
      }, text);
      await t.idle();
    };
    await press("");
    await paste("2*(x+1)");
    assert.equal(plain(await t.field().inputValue()), "2(x+1)");
    await press("3*(");
    await paste("(x+1)*2");
    assert.equal(plain(await t.field().inputValue()), "3*((x+1)*2)");

    await press("A:=(1,2)", "Enter");
    await t.until(async () => (await inputs())[0] === "A:=(1,2)", "punktet");
    assert.equal((await t.casRows())[0].error ?? null, null);
    // Uten `)`: raden er likevel hel.
    await press("Løs(x^2=4", "Enter");
    await t.until(async () => (await t.casAnswer(2)) === "x = -2 ∨ x = 2", "svaret på rad 2");

    await press("Utvid((x+1)^2)", "Enter");
    await t.until(async () => (await t.casAnswer(3)) === "x^2 + 2*x + 1", "svaret på rad 3");
    await press("2*(");
    await t.casLine(3).locator(".result-answer[data-pickable]").first().click();
    await t.idle();
    assert.equal(plain(await t.field().inputValue()), "2*(x^2+2x+1)");
    // En lagret rad redigeres med de samme reglene.
    await press("");
    for (const key of ["ArrowUp", "End", "+", "(", "3", ")", "*", "2", "Enter"])
      await t.page.keyboard.press(key);
    await t.until(async () => (await inputs())[2] === "Utvid((x+1)^2)+(3)*2", "endret rad 3");
    // Et tomt par som sendes, gir motorens egen feil, uten en plassholder i teksten.
    await press("sin(", "Enter");
    await t.until(async () => t.inputError().isVisible(), "feilen for sin()");
    assert.doesNotMatch(await t.field().inputValue(), /placeholder|□/);
  });

  it("skjermtastaturet lukker parentesen som tastene (#47)", async () => {
    await t.casOpen();
    await t.field().fill("");
    await t.field().focus();
    await t.page.getByRole("button", { name: "Matematisk tastatur" }).first().click();
    const key = (name) =>
      t.page.locator("[data-keyboard]").getByRole("button", { name, exact: true }).click();
    for (const name of ["2", "·", "("]) await key(name);
    await t.idle();
    assert.equal(await shape(), "2\\cdot(|)");
    for (const name of ["x", ")", "+"]) await key(name);
    await t.idle();
    assert.equal(await shape(), "2\\cdot(x)+|");
  });

  it("«De ukjente skrives etter semikolon» har rett-knapp som regner raden (#54)", async () => {
    await t.casOpen();
    for (const [i, [text, fixed, answer]] of [
      ["Løs(40x+500=900, x)", "Løs(40x + 500 = 900; x)", "x = 10"],
      ["Løs({x+y=5, x-y=1}, {x, y})", "Løs(x + y = 5, x - y = 1; x, y)", "x = 3, y = 2"],
    ].entries()) {
      await t.casType(text);
      const button = t.casLine(i + 1).getByRole("button", { name: `Mente du ${fixed}?` });
      await button.click();
      await t.until(async () => (await t.casAnswer(i + 1)) !== undefined, `svaret på «${fixed}»`);
      assert.equal(await t.casAnswer(i + 1), answer);
      assert.equal((await t.casRows())[i].input, fixed);
      await button.waitFor({ state: "detached" });
    }
  });
});
