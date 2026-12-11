// Plassen til tallene på aksene i 3D, felles for visningen (overlay.ts) og bildet av den
// (snapshot.ts). Hvert tall står en fast skjermavstand fra sitt eget aksemerke, vinkelrett ut fra
// aksen slik den ser ut på skjermen. Tall som havner oppå hverandre eller nær origo, utelates.
import type { Vec3 } from "../spaceApi";

export interface Screen {
  x: number;
  y: number;
  visible: boolean;
}

export interface Tick {
  text: string;
  /** Aksemerket i verdenskoordinater. */
  pos: Vec3;
}

export interface PlacedTick {
  /** Midten av tallet på skjermen, i piksler. */
  x: number;
  y: number;
}

/** Avstanden fra aksemerket til midten av tallet, i piksler. */
export const TICK_OFFSET = 14;
/** Tegnbredden og høyden til tallene (mono 14px), i piksler. */
const CHAR = 8.4;
const HEIGHT = 14;
/** Luft som kreves mellom to tall (omtrent en tallhøyde), og til origo. */
const GAP = HEIGHT / 2;
const ORIGIN_RADIUS = 2 * HEIGHT;

/** Hvilken akse (0, 1, 2) et merke ligger på: den koordinaten som skiller seg fra origo. */
function axisOf(pos: Vec3, origin: Vec3): number {
  let best = 0;
  let most = -1;
  for (let a = 0; a < 3; a++) {
    const d = Math.abs(pos[a] - origin[a]);
    if (d > most) {
      most = d;
      best = a;
    }
  }
  return best;
}

/**
 * Velg og plasser tallene. Svaret har like mange plasser som `ticks`; `undefined` betyr utelatt.
 * Utvalget er deterministisk: x før y før z, og nærmest origo først, så tallene ikke hopper mer
 * enn nødvendig når kameraet dreies.
 */
export function placeTicks(
  ticks: Tick[],
  origin: Vec3,
  project: (at: Vec3) => Screen,
): (PlacedTick | undefined)[] {
  const home = project(origin);
  const candidates = ticks.map((tick, index) => {
    const axis = axisOf(tick.pos, origin);
    const at = project(tick.pos);
    const along: Vec3 = [...tick.pos];
    along[axis] += tick.pos[axis] >= origin[axis] ? 1 : -1;
    const next = project(along);
    // Retningen utover aksen på skjermen (bort fra origo), og normalen på den.
    let dx = next.x - at.x;
    let dy = next.y - at.y;
    const length = Math.hypot(dx, dy);
    if (length < 1e-6) [dx, dy] = [1, 0];
    else [dx, dy] = [dx / length, dy / length];
    // Normalen velges alltid på samme side: nedover, eller til høyre når aksen er vannrett.
    let nx = -dy;
    let ny = dx;
    if (ny < -1e-6 || (Math.abs(ny) <= 1e-6 && nx < 0)) [nx, ny] = [-nx, -ny];
    const center = { x: at.x + nx * TICK_OFFSET, y: at.y + ny * TICK_OFFSET };
    const away = Math.hypot(
      tick.pos[0] - origin[0],
      tick.pos[1] - origin[1],
      tick.pos[2] - origin[2],
    );
    return { index, axis, away, at, center, width: tick.text.length * CHAR };
  });
  candidates.sort((a, b) => a.axis - b.axis || a.away - b.away || a.index - b.index);
  const result: (PlacedTick | undefined)[] = ticks.map(() => undefined);
  const kept: typeof candidates = [];
  for (const c of candidates) {
    if (!c.at.visible) continue;
    if (Math.hypot(c.at.x - home.x, c.at.y - home.y) < ORIGIN_RADIUS) continue;
    if (Math.hypot(c.center.x - home.x, c.center.y - home.y) < ORIGIN_RADIUS) continue;
    const clash = kept.some(
      (k) =>
        Math.abs(k.center.x - c.center.x) < (k.width + c.width) / 2 + GAP &&
        Math.abs(k.center.y - c.center.y) < HEIGHT + GAP,
    );
    if (clash) continue;
    kept.push(c);
    result[c.index] = { x: c.center.x, y: c.center.y };
  }
  return result;
}
