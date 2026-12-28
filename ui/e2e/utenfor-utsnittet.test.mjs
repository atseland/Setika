// Beskjeden i grafikken når noe nytt fra CAS ikke er synlig i utsnittet (#53, D385).
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("Nytt objekt utenfor utsnittet", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(() => assert.deepEqual(t.errors, [], "feil i konsollen"));

  const notice = () => t.page.locator(".utenfor");
  const says = (text) =>
    t.until(async () => {
      const shown = await notice().locator(".utenfor-tekst").allInnerTexts();
      return shown.length === 1 && shown[0] === text;
    }, `beskjeden «${text}»`);
  const gone = () => notice().waitFor({ state: "detached" });
  /** Beskjeden kommer 250 ms etter tegnelisten; så lenge må en test vente for å si at den uteble. */
  async function silent(why) {
    await t.idle();
    await t.page.waitForTimeout(600);
    assert.equal(await notice().count(), 0, why);
  }
  const view = async () => (await t.rpc("view_state")).graphics;
  const showAll = () => notice().getByRole("button", { name: "Vis alt", exact: true });
  const close = () => notice().getByRole("button", { name: "Lukk", exact: true });
  const undo = async () => {
    await t.press(t.page.getByRole("button", { name: "Angre", exact: true }).first());
    await t.idle();
  };
  const canvasHasFocus = () => t.page.evaluate(() => document.activeElement?.tagName === "CANVAS");

  it("sier fra uten å flytte utsnittet, og «Vis alt» henter grafen inn", async () => {
    await t.casType("f(x) := x^2");
    await silent("f er synlig");
    const before = await view();
    await t.casType("g(x) := 40x + 500");
    await says("g er utenfor utsnittet");
    assert.deepEqual(await view(), before, "utsnittet står");
    await t.until(
      async () =>
        (await t.page.locator("[aria-live]").allInnerTexts()).some((s) =>
          s.includes("g er utenfor"),
        ),
      "beskjeden er lest opp",
    );
    await showAll().focus();
    await t.page.keyboard.press("Enter");
    await gone();
    assert.ok(await canvasHasFocus(), "fokus er i grafikken");
    await t.idle();
    // Når den har vært synlig, er den ikke ny lenger, selv om eleven flytter seg bort.
    await t.page.getByRole("button", { name: "Startvisning", exact: true }).click();
    await silent("g har vært synlig");
  });

  it("er lukket til objektet endres, også gjennom sletting og angre", async () => {
    await t.casType("g(x) := 40x + 500");
    await says("g er utenfor utsnittet");
    await close().click();
    await gone();
    assert.ok(await canvasHasFocus(), "fokus er i grafikken");
    await t.casType("h(x) := x");
    await silent("lukket er lukket når noe annet lages");
    await t.casEnter(1, "g(x) := 40x + 600");
    await says("g er utenfor utsnittet");
    // Skrevet om til noe synlig går den av seg selv.
    await t.casEnter(1, "g(x) := 40x");
    await gone();
    await t.casEnter(1, "g(x) := 40x + 700");
    await says("g er utenfor utsnittet");
    await close().click();
    await gone();
    await t.rpc("cas_delete", { row: 1 });
    await undo();
    assert.ok(await t.named("g"), "g er tilbake");
    await silent("angret sletting er ikke et nytt objekt");
  });

  it("går når objektet skjules, slettes eller kommer inn ved zoom og panorering", async () => {
    await t.casType("A := (0, 40)");
    await says("A er utenfor utsnittet");
    const id = (await t.named("A")).id;
    const eye = async (visible) => {
      await t.rpc("update_object", { ids: [id], patch: { visible } });
      await t.casType("1+1");
    };
    await eye(false);
    await gone();
    await eye(true);
    await says("A er utenfor utsnittet");
    await t.canvas().focus();
    for (let i = 0; i < 12 && (await notice().count()); i++) {
      await t.page.keyboard.press("-");
      await t.idle();
    }
    await gone();
    await t.casType("B := (0, 4000)");
    await says("B er utenfor utsnittet");
    await undo();
    await gone();
  });

  it("samler flere objekter i én beskjed", async () => {
    await t.casType("g(x) := 40x + 500");
    await t.casType("h(x) := 40x + 600");
    await says("g og h er utenfor utsnittet");
    await t.casType("(x-100)^2 + y^2 = 4");
    await says("g, h og c er utenfor utsnittet");
    await t.casType("p(x) := 40x + 700");
    await says("4 objekter er utenfor utsnittet");
    assert.equal(await notice().count(), 1);
    await close().click();
    await gone();
  });

  it("sier ingenting om det som er så vidt inne, uten graf eller åpnet fra før", async () => {
    await t.casType("f(x) := 1/(x-2)");
    await t.casType("k(x) := sqrt(-1-x^2)");
    await t.casType("a := 500");
    await silent("ingen av dem er utenfor");
    await t.casType("g(x) := 40x + 500");
    await says("g er utenfor utsnittet");
    await t.reload();
    await silent("dokumentet var laget fra før");
    await t.casType("h(x) := 40x + 600");
    await says("h er utenfor utsnittet");
  });

  it("står på nynorsk og engelsk, og dekker verken hjelpepillen eller knappene", async () => {
    await t.casType("g(x) := 40x + 500");
    await says("g er utenfor utsnittet");
    await t.tool("Punkt");
    const box = await notice().boundingBox();
    const apart = (o) =>
      o.y + o.height <= box.y ||
      box.y + box.height <= o.y ||
      o.x + o.width <= box.x ||
      box.x + box.width <= o.x;
    for (const other of [".hjelpepille", ".corner.bottom-right"])
      assert.ok(apart(await t.page.locator(other).first().boundingBox()), other);
    await t.page.keyboard.press("Escape");
    await t.language("nn");
    await says("g er utanfor utsnittet");
    await t.language("en");
    await says("g is outside the view");
  });
});
