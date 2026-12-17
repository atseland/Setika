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
