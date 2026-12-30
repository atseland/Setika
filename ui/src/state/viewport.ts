// Formen på vinduet. Egen fil, fordi `layout.ts` også lastes uten nettleser (enhetstestene).
import { createSignal } from "solid-js";

/**
 * Smal skjerm (D405): grafikken står øverst og panelet under, med inntastingen nederst. Liggende
 * vinduer, som en telefon på tvers, har ikke høyde til begge og står side om side.
 */
const narrow = window.matchMedia(
  "(max-width: 639px), (max-width: 899px) and (orientation: portrait)",
);
const [stacked, setStacked] = createSignal(narrow.matches, { ownedWrite: true });
narrow.addEventListener("change", (event) => setStacked(event.matches));
export { stacked };
