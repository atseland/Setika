import { glideFyll } from "../../shared/glidestil";
import { createSignal, For, Show } from "solid-js";
import { api, type ObjectDto, type ObjectPatch } from "../../backend/api";
import { errorText, t, type Key } from "../../i18n";
import { change, dragSender, fail, newGesture, pause, play, playing, release } from "../../state";
import Icon from "../common/Icon";
import { createWording } from "../../shared/wording";
import { ariaBool } from "../../shared/aria";
import { minus, sliderValueText } from "../../cas/sliderText";

const FIELDS: { key: "min" | "max" | "step"; patch: keyof ObjectPatch; label: Key }[] = [
  { key: "min", patch: "sliderMin", label: "slider.min" },
  { key: "max", patch: "sliderMax", label: "slider.max" },
  { key: "step", patch: "sliderStep", label: "slider.step" },
];

export default function SliderControl(props: {
  /** Objektet glideren styrer; for en radglider er navnet visningsnavnet (`a`). */
  object: Pick<ObjectDto, "id" | "name">;
  slider: NonNullable<ObjectDto["slider"]>;
  /** Skriv navnet og verdien foran glideren (radglidere har ingen egen rad som viser dem). */
  showName?: boolean;
}) {
  const [editing, setEditing] = createSignal(false);
  const [problem, setProblem] = createWording();
  const send = dragSender((value: number, gesture: number) =>
    api.setSlider(props.object.id, value, gesture),
  );
  let gesture: number | undefined;
  const slider = () => props.slider;
  const name = () => props.object.name ?? "";
  const isPlaying = () => playing().has(props.object.id);

  function move(value: number) {
    pause(props.object.id);
    gesture ??= newGesture();
    void send(value, gesture);
  }

  async function setRange(field: (typeof FIELDS)[number], input: HTMLInputElement) {
    let read;
    try {
      read = await api.numberFields([input.value]);
    } catch (reason) {
      return fail(reason);
    }
    const result =
      read.values &&
      (await change(api.updateObject(props.object.id, { [field.patch]: read.values[0] })));
    const error = read.error ?? (result?.status === "error" ? result : undefined);
    if (error) {
      setProblem(() => errorText(error));
      input.value = String(slider()[field.key]);
    } else setProblem();
  }

  return (
    <div class="slider" onKeyDown={(e) => e.stopPropagation()}>
      <div class="slider-row">
        <button
          type="button"
          class="ikonknapp"
          aria-label={t(isPlaying() ? "slider.pause" : "slider.play", { name: name() })}
          title={t(isPlaying() ? "slider.pause" : "slider.play", { name: name() })}
          onClick={() => (isPlaying() ? pause(props.object.id) : play(props.object.id))}
        >
          <Icon name={isPlaying() ? "pause" : "play"} />
        </button>
        <Show when={props.showName}>
          <span class="slider-navn">
            {name()} = {sliderValueText(slider().value)}
          </span>
        </Show>
        <span class="slider-grense" aria-hidden="true">
          {minus(slider().min)}
        </span>
        <input
          type="range"
          class="glider"
          aria-label={t("slider.label", { name: name() })}
          min={slider().min}
          max={slider().max}
          step={slider().step}
          value={slider().value}
          // Uten tekst leser Chromium tallet som 32-bits flyttall (1.100000023841858, #157).
          aria-valuetext={sliderValueText(slider().value)}
          style={glideFyll(slider().min, slider().max, slider().value)}
          onInput={(e) => move(e.currentTarget.valueAsNumber)}
          // Slippes glideren eller tasten, er bevegelsen over og neste får eget angresteg.
          onChange={() => {
            if (gesture !== undefined) void release(send, gesture);
            gesture = undefined;
          }}
        />
        <span class="slider-grense" aria-hidden="true">
          {minus(slider().max)}
        </span>
        <button
          type="button"
          class="ikonknapp"
          aria-label={t("slider.range")}
          title={t("slider.range")}
          aria-expanded={ariaBool(editing())}
          onClick={() => setEditing(!editing())}
        >
          <Icon name="sliders" />
        </button>
      </div>
      <Show when={editing()}>
        <div class="slider-range">
          <For each={FIELDS}>
            {(field) => (
              <label>
                {t(field.label)}
                <input
                  type="text"
                  inputmode="decimal"
                  autocomplete="off"
                  value={slider()[field.key]}
                  onChange={(e) => void setRange(field, e.currentTarget)}
                />
              </label>
            )}
          </For>
        </div>
        <Show when={problem()}>
          <p class="error" role="alert">
            {problem()}
          </p>
        </Show>
      </Show>
    </div>
  );
}
