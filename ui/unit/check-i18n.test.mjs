// KR8: språksjekken (scripts/check-i18n.mjs) finner en tekst som er kopiert fra bokmål, og godtar
// tekster som med vilje er like.
import assert from "node:assert/strict";
import { describe, it } from "vitest";
import { untranslated } from "../scripts/check-i18n.mjs";

const keys = (found) => found.map(({ language, key }) => `${language} ${key}`);

describe("check-i18n", () => {
  it("engelsk lik bokmål feiler, med mindre nøkkelen står i SAME_IN_EN", () => {
    const nb = { "x.save": "Lagre", "app.python": "Python", "x.sign": "+" };
    assert.deepEqual(keys(untranslated(nb, {}, { ...nb })), ["en x.save"]);
  });

  it("nynorsk med et bokmålsord feiler, også når teksten ellers er endret", () => {
    const nb = { a: "Kan ikke lagre {name}", b: "Avbryt", c: "Fra", d: "Hva nå?" };
    const nn = { a: "Kan ikke lagre {name}", b: "Avbryt", c: "Frå", d: "Hva no?" };
    assert.deepEqual(keys(untranslated(nb, nn, {}, { a: nb.a, b: "Avbryt" })), ["nn a", "nn d"]);
  });

  it("parametrene telles ikke som ord", () => {
    assert.deepEqual(untranslated({ a: "{ikke}" }, { a: "{ikke} er ikkje med" }, {}), []);
  });

  it("nynorsk lik bokmål feiler, med mindre nøkkelen og teksten står i den godkjente lista", () => {
    const nb = { a: "Avbryt", b: "Lagre filen", c: "Diagram" };
    const nn = { a: "Avbryt", b: "Lagre filen", c: "Diagram" };
    assert.deepEqual(keys(untranslated(nb, nn, {}, { a: "Avbryt", c: "Diagram" })), ["nn b"]);
  });

  it("en godkjent tekst som er endret i bokmål, må vurderes på nytt", () => {
    const nb = { a: "Avbryt alt" };
    assert.deepEqual(
      untranslated(nb, { a: "Avbryt" }, {}, { a: "Avbryt" }).map(({ key, why }) => [key, why]),
      [
        [
          "a",
          "står i nn-lik-nb.json, men nb eller nn er endret: vurder teksten på nytt og rett lista",
        ],
      ],
    );
    assert.deepEqual(keys(untranslated(nb, { a: "Avbryt alt" }, {}, { a: "Avbryt" })), [
      "nn a",
      "nn a",
    ]);
  });

  it("tom oversettelse feiler der bokmål har tekst", () => {
    const nb = { a: "Lagre", b: "" };
    assert.deepEqual(keys(untranslated(nb, { a: " ", b: "" }, { a: "", b: "" })), ["en a", "nn a"]);
  });
});
