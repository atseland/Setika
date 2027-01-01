// Mattefeltet i CAS (B15): tastene i MathLive-feltet. Piltastene ved kantene av bokser og brøk
// følger brukerens valg i B15; det meste er MathLives standard, opp/ned i brøk er overstyrt.
import assert from "node:assert/strict";
import { after, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

const COMPOSER = "#cas-ny";

/**
 * Sett `latex` i komponisten med markøren der `Q` står i `marked`, trykk `key`, og gi LaTeX med `Q`
 * der markøren endte, og om feltet fortsatt har fokus (ellers er raden byttet).
 */
async function press(latex, marked, key) {
  await t.field().focus();
  const found = await t.page.evaluate(
    ([selector, latex, marked]) => {
      const el = document.querySelector(selector);
      for (let p = 0; p <= 40; p++) {
        el.setValue(latex, { silenceNotifications: true });
        if (p > el.lastOffset) break;
        el.position = p;
        el.insert("Q", { silenceNotifications: true });
        if (el.getValue("latex") === marked) {
          el.setValue(latex, { silenceNotifications: true });
          el.position = p;
          return p;
        }
      }
      return -1;
    },
    [COMPOSER, latex, marked],
  );
  assert.ok(found >= 0, `fant ikke ${marked} i ${latex}`);
  // MathLive tegner feltet på nytt i neste bilde; opp/ned bruker plasseringen av tegnene.
  await t.page.evaluate(
    () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))),
  );
  await t.page.keyboard.press(key);
  // Radbyttet skjer etter tasten (`MathField`, `move-out`); vent til det ville ha skjedd.
  await t.page.evaluate(() => new Promise((r) => setTimeout(r, 100)));
  return t.page.evaluate((selector) => {
    const el = document.querySelector(selector);
    const kept = document.activeElement === el;
    el.insert("Q", { silenceNotifications: true });
    const to = el.getValue("latex");
    el.setValue("", { silenceNotifications: true });
    return { to, kept };
  }, COMPOSER);
}

