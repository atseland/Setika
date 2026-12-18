// Utkastene til besvarelsen (src/answers/answers.ts): tidtaker, bekreftet, avvist og flere endringer før
// svar. Skrevet mot oppførselen før utkastmaskineriet ble delt med toppteksten (src/answers/draft.ts), og
// kjøres mot begge. Motoren (`call`) og tilstanden rundt er byttet ut.
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const sent: { source: number; letter: string; text: string }[] = [];
let answer: (text: string) => Promise<unknown> = async () => ({ active: 1 });
const refresh = vi.fn();

vi.mock("../src/backend/transport", () => ({
  call: vi.fn((_cmd: string, args: { source: number; letter: string; text: string }) => {
    sent.push(args);
    return answer(args.text);
  }),
  EngineFailure: class EngineFailure extends Error {},
}));
vi.mock("../src/state", () => ({
  change: vi.fn(),
  followingEngine: () => false,
  onEngineRestart: vi.fn(),
  refresh: () => refresh(),
  setTaskList: vi.fn(),
  taskList: () => ({ active: 1, tasks: [{ id: 1 }] }),
}));
vi.mock("../src/document/tasks", () => ({ selectTaskNow: vi.fn(async () => true) }));
vi.mock("../src/python/store", () => ({ checkBeforeClosing: vi.fn() }));

const mod = await import("../src/answers/answers");
const scope = await import("../src/state/documentScope");

const tick = () => vi.advanceTimersByTimeAsync(0);

beforeEach(() => {
  vi.useFakeTimers();
  sent.length = 0;
  refresh.mockClear();
  answer = async () => ({ active: 1 });
  // Hvert dokument starter uten utkast (første kall setter bare nummeret).
  scope.enterDocument(Math.random());
  scope.enterDocument(Math.random());
});
afterEach(() => {
  vi.useRealTimers();
});

describe("utkast til svar", () => {
  it("sendes 400 ms etter siste tastetrykk, ikke før", async () => {
    mod.writeAnswer(1, "a", "x");
    await vi.advanceTimersByTimeAsync(399);
    expect(sent).toHaveLength(0);
    mod.writeAnswer(1, "a", "xy");
    await vi.advanceTimersByTimeAsync(399);
    expect(sent).toHaveLength(0);
    await vi.advanceTimersByTimeAsync(1);
    expect(sent).toEqual([{ source: 1, letter: "a", text: "xy" }]);
  });

  it("står som utkast til motoren har bekreftet, og er så borte", async () => {
    mod.writeAnswer(1, "b", "svar");
    expect(mod.draftOf(1, "b")).toBe("svar");
    expect(scope.hasUnsentEdits()).toBe(true);
    await vi.advanceTimersByTimeAsync(400);
    await tick();
    expect(mod.draftOf(1, "b")).toBeUndefined();
    expect(mod.confirmedOr(1, "b", "gammelt")).toBe("svar");
    expect(scope.hasUnsentEdits()).toBe(false);
    expect(refresh).toHaveBeenCalledTimes(1);
  });

  it("avvist: utkastet og feilen står igjen, og lagring stoppes", async () => {
    answer = async () => {
      throw new Error("for langt");
    };
    mod.writeAnswer(1, "c", "x".repeat(10));
    await vi.advanceTimersByTimeAsync(400);
    await tick();
    expect(mod.draftOf(1, "c")).toBe("xxxxxxxxxx");
    expect((mod.failureOf(1, "c") as Error).message).toBe("for langt");
    expect(scope.hasUnsentEdits()).toBe(true);
    expect(refresh).not.toHaveBeenCalled();
    await expect(scope.settleEdits()).rejects.toThrow("for langt");
    // Eleven endrer teksten: feilen er borte, og utkastet sendes på nytt.
    answer = async () => ({ active: 1 });
    mod.writeAnswer(1, "c", "kort");
    expect(mod.failureOf(1, "c")).toBeUndefined();
    await vi.advanceTimersByTimeAsync(400);
    await tick();
    expect(mod.draftOf(1, "c")).toBeUndefined();
  });

  it("skrives det videre mens sendingen pågår, sendes den nye teksten etterpå", async () => {
    let release!: () => void;
    answer = (text) =>
      text === "en" ? new Promise((resolve) => (release = () => resolve({}))) : Promise.resolve({});
    mod.writeAnswer(1, "d", "en");
    await vi.advanceTimersByTimeAsync(400);
    expect(sent.map((s) => s.text)).toEqual(["en"]);
    mod.writeAnswer(1, "d", "to");
    expect(mod.draftOf(1, "d")).toBe("to");
    release();
    await tick();
    // Det eldre svaret er bekreftet, men utkastet «to» står og har egen tidtaker.
    expect(mod.draftOf(1, "d")).toBe("to");
    await vi.advanceTimersByTimeAsync(400);
    await tick();
    expect(sent.map((s) => s.text)).toEqual(["en", "to"]);
    expect(mod.draftOf(1, "d")).toBeUndefined();
    expect(mod.confirmedOr(1, "d", "")).toBe("to");
  });

  it("flushAnswers sender straks, uten å vente på tidtakeren", async () => {
    mod.writeAnswer(1, "e", "rask");
    await mod.flushAnswers();
    expect(sent.map((s) => s.text)).toEqual(["rask"]);
    expect(mod.draftOf(1, "e")).toBeUndefined();
    // Tidtakeren er avbrutt: ingen ny sending.
    await vi.advanceTimersByTimeAsync(1000);
    expect(sent).toHaveLength(1);
  });

  it("lukking med ulagrede endringer: onPendingEdits sender dem og venter", async () => {
    mod.writeAnswer(1, "f", "ulagret");
    await scope.settleEdits();
    expect(sent.map((s) => s.text)).toEqual(["ulagret"]);
    expect(scope.hasUnsentEdits()).toBe(false);
  });

  it("tar ikke imot tekst mens et bytte pågår", async () => {
    let inside = true;
    await scope.whileLeaving(async () => {
      inside = mod.writeAnswer(1, "g", "tapt");
    });
    expect(inside).toBe(false);
    expect(mod.draftOf(1, "g")).toBeUndefined();
  });

  it("nytt dokument kaster utkast og avbryter tidtakerne", async () => {
    mod.writeAnswer(1, "h", "x");
    scope.enterDocument(99);
    expect(mod.draftOf(1, "h")).toBeUndefined();
    await vi.advanceTimersByTimeAsync(1000);
    expect(sent).toHaveLength(0);
  });

  it("deleteAnswer: skriver tilbake det eleven hadde når motoren avviser", async () => {
    answer = async () => {
      throw new Error("nei");
    };
    const undo = await mod.deleteAnswer(1, "i", "gammelt");
    expect(undo).toBeUndefined();
    expect(mod.draftOf(1, "i")).toBe("gammelt");
  });
});
