// «Forhåndsvis PDF» (docs/besvarelse.md K10, U4, docs/design/system/components/Levering): sidene
// slik de leveres, og til venstre toppteksten, valget om CAS-loggen som vedlegg og hva som mangler
// svar. `DeliveryPrint` er kopien som skrives ut ved eksport, med de samme sidene.
import { createEffect, createSignal, For, onCleanup, Show } from "solid-js";
import { Portal } from "@solidjs/web";
import { setAnswersOpen } from "../../state/choices";
import {
  attachLog,
  deliveryApi,
  hideUnanswered,
  printing,
  setDeliveryMode,
} from "../../answers/delivery";
import { headerFailure, shownHeader, writeHeader } from "../../answers/header";
import type { DeliveryHeader, DeliveryView } from "../../generated/dto";
import { t, type Key } from "../../i18n";
import { leavingDocument } from "../../state/documentScope";
import { calmRevision, fail } from "../../state";
import { reasonText } from "../../backend/transport";
import DeliveryPages from "./DeliveryPages";

/** Lengste tekst i et felt i toppteksten (`MAX_HEADER_CHARS` i setika-doc). */
const MAX_HEADER = 100;

const FIELDS: [keyof DeliveryHeader, Key][] = [
  ["candidate", "delivery.candidate"],
  ["subject", "delivery.subject"],
  ["date", "delivery.date"],
];

export default function DeliveryPreview() {
  const [view, setView] = createSignal<DeliveryView>();
  let asked = 0;
  createEffect(calmRevision, () => {
    const mine = ++asked;
    deliveryApi.view().then(
      (next) => mine === asked && setView(next),
      (reason) => mine === asked && fail(reason),
    );
  });
  onCleanup(() => {
    asked++;
  });
  // A4 med 16 px luft på hver side. Behold lesbar størrelse i svært smale vinduer. Observatøren
  // lages her og ikke i ref-en: Solid 2 tillater ikke onCleanup i en ref-callback.
  const scale = new ResizeObserver(([entry]) => {
    const width = (210 * 96) / 25.4 + 32;
    (entry.target as HTMLElement).style.setProperty(
      "--page-scale",
      String(Math.max(0.75, Math.min(1, entry.contentRect.width / width))),
    );
  });
  onCleanup(() => scale.disconnect());

  /** Skriv et felt i toppteksten til visningen som står (ingenting før den er hentet). */
  const writeShown = (field: keyof DeliveryHeader, text: string) => {
    const shown = view();
    if (shown) writeHeader(shown.header, field, text);
  };
  const header = () => shownHeader(view()?.header ?? { candidate: "", subject: "", date: "" });
  const missing = () =>
    (view()?.tasks ?? [])
      .map((task) => ({
        name: task.name,
        letters: task.sections.filter((s) => s.missing).map((s) => `${s.letter})`),
      }))
      .filter((task) => task.letters.length);

  return (
    <div class="delivery-preview">
      <section class="delivery-side" aria-label={t("delivery.settings")}>
        <h2>{t("delivery.header")}</h2>
        <For each={FIELDS}>
          {([field, key]) => (
            <label>
              {t(key)}
              <input
                type="text"
                maxlength={MAX_HEADER}
                value={header()[field]}
                disabled={!view()}
                readonly={leavingDocument()}
                onInput={(event) => writeShown(field, event.currentTarget.value)}
              />
            </label>
          )}
        </For>
        <Show when={headerFailure()}>
          {(reason) => (
            <p class="delivery-error" role="alert">
              {reasonText(reason())}
            </p>
          )}
        </Show>
        <label class="check">
          <input
            type="checkbox"
            checked={view()?.casLogAttached ?? false}
            disabled={!view()}
            onChange={(event) => void attachLog(event.currentTarget.checked)}
          />
          {t("delivery.attachLog")}
        </label>
        <label class="check">
          <input
            type="checkbox"
            checked={view()?.unansweredHidden ?? false}
            disabled={!view()}
            onChange={(event) => void hideUnanswered(event.currentTarget.checked)}
          />
          {t("delivery.hideUnanswered")}
        </label>
        <p class="hint">
          {t("delivery.leftOut")}
          {view()?.unansweredHidden ? "" : ` ${t("delivery.unansweredNote")}`}
        </p>
        {/* ●/○ står bare på radene i Besvarelse-panelet (L1-C-05): knappen går dit. */}
        <button
          type="button"
          class="tekstknapp kant delivery-choose-rows"
          onClick={() => {
            setAnswersOpen(true);
            setDeliveryMode("work");
          }}
        >
          {t("delivery.chooseRows")}
        </button>
        <Show when={view()?.casLogAttached}>
          <p class="hint">{t("delivery.logAll")}</p>
        </Show>
        <Show when={missing().length}>
          <p class="hint delivery-missing">
            <For each={missing()}>
              {(task) => (
                <>
                  {t("delivery.missingIn", { name: task.name, letters: task.letters.join(", ") })}
                  <br />
                </>
              )}
            </For>
          </p>
        </Show>
      </section>
      <div
        class="delivery-scroll"
        aria-label={t("delivery.pages")}
        tabindex={0}
        ref={(el: HTMLDivElement) => scale.observe(el)}
      >
        <Show
          when={view()}
          fallback={
            <p class="hint" role="status">
              {t("delivery.loading")}
            </p>
          }
        >
          {(v) => <DeliveryPages view={v()} header={header} onFailed={fail} />}
        </Show>
      </div>
    </div>
  );
}

/** Kopien av sidene som skrives ut ved «Eksporter PDF …», utenfor appen (`delivery.css`). */
export function DeliveryPrint() {
  return (
    <Show when={printing()} keyed>
      {(job) => (
        <Portal>
          {/* Bare for utskriften: skjermlesere har sidene i forhåndsvisningen. */}
          <div class="delivery-print" aria-hidden="true">
            <DeliveryPages
              view={job.view}
              header={() => job.view.header}
              onReady={job.ready}
              onFailed={job.failed}
            />
          </div>
        </Portal>
      )}
    </Show>
  );
}
