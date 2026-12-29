// Utskriften fra Python på vei til resultatfeltet: ringbufferen i delt minne og grensene for tekst.
import assert from "node:assert/strict";
import { Worker } from "node:worker_threads";
import { flush } from "solid-js";
import { afterEach, beforeEach, describe, it, vi } from "vitest";
import { createAnnouncer } from "../src/python/announcer";
import { createConsole } from "../src/python/consoleModel";
import { createMessageWriter } from "../src/python/messageWriter";
import { createOutboxReader, createOutboxWriter, OUTBOX_BYTES } from "../src/python/outbox";
import { PythonRunner } from "../src/python/runner";
import { createTail, MAX_CHARS, tailOf } from "../src/python/tail";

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

describe("utskriften uten delt minne", () => {
  it("sendes med en gang til vanlig, og samles når programmet skriver uten stopp", () => {
    let time = 5000;
    const sent: [string, string][] = [];
    const writer = createMessageWriter(
      (stream, text) => sent.push([stream, text]),
      () => time,
    );
    writer.write("stdout", "a");
    writer.write("stderr", "b");
    assert.deepEqual(sent.splice(0), [
      ["stdout", "a"],
      ["stderr", "b"],
    ]);
    // To sekunder med 500 000 skrivinger i sekundet.
    let all = "";
    for (let i = 0; i < 1_000_000; i++) {
      time += 0.002;
      all += `${i}\n`;
      writer.write("stdout", `${i}\n`);
    }
    writer.flush();
    assert.ok(sent.length < 50_000, `${sent.length} meldinger`);
    assert.equal(sent.map(([, text]) => text).join(""), all);
  });

  it("holder ikke igjen linjen før en lang beregning", () => {
    let last = "";
    const writer = createMessageWriter(
      (_, text) => (last = text),
      () => 5000,
    );
    for (let i = 0; i < 10_000; i++) writer.write("stdout", `${i}\n`);
    writer.write("stdout", "Beregner …\n");
    assert.equal(last, "Beregner …\n");
  });

  it("lar siden se at noe av teksten er borte", () => {
    for (const length of [MAX_CHARS, 3 * MAX_CHARS]) {
      let got = "";
      const writer = createMessageWriter((_, text) => (got += text));
      writer.write("stdout", `-${"1".repeat(length)}`);
      const tail = createTail(MAX_CHARS);
      tail.add(got);
      assert.ok(tail.read().cut, `${length} tegn`);
    }
  });
});

describe("kjøringene", () => {
  afterEach(() => vi.unstubAllGlobals());

  it("viser ikke utskrift fra en stoppet kjøring i den neste", async () => {
    const page = { onmessage: (_: { data: unknown }) => {} };
    let memory!: SharedArrayBuffer;
    vi.stubGlobal("crossOriginIsolated", true);
    vi.stubGlobal("document", { hidden: true });
    vi.stubGlobal(
      "Worker",
      class {
        set onmessage(listen: typeof page.onmessage) {
          page.onmessage = listen;
        }
        postMessage(message: { type: string; shared?: { output: SharedArrayBuffer } }) {
          if (message.shared) memory = message.shared.output;
        }
        terminate() {}
      },
    );
    const shown: string[] = [];
    const runner = new PythonRunner("/", {
      state: () => {},
      output: (_: string, text: string) => shown.push(text),
    });
    const started = runner.start();
    const tell = (data: unknown) => page.onmessage({ data });
    const writer = createOutboxWriter(memory, () => tell({ type: "written" }));
    const post = (data: object) => {
      writer.fence();
      tell(data);
    };
    tell({ type: "ready", python: "3" });
    await started;

    const first = runner.run("import numpy");
    await Promise.resolve();
    post({ type: "loading", id: 1, packages: ["numpy"] });
    runner.stop();
    // Workeren rakk å begynne på koden før den fikk vite det.
    const second = runner.run("print(2)");
    await Promise.resolve();
    post({ type: "started", id: 1 });
    writer.write("stdout", "gammel");
    post({ type: "started", id: 2 });
    writer.write("stdout", "ny");
    assert.deepEqual(shown, ["ny"]);
    runner.dispose();
    void first;
    void second;
  });
});

describe("opplesningen", () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => void vi.useRealTimers());

  it("leser starten av en lang linje, ikke slutten som om den var hele tallet", () => {
    const announcer = createAnnouncer(() => "summary");
    announcer.output(`-1${"0".repeat(399)}\n`);
    vi.runAllTimers();
    flush();
    const said = announcer.politeText();
    assert.match(said, /-10{398} …$/);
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
