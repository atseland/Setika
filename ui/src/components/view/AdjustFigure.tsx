// «Juster» (docs/besvarelse.md U6, A3): eleven flytter og zoomer utsnittet til figuren for én
// deloppgave. Utsnittet lagres per oppgave og bokstav når eleven trykker «Ferdig» (P5); «Tilpass»
// gir det tilpassede tilbake, og da lagres ingenting.
import { createSignal, onCleanup, onSettled, Show, untrack } from "solid-js";
import { answerApi, FIGURE_H, FIGURE_W, outdated } from "../../answers/answers";
import { svgUrl } from "../../canvas/canvas";
import type { Bounds } from "../../generated/dto";
import { t } from "../../i18n";
import { coalescing } from "../../backend/queue";
import { fail } from "../../state";
import Dialog from "../common/Dialog";

/**
 * Forhåndsvisningen er figuren slik den står i besvarelsen og PDF-en, tegnet i samme mål og vist
 * forstørret til dialogens bredde (#61), så aksetallene og rutenettet er de samme.
 */
const W = FIGURE_W;
const H = FIGURE_H;
/** Plass rundt utsnittet i feltet, i figurens piksler: nok til margen et aksetall ved kanten
 * vanligvis får (#108), med figurens sideforhold. */
const PAD_X = 24;
const PAD_Y = 18;
/** Ett trykk på + eller −. */
const STEP = 1.25;

function zoomed(
  b: Bounds,
  factor: number,
  x = (b.xmin + b.xmax) / 2,
  y = (b.ymin + b.ymax) / 2,
): Bounds {
  return {
    xmin: x + (b.xmin - x) * factor,
    xmax: x + (b.xmax - x) * factor,
    ymin: y + (b.ymin - y) * factor,
    ymax: y + (b.ymax - y) * factor,
  };
}

/** Utsnittet utvidet om midten så en enhet er like lang begge veier i bildet (B25). */
function equalScale(b: Bounds): Bounds {
  const per = Math.max((b.xmax - b.xmin) / W, (b.ymax - b.ymin) / H);
  const [cx, cy] = [(b.xmin + b.xmax) / 2, (b.ymin + b.ymax) / 2];
  return {
    xmin: cx - (per * W) / 2,
    xmax: cx + (per * W) / 2,
    ymin: cy - (per * H) / 2,
    ymax: cy + (per * H) / 2,
  };
}

/** Er en enhet like lang vannrett og loddrett i bildet? */
const isEqualScale = (b: Bounds) =>
  Math.abs((b.xmax - b.xmin) / W / ((b.ymax - b.ymin) / H) - 1) < 1e-6;

