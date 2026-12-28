import { registerPick } from "../../toolbox/workTools";
import { toolHint } from "../../toolbox/customTools";
import { createEffect, createMemo, createSignal, onSettled, Show, untrack } from "solid-js";
import { patterned, patternMarks, type A11yObject } from "../../shared/a11y";
import { api, type Vec2, type ViewId } from "../../backend/api";
import { fitCanvas } from "../../canvas/canvas";
import { listenZoom, localPoint } from "../../canvas/canvasGestures";
import { cameraMotion } from "../../graphics/camera";
import { drawListOf, rubberBand } from "../../graphics/content";
import { regressionOverlay } from "../../sheet/regression";
import { pointsOf, type PointItem } from "../../graphics/hit";
import { graphicsKeys, ZOOM_STEP } from "../../graphics/keys";
import { graphicsPointers } from "../../graphics/pointer";
import { t } from "../../i18n";
import { app, tool } from "../../state/layout";
import {
  commitRatio,
  docSettings,
  equalRatio,
  holdAutoRatio,
  holdRatio,
  isAutoStretched,
  isStretched,
  ratioOf,
  studentRatio,
} from "../../state/prefs";
import { render, toScreen, toWorld, type Camera, type Size } from "../../canvas/render";
import { change, fail, newGesture, objects, taskList } from "../../state";
import { colors } from "../../state/theme";
import { click, picked, pickObject } from "../../toolbox/tools";
import { marked } from "../../state/selection";
import {
  cameraFor,
  cameras,
  fitRequests,
  HOME,
  pending,
  setFitRequests,
  setPending,
  sizes,
  viewportOf,
} from "../../state/viewstate";

import A11yNavigator from "./A11yNavigator";
import { activeObject, chooseGraph } from "../cas/CasTools";
import AxisNames from "./AxisNames";
import GraphicsTexts from "./GraphicsTexts";

import ToolGuide from "../toolbar/ToolGuide";
import OutsideNotice from "./OutsideNotice";
import TraceControls from "./TraceControls";
import ViewCorner from "./ViewCorner";

/** Høyden øverst i tegneflaten (px) der beskjeden om noe utenfor utsnittet står. */
const NOTICE_BAND = 80;

