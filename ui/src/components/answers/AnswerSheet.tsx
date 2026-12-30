// Besvarelsen (D341, docs/besvarelse.md, docs/design/system/components/Besvarelse): én redigerbar
// forhåndsvisning av det som leveres, som én lang hvit flate uten sider. Alle oppgavene står etter
// hverandre slik PDF-en viser dem; her kan eleven i tillegg ta rader med og ut (●/○), justere
// figuren, skrive tekstsvaret og fjerne bilder. Til venstre står toppteksten og valgene for PDF-en.
// Motoren eier innholdet (`delivery_view`); alt som endres, adresseres med oppgavens id.
import { createEffect, createSignal, For, onCleanup, Show } from "solid-js";
import {
  answerApi,
  confirmationCount,
  deleteAnswer,
  draftOf,
  FIGURE_H,
  FIGURE_W,
  include,
  outdated,
  viewArrived,
  writeAnswer,
} from "../../answers/answers";
import { attachLog, deliveryApi, hideUnanswered } from "../../answers/delivery";
import { headerFailure, shownHeader, writeHeader } from "../../answers/header";
import { answerImageUrl, pythonImageUrl } from "../../answers/pythonImages";
import type {
  AnswerRow,
  DeliveryHeader,
  DeliveryImage,
  DeliveryTask,
  DeliveryView,
  Orbit,
} from "../../generated/dto";
import { t, type Key } from "../../i18n";
import { leavingDocument, onNewDocument } from "../../state/documentScope";
import { calmRevision, fail, refresh, taskList } from "../../state";
import { inform } from "../../state/toast";
import { EngineFailure, reasonText } from "../../backend/transport";
import { answerPicture as answerSpacePicture } from "../../space/snapshot";
import { ariaBool } from "../../shared/aria";
import AdjustFigure from "../view/AdjustFigure";
import RenameSubtask from "../sheet/RenameSubtask";
import TextAnswer from "./TextAnswer";
import { fitWork } from "./fit";
import {
  AnswerParagraphs,
  Picture,
  PythonCode,
  PythonRun,
  RowView,
  SheetPart,
} from "./AnswerParts";
import "../../styles/delivery.css";
import "../../styles/answers.css";

/** Lengste tekst i et felt i toppteksten (`MAX_HEADER_CHARS` i setika-doc). */
const MAX_HEADER = 100;

const FIELDS: [keyof DeliveryHeader, Key][] = [
  ["candidate", "delivery.candidate"],
  ["subject", "delivery.subject"],
  ["date", "delivery.date"],
];

/** Linjene i «Ikke med i PDF-en». */
const LEFT_OUT = {
  sheet: "delivery.notIncludedSheet",
  python: "delivery.notIncludedPython",
} as const;

type Section = DeliveryTask["sections"][number];

