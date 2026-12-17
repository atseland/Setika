import { registerPick } from "../../toolbox/workTools";
// 3D-visningen: scenen, tegningen og verktøyene. Innholdet regnes ut av motoren og tegnes av
// `space/renderer.ts`; pekerne, tastene, kamerabevegelsene og merkene over lerretet har hver sin
// modul i `space/`.
import { createEffect, createMemo, createSignal, onSettled, Show } from "solid-js";
import { patternLookup, type A11yObject } from "../../shared/a11y";
import type { Vec2, Viewport } from "../../backend/api";
import { Portal } from "@solidjs/web";
import { t, type Key } from "../../i18n";
import { app, PRESETS, tool } from "../../state/layout";
import { standard, viewBox, type StandardView } from "../../space/camera";
import { spaceKeys, TURN_STEP, ZOOM_STEP } from "../../space/keys";
import { autoSpin, turn, zoom, zoomAt } from "../../space/motion";
import { orbit, orbitMoved, setOrbit, setSpaceSize } from "../../space/orbit";
import { spaceOverlay } from "../../space/overlay";
import { spacePointers } from "../../space/pointer";
import { SpaceRenderer, type Hit, type PointItem } from "../../space/renderer";
import {
  spaceApi,
  type Quality,
  type Scene,
  type SpaceFit,
  type Vec3,
} from "../../backend/spaceApi";
import { change, fail, newGesture, objects, revision } from "../../state";
import "../../styles/space.css";
import { colors } from "../../state/theme";
import { apply, needsValue, picked } from "../../toolbox/tools";
import { EngineUnavailable, reasonText, track } from "../../backend/transport";
import A11yNavigator from "./A11yNavigator";
import { chooseGraph } from "../cas/CasTools";
import ContextMenu from "../common/ContextMenu";
import Icon from "../common/Icon";

import ToolGuide from "../toolbar/ToolGuide";
import { coalescing, serial } from "../../backend/queue";
import { cssColors, pixelRatio } from "../../canvas/canvas";
import { listenZoom, localPoint } from "../../canvas/canvasGestures";
import ViewCorner from "./ViewCorner";
import { createWording } from "../../shared/wording";
import { ariaBool } from "../../shared/aria";

/** Hvor lenge det må være stille før scenen lages i full oppløsning. */
const SETTLE_MS = 220;
/** Kameravalgene i «Visning ▾»-menyen i 3D-verktøyhodet. */
const VIEWS: StandardView[] = ["standard", "top", "front", "side"];

