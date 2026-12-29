// KaTeX skriver tallmengdene (`\mathbb{Z}`) som `<mi mathvariant="double-struck">Z</mi>`. Chromium og
// WebView2 følger MathML Core, som ikke har den verdien, og viser en kursiv Z.

const SETS: Record<string, string> = { C: "ℂ", N: "ℕ", Q: "ℚ", R: "ℝ", Z: "ℤ" };

/** Tallmengdene i KaTeX-MathML som sine egne tegn, så alle nettlesere viser dem likt. */
export function numberSets(mathml: string): string {
  return mathml.replace(
    /<mi mathvariant="double-struck">([CNQRZ])<\/mi>/g,
    (_, letter: string) => `<mi>${SETS[letter]}</mi>`,
  );
}
