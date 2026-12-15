// Besvarelsen som panel til høyre for arbeidsområdet (docs/besvarelse.md U2, beskrevet i
// docs/design/system/components/Besvarelse): den valgte oppgaven med én seksjon per deloppgave, ●/○ per rad,
// figuren med «Juster», svarfeltet og «Svar uten deloppgave». Motoren regner ut alt
// (`answer_view`); panelet viser det og sender elevens valg.
import { createEffect, createSignal, For, onCleanup, Show } from "solid-js";
import {
  answerApi,
  confirmationCount,
  confirmedOr,
  deleteAnswer,
  draftOf,
  failureOf,
  FIGURE_H,
  FIGURE_W,
  include,
  outdated,
  viewArrived,
  writeAnswer,
} from "../../answers/answers";
import type {
  AnswerRow,
  AnswerSection,
  AnswerView,
  Bounds,
  DeliveryImage,
  DeliveryPython,
} from "../../generated/dto";
import { pythonImageUrl } from "../../answers/pythonImages";
import { t } from "../../i18n";
import { rowLines } from "../../cas/lists";
import { rowSliderValues } from "../../cas/sliderText";
import { svgUrl } from "../../canvas/canvas";
import { leavingDocument } from "../../state/documentScope";
import { answerPicture } from "../../space/snapshot";
import { orbit } from "../../space/orbit";
import { calmRevision, fail, refresh, taskList } from "../../state";
import { inform } from "../../state/toast";
import { EngineFailure, reasonText } from "../../backend/transport";
import RenameSubtask from "../sheet/RenameSubtask";
import AdjustFigure from "../view/AdjustFigure";
import { deliveryMode } from "../../answers/delivery";
import Formula from "../common/Formula";
import ResultLines from "../cas/ResultLines";
import { ariaBool } from "../../shared/aria";
import "../../styles/answers.css";

const label = (letter: string | null) => (letter ? `${letter})` : "");

export default function AnswerPanel() {
  const [view, setView] = createSignal<AnswerView>();
  let asked = 0;
  // Hentes på nytt når innholdet er endret (ikke for hvert steg i en dra-bevegelse).
  createEffect(calmRevision, () => {
    const mine = ++asked;
    const before = confirmationCount();
    answerApi.view().then(
      (next) => {
        if (mine !== asked) return;
        // Et svar ble bekreftet mens hentingen pågikk; den kan ha den gamle teksten.
        if (before !== confirmationCount()) return void refresh();
        viewArrived();
        setView(next);
      },
      (reason) => mine === asked && !outdated(reason) && fail(reason),
    );
  });
  onCleanup(() => {
    asked++;
  });

  const status = () => {
    const missing = view()?.missing ?? [];
    return missing.length
      ? t("answers.missing", { letters: missing.map((l) => `${l})`).join(", ") })
      : t("answers.allAnswered");
  };
  const empty = () => {
    const v = view();
    return v !== undefined && v.sections.length === 0 && v.orphans.length === 0;
  };

  return (
    <section class="answer-panel" aria-label={t("answers.title")} inert={deliveryMode() === "pdf"}>
      <header class="answer-head">
        <h2>{t("answers.title")}</h2>
        <Show when={view()?.sections.some((s) => s.letter)}>
          <span class={["answer-status", { ok: (view()?.missing.length ?? 0) === 0 }]}>
            {status()}
          </span>
        </Show>
      </header>
      <div class="answer-doc">
        <fieldset class="answer-attachments" disabled={!view() || leavingDocument()}>
          <legend>{t("answers.attachments")}</legend>
          <label>
            <input
              type="checkbox"
              checked={view()?.attachSheet ?? false}
              onChange={(e) => void answerApi.attach("sheet", e.currentTarget.checked)}
            />
            {t("answers.sheet")}
          </label>
          <label>
            <input
              type="checkbox"
              checked={view()?.attachPython ?? false}
              onChange={(e) => void answerApi.attach("python", e.currentTarget.checked)}
            />
            {t("answers.python")}
          </label>
        </fieldset>
        <PythonAnswer letter={null} programs={view()?.python ?? []} />
        <Show when={empty() && !view()?.attachSheet && !view()?.attachPython}>
          <p class="hint">{t("answers.none")}</p>
        </Show>
        {/* Etter plass, ikke etter objekt: hver henting gir nye objekter, og svarfeltet eleven
            skriver i (og figuren) skal stå, ikke bygges på nytt. */}
        <For keyed={false} each={view()?.sections ?? []}>
          {(section) => <Section section={section()} python={view()?.python ?? []} />}
        </For>
        <For each={view()?.orphans ?? []}>
          {(orphan) => (
            <div class="answer-orphan" role="note">
              <b>{t("answers.orphan", { letter: orphan.letter })}</b>: «{orphan.text}»{" "}
              {t("answers.orphanText", { letter: orphan.letter })}{" "}
              <button
                type="button"
                class="chip"
                onClick={() => void removeOrphan(orphan.letter, orphan.text)}
              >
                {t("answers.delete")}
              </button>
            </div>
          )}
        </For>
      </div>
    </section>
  );
}

