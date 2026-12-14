// Verdier som dras: bare den nyeste sendes, og noe regnes som i bevegelse til gesten er sluppet.
import { api } from "../backend/api";
import { coalescing } from "../backend/queue";
import { currentSurface, onSurface, track } from "../backend/transport";
import { setDragging } from "./calm";
import { change } from "./change";
import { fail } from "./fail";
import { refresh, reload } from "./snapshot";

let moves = 0;
let releases = 0;

/** Som [`latest`], men hentingen etterpå viser bare at noe har flyttet på seg. */
export const moving = <A extends unknown[]>(send: (...args: A) => Promise<unknown>) =>
  coalescing((...args: A) => change(send(...args), () => reload()));

/** Som [`latest`], for verdier som dras: til [`release`] regnes noe for å være i bevegelse. */
export function dragSender<A extends unknown[]>(send: (...args: A) => Promise<unknown>) {
  const sender = moving(send);
  const dragged = (...args: A) => {
    moves++;
    setDragging(true);
    return sender(...args);
  };
  return Object.assign(dragged, { idle: sender.idle });
}

/**
 * Bevegelsen `gesture` er sluppet: vent til siste verdi er sendt, og be motoren regne ut det den
 * har utsatt underveis.
 */
export async function release(sender: { idle: () => Promise<void> }, gesture: number) {
  const surface = currentSurface();
  releases++;
  const before = moves;
  try {
    await sender.idle();
    if (await onSurface(surface, () => api.endGesture(gesture))) await refresh();
  } catch (reason) {
    fail(reason);
  } finally {
    releases--;
    // Er det dratt videre i mellomtiden, er det den nye bevegelsen som avslutter.
    if (before === moves) setDragging(false);
  }
}

// En glider melder ikke alltid fra når den slippes, f.eks. når den ender der den startet.
for (const type of ["pointerup", "pointercancel", "blur"]) {
  window.addEventListener(type, () => {
    // Den utsatte oppryddingen regnes som underveis.
    const done = track();
    setTimeout(() => {
      if (releases === 0) setDragging(false);
      done();
    });
  });
}

let lastGesture = Date.now();
export const newGesture = () => ++lastGesture;
