// Utskriften på vei fra Python til siden: en ringbuffer i delt minne. Workeren skriver og sender én
// melding til siden har lest; det som skrives imens, kommer med i samme lesing. Er bufferet fullt,
// venter workeren, så et program som skriver uten stopp, aldri legger en kø foran siden. En buffer i
// workeren selv ville blitt hengende når programmet slutter å skrive (`print` før en lang løkke):
// Python kjører synkront, så ingen tidtaker kan tømme den.
//
// Teksten er UTF-8. Bytene 0xfd–0xff finnes ikke i UTF-8 og er merker: hvilken strøm som følger, og
// skillet foran hver annen melding (figur, input, ferdig), så rekkefølgen er den programmet hadde.
const HEADER_BYTES = 12;
const CAPACITY = 128 * 1024;
/** Størrelsen på det delte minnet. */
export const OUTBOX_BYTES = HEADER_BYTES + CAPACITY;

/** Plassene i hodet: neste byte som skrives, neste som leses, og om siden har en melding å lese. */
const HEAD = 0;
const TAIL = 1;
const TOLD = 2;

const STDOUT = 0xfd;
const STDERR = 0xfe;
const FENCE = 0xff;

export type Stream = "stdout" | "stderr";

const views = (memory: SharedArrayBuffer) => ({
  header: new Int32Array(memory, 0, 3),
  // Delt WebAssembly-minne (WKWebView) er i hele sider, altså større enn vi ba om.
  data: new Uint8Array(memory, HEADER_BYTES, CAPACITY),
});

/** Workerens side. `tell` sier til siden at det er noe å lese. */
export function createOutboxWriter(memory: SharedArrayBuffer, tell: () => void) {
  const { header, data } = views(memory);
  const encoder = new TextEncoder();
  let stream: Stream = "stdout";

  function put(bytes: Uint8Array) {
    let at = 0;
    while (at < bytes.length) {
      const head = Atomics.load(header, HEAD);
      const tail = Atomics.load(header, TAIL);
      // Én plass står tom, så fullt og tomt er ulike.
      const free = (tail - head - 1 + CAPACITY) % CAPACITY;
      if (free === 0) {
        Atomics.wait(header, TAIL, tail, 100);
        continue;
      }
      const part = bytes.subarray(at, at + Math.min(free, CAPACITY - head));
      data.set(part, head);
      Atomics.store(header, HEAD, (head + part.length) % CAPACITY);
      at += part.length;
      if (Atomics.exchange(header, TOLD, 1) === 0) tell();
    }
  }

  return {
    write(to: Stream, text: string) {
      if (to !== stream) put(Uint8Array.of(to === "stdout" ? STDOUT : STDERR));
      stream = to;
      put(encoder.encode(text));
    },
    /** Rett før en annen melding: det som skrives etterpå, leses ikke før meldingen er tatt imot. */
    fence: () => put(Uint8Array.of(FENCE)),
  };
}

/** Sidens side. */
export function createOutboxReader(memory: SharedArrayBuffer) {
  const { header, data } = views(memory);
  // Et tegn kan være delt mellom to lesinger.
  const decoders = { stdout: new TextDecoder(), stderr: new TextDecoder() };
  let stream: Stream = "stdout";

  /**
   * Gi `output` det som er skrevet, fram til neste skille. `past`: skillet hører til meldingen som
   * er kommet, og tas med.
   */
  return function read(output: (stream: Stream, text: string) => void, past = false) {
    // Før lesingen: skriver workeren etter dette, sier den fra på nytt.
    Atomics.store(header, TOLD, 0);
    const head = Atomics.load(header, HEAD);
    const tail = Atomics.load(header, TAIL);
    const bytes = new Uint8Array((head - tail + CAPACITY) % CAPACITY);
    const first = data.subarray(tail, Math.min(tail + bytes.length, CAPACITY));
    bytes.set(first);
    bytes.set(data.subarray(0, bytes.length - first.length), first.length);

    let from = 0;
    let at = 0;
    const send = () => {
      const text = decoders[stream].decode(bytes.subarray(from, at), { stream: true });
      if (text) output(stream, text);
    };
    for (; at < bytes.length; at++) {
      const byte = bytes[at];
      if (byte < STDOUT) continue;
      send();
      from = at + 1;
      if (byte === FENCE) break;
      stream = byte === STDOUT ? "stdout" : "stderr";
    }
    if (at === bytes.length) send();
    else if (past) at++;
    Atomics.store(header, TAIL, (tail + at) % CAPACITY);
    Atomics.notify(header, TAIL);
  };
}

export type OutboxWriter = ReturnType<typeof createOutboxWriter>;
export type OutboxReader = ReturnType<typeof createOutboxReader>;
