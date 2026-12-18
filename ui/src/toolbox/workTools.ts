// Samme handlinger i gruppeknappene, søket og ved en CAS-rad.
import { createSignal } from "solid-js";
import { type CasMode } from "../backend/api";
import { onSurfaceChange, onNewDocument } from "../state/documentScope";
import { type Key, t } from "../i18n";

export const modes: CasMode[] = [
  "exact",
  "numeric",
  "simplify",
  "factor",
  "expand",
  "solve",
  "derivative",
  "integral",
];
export const operations = [
  ...modes,
  "limit",
  "substitute",
  "roots",
  "extrema",
  "inflection",
  "intersections",
  "table",
  "regression",
  "protocol",
] as const;
export type Operation = (typeof operations)[number];
const titles: Partial<Record<Operation, Key>> = {
  roots: "work.roots",
  extrema: "work.extrema",
  inflection: "work.inflection",
  intersections: "work.intersections",
  derivative: "analyze.derivative",
  limit: "work.limit",
  table: "panel.table",
  regression: "panel.regression",
  protocol: "panel.protocol",
};
export function operationTitle(id: Operation) {
  return t(titles[id] ?? (`cas.mode.${id}` as Key));
}
export const operationId = (id: Operation) => "cas:" + id;
export const operationOf = (id: string) => operations.find((op) => operationId(op) === id);
export const operationIcon = (id: Operation) =>
  (
    ({
      solve: "solve",
      simplify: "simplify",
      factor: "factor",
      expand: "expand",
      substitute: "substitute",
      roots: "roots",
      extrema: "extrema",
      inflection: "inflection",
      intersections: "intersect",
      table: "table",
      regression: "regression",
      protocol: "cas",
      derivative: "analysis",
      integral: "integral",
      limit: "limit",
    }) as Partial<Record<Operation, string>>
  )[id] ?? "algebra";
/** Graf-verktøyet «Tangent» er geometriverktøyet Tangenter med ett klikk på grafen (D344). */
export const GRAPH_TANGENT = "graphTangent";

/**
 * Gruppene Algebra, Løs, Kalkulus og (i planet) Graf. Eksakt og Numerisk er svarformer på raden,
 * ikke verktøy (D344), og Regresjon har egen plass i halen av verktøylinja.
 */
export function mathGroups(space: boolean): { title: Key; tools: string[] }[] {
  const groups: { title: Key; tools: string[] }[] = [
    { title: "work.algebra", tools: ["simplify", "factor", "expand", "substitute"].map(op) },
    { title: "cas.mode.solve", tools: [operationId("solve")] },
    { title: "work.calculus", tools: ["limit", "derivative", "integral"].map(op) },
  ];
  if (!space)
    groups.push({
      title: "work.graph",
      tools: [
        ...["roots", "extrema", "inflection", "intersections"].map(op),
        GRAPH_TANGENT,
        operationId("table"),
      ],
    });
  return groups;
}
const op = (id: string) => operationId(id as Operation);

/**
 * Operasjonen som venter på et valg. `first` er objektet som alt er valgt; `yAxis` at «Skjæring»
 * alt har fått y-aksen og venter på grafen (D344).
 */
export const [pendingOperation, setPendingOperation] = createSignal<
  { op: Operation; first?: number; yAxis?: boolean } | undefined
>(undefined, { ownedWrite: true });
export const [graphTarget, setGraphTarget] = createSignal<number | undefined>(undefined, {
  ownedWrite: true,
});
function reset() {
  setPendingOperation(undefined);
  setGraphTarget(undefined);
}
onSurfaceChange(reset);
onNewDocument(reset);

// Grafikkortet kjenner utsnittet motoren trenger. CAS kan gi det et valg
// uten å simulere et klikk på en bestemt piksel.
let pick: ((id: number) => void) | undefined;
export function registerPick(fn: (id: number) => void) {
  pick = fn;
  return () => {
    if (pick === fn) pick = undefined;
  };
}
export function pickFromRow(id: number) {
  pick?.(id);
}
