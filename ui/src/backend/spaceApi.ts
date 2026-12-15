// 3D-visningen: kommandoene og typene i crates/skolecas-api/src/render/space.rs.
import { call } from "./transport";
import type {
  Item3,
  Quality,
  Scene,
  SpaceClick,
  SpaceFit,
  Style3,
  Vec3,
  ViewBox,
} from "../generated/dto";
export type { Item3, Quality, Scene, SpaceClick, SpaceFit, Style3, Vec3, ViewBox };

// Kommandoene her gjelder alltid rommet, også når et kall sendes etter et flatebytte (`transport.ts`).
const surface = "space";

export const spaceApi = {
  scene: (view: ViewBox, quality: Quality) => call("scene3", { view, quality, surface }),
  /** Terningen som rommer alt som vises i rommet; `null` uten noe å ramme inn. */
  fit: () => call("space_fit", { surface }),
  movePoint: (id: number, pos: Vec3, unitsPerPx: number, gesture: number | null) =>
    call("space_move_point", { id, pos, unitsPerPx, gesture, surface }),
  toolClick: (click: SpaceClick) => call("space_tool_click", { click, surface }),
  /** Bytt mellom punktet `(a, b, c)` og vektoren `Vektor(a, b, c)`. */
  vectorForm: (id: number, vector: boolean) => call("vector_form", { id, vector }),
};

function bytes(text: string): ArrayBuffer {
  const raw = atob(text);
  const out = new Uint8Array(raw.length);
  for (let i = 0; i < raw.length; i++) out[i] = raw.charCodeAt(i);
  return out.buffer;
}

export const floats = (text: string) => new Float32Array(bytes(text));
export const integers = (text: string) => new Uint32Array(bytes(text));
