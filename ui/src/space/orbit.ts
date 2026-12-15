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
/** Teller flyttingene, så lagringen ser at kameraet er valgt også når verdien ikke endret seg (Startvisning). */
export const [orbitMoves, countMove] = createSignal(0);

/** Flytt kameraet. Etter dette er utsnittet valgt, og det legges ikke om av seg selv. */
export const setOrbit = ((next) => {
  moved = true;
  countMove((n) => n + 1);
  return put(next);
}) as typeof put;

/** Vis kameraet dokumentet ble lagret med, eller utgangspunktet. */
export function restoreOrbit(saved: Orbit | null | undefined) {
  // Bare et kamera eleven har flyttet blir lagret (`sendView`), så et lagret kamera er et valgt kamera.
  moved = saved != null;
  put(saved ?? HOME);
}
