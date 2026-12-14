// Ett utkast som ikke er bekreftet av motoren: det som eleven har skrevet, en tidtaker som sender det
// litt etter siste tastetrykk, og feilen når motoren avviser det. Brukes av svarene (`answers.ts`,
// ett utkast per felt) og toppteksten (`delivery.ts`, ett utkast). Rammeverksfri: eieren speiler
// tilstanden inn i signaler gjennom `onChange`.
//
// Å miste det eleven skrev, er den verste feilen her. Utkastet står derfor til motoren har bekreftet
// nøyaktig denne verdien: en avvisning lar det stå, og skrives det videre under en sending, sendes
// den nye verdien for seg etterpå.

/** Hvor lenge feltet venter etter siste tastetrykk før utkastet sendes. */
export const SEND_MS = 400;

export interface DraftOptions<T> {
  /** Send verdien til motoren. Avvises den, står utkastet igjen. */
  send: (value: T) => Promise<unknown>;
  /** Verdien er bekreftet (før utkastet fjernes, hvis ingenting nyere er skrevet). */
  confirmed?: (value: T) => void;
  /** Utkast, feil eller tidtaker er endret; eieren leser `value` og `failure` på nytt. */
  changed?: () => void;
  /** Sendingen er ferdig og bekreftet, og utkastet er fjernet hvis det ikke var nyere. */
  settled?: () => void;
}

export interface Draft<T> {
  /** Det som er skrevet og ikke bekreftet. */
  readonly value: T | undefined;
  /** Motoren avviste sist; utkastet står til det endres. */
  readonly failure: unknown;
  /** Tidtakeren venter på å sende. */
  readonly scheduled: boolean;
  /** Eleven har skrevet `value`; sendes etter `SEND_MS`. Fjerner en gammel feil. */
  write: (value: T) => void;
  /** Send nå og vent til motoren har det. Feiler med motorens svar når det avvises. */
  flush: () => Promise<void>;
  /** Kast utkastet og avbryt tidtakeren (nytt dokument, eller flyttet til et annet felt). */
  discard: () => void;
}

export function createDraft<T>(options: DraftOptions<T>): Draft<T> {
  let value: T | undefined;
  let failure: unknown;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let sending: Promise<void> | undefined;
  const changed = () => options.changed?.();

  const cancel = () => {
    clearTimeout(timer);
    timer = undefined;
  };

  async function flush(): Promise<void> {
    cancel();
    // Én sending om gangen; skrev eleven videre mens den pågikk, sendes det nye etterpå.
    if (sending) await sending.catch(() => undefined);
    // Kastet (`discard`) mens vi ventet: ingenting å sende.
    if (value === undefined) return;
    const sent = value;
    const attempt = options.send(sent).then(() => undefined);
    sending = attempt;
    try {
      await attempt;
    } catch (reason) {
      if (value === sent) failure = reason;
      changed();
      throw reason;
    } finally {
      sending = undefined;
    }
    options.confirmed?.(sent);
    // Skrev eleven videre underveis, står det nyere utkastet og sendes for seg.
    if (value === sent && timer === undefined) value = undefined;
    changed();
    options.settled?.();
  }

  return {
    get value() {
      return value;
    },
    get failure() {
      return failure;
    },
    get scheduled() {
      return timer !== undefined;
    },
    write(next) {
      value = next;
      failure = undefined;
      cancel();
      timer = setTimeout(() => void flush().catch(() => undefined), SEND_MS);
      changed();
    },
    flush,
    discard() {
      cancel();
      value = undefined;
      failure = undefined;
      changed();
    },
  };
}