export default function SpaceView() {
  let canvas!: HTMLCanvasElement;
  let container!: HTMLDivElement;
  let overlay!: HTMLDivElement;
  let view: SpaceRenderer | undefined;
  const [ready, setReady] = createSignal(false);
  const [size, setSize] = createSignal({ width: 0, height: 0 });
  const [content, setContent] = createSignal<{
    scene: Scene;
    quality: Quality;
    revision: number;
  }>();
  const [failure, setFailure] = createWording();
  onSettled(() => registerPick((id) => useTool(id)));
  const [selected, rememberSelected] = createSignal<number | null>(null);
  const setSelected = (id: number | null) => {
    rememberSelected(id);
    if ((app() === "cas" || app() === "threeD") && tool() === "move") chooseGraph(id);
  };
  const [hover, setHover] = createSignal<Hit>();
  const [spinning, setSpinning] = createSignal(false);
  const [viewMenu, setViewMenu] = createSignal<{ x: number; y: number; button: HTMLElement }>();
  // Oppsummeringen av visningen, laget i Rust.
  const [summary, setSummary] = createSignal("");
  let enterList: (() => void) | undefined;
  /** Øker når et verktøy har fått et klikk, så punktene det venter med vises. */
  const [clicks, setClicks] = createSignal(0);

  // Henting av scenen.

  // Én forespørsel om gangen; bare det nyeste ønsket sendes.
  const load = coalescing(async (quality: Quality) => {
    const at = revision();
    try {
      const scene = await spaceApi.scene(viewBox(orbit()), quality);
      setContent({ scene, quality, revision: at });
      setFailure();
    } catch (reason) {
      // En motor som ikke ble lastet, er sagt én gang (`onEngineUnavailable`).
      if (!(reason instanceof EngineUnavailable))
        setFailure(() => t("engine.failed", { reason: reasonText(reason) }));
    }
  });

  // Boksen endres bare ved zoom og panorering; rotasjon trenger ingen ny scene.
  const box = createMemo(() => JSON.stringify(viewBox(orbit())));
  let settle: ReturnType<typeof setTimeout> | undefined;
  // Den utsatte hentingen regnes som underveis.
  let settling: (() => void) | undefined;
  const unsettle = () => {
    clearTimeout(settle);
    settling?.();
  };
  createEffect(
    () => [box(), revision(), clicks(), tool()],
    () => {
      void load("coarse");
      settling = track();
      settle = setTimeout(() => {
        void load("fine");
        settling?.();
      }, SETTLE_MS);
      // Ryddes før neste kjøring og når visningen lukkes.
      return unsettle;
    },
  );

  // Tegning.

  // Slås opp hver gang, så et bytte av tema slår gjennom.
  const color = (name: string) => cssColors(container)(name);
  const marks = spaceOverlay(() => overlay, color);

  let frame = 0;
  function redraw() {
    frame ||= requestAnimationFrame(() => {
      frame = 0;
      if (!view) return;
      view.render(orbit());
      marks.place(view);
    });
  }

  createEffect(
    () => {
      colors();
      // Leses her, så scenen tegnes på nytt når valget eller punktrekkefølgen endres.
      return { ready: ready(), current: content(), pattern: patternLookup() };
    },
    ({ ready, current, pattern }) => {
      if (!ready || !view || !current) return;
      view.setContent(current.scene, color, pattern);
      marks.build(view.labels, view.points);
      redraw();
    },
  );

  createEffect(
    () => {
      const highlight = new Set(picked());
      for (const id of [hover()?.object, selected()]) if (id != null) highlight.add(id);
      content();
      return { ready: ready(), highlight };
    },
    ({ ready, highlight }) => {
      if (!ready || !view) return;
      queueMicrotask(() => {
        view?.highlight(highlight);
        redraw();
      });
    },
  );

  createEffect(
    () => {
      orbit();
      return { ready: ready(), size: size(), ratio: pixelRatio() };
    },
    ({ ready, size: { width, height }, ratio }) => {
      if (!ready || !view || width < 1) return;
      view.resize(width, height, ratio);
      redraw();
    },
  );

  autoSpin(spinning);

  /** Kameraet står i den standardvisningen (til «Se fra»-valget). */
  const isView = (id: StandardView) => {
    const [now, target] = [orbit(), standard(id, orbit())];
    return (
      Math.abs(now.azimuth - target.azimuth) < 1e-3 &&
      Math.abs(now.elevation - target.elevation) < 1e-3
    );
  };

  /** «Vis alt»: kameraet midt på objektene, med hele utstrekningen i boksen. */
  const aim = (box: SpaceFit) => setOrbit((o) => ({ ...o, center: box.center, half: box.half }));
  const fitAll = () =>
    void spaceApi
      .fit()
      .then((box) => box && aim(box))
      .catch(fail);

  function show(next: StandardView) {
    setSpinning(false);
    setOrbit((o) => standard(next, o));
  }

  // Verktøy.

  const clicking = serial();
  function useTool(object: number | null, at?: Vec2, typed?: Vec2) {
    if (needsValue()) return;
    const active = tool();
    const o = orbit();
    const ground = typed
      ? ([typed[0], typed[1], 0] as Vec3)
      : at && view?.meet(at[0], at[1], [o.center[0], o.center[1], 0], [0, 0, 1]);
    // Treff langt utenfor boksen er nesten alltid et klikk mot horisonten.
    const inside =
      ground && (typed || [0, 1].every((i) => Math.abs(ground[i] - o.center[i]) <= o.half * 1.5));
    const click = {
      tool: active,
      object,
      ground: inside ? ([ground[0], ground[1]] as Vec2) : null,
      unitsPerPx: view?.unitsPerPx(inside ? ground : o.center) ?? 0.01,
    };
    void clicking(async () => {
      await apply(await spaceApi.toolClick(click));
      setClicks((n) => n + 1);
    }).catch(fail);
  }

  // Pekere og tastatur.

  const renderer = () => view;

  const pointers = spacePointers({
    canvas: () => canvas,
    renderer,
    pressed: () => setSpinning(false),
    hover: setHover,
    select: setSelected,
    useTool,
  });

  const points = () =>
    (content()?.scene.items ?? []).filter(
      (i): i is PointItem => i.type === "point" && i.object !== null,
    );

  const keys = spaceKeys({
    renderer,
    points,
    selected,
    select: setSelected,
    useTool,
    home: () => show("standard"),
    enterList: () => enterList?.(),
  });

  // Beskrivelse.

  // Utsnittet motoren får: boksen sett ovenfra, med rutesteg på én enhet.
  const box2d = (): Viewport => {
    const { center, half } = orbit();
    return {
      xmin: center[0] - half,
      xmax: center[0] + half,
      ymin: center[1] - half,
      ymax: center[1] + half,
      widthPx: 960,
      heightPx: 960,
    };
  };

  async function moveBy(object: A11yObject, delta: [number, number, number], unit: number) {
    const at = object.position;
    if (!at || at.length < 2) return;
    const next = [at[0] + delta[0], at[1] + delta[1], (at[2] ?? 0) + delta[2]] as Vec3;
    await change(spaceApi.movePoint(object.id, next, unit, newGesture()));
  }

  const selectedText = () => objects().find((o) => o.id === selected())?.text;

  const meshes = () => content()?.scene.items.filter((i) => i.type === "mesh").length ?? 0;
  const tools = (): string[] =>
    app() === "threeD" ? PRESETS.threeD.tools.flatMap((g) => g.tools) : [];

  onSettled(() => {
    try {
      view = new SpaceRenderer(canvas);
      setReady(true);
    } catch {
      setFailure(() => t("space.noWebgl"));
    }
    // Første gang 3D åpnes med objekter i bildet, rammes de inn. Et utsnitt eleven har valgt, står.
    if (!orbitMoved())
      void spaceApi
        .fit()
        .then((box) => box && !orbitMoved() && aim(box))
        .catch(fail);
    const observer = new ResizeObserver(([entry]) => {
      const { width, height } = entry.contentRect;
      setSize({ width, height });
      if (width >= 1 && height >= 1) setSpaceSize({ width, height });
    });
    observer.observe(container);
    const unzoom = listenZoom(canvas, (factor, at) => zoomAt(view, factor, localPoint(canvas, at)));
    return () => {
      observer.disconnect();
      unzoom();
      cancelAnimationFrame(frame);
      view?.dispose();
      view = undefined;
    };
  });

  return (
    <div class="space-view">
      <Portal mount={document.getElementById("space-actions") ?? document.body}>
        <button
          type="button"
          class="tekstknapp kant visning-knapp"
          aria-haspopup="menu"
          aria-expanded={ariaBool(viewMenu() !== undefined)}
          onClick={(event) => {
            const btn = event.currentTarget as HTMLElement;
            if (viewMenu()) {
              setViewMenu(undefined);
            } else {
              const box = btn.getBoundingClientRect();
              setViewMenu({ x: box.left, y: box.bottom + 4, button: btn });
            }
          }}
        >
          <span>{t("space.viewButton")}</span>
          <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
            <path d="m6 9 6 6 6-6" />
          </svg>
        </button>
      </Portal>
      <Show when={viewMenu()}>
        {(open) => (
          <ContextMenu
            x={open().x}
            y={open().y}
            label={t("space.views")}
            returnFocus={open().button}
            onClose={() => setViewMenu(undefined)}
            items={VIEWS.map((id) => ({
              label: t(`space.view.${id}`),
              checked: isView(id),
              run: () => show(id),
            }))}
          />
        )}
      </Show>

      <div
        ref={container}
        class="space"
        data-quality={content()?.quality}
        data-revision={content()?.revision}
        data-meshes={meshes()}
        data-azimuth={orbit().azimuth.toFixed(3)}
        data-elevation={orbit().elevation.toFixed(3)}
        data-half={orbit().half.toFixed(3)}
      >
        <canvas
          ref={canvas}
          tabindex="0"
          role="application"
          aria-label={t("a11y.canvas3d")}
          aria-describedby="space-description"
          style={{
            cursor:
              hover()?.point?.draggable && tool() === "move"
                ? "move"
                : tool() === "move"
                  ? "grab"
                  : "crosshair",
          }}
          onPointerDown={pointers.down}
          onPointerMove={pointers.move}
          onPointerUp={pointers.up}
          onPointerCancel={pointers.end}
          onLostPointerCapture={pointers.end}
          onPointerLeave={() => setHover(undefined)}
          onContextMenu={(e) => e.preventDefault()}
          onKeyDown={keys}
        />
        <div
          ref={overlay}
          class={["space-overlay", { clickable: tool() === "move" }]}
          inert={tool() !== "move"}
        />
        <p id="space-description" class="visually-hidden">
          {summary()}
          <Show when={selectedText()}>
            {(text) => <>{` ${t("space.selected", { text: text() })}`}</>}
          </Show>
        </p>
        <A11yNavigator
          view="graphics3d"
          viewport={box2d}
          selected={selected}
          onSelect={setSelected}
          onPick={(id) => useTool(id)}
          onPoint={(x, y) => useTool(null, undefined, [x, y])}
          onMove={moveBy}
          onSummary={setSummary}
          register={(enter) => (enterList = enter)}
        />
        <ViewCorner
          onHome={() => show("standard")}
          onFit={fitAll}
          onZoomIn={() => zoom(ZOOM_STEP)}
          onZoomOut={() => zoom(1 / ZOOM_STEP)}
        >
          <button
            type="button"
            class="ikonknapp"
            aria-label={t("space.rotateLeft")}
            title={t("space.rotateLeft")}
            onClick={() => turn(-3 * TURN_STEP, 0)}
          >
            <Icon name="rotateLeft" />
          </button>
          <button
            type="button"
            class="ikonknapp"
            aria-label={t("space.rotateRight")}
            title={t("space.rotateRight")}
            onClick={() => turn(3 * TURN_STEP, 0)}
          >
            <Icon name="rotateRight" />
          </button>
          {/* Fortsetter rotasjonen til den slås av; ikke med i designet, men uten den er funksjonen borte. */}
          <button
            type="button"
            class="ikonknapp"
            aria-label={t("space.spin")}
            title={t("space.spin")}
            aria-pressed={ariaBool(spinning())}
            onClick={() => setSpinning((s) => !s)}
          >
            <Icon name={spinning() ? "pause" : "play"} />
          </button>
        </ViewCorner>
        <ToolGuide
          hint={
            tool() !== "move" && tools().includes(tool())
              ? t(`space.hint.${tool()}` as Key)
              : undefined
          }
        />
        <Show when={failure()}>
          <p class="error overlay" role="alert">
            {failure()}
          </p>
        </Show>
      </div>
    </div>
  );
}
