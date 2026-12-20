// Brukerhjelpen (docs/hjelp.md): bygget stopper på adresser som går ut av hjelpen, også i
// referanselenker, definisjoner, bilder og rå HTML, og på kodeblokker som ikke er `cas`.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, describe, it } from "vitest";
import { loadHelp } from "../scripts/hjelp.mjs";

const from = mkdtempSync(join(tmpdir(), "hjelp-"));
mkdirSync(join(from, "ui/src/generated"), { recursive: true });
mkdirSync(join(from, "hjelp"));
writeFileSync(
  join(from, "ui/src/generated/hjelp.json"),
  JSON.stringify({
    commands: [],
    pages: [
      { id: "side", file: "side.md", blocks: [] },
      { id: "annen", file: "annen.md", blocks: [] },
    ],
  }),
);
writeFileSync(join(from, "hjelp/annen.md"), "---\nid: annen\n---\n\nTekst.\n");
afterAll(() => rmSync(from, { recursive: true, force: true }));

const links = { page: (id) => `#hjelp/side/${id}`, command: (c) => `#hjelp/kommando/${c.id}` };

/** HTML-en for `side.md` med denne teksten, eller feilen bygget gir. */
function build(body) {
  writeFileSync(join(from, "hjelp/side.md"), `---\nid: side\n---\n\n${body}\n`);
  return loadHelp({ links, from }).pages.find((p) => p.id === "side").html;
}

describe("lenkene i hjelpen", () => {
  it.each([
    ["en referanselenke til en ekstern adresse", "Se [her][a].\n\n[a]: https://example.com"],
    ["en definisjon alene", "[a]: https://example.com"],
    ["en autolenke", "<https://example.com>"],
    ["en vanlig lenke", "[her](https://example.com)"],
  ])("stopper bygget på %s", (_, body) => {
    assert.throws(() => build(body), /går ut av hjelpen/);
  });

  it.each([
    ["et bilde", "![bilde](https://example.com/x.png)"],
    ["et bilde med referanse", "![b][a]\n\n[a]: annen.md"],
  ])("stopper bygget på %s", (_, body) => {
    assert.throws(() => build(body), /bilder er ikke lov/);
  });

  it("stopper bygget på rå HTML", () => {
    assert.throws(() => build('<a href="https://example.com">x</a>'), /rå HTML/);
  });

  it("stopper bygget på en kodeblokk som ikke er cas", () => {
    assert.throws(() => build("```\nLøs(x = 1)\n```"), /ukjent markør/);
    assert.throws(() => build("```cas numerisk\nLøs(x = 1)\n```"), /ukjent markør/);
  });

  it("gjør en referanselenke til en side om til en lenke i panelet", () => {
    assert.match(build("Se [her][a].\n\n[a]: annen.md"), /href="#hjelp\/side\/annen"/);
  });
});
