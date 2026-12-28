// Tastene i CAS-feltet slik eleven trykker dem, ett og ett: Enter etter en eksponent (#155), raske
// piltaster (#166) og parentesene feltet lukker (#47). Tastene sendes gjennom nettleseren, aldri limt inn.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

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
