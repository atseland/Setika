// Radens objekt under draing (E10 del 2, src/components/cas/CasRowObject.ts `rowObjectMemo`): en rad
// med uendret objekt regnes ikke ut på nytt, og en rad med endret objekt får det nye.
import { describe, expect, it, vi } from "vitest";
import type { CasRow, ObjectDto } from "../src/backend/api";

// Node får Solids serverbygg, som ikke følger signalene; testen trenger det reaktive.
vi.mock("solid-js", () => import("../node_modules/solid-js/dist/solid.js"));

vi.mock("../src/state", async () => {
  const { createSignal } = await import("solid-js");
  const [objects, setObjects] = createSignal<ObjectDto[]>([]);
  return { objects, setObjects };
});

const object = (id: number, x: number) => ({ id, name: `P${id}`, x }) as unknown as ObjectDto;
const row = (id: number) => ({ object: id }) as unknown as CasRow;

describe("rowObjectMemo", () => {
  it("regner bare ut raden med endret objekt på nytt, og den får det nye", async () => {
    const { createMemo, createRoot, flush } = await import("solid-js");
    const { setObjects } = (await import("../src/state")) as unknown as {
      setObjects: (o: ObjectDto[]) => void;
    };
    const { rowObjectMemo } = await import("../src/components/cas/CasRowObject");
    const a = object(1, 0);
    const b = object(2, 0);
    setObjects([a, b]);
    flush();
    const runs = { a: 0, b: 0 };
    const [shownA, shownB] = createRoot(() => {
      const objectA = rowObjectMemo(() => row(1));
      const objectB = rowObjectMemo(() => row(2));
      return [createMemo(() => (runs.a++, objectA())), createMemo(() => (runs.b++, objectB()))];
    });
    expect(shownA()).toBe(a);
    expect(shownB()).toBe(b);
    const before = { ...runs };

    // Et dra-steg: punkt 1 flyttes, punkt 2 beholder referansen (state/listChanges.ts).
    const moved = object(1, 1);
    setObjects([moved, b]);
    flush();
    expect(shownA()).toBe(moved);
    expect(shownB()).toBe(b);
    expect(runs.a).toBe(before.a + 1);
    expect(runs.b).toBe(before.b);

    // Fjernes objektet, står ikke raden igjen med det gamle.
    setObjects([b]);
    flush();
    expect(shownA()).toBeUndefined();
    expect(shownB()).toBe(b);
  });
});
