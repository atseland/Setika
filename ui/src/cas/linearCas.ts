import { createSignal } from "solid-js";
import type { CasRow } from "../backend/api";
import { rowLines } from "./lists";
import { t } from "../i18n";
export const [linearCas, setLinearCas] = createSignal(false);
const signs = { equals: "=", approx: "≈", gives: "→", check: "✓" };
/** Svaret som tekst. `bare`: uten ≈ og ✓ foran, slik CAS-raden viser det (knappen viser formen). */
export function linearAnswer(row: CasRow, bare = false) {
  const lines = rowLines(row);
  const signless = bare && lines.length > 0 && ["approx", "check"].includes(lines[0].sign);
  return lines
    .map(
      (line) =>
        (signless && line.sign === lines[0].sign ? "" : signs[line.sign] + " ") +
        line.value.text +
        (line.condition ? " " + t("cas.condition") + " " + line.condition.text : ""),
    )
    .join("\n");
}
