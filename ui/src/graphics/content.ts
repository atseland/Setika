// Det motoren gir en grafikkvisning å tegne: tegnelisten for utsnittet, og gummistrikken til
// verktøyet under pekeren.
import { createEffect, createSignal } from "solid-js";
import { api, type DrawList, type GraphicsFrame, type Vec2, type ViewId } from "../backend/api";
import { t } from "../i18n";
import { tool } from "../state/layout";
import type { Camera, Size } from "../canvas/render";
import { coalescing } from "../backend/queue";
import { drawingHeld, drawRevision, fail, revision } from "../state";
import { sawInView, watched } from "../state/outside";
import { pending, viewportOf } from "../state/viewstate";
import { createWording } from "../shared/wording";
import { EngineUnavailable, reasonText } from "../backend/transport";

const NOTHING: DrawList = { items: [] };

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

/** Ny tegneliste når utsnittet eller innholdet endres. Eldre svar enn det viste forkastes. */
export function drawListOf(view: ViewId, camera: () => Camera, size: () => Size) {
  const [list, setList] = createSignal<GraphicsFrame>({
    items: [],
    pointerDecimals: 2,
    outside: [],
    inside: [],
  });
  const [failure, setFailure] = createWording();
  let requested = 0;
  let shown = 0;
  /** Innholdet og utsnittet sist bedt om; et nytt kamera- eller størrelsesobjekt med samme verdi gir ikke et nytt kall. */
  let last = "";
  /** Objektene det sist ble spurt om. At noen av dem ikke følges lenger, trenger ikke et nytt svar. */
  let asked: number[] = [];
  createEffect(
    () => ({
      rev: drawRevision(),
      cam: camera(),
      s: size(),
      watch: watched(),
      held: drawingHeld() || !!pending()[view],
    }),
    ({ rev, cam, s, watch, held }) => {
      if (held || s.width < 1 || s.height < 1) return;
      const viewport = viewportOf(cam, s);
      const key = JSON.stringify([rev, viewport]);
      if (key === last && watch.every((id) => asked.includes(id))) return;
      last = key;
      asked = watch;
      const sequence = ++requested;
      api
        .drawList(view, viewport, watch)
        .then((next) => {
          if (sequence < shown) return;
          shown = sequence;
          setList(next);
          sawInView(next.inside);
          setFailure();
        })
        .catch((reason) => {
          // Samme utsnitt kan be om den igjen.
          if (key === last) last = "";
          // En motor som ikke ble lastet, er sagt én gang (`onEngineUnavailable`).
          if (!(reason instanceof EngineUnavailable))
            setFailure(() => t("engine.failed", { reason: reasonText(reason) }));
        });
    },
  );
  return { list, failure };
}
