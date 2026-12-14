// Samme SVG i arket og på den paginerte besvarelsen.
import type { ChartView } from "../../generated/dto";
import { t } from "../../i18n";

const color = (i: number) => `var(--sheet-series-${i % 12})`;
const number = (n: number) => String(Number(n.toPrecision(5)));

function drawing(d: ChartView) {
  if (!d.values.length)
    return (
      <text x="320" y="170">
        {t("sheet.chartError")}
      </text>
    );
  if (d.kind === "pie") {
    const sum = d.values.reduce((s, v) => s + v[0], 0);
    let start = -Math.PI / 2;
    const point = (a: number) => [200 + 122 * Math.cos(a), 174 + 122 * Math.sin(a)].join(" ");
    return d.values.map(([v], i) => {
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
            {d.labels[i]} · {number(100 * fraction)}%
          </text>
        </g>
      );
    });
  }
  const stacked = d.kind === "stacked",
    hist = d.kind === "histogram";
  const limit = (row: number[], positive: boolean) =>
    row.reduce(
      (s, v) =>
        stacked
          ? s + (positive ? Math.max(v, 0) : Math.min(v, 0))
          : positive
            ? Math.max(v, s)
            : Math.min(v, s),
      0,
    );
  const low = Math.min(...d.values.map((v) => limit(v, false)));
  const high = Math.max(...d.values.map((v) => limit(v, true))) || (low === 0 ? 1 : 0);
  const y = (v: number) => 275 - ((v - low) / (high - low)) * 209;
  const total = d.widths.reduce((a, b) => a + b, 0);
  let left = 76;
  const slots = d.widths.map((w) => {
    const width = (540 * w) / total;
    const x = left;
    left += width;
    return { x, width, mid: x + width / 2 };
  });
  return (
    <>
      <text x="70" y="49" text-anchor="start">
        {d.y}
      </text>
      {Array.from({ length: 5 }, (_, i) => {
        const v = low + ((high - low) * i) / 4;
        return (
          <g>
            <line x1="76" x2="616" y1={y(v)} y2={y(v)} stroke="var(--sheet-grid)" />
            <text x="68" y={y(v) + 4} text-anchor="end">
              {number(v)}
            </text>
          </g>
        );
      })}
      <line x1="76" x2="616" y1={y(0)} y2={y(0)} stroke="currentColor" />
      {d.kind === "line" &&
        d.series.map((_, j) => (
          <polyline
            fill="none"
            stroke={color(j)}
            stroke-width="2.5"
            points={d.values.map((r, i) => slots[i].mid + "," + y(r[j])).join(" ")}
          />
        ))}
      {/* oxlint-disable-next-line solid/prefer-for -- geometrien beregnes samlet fra ett øyeblikksbilde */}
      {d.values.map((row, i) => {
        const { mid, x, width } = slots[i];
        let pos = 0,
          neg = 0;
        return (
          <g>
            <text
              x={mid}
              y="294"
              font-size={String(
                Math.max(7, Math.min(14, (width * 1.7) / Math.max(d.labels[i].length, 1))),
              )}
            >
              {d.labels[i]}
            </text>
            {/* oxlint-disable-next-line solid/prefer-for -- hver stablet søyle avhenger av alle foregående verdier */}
            {row.map((v, j) => {
              const from = stacked ? (v < 0 ? neg : pos) : 0;
              if (v < 0) neg += v;
              else pos += v;
              const w = hist ? width : (width * 0.78) / (stacked ? 1 : row.length);
              const label = d.labels[i] + " · " + d.series[j] + " · " + number(v);
              return d.kind === "line" ? (
                <circle cx={mid} cy={y(v)} r="4" fill={color(j)}>
                  <title>{label}</title>
                </circle>
              ) : (
                <rect
                  x={hist ? x : x + width * 0.11 + (stacked ? 0 : j * w)}
                  y={Math.min(y(from), y(from + v))}
                  width={w}
                  height={Math.abs(y(from) - y(from + v))}
                  fill={color(j)}
                  stroke={hist ? "currentColor" : "white"}
                >
                  <title>{label}</title>
                </rect>
              );
            })}
          </g>
        );
      })}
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

export default function SheetChart(props: { data: ChartView }) {
  return (
    <svg
      class="sheet-chart-svg"
      viewBox="0 0 640 356"
      role="img"
      aria-label={props.data.title || props.data.kind}
      text-anchor="middle"
      font-size="14"
      fill="currentColor"
    >
      <text x="320" y="24" font-size="18" font-weight="bold">
        {props.data.title}
      </text>
      {drawing(props.data)}
    </svg>
  );
}
