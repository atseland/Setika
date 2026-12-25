import type { ResultLine } from "../backend/api";

/**
 * Viser linjen et avrundet svar? Da står `≈` foran (`≈ 1.414`) eller i selve svaret
 * (`a ≈ 1.235`, D374). Samme regel som `ResultLine::shown_approximate` i motoren.
 */
export const shownApproximate = (line: Pick<ResultLine, "sign" | "value">) =>
  line.sign === "approx" || line.value.text.includes(" ≈ ");
