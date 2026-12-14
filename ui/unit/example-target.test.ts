import { describe, expect, it } from "vitest";
import { exampleGoesToOrigin } from "../src/cas/exampleTarget";

describe("hvor et hjelpeeksempel settes inn", () => {
  it("uten oppsett settes det inn i raden hjelpen ble åpnet fra", () => {
    expect(exampleGoesToOrigin(true, 0, false)).toBe(true);
  });
  it("med oppsett settes det ikke inn i en eldre rad, som ikke ser oppsettet nederst", () => {
    expect(exampleGoesToOrigin(true, 2, false)).toBe(false);
  });
  it("med oppsett settes det inn i raden nederst", () => {
    expect(exampleGoesToOrigin(true, 2, true)).toBe(true);
  });
  it("fra et annet felt går det til feltet eksempelet hører til", () => {
    expect(exampleGoesToOrigin(false, 0, true)).toBe(false);
  });
});
