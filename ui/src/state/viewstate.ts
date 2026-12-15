// Utsnittene i grafikkvisningene. De ligger utenfor panelene, så de overlever at panelene bygges
// om, og kan lagres med dokumentet.
import { createSignal, type Signal } from "solid-js";
import type { ViewId, Viewport } from "../backend/api";
import { VIEW_COMMANDS } from "../generated/contract";
import type { Bounds } from "../backend/prefsApi";
import { toWorld, type Camera, type Size } from "../canvas/render";

export const HOME: Camera = { cx: 0, cy: 0, scale: 60 };

// Signalene ligger som par i tabeller per visning; de leses og skrives der de brukes.
// oxlint-disable solid/reactivity
export const cameras: Record<ViewId, Signal<Camera>> = {
  graphics: createSignal<Camera>(HOME),
  graphics2: createSignal<Camera>(HOME),
};

/** Størrelsen visningen sist ble tegnet i. */
export const sizes: Record<ViewId, Signal<Size | undefined>> = {
  graphics: createSignal<Size>(),
  graphics2: createSignal<Size>(),
};
// oxlint-enable solid/reactivity

/** Lagrede utsnitt som venter på at visningen får en størrelse. */
export const [pending, setPending] = createSignal<Partial<Record<ViewId, Bounds>>>({});

export function viewportOf(cam: Camera, size: Size): Viewport {
  const [xmin, ymax] = toWorld(cam, size, [0, 0]);
  const [xmax, ymin] = toWorld(cam, size, [size.width, size.height]);
  return { xmin, xmax, ymin, ymax, widthPx: size.width, heightPx: size.height };
}

/**
 * Kameraet som viser `bounds` med midten på plass i en visning med størrelsen `size` og
 * målestokken `ratio` loddrett per vannrett. Passer ikke utsnittet til visningen (det ble lagret
 * med en annen målestokk eller et annet vindu), vises hele utsnittet, så grafen og sirkelen
 * ikke havner utenfor.
 */
export function cameraFor(bounds: Bounds, size: Size, ratio = 1): Camera {
  const wide = size.width / (bounds.xmax - bounds.xmin);
  const tall = size.height / ((bounds.ymax - bounds.ymin) * ratio);
  return {
    cx: (bounds.xmin + bounds.xmax) / 2,
    cy: (bounds.ymin + bounds.ymax) / 2,
    scale: Math.min(wide, tall),
  };
}

type ViewKind = keyof typeof VIEW_COMMANDS;

// Skrivemåtene kommer fra kommandoregisteret (`VIEW_COMMANDS`, generert), ikke fra en egen liste.
const VIEW_NAMES = new Map<string, ViewKind>(
  (Object.keys(VIEW_COMMANDS) as ViewKind[]).flatMap((kind) =>
    VIEW_COMMANDS[kind].map((name) => [name.toLowerCase(), kind] as const),
  ),
);
const VIEW_CALL = new RegExp(
  `^\\s*(${[...VIEW_NAMES.keys()].join("|")})\\s*\\(([^()]*)\\)\\s*$`,
  "i",
);

/** Utsnittet `Vinduoppsett` ber om. */
type Window = Bounds;

/**
 * Engangshandlinger på hovedfeltet. De skal ikke kjøres på nytt ved omregning. `showWindow` gir
 * grafikkfeltet utsnittet `Vinduoppsett` med fire tall ber om (se `prefs.ts`); `false` om det ikke
 * lot seg vise.
 */
export function viewCommand(source: string, showWindow: (window: Window, size: Size) => boolean) {
  const match = VIEW_CALL.exec(source);
  if (!match) return false;
  const kind = VIEW_NAMES.get(match[1].toLowerCase());
  const args = match[2].trim();
  const set = cameras.graphics[1];
  if (kind === "setView") {
    if (!args) {
      set(HOME);
      return true;
    }
    const values = args.split(/[,;]/).map((x) => (x.trim() ? Number(x) : NaN));
    const [xmin, xmax, ymin, ymax] = values;
    const size = sizes.graphics[0]();
    if (
      !size ||
      values.length !== 4 ||
      !values.every(Number.isFinite) ||
      xmin >= xmax ||
      ymin >= ymax
    )
      return false;
    return showWindow({ xmin, xmax, ymin, ymax }, size);
  }
  const factor = args ? Number(args) : 1.4;
  if (!Number.isFinite(factor) || factor <= 0) return false;
  const change = kind === "zoomOut" ? 1 / factor : factor;
  set((cam) => ({ ...cam, scale: Math.min(1e9, Math.max(1e-9, cam.scale * change)) }));
  return true;
}

type Waiting = (size: Size) => void;
/** Visningene noen venter på størrelsen til, for å legge utsnittet etter den. */
export const [fitRequests, setFitRequests] = createSignal<Partial<Record<ViewId, Waiting>>>({});

/** Størrelsen `view` har når den er tegnet, også om panelet nettopp er hentet fram. */
export const requestFit = (view: ViewId) =>
  new Promise<Size>((done) => setFitRequests((all) => ({ ...all, [view]: done })));
