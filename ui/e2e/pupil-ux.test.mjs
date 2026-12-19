// Det elever og lærere møter i overgangene: regresjon fra regnearket til grafikken, svar uten
// løsninger, forslag i smale vinduer, panelnavn og forklaringer, og fokus etter utskrift.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { injectAxe, start } from "./harness.mjs";

let t;

describe("Elev- og lærerflyt", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  const size = async (width, height) => {
    await t.page.setViewportSize({ width, height });
    await t.idle();
  };
  const violations = async () => {
    await t.idle();
    await injectAxe(t.page);
    return t.page.evaluate(async () => {
      const result = await window.axe.run(document, {
        runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"] },
      });
      return result.violations.map(
        (v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`,
      );
    });
  };
  const focused = (locator) => locator.evaluate((e) => e === document.activeElement);

  it("forklarer en tom løsningsmengde og en likning som ikke er løst", async () => {
    await t.app("2D");
    const field = (row) => t.page.getByRole("combobox", { name: `Rad ${row}`, exact: false });
    const enter = async (row, text) => {
      await field(row).fill(text);
      await t.idle();
      await field(row).press("Enter");
      await t.idle();
    };
    await enter(1, "x^2 = 4");
    const rows = t.page.locator(".cas-row");
    await rows.nth(0).locator(".cas-tag", { hasText: "Likning" }).waitFor();
    await enter(2, "Løs(x^2 + 1 = 0)");
    await rows.nth(1).locator("output").waitFor();
    assert.match(await rows.nth(1).locator(".cas-note").innerText(), /Ingen reelle løsninger/);
    await t.page
      .locator(".cas-keys")
      .getByText("«Løs» løser en likning")
      .waitFor({ state: "attached" });
    assert.deepEqual(await violations(), []);

    await t.app("Kalkulator");
    const calc = t.page.getByRole("combobox", { name: "Regnestykke" });
    await calc.fill("Løs(x = x + 1)");
    await t.idle();
    await calc.press("Enter");
    await t.page.locator(".calc-note").getByText("Ingen reelle løsninger.").waitFor();
    assert.deepEqual(await violations(), []);
  });

  it("setter de komplekse løsningene i hintet som matematikk, slik svar settes", async () => {
    const lead = "Ingen reelle løsninger. Komplekse løsninger (KLøs):";
    /** Formelen i hintet slik den står på skjermen, og teksten rundt den. */
    const shown = async (note) => {
      await note.locator("math").waitFor();
      return note.evaluate((p) => {
        const rest = p.cloneNode(true);
        rest.querySelectorAll(".math").forEach((m) => m.remove());
        return {
          text: rest.textContent.trim(),
          formula: [...p.querySelector("math").querySelectorAll("mi, mn, mo, mtext")]
            .map((e) => e.textContent)
            .join("")
            .replace(/[\s\u200b]/g, ""),
          said: p.querySelector("[role=math]")?.getAttribute("aria-label"),
        };
      });
    };
    const check = async (note) => {
      // Opplesningen kommer fra motoren etter formelen.
      await t.until(async () => (await shown(note)).said, "opplesningen av formelen");
      const { text, formula, said } = await shown(note);
      assert.equal(text, lead);
      assert.equal(formula, "x=\u22122i\u2228x=2i");
      assert.ok(said && !said.includes("*"), said);
    };

    // Samme hint i CAS og kalkulatoren.
    await t.app("2D");
    const field = t.page.getByRole("combobox", { name: "Rad 1", exact: false });
    await field.fill("Løs(x^2 = -4)");
    await t.idle();
    await field.press("Enter");
    await t.idle();
    await t.page.locator(".cas-row").first().locator("output").waitFor();
    await check(t.page.locator(".cas-row").first().locator(".cas-note"));

    await t.app("Kalkulator");
    const calc = t.page.getByRole("combobox", { name: "Regnestykke" });
    await calc.fill("Løs(x^2 = -4)");
    await t.idle();
    await calc.press("Enter");
    await check(t.page.locator(".calc-note"));
    // Setningen rundt formelen følger språket.
    await t.language("en");
    await t.page
      .locator(".calc-note")
      .getByText("Complex solutions (CSolve):", { exact: false })
      .waitFor();
    await t.page.locator(".calc-note math").waitFor();
    assert.deepEqual(await violations(), []);
  });

  // «Flere» ved inntastingen (D344 C2) holder fokus og plassen i vinduet.
  it("samler Forenkle, Utvid, Deriver og Bytt i menyen «Flere» ved inntastingen, som kan brukes med tastaturet", async () => {
    await t.typeAll("g(x) = x", "f(x) = x^2 - 4");
    await t.casField(3).fill("(x + 1)^2 - x^2");
    const group = t.page.getByRole("group", {
      name: "Hjelpeknapper for inntastingen",
      exact: true,
    });
    const flere = () => group.getByRole("button", { name: "Flere", exact: true });
    for (const [width, height] of [
      [800, 600],
      [1280, 800],
    ]) {
      await size(width, height);
      const analyze = flere();
      await analyze.waitFor();
      const box = await analyze.boundingBox();
      const edge = await group.boundingBox();
      assert.ok(box.x + box.width <= edge.x + edge.width + 0.5, `knappen er hel ved ${width}`);
    }
    await size(900, 600);
    const more = flere();
    await more.click();
    const menu = t.page.getByRole("menu", { name: "Flere", exact: true });
    await menu.getByRole("menuitem", { name: "Forenkle", exact: true }).waitFor();
    assert.deepEqual(await violations(), []);
    await t.page.keyboard.press("Escape");
    await menu.waitFor({ state: "detached" });
    assert.equal(await focused(more), true);
    await more.click();
    await t.press(menu.getByRole("menuitem", { name: "Forenkle", exact: true }));
    await t.until(async () => (await t.casRows()).length === 3, "den forenklede raden");
  });

  it("kaller verditabellen det samme i tittel og knapp", async () => {
    await t.type("f(x) = x");
    await t.show("Verditabell");
    await t.page.locator(".panelhode h2", { hasText: /^Verditabell$/ }).waitFor();
    assert.deepEqual(await violations(), []);
  });

  it("har egne verktøy under samme navn i Arkiv og «Alle verktøy»", async () => {
    await t.show("Verktøy");
    await t.press(t.page.getByRole("button", { name: "Alle verktøy", exact: true }));
    const all = t.page.getByRole("dialog", { name: "Alle verktøy", exact: true });
    const inPanel = await all.locator(".alle-verktoy-egne button").allInnerTexts();
    await t.press(all.getByRole("button", { name: "Lukk" }));
    await t.press(t.page.getByRole("button", { name: /^(Arkiv|File):/ }));
    const group = t.page
      .getByRole("menu", { name: "Arkiv" })
      .getByRole("group", { name: "Egne verktøy" });
    assert.deepEqual(await group.getByRole("menuitem").allInnerTexts(), inPanel);
    await t.page.keyboard.press("Escape");
  });

  it("gir fokus tilbake til Arkiv etter utskrift valgt med musen", async () => {
    await t.type("a = 1");
    const file = t.page.getByRole("button", { name: /^(Arkiv|File):/ });
    await t.menu("Skriv ut …");
    const view = t.dialog("Utskrift");
    await view.waitFor();
    await t.press(view.getByRole("button", { name: "Lukk" }));
    await t.closed(view);
    assert.equal(await focused(file), true);
  });

  it("utskriften viser raden med punktene den laget, uten å liste objektene en gang til", async () => {
    const row = await t.casConstruct("Sirkel", [0, 0], [2, 0]);
    await t.until(async () => (await t.casRows())[row - 1]?.newPoints, "de nye punktene");
    await t.menu("Skriv ut …");
    const view = t.dialog("Utskrift");
    // Punktene settes som formler, så teksten sjekkes bare i starten.
    await view
      .locator(".cas-new-points")
      .getByText(/^Punkter:/)
      .waitFor();
    // Sirkelen og punktene A og B eies av raden, så objektlisten er tom og står ikke.
    assert.equal(await view.getByRole("heading", { name: "Objekter", exact: true }).count(), 0);
    await t.press(view.getByRole("button", { name: "Lukk" }));
    await t.closed(view);
  });

  it("verktøynavn, CAS-feltet og fokusrammen får plass", async () => {
    await size(1440, 900);
    await t.show("Verktøy");
    for (const name of ["Linje", "Figur"]) {
      const label = t.page
        .locator(".verktoyhode")
        .getByRole("button", { name, exact: true })
        .locator(".navn");
      const lines = await label.evaluate((span) => {
        const range = document.createRange();
        range.selectNodeContents(span);
        return new Set([...range.getClientRects()].map((r) => Math.round(r.top))).size;
      });
      assert.equal(lines, 1, `${name} står på én linje`);
    }

    await size(800, 600);
    await t.app("2D");
    const cas = await t.page.locator(".workspace > .panel-cas").boundingBox();
    assert.ok(cas.width >= 300, `CAS er hovedfeltet i CAS (${cas.width} px)`);

    // Fokusrammen på CAS-feltet i 3D (Utforsk, som hadde rammen på raden, er fjernet): kanten får
    // fokusfargen.
    await t.app("3D");
    await t.type("f(x) = x^2");
    const field = t.casField(1);
    await field.focus();
    await t.page.keyboard.press("Shift");
    const [border, focus] = await field.evaluate((e) => {
      const probe = document.body.appendChild(document.createElement("i"));
      probe.style.color = "var(--fokus)";
      const wanted = getComputedStyle(probe).color;
      probe.remove();
      // Kanten sitter på omslaget rundt mattefeltet (`.inn.mattefelt`).
      return [getComputedStyle(e.closest(".inn")).borderTopColor, wanted];
    });
    assert.equal(border, focus);
  });
});