describe("mattefeltet i CAS", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());

  it("piltastene går ut av bokser og gjennom brøk, og bytter rad bare på øverste nivå", async () => {
    await t.casType("1");
    const cases = [
      // Bokser: høyrepil ved slutten går ut til høyre, venstrepil ved starten ut til venstre.
      ["x^{23}", "x^{23Q}", "ArrowRight", "x^{23}Q"],
      ["x^{23}", "x^{Q23}", "ArrowLeft", "xQ^{23}"],
      ["x_{23}", "x_{23Q}", "ArrowRight", "x_{23}Q"],
      ["\\sqrt{23}", "\\sqrt{23Q}", "ArrowRight", "\\sqrt{23}Q"],
      ["\\sqrt{23}", "\\sqrt{Q23}", "ArrowLeft", "Q\\sqrt{23}"],
      ["\\left|23\\right|", "\\left|23Q\\right|", "ArrowRight", "\\left|23\\right|Q"],
      // Brøk: høyrepil fra slutten av telleren til nevneren, ut først fra slutten av nevneren.
      ["\\frac{12}{34}", "\\frac{12Q}{34}", "ArrowRight", "\\frac{12}{Q34}"],
      ["\\frac{12}{34}", "\\frac{12}{34Q}", "ArrowRight", "\\frac{12}{34}Q"],
      ["\\frac{12}{34}", "\\frac{12}{Q34}", "ArrowLeft", "\\frac{12Q}{34}"],
      ["\\frac{12}{34}", "\\frac{Q12}{34}", "ArrowLeft", "Q\\frac{12}{34}"],
    ];
    for (const [latex, marked, key, expected] of cases) {
      const { to, kept } = await press(latex, marked, key);
      assert.equal(to, expected, `${key} fra ${marked}`);
      assert.ok(kept, `${key} fra ${marked} beholder fokus`);
    }

    // Opp/ned bytter mellom teller og nevner.
    for (const [marked, key, other] of [
      ["\\frac{1Q2}{34}", "ArrowDown", /^\\frac\{12\}\{.*Q.*\}$/],
      ["\\frac{12}{3Q4}", "ArrowUp", /^\\frac\{.*Q.*\}\{34\}$/],
    ]) {
      const { to, kept } = await press("\\frac{12}{34}", marked, key);
      assert.match(to, other, `${key} fra ${marked}`);
      assert.ok(kept, `${key} fra ${marked} beholder fokus`);
    }
    // Inne i en brøk eller boks bytter opp/ned ikke rad.
    for (const [latex, marked, key] of [
      ["\\frac{12}{34}", "\\frac{12}{3Q4}", "ArrowDown"],
      ["\\frac{12}{34}", "\\frac{1Q2}{34}", "ArrowUp"],
      ["x^{23}", "x^{2Q3}", "ArrowUp"],
    ]) {
      const { to, kept } = await press(latex, marked, key);
      assert.equal(to, marked, `${key} fra ${marked} blir stående`);
      assert.ok(kept, `${key} fra ${marked} bytter ikke rad`);
    }

    // På øverste nivå bytter pil opp rad, som før.
    await press("1+2", "1Q+2", "ArrowUp");
    await t.until(
      () => t.page.evaluate(() => document.activeElement?.closest('[data-cas-row="1"]') != null),
      "fokus på rad 1",
    );
  });

  it("`'` gir derivert-tegnet og `\\` åpner ikke LaTeX-modus", async () => {
    await t.casOpen();
    await t.field().focus();
    await t.page.keyboard.type("f'");
    await t.page.keyboard.press("\\");
    await t.page.keyboard.type("x");
    const latex = await t.page.evaluate(
      (selector) => document.querySelector(selector).getValue("latex"),
      COMPOSER,
    );
    assert.equal(latex, "f^{\\prime}x");
    await t.idle();
    assert.match(await t.field().inputValue(), /^f'\s*\*?\s*x$/);
  });

  it("`*` blir et gangetegn i feltet og leses som ganging (T10a)", async () => {
    await t.casOpen();
    await t.field().focus();
    await t.page.keyboard.type("a*b");
    const latex = await t.page.evaluate(
      (selector) => document.querySelector(selector).getValue("latex"),
      COMPOSER,
    );
    assert.equal(latex, "a\\cdot b");
    await t.idle();
    assert.match(await t.field().inputValue(), /^a\s*[*·]\s*b$/);
  });

  it("en ufullstendig tekst med `^` står hel i feltet, også med feilen over (S-4)", async () => {
    await t.casOpen();
    // Tekst motoren ikke kan gjøre om til LaTeX, vises som tekst i feltet. `\^` ble lest som en
    // aksent og slukte resten: feltet viste «Løs(x^». Feilen gjentar ikke teksten (D403), så feltet
    // er det eneste stedet den står.
    await t.casSet(1, "Løs(x^2 = ");
    const shown = async () => {
      await t.page.evaluate(
        () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))),
      );
      return t.page.evaluate((selector) => {
        const el = document.querySelector(selector);
        // Tegnene feltet tegner (ikke ascii-math, som ikke kjenner `\textasciicircum`).
        const drawn = el.shadowRoot.querySelector(".ML__content")?.textContent ?? "";
        return { ascii: drawn.replace(/[\u200b\s]+/g, ""), text: el.text };
      }, COMPOSER);
    };
    assert.match((await shown()).ascii, /Løs\(x\^2=/);
    await t.page.keyboard.press("Enter");
    await t.idle();
    assert.equal((await t.casError(1).innerText()).trim(), "Uttrykket er ikke fullført.");
    const after = await shown();
    assert.match(after.ascii, /Løs\(x\^2=/);
    assert.equal(after.text.trim(), "Løs(x^2 =");
  });

  it("en eksponent med ubalansert parentes gir feil, ikke svaret for det som stod før (#68)", async () => {
    await t.casOpen();
    await t.field().focus();
    // Delete fjerner `)` som feltet satte inn (D387), så det står `5+2^{(3}`, som ikke kan leses.
    for (const key of ["5", "+", "2", "^", "(", "Delete", "3"]) await t.page.keyboard.press(key);
    await t.idle();
    await t.page.keyboard.press("Enter");
    await t.idle();
    assert.equal(await t.casError(1).count(), 1);
    assert.equal((await t.casRows()).length, 0);
    // Kortet gjentar ikke det som står i feltet (D403), og viser aldri forrige lesbare tekst (#102).
    assert.equal(await t.casError(1).locator("code").count(), 0);
  });

  it("lesefeilen forsvinner når eleven redigerer, og viser aldri den forrige teksten, også i en lagret rad (#102)", async () => {
    await t.casOpen();
    /** Kortet står, uten kildelinje: det eleven skrev, står i feltet (D403). */
    const card = async (row) => {
      assert.equal(await t.casError(row).count(), 1, `kortet på rad ${row}`);
      assert.equal(await t.casError(row).locator("code").count(), 0, "kildelinje i kortet");
    };
    await t.field().focus();
    for (const key of ["g", "(", "t", ")", ":", "=", "t", "^", "(", "Delete", "2", "t"])
      await t.page.keyboard.press(key);
    await t.idle();
    await t.page.keyboard.press("Enter");
    await t.idle();
    await card(1);
    // Eleven skriver videre uten å lukke: kortet forsvinner, og Enter viser det igjen.
    await t.page.keyboard.press("4");
    await t.idle();
    assert.equal(await t.casError(1).count(), 0, "kortet står etter redigeringen");
    await t.page.keyboard.press("Enter");
    await t.idle();
    await card(1);
    // Eleven retter: feilen forsvinner, og raden regnes ut.
    await t.page.keyboard.press(")");
    await t.idle();
    await t.page.keyboard.press("Enter");
    await t.idle();
    assert.equal(await t.casError(1).count(), 0);
    assert.equal((await t.casRows()).length, 1);
    // En lagret rad som gjøres uleselig, viser ikke den lagrede teksten.
    await t.casType("2+3");
    await t.casFocus(2);
    await t.page.keyboard.press("End");
    for (const key of ["^", "(", "Delete", "4"]) await t.page.keyboard.press(key);
    await t.idle();
    await t.page.keyboard.press("Enter");
    await t.idle();
    await card(2);
    await t.page.keyboard.press("5");
    await t.idle();
    assert.equal(
      await t.casError(2).count(),
      0,
      "kortet står etter redigeringen i den lagrede raden",
    );
    await t.page.keyboard.press("Enter");
    await t.idle();
    await card(2);
  });

  it("en lesefeil gjelder ikke lenger når programmet setter ny tekst i feltet (#68)", async () => {
    await t.casOpen();
    await t.field().focus();
    for (const key of ["5", "+", "2", "^", "(", "Delete", "3"]) await t.page.keyboard.press(key);
    await t.idle();
    // Teksten settes av programmet (som en verktøyknapp eller `$n`), ikke tastet.
    await t.casSet(1, "2+3");
    await t.idle();
    await t.page.keyboard.press("Enter");
    await t.idle();
    assert.equal(await t.casError(1).count(), 0);
    assert.equal(await t.casAnswer(1), "5");
  });

  it("sifre og punktum blir i eksponenten, og ) som lukker den går ut (#60, D101 og D92)", async () => {
    await t.casOpen();
    const latex = () =>
      t.page.evaluate((selector) => document.querySelector(selector).getValue("latex"), COMPOSER);
    /** Tast `keys` (ett tegn eller en tastenavn om gangen) i en ny rad, og gi LaTeX og svaret. */
    const typed = async (keys) => {
      const row = (await t.casRows()).length + 1;
      await t.casSet(row, "");
      await t.field().focus();
      for (const key of keys) await t.page.keyboard.press(key);
      await t.idle();
      const got = await latex();
      await t.page.keyboard.press("Enter");
      await t.idle();
      const error = await t.casError(row).count();
      return { latex: got, answer: error ? undefined : await t.casAnswer(row) };
    };
    // Ett tegn om gangen, som eleven skriver dem.
    for (const [text, want, answer] of [
      ["3^14", "3^{14}", "4782969"],
      ["2^1.5", "2^{1.5}", undefined],
      ["x^2+1", "x^2+1", undefined],
      ["5^(11)+2", "5^{(11)}+2", "48828127"],
      ["3^14+2", "3^{14}+2", "4782971"],
      ["(x+1)^(2)", "(x+1)^{(2)}", undefined],
      ["e^(x+1)-1", "e^{(x+1)}-1", undefined],
    ]) {
      const got = await typed(text.split(""));
      assert.equal(got.latex, want, text);
      if (answer) assert.equal(got.answer, answer, text);
    }
    // En død `^`-tast (norsk tastatur) gir teksten `^1`, ikke tastene hver for seg.
    for (const [first, rest, want] of [
      ["3", ["4", "+", "2"], "3^{14}+2"],
      ["2", [".", "5"], "2^{1.5}"],
    ]) {
      const row = (await t.casRows()).length + 1;
      await t.casSet(row, "");
      await t.field().focus();
      await t.page.keyboard.press(first);
      await t.page.keyboard.insertText("^1");
      await t.idle();
      for (const key of rest) await t.page.keyboard.press(key);
      await t.idle();
      assert.equal(await latex(), want, want);
    }
    // Går eleven ut og inn igjen med pilene, står sifferet utenfor, og det gjettes ikke (#60).
    await typed(["3", "^", "1", "ArrowLeft", "ArrowRight", "4"]);
    assert.match(await t.casError((await t.casRows()).length + 1).innerText(), /første sifferet/);
    // Det samme når eleven går ut med mellomrom, eller fokus går bort og tilbake (review av S11).
    await typed(["3", "^", "1", "ArrowLeft", " ", "4"]);
    assert.match(await t.casError((await t.casRows()).length + 1).innerText(), /første sifferet/);
    {
      const row = (await t.casRows()).length + 1;
      await t.casSet(row, "");
      await t.field().focus();
      for (const key of "3^1") await t.page.keyboard.press(key);
      await t.page.evaluate((selector) => document.querySelector(selector).blur(), COMPOSER);
      await t.field().focus();
      await t.page.keyboard.press("4");
      await t.idle();
      await t.page.keyboard.press("Enter");
      await t.idle();
      assert.match(await t.casError(row).innerText(), /første sifferet/);
    }
    // Skjermtastaturet: `)` som lukker eksponentens parentes går ut.
    const row = (await t.casRows()).length + 1;
    await t.casSet(row, "");
    await t.field().focus();
    for (const key of "5^(11") await t.page.keyboard.press(key);
    await t.press(t.page.getByRole("button", { name: "Matematisk tastatur", exact: true }));
    const keyboard = t.page.getByRole("region", { name: "Matematisk tastatur" });
    await keyboard.waitFor();
    await keyboard.getByRole("button", { name: ")", exact: true }).click();
    await t.page.keyboard.press("+");
    await t.page.keyboard.press("2");
    await t.idle();
    assert.equal(await latex(), "5^{(11)}+2");
    await t.press(t.page.getByRole("button", { name: "Matematisk tastatur", exact: true }));
  });

  it("Backspace rett etter en eksponent sletter i den, og det som skrives etterpå står utenfor (#129)", async () => {
    await t.casOpen();
    const latex = () =>
      t.page.evaluate((selector) => document.querySelector(selector).getValue("latex"), COMPOSER);
    /** Tast `keys` ett om gangen i en ny rad, og gi LaTeX og svaret. */
    const typed = async (keys) => {
      const row = (await t.casRows()).length + 1;
      await t.casSet(row, "");
      await t.field().focus();
      for (const key of keys) await t.page.keyboard.press(key);
      await t.idle();
      const got = await latex();
      await t.page.keyboard.press("Enter");
      await t.idle();
      const error = await t.casError(row).count();
      return { latex: got, answer: error ? undefined : await t.casAnswer(row) };
    };
    for (const [keys, want, answer] of [
      [["x", "^", "2", "Backspace", "+", "1"], "x+1", undefined],
      [["3", "^", "1", "4", "Backspace", "5", "+", "2"], "3^{15}+2", "14348909"],
      [["3", "^", "1", "4", "Backspace", "Backspace", "+", "2"], "3+2", "5"],
      [
        ["2", "^", "x", "^", "4", "ArrowRight", "ArrowRight", "Backspace", "+", "1"],
        "2^{x}+1",
        undefined,
      ],
      [["e", "^", "(", "x", "+", "1", ")", "Backspace"], "e^{(x+1}", undefined],
    ]) {
      const got = await typed(keys);
      assert.equal(got.latex, want, keys.join(" "));
      if (answer) assert.equal(got.answer, answer, keys.join(" "));
    }
    // Indeks og eksponent: markøren havner ikke i indeksen når eksponenten forsvinner.
    {
      const row = (await t.casRows()).length + 1;
      await t.casSet(row, "x_1^2");
      await t.idle();
      await t.field().focus();
      await t.page.keyboard.press("End");
      for (const key of ["Backspace", "+", "1"]) await t.page.keyboard.press(key);
      await t.idle();
      assert.equal(await latex(), "x_1+1");
    }
    // Slutter eksponenten på en rot, går ⌫ inn i den, og neste ⌫ sletter der (står aldri fast).
    {
      const row = (await t.casRows()).length + 1;
      await t.casSet(row, "2^sqrt(x)");
      await t.idle();
      await t.field().focus();
      await t.page.keyboard.press("End");
      const before = await latex();
      await t.page.keyboard.press("Backspace");
      await t.page.keyboard.press("Backspace");
      await t.idle();
      assert.match(before, /x/);
      assert.doesNotMatch(await latex(), /x/);
    }
    // Skjermtastaturets ⌫ gjør det samme.
    await t.casSet((await t.casRows()).length + 1, "");
    await t.field().focus();
    for (const key of "3^14") await t.page.keyboard.press(key);
    await t.press(t.page.getByRole("button", { name: "Matematisk tastatur", exact: true }));
    const keyboard = t.page.getByRole("region", { name: "Matematisk tastatur" });
    await keyboard.waitFor();
    await keyboard.getByRole("button", { name: "Slett tegnet til venstre", exact: true }).click();
    await t.page.keyboard.press("+");
    await t.page.keyboard.press("2");
    await t.idle();
    assert.equal(await latex(), "3^1+2");
    await t.press(t.page.getByRole("button", { name: "Matematisk tastatur", exact: true }));
  });

  it("skjermtastaturet følger samme eksponentregel som tastaturet (#130, D101)", async () => {
    await t.casOpen();
    const latex = () =>
      t.page.evaluate((selector) => document.querySelector(selector).getValue("latex"), COMPOSER);
    await t.field().focus();
    await t.press(t.page.getByRole("button", { name: "Matematisk tastatur", exact: true }));
    const keyboard = t.page.getByRole("region", { name: "Matematisk tastatur" });
    await keyboard.waitFor();
    const key = (name) => keyboard.getByRole("button", { name, exact: true });
    /** `keys`: tastene på skjermtastaturet, eller `["fysisk", tast]` for det vanlige tastaturet. */
    const typed = async (keys) => {
      const row = (await t.casRows()).length + 1;
      await t.casSet(row, "");
      await t.field().focus();
      for (const k of keys) {
        if (Array.isArray(k)) await t.page.keyboard.press(k[1]);
        else await key(k).click();
      }
      await t.idle();
      const got = await latex();
      await t.page.keyboard.press("Enter");
      await t.idle();
      const error = await t.casError(row).count();
      return { latex: got, answer: error ? undefined : await t.casAnswer(row) };
    };
    for (const [keys, want, answer] of [
      [["x", "Potens", "1", "4", "+", "1"], "x^{14}+1", undefined],
      [["3", "Potens", "1", "4"], "3^{14}", "4782969"],
      [["2", "Potens", "1", ".", "5"], "2^{1.5}", undefined],
      [["x", "Potens", "2", "+", "1"], "x^2+1", undefined],
      [["5", "Potens", "(", "1", "1", ")", "+", "2"], "5^{(11)}+2", "48828127"],
      // Blandet: skjermtast og fysisk tast etter hverandre.
      [["3", "Potens", ["fysisk", "1"], "4", ["fysisk", "+"], "2"], "3^{14}+2", "4782971"],
      [["3", ["fysisk", "^"], "1", ["fysisk", "4"], "+", "2"], "3^{14}+2", "4782971"],
      // Potens rett etter en eksponent lager en ny inne i den, og overskriver den ikke.
      [["2", "Potens", "3", "Potens", "4"], "2^{3^4}", "2417851639229258349412352"],
      [["x", "Potens", "y", ["fysisk", "ArrowRight"], "Potens", "2"], "x^{y^2}", undefined],
      // Den fysiske `^`-tasten gjør det samme (#171).
      [["2", ["fysisk", "^"], "3", ["fysisk", "^"], "4"], "2^{3^4}", "2417851639229258349412352"],
      [
        [
          ["fysisk", "2"],
          ["fysisk", "^"],
          ["fysisk", "3"],
          ["fysisk", "^"],
          ["fysisk", "4"],
        ],
        "2^{3^4}",
        "2417851639229258349412352",
      ],
    ]) {
      const got = await typed(keys);
      const label = keys.flat().join(" ");
      assert.equal(got.latex, want, label);
      if (answer) assert.equal(got.answer, answer, label);
    }
    // Med fokus på tastene (tastaturbrukere) huskes hoppet også.
    await t.casSet((await t.casRows()).length + 1, "");
    await t.field().focus();
    for (const k of ["3", "Potens", "1", "4", "+", "1"]) {
      await key(k).focus();
      await t.page.keyboard.press("Enter");
    }
    await t.idle();
    assert.equal(await latex(), "3^{14}+1");
    await t.press(t.page.getByRole("button", { name: "Matematisk tastatur", exact: true }));
  });

  it("og og eller skrevet for hånd blir tegnene motoren leser, også fra skjermtastaturet (#286)", async () => {
    await t.casOpen();
    const latex = () =>
      t.page.evaluate((selector) => document.querySelector(selector).getValue("latex"), COMPOSER);
    const fresh = async () => {
      const row = (await t.casRows()).length + 1;
      await t.casSet(row, "");
      await t.field().focus();
      return row;
    };
    for (const [text, want] of [
      ["x>0 og y>1", "x>0\\land y>1"],
      ["x>a og y>1", "x>a\\land y>1"],
      ["x<1 eller x>3", "x<1\\lor x>3"],
      ["x^a or x>3", "x^{a}\\lor x>3"],
      // Navn som slutter på ordet, og ordet uten noe foran, står.
      ["2+blog +1", "2+blog+1"],
      ["og +1", "og+1"],
    ]) {
      const row = await fresh();
      for (const key of text) await t.page.keyboard.press(key === " " ? "Space" : key);
      await t.idle();
      assert.equal(await latex(), want, text);
      await t.page.keyboard.press("Enter");
      await t.idle();
      if (/land|lor x>3$/.test(want) && !want.includes("^"))
        assert.equal(await t.casError(row).count(), 0, text);
    }
    await fresh();
    for (const key of "x>a") await t.page.keyboard.press(key);
    await t.press(t.page.getByRole("button", { name: "Matematisk tastatur", exact: true }));
    const keyboard = t.page.getByRole("region", { name: "Matematisk tastatur" });
    const key = (name) => t.press(keyboard.getByRole("button", { name, exact: true }));
    await t.press(keyboard.getByRole("tab", { name: "ABC" }));
    for (const name of ["Mellomrom", "o", "g", "Mellomrom", "y"]) await key(name);
    assert.equal(await latex(), "x>a\\land y");
  });

  it("e-notasjon tast for tast står som skrevet og leses som en tierpotens (#167, B18)", async () => {
    await t.casOpen();
    const latex = () =>
      t.page.evaluate((selector) => document.querySelector(selector).getValue("latex"), COMPOSER);
    for (const [text, want, answer] of [
      ["erf(1e2)", "erf(1e2)", undefined],
      ["1e2+1", "1e2+1", "101"],
      ["(1e3)", "(1e3)", "1000"],
      ["2.5e-3+1", "2.5e-3+1", undefined],
      ["1E5+1", "1E5+1", "100001"],
      ["1e2x+1", "1e2x+1", undefined],
      ["Normalfordeling(0, 1, 1e200)", "Normalfordeling(0,\\,1,\\,1e200)", undefined],
      // Eulers tall er uendret.
      ["2e+1", "2e+1", undefined],
    ]) {
      const row = (await t.casRows()).length + 1;
      await t.casSet(row, "");
      await t.field().focus();
      for (const key of text) await t.page.keyboard.press(key);
      await t.idle();
      assert.equal(await latex(), want, text);
      await t.page.keyboard.press("Enter");
      await t.idle();
      assert.equal(await t.casError(row).count(), 0, text);
      if (answer) assert.equal(await t.casAnswer(row), answer, text);
    }
  });

  it("en lagret 3^14 kan redigeres, og innlimt 3^14+2 er 3^14 + 2 (#60)", async () => {
    await t.casOpen();
    await t.casType("3^14");
    assert.equal(await t.casAnswer(1), "4782969");
    // Skriv om raden: `+2` etter eksponenten står utenfor den.
    await t.casFocus(1);
    await t.page.keyboard.press("End");
    for (const key of "+2") await t.page.keyboard.press(key);
    await t.idle();
    await t.page.keyboard.press("Enter");
    await t.idle();
    assert.equal(await t.casAnswer(1), "4782971");
    // Lim inn tekst i en ny rad.
    await t.field().focus();
    await t.page.evaluate(() => {
      const data = new DataTransfer();
      data.setData("text/plain", "3^14+2");
      document.activeElement.dispatchEvent(
        new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true }),
      );
    });
    await t.idle();
    await t.page.keyboard.press("Enter");
    await t.idle();
    assert.equal(await t.casAnswer(2), "4782971");
  });

  it("komma og ) uten partner i nevneren går ut av brøken, ellers blir eleven i den (#75)", async () => {
    await t.casOpen();
    const latex = () =>
      t.page.evaluate((selector) => document.querySelector(selector).getValue("latex"), COMPOSER);
    /** Tast `text` ett tegn om gangen i et tomt felt, og gi feltets LaTeX og tekst. */
    const typed = async (text) => {
      await t.casSet((await t.casRows()).length + 1, "");
      await t.field().focus();
      for (const key of text) await t.page.keyboard.press(key);
      await t.idle();
      return { latex: await latex(), text: await t.field().inputValue() };
    };
    const vector = await typed("(3/5*10, 3/5*5)");
    assert.equal(vector.latex, "(\\frac{3}{5\\cdot10},\\,\\frac{3}{5\\cdot5})");
    const call = await typed("Utvid(x/(x-1))");
    assert.equal(call.latex, "Utvid(\\frac{x}{(x-1)})");
    // Raden regnes ut, uten «Forventet )» (som før rettingen).
    await t.page.keyboard.press("Enter");
    await t.idle();
    assert.equal((await t.casRows()).length, 1, call.text);
    // Et komma inni en parentes i nevneren blir der, og B15 står: `*` blir i nevneren.
    assert.equal((await typed("1/f(2,3)")).latex, "\\frac{1}{f(2,3)}");
    assert.equal((await typed("5*8/4*2")).latex, "5\\cdot\\frac{8}{4\\cdot2}");
    // Et komma inni en liste eller vektor i nevneren blir der (review av S8).
    for (const text of ["1/{2,3}", "1/[2,3]"]) {
      const { latex: got } = await typed(text);
      assert.match(got, /^\\frac\{1\}\{.*2,3.*\}$/, `${text}: ${got}`);
    }
    // Eksponenten har sin egen regel (D92, testen over).
    assert.equal((await typed("2^(x+1)")).latex, "2^{(x+1)}");
    // I en nøstet brøk går kommaet ut av begge nevnerne.
    assert.equal((await typed("(1/2/3, 4)")).latex, "(\\frac{1}{\\frac23},\\,4)");
    // Skjermtastaturet: komma og `)` går ut som fra tastaturet.
    await typed("(3/5");
    await t.press(t.page.getByRole("button", { name: "Matematisk tastatur", exact: true }));
    const keyboard = t.page.getByRole("region", { name: "Matematisk tastatur" });
    await keyboard.waitFor();
    await keyboard.getByRole("button", { name: ",", exact: true }).click();
    await t.page.keyboard.press("4");
    await keyboard.getByRole("button", { name: ")", exact: true }).click();
    await t.idle();
    assert.equal(await latex(), "(\\frac35,4)");
  });
});
