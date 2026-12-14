import { readFileSync } from "node:fs";
export const LANGUAGES = ["nb", "nn", "en"];
export const help = JSON.parse(
  readFileSync(new URL("../src/components/python/pythonHelp.json", import.meta.url), "utf8"),
);

/** Programmene i et eksempel: ett felles, eller ett per språk (like versjoner kjøres én gang). */
export function programs(example) {
  if (Array.isArray(example.code)) return [{ languages: "alle", code: example.code.join("\n") }];
  const found = new Map();
  for (const language of LANGUAGES) {
    const code = example.code[language].join("\n");
    found.set(code, [...(found.get(code) ?? []), language]);
  }
  return [...found].map(([code, languages]) => ({ languages: languages.join("+"), code }));
}

// Inndata og figurer prøves i nettleseren. Rene beregninger kjøres i lokal Pyodide.
export function needsBrowser(example, code) {
  return Boolean(example.answers?.length) || /\b(input|matplotlib|turtle|plt)\b/.test(code);
}
