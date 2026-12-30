// Glidere lages bare når brukeren ber om det: en inntasting med navn som ikke er definert, avvises,
// og feilen har en knapp som sender den samme inntastingen på nytt med valget på.
import type { EngineError } from "../generated/dto";
import { t } from "../i18n";

/** Navnene en avvist inntasting ville laget glidere av; tom for alle andre feil. */
export function undefinedNames(error: EngineError): string[] {
  if (!error.code.startsWith("geo.undefinedName")) return [];
  const names = error.params?.names;
  return Array.isArray(names) ? names.filter((n): n is string => typeof n === "string") : [];
}

/**
 * Navnene som mangler en verdi når øyet ikke kunne vise raden, som tilbyr glidere for `offered`.
 * Kommandoene (`Sirkel((0, 0), r)`) sier «Ukjent navn», kurvene `geo.undefinedName`.
 */
export function missingValues(error: EngineError | undefined, offered: string[]): string[] {
  if (!error) return [];
  const names = undefinedNames(error);
  if (names.length > 0) return names;
  return error.code === "unknownName" ? offered : [];
}

/** Teksten på knappen: «Lag glidere a, b». */
export const makeSlidersLabel = (names: string[]) =>
  t(names.length === 1 ? "algebra.makeSlider" : "algebra.makeSliders", { names: names.join(", ") });

/** Hurtigtasten for knappen, slik `aria-keyshortcuts` skriver den. Samme tast i alle feltene. */
export const SLIDERS_SHORTCUT = "Shift+Enter";

/**
 * Skift+Enter i et felt der raden mangler verdier for `names`, gjør det «Lag glidere» gjør.
 * Uten slike navn (eller med andre taster samtidig) gjør tasten det Enter gjør, så `false`.
 */
export function createSlidersKey(
  event: KeyboardEvent,
  names: string[],
  create: () => void,
): boolean {
  if (event.key !== "Enter" || !event.shiftKey || event.isComposing) return false;
  if (event.ctrlKey || event.metaKey || event.altKey) return false;
  if (names.length === 0) return false;
  // Uten dette sender skjemaet inntastingen en gang til.
  event.preventDefault();
  create();
  return true;
}
