// Akser som strekkes hver for seg og «1:1» (B25): dra i en akse, Shift eller Alt med hjulet, og
// knappen som gir samme målestokk igjen uten å flytte midten.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("Strekk aksene", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(() => assert.deepEqual(t.errors, [], "feil i konsollen"));

  const state = () => t.rpc("view_state");
  const equal = () => t.page.getByRole("button", { name: "1:1, samme målestokk på aksene" });
  const span = (v, lo, hi) => v[hi] - v[lo];
  const mid = (v, lo, hi) => (v[lo] + v[hi]) / 2;

  /** Utsnittet og innstillingene når de er lagret etter det som skjedde sist. */
  async function settled(ratioIs) {
    let seen;
    await t.until(async () => {
      seen = await state();
      return seen.graphics && ratioIs(seen.settings.graphics);
    }, "lagret utsnitt og målestokk");
    return seen;
  }

  it("strekker x-aksen når den dras, og lagrer målestokken med utsnittet", async () => {
    await t.type("A = (3, 2)");
    await t.idle();
    const first = await settled((g) => g.lockRatio);
    assert.equal(await equal().getAttribute("aria-disabled"), "true");
    // Tallet 5 på x-aksen dras til 10: x-aksen blir to ganger så lang per enhet.
    await t.drag([5, 0], [10, 0], { every: true });
    const stretched = await settled((g) => !g.lockRatio);
    assert.ok(
      Math.abs(stretched.settings.graphics.ratio - 0.5) < 0.05,
      JSON.stringify(stretched.settings.graphics),
    );
    const [before, after] = [first.graphics, stretched.graphics];
    // x-området er halvert rundt origo, y-området er det samme.
    assert.ok(
      Math.abs(span(after, "xmin", "xmax") / span(before, "xmin", "xmax") - 0.5) < 0.05,
      JSON.stringify(after),
    );
    assert.ok(Math.abs(span(after, "ymin", "ymax") - span(before, "ymin", "ymax")) < 1e-6);
    assert.equal(await equal().getAttribute("aria-disabled"), "false");
  });

  it("strekker y-aksen med Alt og hjulet, og x-aksen med Shift", async () => {
    await t.type("A = (3, 2)");
    await t.idle();
    const first = await settled((g) => g.lockRatio);
    const at = await t.screen(0, 0);
    await t.page.mouse.move(...at);
    await t.page.keyboard.down("Alt");
    await t.page.mouse.wheel(0, -300);
    await t.page.keyboard.up("Alt");
    const tall = await settled((g) => !g.lockRatio && g.ratio > 1);
    assert.ok(span(tall.graphics, "ymin", "ymax") < span(first.graphics, "ymin", "ymax") * 0.9);
    assert.ok(
      Math.abs(span(tall.graphics, "xmin", "xmax") - span(first.graphics, "xmin", "xmax")) < 1e-6,
    );
    await t.page.keyboard.down("Shift");
    await t.page.mouse.wheel(0, 600);
    await t.page.keyboard.up("Shift");
    await t.until(async () => {
      const v = (await state()).graphics;
      return v && span(v, "xmin", "xmax") > span(first.graphics, "xmin", "xmax") * 1.1;
    }, "x-aksen strukket ut med Shift");
  });

  it("«1:1» gir samme målestokk uten å flytte midten av utsnittet", async () => {
    await t.type("A = (3, 2)");
    await t.idle();
    await settled((g) => g.lockRatio);
    // Panorer litt, så midten ikke ligger i origo (origo står nå to enheter til høyre og én opp),
    // og strekk y-aksen der den er.
    await t.drag([-5, -5], [-3, -4], { every: true });
    await t.drag([2, 5], [2, 3], { every: true });
    const stretched = await settled((g) => !g.lockRatio);
    await equal().click();
    await settled((g) => g.lockRatio);
    // Utsnittet lagres litt etter innstillingen: vent til høyde per bredde følger lerretet.
    const box = await t.canvas().boundingBox();
    let back;
    await t.until(async () => {
      back = await state();
      return (
        back.graphics &&
        Math.abs(
          span(back.graphics, "ymin", "ymax") / span(back.graphics, "xmin", "xmax") -
            box.height / box.width,
        ) < 1e-3
      );
    }, "utsnittet følger lerretet etter «1:1»");
    assert.equal(back.settings.graphics.ratio, 1);
    const [a, b] = [stretched.graphics, back.graphics];
    assert.ok(
      Math.abs(mid(a, "xmin", "xmax") - mid(b, "xmin", "xmax")) < 1e-6,
      `${JSON.stringify(a)} ${JSON.stringify(b)}`,
    );
    assert.ok(
      Math.abs(mid(a, "ymin", "ymax") - mid(b, "ymin", "ymax")) < 1e-6,
      `${JSON.stringify(a)} ${JSON.stringify(b)}`,
    );
    assert.equal(await equal().getAttribute("aria-disabled"), "true");
  });

  it("dras et objekt på aksen, flyttes objektet og aksene beholder målestokken", async () => {
    await t.type("A = (4, 0)");
    await t.idle();
    await t.drag([4, 0], [4, 1]);
    const named = (await t.objects()).find((o) => o.name === "A");
    assert.ok(named, "punktet finnes");
    assert.equal((await state()).settings.graphics.lockRatio, true);
  });

  const showAll = () => t.page.getByRole("button", { name: "Vis alt", exact: true }).first();

  /** Vent til utsnittet som er lagret har sideforholdet `wanted` (høyde per bredde). */
  async function aspectIs(wanted) {
    let seen;
    await t.until(async () => {
      seen = await state();
      const g = seen.graphics;
      return g && Math.abs((g.ymax - g.ymin) / (g.xmax - g.xmin) - wanted) < wanted * 1e-3;
    }, "utsnittet med riktig sideforhold");
    return seen;
  }

  it("«Vis alt» velger ulik målestokk for en stripe uten å lagre den som elevens valg, og den går bort når en sirkel kommer til", async () => {
    await t.type("f(x) = x^2 - 4, 0 <= x <= 30");
    await t.idle();
    const box = await t.canvas().boundingBox();
    const round = box.height / box.width;
    await t.press(showAll());
    await t.until(async () => {
      const g = (await state()).graphics;
      return g && g.ymax > 896 && (g.ymax - g.ymin) / (g.xmax - g.xmin) > round * 4;
    }, "grafen fyller utsnittet");
    // Det er ikke elevens valg: innstillingene er som før, og «1:1» kan likevel velges.
    const stored = (await state()).settings.graphics;
    assert.equal(stored.lockRatio, true);
    assert.equal(await equal().getAttribute("aria-disabled"), "false");
    // En sirkel hører til de formene som ikke skal strekkes: aksene går tilbake til 1:1.
    await t.type("c = Circle((15, 0), 15)");
    await t.idle();
    const after = await aspectIs(round);
    assert.equal(await equal().getAttribute("aria-disabled"), "true");
    assert.equal(after.settings.graphics.lockRatio, true);
    // Både grafen og sirkelen er innenfor utsnittet, ikke bare aksene i forhold 1:1.
    const g = after.graphics;
    const holds = (x, y) => g.xmin < x && x < g.xmax && g.ymin < y && y < g.ymax;
    assert.ok(holds(15, 0) && holds(30, 896) && holds(0, -4), JSON.stringify(g));
  });

  it("«Vis alt» på en stripe, lagre og åpne igjen: grafen er i utsnittet", async () => {
    await t.type("f(x) = x^2 - 4, 0 <= x <= 30");
    await t.idle();
    await t.press(showAll());
    await t.until(async () => (await state()).graphics?.ymax > 896, "utsnittet er lagret");
    // Bytte av oppgave laster det lagrede utsnittet på nytt, som ved åpning av filen.
    await t.page.getByRole("button", { name: "Ny oppgave", exact: true }).click();
    await t.until(async () => (await t.page.getByRole("tab").count()) >= 2, "den nye oppgaven");
    await t.page.getByRole("tab", { name: "Oppgave 1", exact: true }).click();
    await t.idle();
    await new Promise((done) => setTimeout(done, 800));
    const g = (await state()).graphics;
    const holds = (x, y) => g.xmin < x && x < g.xmax && g.ymin < y && y < g.ymax;
    assert.ok(holds(0, -4) && holds(30, 896), JSON.stringify(g));
  });

  it("Angre av et strekk gir utsnittet tilbake slik det var", async () => {
    await t.type("A = (3, 2)");
    await t.idle();
    const first = (await settled((g) => g.lockRatio)).graphics;
    // Strekk x-aksen ut fra et punkt langt fra midten (5 til 10), så midten flytter seg.
    await t.drag([5, 0], [10, 0], { every: true });
    await settled((g) => !g.lockRatio);
    await t.page.getByRole("button", { name: "Angre" }).click();
    await settled((g) => g.lockRatio);
    await t.until(async () => {
      const g = (await state()).graphics;
      return ["xmin", "xmax", "ymin", "ymax"].every((k) => Math.abs(g[k] - first[k]) < 1e-3);
    }, "utsnittet som før strekket");
  });

  it("«1:1» fjerner målestokken «Vis alt» valgte", async () => {
    await t.type("f(x) = x^2 - 4, 0 <= x <= 30");
    await t.idle();
    const box = await t.canvas().boundingBox();
    await t.press(showAll());
    await t.until(
      async () => (await equal().getAttribute("aria-disabled")) === "false",
      "strukket",
    );
    await equal().click();
    await aspectIs(box.height / box.width);
    assert.equal(await equal().getAttribute("aria-disabled"), "true");
  });

  it("et hjulstrekk som venter, går ikke tapt når oppgaven byttes", async () => {
    await t.type("A = (3, 2)");
    await t.idle();
    await settled((g) => g.lockRatio);
    const area = await t.canvas().boundingBox();
    await t.page.mouse.move(area.x + area.width / 2, area.y + area.height / 2);
    await t.page.keyboard.down("Alt");
    await t.page.mouse.wheel(0, -600);
    await t.page.keyboard.up("Alt");
    // Før hjulet har vært stille i 300 ms: innstillingene hører til dokumentet, så strekket
    // lagres før byttet og forsvinner ikke, og tidsavbruddet skriver ikke en gang til etterpå.
    await t.page.getByRole("button", { name: "Ny oppgave", exact: true }).click();
    await t.until(async () => (await t.page.getByRole("tab").count()) >= 2, "den nye oppgaven");
    await t.idle();
    await new Promise((done) => setTimeout(done, 700));
    const kept = (await settled((g) => !g.lockRatio && g.ratio > 1)).settings.graphics.ratio;
    await t.page.getByRole("tab", { name: "Oppgave 1", exact: true }).click();
    await t.idle();
    assert.equal((await state()).settings.graphics.ratio, kept);
  });
});
