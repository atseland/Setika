// «Sett inn i besvarelsen» (D340, D341 Q26–27): grafikkfeltet som et bilde, ett bilde per innsetting,
// i deloppgaven fanen hører til. Bildet tegnes på nytt (ikke et skjermbilde av DOM-en), så det
// alltid er lyst og skarpt, uten knapper, uansett tema og skriftstørrelse.
import { call } from "../backend/transport";
import { context2d, cssColors, pngData } from "../canvas/canvas";
import { drawChart, type Look } from "../components/probability/ProbabilityChart";
import { change } from "../state";
import type { Chart } from "./probability";

/** Det grafikkfeltet viser. */
export interface Figure {
  title: string;
  chart: Chart;
  look: Look;
  /** Boksen øverst til høyre: navn og verdi per rad. */
  box: [string, string][];
  /** Linjen under radene i boksen (konklusjonen i en hypotesetest). */
  note?: string;
  /** Tegnforklaringen over grafen når normaltilnærmingen er tegnet: fordelingen og tilnærmingen. */
  legend?: [string, string];
  /** Kommandoen som gir samme verdi i en CAS-rad. */
  command?: string;
  /** Teksten til skjermleser: hele utregningen. */
  alt: string;
}

const WIDTH = 900;
const CHART_HEIGHT = 440;
const PAD = 20;
const SCALE = 2;
const LINE = 22;

/** Lyse farger fra designsystemet (src/design/tokens.css), under navnene grafen bruker. */
const LIGHT: Record<string, string> = {
  "--blekk": "#152936",
  "--ink": "#152936",
  "--axis": "#152936",
  "--blekk-dempet": "#506171",
  "--axis-label": "#506171",
  "--muted": "#506171",
  "--linje": "#d4dddf",
  "--grid": "#d4dddf",
  "--flate": "#ffffff",
  "--papir": "#f0f5f5",
  "--kontur": "#7a869e",
  "--matte": "#006b63",
  "--accent": "#006b63",
  "--obj-2": "#9a5a00",
};

/** Bildet som PNG i base64, slik motoren tar imot det. */
export function figurePng(figure: Figure): string {
  const fonts = cssColors(document.documentElement);
  const color = (name: string) => LIGHT[name] ?? fonts(name);
  const lines = Math.max(figure.box.length + (figure.note ? 1 : 0), figure.legend ? 2 : 0);
  const top = PAD + LINE + 12 + lines * LINE;
  const height = top + CHART_HEIGHT + (figure.command ? LINE + PAD : PAD);
  const canvas = document.createElement("canvas");
  canvas.width = WIDTH * SCALE;
  canvas.height = height * SCALE;
  const ctx = context2d(canvas);
  ctx.scale(SCALE, SCALE);
  ctx.fillStyle = LIGHT["--flate"];
  ctx.fillRect(0, 0, WIDTH, height);

  const text = `${color("--font-tekst")}`;
  const mono = `${color("--font-mono")}`;
  ctx.textBaseline = "alphabetic";
  ctx.fillStyle = LIGHT["--blekk"];
  ctx.font = `600 17px ${text}`;
  ctx.textAlign = "left";
  ctx.fillText(figure.title, PAD, PAD + 17);

  // Tegnforklaringen under tittelen, som over grafen i grafikkfeltet.
  if (figure.legend) {
    ctx.font = `14px ${text}`;
    const y = PAD + 17 + LINE + 4;
    let x = PAD;
    figure.legend.forEach((label, i) => {
      if (i === 0) {
        ctx.fillStyle = LIGHT["--matte"];
        ctx.fillRect(x, y - 9, 16, 8);
      } else {
        ctx.strokeStyle = LIGHT["--obj-2"];
        ctx.lineWidth = 2;
        ctx.setLineDash([4, 3]);
        ctx.beginPath();
        ctx.moveTo(x, y - 5);
        ctx.lineTo(x + 16, y - 5);
        ctx.stroke();
        ctx.setLineDash([]);
      }
      ctx.fillStyle = LIGHT["--blekk"];
      ctx.fillText(label, x + 22, y);
      x += 22 + ctx.measureText(label).width + 20;
    });
  }

  // Boksen øverst til høyre, som i grafikkfeltet.
  if (figure.box.length > 0) {
    ctx.font = `15px ${text}`;
    const rows = figure.box.length + (figure.note ? 1 : 0);
    const width = Math.max(
      200,
      ...figure.box.map(([k, v]) => ctx.measureText(k).width + ctx.measureText(v).width + 40),
      figure.note ? ctx.measureText(figure.note).width + 24 : 0,
    );
    const left = WIDTH - PAD - width;
    ctx.strokeStyle = LIGHT["--linje"];
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.roundRect(left + 0.5, PAD + 0.5, width, rows * LINE + 12, 6);
    ctx.stroke();
    figure.box.forEach(([k, v], i) => {
      const y = PAD + 6 + (i + 1) * LINE - 6;
      ctx.textAlign = "left";
      ctx.fillStyle = LIGHT["--blekk-dempet"];
      ctx.fillText(k, left + 12, y);
      ctx.textAlign = "right";
      ctx.fillStyle = LIGHT["--blekk"];
      ctx.fillText(v, left + width - 12, y);
    });
    if (figure.note) {
      ctx.textAlign = "left";
      ctx.fillStyle = LIGHT["--blekk"];
      ctx.fillText(figure.note, left + 12, PAD + 6 + rows * LINE - 6);
    }
  }

  ctx.save();
  ctx.translate(0, top);
  drawChart(ctx, figure.chart, figure.look, WIDTH, CHART_HEIGHT, color);
  ctx.restore();

  if (figure.command) {
    ctx.font = `14px ${mono}`;
    ctx.textAlign = "left";
    ctx.fillStyle = LIGHT["--blekk-dempet"];
    ctx.fillText(figure.command, PAD, top + CHART_HEIGHT + LINE);
  }
  return pngData(canvas);
}

/** Legg bildet inn i besvarelsen, i deloppgaven `letter` (`""`: oppgaven uten deloppgave). Svaret
 * er bildets id, eller `undefined` når det ikke gikk (feilen er da vist). */
export const insertFigure = (letter: string, figure: Figure) =>
  change(
    call("answer_add_image", {
      letter: letter === "" ? null : letter,
      base64: figurePng(figure),
      alt: figure.alt,
    }),
  );
