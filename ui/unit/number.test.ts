// Tall i grensesnittet har punktum som desimaltegn på alle språk (E156).
import { describe, expect, it } from "vitest";
import { formatNumber } from "../src/shared/number";

describe("formatNumber", () => {
  it("bruker punktum som desimaltegn på bokmål, nynorsk og engelsk", () => {
    for (const lang of ["nb", "nn", "en"] as const) {
      expect(formatNumber(0.4, lang, { maximumFractionDigits: 1 })).toBe("0.4");
    }
  });
  it("beholder tusenskillet for språket", () => {
    expect(formatNumber(12000.5, "nb")).toBe("12\u00a0000.5");
    expect(formatNumber(12000.5, "en")).toBe("12,000.5");
  });
});
