// Om en funksjonsrad mangler definisjonsmengde («Definisjonsmengde …» under raden, E47).

/**
 * Variabelen i en funksjonsdefinisjon uten definisjonsmengde (`f(x) := x^2` gir `x`), ellers
 * `undefined`. En definisjonsmengde står etter et komma eller `∈` utenfor parentesene.
 */
export function openDomain(input: string): string | undefined {
  const head = /^\s*[\p{L}][\p{L}\p{N}_']*\s*\(\s*([\p{L}])\s*\)\s*(?::=|=)/u.exec(input);
  if (!head) return undefined;
  let depth = 0;
  for (const c of input.slice(head[0].length)) {
    if ("([{".includes(c)) depth++;
    else if (")]}".includes(c)) depth--;
    else if (depth === 0 && (c === "," || c === "∈")) return undefined;
  }
  return head[1];
}

/**
 * Malen fra «Definisjonsmengde …» med én grense tom: den tomme siden faller bort, så `0 ≤ x ≤ □`
 * blir `0 ≤ x` og `□ ≤ x ≤ 5` blir `x ≤ 5` (en ensidig definisjonsmengde, U11). Gjelder bare
 * den siste kommadelen; begge sider tomme står, og gir feilen om tom boks.
 */
export function oneSided(latex: string): string {
  const empty = String.raw`\\placeholder\{\}`;
  const le = String.raw`\\leq?`;
  return latex
    .replace(
      new RegExp(String.raw`,(?!\s*${empty})([^,]*?)(${le})\s*(\p{L})\s*${le}\s*${empty}\s*$`, "u"),
      ",$1$2 $3",
    )
    .replace(
      new RegExp(String.raw`,\s*${empty}\s*${le}\s*(\p{L})\s*(${le})(?!\s*${empty})([^,]*)$`, "u"),
      ",$1$2$3",
    );
}
