// Glidere under en CAS-rad: glideren raden selv definerer (`a := 2` vist i grafikken) og radglidene
// den eier (`f(x) := a x^2` med «Lag glidere»). Dra, spill av og endre grensene. «Bruk verdiene»
// legger raden med verdiene satt inn i inntastingsfeltet; den kjøres ikke. Motoren regner ut alt;
// radene som bruker glideren, hentes på nytt med øyeblikksbildet.
import { For, Show } from "solid-js";
import { api } from "../../backend/api";
import { t } from "../../i18n";
import { fail } from "../../state";
import SliderControl from "../view/SliderControl";
import { rowObject } from "./CasRowObject";
import { type CasRowSlotProps } from "./CasRowExtras";

export default function CasRowSlider(props: CasRowSlotProps) {
  const object = () => rowObject(props.slot());
  const own = () => props.slot().rowSliders ?? [];

  async function useValues() {
    try {
      props.ctx.fillComposer(await api.casUseValues(props.row));
    } catch (reason) {
      fail(reason);
    }
  }

  return (
    <>
      <Show when={object()}>
        {(o) => <Show when={o().slider}>{(s) => <SliderControl object={o()} slider={s()} />}</Show>}
      </Show>
      <Show when={own().length > 0}>
        <div class="cas-row-sliders">
          <For each={own()}>{(s) => <SliderControl object={s} slider={s.slider} showName />}</For>
          <p class="feil-handlinger">
            <button
              type="button"
              class="tekstknapp kant chip cas-use-values"
              title={t("cas.useValues.title")}
              onClick={() => void useValues()}
            >
              {t("cas.useValues")}
            </button>
          </p>
        </div>
      </Show>
    </>
  );
}
