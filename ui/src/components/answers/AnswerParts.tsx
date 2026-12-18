// Bladene i besvarelsen (D341): en CAS-rad, regnearket, Python-programmet og tekstsvaret, slik både
// besvarelsesflaten (AnswerSheet.tsx) og PDF-sidene (DeliveryPages.tsx) viser dem. Samme
// komponenter og samme klasser (`styles/delivery.css`), så flaten ser ut som PDF-en.
//
// Et blad som kan deles over sider, har én beholder merket `data-split` med barna det deles
// mellom; det som står ved siden av (figur, diagram, plott), er merket `data-aside`.
import { createSignal, For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import type {
  CasRow,
  ChartView,
  DeliveryCell,
  DeliveryImage,
  DeliveryPython,
  OutputClip,
  SurfaceKind,
} from "../../generated/dto";
import { errorText, t } from "../../i18n";
import { rowLines } from "../../cas/lists";
import { rowSliderValues } from "../../cas/sliderText";
import { columnName } from "../../sheet/sheet";
import { answerLines, type Piece } from "../../answers/answerText";
import { cellInk } from "../sheet/cellInk";
import SheetChart from "../sheet/SheetChart";
import Formula from "../common/Formula";
import Note from "../cas/Note";
import ResultLines from "../cas/ResultLines";
import "../../styles/delivery.css";

/**
 * En CAS-rad: nummeret, inntastingen (grå, 10.5 pt) og svaret under med → (12 pt). Lange rader
 * brytes i kolonnen. `children` står til høyre (●/○ på flaten).
 */
export function RowView(props: {
  row: CasRow;
  surface: SurfaceKind;
  off?: boolean;
  /** Svaret kan settes inn i tekstsvaret som er i bruk (klikk på svar, D342). */
  pick?: boolean;
  children?: JSX.Element;
}) {
  const row = () => props.row;
  const latex = () => row().inputDisplay ?? row().inputViewLatex;
  const failed = () => row().status === "error";
  return (
    <div class={["d-row", { "d-off": props.off }]} data-row={row().row}>
      <span class="d-nr">
        ({row().row})
        <Show when={props.surface === "space"}>
          <span class="tag3d">{t("answers.space")}</span>
        </Show>
      </span>
      <span class="d-math">
        <span class="d-in">
          <Show when={latex()} fallback={<span>{row().input}</span>}>
            <Formula latex={latex()} text={row().input} wrap />
          </Show>
        </span>
        <Show when={failed()}>
          <span class="d-out d-failed">
            <Show when={row().error} fallback={t("answers.rowError")}>
              {(error) => <>{errorText(error())}</>}
            </Show>
          </span>
        </Show>
        <Show when={!failed() && row().result.length > 0}>
          <span class="d-out">
            <span class="d-result" data-answer={props.pick ? "" : undefined}>
              <ResultLines lines={rowLines(row())} wrap pick={props.pick} />
            </span>
          </span>
        </Show>
        {/* Verdiene glidene raden eier har nå; svaret over står symbolsk. */}
        <Show when={rowSliderValues(row())}>
          {(values) => <span class="d-out d-values">{values()}</span>}
        </Show>
        {/* Beskjedene CAS viser under raden, uten knappene. */}
        <Show when={row().fromFigure}>{(note) => <Note class="d-note" note={note()} />}</Show>
        <Show when={row().newPoints}>{(note) => <Note class="d-note" note={note()} />}</Show>
        <Show when={row().note}>{(note) => <Note class="d-note" note={note()} />}</Show>
      </span>
      {props.children}
    </div>
  );
}

/** En formel i et tekstsvar: et eget element med LaTeX-en, som klikk på svar (D342) bygger på. */
export function AnswerMath(props: { latex: string }) {
  return (
    <span class="ta-math" contenteditable="false" data-latex={props.latex}>
      <Formula latex={props.latex} />
    </span>
  );
}

/** Bitene på én linje i et tekstsvar. */
export function AnswerPieces(props: { pieces: Piece[] }) {
  return (
    <For each={props.pieces}>
      {(piece) => (piece.kind === "math" ? <AnswerMath latex={piece.latex} /> : <>{piece.text}</>)}
    </For>
  );
}

/** Tekstsvaret slik det står ferdig: én `p` per linje. */
export function AnswerParagraphs(props: { text: string }) {
  return (
    <For each={answerLines(props.text.replace(/\s+$/, ""))}>
      {(pieces) => (
        <p class="d-answer">
          <Show when={pieces.length} fallback={" "}>
            <AnswerPieces pieces={pieces} />
          </Show>
        </p>
      )}
    </For>
  );
}

function cellStyle(cell: DeliveryCell | undefined): JSX.CSSProperties {
  return {
    color: cellInk(cell?.background),
    "font-weight": cell?.bold ? 700 : 400,
    "text-align": cell?.align === "right" ? "right" : cell?.align === "center" ? "center" : "left",
    background:
      cell?.background != null ? "#" + cell.background.toString(16).padStart(6, "0") : undefined,
    border: cell?.border ? "1px solid currentColor" : undefined,
  };
}

/** Cellene i bånd på seks kolonner, så en bred tabell ikke blir for trang. */
function bands(cells: DeliveryCell[]) {
  const byBand = new Map<number, Map<number, Map<number, DeliveryCell>>>();
  for (const cell of cells) {
    const band = Math.floor(cell.col / 6);
    let rows = byBand.get(band);
    if (!rows) {
      rows = new Map();
      byBand.set(band, rows);
    }
    let row = rows.get(cell.row);
    if (!row) {
      row = new Map();
      rows.set(cell.row, row);
    }
    row.set(cell.col, cell);
  }
  return [...byBand]
    .sort(([a], [b]) => a - b)
    .map(([, rows]) => ({
      cols: [...new Set([...rows.values()].flatMap((r) => [...r.keys()]))].sort((a, b) => a - b),
      rows: [...rows].sort(([a], [b]) => a - b),
    }));
}

/**
 * Regnearket til en deloppgave: verdiene og hele formeltabellen (Q29), med diagrammene ved siden
 * av. Hver tabellrad er et barn av `data-split`, så en lang tabell kan deles mellom sider.
 */
/**
 * Diagrammet tegnes i figurbredden (340 px av 640 enheter); tekstene gjøres større, så de leses
 * omtrent som aksetallene i CAS-figuren (ca. 12 px), ikke skalert ned med tegningen (G2).
 */
const CHART_TEXT = 1.6;

export function SheetPart(props: { cells: DeliveryCell[]; charts: ChartView[] }) {
  const parts = () => bands(props.cells);
  return (
    <div class="d-work d-sheet">
      <div class="d-rows" data-split>
        <For each={[false, true]}>
          {(formulas) => (
            <>
              <h4 class="d-sub">
                {t("answers.sheet")} · {formulas ? t("sheet.formulas") : t("sheet.values")}
              </h4>
              <For each={parts()}>
                {(band) => (
                  <>
                    <div class="d-cells d-columns">
                      <b>#</b>
                      <For each={band.cols}>{(c) => <b>{columnName(c)}</b>}</For>
                    </div>
                    <For each={band.rows}>
                      {([r, data]) => (
                        <div class="d-cells">
                          <b>{r + 1}</b>
                          <For each={band.cols}>
                            {(c) => (
                              <span style={cellStyle(data.get(c))}>
                                {(formulas ? data.get(c)?.formula : null) ??
                                  data.get(c)?.text ??
                                  ""}
                              </span>
                            )}
                          </For>
                        </div>
                      )}
                    </For>
                  </>
                )}
              </For>
            </>
          )}
        </For>
      </div>
      <Show when={props.charts.length}>
        <div class="d-aside d-charts" data-aside>
          <For each={props.charts}>
            {(chart) => (
              <div class="d-chart">
                <SheetChart data={chart} textScale={CHART_TEXT} />
              </div>
            )}
          </For>
        </div>
      </Show>
    </div>
  );
}

/** Koden i full bredde med linjenumre. Hver linje er et barn av `data-split`. */
export function PythonCode(props: { code: string }) {
  return (
    <div class="d-python">
      <h4 class="d-sub">{t("answers.python")}</h4>
      <ol class="d-codelines" data-split>
        <For each={props.code.split(/\r?\n/)}>{(line) => <li>{line || " "}</li>}</For>
      </ol>
    </div>
  );
}

/**
 * Utskriften fra siste kjøring til venstre og plottene til høyre. `picture` gir bildet (en
 * `data:`-adresse), eller `null` når det ikke lot seg vise; `undefined` mens det hentes.
 */
export function PythonRun(props: {
  program: DeliveryPython;
  output: OutputClip;
  picture: (image: DeliveryImage) => string | null | undefined;
}) {
  // Roten er et element, ikke en `Show`: sidedelingen setter blokken rett inn i siden.
  return (
    <div class="d-work d-pyrun">
      <div class="d-rows" data-split>
        <h4 class="d-sub">{t("delivery.output")}</h4>
        <Show when={props.program.outdated}>
          <p class="d-outdated">{t("delivery.outputOutdated")}</p>
        </Show>
        <For each={props.output.head}>{(line) => <pre class="d-code">{line || " "}</pre>}</For>
        <Show when={props.output.omitted > 0}>
          <pre class="d-code d-omitted">
            {t("delivery.outputOmitted", { n: props.output.omitted })}
          </pre>
        </Show>
        <For each={props.output.tail}>{(line) => <pre class="d-code">{line || " "}</pre>}</For>
      </div>
      <Show when={props.program.images.length}>
        <div class="d-aside d-plots" data-aside>
          <For each={props.program.images}>
            {(image) => <Picture image={image} src={props.picture(image)} />}
          </For>
        </div>
      </Show>
    </div>
  );
}

/** Et bilde med kjent størrelse, så plassen står før det er lastet. */
export function Picture(props: {
  image: DeliveryImage;
  src: string | null | undefined;
  class?: string;
}) {
  // Et bilde motoren godtar, kan likevel være umulig for nettleseren å dekode.
  const [broken, setBroken] = createSignal(false);
  return (
    <Show
      when={props.src !== null && !broken()}
      fallback={
        <p class="d-outdated">
          {props.image.alt} ({t("delivery.imageBroken")})
        </p>
      }
    >
      <img
        class={props.class ?? "d-picture"}
        src={props.src ?? undefined}
        alt={props.image.alt}
        width={props.image.width}
        height={props.image.height}
        onError={() => setBroken(true)}
      />
    </Show>
  );
}
