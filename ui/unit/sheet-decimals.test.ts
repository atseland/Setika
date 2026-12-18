// Knappene «Flere desimaler» og «Færre desimaler» i regnearket tar utgangspunkt i det lagrede
// formatet, ellers i det cellen viser.
import { describe, expect, it } from "vitest";
import { MAX_DECIMALS, currentDecimals, shownDecimals, stepDecimals } from "../src/sheet/decimals";

describe("shownDecimals", () => {
  it("teller sifrene etter punktum", () => {
    expect(shownDecimals("1.235")).toBe(3);
    expect(shownDecimals("-0.5")).toBe(1);
    expect(shownDecimals("2.00")).toBe(2);
    expect(shownDecimals("1 234.50")).toBe(2);
  });
  it("gir 0 for heltall, tekst og feil", () => {
    expect(shownDecimals("42")).toBe(0);
    expect(shownDecimals("")).toBe(0);
    expect(shownDecimals("hei. du")).toBe(0);
    expect(shownDecimals("#REF!")).toBe(0);
  });
  it("teller desimalene tallet ville hatt skrevet ut, ikke mantissens (F4)", () => {
    expect(shownDecimals("1.23·10^-4")).toBe(6);
    expect(shownDecimals("4·10^-4")).toBe(4);
    expect(shownDecimals("2.5·10^-12")).toBe(13);
    expect(shownDecimals("1.23·10^5")).toBe(0);
    expect(shownDecimals("1.2345·10^2")).toBe(2);
  });
});

const auto = (text: string) => ({ text, decimals: null });

describe("stepDecimals", () => {
  it("går ett opp eller ned fra det som vises", () => {
    expect(stepDecimals(auto("1.235"), 1)).toBe(4);
    expect(stepDecimals(auto("1.235"), -1)).toBe(2);
  });
  it("Flere desimaler fra standardform øker presisjonen i stedet for å skjule tallet (F4)", () => {
    expect(stepDecimals(auto("1.23·10^-4"), 1)).toBe(7);
    expect(stepDecimals(auto("1.23·10^-4"), -1)).toBe(5);
  });
  it("stopper på 0 og på største antall", () => {
    expect(stepDecimals(auto("42"), -1)).toBe(0);
    expect(stepDecimals(auto("0." + "1".repeat(MAX_DECIMALS)), 1)).toBe(MAX_DECIMALS);
  });
});

describe("currentDecimals (F1)", () => {
  it("bruker det lagrede formatet før teksten", () => {
    expect(currentDecimals({ text: "", decimals: 1 })).toBe(1);
    expect(currentDecimals({ text: "Lengde", decimals: 2 })).toBe(2);
    expect(currentDecimals({ text: "1.235", decimals: null })).toBe(3);
    expect(currentDecimals(undefined)).toBe(0);
  });
  it("to trykk på «Flere desimaler» i et tomt område gir 1 og så 2", () => {
    const first = stepDecimals({ text: "", decimals: null }, 1);
    expect(first).toBe(1);
    expect(stepDecimals({ text: "", decimals: first }, 1)).toBe(2);
  });
  it("et område som starter med en tekstoverskrift går videre fra formatet", () => {
    expect(stepDecimals({ text: "Lengde", decimals: 1 }, 1)).toBe(2);
    expect(stepDecimals({ text: "Lengde", decimals: 1 }, -1)).toBe(0);
  });
});
