// SEBs kontrollkode (KR2, #119): nøkkelen leses når SEB har laget den, også når det skjer etter at
// modulen er lastet (SEB for Windows 3.10.3 lager `SafeExamBrowser.security` etter om lag 2,5 s).
import assert from "node:assert/strict";
import { afterEach, beforeEach, describe, it, vi } from "vitest";
import { sebConfigKey } from "../src/shared/seb";

const KEY = "3f9a1c7be2d04a55aa";
const g = globalThis as { SafeExamBrowser?: unknown };

describe("sebConfigKey", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => {
    vi.useRealTimers();
    delete g.SafeExamBrowser;
  });

  it("venter til SEB for Windows har laget nøkkelen", async () => {
    const key = sebConfigKey();
    await vi.advanceTimersByTimeAsync(2500);
    g.SafeExamBrowser = { security: { configKey: KEY, updateKeys: (done: () => void) => done() } };
    await vi.advanceTimersByTimeAsync(200);
    assert.equal(await key, "3f9a1c7b");
  });

  it("leser nøkkelen som finnes uten updateKeys", async () => {
    g.SafeExamBrowser = { security: { configKey: KEY } };
    assert.equal(await sebConfigKey(), "3f9a1c7b");
  });

  it("venter på nøkkelen når SEB for macOS aldri kaller funksjonen updateKeys får", async () => {
    const security = {
      configKey: "",
      updateKeys: () => void setTimeout(() => (security.configKey = KEY), 50),
    };
    g.SafeExamBrowser = { security };
    const key = sebConfigKey();
    await vi.advanceTimersByTimeAsync(200);
    assert.equal(await key, "3f9a1c7b");
  });

  it("gir null når SEB aldri lager nøkkelen", async () => {
    const key = sebConfigKey();
    await vi.advanceTimersByTimeAsync(61_000);
    assert.equal(await key, null);
  });

  it("gir null når SEB ikke har nøkkelen", async () => {
    g.SafeExamBrowser = { security: {} };
    const key = sebConfigKey();
    await vi.advanceTimersByTimeAsync(61_000);
    assert.equal(await key, null);
  });
});
