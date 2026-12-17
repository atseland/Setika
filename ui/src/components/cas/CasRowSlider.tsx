// Glidere under en CAS-rad: glideren raden selv definerer (`a := 2` vist i grafikken) og radglidene
// den eier (`f(x) := a x^2` med «Lag glidere»). Dra, spill av og endre grensene. «Bruk verdiene»
// legger raden med verdiene satt inn i inntastingsfeltet; den kjøres ikke. Motoren regner ut alt;
// radene som bruker glideren, hentes på nytt med øyeblikksbildet.
import { createMemo, For, Show } from "solid-js";
import { api } from "../../backend/api";
import { t } from "../../i18n";
import { fail } from "../../state";
import SliderControl from "../view/SliderControl";
import { rowObjectMemo } from "./CasRowObject";
import { type CasRowSlotProps } from "./CasRowExtras";

export default function CasRowSlider(props: CasRowSlotProps) {
  // `slot` er en accessor som står så lenge raden lever (CasRow); memoet leser den.
  // oxlint-disable-next-line solid/reactivity
  const object = rowObjectMemo(props.slot);
  const own = () => props.slot().rowSliders ?? [];
  // Nøkkelen er glider-ID-en: hver verdi under et drag gir nye objekter fra øyeblikksbildet, og
  // elementene må stå (ellers avbrytes draget og grensefeltene lukkes).
  const ids = createMemo(() => own().map((s) => s.id), {
    equals: (a, b) => a.length === b.length && a.every((id, i) => id === b[i]),
  });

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
          <For each={ids()}>
            {(id) => {
              const live = () => own().find((s) => s.id === id);
              return (
                <Show when={live()}>
                  {(s) => <SliderControl object={s()} slider={s().slider} showName />}
                </Show>
              );
            }}
          </For>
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
