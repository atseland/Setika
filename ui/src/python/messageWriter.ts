// Utskriften fra workeren uten delt minne (siden er ikke cross-origin-isolert, som i en TAO uten COEP):
// hver skriving er en melding, og workeren kan ikke vente på siden. Et program som skriver uten stopp,
// ville fylt køen til siden låste seg, så da samles teksten, og bare det siste av den sendes. Vanlige
// programmer merker det ikke. Med delt minne brukes `outbox.ts`.
import type { Stream } from "./outbox";
import { createTail, MAX_CHARS } from "./tail";

/** Så mange meldinger i sekundet sendes med en gang uten delt minne, og så ofte sendes resten. */
const FREE_PER_SECOND = 1000;
const HELD_MS = 50;

export function createMessageWriter(
  send: (stream: Stream, text: string) => void,
  now = () => performance.now(),
) {
  const held = createTail(MAX_CHARS);
  let stream: Stream = "stdout";
  let second = 0;
  let sent = 0;
  let last = 0;

  /** Send det som er samlet. Kalles også rett før en annen melding. */
  function flush() {
    const { text } = held.read();
    if (!text) return;
    held.clear();
    sent += 1;
    last = now();
    send(stream, text);
  }

  return {
    write(to: Stream, text: string) {
      if (to !== stream) flush();
      stream = to;
      held.add(text);
      const at = now();
      if (at - second >= 1000) {
        second = at;
        sent = 0;
      }
      if (sent < FREE_PER_SECOND || at - last >= HELD_MS) flush();
    },
    flush,
  };
}
