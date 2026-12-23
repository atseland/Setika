// «Se også» i Kommandohjelpen (#56, eierens valg 2026-12-23): sidene i Brukerhjelpen som har
// ordene eleven søker etter. Ikke en søkemotor: hvert ord må stå i tittelen, sammendraget eller
// teksten; treff i tittelen står først, så sammendraget, så teksten. Agentens valg: minst 3 tegn og
// høyst 4 sider, så korte søk og vanlige ord ikke fyller lista.
import type { GuidePage } from "./types";

const MIN_CHARS = 3;
const MAX_PAGES = 4;

const plain = new WeakMap<GuidePage, string>();

/** Teksten på siden uten HTML, med små bokstaver. */
function textOf(page: GuidePage) {
  let text = plain.get(page);
  if (text === undefined) {
    text = page.html
      .replace(/<[^>]*>/g, " ")
      .replace(/&nbsp;/g, " ")
      .replace(/&amp;/g, "&")
      .toLowerCase();
    plain.set(page, text);
  }
  return text;
}

/** Sidene i `pages` der hvert ord i `query` står, best først. */
export function pagesMatching(pages: readonly GuidePage[], query: string): GuidePage[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.join(" ").length < MIN_CHARS) return [];
  const has = (text: string) => words.every((word) => text.includes(word));
  const rank = (page: GuidePage) => {
    if (has(page.title.toLowerCase())) return 0;
    if (has(page.summary.toLowerCase())) return 1;
    if (has(`${page.title} ${page.summary}`.toLowerCase() + textOf(page))) return 2;
    return undefined;
  };
  return pages
    .map((page, index) => ({ page, index, rank: rank(page) }))
    .filter(
      (hit): hit is { page: GuidePage; index: number; rank: number } => hit.rank !== undefined,
    )
    .sort((a, b) => a.rank - b.rank || a.index - b.index)
    .slice(0, MAX_PAGES)
    .map((hit) => hit.page);
}
