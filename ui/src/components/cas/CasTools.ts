// Én vei fra verktøylinjen, grafen og snarveiene til CAS-loggen.
import { createEffect, createSignal, onSettled } from "solid-js";
import { onToolAction } from "../../toolbox/geometryTools";
import { app, drill, setDrill } from "../../state/layout";
import { casRows, objects } from "../../state";
import { marked } from "../../state/selection";
import { openRegression, regressionFrom, closeRegression } from "../../sheet/regression";
import {
  graphTarget,
  setGraphTarget,
  pendingOperation,
  setPendingOperation,
  operations,
  operationId,
  type Operation,
} from "../../toolbox/workTools";
import { isMathField } from "../../cas/field";
import { type CasCtx } from "./CasController";
import { derive } from "./CasRowExtras";
import { rowObject } from "./CasRowObject";

export const [activeObject, setActiveObject] = createSignal<number | undefined>(undefined, {
  ownedWrite: true,
});
function graphRow() {
  const id = graphTarget();
  return id === undefined ? 0 : casRows().findIndex((r) => r.object === id) + 1;
}
/**
 * Et klikk i grafikken valgte `id` (eller tomt lerret). `yAxis`: klikket sto på y-aksen, og
 * «Skjæring» tar den som det ene objektet, før eller etter grafen (D344).
 */
export function chooseGraph(id: number | null, yAxis = false) {
  const job = pendingOperation();
  // Er en graf alt valgt, og klikket treffer en annen graf ved aksen, gjelder de to grafene.
  const other = id !== null && job?.first !== undefined && id !== job.first;
  if (yAxis && job?.op === "intersections" && !job.yAxis && !other) {
    const chosen = id ?? job.first;
    const graph = chosen === undefined ? undefined : casRows().find((r) => r.object === chosen);
    if (graph) return choosePending?.(graph.row, true);
    if (id === null) return setPendingOperation({ op: job.op, yAxis: true });
  }
  const index = id === null ? -1 : casRows().findIndex((r) => r.object === id);
  setGraphTarget(index < 0 ? undefined : (id ?? undefined));
  if (index < 0) return;
  const row = index + 1;
  document
    .querySelector(`[data-cas-row="${row}"]`)
    ?.closest(".cas-row")
    ?.scrollIntoView({ block: "nearest" });
  if (pendingOperation()) choosePending?.(row);
}
let choosePending: ((row: number, yAxis?: boolean) => void) | undefined;
export function chooseRow(row: number) {
  setGraphTarget(undefined);
  if (!pendingOperation()) return false;
  choosePending?.(row);
  return true;
}

/** Høyresiden av `f(x) := …`, og av `f(x) = …` når `f` er radens funksjon; ellers teksten. */
function withoutDefinition(text: string, name: string | undefined) {
  const at = text.indexOf("=");
  if (at < 0) return text;
  const head = text.slice(0, at).replaceAll(" ", "");
  const defines =
    head.endsWith(":") || (!!name && head.startsWith(name + "(") && head.endsWith(")"));
  return defines ? text.slice(at + 1).trim() : text;
}

/**
 * «Grense …»: en kommandomal i inntastingen nederst, som «Integral …» i radmenyen; variabelen og
 * verdien skriver eleven selv. Fra en lagret rad viser malen til funksjonen eller svaret (`$n`).
 * Er raden redigert uten Enter, tas det redigerte uttrykket (uten `f(x) :=`), ellers ville
 * grensen blitt regnet av det gamle.
 */
function fillLimit(ctx: CasCtx, row: number) {
  const slot = casRows().at(row - 1);
  if (!slot) {
    // Det som alt står i inntastingen, blir uttrykket grensen tas av.
    const typed = ctx.text(row).trim();
    if (!typed || typed.startsWith("Grense(")) return ctx.fillComposer(typed ? "" : "Grense(");
    ctx.setDraft(row, `Grense(${typed}; `);
    return ctx.focusRow(row);
  }
  const object = rowObject(slot);
  const name = (object?.kind === "function" && object.name) || undefined;
  const usable = !slot.subtask && !slot.error && !slot.figure;
  const source = ctx.changed(row)
    ? withoutDefinition(ctx.text(row).trim(), name)
    : (name ?? (usable ? "$" + row : undefined));
  ctx.fillComposer(source ? `Grense(${source}; ` : "Grense(");
}

/**
 * «Definisjonsmengde …» (E47, U11): mal for definisjonsmengden sist i funksjonsraden, som eleven
 * fyller ut og sender med Enter (`f(x) := x^2, a <= x <= b`).
 */
