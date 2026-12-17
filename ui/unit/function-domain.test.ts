// Når «Definisjonsmengde …» tilbys under en funksjonsrad (E47).
import { describe, expect, it } from "vitest";
import { oneSided, openDomain } from "../src/cas/functionDomain";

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

describe("oneSided", () => {
  it("dropper den tomme grensen sist i definisjonsmengden", () => {
    expect(oneSided(String.raw`f(x)\coloneqq x^2,0\le x\le\placeholder{}`)).toBe(
      String.raw`f(x)\coloneqq x^2,0\le x`,
    );
    expect(oneSided(String.raw`f(x)\coloneqq x^2,\placeholder{}\le x\le5`)).toBe(
      String.raw`f(x)\coloneqq x^2,x\le5`,
    );
  });

  it("lar resten stå", () => {
    const both = String.raw`f(x)\coloneqq x^2,\placeholder{}\le x\le\placeholder{}`;
    expect(oneSided(both)).toBe(both);
    const full = String.raw`f(x)\coloneqq x^2,0\le x\le5`;
    expect(oneSided(full)).toBe(full);
    const elsewhere = String.raw`\placeholder{}\le x\le5`;
    expect(oneSided(elsewhere)).toBe(elsewhere);
  });
});
