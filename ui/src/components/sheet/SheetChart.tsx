// Samme SVG i arket og på den paginerte besvarelsen.
import { Show } from "solid-js";
import type { ChartView } from "../../generated/dto";
import { t } from "../../i18n";
import { niceAxis, textWidth } from "../../sheet/chartAxis";
import {
  barLabel,
  pointLabels,
  stackLabels,
  unbroken,
  type Bar,
  type Label,
} from "../../sheet/chartLabels";

/** Høyeste y et tall kan ha: rett under navnet på y-aksen. */
const LABEL_TOP = 54;
const color = (i: number) => `var(--sheet-series-${i % 12})`;
const number = (n: number) => String(Number(n.toPrecision(5)));

/** En søyle eller et punkt, og serien den hører til. En tom celle har ingen. */
type Mark = Bar & { series: number };

/** Tallet fra «Vis verdier», med hvit bunn så linjer og søylekanter ikke går gjennom det. */
function value(label: Label) {
  const { cx, cy, size } = label;
  const long = label.rotate ? label.height : label.width;
  return (
    <g transform={label.rotate ? `rotate(-90 ${cx} ${cy})` : undefined}>
      <rect
        class="sheet-value-bg"
        x={cx - long / 2 - 1}
        y={cy - size / 2}
        width={long + 2}
        height={size}
        fill="white"
        fill-opacity="0.9"
      />
      <text class="sheet-value" x={cx} y={cy + size * 0.36} font-size={String(size)}>
        {label.text}
      </text>
    </g>
  );
}

/**
 * Den loddrette aksen: runde steg (1, 2 eller 5 ganger en tierpotens) som rommer verdiene (#78), og
 * `axisX`, der aksetallene slutter til høyre. Venstremargen følger det bredeste aksetallet i skriften
 * det vises med, så minustegnet og første siffer ikke klippes av kanten (#93). Navnet på aksen
 * begynner rett til høyre for `axisX`, så det aldri står oppå et aksetall (#109).
 */
export function valueAxis(d: ChartView, scale: number) {
  const stacked = d.kind === "stacked";
  const limit = (row: (number | null)[], positive: boolean) =>
    row
      .filter((v) => v !== null)
      .reduce(
        (s, v) =>
          stacked
            ? s + (positive ? Math.max(v, 0) : Math.min(v, 0))
            : positive
              ? Math.max(v, s)
              : Math.min(v, s),
        0,
      );
  const axis = niceAxis(
    Math.min(...d.values.map((v) => limit(v, false))),
    Math.max(...d.values.map((v) => limit(v, true))),
  );
  const ticks = axis.ticks.map((v) => ({ v, text: number(v) }));
  const widest = Math.max(...ticks.map((tick) => textWidth(tick.text, 14 * scale)));
  return { low: axis.low, high: axis.high, ticks, axisX: Math.max(68, Math.ceil(widest) + 4) };
}

/** Der navnet på y-aksen begynner, i enheter av `viewBox` (640 bred). */
export const axisNameX = (d: ChartView, scale: number) => valueAxis(d, scale).axisX + 2;

