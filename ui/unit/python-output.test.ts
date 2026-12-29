// Utskriften fra Python på vei til resultatfeltet: ringbufferen i delt minne og grensene for tekst.
import assert from "node:assert/strict";
import { Worker } from "node:worker_threads";
import { flush } from "solid-js";
import { afterEach, beforeEach, describe, it, vi } from "vitest";
import { createConsole, MAX_CHARS } from "../src/python/consoleModel";
import { createOutboxReader, createOutboxWriter, OUTBOX_BYTES } from "../src/python/outbox";
import { createTail, tailOf } from "../src/python/tail";

describe("ringbufferen", () => {
  function pair() {
    const memory = new SharedArrayBuffer(OUTBOX_BYTES);
    const got: [string, string][] = [];
    let told = 0;
    const writer = createOutboxWriter(memory, () => told++);
    const reader = createOutboxReader(memory);
    const read = (past?: boolean) => reader((stream, text) => got.push([stream, text]), past);
    return { writer, read, got, told: () => told };
  }

  it("holder på rekkefølgen mellom stdout og stderr, og sier fra én gang per lesing", () => {
    const { writer, read, got, told } = pair();
    writer.write("stdout", "a");
    writer.write("stdout", "b");
    writer.write("stderr", "feil");
    writer.write("stdout", "c");
    assert.equal(told(), 1);
    read();
    assert.deepEqual(got, [
      ["stdout", "ab"],
      ["stderr", "feil"],
      ["stdout", "c"],
    ]);
    writer.write("stdout", "d");
    assert.equal(told(), 2);
  });

  it("leser ikke forbi en melding som ikke er kommet", () => {
    const { writer, read, got } = pair();
    writer.write("stdout", "før");
    writer.fence();
    writer.write("stdout", "etter");
    read();
    read();
    assert.deepEqual(got, [["stdout", "før"]]);
    read(true);
    read();
    assert.deepEqual(got.slice(1), [["stdout", "etter"]]);
  });

  it("tåler at tegn deles mellom lesinger og rundt enden av bufferet", () => {
    const { writer, read, got } = pair();
    let sent = "";
    for (let i = 0; i < 400; i++) {
      const text = `æøå 😀 ${i} ${"€".repeat(i)}\n`;
      sent += text;
      writer.write("stdout", text);
      if (i % 3 === 0) read();
    }
    read();
    assert.equal(got.map(([, text]) => text).join(""), sent);
  });

  it("lar workeren vente når bufferet er fullt, uten å miste tekst", async () => {
    const memory = new SharedArrayBuffer(OUTBOX_BYTES);
    const count = 100_000;
    // Den virkelige skriveren i en egen tråd: Node leser TypeScript-fila selv.
    const worker = new Worker(
      `const { workerData, parentPort } = require("node:worker_threads");
       import(workerData.module).then(({ createOutboxWriter }) => {
         const writer = createOutboxWriter(workerData.memory, () => {});
         for (let i = 0; i < ${count}; i++) writer.write("stdout", i + "\\n");
         writer.fence();
         parentPort.postMessage("ferdig");
       });`,
      {
        eval: true,
        workerData: { memory, module: new URL("../src/python/outbox.ts", import.meta.url).href },
      },
    );
    const read = createOutboxReader(memory);
    let text = "";
    const state = { done: false };
    const failed = new Promise<never>((_, reject) => worker.once("error", reject));
    worker.once("message", () => (state.done = true));
    while (!state.done) {
      read((_, part) => (text += part));
      await Promise.race([failed, new Promise((next) => setTimeout(next, 1))]);
    }
    read((_, part) => (text += part), true);
    await worker.terminate();
    const lines = text.trimEnd().split("\n");
    assert.equal(lines.length, count);
    assert.ok(lines.every((line, i) => line === String(i)));
  });
});

describe("den siste delen av en utskrift", () => {
  it("kuttes ved et linjeskift når det finnes", () => {
    assert.equal(tailOf("en\nto\ntre", 5), "tre");
    assert.equal(tailOf("en\nto\ntre", 6), "to\ntre");
    assert.equal(tailOf("kort", 10), "kort");
  });

  it("kuttes i en lang linje uten å dele et tegn", () => {
    assert.equal(tailOf("abcdef", 3), "def");
    assert.equal(tailOf("ab😀c", 2), "c");
    // Linjeskiftet på slutten er ikke et sted å kutte: da ville alt vært borte.
    assert.equal(tailOf("abcdef\n", 3), "ef\n");
  });

  it("samles uten å vokse, og sier om noe er borte", () => {
    const tail = createTail(10);
    tail.add("abc\n");
    assert.deepEqual(tail.read(), { text: "abc\n", cut: false });
    for (let i = 0; i < 100; i++) tail.add(`${i}\n`);
    assert.deepEqual(tail.read(), { text: "97\n98\n99\n", cut: true });
    tail.clear();
    assert.deepEqual(tail.read(), { text: "", cut: false });
  });
});

describe("resultatfeltet", () => {
  let frames: (() => void)[] = [];
  beforeEach(() => {
    frames = [];
    vi.stubGlobal("requestAnimationFrame", (run: () => void) => frames.push(run));
    vi.stubGlobal("cancelAnimationFrame", () => (frames = []));
  });
  afterEach(() => vi.unstubAllGlobals());
  const draw = () => {
    for (const run of frames.splice(0)) run();
    flush();
  };

  it("kutter også når all utskriften er én bit", () => {
    const console = createConsole();
    for (let i = 0; i < 5; i++) {
      console.push({ kind: "stdout", text: "linje\n".repeat(20_000) });
      draw();
    }
    const [mark, text, ...rest] = console.chunks();
    assert.equal(mark.kind, "truncated");
    assert.ok(text.kind === "stdout" && text.text.length <= MAX_CHARS);
    assert.ok(text.text.startsWith("linje\n") && text.text.length > MAX_CHARS - 10);
    assert.deepEqual(rest, []);
  });

  it("holder køen kort når ingenting tegnes, og merker at noe er borte", () => {
    const console = createConsole();
    for (let i = 0; i < 50; i++) console.push({ kind: "stdout", text: "0123456789".repeat(2000) });
    draw();
    const kinds = console.chunks().map((c) => c.kind);
    assert.deepEqual(kinds, ["truncated", "stdout"]);
  });
});
