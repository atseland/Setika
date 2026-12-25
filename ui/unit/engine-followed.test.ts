// `engineFollowed` (src/state/recovery.ts) etter «Gjenopprett» i webappen: svarer den nye motoren aldri,
// gis det opp med en feil, så eksamensprofilen ikke venter for alltid og ikke skriver med gamle
// oppgave-id-er (#120). Motoren (`transport`) og hentingen er byttet ut.
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

let generation = 0;
let replaced = () => {};
let tasks: Promise<unknown> = Promise.resolve(undefined);

vi.mock("../src/backend/transport", () => ({
  EngineNotRestarted: class EngineNotRestarted {},
  idle: async () => {},
  inWeb: true,
  onEngineCrash: vi.fn(),
  onEngineOrphans: vi.fn(),
  onEngineReplaced: (handler: () => void) => void (replaced = handler),
  onEngineRescue: vi.fn(),
  onEngineUnavailable: vi.fn(),
  onHostFailure: vi.fn(),
  webGeneration: () => generation,
}));
vi.mock("../src/state/snapshot", () => ({ followTasks: () => tasks, refresh: vi.fn() }));
vi.mock("../src/state/prefs", () => ({ reloadPreferences: async () => {} }));
vi.mock("../src/state/animation", () => ({ pauseAll: vi.fn() }));
vi.mock("../src/state/fail", () => ({ fail: vi.fn() }));
vi.mock("../src/state/toast", () => ({ warnUser: vi.fn() }));
vi.mock("../src/i18n", () => ({ t: (key: string) => key }));

const recovery = await import("../src/state/recovery");
const { EngineNotRestarted } = await import("../src/backend/transport");

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

describe("engineFollowed etter en ny motor", () => {
  it("er ferdig når oppgavene er hentet fra den nye motoren", async () => {
    generation = 1;
    tasks = Promise.resolve(undefined);
    replaced();
    const followed = recovery.engineFollowed();
    await vi.advanceTimersByTimeAsync(0);
    await expect(followed).resolves.toBeUndefined();
  });

  it("gir opp med en feil når den nye motoren aldri svarer", async () => {
    generation = 2;
    tasks = new Promise(() => {});
    replaced();
    const followed = recovery.engineFollowed();
    const result = followed.then(
      () => "ferdig",
      (reason: unknown) => reason,
    );
    await vi.advanceTimersByTimeAsync(60_000);
    expect(await result).toBeInstanceOf(EngineNotRestarted);
  });
});