/** `scale`: tekstene ganges med den, så de kan leses når tegningen vises smalere (besvarelsen). */
function drawing(d: ChartView, scale: number) {
  if (!d.values.length)
    return (
      <text x="320" y="170">
        {t("sheet.chartError")}
      </text>
    );
  if (d.kind === "pie") {
    const sectors = d.values.map(([v]) => v ?? 0);
    const sum = sectors.reduce((s, v) => s + v, 0);
    let start = -Math.PI / 2;
    const point = (a: number) => [200 + 122 * Math.cos(a), 174 + 122 * Math.sin(a)].join(" ");
    return sectors.map((v, i) => {
      const fraction = v / sum;
      const a = start;
      start += 2 * Math.PI * fraction;
      return (
        <g fill={color(i)}>
          {fraction === 1 ? (
            <circle cx="200" cy="174" r="122" />
          ) : (
            <path
              d={`M200 174 L${point(a)} A122 122 0 ${fraction > 0.5 ? 1 : 0} 1 ${point(start)} Z`}
            />
          )}
          <text text-anchor="start" x="365" y={60 + 21 * i}>
            {d.labels[i]}
            {d.valueLabels.length ? ` · ${d.valueLabels[i][0]}` : ""}
          </text>
        </g>
      );
    });
  }
  const stacked = d.kind === "stacked",
    hist = d.kind === "histogram";
  const { low, high, ticks, axisX } = valueAxis(d, scale);
  const plotLeft = axisX + 8;
  // Med tall i diagrammet trengs det luft over den høyeste søylen og under en negativ.
  const show = d.valueLabels.length > 0;
  const top = show ? 84 : 66;
  const bottom = show && low < 0 ? 262 : 275;
  const y = (v: number) => bottom - ((v - low) / (high - low)) * (bottom - top);
  const total = d.widths.reduce((a, b) => a + b, 0);
  let left = plotLeft;
  const slots = d.widths.map((w) => {
    const width = ((616 - plotLeft) * w) / total;
    const x = left;
    left += width;
    return { x, width, mid: x + width / 2 };
  });
  // Stablede søyler er smalere med tall, så de tynne segmentene får plass ved siden av.
  const share = stacked && show ? 0.6 : 0.78;
  const bars: Mark[][] = d.values.map((row, i) => {
    const { x, width } = slots[i];
    let pos = 0,
      neg = 0;
    const w = hist ? width : (width * share) / (stacked ? 1 : row.length);
    return row.flatMap((v, j) => {
      if (v === null) return [];
      const from = stacked ? (v < 0 ? neg : pos) : 0;
      if (v < 0) neg += v;
      else pos += v;
      return {
        series: j,
        x: hist ? x : x + (width * (1 - share)) / 2 + (stacked ? 0 : j * w),
        width: w,
        from: y(from),
        to: y(from + v),
        text: show ? d.valueLabels[i][j] : "",
      };
    });
  });
  const labels = show
    ? bars.flatMap((row, i) => {
        const { mid, width } = slots[i];
        if (d.kind === "line")
          return pointLabels(
            row.map((bar) => ({ y: bar.to, text: bar.text })),
            mid,
            width,
            LABEL_TOP,
          );
        return stacked ? stackLabels(row, width, LABEL_TOP) : row.map(barLabel);
      })
    : [];
  return (
    <>
      <text x={axisNameX(d, scale)} y="49" text-anchor="start">
        {d.y}
      </text>
      {/* oxlint-disable-next-line solid/prefer-for -- aksetallene beregnes samlet over */}
      {ticks.map(({ v, text }) => (
        <g>
          <line x1={plotLeft} x2="616" y1={y(v)} y2={y(v)} stroke="var(--sheet-grid)" />
          <text class="sheet-axis-number" x={axisX} y={y(v) + 4} text-anchor="end">
            {text}
          </text>
        </g>
      ))}
      <line x1={plotLeft} x2="616" y1={y(0)} y2={y(0)} stroke="currentColor" />
      {d.kind === "line" &&
        d.series.map((_, j) =>
          unbroken(d.values.map((row) => row[j])).map((part) => (
            <polyline
              fill="none"
              stroke={color(j)}
              stroke-width="2.5"
              points={part.map(({ i, v }) => slots[i].mid + "," + y(v)).join(" ")}
            />
          )),
        )}
      {/* oxlint-disable-next-line solid/prefer-for -- geometrien beregnes samlet fra ett øyeblikksbilde */}
      {bars.map((row, i) => {
        const { mid, width } = slots[i];
        return (
          <g>
            <text
              x={mid}
              y="294"
              font-size={String(
                Math.max(7, Math.min(14 * scale, (width * 1.7) / Math.max(d.labels[i].length, 1))),
              )}
            >
              {d.labels[i]}
            </text>
            {/* oxlint-disable-next-line solid/prefer-for -- søylene er ferdig beregnet over */}
            {row.map((bar) => {
              const j = bar.series;
              const title = d.labels[i] + " · " + d.series[j] + " · " + d.valueTexts[i][j];
              return d.kind === "line" ? (
                <circle cx={mid} cy={bar.to} r="4" fill={color(j)}>
                  <title>{title}</title>
                </circle>
              ) : (
                <rect
                  x={bar.x}
                  y={Math.min(bar.from, bar.to)}
                  width={bar.width}
                  height={Math.abs(bar.from - bar.to)}
                  fill={color(j)}
                  stroke={hist ? "currentColor" : "white"}
                >
                  <title>{title}</title>
                </rect>
              );
            })}
          </g>
        );
      })}
      {/* Tallene ligger over alle søylene, så ingen søyle dekker et tall. */}
      {labels.filter((label) => label !== null).map(value)}
      <Show when={labels.includes(null)}>
        <text x="320" y="354" font-size={String(11 * scale)}>
          {t("sheet.valuesOmitted")}
        </text>
      </Show>
      {/* Histogrammet har én serie, så linjen under er ledig for hvilket tall søylene viser. */}
      <text x="345" y="338" font-size={String(12 * scale)}>
        {d.valueNote}
      </text>
      <text x="345" y="317">
        {d.x}
      </text>
      {d.series.length > 1 &&
        d.series.map((name, j) => (
          <text fill={color(j)} x={((j + 0.5) * 640) / d.series.length} y="343">
            ■ {name}
          </text>
        ))}
    </>
  );
}

/**
 * Diagrammet som SVG. `textScale` (1 i arket) gjør tekstene større i forhold til tegningen: i
 * besvarelsen vises den i figurbredden, og tekstene skal da leses som aksetallene i CAS-figuren.
 */
export default function SheetChart(props: { data: ChartView; textScale?: number }) {
  const scale = () => props.textScale ?? 1;
  return (
    <svg
      class="sheet-chart-svg"
      viewBox="0 0 640 356"
      role="img"
      aria-label={props.data.title || props.data.kind}
      text-anchor="middle"
      font-size={String(14 * scale())}
      fill="currentColor"
    >
      <text x="320" y="24" font-size={String(18 * scale())} font-weight="bold">
        {props.data.title}
      </text>
      {drawing(props.data, scale())}
    </svg>
  );
}
