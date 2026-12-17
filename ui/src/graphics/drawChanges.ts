// Setter tegnelisten sammen av svaret på `draw_list` og lista som vises. Motoren sender bare det
// som er endret siden merket grensesnittet oppga; reglene står i `crates/setika-api/src/render/
// draw_since.rs` (`apply` der gjør det samme som her). Bare typer importeres, så
// `unit/draw-changes.test.ts` kan laste fila direkte.
import type { GraphicsFrame } from "../generated/dto";

/** Hva svaret gir: en liste å vise, ingenting nytt, eller en ny henting av hele lista. */
export type DrawNext =
  | { kind: "show"; frame: GraphicsFrame }
  | { kind: "same" }
  | { kind: "whole" };

/**
 * Svaret `reply` satt sammen med lista `shown` som vises. Gjelder endringene en annen liste enn
 * den (en nyere tegning har tatt en eldres plass i køen), eller passer ikke bitene, må hele lista
 * hentes.
 */
export function nextDraw(shown: GraphicsFrame | undefined, reply: GraphicsFrame): DrawNext {
  if (!reply.parts) return { kind: "show", frame: reply };
  if (shown && reply.stamp === shown.stamp) return { kind: "same" };
  if (!shown || reply.base !== shown.stamp) return { kind: "whole" };
  const items: GraphicsFrame["items"] = [];
  let at = 0;
  for (const part of reply.parts) {
    if (part.kind === "keep") {
      if (part.start + part.len > shown.items.length) return { kind: "whole" };
      for (let i = part.start; i < part.start + part.len; i++) items.push(shown.items[i]);
    } else {
      if (at + part.len > reply.items.length) return { kind: "whole" };
      for (let i = at; i < at + part.len; i++) items.push(reply.items[i]);
      at += part.len;
    }
  }
  if (at !== reply.items.length) return { kind: "whole" };
  return { kind: "show", frame: { ...reply, items, base: null, parts: null } };
}
