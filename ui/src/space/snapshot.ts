// Bilde av 3D-visningen: scenen hentes fra motoren og tegnes på nytt i et eget lerret, så det
// virker også når 3D-panelet ikke er fremme. WebGL-bildet leses i samme omgang som det tegnes, og
// tekstene, som i visningen er vanlige elementer over lerretet, skrives oppå.
import { prefsApi } from "../backend/prefsApi";
import { spaceApi } from "../backend/spaceApi";
import "../styles/space.css";
import { call } from "../backend/transport";
import type { Scene } from "../backend/spaceApi";
import { HOME, type Orbit, viewBox } from "./camera";
import { orbit, spaceSize } from "./orbit";
import { context2d, copyPng, cssColors, fontOf, pngData, pngUrl, UNSHOWN } from "../canvas/canvas";
import { MARKS, markOf, type Mark } from "./marks";
import { placeTicks } from "./ticks";

/** Største side på bildet, i piksler. */
const LARGEST = 8192;

/**
 * Utfør `draw` med det lyse temaets farger, uansett hvilket tema appen bruker. `draw` må gjøre alt
 * i ett strekk: da rekker ingenting å bli vist i feil tema.
 */
function inLightTheme(draw: (color: (name: string) => string) => void) {
  const root = document.documentElement;
  const chosen = root.dataset.theme;
  const probe = document.createElement("div");
  probe.className = "space";
  probe.hidden = true;
  root.dataset.theme = "light";
  document.body.append(probe);
  try {
    draw(cssColors(probe));
  } finally {
    probe.remove();
    if (chosen === undefined) delete root.dataset.theme;
    else root.dataset.theme = chosen;
  }
}

export async function snapshot3d(scale: number, transparent: boolean): Promise<HTMLCanvasElement> {
  const shown = spaceSize();
  const size = shown && shown.width >= 1 && shown.height >= 1 ? shown : UNSHOWN;
  const ratio = Math.min(scale, LARGEST / size.width, LARGEST / size.height);
  const camera = orbit();
  return paintScene(camera, size, ratio, transparent, spaceApi.scene(viewBox(camera), "fine"));
}

/** Figuren bruker oppgavens kamera og bare de inkluderte objektene i deloppgaven. */
export async function answerPicture(source: number, letter: string | null, saved: Orbit | null) {
  const camera = saved ?? HOME;
  const scene = call("answer_scene", { source, letter, view: viewBox(camera) });
  const canvas = await paintScene(camera, { width: 480, height: 340 }, 2, false, scene);
  return pngUrl(canvas);
}

async function paintScene(
  camera: Orbit,
  size: { width: number; height: number },
  ratio: number,
  transparent: boolean,
  requested: Promise<Scene>,
) {
  const [{ SpaceRenderer }, scene] = await Promise.all([import("./renderer"), requested]);
  const canvas = document.createElement("canvas");
  canvas.width = Math.round(size.width * ratio);
  canvas.height = Math.round(size.height * ratio);
  const paint = context2d(canvas);
  const renderer = new SpaceRenderer(document.createElement("canvas"));
  try {
    inLightTheme((color) => {
      if (!transparent) {
        paint.fillStyle = color("--surface");
        paint.fillRect(0, 0, canvas.width, canvas.height);
      }
      renderer.resize(size.width, size.height, ratio);
      renderer.setContent(scene, color);
      renderer.render(camera);
      paint.drawImage(renderer.canvas, 0, 0, canvas.width, canvas.height);
      paint.scale(ratio, ratio);
      paint.textBaseline = "top";
      const style = getComputedStyle(document.body);
      const families = {
        body: fontOf(document.body),
        mono: style.getPropertyValue("--font-mono").trim() || "monospace",
        matte: style.getPropertyValue("--font-matte").trim() || fontOf(document.body),
      };
      const write = (text: string, pos: [number, number, number], tint: string, mark: Mark) => {
        const at = renderer.project(pos);
        if (!at.visible || !text) return;
        paint.font = `${mark.italic ? "italic " : ""}${mark.weight} ${mark.size}px ${families[mark.face]}`;
        // Lappen bak teksten i designet er flate-farget; i bildet er det en glorie.
        paint.lineWidth = 4;
        paint.lineJoin = "round";
        paint.strokeStyle = color("--surface");
        paint.strokeText(text, at.x + mark.dx, at.y + mark.dy + 1);
        paint.fillStyle = color(tint);
        // Linjen på skjermen har en piksel luft over bokstavene.
        paint.fillText(text, at.x + mark.dx, at.y + mark.dy + 1);
      };
      const isTick = (l: { style: { color: string } }) => markOf(l.style.color) === MARKS.tick;
      for (const label of renderer.labels)
        if (!isTick(label))
          write(label.text, label.pos, label.style.color, markOf(label.style.color));
      const ticks = renderer.labels.filter(isTick);
      const { min, max } = viewBox(camera);
      const origin = [0, 1, 2].map((a) => Math.min(max[a], Math.max(min[a], 0))) as [
        number,
        number,
        number,
      ];
      const spots = placeTicks(ticks, origin, (at) => renderer.project(at));
      paint.textAlign = "center";
      paint.textBaseline = "middle";
      ticks.forEach((label, i) => {
        const spot = spots[i];
        if (!spot) return;
        paint.font = `${MARKS.tick.weight} ${MARKS.tick.size}px ${families.mono}`;
        paint.lineWidth = 4;
        paint.lineJoin = "round";
        paint.strokeStyle = color("--surface");
        paint.strokeText(label.text, spot.x, spot.y);
        paint.fillStyle = color(label.style.color);
        paint.fillText(label.text, spot.x, spot.y);
      });
      paint.textAlign = "start";
      paint.textBaseline = "top";
      for (const p of renderer.points) write(p.label ?? "", p.pos, p.style.color, MARKS.point);
    });
  } finally {
    renderer.dispose();
  }
  return canvas;
}

export async function save3dPng(scale: number, transparent: boolean, pdf = false) {
  const canvas = await snapshot3d(scale, transparent);
  return prefsApi.savePng(pngData(canvas), undefined, pdf);
}

export const copy3dImage = (scale: number, transparent: boolean) =>
  copyPng(snapshot3d(scale, transparent));
