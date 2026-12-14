// Animasjonen av glidere. Den lever utenfor radene, så den fortsetter når panelet skjules.
import { createSignal } from "solid-js";
import { reducedMotion } from "../shared/a11y";
import { api, type Slider, type SweepPhase } from "../backend/api";
import { setAnimating } from "./calm";
import { casRows, objects } from "./content";
import { onNewDocument, onSurfaceChange } from "./documentScope";
import { moving, newGesture, release } from "./drag";
import { fail } from "./fail";

// Animasjonen lever utenfor radene, så den fortsetter når panelet skjules.
const running = new Map<number, number>();
const releasing = new Map<number, () => Promise<void>>();
/** Slutten på animasjoner som er stoppet: det siste bildet sendes og gesten avsluttes. */
const settling = new Set<Promise<void>>();
const [playing, setPlaying] = createSignal<ReadonlySet<number>>(new Set<number>());
export { playing };
const publish = () => {
  setPlaying(new Set(running.keys()));
  setAnimating(running.size > 0);
};

/** Hvor ofte en animasjon henter tunge verdier som ellers ville ventet til den stoppes. */
const REFRESH_MS = 1000;

export function pause(id: number) {
  const frame = running.get(id);
  if (frame === undefined) return;
  cancelAnimationFrame(frame);
  running.delete(id);
  const settled = releasing.get(id)?.();
  releasing.delete(id);
  if (settled) {
    settling.add(settled);
    void settled.finally(() => settling.delete(settled));
  }
  publish();
}

export const pauseAll = () => [...running.keys()].forEach(pause);

/** Stopp alle animasjoner og vent til det siste de sendte, er utført. */
export async function stopAnimations() {
  pauseAll();
  await Promise.all([...settling]);
}
onNewDocument(pauseAll);
// Glideren som går, hører til flaten den står på; i den andre finnes den ikke.
onSurfaceChange(pauseAll);

export function play(id: number) {
  // Radglidere står ikke i `objects()`; de hører til raden som eier dem.
  const slider = (): Slider | undefined =>
    objects().find((o) => o.id === id)?.slider ??
    casRows()
      .flatMap((r) => r.rowSliders ?? [])
      .find((r) => r.id === id)?.slider;
  if (!slider() || running.has(id)) return;
  const gesture = newGesture();
  // Motoren eier farten og vendingen; her telles bare bildene den ikke har fått ennå.
  let phase: SweepPhase | null = null;
  let frames: number[] = [];
  const send = moving(async () => {
    const waiting = frames;
    frames = [];
    phase = (await api.sweepSlider(id, phase, waiting, gesture)) ?? phase;
  });
  releasing.set(id, () => release(send, gesture));
  let previous: number | undefined;
  let refreshed = performance.now();
  const tick = (now: number) => {
    if (now - refreshed >= REFRESH_MS) {
      refreshed = now;
      void api.refreshPending().catch(fail);
    }
    if (!slider()) return pause(id);
    // Med mindre bevegelse går glideren i rolige hopp, ett i sekundet.
    if (reducedMotion() && previous !== undefined && now - previous < 1000) {
      running.set(id, requestAnimationFrame(tick));
      return;
    }
    // Et bilde som kommer sent, for eksempel etter at fanen har vært skjult, teller kort.
    const longest = reducedMotion() ? 1 : 0.1;
    frames.push(previous === undefined ? 0 : Math.min(longest, (now - previous) / 1000));
    previous = now;
    void send();
    running.set(id, requestAnimationFrame(tick));
  };
  running.set(id, requestAnimationFrame(tick));
  publish();
}