export default function AnswerSheet() {
  const [view, setView] = createSignal<DeliveryView>();
  let asked = 0;
  // Hentes på nytt når innholdet er endret (ikke for hvert steg i en dra-bevegelse).
  createEffect(calmRevision, () => {
    const mine = ++asked;
    const before = confirmationCount();
    deliveryApi.view().then(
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

  const writeShown = (field: keyof DeliveryHeader, text: string) => {
    const shown = view();
    if (shown) writeHeader(shown.header, field, text);
  };
  const header = () => shownHeader(view()?.header ?? { candidate: "", subject: "", date: "" });
  const missing = () =>
    (view()?.tasks ?? [])
      .map((task) => ({
        name: task.name,
        letters: task.sections
          .filter((s) => s.missing && s.letter && !draftOf(task.source, s.letter)?.trim())
          .map((s) => `${s.letter})`),
      }))
      .filter((task) => task.letters.length);
  /** Regneark og kode uten bokstav som eleven ikke har krysset av (D204): samme valg som på arket. */
  const leftOut = () =>
    (view()?.tasks ?? []).flatMap((task) => [
      ...(task.hasSheet && !task.attachSheet
        ? [{ source: task.source, name: task.name, what: "sheet" as const }]
        : []),
      ...(task.hasPython && !task.attachPython
        ? [{ source: task.source, name: task.name, what: "python" as const }]
        : []),
    ]);
  let lastChoice!: HTMLInputElement;
  let leftOutBox: HTMLDivElement | undefined;
  /** Valget forsvinner fra lista når det er tatt med: fokus går til naboen, ellers til valget over. */
  function keepFocus(input: HTMLInputElement) {
    const all = [...(leftOutBox?.querySelectorAll("input") ?? [])];
    const at = all.indexOf(input);
    (all.at(at + 1) ?? (at > 0 ? all[at - 1] : lastChoice)).focus();
  }

  return (
    <div class="answer-sheet">
      <section class="delivery-side" aria-label={t("delivery.settings")}>
        <h2>{t("delivery.header")}</h2>
        <For each={FIELDS}>
          {([field, key]) => (
            <label class="felt-gruppe">
              <span class="etikett">{t(key)}</span>
              <input
                type="text"
                class="felt liten-felt"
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
        <label class="avkryss">
          <input
            type="checkbox"
            checked={view()?.casLogAttached ?? false}
            disabled={!view()}
            onChange={(event) => void attachLog(event.currentTarget.checked)}
          />
          {t("delivery.attachLog")}
        </label>
        <label class="avkryss">
          <input
            type="checkbox"
            checked={view()?.unansweredHidden ?? false}
            disabled={!view()}
            ref={lastChoice}
            onChange={(event) => void hideUnanswered(event.currentTarget.checked)}
          />
          {t("delivery.hideUnanswered")}
        </label>
        <p class="hint">
          {t("delivery.leftOut")}
          {view()?.unansweredHidden ? "" : ` ${t("delivery.unansweredNote")}`}
        </p>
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
        <Show when={leftOut().length}>
          <div
            class="delivery-left-out"
            ref={leftOutBox}
            role="group"
            aria-labelledby="delivery-left-out"
          >
            <h3 class="gruppetittel" id="delivery-left-out">
              {t("delivery.notIncluded")}
            </h3>
            <For each={leftOut()} keyed={(item) => `${item.source}:${item.what}`}>
              {(item) => (
                <label class="avkryss">
                  <input
                    type="checkbox"
                    checked={false}
                    disabled={leavingDocument()}
                    onChange={(event) => {
                      keepFocus(event.currentTarget);
                      // Raden forsvinner når innholdet er med. Feiler det, skal boksen fortsatt være tom.
                      event.currentTarget.checked = false;
                      void answerApi.attach(item().source, item().what, true);
                    }}
                  />
                  {t(LEFT_OUT[item().what], { name: item().name })}
                </label>
              )}
            </For>
          </div>
        </Show>
      </section>
      <div class="answer-scroll">
        <article class="answer-paper" aria-label={t("answers.title")}>
          <Show
            when={view()}
            fallback={
              <p class="hint" role="status">
                {t("delivery.loading")}
              </p>
            }
          >
            {(v) => (
              /* Etter oppgave og bokstav, så feltet eleven skriver i og figuren står ved en ny henting. */
              <For each={v().tasks} keyed={(task) => task.source}>
                {(task) => <TaskView task={task()} />}
              </For>
            )}
          </Show>
        </article>
      </div>
    </div>
  );
}

function TaskView(props: { task: DeliveryTask }) {
  const task = () => props.task;
  const markers = () => [...task().markers].reverse();
  const letterAt = (row: number) => markers().find(([r]) => r <= row)?.[1] ?? null;
  const lettered = () => task().sections.some((s) => s.letter);
  // Oppgaven har ingenting ennå: ingen deloppgaver og ingen rader.
  const blank = () =>
    !lettered() &&
    task().sections.every((s) => !s.rows.length && !s.images.length) &&
    !task().images.length &&
    // Et vedlagt program eller regneark er innhold, selv uten deloppgaver.
    !task().python?.length &&
    !task().sheet?.length;
  return (
    <section class="answer-task" data-task={task().source} aria-label={task().name}>
      <h2 class="d-task">{task().name}</h2>
      <Show when={task().hasSheet || task().hasPython}>
        <fieldset class="answer-attachments" disabled={leavingDocument()}>
          <legend>{t("answers.attachments")}</legend>
          <Show when={task().hasSheet}>
            <label>
              <input
                type="checkbox"
                checked={task().attachSheet}
                onChange={(e) =>
                  void answerApi.attach(task().source, "sheet", e.currentTarget.checked)
                }
              />
              {t("answers.sheet")}
            </label>
          </Show>
          <Show when={task().hasPython}>
            <label>
              <input
                type="checkbox"
                checked={task().attachPython}
                onChange={(e) =>
                  void answerApi.attach(task().source, "python", e.currentTarget.checked)
                }
              />
              {t("answers.python")}
            </label>
          </Show>
        </fieldset>
      </Show>
      <Show when={blank()}>
        <p class="hint answer-none">{t("answers.none")}</p>
      </Show>
      <Images source={task().source} letter={null} images={task().images} />
      <Attachments task={task()} letter={null} letterAt={letterAt} />
      <For each={task().sections} keyed={(section) => section.letter ?? ""}>
        {(section) => <SectionView task={task()} section={section()} letterAt={letterAt} />}
      </For>
      <For each={task().orphans} keyed={(orphan) => orphan.letter}>
        {(orphan) => (
          <div class="answer-orphan" role="note">
            <h3 class="d-orphan">{t("answers.orphan", { letter: orphan().letter })}</h3>
            <AnswerParagraphs text={orphan().text} />
            <p class="hint">
              {t("answers.orphanText", { letter: orphan().letter })}{" "}
              <button
                type="button"
                class="chip"
                onClick={() => void removeOrphan(task().source, orphan().letter, orphan().text)}
              >
                {t("answers.delete")}
              </button>
            </p>
          </div>
        )}
      </For>
    </section>
  );
}

/** Regnearket og Python-programmet som hører til `letter` (`null`: uten deloppgave). */
function Attachments(props: {
  task: DeliveryTask;
  letter: string | null;
  letterAt: (row: number) => string | null;
}) {
  const cells = () =>
    (props.task.sheet ?? []).filter((c) => props.letterAt(c.row) === props.letter);
  const charts = () => props.task.charts.filter((c) => props.letterAt(c.row) === props.letter);
  const program = () => props.task.python?.find((p) => p.letter === props.letter);
  const emptySheet = () => props.letter === null && props.task.sheet?.length === 0;
  const emptyPython = () => props.letter === null && props.task.python?.length === 0;
  return (
    <>
      <Show when={cells().length || charts().length}>
        <div ref={fitted(() => [cells(), charts()])}>
          <SheetPart cells={cells()} charts={charts()} />
        </div>
      </Show>
      <Show when={emptySheet()}>
        <p class="hint">
          {t("answers.sheet")} · {t("answers.emptyAttachment")}
        </p>
      </Show>
      <Show when={emptyPython()}>
        <p class="hint">
          {t("answers.python")} · {t("answers.emptyAttachment")}
        </p>
      </Show>
      <Show when={program()}>
        {(p) => (
          <>
            <PythonCode code={p().code} />
            <Show when={p().output}>
              {(output) => (
                <PythonRun
                  program={p()}
                  output={output()}
                  picture={(image) => pythonPicture(props.task.source, props.letter, image)}
                />
              )}
            </Show>
          </>
        )}
      </Show>
    </>
  );
}

function SectionView(props: {
  task: DeliveryTask;
  section: Section;
  letterAt: (row: number) => string | null;
}) {
  const letter = () => props.section.letter;
  const source = () => props.task.source;
  const active = () => taskList().active === source();
  return (
    // Alt+↑ i tekstsvaret henter fra radene i samme deloppgave (klikk på svar, D342).
    <div class="answer-section" data-letter={letter() ?? ""} data-answer-scope>
      <Show when={letter()}>
        {(shown) => (
          <h3 class="d-letter">
            {shown()}){/* Navnebytte virker på oppgaven som er valgt (regnearkets merker). */}
            <Show when={active()}>
              <RenameSubtask letter={shown()} />
            </Show>
            <Show when={props.section.missing && !draftOf(source(), shown())?.trim()}>
              <span class="answer-missing">{t("answers.missingOne")}</span>
            </Show>
          </h3>
        )}
      </Show>
      <Show when={letter()}>
        <Attachments task={props.task} letter={letter()} letterAt={props.letterAt} />
      </Show>
      <Show when={props.section.rows.length || props.section.figure}>
        <div class="d-work" ref={fitted(() => [props.section.rows, props.section.figure])}>
          <div class="d-rows">
            <For each={props.section.rows} keyed={(row) => `${row.surface}:${row.row.row}`}>
              {(row) => <ToggleRow source={source()} row={row()} />}
            </For>
          </div>
          <Show when={props.section.figure}>
            {(svg) => <FigureBox source={source()} letter={letter()} svg={svg()} />}
          </Show>
        </div>
      </Show>
      <Show when={props.section.spaceFigure}>
        <SpacePicture source={source()} letter={letter()} camera={props.task.camera} />
      </Show>
      <Images source={source()} letter={letter()} images={props.section.images} />
      <TextAnswer
        task={source()}
        letter={letter() ?? ""}
        saved={props.section.answer}
        label={
          letter()
            ? t("answers.field", { letter: letter() ?? "" })
            : t("answers.fieldTask", { name: props.task.name })
        }
      />
    </div>
  );
}

/**
 * Gi `.d-work` i `node` samme bredderegel som i PDF-en (#64, #80): en rad eller celle som er for
 * bred ved siden av figuren eller diagrammene, legger dem under og krympes ellers. Kjøres på nytt når `deps` endres og når skriftene
 * er lastet, for da endres bredden på radene.
 */
function fitted(deps: () => unknown) {
  return (node: HTMLElement) => {
    const fit = () => {
      for (const work of node.matches(".d-work")
        ? [node]
        : node.querySelectorAll<HTMLElement>(".d-work"))
        fitWork(work);
    };
    createEffect(deps, () => {
      fit();
      void document.fonts.ready.then(() => node.isConnected && fit());
    });
  };
}

function ToggleRow(props: { source: number; row: AnswerRow }) {
  const row = () => props.row.row;
  const name = () =>
    t(props.row.included ? "answers.exclude" : "answers.include", { row: row().row });
  let button!: HTMLButtonElement;
  return (
    <RowView row={row()} surface={props.row.surface} off={!props.row.included} pick>
      <button
        ref={button}
        type="button"
        class="answer-toggle"
        aria-pressed={ariaBool(props.row.included)}
        aria-label={name()}
        title={name()}
        onClick={() =>
          void include(
            props.source,
            props.row.surface,
            row().row,
            row().input,
            !props.row.included,
          ).then((done) => {
            // Byttet av oppgave gjør flaten inaktiv et øyeblikk, og fokus forsvinner.
            if (done && button.isConnected && document.activeElement !== button) button.focus();
          })
        }
      >
        {props.row.included ? "●" : "○"}
      </button>
    </RowView>
  );
}

function FigureBox(props: { source: number; letter: string | null; svg: string }) {
  const [adjusting, setAdjusting] = createSignal(false);
  const name = () =>
    props.letter ? t("answers.figure", { letter: props.letter }) : t("answers.figureFirst");
  return (
    <div class="d-aside answer-figure">
      <div
        class="d-figure"
        role="img"
        aria-label={name()}
        style={{ width: `${FIGURE_W}px`, height: `${FIGURE_H}px` }}
        // oxlint-disable-next-line solid/no-innerhtml -- SVG-en lages av motoren (setika-api/src/render/svg.rs), som escaper all tekst.
        innerHTML={props.svg}
      />
      <button
        type="button"
        class="chip answer-adjust-button"
        title={t("answers.adjustHint")}
        onClick={() => setAdjusting(true)}
      >
        {t("answers.adjust")}
      </button>
      <Show when={adjusting()}>
        <AdjustFigure
          source={props.source}
          letter={props.letter}
          onClose={(saved) => {
            setAdjusting(false);
            if (saved !== undefined) void refresh();
          }}
        />
      </Show>
    </div>
  );
}

/** 3D-figuren til deloppgaven, sett fra kameraet oppgaven har. */
function SpacePicture(props: { source: number; letter: string | null; camera: Orbit | null }) {
  const [picture, setPicture] = createSignal<string>();
  let version = 0;
  onCleanup(() => version++);
  createEffect(
    () => ({ source: props.source, letter: props.letter, camera: props.camera }),
    ({ source, letter, camera }) => {
      const mine = ++version;
      void answerSpacePicture(source, letter, camera).then(
        (url) => mine === version && setPicture(url),
        (reason) => {
          if (mine === version && !outdated(reason)) fail(reason);
        },
      );
    },
  );
  return (
    <Show when={picture()}>
      {(url) => (
        <div class="d-space">
          <img
            src={url()}
            alt={t("answers.spaceImage", { letter: props.letter ? `${props.letter})` : "" })}
          />
        </div>
      )}
    </Show>
  );
}

/** Bildene som er satt inn i besvarelsen, med «Slett» (og «Angre» etterpå). */
function Images(props: { source: number; letter: string | null; images: DeliveryImage[] }) {
  return (
    <Show when={props.images.length}>
      <div class="d-images">
        <For each={props.images} keyed={(image) => image.id}>
          {(image) => (
            <figure class="answer-image">
              <Picture
                image={image()}
                src={answerPicture(props.source, props.letter, image())}
                class="d-post"
              />
              <button
                type="button"
                class="chip"
                aria-label={t("answers.deleteImage", { alt: image().alt })}
                onClick={() => void removeImage(props.source, props.letter, image())}
              >
                {t("answers.delete")}
              </button>
            </figure>
          )}
        </For>
      </div>
    </Show>
  );
}

/** Bildeadressene som er hentet, per avtrykk; et signal per bilde, så flaten viser det når det kommer. */
function loaded(fetch: () => Promise<string>) {
  const [url, setUrl] = createSignal<string | null | undefined>(undefined);
  fetch().then(setUrl, (reason: unknown) => {
    // Er bildet byttet ut av en nyere kjøring, kommer en ny visning.
    if (reason instanceof EngineFailure && reason.error.code === "python.imageGone") return;
    if (outdated(reason)) return;
    setUrl(null);
  });
  return url;
}
const pictures = new Map<string, () => string | null | undefined>();
onNewDocument(() => pictures.clear());
function cached(key: string, fetch: () => Promise<string>) {
  let url = pictures.get(key);
  if (!url) {
    url = loaded(fetch);
    pictures.set(key, url);
  }
  return url();
}
const pythonPicture = (source: number, letter: string | null, image: DeliveryImage) =>
  cached(`py:${image.id}`, () => pythonImageUrl(source, letter, image.id));
const answerPicture = (source: number, letter: string | null, image: DeliveryImage) =>
  cached(`img:${image.id}`, () => answerImageUrl(source, letter, image.id));

/** Slett et bilde; beskjeden etterpå kan sette det inn igjen. */
async function removeImage(source: number, letter: string | null, image: DeliveryImage) {
  const url = await answerImageUrl(source, letter, image.id).catch(() => undefined);
  await answerApi.deleteImage(source, letter, image.id);
  if (!url) return;
  const base64 = url.slice(url.indexOf(",") + 1);
  inform(() => t("answers.imageDeleted"), "info", {
    action: {
      label: () => t("answers.undo"),
      run: () => void answerApi.addImage(source, letter, base64, image.alt),
    },
  });
}

/**
 * Slett et svar uten merke; beskjeden etterpå kan skrive det tilbake. Tilbudet trekkes når noe nytt
 * er skrevet for bokstaven, så angringen ikke skriver over det.
 */
async function removeOrphan(task: number, letter: string, text: string) {
  const unchanged = await deleteAnswer(task, letter, text);
  if (!unchanged) return;
  inform(() => t("answers.deleted", { letter }), "info", {
    action: {
      label: () => t("answers.undo"),
      run: () => {
        if (unchanged()) void writeAnswer(task, letter, text);
      },
    },
    valid: unchanged,
  });
}
