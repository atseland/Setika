import { createSignal, For, Show } from "solid-js";
import {
  orphanDiscard,
  orphanDismiss,
  orphanDownload,
  orphanRestore,
} from "../../backend/transport";
import { documentDirty, fileCommand } from "../../document/files";
import { language } from "../../state/choices";
import { t } from "../../i18n";
import { examRules } from "../../state/exam";
import { orphans } from "../../state/recovery";
import Dialog from "../common/Dialog";

const size = (bytes: number) =>
  bytes < 1024 * 1024
    ? `${Math.max(1, Math.round(bytes / 1024))} kB`
    : `${(bytes / (1024 * 1024)).toFixed(1)} MB`;

/**
 * Webappen: en fane krasjet, og kopiene i nettleseren tilbys (E39). Eleven kan gjenopprette en, laste
 * den ned, forkaste den for godt, åpne en annen fil eller si «ikke nå»; kopiene beholdes til de er
 * forkastet. Gjenopprettingen erstatter det tomme dokumentet denne fanen startet med.
 */
export default function TabRecoveryDialog() {
  /** Kopien eleven er i ferd med å forkaste: forkastingen kan ikke angres, så den må bekreftes. */
  const [discarding, setDiscarding] = createSignal<string>();
  const [downloaded, setDownloaded] = createSignal<string>();
  /** Knappen som byttes ut, forsvinner med fokus; det nye valget får fokus (WCAG 2.4.3). `autofocus`
   * virker bare når dialogen åpnes. */
  let kept: string | undefined;
  let later: HTMLButtonElement | undefined;
  const focusNow = (el: HTMLElement) => queueMicrotask(() => el.focus());
  const when = (time: number) => new Date(time).toLocaleString(language());
  return (
    <Show when={orphans().copies.length > 0}>
      <Dialog title={t("web.recover.title")} onCancel={() => orphanDismiss()}>
        <p>{t("web.recover.text")}</p>
        <Show when={documentDirty()}>
          <p>{t("web.recover.busy")}</p>
        </Show>
        <Show when={orphans().removed > 0}>
          <p>{t("web.keep.removed", { n: orphans().removed })}</p>
        </Show>
        <p role="status">
          <Show when={downloaded()}>{(name) => t("web.recover.downloaded", { name: name() })}</Show>
        </p>
        <ul class="kopier">
          <For each={orphans().copies}>
            {(copy) => (
              <li>
                <div>
                  <strong>{copy.title || t("web.recover.untitled")}</strong>
                  <div class="dialog-subtitle">
                    {t("web.recover.saved", { time: when(copy.savedAt), size: size(copy.bytes) })}
                    <Show when={copy.unreadable}> {t("web.recover.unreadable")}</Show>
                  </div>
                </div>
                <div class="actions">
                  <Show
                    when={discarding() === copy.key}
                    fallback={
                      <>
                        <button
                          type="button"
                          class="leading"
                          ref={(el) => {
                            if (kept !== copy.key) return;
                            kept = undefined;
                            focusNow(el);
                          }}
                          onClick={() => setDiscarding(copy.key)}
                        >
                          {t("web.recover.discard")}
                        </button>
                        <button
                          type="button"
                          onClick={() => setDownloaded(orphanDownload(copy.key))}
                        >
                          {t("web.recover.download")}
                        </button>
                        <Show when={!copy.unreadable && !documentDirty()}>
                          <button
                            type="button"
                            class="tekstknapp primar"
                            autofocus
                            onClick={() => void orphanRestore(copy.key)}
                          >
                            {t("web.recover.restore")}
                          </button>
                        </Show>
                      </>
                    }
                  >
                    {/* «Behold» får fokus, ikke «Forkast»: et gjentatt Enter fra «Forkast …» skal ikke
                        forkaste for godt (review F1). */}
                    <button
                      type="button"
                      class="leading"
                      ref={focusNow}
                      onClick={() => {
                        kept = copy.key;
                        setDiscarding(undefined);
                      }}
                    >
                      {t("web.recover.keep")}
                    </button>
                    <button
                      type="button"
                      class="tekstknapp primar"
                      onClick={() => {
                        setDiscarding(undefined);
                        orphanDiscard(copy.key);
                        // Står dialogen med andre kopier, flyttes fokus til «Ikke nå»; ellers gir
                        // dialogen det tilbake selv.
                        queueMicrotask(() => later?.isConnected && later.focus());
                      }}
                    >
                      {t("web.recover.discardForGood")}
                    </button>
                  </Show>
                </div>
              </li>
            )}
          </For>
        </ul>
        <div class="actions">
          <button ref={later} type="button" class="leading" onClick={() => orphanDismiss()}>
            {t("web.recover.later")}
          </button>
          {/* Eksamensprofilen stenger filer som leses (KR1). */}
          <Show when={examRules().readFiles}>
            <button
              type="button"
              onClick={() => {
                orphanDismiss();
                fileCommand("open");
              }}
            >
              {t("web.recover.open")}
            </button>
          </Show>
        </div>
      </Dialog>
    </Show>
  );
}
