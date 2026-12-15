// Panorering og zoom i en grafikkvisning.
import type { Vec2 } from "../backend/api";
import { toWorld, type Camera, type Size } from "../canvas/render";

const MIN_SCALE = 1e-9;
const MAX_SCALE = 1e9;
/** Grensene for målestokken loddrett i forhold til vannrett; motoren godtar 1e-9 til 1e9. */
const MIN_RATIO = 1e-6;
const MAX_RATIO = 1e6;

const clamp = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));

/**
 * `update` får en endring og bruker den på kameraet som sist ble satt. Klyp panorerer og zoomer i
 * samme tick, og zoomen skal bygge på panoreringen også før visningen er oppdatert.
 */
export function cameraMotion(update: (change: (cam: Camera) => Camera) => void, size: () => Size) {
  /** Zoom slik at punktet `at` (skjermkoordinater) blir liggende. */
  function zoom(factor: number, at: Vec2 = [size().width / 2, size().height / 2]) {
    update((cam) => {
      const scale = Math.min(MAX_SCALE, Math.max(MIN_SCALE, cam.scale * factor));
      const [wx, wy] = toWorld(cam, size(), at);
      const keep = cam.scale / scale;
      return { ...cam, scale, cx: wx + (cam.cx - wx) * keep, cy: wy + (cam.cy - wy) * keep };
    });
  }

  /**
   * Strekk én akse med `factor` (B25): en enhet langs `axis` blir `factor` ganger lengre, og
   * `anchor` (en koordinat på aksen) blir stående. Den andre aksen er uendret. Kameraet får den
   * nye målestokken loddrett i `ratio`, som den som eier kameraet lagrer.
   */
  function stretch(axis: "x" | "y", factor: number, anchor = 0) {
    update((cam) => {
      const ratio = cam.ratio ?? 1;
      if (axis === "x") {
        // Målestokken loddrett (scale · ratio) skal ikke endres, så ratio følger omvendt.
        const f = clamp(
          factor,
          Math.max(MIN_SCALE / cam.scale, ratio / MAX_RATIO),
          Math.min(MAX_SCALE / cam.scale, ratio / MIN_RATIO),
        );
        return {
          ...cam,
          scale: cam.scale * f,
          ratio: ratio / f,
          cx: anchor + (cam.cx - anchor) / f,
        };
      }
      const g = clamp(factor, MIN_RATIO / ratio, MAX_RATIO / ratio);
      return { ...cam, ratio: ratio * g, cy: anchor + (cam.cy - anchor) / g };
    });
  }

  /** Flytt innholdet `dx`, `dy` piksler. */
  function pan(dx: number, dy: number) {
    update((cam) => ({
      ...cam,
      cx: cam.cx - dx / cam.scale,
      cy: cam.cy + dy / (cam.scale * (cam.ratio ?? 1)),
    }));
  }

  return { zoom, pan, stretch };
}