export default function AdjustFigure(props: {
  /** Oppgaven figuren hører til; den trenger ikke være valgt. */
  source: number;
  letter: string | null;
  /** `saved` er utsnittet som ble lagret (`null`: tilpasset), eller `undefined` når eleven avbrøt. */
  onClose: (saved?: Bounds | null) => void;
}) {
  const [svg, setSvg] = createSignal<string>();
  const [bounds, setBounds] = createSignal<Bounds>();
  /** Utsnittet er det tilpassede; da lagres «ingen valg». */
  const [fitted, setFitted] = createSignal(false);
  let open = true;
  onCleanup(() => void (open = false));
  // Utsnittet hører til oppgaven og bokstaven dialogen ble åpnet for.
  const { task, letter } = untrack(() => ({ task: props.source, letter: props.letter }));

  // Bare det nyeste utsnittet tegnes når eleven drar fort.
  const draw = coalescing(async (wanted: Bounds | null, fit: boolean) => {
    try {
      const figure = await answerApi.figure(task, letter, W, H, wanted, fit);
      if (!open) return;
      setSvg(figure.svg ?? undefined);
      setBounds(figure.bounds);
      if (wanted === null) setFitted(fit || !figure.adjusted);
    } catch (reason) {
      if (open && !outdated(reason)) fail(reason);
    }
  });
  onSettled(() => void draw(null, false));

  const move = (next: Bounds) => {
    setBounds(next);
    setFitted(false);
    void draw(next, false);
  };
  /** Ingenting å gjøre for «1:1»: utsnittet mangler, eller enhetene er allerede like lange. */
  const equalNow = () => {
    const b = bounds();
    return !b || isEqualScale(b);
  };
  const zoomBy = (factor: number) => {
    const from = bounds();
    if (from) move(zoomed(from, factor));
  };

  let drag: { x: number; y: number; from: Bounds } | undefined;
  const unitsPerPx = (b: Bounds, box: DOMRect) => ({
    x: (b.xmax - b.xmin) / box.width,
    y: (b.ymax - b.ymin) / box.height,
  });
  /** viewBoxen til figuren: større enn utsnittet på W × H når figuren har marg (#108). */
  const viewBox = () => {
    const found = /viewBox="([^"]+)"/.exec(svg() ?? "")?.[1] ?? `0 0 ${W} ${H}`;
    const [x = 0, y = 0, width = W, height = H] = found.split(" ").map(Number);
    return { x, y, width, height };
  };
  /** Utsnittet i skjermpiksler: alltid samme rute i feltet, innenfor rammen `PAD_X`/`PAD_Y`, så
   * målestokken ikke endres når margen gjør det. */
  const plotBox = (view: HTMLElement) => {
    const box = view.getBoundingClientRect();
    const scale = view.clientWidth / (W + 2 * PAD_X);
    return new DOMRect(
      box.left + view.clientLeft + PAD_X * scale,
      box.top + view.clientTop + PAD_Y * scale,
      W * scale,
      H * scale,
    );
  };
  /** Bildet plasseres så utsnittet står i ruten; marg ut over rammen klippes i feltet. */
  const imageStyle = () => {
    const v = viewBox();
    const [fw, fh] = [W + 2 * PAD_X, H + 2 * PAD_Y];
    return {
      left: `${((PAD_X + v.x) / fw) * 100}%`,
      top: `${((PAD_Y + v.y) / fh) * 100}%`,
      width: `${(v.width / fw) * 100}%`,
      height: `${(v.height / fh) * 100}%`,
    };
  };

  function pointerDown(event: PointerEvent) {
    const from = bounds();
    if (!from || event.button !== 0) return;
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    drag = { x: event.clientX, y: event.clientY, from };
  }
  function pointerMove(event: PointerEvent) {
    if (!drag) return;
    const per = unitsPerPx(drag.from, plotBox(event.currentTarget as HTMLElement));
    const dx = (event.clientX - drag.x) * per.x;
    const dy = (event.clientY - drag.y) * per.y;
    const b = drag.from;
    move({ xmin: b.xmin - dx, xmax: b.xmax - dx, ymin: b.ymin + dy, ymax: b.ymax + dy });
  }
  const pointerUp = () => void (drag = undefined);

  function wheel(event: WheelEvent) {
    const b = bounds();
    if (!b) return;
    event.preventDefault();
    const box = plotBox(event.currentTarget as HTMLElement);
    const per = unitsPerPx(b, box);
    const x = b.xmin + (event.clientX - box.left) * per.x;
    const y = b.ymax - (event.clientY - box.top) * per.y;
    move(zoomed(b, event.deltaY > 0 ? 1.1 : 1 / 1.1, x, y));
  }

  function keys(event: KeyboardEvent) {
    const b = bounds();
    if (!b) return;
    const step = { x: (b.xmax - b.xmin) / 10, y: (b.ymax - b.ymin) / 10 };
    const shift: Partial<Record<string, [number, number]>> = {
      ArrowLeft: [-step.x, 0],
      ArrowRight: [step.x, 0],
      ArrowUp: [0, step.y],
      ArrowDown: [0, -step.y],
    };
    const by = shift[event.key];
    if (by) {
      event.preventDefault();
      move({
        xmin: b.xmin + by[0],
        xmax: b.xmax + by[0],
        ymin: b.ymin + by[1],
        ymax: b.ymax + by[1],
      });
    } else if (event.key === "+" || event.key === "-") {
      event.preventDefault();
      move(zoomed(b, event.key === "+" ? 1 / STEP : STEP));
    }
  }

  async function finish() {
    try {
      // Valget leses når forhåndsvisningen er ferdig: «Tilpass» rett før gjelder også.
      await draw.idle();
      if (!open) return;
      const chosen = fitted() ? null : (bounds() ?? null);
      await answerApi.setFigure(task, letter, chosen);
      // oxlint-disable-next-line typescript/no-unnecessary-condition -- dialogen kan være lukket under `await`
      if (open) props.onClose(chosen);
    } catch (reason) {
      if (open && !outdated(reason)) fail(reason);
    }
  }

  const title = () =>
    letter ? t("answers.adjustTitle", { letter }) : t("answers.adjustTitleFirst");
  return (
    <Dialog title={title()} onCancel={() => props.onClose()} closable class="answer-adjust">
      <div
        class="answer-adjust-view"
        role="img"
        tabindex={0}
        aria-label={t("answers.dragHint")}
        title={t("answers.dragHint")}
        // Boksen følger dialogens bredde med figurens sideforhold (#61) og en fast ramme rundt
        // utsnittet (#108); dra og rull regner med ruten utsnittet faktisk har (`plotBox`).
        style={{ "aspect-ratio": `${W + 2 * PAD_X} / ${H + 2 * PAD_Y}` }}
        onPointerDown={pointerDown}
        onPointerMove={pointerMove}
        onPointerUp={pointerUp}
        onPointerCancel={pointerUp}
        onWheel={wheel}
        onKeyDown={keys}
      >
        <Show when={svg()}>
          {(source) => <img src={svgUrl(source())} alt="" draggable="false" style={imageStyle()} />}
        </Show>
      </div>
      <div class="actions answer-adjust-actions">
        <span class="answer-adjust-zoom">
          <button
            type="button"
            aria-label={t("answers.zoomOut")}
            title={t("answers.zoomOut")}
            onClick={() => zoomBy(STEP)}
          >
            −
          </button>
          <button
            type="button"
            aria-label={t("answers.zoomIn")}
            title={t("answers.zoomIn")}
            onClick={() => zoomBy(1 / STEP)}
          >
            +
          </button>
          <button type="button" disabled={fitted()} onClick={() => void draw(null, true)}>
            {t("answers.fit")}
          </button>
          <button
            type="button"
            title={t("graphics.equalScale")}
            aria-label={t("graphics.equalScale")}
            disabled={equalNow()}
            onClick={() => {
              const from = bounds();
              if (from) move(equalScale(from));
            }}
          >
            1:1
          </button>
        </span>
        {/* «Avbryt» og «Ferdig» brytes sammen, aldri hver for seg (#110). */}
        <span class="answer-adjust-finish">
          <button type="button" onClick={() => props.onClose()}>
            {t("common.cancel")}
          </button>
          <button type="button" class="tekstknapp primar" onClick={() => void finish()}>
            {t("answers.done")}
          </button>
        </span>
      </div>
    </Dialog>
  );
}
