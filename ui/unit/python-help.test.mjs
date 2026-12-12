import assert from "node:assert/strict";
import { describe, test } from "vitest";
import { LANGUAGES, help, programs } from "../e2e/python-examples.mjs";
const filled = (text) => typeof text === "string" && text.trim() !== "";

describe("innholdet", () => {
  test("alle tekster finnes på bokmål, nynorsk og engelsk", () => {
    for (const group of help.groups) {
      for (const language of LANGUAGES)
        assert.ok(filled(group.name[language]), `${group.id}: navn på ${language}`);
    }
    for (const entry of help.entries) {
      for (const language of LANGUAGES) {
        assert.ok(filled(entry.description[language]), `${entry.id}: forklaring på ${language}`);
      }
      // Engelsk som er kopiert fra bokmål, er glemt.
      assert.notEqual(
        entry.description.en,
        entry.description.nb,
        `${entry.id}: engelsk er ikke oversatt`,
      );
      for (const [i, example] of entry.examples.entries()) {
        if (Array.isArray(example.code)) {
          assert.ok(example.code.some(filled), entry.id);
          continue;
        }
        for (const language of LANGUAGES) {
          assert.ok(
            Array.isArray(example.code[language]) && example.code[language].some(filled),
            `${entry.id} #${i + 1}: kode på ${language}`,
          );
        }
      }
    }
  });

  test("oppføringene er hele og entydige", () => {
    const groups = new Set(help.groups.map((g) => g.id));
    const names = new Map();
    for (const entry of help.entries) {
      assert.ok(groups.has(entry.group), `${entry.id}: ukjent gruppe ${entry.group}`);
      assert.ok(
        entry.signatures.length > 0 && entry.signatures.every((s) => filled(s.label)),
        `${entry.id}: skrivemåte`,
      );
      assert.ok(entry.examples.length > 0, `${entry.id}: eksempel`);
      for (const name of [entry.id, entry.name, ...entry.aliases]) {
        const owner = names.get(name);
        assert.ok(
          owner === undefined || owner === entry.id,
          `«${name}» brukes av både ${owner} og ${entry.id}`,
        );
        names.set(name, entry.id);
      }
      for (const example of entry.examples) {
        for (const { code } of programs(example)) {
          // Svarene må stemme med antall input() i programmet, ellers henger testen.
          const asks = code.match(/\binput\(/g)?.length ?? 0;
          assert.equal(example.answers?.length ?? 0, asks, `${entry.id}: svar til input()`);
          assert.doesNotMatch(code, /\bpandas\b/, `${entry.id}: pandas følger ikke med`);
        }
      }
    }
    assert.ok(
      help.entries.length >= 40 && help.entries.length <= 65,
      `${help.entries.length} oppføringer`,
    );
  });
});
