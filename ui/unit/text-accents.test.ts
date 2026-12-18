import katex from "katex";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { joinAccents } from "../src/cas/textAccents";

// KaTeX skriver mellomrom i tekst som hardt mellomrom.
const mathml = (latex: string) =>
  joinAccents(katex.renderToString(latex, { output: "mathml" })).replaceAll("\u00A0", " ");

describe("bokstaver med aksent i tekst (K-når)", () => {
  it("blir ett tegn i teksten rundt, ikke en løs aksent", () => {
    const html = mathml("\\text{gjelder når } a \\neq 0");
    expect(html).not.toContain("<mover");
    expect(html).toContain("<mtext>gjelder når </mtext>");
    expect(mathml("\\text{Løs, ære på é og ü}")).toContain("<mtext>Løs, ære på é og ü</mtext>");
  });

  it("lar aksenter i matematikken stå", () => {
    expect(mathml("\\vec{v} + \\hat{p} + \\bar{x}")).toContain("<mover");
  });
});

// Tekstene skrives med ferdige tegn (NFC): «å» er ett tegn, ikke a med en kombinerende ring.
const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
function files(dir: string, ending: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (name === "target" || name === "node_modules") return [];
    return statSync(path).isDirectory() ? files(path, ending) : path.endsWith(ending) ? [path] : [];
  });
}

describe("tekstene i grensesnittet og motoren", () => {
  it("er skrevet med ferdige tegn (NFC)", () => {
    const sources = [
      ...files(join(root, "ui/src/i18n"), ".json"),
      ...files(join(root, "crates"), ".rs"),
    ];
    expect(sources.length).toBeGreaterThan(10);
    const wrong = sources.filter((path) => {
      const text = readFileSync(path, "utf8");
      return text !== text.normalize("NFC");
    });
    expect(wrong).toEqual([]);
  });
});
