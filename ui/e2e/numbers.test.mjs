// Tall, vinkler og resultatform: samme regler i alle delappene.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("Tall og vinkler i alle delapper", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const HELP = (number) => `Bruk punktum som desimaltegn: ${number}`;

  const enter = async (field, text) => {
    await t.idle();
    await field.fill(text);
    // Forslagslisten kommer etter en kort pause, og tar da Enter.
    await t.idle();
    await field.press("Enter");
    await t.idle();
  };
  const algebra = () => t.field();
  const cas = (row) => t.casField(row);
  const calculator = () => t.page.getByRole("combobox", { name: "Regnestykke" });
  const probability = () => t.page.getByRole("region", { name: "Sannsynlighet", exact: true });
  const sheet = async () => {
    await t.idle();
    await t.show("Regneark");
    await t.page.locator('[data-cell="A1"]').waitFor();
    await t.idle();
  };
  /** Tegnene foran resultatlinjene i `scope`. */
  const signs = (scope) =>
    scope.locator(".result-line").evaluateAll((all) => all.map((e) => e.dataset.sign));

  it("retter gangetegn mellom bokstaver med ett klikk", async () => {
    await t.casTypeAll("a := 2", "b := 3");
    await t.casType("ab", { rejected: true });
    await t.page.getByRole("button", { name: "Mente du a*b?" }).click();
    await t.until(async () => (await t.casAnswer(3)) === "6", "rettet produkt");
  });

  it("retter KL = … med to punkter til KL := … med ett klikk (#89)", async () => {
    await t.casTypeAll("K := (1, 1)", "L := (2, 5)");
    await t.casType("KL = Vektor(K, L)", { rejected: true });
    await t.page.getByRole("button", { name: "Mente du KL := Vektor(K, L)?" }).click();
    await t.until(async () => (await t.casAnswer(3))?.includes("[1, 4]"), "vektoren heter KL");
  });

  it("skriver z(x, y) := … som flate med ett klikk i rommet, og bare der (D367)", async () => {
    await t.app("2D");
    await t.casType("z(x, y) := x^2 + y^2", { rejected: true });
    await t.page.getByText(/^«z» er en koordinat/).waitFor();
    assert.equal(await t.page.getByRole("button", { name: /^Skriv som flate/ }).count(), 0);
    await t.app("3D");
    await t.casType("z(x, y) := x^2 + y^2", { rejected: true });
    await t.page.getByRole("button", { name: "Skriv som flate: z = x^2 + y^2" }).click();
    await t.until(
      async () => (await t.casAnswer(1))?.endsWith("z = x^2 + y^2"),
      "flaten er tegnet",
    );
  });

  it("setter klammer rundt en parameterframstilling med ett klikk (D402)", async () => {
    await t.app("3D");
    await t.casType("x = 1+t, y = 2, z = 3-t", { rejected: true });
    await t.page.getByRole("button", { name: /^Mente du \{x = ?1 ?\+ ?t, .*\}\?$/ }).click();
    await t.until(async () => (await t.casAnswer(1))?.includes("[1, 0, -1]"), "linjen er laget");
  });

  it("retter bare det markerte når raden har $n, og bare kallet i x(…) (G4)", async () => {
    await t.casTypeAll("a := 2", "b := 3", "5");
    await t.casType("ab$3", { rejected: true });
    await t.page.getByRole("button", { name: "Mente du a*b?" }).click();
    await t.page.getByRole("button", { name: "Mente du b*$3?" }).click();
    await t.until(async () => (await t.casAnswer(4)) === "30", "rettet med $3");
    await t.casTypeAll("g(x) := x^2 + 1", "Utvid(x(g(x)))");
    await t.page.getByRole("button", { name: "Mente du x*(g(x))?" }).click();
    await t.until(async () => (await t.casAnswer(6)) === "x^3 + x", "rettet koordinatkall");
  });

  it("viser desimaltallet ved siden av paret før eleven retter det", async () => {
    await t.casType("(1200 + 0,45*x)/x");
    const hint = t.page.locator(".decimal-suggestion");
    await hint.waitFor();
    assert.match(await hint.innerText(), /Tolket som et par.*0\.45/);
    await hint.getByRole("button").click();
    await t.until(async () => (await hint.count()) === 0, "rettet desimaltall");
  });

  it("beholder summen til eleven velger desimalforslaget, også etter angre", async () => {
    await t.casType("Sum(2,5, 4)");
    const offer = t.page.getByRole("button", { name: "Mente du Sum(2.5, 4)?" });
    await offer.waitFor();
    assert.equal(await t.casAnswer(1), "11");
    await offer.click();
    await t.until(async () => (await t.casAnswer(1)) === "6.5", "rettet sum");
    await t.idle();
    assert.equal(await offer.count(), 0);
    await t.rpc("undo");
    await t.until(async () => (await t.casAnswer(1)) === "11", "opprinnelig sum");
    await t.casType("Snitt(1,5, 2,5)");
    await t.page.getByRole("button", { name: "Mente du Snitt(1.5, 2.5)?" }).click();
    await t.until(async () => Number(await t.casAnswer(2)) === 2, "begge kommaene rettet");
  });

  it("bevarer mellomrom etter komma ved tastetrykk og ved redigering", async () => {
    await t.app("2D");
    await t.field().pressSequentially("Maks(2, 5)");
    await t.idle();
    assert.match(await t.field().inputValue(), /2, 5/);
    await t.field().press("Enter");
    await t.until(async () => (await t.casAnswer(1)) === "5", "to tall");
    await t.casType("Sum(2, 5)");
    await cas(2).focus();
    await t.page.keyboard.press("End");
    await t.page.keyboard.type("+1");
    await t.idle();
    assert.match(await cas(2).inputValue(), /2, 5/);
    assert.equal(await t.page.locator(".decimal-suggestion").count(), 0);
  });

  it("beholder regnestykket i kalkulatoren og legger rettingen på neste linje", async () => {
    await t.app("Kalkulator");
    await enter(calculator(), "Maks(2,5)");
    const results = t.page.locator(".calc-row output");
    assert.equal(await results.first().getAttribute("data-exact"), "5");
    await t.page.getByRole("button", { name: "Mente du Maks(2.5)?" }).click();
    await results.nth(1).waitFor();
    assert.equal(await results.nth(1).getAttribute("data-decimal"), "2.5");
    assert.equal(await results.first().getAttribute("data-exact"), "5");
  });

  // #168: et svært langt svar eller regnestykke holder seg i sin egen boks i raden. Det synlige av
  // hver formel (formelen klippet av boksene rundt) står inne i raden, og regnestykket og svaret
  // overlapper ikke.
  it("holder et svært langt svar og regnestykke inne i raden i kalkulatoren", async () => {
    await t.page.setViewportSize({ width: 1280, height: 800 });
    await t.app("Kalkulator");
    const long = "(x+1)^30*(x-2)^30*(x+3)^30*(x+4)^30*(x+5)^30*(x+6)^30*(x+7)^30";
    for (const text of ["erf(1e200)", "2^400", long, "1+2"]) await enter(calculator(), text);
    await t.page.locator(".calc-row").nth(3).waitFor();
    const rows = await t.page.locator(".calc-row .historikkrad").evaluateAll((all) =>
      all.map((row) => {
        // Det som vises av `el`: boksen klippet av hver forelder i raden som klipper.
        const seen = (el) => {
          let { left, right, top, bottom } = el.getBoundingClientRect();
          for (let p = el.parentElement; p && p !== row.parentElement; p = p.parentElement) {
            if (getComputedStyle(p).overflowX === "visible") continue;
            const b = p.getBoundingClientRect();
            [left, right] = [Math.max(left, b.left), Math.min(right, b.right)];
            [top, bottom] = [Math.max(top, b.top), Math.min(bottom, b.bottom)];
          }
          return { left, right, top, bottom };
        };
        const box = row.getBoundingClientRect();
        return {
          row: { left: box.left, right: box.right, top: box.top, bottom: box.bottom },
          input: seen(row.querySelector(".inn .math")),
          answers: [...row.querySelectorAll(".svar .result-line .math")].map(seen),
        };
      }),
    );
    assert.equal(rows.length, 4);
    const overlap = (a, b) =>
      Math.min(a.right, b.right) - Math.max(a.left, b.left) > 1 &&
      Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > 1;
    for (const [i, { row, input, answers }] of rows.entries()) {
      for (const box of [input, ...answers]) {
        const inside =
          box.left >= row.left - 0.5 &&
          box.right <= row.right + 0.5 &&
          box.top >= row.top - 0.5 &&
          box.bottom <= row.bottom + 0.5;
        assert.ok(inside, `rad ${i + 1}: ${JSON.stringify(box)} i ${JSON.stringify(row)}`);
      }
      for (const answer of answers)
        assert.ok(!overlap(input, answer), `rad ${i + 1}: svaret ligger oppå regnestykket`);
    }
    // Et kort svar står fortsatt på samme linje som regnestykket.
    const short = rows[3];
    assert.ok(Math.abs(short.input.top - short.answers[0].top) < 12, JSON.stringify(short));
  });

  it("forklarer desimalkomma i CAS, Kalkulator, Sannsynlighet og Regneark", async () => {
    await enter(algebra(), "f(x) = 100*1,03^x");
    await t.page.getByRole("alert").getByText(HELP("1.03")).waitFor();
    assert.equal((await t.objects()).length, 0);

    await t.app("2D");
    await enter(cas(1), "2,5*4");
    await t.page.getByText(HELP("2.5")).waitFor();
    await t.page.getByRole("button", { name: "Mente du 2.5?" }).click();
    await t.until(async () => (await t.casAnswer(1)) === "10", "retter bare desimaltallet i CAS");

    await t.app("Kalkulator");
    await enter(calculator(), "2,5*4");
    await t.page.getByRole("alert").getByText(HELP("2.5")).waitFor();
    await t.page.getByRole("button", { name: "Mente du 2.5?" }).click();
    await t.page.locator('output.svar[data-exact="10"]').first().waitFor();

    await t.app("Sannsynlighet");
    await probability().locator(".probability-value output").waitFor();
    await enter(probability().getByRole("textbox", { name: "p", exact: true }), "0,3");
    await probability().getByRole("alert").getByText(HELP("0.3")).waitFor();

    await t.show("CAS");
    await sheet();
    await enter(t.page.getByRole("combobox", { name: "Formellinje" }), "2,5");
    await t.page.getByText(HELP("2.5")).waitFor();
    assert.equal(await t.rpc("sheet_copy", { range: "A1", inputs: false }), "");
  });

  it("viser 1000·1.03^10 som desimaltall og beholder eksakt verdi", async () => {
    // Objektet har begge formene; Utforsk viste dem som to linjer, CAS-raden viser desimaltallet.
    await t.type("a = 1000*1.03^10");
    const signsOf = async (name) => (await t.named(name))?.result.map((r) => r.sign).join();
    await t.until(async () => (await signsOf("a")) === "equals,approx", "to former for objektet");
    assert.equal((await t.named("a")).result[1].value.text, "1343.916");

    await t.app("2D");
    await enter(cas(2), "1000*1.03^10");
    const first = t.page.locator(".cas-row").nth(1);
    // Brukerens valg 2026-12-07: en CAS-rad med desimaltall svarer med desimaltall.
    await t.until(async () => (await signs(first)).join() === "approx", "desimalsvar i CAS");

    await t.app("Kalkulator");
    await enter(calculator(), "1000*1.03^10");
    const answer = t.page.locator(".calc-row").first();
    await t.until(
      async () => (await signs(answer)).join() === "approx",
      "desimalsvar i kalkulatoren",
    );
    assert.equal(
      await answer.locator("output").getAttribute("data-exact"),
      "134391637934412192049/100000000000000000",
    );

    // Samme regel som i sannsynlighet: `=` når desimalverdien er nøyaktig (1/2 = 0.5), `≈` ellers.
    await enter(calculator(), "1/2");
    const half = t.page.locator(".calc-row").nth(1);
    await t.until(async () => (await signs(half)).join() === "equals,equals", "1/2 = 0.5");
    assert.match(await half.innerText(), /0\.5/);
    await enter(calculator(), "1/3");
    const third = t.page.locator(".calc-row").nth(2);
    await t.until(async () => (await signs(third)).join() === "equals,approx", "1/3 ≈ 0.333");
  });

  it("har én vinkelenhet; merket «Grader» vises bare når enheten ikke er standard", async () => {
    const badge = (unit) =>
      t.page.getByRole("button", { name: new RegExp(`vinkelenhet: ${unit}\\.`) });
    const unit = async (angleUnit) => {
      const settings = (await t.rpc("view_state")).settings;
      await t.rpc("set_settings", { settings: { ...settings, angleUnit } });
      await t.reload();
    };
    await t.type("b = sin(30)");
    // Standard (radianer): ingen merke i panelhodet.
    assert.equal(await badge("grader").count(), 0);
    await unit("degrees");
    await badge("grader").waitFor();
    await t.until(
      async () => (await t.named("b")).decimalValue?.text === "0.5",
      "grader i objektet",
    );

    await t.app("2D");
    await badge("grader").waitFor();
    // Rad 1 er `b = sin(30)`; regnestykket står på rad 2.
    await enter(cas(2), "sin(30)");
    await t.until(async () => (await t.rpc("cas_rows"))[1]?.output?.text === "1/2", "CAS");

    await t.app("Kalkulator");
    await t.page.getByRole("button", { name: "Grader", exact: true, pressed: true }).waitFor();
    await enter(calculator(), "sin(30)");
    await t.page.locator('output[data-exact="1/2"]').waitFor();
    // Byttet i kalkulatoren gjelder også de andre.
    await t.press(t.page.getByRole("button", { name: "Radianer", exact: true }));
    await t.app("2D");
    assert.equal(await badge("grader").count(), 0);
    await t.until(async () => (await t.rpc("cas_rows"))[1]?.output?.text !== "1/2", "radianer");

    for (const app of ["3D", "2D"]) {
      await t.app(app);
      assert.equal(await badge("grader").count(), 0);
    }
    await unit("degrees");
    await sheet();
    await enter(t.page.getByRole("combobox", { name: "Formellinje" }), "=sin(30)");
    const sheetPanel = t.page.getByRole("region", { name: "Regneark", exact: true });
    await sheetPanel.getByRole("button", { name: /vinkelenhet: grader/ }).waitFor();
    await t.until(
      async () => (await t.rpc("sheet_copy", { range: "A1", inputs: false })) === "0.5",
      "grader i regnearket",
    );
  });

  it("går tilbake til standard vinkelenhet i et nytt dokument, ikke til forrige dokuments", async () => {
    const badge = (unit) =>
      t.page.getByRole("button", { name: new RegExp(`vinkelenhet: ${unit}\\.`) });
    const settings = async () => (await t.rpc("view_state")).settings;
    const app = await t.rpc("app_settings");
    const newDocumentsIn = (angleUnit) =>
      t.rpc("set_app_settings", { settings: { ...app, defaults: { ...app.defaults, angleUnit } } });
    await newDocumentsIn("degrees");
    try {
      // Dokumentet har valgt radianer uttrykkelig: ingen merke.
      await t.rpc("set_settings", { settings: { ...(await settings()), angleUnit: "radians" } });
      await t.reload();
      assert.equal(await badge("grader").count(), 0);
      const before = (await t.rpc("document_state")).generation;
      await t.page.keyboard.press("Control+n");
      await t.idle();
      const discard = t.page.getByRole("dialog").getByRole("button", { name: "Ikke lagre" });
      if (await discard.count()) await discard.click();
      await t.until(
        async () => (await t.rpc("document_state")).generation !== before,
        "det nye dokumentet",
      );
      assert.equal((await settings()).angleUnit, "degrees");
      await t.press(badge("grader"));
      await t.until(async () => (await settings()).angleUnit !== "degrees", "tilbake til radianer");
      assert.equal((await settings()).angleUnit, "standard");
    } finally {
      await newDocumentsIn(app.defaults.angleUnit);
    }
  });
});
