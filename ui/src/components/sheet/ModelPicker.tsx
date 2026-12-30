// Modellvalget i regresjonen (D338, steg 2): en knapp som åpner en liste med alle modellene i fast
// rekkefølge. Hver modell har kurveikon, formel og R²; en modell som ikke kan brukes på dataene, er
// grå med grunnen. Modellen som er aktiv i lista (pil eller peker), vises med en gang i
// grafikkfeltet; Esc går tilbake til den valgte. Komponenten eier ingen data: panelet gir
// modellene og tar imot valget.
import { Portal, type JSX } from "@solidjs/web";
import { createSignal, createUniqueId, For, onSettled, Show, untrack } from "solid-js";
import { t } from "../../i18n";
import { ariaBool } from "../../shared/aria";
import { watchDismiss } from "../../shared/popup";
import type { RegressionModel } from "../../sheet/regression";
import { pageZoom } from "../../shared/zoom";

/** Det panelet vet om én modell. */
export interface ModelRow {
  kind: RegressionModel;
  /** Formelen i generell form, `y = a·bˣ`. */
  formula: string;
  /** Merket for modeller uten konstantledd (Q13), f.eks. «gjennom origo». */
  mark?: string;
  /** R² som tekst («0.999», «–»), eller tomt mens svaret ventes. */
  r2: string;
  /** Grunnen til at modellen ikke kan brukes; `undefined` når den kan det. */
  reason?: string;
}

/** Skillet i lista: de vanlige modellene over, de spesielle under (utkastet a2-regresjon.html). */
const SPECIAL: RegressionModel = "proportional";

/** Kurveikonene, tegnet for appen (clean room): en liten kurve av samme type som modellen. Funksjoner,
 * så hvert ikon er en egen DOM-node (samme modell står både på knappen og i lista). */
const CURVES: Record<RegressionModel, () => JSX.Element> = {
  linear: () => <path d="M3 19 L27 4" />,
  polynomial: () => <path d="M3 4 Q15 34 27 4" />,
  exponential: () => <path d="M3 19 C14 18 21 14 27 3" />,
  power: () => <path d="M3 20 C6 12 14 7 27 4" />,
  proportional: () => (
    <>
      <path d="M3 20 L27 6" />
      <circle cx="3" cy="20" r="1.8" />
    </>
  ),
  inverseProportional: () => <path d="M5 2 C7 14 12 18 27 19" />,
  logarithmic: () => <path d="M4 20 C6 8 14 6 27 4" />,
  logistic: () => <path d="M3 19 C12 19 13 4 27 4" />,
  sine: () => <path d="M2 11 C6 0 10 0 14 11 S22 22 28 11" />,
  custom: () => (
    <text x="9" y="16" class="curve-f">
      f
    </text>
  ),
};

export function CurveIcon(props: { kind: RegressionModel }) {
  return (
    <svg class="curve-icon" viewBox="0 0 30 22" aria-hidden="true">
      {CURVES[props.kind]()}
    </svg>
  );
}

/** Navnet, formelen og merket, som i lista og på knappen. */
function Label(props: { row: ModelRow }) {
  return (
    <span class="model-label">
      <span class="model-name">{t(`regression.model.${props.row.kind}`)}</span>
      <Show when={props.row.formula}>
        <span class="model-formula">{props.row.formula}</span>
      </Show>
      <Show when={props.row.mark}>
        <span class="model-mark">{props.row.mark}</span>
      </Show>
    </span>
  );
}

