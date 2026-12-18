// Kjøreknappene og resultathodet (D343). ▶ Kjør og ■ Stopp er kvadratiske ikonknapper først i
// kodepanelets topplinje (`PythonRunButtons`); ■ er grå når ingenting kjører. Resultathodet har
// statuschipet og Tøm. En knapp som ikke kan brukes er aria-disabled og beholder fokus. Ordet
// «Resultat» er bare for skjermleseren.
import { Show } from "solid-js";
import { t } from "../../i18n";
import { shortcut } from "../../shared/shortcuts";
import { ariaBool } from "../../shared/aria";

export type Phase =
  | "preparing"
  | "ready"
  | "running"
  | "waiting"
  | "done"
  | "error"
  | "stopped"
  | "failed";

/** Ikonet i statuschipet; formen alene skiller tilstandene, uten farge. */
const ICON: Record<Phase, string> = {
  preparing: "M12 3a9 9 0 1 0 9 9",
  ready: "M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16Z",
  running: "M12 3a9 9 0 1 0 9 9",
  waiting: "M12 3a9 9 0 1 0 9 9",
  done: "m5 12 5 5 9-10",
  error: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18ZM12 7.5v5.5M12 16.5h.01",
  stopped: "M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16ZM9.5 9.5h5v5h-5z",
  failed: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18ZM12 7.5v5.5M12 16.5h.01",
};

const CHIP: Record<Phase, string> = {
  preparing: "kjorer",
  ready: "",
  running: "kjorer",
  waiting: "kjorer",
  done: "ok",
  error: "feil",
  stopped: "",
  failed: "feil",
};

/** ▶ og ■ først i kodepanelets topplinje. */
export function PythonRunButtons(props: {
  canRun: boolean;
  canStop: boolean;
  onRun: () => void;
  onStop: () => void;
}) {
  return (
    <span class="python-run-buttons">
      <button
        type="button"
        class="ikonknapp python-run"
        aria-label={t("python.run")}
        aria-disabled={ariaBool(!props.canRun)}
        aria-keyshortcuts={shortcut("run").keys}
        title={`${t("python.run")} (${shortcut("run").spaced})`}
        onClick={() => props.canRun && props.onRun()}
      >
        <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
          <path d="M8 5v14l11-7z" />
        </svg>
      </button>
      <button
        type="button"
        class="ikonknapp python-stop"
        aria-label={t("python.stop")}
        aria-disabled={ariaBool(!props.canStop)}
        aria-keyshortcuts={shortcut("stop").keys}
        title={`${t("python.stopTitle")} (${shortcut("stop").spaced})`}
        onClick={() => props.canStop && props.onStop()}
      >
        <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
          <rect x="7" y="7" width="10" height="10" rx="1.5" />
        </svg>
      </button>
    </span>
  );
}

export default function PythonRunStrip(props: {
  phase: Phase;
  /** Teksten i statuschipet, for eksempel «Ferdig på 0,6 s». */
  status: string;
  /** Et rolig hint ved siden av statusen, for eksempel etter 30 s kjøring. */
  hint: string | null;
  /** Det er noe å tømme. */
  canClear: boolean;
  onClear: () => void;
}) {
  return (
    <div class="korthode python-strip" role="toolbar" aria-label={t("python.strip")}>
      <h2 class="skjult">{t("python.output")}</h2>
      <span
        class={["statuschip python-phase", `python-phase-${props.phase}`, CHIP[props.phase]]}
        data-phase={props.phase}
      >
        <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
          <path d={ICON[props.phase]} />
        </svg>
        <span class="python-phase-text">{props.status}</span>
      </span>
      <Show when={props.hint}>
        <span class="python-phase-hint liten dempet">{props.hint}</span>
      </Show>
      <span class="python-strip-gap" />
      <button
        type="button"
        class="tekstknapp python-clear"
        aria-disabled={ariaBool(!props.canClear)}
        title={t("python.clearTitle")}
        onClick={() => props.canClear && props.onClear()}
      >
        <svg class="ik ik-s" viewBox="0 0 24 24" aria-hidden="true">
          <path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13" />
        </svg>
        {t("python.clear")}
      </button>
    </div>
  );
}
