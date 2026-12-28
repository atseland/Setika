// Hurtigtastene per plattform (ui/src/shared/shortcuts.ts). E85 (4): Slett var ført i tabellen,
// men oppgavefanene sjekket bare Delete-tasten, som Mac og Chromebook ikke har på tastaturet.
import assert from "node:assert/strict";
import { describe, it } from "vitest";
import { pressed, safariTakesOpen } from "../src/shared/shortcuts";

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

describe("safariTakesOpen", () => {
  const mac = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)";
  it("bare Safari på Mac tar ⌘O fra siden", () => {
    const webkit = "AppleWebKit/605.1.15 (KHTML, like Gecko)";
    assert.ok(safariTakesOpen(`${mac} ${webkit} Version/27.2 Safari/605.1.15`));
    assert.ok(!safariTakesOpen(`${mac} AppleWebKit/537.36 Chrome/150.0.0.0 Safari/537.36`));
    assert.ok(
      !safariTakesOpen(`${mac} AppleWebKit/537.36 Chrome/150.0.0.0 Safari/537.36 Edg/150.0`),
    );
    assert.ok(
      !safariTakesOpen("Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:162.0) Firefox/162.0"),
    );
    // WKWebView i appen har ikke «Version/… Safari/», og der tar menylinja tasten.
    assert.ok(!safariTakesOpen(`${mac} ${webkit}`));
  });
});
