// Knappene «Flere desimaler» og «Færre desimaler» i regnearket tar utgangspunkt i det cellen viser.
import { describe, expect, it } from "vitest";
import { MAX_DECIMALS, shownDecimals, stepDecimals } from "../src/sheet/decimals";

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

describe("stepDecimals", () => {
  it("går ett opp eller ned fra det som vises", () => {
    expect(stepDecimals("1.235", 1)).toBe(4);
    expect(stepDecimals("1.235", -1)).toBe(2);
  });
  it("Flere desimaler fra standardform øker presisjonen i stedet for å skjule tallet (F4)", () => {
    expect(stepDecimals("1.23·10^-4", 1)).toBe(7);
    expect(stepDecimals("1.23·10^-4", -1)).toBe(5);
  });
  it("stopper på 0 og på største antall", () => {
    expect(stepDecimals("42", -1)).toBe(0);
    expect(stepDecimals("0." + "1".repeat(MAX_DECIMALS), 1)).toBe(MAX_DECIMALS);
  });
});