/**
 * Slett et svar uten merke; beskjeden etterpå kan skrive det tilbake. Tilbudet trekkes når noe nytt
 * er skrevet for bokstaven, så angringen ikke skriver over det.
 */
async function removeOrphan(letter: string, text: string) {
  const unchanged = await deleteAnswer(letter, text);
  if (!unchanged) return;
  inform(() => t("answers.deleted", { letter }), "info", {
    action: {
      label: () => t("answers.undo"),
      run: () => {
        if (unchanged()) void writeAnswer(letter, text);
      },
    },
    valid: unchanged,
  });
}

function Section(props: { section: AnswerSection; python: DeliveryPython[] }) {
  const letter = () => props.section.letter;
  return (
    <div class="answer-section" data-letter={letter() ?? ""}>
      <Show when={letter()}>
        {(shown) => (
          <h3>
            {label(shown())}
            <RenameSubtask letter={shown()} />
            <Show when={props.section.missing && !draftOf(shown())?.trim()}>
              <span class="answer-missing">{t("answers.missingOne")}</span>
            </Show>
          </h3>
        )}
      </Show>
      <div class="answer-work">
        <div class="answer-rows">
          {/* Etter plass (flate og radnummer; radene har ingen annen fast id): ●/○ som trykkes,
              står, så fokus blir på knappen. */}
          <For keyed={false} each={props.section.rows}>
            {(row) => <Row row={row()} />}
          </For>
        </div>
        <Show when={props.section.figure}>
          <FigureBox letter={letter()} />
        </Show>
      </div>
      <Show when={props.section.spaceFigure}>
        <AnswerSpace letter={letter()} />
      </Show>
      {/* Programmet uten deloppgave står øverst i panelet, ikke her. */}
      <Show when={letter()}>
        <PythonAnswer letter={letter()} programs={props.python} />
      </Show>
      {/* Ett felt per bokstav: får seksjonen en annen bokstav, er det et annet felt. */}
      <Show when={letter()} keyed>
        {(l) => <AnswerField letter={l} saved={props.section.answer ?? ""} />}
      </Show>
    </div>
  );
}

/** Koden og utskriften fra siste kjøring, slik PDF-en viser dem (samme modell fra Rust). */
function PythonAnswer(props: { letter: string | null; programs: DeliveryPython[] }) {
  const program = () => props.programs.find((p) => p.letter === props.letter);
  return (
    <Show when={program()}>
      {(p) => (
        <div class="answer-python" data-letter={props.letter ?? ""}>
          <h4>{t("answers.python")}</h4>
          <pre class="answer-code">{p().code}</pre>
          <Show when={p().output}>
            {(out) => (
              <>
                <h4>{t("delivery.output")}</h4>
                <Show when={p().outdated}>
                  <p class="hint answer-python-outdated" role="note">
                    {t("delivery.outputOutdated")}
                  </p>
                </Show>
                <Show when={out().head.length > 0}>
                  <pre class="answer-code answer-output">{out().head.join("\n")}</pre>
                </Show>
                <Show when={out().omitted > 0}>
                  <pre class="answer-code answer-omitted">
                    {t("delivery.outputOmitted", { n: out().omitted })}
                  </pre>
                </Show>
                <Show when={out().tail.length > 0}>
                  <pre class="answer-code answer-output">{out().tail.join("\n")}</pre>
                </Show>
                <For each={p().images}>
                  {(image) => <PythonImage letter={props.letter} image={image} />}
                </For>
              </>
            )}
          </Show>
        </div>
      )}
    </Show>
  );
}

/** En figur eller turtle-tegning fra siste kjøring. Bildet hentes fra Rust med avtrykket; er det
 * byttet ut av en nyere kjøring, kommer listen på nytt og viser det nye. */
function PythonImage(props: { letter: string | null; image: DeliveryImage }) {
  const [url, setUrl] = createSignal<string>();
  const [broken, setBroken] = createSignal(false);
  let version = 0;
  onCleanup(() => version++);
  createEffect(
    () => ({ id: props.image.id, letter: props.letter, source: taskList().active }),
    ({ id, letter, source }) => {
      const mine = ++version;
      setUrl(undefined);
      setBroken(false);
      void pythonImageUrl(source, letter, id).then(
        (found) => {
          if (mine === version) setUrl(found);
        },
        (reason) => {
          if (mine === version && !outdated(reason) && !gone(reason)) fail(reason);
        },
      );
    },
  );
  return (
    <Show
      when={!broken() && url()}
      fallback={
        <Show when={broken()}>
          <p class="answer-python-outdated">
            {props.image.alt} ({t("delivery.imageBroken")})
          </p>
        </Show>
      }
    >
      {(src) => (
        <img
          class="answer-python-image"
          src={src()}
          alt={props.image.alt}
          width={props.image.width}
          height={props.image.height}
          onError={() => setBroken(true)}
        />
      )}
    </Show>
  );
}

