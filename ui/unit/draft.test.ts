// Den delte utkastmodulen (src/answers/draft.ts): tidtaker, bekreftet, avvist og flere endringer før svar.
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createDraft, SEND_MS } from "../src/answers/draft";

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

function setup(send: (v: string) => Promise<unknown> = async () => ({})) {
  const sent: string[] = [];
  const events: string[] = [];
  const draft = createDraft<string>({
    send: (v) => {
      sent.push(v);
      return send(v);
    },
    confirmed: (v) => events.push(`confirmed:${v}`),
    changed: () => events.push("changed"),
    settled: () => events.push("settled"),
  });
  return { draft, sent, events };
}

describe("tidtaker", () => {
  it("sender SEND_MS etter siste skriving", async () => {
    const { draft, sent } = setup();
    draft.write("a");
    await vi.advanceTimersByTimeAsync(SEND_MS - 1);
    draft.write("ab");
    await vi.advanceTimersByTimeAsync(SEND_MS - 1);
    expect(sent).toEqual([]);
    expect(draft.scheduled).toBe(true);
    await vi.advanceTimersByTimeAsync(1);
    expect(sent).toEqual(["ab"]);
  });

  it("flush sender straks og avbryter tidtakeren", async () => {
    const { draft, sent } = setup();
    draft.write("a");
    await draft.flush();
    expect(sent).toEqual(["a"]);
    expect(draft.scheduled).toBe(false);
    await vi.advanceTimersByTimeAsync(SEND_MS * 3);
    expect(sent).toEqual(["a"]);
  });

  it("flush uten utkast gjør ingenting", async () => {
    const { draft, sent } = setup();
    await draft.flush();
    expect(sent).toEqual([]);
  });
});

describe("bekreftet", () => {
  it("fjerner utkastet etter bekreftelsen, i rekkefølgen confirmed, changed, settled", async () => {
    const { draft, events } = setup();
    draft.write("a");
    events.length = 0;
    await draft.flush();
    expect(draft.value).toBeUndefined();
    expect(events).toEqual(["confirmed:a", "changed", "settled"]);
  });
});

describe("avvist", () => {
  it("utkastet og feilen står igjen, og flush kaster feilen", async () => {
    const { draft, events } = setup(async () => {
      throw new Error("for langt");
    });
    draft.write("a");
    await expect(draft.flush()).rejects.toThrow("for langt");
    expect(draft.value).toBe("a");
    expect((draft.failure as Error).message).toBe("for langt");
    expect(events).not.toContain("settled");
    expect(events.some((e) => e.startsWith("confirmed"))).toBe(false);
  });

  it("tidtakeren svelger feilen (den står igjen i failure)", async () => {
    const { draft } = setup(async () => {
      throw new Error("nei");
    });
    draft.write("a");
    await vi.advanceTimersByTimeAsync(SEND_MS);
    expect((draft.failure as Error).message).toBe("nei");
    expect(draft.value).toBe("a");
  });

  it("ny skriving fjerner feilen, og utkastet sendes på nytt", async () => {
    let fail = true;
    const { draft, sent } = setup(async () => {
      if (fail) throw new Error("nei");
    });
    draft.write("a");
    await draft.flush().catch(() => undefined);
    fail = false;
    draft.write("b");
    expect(draft.failure).toBeUndefined();
    await draft.flush();
    expect(sent).toEqual(["a", "b"]);
    expect(draft.value).toBeUndefined();
  });

  it("flush sender et avvist utkast på nytt", async () => {
    let fail = true;
    const { draft, sent } = setup(async () => {
      if (fail) throw new Error("nei");
    });
    draft.write("a");
    await draft.flush().catch(() => undefined);
    fail = false;
    await draft.flush();
    expect(sent).toEqual(["a", "a"]);
    expect(draft.value).toBeUndefined();
  });

  it("feilen settes ikke på et utkast som er skrevet om under sendingen", async () => {
    let reject!: (e: Error) => void;
    const { draft } = setup(() => new Promise((_, r) => (reject = r)));
    draft.write("a");
    const pending = draft.flush().catch(() => undefined);
    draft.write("b");
    reject(new Error("nei"));
    await pending;
    expect(draft.value).toBe("b");
    expect(draft.failure).toBeUndefined();
  });
});

describe("flere endringer før svar", () => {
  it("det nyeste utkastet overlever bekreftelsen av det eldre og sendes for seg", async () => {
    let release!: () => void;
    let first = true;
    const { draft, sent } = setup(() => {
      if (!first) return Promise.resolve({});
      first = false;
      return new Promise((resolve) => (release = () => resolve({})));
    });
    draft.write("en");
    await vi.advanceTimersByTimeAsync(SEND_MS);
    draft.write("to");
    release();
    await vi.advanceTimersByTimeAsync(0);
    expect(draft.value).toBe("to");
    expect(sent).toEqual(["en"]);
    await vi.advanceTimersByTimeAsync(SEND_MS);
    expect(sent).toEqual(["en", "to"]);
    expect(draft.value).toBeUndefined();
  });

  it("én sending om gangen: flush under en sending venter på den", async () => {
    let release!: () => void;
    const order: string[] = [];
    const { draft } = setup((v) => {
      order.push(`start:${v}`);
      return new Promise((resolve) => (release = () => (order.push(`slutt:${v}`), resolve({}))));
    });
    draft.write("en");
    const first = draft.flush();
    draft.write("to");
    const second = draft.flush();
    await vi.advanceTimersByTimeAsync(0);
    expect(order).toEqual(["start:en"]);
    release();
    await vi.advanceTimersByTimeAsync(0);
    release();
    await Promise.all([first, second]);
    expect(order).toEqual(["start:en", "slutt:en", "start:to", "slutt:to"]);
  });
});

describe("discard", () => {
  it("avbryter tidtakeren og fjerner utkast og feil", async () => {
    const { draft, sent } = setup();
    draft.write("a");
    draft.discard();
    await vi.advanceTimersByTimeAsync(SEND_MS * 2);
    expect(sent).toEqual([]);
    expect(draft.value).toBeUndefined();
    expect(draft.scheduled).toBe(false);
  });

  it("en flush som venter på en sending, sender ikke det som ble kastet", async () => {
    let release!: () => void;
    const { draft, sent } = setup(() => new Promise((resolve) => (release = () => resolve({}))));
    draft.write("a");
    const first = draft.flush();
    draft.write("b");
    const second = draft.flush();
    draft.discard();
    release();
    await Promise.all([first, second]);
    expect(sent).toEqual(["a"]);
  });

  it("kan brukes igjen etterpå (toppteksten har ett utkast gjennom alle dokumenter)", async () => {
    const { draft, sent } = setup();
    draft.write("a");
    draft.discard();
    draft.write("b");
    await draft.flush();
    expect(sent).toEqual(["b"]);
  });
});
