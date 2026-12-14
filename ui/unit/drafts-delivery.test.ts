// Toppteksten til besvarelsen (src/answers/delivery.ts): samme utkastoppførsel som svarene, med ett utkast
// i stedet for ett per felt. Skrevet mot oppførselen før utkastmaskineriet ble delt (src/answers/draft.ts).
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const sent: unknown[] = [];
let accept: (header: unknown) => Promise<unknown> = async () => ({});
const refresh = vi.fn();

vi.mock("../src/backend/transport", () => ({
  call: vi.fn((_cmd: string, header: unknown) => {
    sent.push(header);
    return accept(header);
  }),
  logError: vi.fn(),
  reasonText: String,
}));
vi.mock("../src/state", () => ({
  change: vi.fn(),
  refresh: () => refresh(),
  stopAnimations: vi.fn(),
}));
vi.mock("../src/python/store", () => ({ checkBeforeClosing: vi.fn() }));
vi.mock("../src/state/prefs", () => ({ flushView: vi.fn() }));
vi.mock("../src/state/toast", () => ({ inform: vi.fn(), warnUser: vi.fn() }));
vi.mock("../src/i18n", () => ({ t: String }));

const mod = await import("../src/answers/delivery");
const scope = await import("../src/state/documentScope");

type Header = Parameters<typeof mod.shownHeader>[0];
const saved: Header = { candidate: "", subject: "", date: "" };
const field: keyof Header = "candidate";
const valueOf = (h: unknown) => (h as Record<string, string>)[field];

beforeEach(() => {
  vi.useFakeTimers();
  sent.length = 0;
  refresh.mockClear();
  accept = async () => ({});
  scope.enterDocument(Math.random());
  scope.enterDocument(Math.random());
});
afterEach(() => {
  vi.useRealTimers();
});

describe("utkast til toppteksten", () => {
  it("sendes 400 ms etter siste tastetrykk", async () => {
    mod.writeHeader(saved, field, "a");
    await vi.advanceTimersByTimeAsync(399);
    expect(sent).toHaveLength(0);
    mod.writeHeader(saved, field, "ab");
    await vi.advanceTimersByTimeAsync(399);
    expect(sent).toHaveLength(0);
    await vi.advanceTimersByTimeAsync(1);
    expect(sent).toHaveLength(1);
    expect(valueOf(sent[0])).toBe("ab");
  });

  it("bekreftet: visningen bygger på det motoren har, og utkastet er borte", async () => {
    mod.writeHeader(saved, field, "ny");
    expect(scope.hasUnsentEdits()).toBe(true);
    await vi.advanceTimersByTimeAsync(400);
    expect(scope.hasUnsentEdits()).toBe(false);
    expect(valueOf(mod.shownHeader(saved))).toBe("ny");
    expect(refresh).toHaveBeenCalledTimes(1);
  });

  it("avvist: utkastet og feilen står igjen til eleven endrer det", async () => {
    accept = async () => {
      throw new Error("for langt");
    };
    mod.writeHeader(saved, field, "x");
    await vi.advanceTimersByTimeAsync(400);
    expect((mod.headerFailure() as Error).message).toBe("for langt");
    expect(valueOf(mod.shownHeader(saved))).toBe("x");
    expect(scope.hasUnsentEdits()).toBe(true);
    expect(refresh).not.toHaveBeenCalled();
    await expect(scope.settleEdits()).rejects.toThrow("for langt");
    mod.writeHeader(saved, field, "y");
    expect(mod.headerFailure()).toBeUndefined();
  });

  it("skrives det videre mens sendingen pågår, sendes det nye etterpå", async () => {
    let release!: () => void;
    let first = true;
    accept = () => {
      if (!first) return Promise.resolve({});
      first = false;
      return new Promise((resolve) => (release = () => resolve({})));
    };
    mod.writeHeader(saved, field, "en");
    await vi.advanceTimersByTimeAsync(400);
    mod.writeHeader(saved, field, "to");
    release();
    await vi.advanceTimersByTimeAsync(0);
    expect(valueOf(mod.shownHeader(saved))).toBe("to");
    expect(scope.hasUnsentEdits()).toBe(true);
    await vi.advanceTimersByTimeAsync(400);
    expect(sent.map(valueOf)).toEqual(["en", "to"]);
    expect(scope.hasUnsentEdits()).toBe(false);
  });

  it("lukking med ulagrede endringer: onPendingEdits sender og venter", async () => {
    mod.writeHeader(saved, field, "ulagret");
    await scope.settleEdits();
    expect(sent).toHaveLength(1);
    expect(scope.hasUnsentEdits()).toBe(false);
    await vi.advanceTimersByTimeAsync(1000);
    expect(sent).toHaveLength(1);
  });

  it("tar ikke imot tekst mens et bytte pågår", async () => {
    let accepted = true;
    await scope.whileLeaving(async () => {
      accepted = mod.writeHeader(saved, field, "tapt");
    });
    expect(accepted).toBe(false);
    expect(scope.hasUnsentEdits()).toBe(false);
  });

  it("nytt dokument kaster utkastet og avbryter tidtakeren", async () => {
    mod.writeHeader(saved, field, "x");
    scope.enterDocument(7);
    expect(scope.hasUnsentEdits()).toBe(false);
    await vi.advanceTimersByTimeAsync(1000);
    expect(sent).toHaveLength(0);
  });
});
