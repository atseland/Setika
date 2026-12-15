// Kameraet i 3D-visningen. Det ligger utenfor visningen, så det overlever at panelene bygges om,
// og kan lagres med dokumentet uten at 3D-koden lastes.
import { createSignal } from "solid-js";
import { HOME, type Orbit } from "./camera";

const [camera, put] = createSignal<Orbit>(HOME);
export { camera as orbit };
/** Størrelsen 3D-visningen sist ble tegnet i. */
export const [spaceSize, setSpaceSize] = createSignal<{ width: number; height: number }>();

/** Har eleven (eller en ramme rundt objektene) flyttet kameraet bort fra utgangspunktet? */
let moved = false;
export const orbitMoved = () => moved;

/** Flytt kameraet. Etter dette er utsnittet valgt, og det legges ikke om av seg selv. */
export const setOrbit = ((next) => {
  moved = true;
  return put(next);
}) as typeof put;

const sameAsHome = (o: Orbit) =>
  o.azimuth === HOME.azimuth &&
  o.elevation === HOME.elevation &&
  o.half === HOME.half &&
  o.center.every((c, i) => c === HOME.center[i]);

/** Vis kameraet dokumentet ble lagret med, eller utgangspunktet. */
export function restoreOrbit(saved: Orbit | null | undefined) {
  moved = saved != null && !sameAsHome(saved);
  put(saved ?? HOME);
}
