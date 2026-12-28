import { setGraphTarget, graphTarget } from "../../toolbox/workTools";
// Inntastingen nederst i CAS-flaten: den neste raden, som ennå ikke er lagret, med «Neste steg»,
// feilen for det som er skrevet og knappen «Start deloppgave ▾» med bokstavlista (Alt+D, D347).
import { Show, untrack } from "solid-js";
import { t } from "../../i18n";
import { subtasks } from "../../state";
import Komponist from "../math/Komponist";
import LetterList from "../common/LetterList";
import { ariaBool } from "../../shared/aria";
import { nextLetter } from "../common/letters";
import InputError from "../math/InputError";
import CasComposerHelpers from "./CasComposerHelpers";
import { cancelCalculation } from "../../backend/transport";
import { slowRequests, NEW_SUBTASK_SHORTCUT, type CasCtx } from "./CasController";
import { Glyph } from "../common/Icon";

export default function CasComposer(props: { ctx: CasCtx }) {
  // oxlint-disable-next-line solid/reactivity -- `ctx` er samme objekt så lenge CAS-panelet lever
  const ctx = props.ctx;
  let chip: HTMLButtonElement | undefined;
  // «I bruk» i CAS er merkene i CAS 2D og 3D sammen (C1), ikke Python eller regnearket.
  const used = () => subtasks().cas;
  const {
    composer,
    composerFailure,
    text,
    setDraft,
    run,
    enterMode,
    keys,
    setActive,
    current,
    show,
  } = ctx;
  return (
    <>
      <Show when={ctx.subtaskList()}>
        {(open) => {
          // Fast så lenge lista er åpen; brukt også etter at den er lukket.
          const fromChip = untrack(open).fromChip;
          return (
            <LetterList
              // Knappen er byttet med «Avbryt» mens en utregning er treg; da står lista ved feltet.
              anchor={
                chip?.isConnected ? chip : (document.getElementById("cas-ny") ?? document.body)
              }
              align="end"
              label={t("cas.subtaskList")}
              used={used()}
              preferred={nextLetter(used())}
              // Knappen får fokus tilbake når den hadde det; ellers raden med en gang, så tastene
              // etter valget havner i feltet, og igjen når merket står i loggen (`newSubtask`).
              restoreFocus={() => {
                if (fromChip) chip?.focus();
                else ctx.focusRow(ctx.current(), true);
              }}
              onPick={(letter) => ctx.newSubtask(letter, !fromChip)}
              onClose={() => ctx.setSubtaskList(undefined)}
            />
          );
        }}
      </Show>
      <Komponist
        label={t("cas.label", { row: composer() })}
        id="cas-ny"
        name={t("cas.input", { row: composer() })}
        placeholder={t("cas.placeholder")}
        value={text(composer())}
        typed={ctx.typedAt(composer)}
        beforeTyping={() => ctx.beforeTyping(composer())}
        onInput={(value, row) => setDraft(row, value)}
        onUnreadable={(error, latex, row) => ctx.setUnreadable(row, error, latex)}
        onSubmit={() => run(composer(), enterMode(composer()), true)}
        send={t("cas.send")}
        onKeyDown={(event) => keys(event, composer())}
        onFocus={() => {
          setGraphTarget(undefined);
          // Ingen fast rad: feltet nederst står under radene, også når de kommer etter at feltet
          // fikk fokus (oppstarten, #101). Med rad 1 ble den første lagrede raden redigert.
          setActive(undefined);
        }}
        invalid={composerFailure() !== undefined}
        describedBy={composerFailure() ? `cas-error-${composer()}` : "cas-keys"}
        rowNumber={composer()}
        aside={
          <Show
            when={slowRequests()[0]}
            fallback={
              <button
                ref={chip}
                type="button"
                class="tekstknapp kant chip cas-new-subtask"
                aria-haspopup="menu"
                aria-expanded={ariaBool(ctx.subtaskList() !== undefined)}
                aria-keyshortcuts={NEW_SUBTASK_SHORTCUT}
                title={t("cas.startSubtaskKey")}
                // Fokus blir i feltet ved klikk, så lista gir det tilbake dit.
                onPointerDown={(e) => e.preventDefault()}
                onMouseDown={(e) => e.preventDefault()}
                onClick={() =>
                  ctx.setSubtaskList(
                    ctx.subtaskList() ? undefined : { fromChip: document.activeElement === chip },
                  )
                }
              >
                {t("cas.startSubtask")}
                <Glyph small d="m6 9 6 6 6-6" />
                <kbd aria-hidden="true">{NEW_SUBTASK_SHORTCUT}</kbd>
              </button>
            }
          >
            {(id) => (
              <button
                type="button"
                class="tekstknapp kant chip"
                onClick={() => void cancelCalculation(id())}
              >
                {t("common.cancel")}
              </button>
            )}
          </Show>
        }
      >
        <Show
          when={
            graphTarget() === undefined &&
            current() === composer() &&
            text(composer()).trim() !== ""
          }
        >
          <CasComposerHelpers ctx={props.ctx} row={composer()} />
        </Show>
        <Show when={composerFailure()}>
          {(e) => (
            <InputError
              error={e()}
              id={`cas-error-${composer()}`}
              onCorrect={(source) => ctx.rewrite(composer(), source)}
              onCreateSliders={() => void show(composer(), true, true)}
            />
          )}
        </Show>
      </Komponist>
    </>
  );
}
