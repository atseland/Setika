// Knappene nederst til høyre i grafikkfeltene: innstillinger for grafikken, akser og rutenett, så
// startvisning og zoom (og rotasjon i 3D) etter en strek.
import { createSignal, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { setDialog } from "../../state/commands";
import { t } from "../../i18n";
import { applySettings, docSettings } from "../../state/prefs";
import { fail } from "../../state";
import ContextMenu from "../common/ContextMenu";
import Icon from "../common/Icon";
import { ariaBool } from "../../shared/aria";

export default function ViewCorner(props: {
  /** Hvilken flat visning knappene styrer akser og rutenett for; 3D har ikke den knappen. */
  view?: "graphics" | "graphics2";
  onHome: () => void;
  /** «Vis alt»: legg utsnittet rundt alle objektene. Bare de flate visningene har den. */
  onFit?: () => void;
  /** «1:1»: samme målestokk på aksene igjen. Bare de flate visningene har den. */
  onEqual?: () => void;
  /** Aksene har ulik målestokk, så «1:1» har noe å gjøre. */
  stretched?: boolean;
  onZoomIn: () => void;
  onZoomOut: () => void;
  /** Knappene visningen har i tillegg, mellom hjem og zoom. */
  children?: JSX.Element;
}) {
  const [axesMenu, setAxesMenu] = createSignal<{ x: number; y: number }>();
  const flat = () => (props.view ? docSettings()[props.view] : undefined);
  const toggle = (key: "axesVisible" | "gridVisible" | "numbersVisible") => {
    const view = props.view;
    if (view)
      void applySettings({
        ...docSettings(),
        [view]: { ...docSettings()[view], [key]: !docSettings()[view][key] },
      }).catch(fail);
  };
  return (
    <div class="corner bottom-right">
      {/* Innstillingene og rutenettet gjelder de flate visningene; 3D-kortet har bare kamerastyring. */}
      <Show when={props.view}>
        <button
          type="button"
          class="ikonknapp"
          aria-label={t("graphics.settings")}
          title={t("graphics.settings")}
          aria-haspopup="dialog"
          onClick={() => setDialog("settings")}
        >
          <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M4 7h8M18 7h2M4 17h2M12 17h8" />
            <circle cx="15" cy="7" r="2.2" />
            <circle cx="9" cy="17" r="2.2" />
          </svg>
        </button>
        <button
          type="button"
          class="ikonknapp"
          aria-label={t("graphics.axesGrid")}
          title={t("graphics.axesGrid")}
          aria-haspopup="menu"
          aria-expanded={ariaBool(axesMenu() !== undefined)}
          onClick={(e) => {
            e.currentTarget.focus();
            const box = e.currentTarget.getBoundingClientRect();
            // Menyen åpnes til venstre for knappen, så den ikke går ut av kortet.
            setAxesMenu({ x: Math.max(8, box.left - 232), y: box.top });
          }}
        >
          <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M4 5h16v14H4zM9.3 5v14M14.6 5v14M4 10h16M4 14.5h16" />
          </svg>
        </button>
      </Show>
      <span class="skille" role="separator" aria-orientation="horizontal" />
      <button
        type="button"
        class="ikonknapp"
        aria-label={t("graphics.home")}
        title={t("graphics.home")}
        onClick={() => props.onHome()}
      >
        <Icon name="home" />
      </button>
      <Show when={props.onFit}>
        {(fit) => (
          <button
            type="button"
            class="ikonknapp"
            aria-label={t("graphics.fitAll")}
            title={t("graphics.fitAll")}
            onClick={() => fit()()}
          >
            <Icon name="fitAll" />
          </button>
        )}
      </Show>
      <Show when={props.onEqual}>
        {(equal) => (
          <button
            type="button"
            class="ikonknapp"
            aria-label={t("graphics.equalScale")}
            title={t("graphics.equalScaleHint")}
            aria-disabled={ariaBool(!props.stretched)}
            onClick={() => props.stretched && equal()()}
          >
            1:1
          </button>
        )}
      </Show>
      {props.children}
      <button
        type="button"
        class="ikonknapp"
        aria-label={t("graphics.zoomIn")}
        title={t("graphics.zoomIn")}
        onClick={() => props.onZoomIn()}
      >
        <Icon name="plus" />
      </button>
      <button
        type="button"
        class="ikonknapp"
        aria-label={t("graphics.zoomOut")}
        title={t("graphics.zoomOut")}
        onClick={() => props.onZoomOut()}
      >
        <Icon name="minus" />
      </button>
      <Show when={axesMenu()}>
        {(at) => (
          <ContextMenu
            x={at().x}
            y={at().y}
            label={t("graphics.axesGrid")}
            onClose={() => setAxesMenu(undefined)}
            items={[
              {
                label: t("graphics.axes"),
                checked: flat()?.axesVisible ?? true,
                run: () => toggle("axesVisible"),
              },
              {
                label: t("graphics.grid"),
                checked: flat()?.gridVisible ?? true,
                run: () => toggle("gridVisible"),
              },
              {
                label: t("graphics.numbers"),
                checked: flat()?.numbersVisible ?? true,
                run: () => toggle("numbersVisible"),
              },
            ]}
          />
        )}
      </Show>
    </div>
  );
}
