// «Send tilbakemelding» i Arkiv: skjemaet på landingssiden (portalen, `setika/src/pages/tilbakemelding.astro`).
// Appen sender ingenting selv; den åpner bare siden, så CSP-en er uendret.
import { inApp, openLink } from "../backend/transport";

const FORM = "https://cas.lektorseland.no/tilbakemelding/";
/** Adressen skallet godtar; den samme står i `src-tauri/src/lib.rs` (`FEEDBACK_URL`). */
export const FEEDBACK_APP_URL = `${FORM}?fra=app`;

/** Åpne skjemaet: i nettleseren fra appen, i en ny fane fra webappen. `?fra=` sier hvor meldingen kom fra. */
export function openFeedback(): Promise<void> {
  if (inApp) return openLink(FEEDBACK_APP_URL);
  window.open(`${FORM}?fra=webapp`, "_blank", "noopener");
  return Promise.resolve();
}
