// Regresjonsvisningen i CAS-panelet (docs/regresjon.md): kommandoene i
// crates/setika-api/src/panels/regression.rs og det visningen deler med grafikken (modellen som vises
// stiplet og punktet som er valgt i tabellen). Dataene og modellene er vanlige CAS-rader; her lagres
// ingenting av dem.
import { createEffect, createSignal } from "solid-js";
import { documentEpoch, onNewDocument, onSurfaceChange } from "../state/documentScope";
import type { DrawList } from "../backend/api";
import type { ModelFit, RegressionModel, RegressionOptions } from "../generated/dto";
import { drill, setDrill, showPanel } from "../state/layout";
import type { Camera, Size } from "../canvas/render";
import { coalescing } from "../backend/queue";
import { change, fail, objects, revision } from "../state";
import { fitPoints } from "./dataView";
import { EngineFailure, call } from "../backend/transport";
import { viewportOf } from "../state/viewstate";
export { REGRESSION_MODELS } from "../generated/dto";
export type { ModelFit, RegressionModel, RegressionOptions };

export type Point = [string, string];

export const regressionApi = {
  datasets: () => call("regression_datasets"),
  setData: (id: number | null, rows: Point[], points: number[] = []) =>
    call("regression_data_set", { id, rows, points }),
  models: (id: number, options: RegressionOptions) => call("regression_models", { id, options }),
  overlay: (
    id: number,
    model: RegressionModel | null,
    options: RegressionOptions,
    selected: number | null,
    viewport: ReturnType<typeof viewportOf>,
  ) => call("regression_overlay", { id, model, options, selected, viewport }),
  apply: (id: number, model: RegressionModel, options: RegressionOptions) =>
    call("regression_apply", { id, model, options }),
};

/** Datasettet visningen viser; `null` er en tom tabell som ennå ikke er en rad. */
export const [dataset, setDataset] = createSignal<number | null>(null);
/** Modellen som tegnes stiplet: den eleven peker på, ellers den som er valgt.
 * `ownedWrite` her og på `selectedPoint`: visningen nullstiller dem i sin egen opprydding. */
export const [shownModel, setShownModel] = createSignal<RegressionModel | undefined>(undefined, {
  ownedWrite: true,
});
export const [modelOptions, setModelOptions] = createSignal<RegressionOptions>({
  degree: 2,
  direct: false,
  natural: false,
  custom: "",
});
/** Raden i tabellen som er valgt, fra 0; punktet ringes inn i grafikken. */
export const [selectedPoint, setSelectedPoint] = createSignal<number | undefined>(undefined, {
  ownedWrite: true,
});

/** Åpne visningen, med datasettet `id` (inngang B) eller en tom tabell (inngang A). */
export async function regressionFrom(rows: Point[], points: number[] = [], close?: () => void) {
  const reply = await change(regressionApi.setData(null, rows, points));
  if (!reply) return;
  if (reply.error) {
    fail(new EngineFailure(reply.error));
    return;
  }
  close?.();
  openRegression(reply.id);
  // Utsnittet legges rundt tallparene, som når de skrives i tabellen (E130); punkter som alt står
  // i figuren (`points`), er der eleven valgte dem.
  const pairs = rows.map((p): [number, number] => [Number(p[0]), Number(p[1])]);
  if (pairs.length > 0 && pairs.every((p) => p.every(Number.isFinite))) {
    const epoch = documentEpoch();
    const name = objects().find((o) => o.id === reply.id)?.name;
    await fitPoints(
      pairs,
      () => documentEpoch() === epoch,
      reply.shared,
      name ? [name] : undefined,
    );
  }
}

export function openRegression(id: number | null = null) {
  showPanel("cas");
  setDataset(id);
  setShownModel(undefined);
  setSelectedPoint(undefined);
  setDrill("regression");
  // Punktene og modellene vises i grafikken, så den hentes fram om eleven har skjult den.
  showPanel("graphics");
}

/** Det visningen må gjøre før den lukkes; feiler når motoren avviser det som står i tabellen. */
let beforeClose: (() => Promise<unknown>) | undefined;
/** Panelet melder hva som skal sendes før lukking. Returverdien melder det av. */
export function onRegressionClose(settle: () => Promise<unknown>) {
  beforeClose = settle;
  return () => {
    if (beforeClose === settle) beforeClose = undefined;
  };
}

/**
 * Tilbakepilen: lukk visningen når det som står i tabellen, er skrevet. Avviser motoren det, blir
 * visningen stående med feilen og utkastet.
 */
export async function closeRegression() {
  try {
    const settle = beforeClose;
    await settle?.();
    if (settle !== beforeClose) return false;
  } catch (reason) {
    if (!(reason instanceof EngineFailure)) fail(reason);
    return false;
  }
  setDrill(undefined);
  return true;
}

function clear() {
  setDataset(null);
  setShownModel(undefined);
  setSelectedPoint(undefined);
  setModelOptions({ degree: 2, direct: false, natural: false, custom: "" });
}
// Valgene viser til objekter i dokumentet og på flaten.
onNewDocument(clear);
onSurfaceChange(clear);

const NOTHING: DrawList = { items: [] };

/** Det visningen tegner over grafikken: modellen stiplet og det valgte punktet. */
export function regressionOverlay(camera: () => Camera, size: () => Size) {
  const [overlay, setOverlay] = createSignal<DrawList>(NOTHING);
  // Bare det nyeste spørsmålet sendes, og et svar som er foreldet, vises ikke.
  const ask = coalescing((job: () => Promise<void>) => job().catch(fail));
  let asked = 0;
  /** Datasettet og modellen den viste kurven gjelder. */
  let drawn = "";
  createEffect(
    () => {
      revision();
      return {
        id: dataset(),
        open: drill() === "regression",
        s: size(),
        cam: camera(),
        model: shownModel() ?? null,
        options: modelOptions(),
        selected: selectedPoint() ?? null,
      };
    },
    ({ id, open, s, cam, model, options, selected }) => {
      const mine = ++asked;
      // Byttes datasett eller modell, fjernes den gamle kurven med en gang, ikke først når den nye
      // er regnet ut. Når bare utsnittet endres, står den til den nye kommer.
      const showing = JSON.stringify([id, model, options]);
      if (showing !== drawn) {
        drawn = showing;
        setOverlay(NOTHING);
      }
      if (
        !open ||
        id === null ||
        s.width < 1 ||
        s.height < 1 ||
        (model === null && selected === null)
      ) {
        ask.drop();
        setOverlay(NOTHING);
        return;
      }
      const vp = viewportOf(cam, s);
      void ask(async () => {
        const list = await regressionApi.overlay(id, model, options, selected, vp);
        if (mine === asked) setOverlay(list);
      });
    },
  );
  return overlay;
}