/** Bildet er byttet ut av en nyere kjøring; en ny liste er på vei. */
const gone = (reason: unknown) =>
  reason instanceof EngineFailure && reason.error.code === "python.imageGone";

function AnswerSpace(props: { letter: string | null }) {
  const [picture, setPicture] = createSignal<string>();
  let version = 0;
  onCleanup(() => version++);
  createEffect(
    () => ({
      letter: props.letter,
      source: taskList().active,
      camera: orbit(),
      revision: calmRevision(),
    }),
    ({ letter, source, camera }) => {
      const mine = ++version;
      const timer = setTimeout(() => {
        void answerPicture(source, letter, camera).then(
          (url) => {
            if (mine === version) setPicture(url);
          },
          (reason) => {
            if (mine === version && !outdated(reason)) {
              setPicture(undefined);
              fail(reason);
            }
          },
        );
      }, 120);
      return () => clearTimeout(timer);
    },
  );
  return (
    <Show when={picture()}>
      {(url) => (
        <img
          class="answer-space"
          src={url()}
          alt={t("answers.spaceImage", { letter: label(props.letter) })}
        />
      )}
    </Show>
  );
}

function Row(props: { row: AnswerRow }) {
  const row = () => props.row.row;
  const latex = () => row().inputDisplay ?? row().inputViewLatex;
  const failed = () => row().status === "error";
  return (
    <div class={["answer-row", { off: !props.row.included }]}>
      <span class="answer-nr">
        ({row().row})
        <Show when={props.row.surface === "space"}>
          <span class="tag3d">{t("answers.space")}</span>
        </Show>
      </span>
      <span class="answer-math">
        <Show when={latex()} fallback={<span>{row().input}</span>}>
          <Formula latex={latex()} text={row().input} />
        </Show>
        <Show when={failed()}>
          <span class="answer-out answer-failed">{t("answers.rowError")}</span>
        </Show>
        <Show when={!failed() && row().result.length > 0}>
          <span class="answer-out mat">
            <ResultLines lines={rowLines(row())} />
          </span>
        </Show>
        {/* Verdiene glidene raden eier har nå; svaret over står symbolsk. */}
        <Show when={rowSliderValues(row())}>
          {(values) => <span class="answer-out">{values()}</span>}
        </Show>
      </span>
      <button
        type="button"
        class="answer-toggle"
        aria-pressed={ariaBool(props.row.included)}
        aria-label={t(props.row.included ? "answers.exclude" : "answers.include", {
          row: row().row,
        })}
        title={t(props.row.included ? "answers.exclude" : "answers.include", { row: row().row })}
        onClick={() => void include(props.row.surface, row().row, row().input, !props.row.included)}
      >
        {props.row.included ? "●" : "○"}
      </button>
    </div>
  );
}

function AnswerField(props: { letter: string; saved: string }) {
  const value = () => draftOf(props.letter) ?? confirmedOr(props.letter, props.saved);
  const failure = () => failureOf(props.letter);
  return (
    <>
      <textarea
        class="answer-field"
        rows={2}
        value={value()}
        readonly={leavingDocument()}
        placeholder={t("answers.placeholder")}
        aria-label={t("answers.field", { letter: props.letter })}
        aria-invalid={ariaBool(failure() !== undefined)}
        onInput={(event) => writeAnswer(props.letter, event.currentTarget.value)}
      />
      <Show when={failure()}>
        {(reason) => (
          <p class="answer-error" role="alert">
            {reasonText(reason())}
          </p>
        )}
      </Show>
    </>
  );
}

function FigureBox(props: { letter: string | null }) {
  const [svg, setSvg] = createSignal<string>();
  const [adjusting, setAdjusting] = createSignal(false);
  let asked = 0;
  createEffect(
    () => {
      calmRevision();
      return props.letter;
    },
    (letter) => {
      const mine = ++asked;
      answerApi.figure(letter, FIGURE_W, FIGURE_H).then(
        (figure) => mine === asked && setSvg(figure.svg ?? undefined),
        (reason) => mine === asked && !outdated(reason) && fail(reason),
      );
    },
  );
  onCleanup(() => {
    asked++;
  });
  const name = () =>
    props.letter ? t("answers.figure", { letter: props.letter }) : t("answers.figureFirst");
  return (
    <div class="answer-figure">
      <Show when={svg()}>
        {(source) => <img src={svgUrl(source())} alt={name()} width={FIGURE_W} height={FIGURE_H} />}
      </Show>
      <button type="button" title={t("answers.adjustHint")} onClick={() => setAdjusting(true)}>
        {t("answers.adjust")}
      </button>
      <Show when={adjusting()}>
        <AdjustFigure
          letter={props.letter}
          onClose={(saved?: Bounds | null) => {
            setAdjusting(false);
            if (saved !== undefined) void refresh();
          }}
        />
      </Show>
    </div>
  );
}
