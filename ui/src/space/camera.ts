// Kameraet i 3D-visningen: går i bane rundt midten av boksen, med z opp. Zoom og panorering flytter
// boksen motoren tegner i; rotasjon flytter bare kameraet.
import type { Vec3, ViewBox } from "../backend/spaceApi";
import type { Orbit } from "../generated/dto";
export type { Orbit };

export const HOME: Orbit = {
  azimuth: -0.45,
  elevation: Math.PI / 7,
  center: [0, 0, 0],
  half: 5,
};

export type StandardView = "standard" | "top" | "front" | "side";

/** Rett ned (eller opp) ville gjort «opp» ubestemt, så kameraet stopper like før. */
const POLE = Math.PI / 2 - 1e-4;
const MIN_HALF = 1e-4;
const MAX_HALF = 1e6;

/** Synsfeltet loddrett, i grader. */
export const FOV = 30;

export const clampElevation = (value: number) => Math.min(POLE, Math.max(-POLE, value));
export const clampHalf = (value: number) => Math.min(MAX_HALF, Math.max(MIN_HALF, value));

/**
 * Kameraet zoomet med `factor` mot stedet `offset` piksler fra midten av lerretet (x mot høyre,
 * y nedover): punktet der, i planet gjennom midten av boksen vinkelrett på blikket, står i ro
 * (E57). `unitsPerPx` gjelder i midten av boksen før zoomen; avstanden til kameraet følger
 * `half`, så enhetene per piksel gjør det også. Uten `offset` zoomes det om midten.
 */
export function zoomToward(
  o: Orbit,
  factor: number,
  offset: readonly [number, number] | undefined,
  unitsPerPx: number,
): Orbit {
  const half = clampHalf(o.half / factor);
  if (!offset) return { ...o, half };
  const shift = (1 - half / o.half) * unitsPerPx;
  const { right, up } = screenAxes(o);
  const center = o.center.map(
    (c, i) => c + (right[i] * offset[0] - up[i] * offset[1]) * shift,
  ) as Vec3;
  return { ...o, center, half };
}

export function standard(view: StandardView, current: Orbit): Orbit {
  switch (view) {
    case "standard":
      return HOME;
    case "top":
      return { ...current, azimuth: -Math.PI / 2, elevation: POLE };
    case "front":
      return { ...current, azimuth: -Math.PI / 2, elevation: 0 };
    case "side":
      return { ...current, azimuth: 0, elevation: 0 };
  }
}

export function viewBox({ center, half }: Orbit): ViewBox {
  const shift = (d: number) => center.map((c) => c + d) as Vec3;
  return { min: shift(-half), max: shift(half) };
}

/** Enhetsvektoren fra midten av boksen mot kameraet. */
export function outward({ azimuth, elevation }: Orbit): Vec3 {
  const flat = Math.cos(elevation);
  return [flat * Math.cos(azimuth), flat * Math.sin(azimuth), Math.sin(elevation)];
}

/** Skjermens høyre og opp, uttrykt i verdenskoordinater. */
export function screenAxes({ azimuth, elevation }: Orbit): { right: Vec3; up: Vec3 } {
  const right: Vec3 = [-Math.sin(azimuth), Math.cos(azimuth), 0];
  const up: Vec3 = [
    -Math.sin(elevation) * Math.cos(azimuth),
    -Math.sin(elevation) * Math.sin(azimuth),
    Math.cos(elevation),
  ];
  return { right, up };
}

/** Avstanden til kameraet som får hele boksen med, også i smale paneler. */
export const distance = (orbit: Orbit, aspect: number) =>
  (orbit.half * 6.6) / Math.min(1, Math.max(0.2, aspect));

/**
 * Verdensenheter per skjermpiksel i midten av boksen for kameraet `orbit` i et lerret på
 * `width` × `height` piksler. Regnes fra kameraet selv, ikke fra forrige tegning, så to
 * hjulhendelser før neste bilde zoomer mot samme sted (G4).
 */
export const unitsPerPx = (orbit: Orbit, width: number, height: number) =>
  (distance(orbit, width / height) * 2 * Math.tan((FOV * Math.PI) / 360)) / height;
