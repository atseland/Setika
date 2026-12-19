// Toppteksten i besvarelsen (K11, U4) som er skrevet, men ikke bekreftet av motoren. Tidtaker,
// sending og avvisning ligger i `draft.ts`, som svarene (`answers.ts`) bruker; her ligger bare
// toppteksten som ett utkast. Selve leveringen (visning, PDF, eksport) ligger i `delivery.ts`.
import { createSignal } from "solid-js";
import { createDraft } from "./draft";
import {
  leavingDocument,
  onNewDocument,
  onPendingEdits,
  onUnsentEdits,
} from "../state/documentScope";
import type { DeliveryHeader } from "../generated/dto";
import { checkBeforeClosing } from "../python/store";
import { refresh } from "../state";
import { call } from "../backend/transport";
import { examLocked, refreshExam } from "../state/exam";

/** Toppteksten som er skrevet, men ikke bekreftet av motoren (speilet fra `pending`). */
const [draft, setDraft] = createSignal<DeliveryHeader>();
/**
 * Den motoren sist bekreftet. Visningen (`saved`) kan ennå være eldre, så et nytt utkast bygger på
 * denne; ellers kunne et felt som nettopp ble sendt, blitt skrevet tilbake til det gamle.
 */
const [confirmed, setConfirmed] = createSignal<DeliveryHeader>();
/** Motoren avviste sist (f.eks. for langt); utkastet står til eleven endrer det. */
const [failure, setFailure] = createSignal<unknown>();
export { failure as headerFailure };
/** Tidtaker, sending og avvisning av toppteksten; samme maskineri som svarene (`draft.ts`). */
const pending = createDraft<DeliveryHeader>({
  send: (header) => call("delivery_set_header", header),
  confirmed: setConfirmed,
  changed: () => {
    setDraft(pending.value);
    setFailure(pending.failure);
  },
  settled: () => {
    void refresh();
    // Toppfeltet for eksamensvakten viser kandidatnummeret fra dokumentet (R5).
    if (examLocked()) void refreshExam();
  },
});

/** Toppteksten som vises: utkastet, ellers den motoren sist bekreftet, ellers den fra visningen. */
export const shownHeader = (saved: DeliveryHeader): DeliveryHeader =>
  draft() ?? confirmed() ?? saved;

/**
 * Eleven har skrevet i et felt i toppteksten; `saved` er den visningen sist ga. Under et bytte av
 * oppgave eller dokument stenges feltene (`leavingDocument`), og det som likevel kommer, tas ikke imot.
 */
export function writeHeader(
  saved: DeliveryHeader,
  field: keyof DeliveryHeader,
  text: string,
): boolean {
  if (leavingDocument()) return false;
  checkBeforeClosing();
  pending.write({ ...shownHeader(saved), [field]: text });
  return true;
}

/** Send toppteksten nå og vent til motoren har den. Feiler når den avvises; da står den igjen. */
const flushHeader = (): Promise<void> => pending.flush();

// Lagring, åpning, oppgavebytte, eksport og lukking venter på toppteksten; et nytt dokument starter
// uten utkast.
onPendingEdits(flushHeader);
// Webappen spør før siden lukkes mens et utkast venter på tidtakeren eller er avvist (R2-WEB L1-G-2).
onUnsentEdits(() => pending.value !== undefined);
onNewDocument(() => {
  pending.discard();
  setConfirmed(undefined);
});
