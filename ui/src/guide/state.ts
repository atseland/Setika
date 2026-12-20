// Hva brukerhjelpen (hjelpepanelet, D356) viser: innholdslista, en side fra `hjelp/` eller
// kommandooppslaget for en kommando. `undefined`: panelet er lukket.
import { createSignal } from "solid-js";

export type GuideView =
  | { kind: "contents" }
  | { kind: "page"; id: string }
  | { kind: "command"; id: string };

export const [guideView, setGuideView] = createSignal<GuideView>();

export const openGuide = (view: GuideView = { kind: "contents" }) => void setGuideView(view);
export const closeGuide = () => {
  setGuideView(undefined);
};

/** Lenkene i sidene (`#hjelp/side/<id>`, `#hjelp/kommando/<id>`, se vite.config.ts) som visning. */
export function viewOfLink(href: string): GuideView | undefined {
  const found = href.match(/^#hjelp\/(side|kommando)\/(.+)$/);
  if (!found) return undefined;
  let id: string;
  try {
    id = decodeURIComponent(found[2]);
  } catch {
    return undefined;
  }
  return found[1] === "side" ? { kind: "page", id } : { kind: "command", id };
}
