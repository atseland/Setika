import { chooseRow } from "./CasTools";
import { forgetAnswerPress } from "../../cas/answerPick";
import { tool } from "../../state/layout";
import { pickFromRow, graphTarget, setGraphTarget } from "../../toolbox/workTools";
// Én lagret rad i CAS-loggen: radnummer, øye, inntasting, svar med merker («Definisjon»/«Likning»,
// «Fra figuren», «Punkter»), svarform, spørsmålet om tolkning og Slett. Radmenyen åpnes med
// høyreklikk, langt trykk og Shift+F10 (D344 K2). Radfunksjoner fra bølge 1R festes i CasRowExtras
// (`CasRowBelow`, `CasRowSide`, `casRowMenuItems`).
import { type Accessor, createMemo, flush, Show } from "solid-js";
import { type CasRow as CasRowDto, type FormCycle, type RowForm } from "../../backend/api";
import { errorText, type Key, t } from "../../i18n";
import { rowLines } from "../../cas/lists";
import {
  createSlidersKey,
  makeSlidersLabel,
  SLIDERS_SHORTCUT,
  missingValues,
} from "../../toolbox/sliders";
import { linearCas } from "../../cas/linearCas";
import Clip from "../common/Clip";
import Formula from "../common/Formula";
import DecimalSuggestion from "../math/DecimalSuggestion";
import InputError from "../math/InputError";
import ResultLines from "./ResultLines";
import Note from "./Note";
import MathField from "../math/MathField";
import { CasRowBelow, CasRowSide, casRowMenuItems } from "./CasRowExtras";
import { rowObjectMemo } from "./CasRowObject";
import { patternOf, plainMark } from "../../shared/a11y";
import PatternBadge from "./PatternBadge";
import { clearMarks, marked, toggleMark } from "../../state/selection";
import { type CasCtx } from "./CasController";
import { ariaBool } from "../../shared/aria";
import { Glyph } from "../common/Icon";

const FORM_SIGN: Record<RowForm, string> = { exact: "=", decimal: "≈", keep: "✓" };
const FORM_NOW: Record<RowForm, Key> = {
  exact: "cas.form.exact",
  decimal: "cas.form.decimal",
  keep: "cas.form.keep",
};
const FORM_NEXT: Record<RowForm, Key> = {
  exact: "cas.form.toExact",
  decimal: "cas.form.toDecimal",
  keep: "cas.form.toKeep",
};

/** «Graf kan ikke vises, a er ikke definert.» (eierens ordlyd, D403). */
const unplottedText = (figure: boolean, names: string[]) => {
  const one = names.length === 1;
  const key: Key = figure
    ? one
      ? "cas.unplotted.figure"
      : "cas.unplotted.figureMany"
    : one
      ? "cas.unplotted.graph"
      : "cas.unplotted.graphMany";
  return t(key, { names: names.join(", ") });
};

