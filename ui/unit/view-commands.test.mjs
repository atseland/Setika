import assert from "node:assert/strict";
import { describe, test } from "vitest";
import { VIEW_COMMANDS } from "../src/generated/contract";
import { cameras, HOME, viewCommand } from "../src/state/viewstate";

describe("utsnittskommandoene", () => {
  test("hver skrivemåte i registeret kjennes igjen, uansett store og små bokstaver", () => {
    for (const kind of Object.keys(VIEW_COMMANDS)) {
      for (const name of VIEW_COMMANDS[kind]) {
        for (const written of [name, name.toLowerCase(), name.toUpperCase()]) {
          cameras.graphics[1](HOME);
          assert.equal(viewCommand(`  ${written}( ) `, 1), true, written);
        }
      }
    }
  });

  test("zoom og tilbakestilling flytter kameraet", () => {
    cameras.graphics[1](HOME);
    assert.equal(viewCommand("ZoomInn(2)", 1), true);
    assert.equal(cameras.graphics[0]().scale, HOME.scale * 2);
    assert.equal(viewCommand("zoomout(2)", 1), true);
    assert.equal(cameras.graphics[0]().scale, HOME.scale);
    cameras.graphics[1]({ cx: 3, cy: 4, scale: 5 });
    assert.equal(viewCommand("Vinduoppsett()", 1), true);
    assert.deepEqual(cameras.graphics[0](), HOME);
  });

  test("andre kall og uferdige kall er ingen utsnittskommando", () => {
    for (const text of ["Zoom(2)", "ZoomInn", "ZoomInn(Faktor)", "ZoomInn(0)", "Vinduoppsett(1)"])
      assert.equal(viewCommand(text, 1), false, text);
  });
});
