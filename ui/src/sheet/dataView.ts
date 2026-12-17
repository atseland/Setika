// Måledata og diagrammer sendt til grafikken: utsnittet legges rundt punktene, og sendingen
// kvitteres med «Angre».
import type { ChartView, EngineError, Model } from "../generated/dto";
import { flowApi } from "../state/flow";
import { errorText, t } from "../i18n";
import { showPanel } from "../state/layout";
import {
  applySettings,
  docSettings,
  holdAutoRatio,
  ratioOf,
  refreshSettings,
  studentRatio,
} from "../state/prefs";
import type { Camera, Size } from "../canvas/render";
import { change, documentState, fail, objects, pauseAll } from "../state";
import { inform } from "../state/toast";
import { cameras, requestFit } from "../state/viewstate";
import { sheetApi } from "./sheet";

/** Luft rundt punktene, som andel av utstrekningen på hver side. */
const MARGIN = 0.15;
/** Så mye kan den ene aksen bli skviset før aksene får ulik målestokk. */
const SQUEEZE = 4;

/** Midten og utstrekningen med luft; like verdier får en utstrekning å vises i. */
function range(values: number[]): [middle: number, span: number] {
  const low = Math.min(...values);
  const high = Math.max(...values);
  const span = high - low || Math.abs(high) || 1;
  return [(low + high) / 2, span * (1 + 2 * MARGIN)];
}

/**
 * Kameraet som viser alle punktene i en visning med størrelsen `size`. Forholdet mellom aksene,
 * `ratio`, beholdes så lenge begge får brukbar plass; ellers likt, og ellers det punktene krever.
 * `keep`: forholdet skal stå uansett.
 */
function around(points: [number, number][], size: Size, ratio: number, keep = false) {
  const [cx, width] = range(points.map((p) => p[0]));
  const [cy, height] = range(points.map((p) => p[1]));
  const filling = size.height / height / (size.width / width);
  const usable = (r: number) => r / filling <= SQUEEZE && filling / r <= SQUEEZE;
  const chosen = keep ? ratio : ([ratio, 1].find(usable) ?? filling);
  const scale = Math.min(size.width / width, size.height / (height * chosen));
  return { camera: { cx, cy, scale } satisfies Camera, ratio: chosen };
}

/**
 * Legg utsnittet i `view` rundt punktene. Gir `true` når aksene måtte få ny målestokk. Gjelder ikke
 * `valid` lenger når grafikken har en størrelse, endres ingenting. `keep`: elevens målestokk står.
 */
export async function fitPoints(
  points: [number, number][],
  valid: () => boolean = () => true,
  keep = false,
  /** Objektene punktene står i: aksene følger dem så lenge ett av dem er synlig (E80). */
  from?: string[],
) {
  const size = await requestFit("graphics");
  // Grafikken kan ha blitt tegnet først i en annen oppgave eller et annet dokument.
  if (!valid()) return false;
  const before = keep ? studentRatio("graphics") : ratioOf("graphics");
  const found = around(points, size, before, keep);
  if (keep) holdAutoRatio("graphics", 1);
  cameras.graphics[1](found.camera);
  if (found.ratio === before) return false;
  const settings = docSettings();
  const graphics = {
    ...settings.graphics,
    lockRatio: found.ratio === 1,
    ratio: found.ratio,
    // En målestokk satt her, er sendingens og ikke elevens (E80, `panels/axes_origin.rs`).
    axesFrom: keep || found.ratio === 1 ? settings.graphics.axesFrom : from,
  };
  await applySettings({ ...settings, graphics }, true);
  return found.ratio !== 1;
}

/**
 * Kopier regresjonen på `range` med `model` til grafikken og vis punktene. Objektene og
 * målestokken legges inn i samme kall, så ett angresteg tar alt (E81). Hadde oppgaven figurer i
 * grafikken fra før (`shared`), står målestokken, og eleven får vite det. Gir feilen når kopien
 * ble avvist.
 */
