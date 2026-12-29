// Utskriften fra workeren uten delt minne (siden er ikke cross-origin-isolert, som i en TAO uten COEP):
// hver skriving er en melding, og workeren kan ikke vente på siden. Et program som skriver uten stopp,
// ville fylt køen til siden låste seg, så da samles teksten, og bare det siste av den sendes. Vanlige
// programmer merker det ikke. Med delt minne brukes `outbox.ts`.
import type { Stream } from "./outbox";
import { MAX_CHARS } from "./tail";

/**
 * Så mange meldinger i sekundet sendes med en gang, og så ofte sendes resten. Workeren kan ikke tømme
 * det den holder før programmet skriver igjen eller er ferdig, så grensen er så høy som siden tåler.
 */
const FREE_PER_SECOND = 20_000;
const HELD_MS = 50;

export function createMessageWriter(
  send: (stream: Stream, text: string) => void,
  now = () => performance.now(),
) {
  let held = "";
  let stream: Stream = "stdout";
  let second = 0;
  let sent = 0;
  let last = 0;

  /** Bare det siste av teksten, men ett tegn over grensen, så siden ser at noe er borte. */
  function trim(limit: number) {
    if (held.length > limit) held = held.slice(-MAX_CHARS - 1);
  }

  /** Send det som er samlet. Kalles også rett før en annen melding. */
  function flush() {
    if (!held) return;
    trim(MAX_CHARS + 1);
    const text = held;
    held = "";
    sent += 1;
    last = now();
    send(stream, text);
  }

  return {
    write(to: Stream, text: string) {
      if (to !== stream) flush();
      stream = to;
      held += text;
      trim(2 * MAX_CHARS);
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