export default function GraphicsView(props: { view: ViewId }) {
  // oxlint-disable-next-line solid/reactivity -- fast per forekomst: Workspace gir «graphics» som tekst
  const view = props.view;
  let canvas!: HTMLCanvasElement;

  const [base, setCamera] = cameras[view];
  // Målestokken loddrett følger dokumentets innstillinger.
  const camera = createMemo<Camera>(() => ({ ...base(), ratio: ratioOf(view) }));
  const [size, setSize] = createSignal<Size>({ width: 0, height: 0 });
  // Et lagret utsnitt settes når visningen har fått en størrelse.
  createEffect(
    () => ({ saved: pending()[view], s: size(), ratio: studentRatio(view) }),
    ({ saved, s, ratio }) => {
      if (!saved || s.width < 1 || s.height < 1) return;
      setCamera(cameraFor(saved, s, ratio));
      setPending(({ [view]: _, ...rest }) => rest);
    },
  );
  // Utsnitt som skal legges etter innholdet, venter også på størrelsen.
  createEffect(
    () => ({ waiting: fitRequests()[view], s: size() }),
    ({ waiting, s }) => {
      if (!waiting || s.width < 1 || s.height < 1) return;
      setFitRequests(({ [view]: _, ...rest }) => rest);
      waiting(s);
    },
  );
  const { list, failure } = drawListOf(view, camera, size);
  const sketch = rubberBand(camera, size);
  // Regresjonsvisningen: modellen stiplet og punktet som er valgt i tabellen.
  const regression = regressionOverlay(camera, size);
  const [cursor, setCursor] = createSignal<Vec2>();
  const [hover, setHover] = createSignal<PointItem>();
  /** Aksen pekeren står over, så den kan dras ut og inn (B25). */
  const [axisHover, setAxisHover] = createSignal<"x" | "y">();
  onSettled(() => registerPick(toolOn));
  const [selected, rememberSelected] = createSignal<number | null>(null);
  const setSelected = (id: number | null, yAxis = false) => {
    rememberSelected(id);
    if ((app() === "cas" || app() === "threeD") && tool() === "move") chooseGraph(id, yAxis);
  };
  // Oppsummeringen av visningen, laget i Rust.
  const [summary, setSummary] = createSignal("");
  let enterList: (() => void) | undefined;

  // Tegner straks med gjeldende kamera, også mens neste tegneliste er underveis.
  createEffect(
    () => {
      docSettings();
      colors();
      // Merkede objekter (Ctrl/Cmd-klikk) vises med glorie, som det valgte.
      const highlight = new Set([...picked(), ...marked()]);
      for (const id of [
        hover()?.object,
        tool() === "move" ? (activeObject() ?? selected()) : selected(),
      ])
        if (id != null) highlight.add(id);
      // Mønstrene følger brukerens valg og fargene, så de leses her. `patterned` skriver det som
      // tegnes (`setDrawn`), og Solid 2 tillater ikke skriving i beregningen, så den kalles i
      // anvendelsen med merkene herfra.
      return {
        marks: patternMarks(),
        s: size(),
        cam: camera(),
        drawList: list(),
        preview: sketch.preview(),
        fitted: regression(),
        highlight,
      };
    },
    ({ s, cam, drawList, preview, fitted, highlight, marks }) => {
      const current = patterned(drawList, marks);
      const { ctx, ratio } = fitCanvas(canvas, s.width, s.height, true);
      if (!ctx) return;
      render(ctx, [current, preview, fitted], cam, s, ratio, highlight);
    },
  );

  const visible = () =>
    !pending()[view] && size().width >= 1 && size().height >= 1
      ? viewportOf(camera(), size())
      : undefined;

  /** Et klikk i punktet `(x, y)`, med pekeren eller skrevet inn med tastaturet. */
  function toolAt(x: number, y: number, object: number | null = null) {
    const { xmin, xmax } = viewportOf(camera(), size());
    click({
      tool: tool(),
      view: view,
      x,
      y,
      unitsPerPx: 1 / camera().scale,
      object,
      xRange: [xmin, xmax],
    });
  }

  /** Gi verktøyet et objekt valgt utenom pekeren; `false` før visningen har en størrelse. */
  function toolOn(object: number) {
    const vp = visible();
    if (!vp) return false;
    pickObject(object, vp);
    return undefined;
  }

  async function moveBy(object: A11yObject, [dx, dy]: [number, number, number], unit: number) {
    const at = object.position;
    await change(
      at
        ? api.movePoint(object.id, at[0] + dx, at[1] + dy, unit, newGesture())
        : api.dragObject(object.id, dx, dy, newGesture()),
    );
  }

  const { zoom, pan, stretch } = cameraMotion(
    (change) =>
      setCamera((b) => {
        const before = ratioOf(view);
        const next = change({ ...b, ratio: before });
        // Et strekk endrer målestokken loddrett; den vises straks og lagres når strekket er ferdig.
        if (next.ratio !== undefined && next.ratio !== before) holdRatio(view, next.ratio);
        return next;
      }),
    size,
  );
  const home = () => setCamera(HOME);
  // Hjulet med Shift (x) eller Alt (y) strekker én akse rundt pekeren; strekket lagres når hjulet
  // har vært stille en stund.
  let settle: ReturnType<typeof setTimeout> | undefined;
  function stretchAt(axis: "x" | "y", factor: number, at: Vec2) {
    const world = toWorld(camera(), size(), at);
    stretch(axis, factor, axis === "x" ? world[0] : world[1]);
    clearTimeout(settle);
    settle = setTimeout(() => void commitRatio(view).catch(fail), 300);
  }
  /** «1:1»: samme målestokk på aksene. Midten av utsnittet og målestokken vannrett beholdes. */
  const equalScale = () => void equalRatio(view).catch(fail);
  /** «Vis alt»: motoren regner rammen og målestokken (samme regel som figuren i besvarelsen). */
  async function fitAll() {
    const s = size();
    if (s.width < 1 || s.height < 1) return;
    const fit = await api.viewFit(s.width, s.height, studentRatio(view));
    if (!fit) return;
    // Motoren kan velge ulik målestokk når innholdet ellers ville blitt en stripe (B25). Den
    // lagres ikke som elevens valg (se `holdAutoRatio`); har eleven selv strukket aksene, står det.
    const ratio = Math.abs(studentRatio(view) - 1) < 1e-9 ? fit.ratio : 1;
    holdAutoRatio(view, ratio);
    setCamera(cameraFor(fit.bounds, s, ratio));
  }

  // Sendingen som satte aksene, er ikke synlig lenger (E80, `panels/axes_origin.rs`): motoren har
  // gitt tilbake x/y og 1:1 i samme angresteg, og utsnittet tilpasses det som er igjen. Et bytte
  // av oppgave tar med seg sitt eget utsnitt.
  createEffect(
    () => {
      const g = docSettings()[view];
      const from = (g.axesFrom?.length ?? 0) > 0;
      const plain = !from && g.lockRatio && !g.xLabel && !g.yLabel;
      return { task: taskList().active, from, plain };
    },
    (now, before) => {
      // Størrelsen og målestokken leses som de er nå, ikke som kilder for effekten.
      if (before?.from && now.plain && before.task === now.task) void untrack(fitAll).catch(fail);
    },
  );

  // Innholdet kan endre seg etter «Vis alt»: trenger det ikke lenger en egen målestokk (en sirkel er
  // kommet til, eller grafen er borte), går aksene tilbake til 1:1.
  let recheck: ReturnType<typeof setTimeout> | undefined;
  createEffect(
    () => (isAutoStretched(view) ? list() : undefined),
    (drawn) => {
      clearTimeout(recheck);
      if (drawn) recheck = setTimeout(() => void keepAutoStretch().catch(fail), 300);
    },
  );
  async function keepAutoStretch() {
    const s = size();
    if (!isAutoStretched(view) || s.width < 1 || s.height < 1) return;
    const fit = await api.viewFit(s.width, s.height, studentRatio(view));
    if (fit && Math.abs(fit.ratio - 1) >= 1e-9) return;
    // Uten egen målestokk vises innholdet med 1:1, så grafen og sirkelen ikke havner utenfor
    // det smale utsnittet «Vis alt» hadde valgt.
    holdAutoRatio(view, 1);
    if (fit) setCamera(cameraFor(fit.bounds, s));
  }

  /** Er det spor i grafikken? Da står knappene for dem øverst til venstre. */
  const traced = () => list().items.some((i) => i.type === "dots" || i.type === "ghost");
  /** Der beskjeden om noe utenfor utsnittet ikke dekker aksene, tallene på dem eller hjelpepillen. */
  const noticeSpot = createMemo(() => {
    const [x, y] = toScreen(camera(), size(), [0, 0]);
    const axis = Math.min(Math.max(x, 0), size().width);
    const side: "left" | "right" = traced() || axis < size().width / 2 ? "right" : "left";
    return {
      side,
      space: side === "left" ? axis : size().width - axis,
      below: tool() !== "move" || (y > 0 && y < NOTICE_BAND),
    };
  });

  const pointers = graphicsPointers({
    canvas: () => canvas,
    camera,
    size,
    list,
    pan,
    zoom,
    stretch,
    stretchDone: () => void commitRatio(view).catch(fail),
    axesVisible: () => docSettings()[view].axesVisible,
    hoverAxis: setAxisHover,
    select: setSelected,
    hover: setHover,
    point: (world) => {
      setCursor(world);
      if (tool() !== "move") sketch.follow(world);
    },
    useTool: toolAt,
  });

  const keys = graphicsKeys({
    list,
    camera,
    points: () => pointsOf(list()),
    pan,
    zoom,
    home,
    selected,
    select: setSelected,
    useTool: toolOn,
    enterList: () => enterList?.(),
  });

  const coordinates = () => {
    const at = cursor();
    if (!at) return undefined;
    const decimals = list().pointerDecimals;
    return `(${at[0].toFixed(decimals)}, ${at[1].toFixed(decimals)})`;
  };

  const selectedText = () => {
    const text = objects().find((o) => o.id === selected())?.text;
    return text ? ` ${t("graphics.selected", { text })}` : "";
  };

  onSettled(() => {
    const observer = new ResizeObserver(([entry]) => {
      const { width, height } = entry.contentRect;
      setSize({ width, height });
      if (width >= 1 && height >= 1) sizes[view][1]({ width, height });
    });
    // oxlint-disable-next-line typescript/no-non-null-assertion -- lerretet står alltid i sin egen boks i komponenten
    observer.observe(canvas.parentElement!);
    const unzoom = listenZoom(canvas, (factor, at, axis) =>
      axis ? stretchAt(axis, factor, localPoint(canvas, at)) : zoom(factor, localPoint(canvas, at)),
    );
    // Finnes bare i Chromium og i sikre sammenhenger; ellers følger draingen `pointermove`.
    canvas.addEventListener("pointerrawupdate", pointers.raw);
    return () => {
      observer.disconnect();
      unzoom();
      canvas.removeEventListener("pointerrawupdate", pointers.raw);
    };
  });

  return (
    <div class="graphics">
      {/* Tegneflaten med alt som ligger oppå den, også hjelpepillen. */}
      <div class="graphics-surface">
        <canvas
          ref={canvas}
          tabindex="0"
          role="application"
          aria-label={t("a11y.canvas")}
          aria-describedby={`${view}-description`}
          style={{
            cursor: hover()?.draggable
              ? "move"
              : tool() === "move" && axisHover()
                ? axisHover() === "x"
                  ? "ew-resize"
                  : "ns-resize"
                : tool() === "move"
                  ? "grab"
                  : "crosshair",
          }}
          onPointerDown={pointers.down}
          onPointerMove={pointers.move}
          onPointerUp={pointers.up}
          onPointerCancel={pointers.end}
          onLostPointerCapture={pointers.end}
          onPointerLeave={() => {
            setCursor(undefined);
            setHover(undefined);
            setAxisHover(undefined);
            sketch.leave();
          }}
          onKeyDown={keys}
          onContextMenu={(event) => void pointers.contextMenu(event)}
        />
        <GraphicsTexts list={list()} camera={camera()} size={size()} />
        <AxisNames view={view} list={list()} camera={camera()} size={size()} />
        <p id={`${view}-description`} class="visually-hidden">
          {summary()}
          {selectedText()}
        </p>
        <A11yNavigator
          view={view}
          viewport={visible}
          selected={selected}
          onSelect={setSelected}
          onPick={toolOn}
          onPoint={(x, y) => toolAt(x, y)}
          onMove={moveBy}
          onSummary={setSummary}
          register={(enter) => (enterList = enter)}
        />
        <OutsideNotice
          outside={list().outside}
          {...noticeSpot()}
          onFit={() => void fitAll().catch(fail)}
        />
        <ViewCorner
          view={view}
          onHome={home}
          onFit={() => void fitAll().catch(fail)}
          onEqual={equalScale}
          stretched={isStretched(view)}
          onZoomIn={() => zoom(ZOOM_STEP)}
          onZoomOut={() => zoom(1 / ZOOM_STEP)}
        />
        <TraceControls shown={traced()} />
        <Show when={coordinates()}>
          <p class="coordinates" aria-label={t("graphics.coordinates")}>
            {coordinates()}
          </p>
        </Show>
        <Show when={failure()}>
          <p class="error overlay" role="alert">
            {failure()}
          </p>
        </Show>
        <ToolGuide hint={tool() === "move" ? undefined : toolHint(tool())} />
      </div>
    </div>
  );
}
