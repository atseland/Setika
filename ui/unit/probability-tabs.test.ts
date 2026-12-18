// Fanene i sannsynlighetspanelet (D346): én tilstand per deloppgave, sletting og angring.
import assert from "node:assert/strict";
import { describe, it } from "vitest";
import type { Panel, Settings } from "../src/generated/dto";
import {
  add,
  currentTab,
  relabel,
  remove,
  restore,
  select,
  withSettings,
} from "../src/probability/tabs";

const settings = (n: string) =>
  ({ distribution: "binomial", params: { n } }) as unknown as Settings;
const lone: Panel = { selected: "", tabs: [{ letter: "", settings: settings("10") }] };
const two: Panel = {
  selected: "b",
  tabs: [
    { letter: "a", settings: settings("10") },
    { letter: "b", settings: settings("20") },
  ],
};

describe("fanene i sannsynlighetspanelet", () => {
  it("«Gjør til deloppgave» gir fanen en bokstav og beholder valgene", () => {
    const p = relabel(lone, "a");
    assert.deepEqual(p, { selected: "a", tabs: [{ letter: "a", settings: settings("10") }] });
  });

  it("«Ingen deloppgave» finnes bare når fanen er den eneste", () => {
    assert.equal(relabel(two, ""), two);
    assert.equal(relabel(relabel(lone, "a"), "").tabs[0].letter, "");
  });

  it("en bokstav i bruk kan ikke tas av en annen fane", () => {
    assert.equal(relabel(two, "a"), two);
    assert.equal(add(two, "b"), two);
  });

  it("«+» legger til en fane som vises og har egne valg", () => {
    const p = add(two, "c");
    assert.equal(p.selected, "c");
    assert.deepEqual(currentTab(p).settings, settings("20"));
    const changed = withSettings(p, settings("30"));
    assert.deepEqual(
      changed.tabs.map((t) => t.settings),
      [settings("10"), settings("20"), settings("30")],
    );
  });

  it("hver fane viser sine egne valg", () => {
    assert.deepEqual(currentTab(select(two, "a")).settings, settings("10"));
    assert.equal(select(two, "x"), two);
  });

  it("sletting viser naboen, og «Angre» legger fanen tilbake på plassen", () => {
    const first = select(two, "a");
    const { panel, removed } = remove(first);
    assert.deepEqual(panel, { selected: "b", tabs: [two.tabs[1]] });
    assert.deepEqual(restore(panel, removed), first);
    const last = remove(two);
    assert.equal(last.panel.selected, "a");
    assert.deepEqual(restore(last.panel, last.removed), two);
  });

  it("sletting av den eneste fanen gir en tom fane, og «Angre» henter den", () => {
    const one = relabel(lone, "a");
    const { panel, removed } = remove(one);
    assert.deepEqual(panel, { selected: "", tabs: [{ letter: "" }] });
    assert.deepEqual(restore(panel, removed), one);
  });

  it("«Angre» gjør ingenting når bokstaven er tatt i mellomtiden", () => {
    const { panel, removed } = remove(two);
    assert.equal(restore(add(panel, "b"), removed), undefined);
  });

  it("«Angre» forkaster aldri nytt arbeid i fanen uten deloppgave (R5)", () => {
    // Den eneste deloppgaven slettes; Rust fyller inn standardvalgene i fanen som står igjen.
    const one = relabel(lone, "a");
    const { removed } = remove(one);
    const left: Panel = { selected: "", tabs: [{ letter: "", settings: settings("10") }] };
    removed.left = JSON.stringify(left.tabs[0].settings);
    assert.deepEqual(restore(left, removed), one);
    // Eleven endrer fanen: Angre gjør ingenting.
    assert.equal(restore(withSettings(left, settings("40")), removed), undefined);
    // b) slettes, og a) blir «Ingen deloppgave»: Angre gjør ingenting.
    const gone = remove(two);
    assert.equal(restore(relabel(gone.panel, ""), gone.removed), undefined);
  });
});
