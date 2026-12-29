// En del av appen som lastes først når den vises (3D, Python, «Om Setika»). Feiler lastingen eller
// tegningen, står en kort beskjed der delen skulle vært, og resten av appen lever videre: uten
// `Errored` stopper Solid all reaktivitet, og siden ser levende ut uten å svare (docs/ARCHITECTURE.md).
import { Errored, Loading, onSettled, untrack } from "solid-js";
import type { JSX } from "@solidjs/web";
import { logError } from "../../backend/transport";
import { t } from "../../i18n";
import { mainInput } from "../app/A11yAnnouncer";
import RetryMessage from "./RetryMessage";

export default function LoadGuard(props: {
  /** `preload` til den lazy komponenten: et nytt forsøk uten å ta bort beskjeden. */
  load: () => Promise<unknown>;
  /** Rammen rundt beskjeden, f.eks. dialogen delen ellers lager selv. */
  frame?: (message: JSX.Element) => JSX.Element;
  children: JSX.Element;
}) {
  // En tegnefeil lastes uten feil og kan komme igjen; tallet overlever at beskjeden bygges på nytt.
  let attempts = 0;
  return (
    <Errored
      fallback={(reason, reset) => {
        const again = () => {
          attempts += 1;
          return props.load().then(reset);
        };
        const message = <Failed reason={untrack(reason)} attempts={attempts} retry={again} />;
        return props.frame ? props.frame(message) : message;
      }}
    >
      <Loading>{props.children}</Loading>
    </Errored>
  );
}

function Failed(props: { reason: unknown; attempts: number; retry: () => Promise<unknown> }) {
  let box!: HTMLDivElement;
  // Feilen når ikke `window` når grensen tar den, så den skrives i loggen her.
  onSettled(() => {
    console.warn("en del av appen lot seg ikke vise:", props.reason);
    logError(props.reason);
  });
  async function retry() {
    const place = box.closest<HTMLElement>(".panel");
    await props.retry();
    // I en dialog setter dialogen fokus selv.
    if (place) focusWhenShown(place);
  }
  return (
    <div class="lastefeil-flate" ref={box}>
      <RetryMessage text={t("part.failed")} attempts={props.attempts} retry={retry} />
    </div>
  );
}

/** Knappen som hadde fokus, er borte: gi det til delen når den er tegnet, ellers til inntastingen. */
function focusWhenShown(place: HTMLElement, left = 60) {
  requestAnimationFrame(() => {
    const at = document.activeElement;
    // Står beskjeden der igjen, er fokus på knappen dens.
    if (at !== null && at !== document.body) return;
    const target = place.querySelector<HTMLElement>(
      ".cm-content, canvas[tabindex], .lastefeil button, input",
    );
    if (target) target.focus();
    else if (left > 0) focusWhenShown(place, left - 1);
    else mainInput()?.focus();
  });
}
