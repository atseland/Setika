// Det motoren gir en grafikkvisning å tegne: tegnelisten for utsnittet, og gummistrikken til
// verktøyet under pekeren.
import { createEffect, createSignal } from "solid-js";
import {
  api,
  type DrawList,
  type GraphicsFrame,
  type Vec2,
  type ViewId,
  type Viewport,
} from "../backend/api";
import { nextDraw } from "./drawChanges";
import { t } from "../i18n";
import { tool } from "../state/layout";
import type { Camera, Size } from "../canvas/render";
import { coalescing } from "../backend/queue";
import { drawingHeld, drawRevision, fail, revision } from "../state";
import { pending, viewportOf } from "../state/viewstate";
import { createWording } from "../shared/wording";
import { EngineUnavailable, reasonText } from "../backend/transport";

const NOTHING: DrawList = { items: [] };
const EMPTY: GraphicsFrame = { items: [], stamp: "", base: null, parts: null, pointerDecimals: 2 };

export function rubberBand(camera: () => Camera, size: () => Size) {
  const [preview, setPreview] = createSignal<DrawList>(NOTHING);
  let pointed = false;

  // Bare det nyeste pekerstedet spørres om.
  const ask = coalescing(async ([x, y]: Vec2) => {
    const active = tool();
    try {
      const next = await api.toolPreview(active, viewportOf(camera(), size()), x, y);
      if (active === tool() && pointed) setPreview(next);
    } catch (reason) {
      fail(reason);
    }
  });
  // Skissen gjelder ikke lenger når verktøyet eller innholdet endres.
  createEffect(
    () => {
      tool();
      revision();
    },
    () => void setPreview(NOTHING),
  );

  return {
    preview,
    follow(at: Vec2) {
      pointed = true;
      void ask(at);
    },
    /** Pekeren er borte. */
    leave() {
      pointed = false;
      ask.drop();
      setPreview(NOTHING);
    },
  };
}

/**
 * Ny tegneliste når utsnittet eller innholdet endres. Eldre svar enn det viste forkastes. Motoren
 * sender bare det som er endret siden lista som vises (`drawChanges.ts`).
 */
export function drawListOf(view: ViewId, camera: () => Camera, size: () => Size) {
  const [list, setList] = createSignal<GraphicsFrame>(EMPTY);
  const [failure, setFailure] = createWording();
  let requested = 0;
  let shown = 0;
  /** Lista som vises, hel; merket sendes med neste kall. */
  let shownFrame: GraphicsFrame | undefined;
  /** Innholdet og utsnittet sist bedt om; et nytt kamera- eller størrelsesobjekt med samme verdi gir ikke et nytt kall. */
  let last = "";

  function request(viewport: Viewport, key: string, known: string) {
    const sequence = ++requested;
    api
      .drawList(view, viewport, known)
      .then((reply) => {
        if (sequence < shown) return;
        const next = nextDraw(shownFrame, reply);
        if (next.kind === "same") return;
        if (next.kind === "whole") {
          // Bare det siste kallet henter på nytt; et nyere kall er på vei og gjør det selv.
          if (sequence === requested) request(viewport, key, "");
          return;
        }
        shown = sequence;
        shownFrame = next.frame;
        setList(next.frame);
        setFailure();
      })
      .catch((reason) => {
        // Samme utsnitt kan be om den igjen.
        if (key === last) last = "";
        // En motor som ikke ble lastet, er sagt én gang (`onEngineUnavailable`).
        if (!(reason instanceof EngineUnavailable))
          setFailure(() => t("engine.failed", { reason: reasonText(reason) }));
      });
  }

  createEffect(
    () => ({
      rev: drawRevision(),
      cam: camera(),
      s: size(),
      held: drawingHeld() || !!pending()[view],
    }),
    ({ rev, cam, s, held }) => {
      if (held || s.width < 1 || s.height < 1) return;
      const viewport = viewportOf(cam, s);
      const key = JSON.stringify([rev, viewport]);
      if (key === last) return;
      last = key;
      request(viewport, key, shownFrame?.stamp ?? "");
    },
  );
  return { list, failure };
}