export function fillDomain(ctx: CasCtx, row: number, variable: string) {
  ctx.focusRow(row);
  // CAS-raden er alltid et mattefelt, også med «Lineær matematikk», som bare gjelder svarene. Var
  // raden ikke i bruk (menyen åpnet fra svaret), kommer feltet først etter noen bilder.
  const fill = (tries: number) => {
    const field = document.querySelector(`[data-cas-row="${row}"]`);
    if (!isMathField(field)) {
      if (tries > 0) requestAnimationFrame(() => fill(tries - 1));
      return;
    }
    if (document.activeElement !== field) field.focus();
    field.executeCommand("moveToMathfieldEnd");
    field.insert(`,\\placeholder{}\\le ${variable}\\le\\placeholder{}`, {
      format: "latex",
      selectionMode: "placeholder",
    });
    field.dispatchEvent(new Event("input", { bubbles: true }));
  };
  fill(30);
}

export function operate(ctx: CasCtx, op: Operation, row: number, first?: number, yAxis = false) {
  if (op === "table" || op === "protocol") {
    setDrill(op);
    return;
  }
  if (op === "regression") {
    const ids = objects()
      .filter((o) => marked().has(o.id) && o.kind === "point")
      .map((o) => o.id);
    if (ids.length >= 2) void regressionFrom([], ids);
    else openRegression();
    return;
  }
  const slot = casRows().at(row - 1);
  const obj = rowObject(slot);
  if (op === "limit") {
    fillLimit(ctx, row);
    setPendingOperation(undefined);
    setGraphTarget(undefined);
    return;
  }
  const saved = !!slot && !ctx.changed(row);
  const graph = op === "intersections" || isPointOperation(op);
  if (
    !ctx.text(row).trim() ||
    slot?.subtask ||
    (saved && (slot.error || slot.figure)) ||
    (graph && (!saved || !obj || !["function", "line", "equation"].includes(obj.kind)))
  ) {
    setPendingOperation({ op, first, yAxis: yAxis || undefined });
    return;
  }
  if (op === "intersections" && yAxis) {
    const command = "SkjæringYAkse";
    ctx.append(`${command}(${slot?.defines ?? "$" + row})`, "exact");
  } else if (op === "intersections") {
    if (!slot) return;
    const previous = casRows().find((r) => first !== undefined && r.object === first);
    // En første rad som er redigert uten Enter, er ikke lenger det eleven valgte (E85 (2)): navnet
    // og uttrykket i den lagrede raden er de gamle. Da blir denne raden den første.
    if (!previous || first === slot.object || ctx.changed(previous.row)) {
      setPendingOperation({ op, first: slot.object });
      return;
    }
    const left = previous.defines ?? "$" + previous.row;
    const right = slot.defines ?? "$" + row;
    const command = "Skjæring";
    ctx.append(`${command}(${left}, ${right})`, "exact");
  } else if (isPointOperation(op)) {
    const command = POINT_COMMANDS[op];
    ctx.append(`${command}(${slot?.defines ?? "$" + row})`, "exact");
  } else if (op === "substitute") ctx.setSubstituting(row);
  else if (!saved) ctx.run(row, op, false);
  else if (op === "derivative" && obj?.kind === "function" && obj.name && app() === "cas")
    derive(ctx, obj);
  else if (op === "solve" && slot.input.includes("=") && !slot.defines) ctx.append("$" + row, op);
  else ctx.next(row, op);
  setPendingOperation(undefined);
  setGraphTarget(undefined);
}

/** Graf-operasjonene som gir punkter på én graf, og kommandoen de skriver i en ny rad. */
const POINT_COMMANDS = {
  roots: "Nullpunkt",
  extrema: "Ekstremalpunkt",
  inflection: "Vendepunkt",
} as const;
const isPointOperation = (op: Operation): op is keyof typeof POINT_COMMANDS =>
  Object.hasOwn(POINT_COMMANDS, op);

export function useCasTools(ctx: CasCtx) {
  // Redigeres den første valgte raden mens den andre velges, er valget ikke lenger gyldig: statusen
  // går tilbake til første steg, så eleven ser det (E85 (2)).
  createEffect(
    () => {
      const job = pendingOperation();
      if (job?.first === undefined) return undefined;
      const row = casRows().find((r) => r.object === job.first)?.row;
      return row !== undefined && ctx.changed(row) ? job.op : undefined;
    },
    (op) => {
      if (op) setPendingOperation({ op, first: undefined });
    },
  );
  createEffect(
    () => graphTarget() ?? casRows().at(ctx.current() - 1)?.object,
    (id) => {
      setActiveObject(id);
    },
  );
  onSettled(() => {
    choosePending = (row, yAxis) => {
      const job = pendingOperation();
      if (job) operate(ctx, job.op, row, job.first, yAxis || job.yAxis);
    };
    const disposers = operations.map((op) =>
      onToolAction(operationId(op), () => {
        const run = () => operate(ctx, op, graphRow() || ctx.current());
        if (drill() === "regression") {
          if (op !== "regression")
            void closeRegression().then((closed) => {
              if (closed) run();
            });
        } else {
          if (drill()) setDrill(undefined);
          run();
        }
      }),
    );
    return () => {
      for (const dispose of disposers) dispose();
      choosePending = undefined;
      setActiveObject(undefined);
      setGraphTarget(undefined);
      setPendingOperation(undefined);
    };
  });
}
