// Skjermleserkanalen. Det synlige resultatfeltet er ikke en live region, fordi et program som skriver
// mye ellers ville oversvømmet skjermleseren. I stedet samles utskriften og leses i porsjoner, og
// lange porsjoner oppsummeres. Tallene er utgangspunkt og bør prøves med NVDA, JAWS og VoiceOver.
import { createSignal } from "solid-js";
import { t } from "../i18n";
import { createTail } from "./tail";

/** Hvor mye av utskriften som leses: alt, sammendrag (standard) eller bare tilstander. */
export type Verbosity = "all" | "summary" | "status";

/** Porsjonen leses når utskriften har stått stille så lenge … */
const QUIET_MS = 400;
/** … men aldri sjeldnere enn dette mens programmet skriver. */
const MAX_WAIT_MS = 2000;
/** Lengre porsjoner enn dette oppsummeres. */
const MAX_LINES = 5;
const MAX_CHARS = 400;
/** Mest tekst som leses, også med «alt». Er det mer, oppsummeres porsjonen. */
const MAX_SPOKEN = 20_000;

export function createAnnouncer(verbosity: () => Verbosity) {
  const [polite, setPolite] = createSignal("");
  const [alert, setAlert] = createSignal("");
  const pending = createTail(MAX_SPOKEN);
  /** Linjeskift i porsjonen, også i det som ikke er holdt. */
  let breaks = 0;
  let quiet: ReturnType<typeof setTimeout> | undefined;
  let deadline: ReturnType<typeof setTimeout> | undefined;

  /** Sett teksten på nytt selv om den er lik forrige gang, så den leses igjen. */
  function speak(set: (text: string) => void, text: string) {
    set("");
    setTimeout(() => set(text), 30);
  }

  function flushOutput() {
    clearTimeout(quiet);
    clearTimeout(deadline);
    quiet = deadline = undefined;
    const { text: held, cut } = pending.read();
    const text = held.replace(/\s+$/, "");
    // De tomme linjene på slutten regnes ikke med.
    const count = breaks + 1 - (held.slice(text.length).match(/\n/g) ?? []).length;
    pending.clear();
    breaks = 0;
    if (!text) return;
    const summarise =
      cut || (verbosity() === "summary" && (count > MAX_LINES || text.length > MAX_CHARS));
    speak(
      setPolite,
      summarise ? t("python.say.lines", { count, last: lastLine(text, cut) }) : text,
    );
  }

  /** Den siste linjen, fra starten: slutten av et langt tall ser ut som et annet tall. */
  function lastLine(text: string, cut: boolean) {
    const from = text.lastIndexOf("\n") + 1;
    const line = text.slice(from);
    const start = cut && from === 0 ? "… " : "";
    return start + (line.length > MAX_CHARS ? `${line.slice(0, MAX_CHARS)} …` : line);
  }

  return {
    /** Teksten i den høflige regionen. */
    politeText: polite,
    /** Teksten i varselregionen (role="alert"). */
    alertText: alert,
    /** Utskrift fra programmet. */
    output(text: string) {
      if (verbosity() === "status") return;
      pending.add(text);
      breaks += (text.match(/\n/g) ?? []).length;
      clearTimeout(quiet);
      quiet = setTimeout(flushOutput, QUIET_MS);
      deadline ??= setTimeout(flushOutput, MAX_WAIT_MS);
    },
    /** En tilstand, for eksempel «Ferdig». Les først det som venter av utskrift. */
    say(text: string) {
      flushOutput();
      setTimeout(() => speak(setPolite, text), 60);
    },
    /** En feil: leses med en gang. */
    alert(text: string) {
      flushOutput();
      speak(setAlert, text);
    },
    reset() {
      clearTimeout(quiet);
      clearTimeout(deadline);
      quiet = deadline = undefined;
      pending.clear();
      breaks = 0;
      setAlert("");
    },
  };
}

export type Announcer = ReturnType<typeof createAnnouncer>;
