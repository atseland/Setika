// ⋯-menyen i editorhodet, «Program: åpne, eksporter og del»: åpne et program fra maskinen (det
// erstatter programmet i oppgaven), lagre det som .py, kopiere resultatet som bilde og, nederst
// etter en strek, «Slett programmet» (D343; angres fra meldingen etterpå). Filvelgerne
// åpnes av Rust (python_open_file, python_export_file); Arkiv-menyen kjenner ikke Python-programmet.
import { Show } from "solid-js";
import { arrowNav } from "../../shared/focus";
import { t } from "../../i18n";
import { createPopup } from "../../shared/popup";
import { ariaBool } from "../../shared/aria";
import { ToolIcon } from "../common/Icon";

const Icon = (props: { d: string }) => (
  <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
    <path d={props.d} />
  </svg>
);

export default function PythonFileMenu(props: {
  /** Åpning er ikke mulig mens koden kjører. */
  canOpen: boolean;
  onOpen: () => void;
  onExport: () => void;
  /** Kopier resultatet som bilde (eller kjør først når koden er endret). */
  copy: "copy" | "runAndCopy";
  canCopy: boolean;
  onCopy: () => void;
  /** «Slett programmet»; ikke mens programmet kjører. */
  canDelete: boolean;
  onDelete: () => void;
}) {
  const popup = createPopup({ focus: "button", escapeFromPanelOnly: true });

  const pick = (action: () => void) => () => {
    popup.close(false);
    action();
  };

  return (
    <span class="python-menu">
      <button
        ref={popup.setButton}
        type="button"
        class="ikonknapp"
        aria-label={t("python.program.label")}
        title={t("python.program.label")}
        aria-haspopup="menu"
        aria-expanded={ariaBool(popup.open())}
        aria-controls={popup.open() ? popup.panelId : undefined}
        onClick={popup.toggle}
      >
        <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
          <circle cx="5" cy="12" r="1.2" />
          <circle cx="12" cy="12" r="1.2" />
          <circle cx="19" cy="12" r="1.2" />
        </svg>
      </button>
      <Show when={popup.open()}>
        <div
          ref={popup.setPanel}
          id={popup.panelId}
          class="meny python-menu-panel"
          role="menu"
          aria-label={t("python.program")}
          onKeyDown={arrowNav}
        >
          <button
            type="button"
            role="menuitem"
            class="menyvalg"
            aria-disabled={ariaBool(!props.canOpen)}
            onClick={() => props.canOpen && pick(props.onOpen)()}
          >
            <Icon d="M3 7h6l2 2h10v10H3z" />
            {t("python.program.open")}
          </button>
          <button
            type="button"
            role="menuitem"
            class="menyvalg"
            onClick={() => pick(props.onExport)()}
          >
            <Icon d="M12 4v11M7 10l5 5 5-5M5 20h14" />
            {t("python.program.export")}
          </button>
          <button
            type="button"
            role="menuitem"
            class="menyvalg"
            aria-disabled={ariaBool(!props.canCopy)}
            onClick={() => props.canCopy && pick(props.onCopy)()}
          >
            <Icon d="M8 8h12v12H8zM16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2" />
            {props.copy === "copy" ? t("python.copySheet") : t("python.runAndCopy")}
          </button>
          <hr />
          <button
            type="button"
            role="menuitem"
            class="menyvalg slett"
            aria-disabled={ariaBool(!props.canDelete)}
            onClick={() => props.canDelete && pick(props.onDelete)()}
          >
            <ToolIcon name="trash" />
            {t("python.program.delete")}
          </button>
        </div>
      </Show>
    </span>
  );
}
