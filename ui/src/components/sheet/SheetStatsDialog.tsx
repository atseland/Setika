// Statistikk for tallene i et område. Alle tall regnes ut i Rust; her tegnes histogrammet og
// boksplottet som SVG i designsystemets farger. Regresjon skjer i regresjonsflaten (D348):
// «Regresjon …» sender tallparene dit som et øyeblikksbilde.
import { createDeferred, createSignal, For, isPending, Show } from "solid-js";
import { regressionFrom } from "../../sheet/regression";
import { errorText, t, type Key } from "../../i18n";
import {
  columnName,
  rangeName,
  sheetApi,
  type OneVariable,
  type StatsRequest,
} from "../../sheet/sheet";
import { fail, revision } from "../../state";
import Dialog from "../common/Dialog";
import { reasonText } from "../../backend/transport";
import { Glyph } from "../common/Icon";

const unavailable = (reason: unknown) => ({ status: "unavailable" as const, reason });

const WIDTH = 352;

/** Verdi → posisjon, med litt luft når alle verdiene er like. */
function scale(low: number, high: number, from: number, to: number) {
  const [a, b] = low === high ? [low - 1, high + 1] : [low, high];
  return (v: number) => from + ((v - a) / (b - a)) * (to - from);
}

const value = (stats: OneVariable, key: string) =>
  stats.rows.find((r) => r.key === key)?.value ?? "";

/** Rekkefølgen i designet; Rust leverer radene i beregningsrekkefølge. */
const ORDER = [
  "n",
  "sum",
  "mean",
  "median",
  "min",
  "max",
  "q1",
  "q3",
  "stdSample",
  "stdPopulation",
];
const ordered = (stats: OneVariable) =>
  [...stats.rows].sort((a, b) => ORDER.indexOf(a.key) - ORDER.indexOf(b.key));

function Histogram(props: { stats: OneVariable }) {
  const geometry = () => {
    const { bins, five, labels } = props.stats;
    const low = bins[0]?.start ?? five[0];
    const high = bins[bins.length - 1]?.end ?? five[4];
    const x = scale(low, high, 34, 342);
    const tallest = Math.max(1, ...bins.map((b) => b.count));
    const bars = bins.map((b) => {
      const height = (b.count / tallest) * 100;
      const left = x(b.start) + 2;
      return { left, width: x(b.end) - x(b.start) - 4, height, count: b.count };
    });
    return { bars, low: x(low), high: x(high), labels };
  };
  const label = () =>
    t("sheet.stats.histogramLabel", {
      counts: props.stats.bins.map((b) => b.count).join(", "),
      low: props.stats.labels.low,
      high: props.stats.labels.high,
    });
  return (
    <svg width={WIDTH} height="170" viewBox="0 0 352 170" role="img" aria-label={label()}>
      <path class="g-rute" d="M30 30H340M30 70H340M30 110H340" />
      <For each={geometry().bars}>
        {(bar) => (
          <>
            <rect
              class="stats-bar"
              x={bar.left}
              y={142 - bar.height}
              width={bar.width}
              height={bar.height}
            />
            <Show when={bar.count > 0}>
              <text
                class="g-tall"
                x={bar.left + bar.width / 2}
                y={142 - bar.height - 8}
                text-anchor="middle"
              >
                {bar.count}
              </text>
            </Show>
          </>
        )}
      </For>
      <path class="g-akse" d="M30 142H344" />
      {/* Endetallene står inn mot midten fra kantene, så lange tall ikke kuttes. */}
      <text class="g-tall" x={geometry().low} y="162" text-anchor="start">
        {geometry().labels.low}
      </text>
      <text class="g-tall" x={geometry().high} y="162" text-anchor="end">
        {geometry().labels.high}
      </text>
    </svg>
  );
}

function Boxplot(props: { stats: OneVariable }) {
  const x = () => scale(props.stats.five[0], props.stats.five[4], 34, 318);
  const label = () =>
    t("sheet.stats.boxplotLabel", {
      min: value(props.stats, "min"),
      q1: value(props.stats, "q1"),
      median: value(props.stats, "median"),
      q3: value(props.stats, "q3"),
      max: value(props.stats, "max"),
    });
  const ends = () => {
    const [min, q1, median, q3, max] = props.stats.five.map(x());
    return { min, q1, median, q3, max };
  };
  return (
    <svg width={WIDTH} height="80" viewBox="0 0 352 80" role="img" aria-label={label()}>
      <path
        class="stats-line"
        d={`M${ends().min} 28V52M${ends().min} 40H${ends().q1}M${ends().q3} 40H${ends().max}M${ends().max} 28V52`}
      />
      <rect class="stats-bar" x={ends().q1} y="22" width={ends().q3 - ends().q1} height="36" />
      <path d={`M${ends().median} 22v36`} style={{ stroke: "var(--blekk)", "stroke-width": "3" }} />
      <text class="g-tall" x={ends().min} y="74" text-anchor="middle">
        {value(props.stats, "min")}
      </text>
      <text class="g-tall" x={ends().q1} y="74" text-anchor="middle">
        {value(props.stats, "q1")}
      </text>
      <text class="g-tall" x={ends().median} y="14" text-anchor="middle">
        {value(props.stats, "median")}
      </text>
      <text class="g-tall" x={ends().q3} y="74" text-anchor="middle">
        {value(props.stats, "q3")}
      </text>
      <text class="g-tall" x={ends().max} y="74" text-anchor="middle">
        {value(props.stats, "max")}
      </text>
    </svg>
  );
}

