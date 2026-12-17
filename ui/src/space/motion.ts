// Bevegelsene til 3D-kameraet: rotasjon, zoom, panorering og rotasjonen som går av seg selv.
import { createEffect, type Accessor } from "solid-js";
import { reducedMotion } from "../shared/a11y";
import type { Vec3 } from "../backend/spaceApi";
import type { Vec2 } from "../backend/api";
import { clampElevation, clampHalf, screenAxes, unitsPerPx, zoomToward } from "./camera";
import { setOrbit } from "./orbit";
import type { SpaceRenderer } from "./renderer";

/** Radianer i sekundet når visningen roterer av seg selv. */
const SPIN_SPEED = 0.5;

export const turn = (azimuth: number, elevation: number) =>
  setOrbit((o) => ({
    ...o,
    azimuth: o.azimuth + azimuth,
    elevation: clampElevation(o.elevation + elevation),
  }));

export const zoom = (factor: number) =>
  setOrbit((o) => ({ ...o, half: clampHalf(o.half / factor) }));

/** Zoom mot stedet `at` (piksler i lerretet) med hjul og klyp, så det under pekeren står i ro. */
export function zoomAt(view: SpaceRenderer | undefined, factor: number, at: Vec2) {
  if (!view) {
    zoom(factor);
    return;
  }
  const { width, height } = view.viewSize();
  const offset = [at[0] - width / 2, at[1] - height / 2] as const;
  // Skalaen regnes fra kameraet slik det er nå, også når flere hendelser kommer før neste
  // bilde (G4); oppdateringen bygger på forrige zoom selv før den er tegnet.
  setOrbit((o) => zoomToward(o, factor, offset, unitsPerPx(o, width, height)));
}

/** Flytt boksen så innholdet følger `(dx, dy)` piksler på skjermen. */
export function pan(view: SpaceRenderer | undefined, dx: number, dy: number) {
  if (!view) return;
  const { width, height } = view.viewSize();
  // Som i `zoomAt` bygger flyttet på kameraet slik det er nå, ikke slik det sist ble tegnet: et
  // klyp gir zoom og panorering før neste bilde, og da ville skalaen være feil og zoomen gå tapt.
  setOrbit((o) => {
    const units = unitsPerPx(o, width, height);
    const { right, up } = screenAxes(o);
    const center = o.center.map((c, i) => c - right[i] * dx * units + up[i] * dy * units) as Vec3;
    return { ...o, center };
  });
}

/** Roter jevnt rundt så lenge `spinning` er sann. */
export function autoSpin(spinning: Accessor<boolean>) {
  createEffect(spinning, (on) => {
    if (!on) return;
    let previous: number | undefined;
    let tick = requestAnimationFrame(function step(now) {
      // Med mindre bevegelse roteres visningen i rolige hopp, ett i sekundet.
      if (reducedMotion() && previous !== undefined && now - previous < 1000) {
        tick = requestAnimationFrame(step);
        return;
      }
      const longest = reducedMotion() ? 1 : 0.1;
      const elapsed = previous === undefined ? 0 : Math.min(longest, (now - previous) / 1000);
      previous = now;
      setOrbit((o) => ({ ...o, azimuth: o.azimuth + elapsed * SPIN_SPEED }));
      tick = requestAnimationFrame(step);
    });
    return () => cancelAnimationFrame(tick);
  });
}
