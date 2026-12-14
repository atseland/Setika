// Grafikken venter med nye tegnelister mens et dokument eller en oppgave lastes.
import { createSignal } from "solid-js";

// Ved oppstart er ingenting hentet ennå.
const [drawingHeld, setDrawingHeld] = createSignal(true);
/**
 * Grafikken venter med nye tegnelister fra et dokument eller en oppgave lastes (`loadView`), til
 * innholdet er hentet: utsnittet og innstillingene som settes underveis, gjelder det nye innholdet,
 * og en tegneliste bedt om før det, ville blitt kastet med visningen. Likedan ved oppstart, til
 * første henting.
 */
export { drawingHeld, setDrawingHeld };
/** Lastingen som holder grafikken nå; bare den slipper den (Codex F4). */
let holder = 0;
let loading = false;
/** Holder en lasting grafikken nå? */
export const isLoading = () => loading;
/** Hold grafikken til [`releaseDrawing`] med samme merke. */
export function holdDrawing(): number {
  holder += 1;
  loading = true;
  setDrawingHeld(true);
  return holder;
}
/** Slipp grafikken, om ingen nyere lasting har holdt den siden. */
export function releaseDrawing(token: number) {
  if (token !== holder) return;
  loading = false;
  setDrawingHeld(false);
}