export default function ModelPicker(props: {
  rows: readonly ModelRow[];
  chosen: RegressionModel;
  onChoose: (kind: RegressionModel) => void;
  /** Modellen eleven blar til; `undefined` når lista lukkes, så den valgte vises igjen. */
  onPreview: (kind: RegressionModel | undefined) => void;
  disabled?: boolean;
}) {
  let button!: HTMLButtonElement;
  let list!: HTMLDivElement;
  const [open, setOpen] = createSignal(false);
  const [active, setActive] = createSignal(0);
  const id = createUniqueId();
  const chosenRow = () => props.rows.find((r) => r.kind === props.chosen);

  const preview = (index: number) => {
    const row = props.rows.at(index);
    props.onPreview(row && !row.reason ? row.kind : undefined);
  };
  const move = (index: number) => {
    const last = props.rows.length - 1;
    const to = Math.max(0, Math.min(last, index));
    setActive(to);
    preview(to);
    list.querySelector<HTMLElement>(`[data-index="${to}"]`)?.scrollIntoView({ block: "nearest" });
  };
  const close = (focus = true) => {
    setOpen(false);
    props.onPreview(undefined);
    if (focus) button.focus();
  };
  const pick = (index: number) => {
    const row = props.rows.at(index);
    if (!row || row.reason) return;
    props.onChoose(row.kind);
    close();
  };
  const show = () => {
    if (props.disabled) return;
    const at = props.rows.findIndex((r) => r.kind === props.chosen);
    setActive(Math.max(0, at));
    setOpen(true);
  };

  function keys(event: KeyboardEvent) {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    const step: Record<string, number> = { ArrowDown: 1, ArrowUp: -1 };
    if (event.key in step) move(active() + step[event.key]);
    else if (event.key === "Home") move(0);
    else if (event.key === "End") move(props.rows.length - 1);
    else if (event.key === "Enter" || event.key === " ") pick(active());
    else if (event.key === "Escape") close();
    else if (event.key === "Tab") return close(false);
    else return;
    event.preventDefault();
    event.stopPropagation();
  }

  /** Lista under knappen, eller over når det er bedre plass der. */
  function place() {
    const zoom = pageZoom();
    const box = button.getBoundingClientRect();
    const [top, bottom, left] = [box.top / zoom, box.bottom / zoom, box.left / zoom];
    const height = window.innerHeight / zoom;
    const below = height - bottom - 8;
    const above = top - 8;
    const up = list.offsetHeight > below && above > below;
    list.style.minWidth = `${box.width / zoom}px`;
    list.style.left = `${Math.max(4, left)}px`;
    list.style.maxHeight = `${Math.max(below, above) - 4}px`;
    list.style.top = up
      ? `${Math.max(4, top - 4 - list.offsetHeight)}px`
      : `${Math.min(bottom + 4, height - list.offsetHeight - 4)}px`;
  }

  return (
    <>
      <button
        ref={button}
        type="button"
        class="model-picker"
        aria-haspopup="listbox"
        aria-expanded={ariaBool(open())}
        aria-controls={open() ? id : undefined}
        aria-label={t("regression.stepModel")}
        disabled={props.disabled}
        onClick={() => (open() ? close() : show())}
        onKeyDown={(e) => {
          if (open() || !["ArrowDown", "ArrowUp"].includes(e.key)) return;
          e.preventDefault();
          show();
        }}
      >
        <Show when={chosenRow()}>
          {(row) => (
            <>
              <CurveIcon kind={row().kind} />
              <Label row={row()} />
              <span class="model-r2">{row().r2 && `R² = ${row().r2}`}</span>
            </>
          )}
        </Show>
        <svg class="ik chevron" viewBox="0 0 24 24" aria-hidden="true">
          <path d="m6 9 6 6 6-6" />
        </svg>
      </button>
      <Show when={open()}>
        <Portal>
          <ModelList
            ref={(el) => (list = el)}
            id={id}
            rows={props.rows}
            chosen={props.chosen}
            active={active()}
            onActive={(i) => {
              if (i === active()) return;
              setActive(i);
              preview(i);
            }}
            onPick={pick}
            onKeys={keys}
            onMounted={() => {
              place();
              list.focus();
              preview(untrack(active));
              return watchDismiss({
                inside: (target) => list.contains(target),
                onOutside: (byOpener) => close(byOpener),
                onEscape: () => undefined,
                opener: button,
              });
            }}
          />
        </Portal>
      </Show>
    </>
  );
}

function ModelList(props: {
  ref: (el: HTMLDivElement) => void;
  id: string;
  rows: readonly ModelRow[];
  chosen: RegressionModel;
  active: number;
  onActive: (index: number) => void;
  onPick: (index: number) => void;
  onKeys: (event: KeyboardEvent) => void;
  onMounted: () => () => void;
}) {
  let el!: HTMLDivElement;
  // oxlint-disable-next-line solid/reactivity -- lyttere legges én gang når lista er på plass
  onSettled(() => props.onMounted());
  const optionId = (i: number) => `${props.id}-${i}`;
  return (
    <div
      ref={(div) => {
        el = div;
        props.ref(div);
      }}
      id={props.id}
      class="meny regression-model-list"
      role="listbox"
      tabindex="-1"
      aria-label={t("regression.stepModel")}
      aria-activedescendant={optionId(props.active)}
      onKeyDown={(e) => props.onKeys(e)}
    >
      <For each={props.rows}>
        {(row, index) => (
          <>
            <Show when={row.kind === SPECIAL && index() > 0}>
              <hr />
            </Show>
            <div
              id={optionId(index())}
              data-index={index()}
              data-model={row.kind}
              role="option"
              aria-selected={ariaBool(row.kind === props.chosen)}
              aria-disabled={ariaBool(!!row.reason || undefined)}
              class={[
                "model-option-row",
                { "er-aktiv": index() === props.active, "er-valgt": row.kind === props.chosen },
              ]}
              onPointerMove={() => props.onActive(index())}
              onClick={() => {
                props.onPick(index());
                // Klikk på en grå modell: lista står, med fokus, så tastene virker videre.
                if (el.isConnected) el.focus();
              }}
            >
              <CurveIcon kind={row.kind} />
              <span class="model-text">
                <Label row={row} />
                <Show when={row.reason}>
                  <span class="model-why">{row.reason}</span>
                </Show>
              </span>
              <span class="model-r2">{row.reason ? "" : row.r2}</span>
            </div>
          </>
        )}
      </For>
    </div>
  );
}
