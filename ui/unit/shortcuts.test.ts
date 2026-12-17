// Hurtigtastene per plattform (ui/src/shared/shortcuts.ts). E85 (4): Slett var ført i tabellen,
// men oppgavefanene sjekket bare Delete-tasten, som Mac og Chromebook ikke har på tastaturet.
import assert from "node:assert/strict";
import { describe, it } from "vitest";
import { pressed } from "../src/shared/shortcuts";

const key = (
  k: string,
  mods: Partial<Record<"ctrlKey" | "metaKey" | "altKey" | "shiftKey", boolean>> = {},
) => ({
  key: k,
  ctrlKey: false,
  metaKey: false,
  altKey: false,
  shiftKey: false,
  ...mods,
});

describe("pressed", () => {
  it("Slett er Delete på Windows, ⌫ på Mac og Alt+Backspace på Chromebook", () => {
    assert.ok(pressed(key("Delete"), "delete", "windows"));
    assert.ok(!pressed(key("Backspace"), "delete", "windows"));
    assert.ok(pressed(key("Backspace"), "delete", "mac"));
    assert.ok(pressed(key("Delete"), "delete", "mac"));
    assert.ok(pressed(key("Backspace", { altKey: true }), "delete", "chromebook"));
    assert.ok(!pressed(key("Backspace"), "delete", "chromebook"));
  });

  it("modifikatorene må stemme", () => {
    assert.ok(pressed(key("z", { ctrlKey: true }), "undo", "windows"));
    assert.ok(!pressed(key("z", { ctrlKey: true, shiftKey: true }), "undo", "windows"));
    assert.ok(pressed(key("Z", { metaKey: true, shiftKey: true }), "redo", "mac"));
  });
});