export async function copyRegression(
  range: string,
  model: Model,
  points: [number, number][],
): Promise<EngineError | undefined> {
  showPanel("graphics");
  const size = await requestFit("graphics");
  const camera = cameras.graphics[0]();
  const before = ratioOf("graphics");
  const found = around(points, size, before);
  const settings = docSettings();
  const graphics = { ...settings.graphics, lockRatio: found.ratio === 1, ratio: found.ratio };
  const reply = await change(
    sheetApi.toGraphics(range, model, { ...settings, graphics }),
    refreshSettings,
  );
  if (!reply) return undefined;
  if (reply.status !== "ok") return reply.error;
  const { ids, shared } = reply.result;
  // Med figurer fra før rammes punktene inn med elevens målestokk.
  const shown = shared ? around(points, size, studentRatio("graphics"), true) : found;
  if (shared) holdAutoRatio("graphics", 1);
  cameras.graphics[1](shown.camera);
  const unequal = !shared && found.ratio !== before && found.ratio !== 1;
  const [data, curve] = ids.map((id) => objects().find((o) => o.id === id)?.name ?? "");
  const revision = documentState().revision;
  const copied = () => t("dataview.copied", { data, model: curve });
  const note = shared ? "sheet.axesShared" : unequal ? "dataview.unequal" : undefined;
  inform(note ? () => `${copied()} ${t(note)}` : copied, "info", {
    action: {
      label: () => t("flow.undo"),
      run: () => {
        pauseAll();
        void change(flowApi.undoAt(revision), refreshSettings).then((undone) => {
          if (undone) cameras.graphics[1](camera);
        });
      },
    },
    valid: () => documentState().revision === revision,
  });
  return undefined;
}

/**
 * Send linjediagrammet eller histogrammet nummer `index` til grafikken. Objektene, aksenavnene og
 * målestokken legges inn i samme kall, så ett angresteg tar alt. Har oppgaven objekter i
 * grafikken fra før (`shared`), rammes figuren inn uten å endre navn og målestokk, og eleven får
 * vite det. `relative`: histogrammet som relativ frekvenstetthet.
 */
export async function sendChart(index: number, relative: boolean, chart: ChartView) {
  try {
    const { points, error, shared } = await sheetApi.chartFigure(index, relative);
    if (error) {
      inform(() => errorText(error), "error");
      return;
    }
    showPanel("graphics");
    const size = await requestFit("graphics");
    const camera = cameras.graphics[0]();
    const ratio = shared ? studentRatio("graphics") : ratioOf("graphics");
    const found = around(points, size, ratio, shared);
    cameras.graphics[1](found.camera);
    const settings = docSettings();
    const graphics = {
      ...settings.graphics,
      xLabel: chart.x,
      yLabel: relative ? t("sheet.relativeDensity") : chart.y,
      // Alltid ulåst: søyler og linjer er ingen form, og små verdier skal fylle PDF-figuren.
      lockRatio: false,
      ratio: found.ratio,
    };
    const next = { ...settings, graphics };
    const reply = await change(
      sheetApi.chartToGraphics({ index, relative, settings: next }),
      refreshSettings,
    );
    if (!reply || reply.error) {
      cameras.graphics[1](camera);
      const refused = reply?.error;
      if (refused) inform(() => errorText(refused), "error");
      return;
    }
    holdAutoRatio("graphics", 1);
    const revision = documentState().revision;
    const sent = chart.kind === "line" ? "sheet.lineSent" : "sheet.histogramSent";
    const done = () => (shared ? `${t(sent)} ${t("sheet.axesShared")}` : t(sent));
    inform(done, "info", {
      action: {
        label: () => t("flow.undo"),
        run: () => {
          pauseAll();
          void change(flowApi.undoAt(revision), refreshSettings).then((undone) => {
            if (undone) cameras.graphics[1](camera);
          });
        },
      },
      valid: () => documentState().revision === revision,
    });
  } catch (reason) {
    fail(reason);
  }
}
