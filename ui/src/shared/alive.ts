// Virker grensesnittet fortsatt? En feil Solid ikke får fanget (`Errored`), stopper all reaktivitet
// for godt: siden ser levende ut, men svarer ikke. Solid sier det bare i konsollen, så vi prøver.
import { createEffect, createRoot, createSignal, flush } from "solid-js";

/** Så lenge får en opptatt side på seg før den regnes som stoppet. */
const PATIENCE_MS = 1000;

/** `true` når Solid ikke lenger kjører effekter. */
export async function reactivityStopped(): Promise<boolean> {
  // Aldri inne i oppdateringen som feilet.
  await new Promise((done) => setTimeout(done, 0));
  let seen = 0;
  const [value, setValue] = createSignal(1);
  const dispose = createRoot((end) => {
    createEffect(value, (now) => void (seen = now));
    return end;
  });
  setValue(2);
  flush();
  const ran = () => seen === 2;
  if (!ran()) await new Promise((done) => setTimeout(done, PATIENCE_MS));
  const stopped = !ran();
  dispose();
  return stopped;
}