export default function CasRow(props: { ctx: CasCtx; slot: Accessor<CasRowDto>; index: number }) {
  // Faste for raden: CasLog bruker `For keyed={false}`, så indeksen og `slot` (en accessor) står,
  // og `ctx` er samme objekt så lenge panelet lever.
  // oxlint-disable-next-line solid/reactivity
  const { ctx, slot, index } = props;
  const { current, reference, changed, show, run, enterMode, text, setDraft, setActive, keys } =
    ctx;
  const { reading, setReading, cycle, interpret, check, remove, focusRow, setUnreadable } = ctx;
  const row = index + 1;
  // Hintet på svarformknappen: formen nå (eller forklaringen på et tilnærmet svar) og hva neste
  // klikk gir. Motoren avgjør formene (`form`, D337).
  const formHint = (form: FormCycle) => {
    const now = form.reason ? errorText(form.reason) : t(FORM_NOW[form.now]);
    const next = form.next && (form.now === "keep" ? "cas.form.compute" : FORM_NEXT[form.next]);
    return `${now} ${t(next ?? "cas.form.only")}`;
  };
  // Merknaden om et numerisk svar står i hintet på knappen, ikke under svaret.
  const noteInHint = () => {
    const reason = slot().form?.reason;
    return !!reason && reason.code === slot().note?.code;
  };
  const rowError = () => (ctx.error()?.row === row ? ctx.error() : undefined);
  // Øyet på en rad med bokstaver uten verdi: raden er riktig, den mangler bare en verdi å tegne
  // med. Den får ikke feilkortet, men en rolig linje over «Lag glider» (D403). Feilen på en endret rad
  // gjelder den nye teksten, ikke navnene i den gamle.
  const unplotted = () =>
    changed(row) ? [] : missingValues(rowError(), slot().undefinedNames ?? []);
  const failure = () => (unplotted().length > 0 ? undefined : rowError());
  /** Raden har svarlinjen. En figur uten svar, et deloppgavemerke og en rad som er endret, har den ikke. */
  const answered = () =>
    !changed(row) && !subtask() && (!slot().figure || slot().result.length > 0);
  /** Navnene raden tilbyr glidere for. Glidere lages ikke ved Enter (S1). */
  const sliderNames = () => {
    if (changed(row) || failure()) return [];
    const asks = slot().undefinedNames ?? [];
    return asks.length > 0 ? asks : unplotted();
  };
  const correction = () => {
    const source = slot().correction;
    const params = slot().error?.params;
    const suggestion = params?.suggestion ?? params?.example;
    return source && typeof suggestion === "string" ? { source, suggestion } : undefined;
  };
  const object = rowObjectMemo(slot);
  // Et lagret, uendret deloppgavemerke (`b)`) vises som overskrift uten svar (P3).
  const subtask = () => (changed(row) ? undefined : slot().subtask);
  // Et langt eksakt svar eleven har bedt om, står på én linje som ruller (D81).
  const oneLine = () => !!slot().long && !slot().showingDecimal;
  // Merket må stå i navnet: MathLive sender bare navnet videre til tekstfeltet som får fokus,
  // ikke beskrivelsen (E72).
  const name = () => {
    const letter = subtask();
    const input = t("cas.input", { row });
    return letter ? `${input}, ${t("cas.subtask", { letter })}` : input;
  };
  // Raden er et mattefelt mens den er valgt, endret eller har en feil; ellers vises inndataen som
  // matte (brukerens valg g), og fokus på den gjør den til et felt.
  const chosen = () =>
    graphTarget() !== undefined ? graphTarget() === slot().object : current() === row;
  const editing = () => current() === row || changed(row) || failure() !== undefined;
  // Merkene bygges på nytt for hvert steg i en draing; et likt merke skal ikke tegne merket om.
  // En figurrad har alltid et merke, så den kan kobles til figuren uten at objektet har et navn.
  const mark = createMemo(
    () => {
      if (!slot().shown) return undefined;
      return patternOf(slot().object) ?? (slot().figure ? plainMark(object()) : undefined);
    },
    {
      equals: (a, b) =>
        a === b ||
        (!!a &&
          !!b &&
          a.shape === b.shape &&
          a.stroke === b.stroke &&
          a.dash?.join() === b.dash?.join()),
    },
  );
  const latex = () => slot().inputDisplay ?? (slot().inputViewLatex || undefined);
  const isMarked = () => {
    const found = object();
    return found !== undefined && marked().has(found.id);
  };
  // Ctrl- eller Cmd-klikk hvor som helst på raden merker objektet den eier, for felles egenskaper.
  // Klikket fanges før knappene (radnummer, øye), så de ikke gjør noe i tillegg.
  // Et vanlig klikk tømmer merkingen, men ikke i høyre kolonne, der Egenskaper virker på alle de
  // merkede.
  function markClick(event: MouseEvent) {
    const found = object();
    if (!(event.ctrlKey || event.metaKey) || !found) return;
    event.preventDefault();
    event.stopPropagation();
    toggleMark(found.id);
  }
  // Ctrl/Cmd-trykket gir ikke fokus: en vist rad blir ellers et mattefelt før klikket kommer, og
  // klikket går tapt. Av samme grunn tømmes merkingen ved trykket, ikke ved klikket.
  function markPress(event: MouseEvent) {
    if (
      !event.ctrlKey &&
      !event.metaKey &&
      event.button === 0 &&
      !(event.target as Element).closest("button, .cas-side")
    ) {
      const id = slot().object;
      if (id !== undefined && tool() !== "move" && (event.target as Element).closest(".svar")) {
        event.preventDefault();
        event.stopPropagation();
        // Verktøyet bruker hele klikket: svaret settes ikke inn i tillegg (D342).
        forgetAnswerPress();
        pickFromRow(id);
        return;
      }
      if (chooseRow(row)) {
        event.preventDefault();
        event.stopPropagation();
        forgetAnswerPress();
        return;
      }
      // Klikk på et svar setter inn verdien (D342) og lar feltet eleven skrev i, være valgt.
      const target = event.target as Element;
      if (target.closest(".svar") && !target.closest(".result-line:has([data-pickable])"))
        setActive(row);
    }
    if (event.ctrlKey || event.metaKey) {
      if (object()) event.preventDefault();
    } else if (!(event.target as Element).closest(".cas-side")) clearMarks();
  }
  let makeSliders: HTMLButtonElement | undefined;
  /** Øyet. Mangler grafen en verdi, får knappen som gir den, fokus. */
  async function toggleShown() {
    const before = document.activeElement;
    await show(row, !slot().shown);
    flush();
    // Har eleven gått videre imens, beholder de fokuset sitt.
    if (unplotted().length > 0 && document.activeElement === before) makeSliders?.focus();
  }
  /** «Lag glider». Med tastaturet går fokus til glideren, for knappen forsvinner. */
  async function create(event: MouseEvent & { currentTarget: HTMLElement }) {
    const line = event.currentTarget.closest("li");
    const byKey = event.detail === 0;
    await show(row, true, true);
    flush();
    if (byKey) line?.querySelector<HTMLElement>('input[type="range"]')?.focus();
  }
  // Radmenyen: høyreklikk, og langt trykk på berøringsskjerm (F2). WebKit på iPad sender ikke
  // `contextmenu` ved langt trykk, så trykket måles selv.
  function openMenu(event: MouseEvent) {
    if (!casRowMenuItems(ctx, row).length) return;
    event.preventDefault();
    ctx.openRowMenu(row, event.clientX, event.clientY);
  }
  let press: { id: number; x: number; y: number; timer: number } | undefined;
  const LONG_PRESS_MS = 500;
  // Klikket som følger et fullført langt trykk, er bare slutten på trykket: det skal ikke også
  // utløse knappen under fingeren (øyet, Slett).
  let swallowClick = false;
  const endPress = () => {
    if (press) clearTimeout(press.timer);
    press = undefined;
  };
  function touchDown(event: PointerEvent) {
    swallowClick = false;
    if (event.pointerType !== "touch") return;
    endPress();
    const { pointerId: id, clientX: x, clientY: y } = event;
    press = {
      id,
      x,
      y,
      timer: window.setTimeout(() => {
        press = undefined;
        swallowClick = true;
        ctx.openRowMenu(row, x, y);
      }, LONG_PRESS_MS),
    };
  }
  function touchMove(event: PointerEvent) {
    if (
      press?.id === event.pointerId &&
      Math.hypot(event.clientX - press.x, event.clientY - press.y) > 10
    )
      endPress();
  }
  function swallow(event: MouseEvent) {
    if (!swallowClick) return;
    swallowClick = false;
    event.preventDefault();
    event.stopImmediatePropagation();
  }
  return (
    <li
      ref={(el) => {
        el.addEventListener("click", swallow, true);
        el.addEventListener("click", markClick, true);
        el.addEventListener("mousedown", markPress, true);
        // I capture-fasen: mattefeltet tar ellers høyreklikket selv.
        el.addEventListener("contextmenu", openMenu, true);
        el.addEventListener("pointerdown", touchDown);
        el.addEventListener("pointermove", touchMove);
        for (const end of ["pointerup", "pointercancel"]) el.addEventListener(end, endPress);
      }}
      class={[
        "cas-row casrad",
        {
          selected: chosen(),
          "er-aktiv": chosen(),
          marked: isMarked(),
          "cas-merke": !!subtask(),
          "uten-svar": !answered(),
        },
      ]}
    >
      <div class="cas-left">
        <button
          type="button"
          class="cas-number nr"
          aria-label={t("cas.reference", { row })}
          title={t("cas.referenceHelp", { row })}
          onPointerDown={(e) => e.preventDefault()}
          onMouseDown={(e) => e.preventDefault()}
          onClick={(e) => reference(row, e.shiftKey)}
        >
          {row}
        </button>
        <Show
          when={
            !changed(row) &&
            !subtask() &&
            (slot().status === "ok" || slot().shown) &&
            !slot().noGraph &&
            !slot().generalSolution
          }
        >
          <button
            type="button"
            class={["ikonknapp cas-eye", { vist: slot().shown }]}
            aria-pressed={ariaBool(slot().shown)}
            aria-label={`${t("cas.show")} ${t("cas.row", { row })}`}
            title={t("cas.show")}
            onPointerDown={(e) => e.preventDefault()}
            onMouseDown={(e) => e.preventDefault()}
            onKeyDown={(event) =>
              createSlidersKey(event, unplotted(), () => void show(row, true, true))
            }
            onClick={() => void toggleShown()}
          >
            <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
              <path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12z" />
              <circle cx="12" cy="12" r="3" />
              <Show when={!slot().shown}>
                <path d="M4 20 20 4" />
              </Show>
            </svg>
          </button>
          <Show when={mark()}>
            {(mark) => <PatternBadge mark={mark()} color={object()?.color} />}
          </Show>
        </Show>
      </div>
      <div class="row-body">
        <form
          onSubmit={(event) => {
            event.preventDefault();
            run(row, enterMode(row), true);
          }}
        >
          <Show
            when={editing()}
            fallback={
              // Som feltet: samme navn, rolle og rad, så piltastene og skjermleseren finner raden
              // (et navn uten rolle leses ikke alltid, WCAG 4.1.2).
              // oxlint-disable-next-line jsx-a11y/no-noninteractive-tabindex -- blir et felt ved fokus
              <div
                class="inn cas-input cas-input-vist"
                role="textbox"
                tabindex="0"
                data-cas-row={row}
                data-text={slot().input}
                aria-label={name()}
                onFocus={() => {
                  setGraphTarget(undefined);
                  setActive(row);
                }}
              >
                <Show when={!linearCas() && !subtask() && latex()} fallback={slot().input}>
                  {(shown) => <Formula latex={shown()} text={slot().input} wrap />}
                </Show>
              </div>
            }
          >
            <MathField
              row={row}
              class="inn cas-input"
              name={name()}
              describedBy={failure() ? `cas-error-${row}` : undefined}
              invalid={failure() !== undefined}
              value={text(row)}
              known={{ text: slot().input, latex: slot().inputLatex || null }}
              typed={ctx.typedAt(() => row)}
              beforeTyping={() => ctx.beforeTyping(row)}
              onInput={(value, at) => setDraft(at, value)}
              onUnreadable={(error, latex, at) => setUnreadable(at, error, latex)}
              onFocus={() => {
                setGraphTarget(undefined);
                setActive(row);
              }}
              onKeyDown={(event) => keys(event, row)}
              autofocus={current() === row}
            />
          </Show>
        </form>
        {/* Svaret er rad 2 i rutenettet, så øyet står på linje med det (alternativ A, P3). */}
        <Show when={answered()}>
          <div class="svar" data-answer>
            <Show when={slot().result.length > 0}>
              <Clip>
                {/* `<output>` er en statusregion; svaret leses av kunngjøringen («Rad 1: …»),
                    så regionen er slått av, ellers leste NVDA svaret to ganger (#118). */}
                <output class="mat" aria-live="off">
                  <Show
                    when={linearCas()}
                    fallback={<ResultLines lines={rowLines(slot())} wrap={!oneLine()} bare pick />}
                  >
                    <span class="kode" style={{ "white-space": oneLine() ? "pre" : "pre-wrap" }}>
                      <ResultLines lines={rowLines(slot())} bare pick linear />
                    </span>
                  </Show>
                </output>
              </Clip>
            </Show>
            {/* Hvordan inntastingen ble tolket; står i DOM-rekkefølge etter svaret. En figurrad
                svarer med likningen sin og er verken definisjon eller likning. */}
            <Show when={!slot().figure}>
              <Show
                when={slot().interpretation}
                fallback={
                  <Show when={slot().defines || slot().equation}>
                    <span class={["cas-tag", { definisjon: !!slot().defines }]}>
                      {slot().defines ? t("cas.tag.definition") : t("cas.tag.equation")}
                    </span>
                  </Show>
                }
              >
                {(found) => (
                  <Show
                    when={found().reading !== "ask"}
                    fallback={<span class="cas-tag uklart">{t("cas.tag.unclear")}</span>}
                  >
                    <button
                      type="button"
                      class={[
                        "cas-tag cas-tag-valg",
                        { definisjon: found().reading === "definition" },
                      ]}
                      aria-haspopup="menu"
                      aria-expanded={ariaBool(reading()?.row === row)}
                      aria-label={t("cas.tag.change", {
                        tag: t(
                          found().reading === "definition"
                            ? "cas.tag.definition"
                            : "cas.tag.equation",
                        ),
                      })}
                      onPointerDown={(e) => e.preventDefault()}
                      onMouseDown={(e) => e.preventDefault()}
                      onClick={(e) => {
                        const box = e.currentTarget.getBoundingClientRect();
                        setReading({
                          x: box.left,
                          y: box.bottom + 4,
                          row,
                          opener: e.currentTarget,
                        });
                      }}
                    >
                      {found().reading === "definition"
                        ? t("cas.tag.definition")
                        : t("cas.tag.equation")}
                      <Glyph small d="m6 9 6 6 6-6" />
                    </button>
                  </Show>
                )}
              </Show>
            </Show>
            {/* Formen svaret står i (= ≈ ✓); et klikk gir neste form (D337). Grå når formen ikke
                kan byttes, rav når svaret bare finnes tilnærmet. */}
            <Show when={slot().form}>
              {(form) => (
                <button
                  type="button"
                  class={["ikonknapp cas-form", { tilnaermet: form().approximate }]}
                  data-form={form().now}
                  aria-disabled={ariaBool(!form().next)}
                  aria-label={t("cas.form.label", { row, hint: formHint(form()) })}
                  data-tips={formHint(form())}
                  onPointerDown={(e) => e.preventDefault()}
                  onMouseDown={(e) => e.preventDefault()}
                  onClick={() => {
                    if (form().next) void cycle(row);
                  }}
                >
                  <span aria-hidden="true">{FORM_SIGN[form().now]}</span>
                </button>
              )}
            </Show>
          </div>
        </Show>
        <div class="cas-under">
          <Show when={failure()}>
            {(e) => (
              <InputError
                error={e()}
                id={`cas-error-${row}`}
                onCorrect={(source) => ctx.rewrite(row, source)}
              />
            )}
          </Show>
          <Show when={changed(row) && !failure()}>
            <p class="hint">{t("cas.pending")}</p>
          </Show>
          {/* Raden er riktig uten verdi for bokstavene, så dette er et tilbud, ikke en feil. Skift+Enter
            i raden, eller i det tomme feltet under, trykker knappen. */}
          <Show when={sliderNames().length > 0}>
            <div class="cas-make-sliders">
              <Show when={unplotted().length > 0}>
                <p id={`cas-unplotted-${row}`} class="cas-unplotted">
                  {unplottedText(!!slot().figure, unplotted())}
                </p>
              </Show>
              <button
                ref={(el) => (makeSliders = el)}
                type="button"
                class="tekstknapp kant"
                title={t("algebra.makeSlidersKey")}
                aria-keyshortcuts={SLIDERS_SHORTCUT}
                aria-describedby={unplotted().length > 0 ? `cas-unplotted-${row}` : undefined}
                onClick={(event) => void create(event)}
              >
                {makeSlidersLabel(sliderNames())}
              </button>
            </div>
          </Show>
          <Show when={subtask()}>
            {/* Samme bokstav står alt over i loggen: radene under hører også til den. */}
            <Show when={slot().note}>
              {(note) => <Note class="hint cas-subtask-again" note={note()} />}
            </Show>
          </Show>
          <Show when={!changed(row) && !subtask()}>
            <Show when={slot().interpretation?.reading === "ask" && slot().interpretation}>
              {(asked) => (
                <div
                  class="cas-ask"
                  role="group"
                  aria-label={t("cas.ask.label")}
                  onPointerDown={(e) => e.preventDefault()}
                  onMouseDown={(e) => e.preventDefault()}
                >
                  <span class="hint">{t("cas.ask.label")}</span>
                  <button
                    type="button"
                    class="tekstknapp kant"
                    onClick={() => void interpret(row, "definition")}
                  >
                    {t("cas.ask.define", { text: slot().input.trim() })}
                  </button>
                  <button
                    type="button"
                    class="tekstknapp kant"
                    onClick={() => void interpret(row, "equation")}
                  >
                    {t("cas.ask.equation", { variable: asked().variable })}
                  </button>
                </div>
              )}
            </Show>
            <Show when={slot().decimalSuggestion}>
              {(source) => (
                <DecimalSuggestion
                  pairDecimal={slot().pairDecimal}
                  source={source()}
                  onAccept={(text) => ctx.rewrite(row, text, slot().mode)}
                />
              )}
            </Show>
            <Show when={slot().fromFigure}>
              {(figure) => <Note class="hint cas-figure" note={figure()} />}
            </Show>
            <Show when={slot().scientificNote}>
              {(note) => <Note class="hint cas-figure" note={note()} />}
            </Show>
            <Show when={slot().newPoints}>
              {(points) => <Note class="hint cas-figure cas-new-points" note={points()} />}
            </Show>
            <Show when={slot().error}>
              {(e) => (
                // Feilen leses av kunngjøreren (Enter, piltastene, V6), ikke en gang til av raden (K3).
                <p class="error">{errorText(e())}</p>
              )}
            </Show>
            {/* `Utvid(x(g(x)))` (G4) og `Løs(x^2 = 4, x)` (#54): knappen bytter bare kallet med
              forslaget i feilen. */}
            <Show when={correction()}>
              {(fix) => (
                <p class="feil-handlinger">
                  <button
                    type="button"
                    class="tekstknapp kant chip"
                    onMouseDown={(event) => event.preventDefault()}
                    onClick={() => ctx.rewrite(row, fix().source, slot().mode)}
                  >
                    {slot().error?.code === "parse.coordinateName"
                      ? t("input.writeAsSurface", { surface: fix().suggestion })
                      : t("input.correctDecimal", { number: fix().suggestion })}
                  </button>
                </p>
              )}
            </Show>
            {/* Ett navn har én definisjon (R-a): feilen og påstanden peker til raden som definerer. */}
            <Show when={!slot().error && !noteInHint() && slot().note}>
              {(note) => (
                <Note
                  class={
                    slot().definedIn
                      ? "hint cas-figure cas-defined-above"
                      : "hint cas-figure cas-note"
                  }
                  note={note()}
                />
              )}
            </Show>
            <Show when={slot().definedIn}>
              {(at) => (
                <>
                  <button
                    type="button"
                    class="tekstknapp kant cas-go-to"
                    onPointerDown={(e) => e.preventDefault()}
                    onMouseDown={(e) => e.preventDefault()}
                    onClick={() => focusRow(at())}
                  >
                    {t("cas.goToRow", { row: at() })}
                  </button>
                </>
              )}
            </Show>
            {/* `=` svarer ikke sann eller usann (Q13): den nektede raden kan bli en sjekk med `==`. */}
            <Show when={slot().canCheck}>
              <button
                type="button"
                class="tekstknapp kant cas-check"
                onPointerDown={(e) => e.preventDefault()}
                onMouseDown={(e) => e.preventDefault()}
                onClick={() => void check(row, slot().input)}
              >
                {t("cas.checkInstead", { text: slot().input.trim() })}
              </button>
            </Show>
            {/* Raden hører til den andre flaten: flytt den, eller regn ut det motoren foreslår. */}
            <Show when={slot().offer}>
              {(offer) => (
                <button
                  type="button"
                  class="tekstknapp kant cas-offer"
                  onPointerDown={(e) => e.preventDefault()}
                  onMouseDown={(e) => e.preventDefault()}
                  onClick={() => {
                    const o = offer();
                    if (o.type === "moveToSpace") void ctx.moveToSpace(row);
                    else ctx.rewrite(row, o.text);
                  }}
                >
                  {offer().type === "moveToSpace"
                    ? t("cas.offer.moveToSpace")
                    : t("cas.offer.rewrite", { text: (offer() as { text: string }).text })}
                </button>
              )}
            </Show>
            <CasRowBelow ctx={ctx} row={row} slot={slot} />
          </Show>
        </div>
      </div>
      <div class="cas-side">
        {/* Slett er synlig på alle lagrede rader (brukerens valg 2026-12-08, etter lærerinnspill). */}
        <Show when={slot()}>
          <CasRowSide ctx={ctx} row={row} slot={slot} />
          <button
            type="button"
            class="ikonknapp"
            aria-label={t("cas.delete", { row })}
            title={t("cas.delete", { row })}
            onPointerDown={(e) => e.preventDefault()}
            onMouseDown={(e) => e.preventDefault()}
            onClick={() => void remove(row)}
          >
            <Glyph d="M6 6l12 12M18 6 6 18" />
          </button>
        </Show>
      </div>
    </li>
  );
}
