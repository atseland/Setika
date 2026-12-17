// Når «Definisjonsmengde …» tilbys under en funksjonsrad (E47).
import { describe, expect, it } from "vitest";
import { openDomain } from "../src/cas/functionDomain";

describe("openDomain", () => {
  it("gir variabelen for en funksjon uten definisjonsmengde", () => {
    expect(openDomain("f(x):=x^2")).toBe("x");
    expect(openDomain("g(t) = 2t + 1")).toBe("t");
    // Komma inne i parenteser skiller argumenter, ikke definisjonsmengde.
    expect(openDomain("h(x):=max(x, 1)")).toBe("x");
  });

  it("gir ingenting med definisjonsmengde eller for noe annet enn en funksjon", () => {
    expect(openDomain("f(x):=x^2,0≤x≤5")).toBeUndefined();
    expect(openDomain("f(x) := x^2, x >= 0")).toBeUndefined();
    expect(openDomain("f(x) := x^2, x ∈ [0, 5]")).toBeUndefined();
    expect(openDomain("a := 3")).toBeUndefined();
    expect(openDomain("Løs(x^2 = 4)")).toBeUndefined();
  });
});
