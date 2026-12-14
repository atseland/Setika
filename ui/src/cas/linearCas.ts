import { createSignal } from "solid-js";
import type { CasRow } from "../backend/api";
import { rowLines } from "./lists";
import { t } from "../i18n";
export const [linearCas, setLinearCas] = createSignal(false);
const signs = { equals: "=", approx: "≈", gives: "→", check: "✓" };
export function linearAnswer(row: CasRow) {
  return rowLines(row)
    .map(
      (line) =>
        signs[line.sign] +
        " " +
        line.value.text +
        (line.condition ? " " + t("cas.condition") + " " + line.condition.text : ""),
    )
    .join("\n");
}
