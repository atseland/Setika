import { describe, expect, it } from "vitest";
import { keepTogether } from "../src/answers/paginate";

describe("keepTogether (D341)", () => {
  it("lar en oppgave som får plass, stå der den er", () => {
    expect(keepTogether(true, 300, 1000, false)).toBe("here");
  });
  it("flytter en oppgave som ikke får plass, til en ny side når den får plass på en hel side", () => {
    expect(keepTogether(false, 800, 1000, false)).toBe("next");
  });
  it("deler en oppgave som er høyere enn en hel side", () => {
    expect(keepTogether(false, 1200, 1000, false)).toBe("split");
  });
  it("deler en blokk som ikke får plass på en tom side, i stedet for å gi en tom side", () => {
    expect(keepTogether(false, 1000, 1000, true)).toBe("split");
  });
});
