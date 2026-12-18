// Bokstavlista (D343, D346, D347): markert standardbokstav, bokstaver i bruk og tastaturet.
import assert from "node:assert/strict";
import { describe, it } from "vitest";
import {
  entries,
  keyAction,
  nextLetter,
  opensUp,
  pickable,
  startIndex,
} from "../src/components/common/letters";

const letterAt = (list: ReturnType<typeof entries>, i: number) => {
  const e = list[i];
  return e.kind === "letter" ? e.letter : e.kind;
};

describe("bokstavlista", () => {
  it("standardbokstaven er den etter den høyeste i bruk, a når ingen er brukt", () => {
    assert.equal(nextLetter([]), "a");
    assert.equal(nextLetter(["a", "b"]), "c");
    // a–c på papir, d i CAS: e er neste, ikke a.
    assert.equal(nextLetter(["d"]), "e");
    assert.equal(nextLetter(["b", "f", "c"]), "g");
    // Etter h står den ikke i lista, også når merket er skrevet for hånd (`k)`).
    assert.equal(nextLetter(["h"]), undefined);
    assert.equal(nextLetter(["a", "k"]), undefined);
  });

  it("bokstaver i bruk er grå og kan ikke velges; den valgte er ikke i bruk", () => {
    const list = entries({ used: ["a", "b"], selected: "b" });
    assert.deepEqual(
      list.map((e) => (e.kind === "letter" ? e.letter : e.kind)).join(""),
      "abcdefgh",
    );
    assert.equal(pickable(list[0]), false, "a er i bruk");
    assert.equal(pickable(list[1]), true, "b er fanens egen");
    assert.deepEqual(list[1], { kind: "letter", letter: "b", used: false, selected: true });
    assert.equal(pickable(list[2]), true);
  });

  it("«Ingen deloppgave» og «Slett …» er valgfrie og står nederst", () => {
    assert.equal(entries({ used: [] }).length, 8, "CAS har bare bokstavene");
    const both = entries({ used: [], none: true, remove: true });
    assert.deepEqual([letterAt(both, 8), letterAt(both, 9)], ["none", "remove"]);
    assert.equal(both[8].kind === "none" && both[8].selected, true, "ingen bokstav valgt: Ingen ✓");
    const removeOnly = entries({ used: ["a"], selected: "b", remove: true });
    assert.deepEqual(removeOnly.map((e) => e.kind).slice(8), ["remove"]);
  });

  it("den markerte ved åpning er standardbokstaven, ellers den valgte, ellers første ledige", () => {
    const list = entries({ used: ["a", "b", "c"] });
    assert.equal(letterAt(list, startIndex(list, nextLetter(["a", "b", "c"]))), "d");
    // Standardbokstaven i bruk eller utenfor lista: første ledige.
    assert.equal(letterAt(list, startIndex(list, "b")), "d");
    const late = entries({ used: ["b", "h"] });
    assert.equal(letterAt(late, startIndex(late, nextLetter(["b", "h"]))), "a");
    const tab = entries({ used: ["a"], selected: "c", none: true });
    assert.equal(letterAt(tab, startIndex(tab)), "c");
    const full = entries({ used: ["a", "b", "c", "d", "e", "f", "g", "h"] });
    assert.equal(startIndex(full, undefined), 0);
  });

  it("tastaturet: piler går rundt, Enter velger det markerte, bokstavtaster velger ledige", () => {
    const list = entries({ used: ["b"], none: true, remove: true });
    assert.deepEqual(keyAction(list, 0, "ArrowDown"), { action: "move", to: 1 });
    assert.deepEqual(keyAction(list, 0, "ArrowUp"), { action: "move", to: 9 });
    assert.deepEqual(keyAction(list, 9, "ArrowDown"), { action: "move", to: 0 });
    assert.deepEqual(keyAction(list, 4, "Home"), { action: "move", to: 0 });
    assert.deepEqual(keyAction(list, 4, "End"), { action: "move", to: 9 });
    assert.deepEqual(keyAction(list, 3, "Enter"), { action: "pick", index: 3 });
    assert.deepEqual(keyAction(list, 3, " "), { action: "pick", index: 3 });
    assert.equal(keyAction(list, 1, "Enter"), undefined, "b er i bruk");
    assert.deepEqual(keyAction(list, 8, "Enter"), { action: "pick", index: 8 }, "Ingen");
    assert.deepEqual(keyAction(list, 0, "e"), { action: "pick", index: 4 });
    assert.deepEqual(keyAction(list, 0, "E"), { action: "pick", index: 4 });
    assert.deepEqual(keyAction(list, 0, "b"), { action: "move", to: 1 }, "i bruk: bare markert");
    assert.equal(keyAction(list, 0, "z"), undefined);
    assert.deepEqual(keyAction(list, 0, "Escape"), { action: "close" });
    assert.deepEqual(keyAction(list, 0, "Tab"), { action: "close" });
  });

  it("åpner oppover bare når det er for lite plass under og mer over", () => {
    assert.equal(opensUp(500, 100, 300), false);
    assert.equal(opensUp(80, 600, 300), true, "knappen nederst i CAS");
    assert.equal(opensUp(200, 150, 300), false, "mest plass under");
  });
});