export default function SheetStatsDialog(props: { request: StatsRequest; onClose: () => void }) {
  // oxlint-disable-next-line solid/reactivity -- fast: `Show keyed` i SheetPanel lager ny dialog for en ny forespørsel
  const { range, area: whole, part: firstPart } = props.request;
  const [problem, setProblem] = createSignal<string>();
  /** Kolonnene hver for seg, når merkingen har flere (men ikke uoverkommelig mange). */
  const columns =
    whole.right > whole.left && whole.right - whole.left < 26
      ? Array.from({ length: whole.right - whole.left + 1 }, (_, i) => {
          const col = whole.left + i;
          return {
            name: columnName(col),
            range: rangeName({ active: { col, row: whole.top }, end: { col, row: whole.bottom } }),
          };
        })
      : [];
  /** Regresjon trenger x i én kolonne og y i den neste. */
  const paired = whole.right - whole.left === 1;
  const [part, setPart] = createSignal(firstPart ?? range);

  const stats = createDeferred(
    () => {
      revision();
      return sheetApi.statsOne(part()).catch(unavailable);
    },
    { loadingValue: undefined },
  );
  const result = () => {
    const reply = stats();
    return reply?.status === "ok" ? reply.result : undefined;
  };
  const failure = () => {
    const reply = stats();
    if (reply?.status === "unavailable")
      return t("engine.failed", { reason: reasonText(reply.reason) });
    return reply?.status === "error" ? errorText(reply.error) : problem();
  };

  /** «8 tall fra kolonne A» når tallene kommer fra én kolonne. */
  const subtitle = () => {
    const values = result();
    if (!values) return undefined;
    const count = value(values, "n");
    const single =
      whole.right === whole.left
        ? columnName(whole.left)
        : columns.find((c) => c.range === part())?.name;
    return single
      ? t("sheet.stats.subColumn", { count, column: single })
      : t("sheet.stats.sub", { count });
  };

  /** Send tallparene til regresjonsflaten som et øyeblikksbilde (D139, D348). */
  async function toRegression() {
    setProblem(undefined);
    try {
      const reply = await sheetApi.pairs(range);
      if (reply.status === "error") {
        setProblem(errorText(reply.error));
        return;
      }
      await regressionFrom(
        reply.result.map(([x, y]) => [String(x), String(y)]),
        [],
        props.onClose,
      );
    } catch (reason) {
      fail(reason);
    }
  }

  /** Tallene som tekst, én verdi per linje: navn, tabulator, verdi. */
  function numbers(): string {
    const values = result();
    return values
      ? ordered(values)
          .map((r) => `${t(`sheet.stat.${r.key}` as Key)}\t${r.value}`)
          .join("\n")
      : "";
  }
  /** Motoren har ikke svart for gjeldende kolonne ennå; da er tallene som vises, fra før. */
  const waiting = () => stats() === undefined || isPending(stats);
  const copyNumbers = () => {
    const text = waiting() ? "" : numbers();
    if (text) void navigator.clipboard.writeText(text).catch(fail);
  };

  return (
    <Dialog
      title={t("sheet.stats.title", { range })}
      subtitle={subtitle()}
      onCancel={props.onClose}
    >
      <div class="stats">
        <button
          type="button"
          class="ikonknapp stats-close"
          aria-label={t("common.close")}
          title={t("common.close")}
          onClick={() => props.onClose()}
        >
          <Glyph d="M6 6l12 12M18 6 6 18" />
        </button>
        <Show when={columns.length > 0}>
          <label class="stats-pick">
            {t("sheet.stats.data")}
            <select
              class="felt liten-felt tekst"
              value={part()}
              onChange={(e) => setPart(e.currentTarget.value)}
            >
              <option value={range} selected={part() === range}>
                {t("sheet.stats.all")}
              </option>
              <For each={columns}>
                {(c) => (
                  <option value={c.range} selected={part() === c.range}>
                    {t("sheet.stats.column", { column: c.name })}
                  </option>
                )}
              </For>
            </select>
          </label>
        </Show>
        <Show when={columns.length > 0 && part() === range}>
          <p class="hjelp">{t("flow.mixedColumns")}</p>
        </Show>
        <Show when={failure()}>
          <p class="error" role="alert">
            {failure()}
          </p>
        </Show>
        <Show when={result()}>
          {(values) => (
            <div class="stats-body">
              <dl class="stats-values">
                <For each={ordered(values())}>
                  {(row) => (
                    <div data-stat={row.key}>
                      <dt>{t(`sheet.stat.${row.key}` as Key)}</dt>
                      <dd>{row.value}</dd>
                    </div>
                  )}
                </For>
              </dl>
              <div class="stats-plots">
                <h3 class="gruppetittel">{t("sheet.stats.histogram")}</h3>
                <Histogram stats={values()} />
                <h3 class="gruppetittel">{t("sheet.stats.boxplot")}</h3>
                <Boxplot stats={values()} />
              </div>
            </div>
          )}
        </Show>
        <div class="dialogfot">
          <button
            type="button"
            class="tekstknapp kant venstre"
            disabled={waiting() || numbers() === ""}
            onClick={copyNumbers}
          >
            <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
              <rect x="8" y="8" width="12" height="12" rx="2" />
              <path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2" />
            </svg>
            {t("sheet.stats.copy")}
          </button>
          <button
            type="button"
            class={["tekstknapp", paired ? "kant" : "primar"]}
            onClick={() => props.onClose()}
          >
            {t("common.close")}
          </button>
          <Show when={paired}>
            <button type="button" class="tekstknapp primar" onClick={() => void toRegression()}>
              {t("cas.next.regression")}
            </button>
          </Show>
        </div>
      </div>
    </Dialog>
  );
}
