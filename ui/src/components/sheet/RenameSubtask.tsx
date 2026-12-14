import { createSignal, Show } from "solid-js";
import { errorText, t } from "../../i18n";
import { sheetApi, settled } from "../../sheet/sheet";
import { flushAnswers } from "../../answers/answers";
import { change } from "../../state";
import { inform } from "../../state/toast";

export default function RenameSubtask(props: { letter: string }) {
  const [open, setOpen] = createSignal(false);
  const [name, setName] = createSignal("");
  async function save() {
    await settled();
    try {
      await flushAnswers();
    } catch {
      return;
    }
    const result = await change(
      sheetApi.style(props.letter, "rename", name().trim().toLowerCase()),
    );
    if (result?.error) {
      const err = result.error;
      inform(() => errorText(err));
      return;
    }
    setOpen(false);
  }
  return (
    <Show
      when={open()}
      fallback={
        <button
          type="button"
          class="tekstknapp"
          onClick={() => {
            setName(props.letter);
            setOpen(true);
          }}
        >
          {t("sheet.rename")}
        </button>
      }
    >
      <input
        class="felt liten-felt"
        style={{ width: "4em" }}
        aria-label={t("sheet.rename")}
        maxlength={1}
        value={name()}
        onInput={(e) => setName(e.currentTarget.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") void save();
          else if (e.key === "Escape") setOpen(false);
        }}
      />
      <button type="button" class="tekstknapp" onClick={() => void save()}>
        {t("sheet.apply")}
      </button>
      <button type="button" class="tekstknapp" onClick={() => setOpen(false)}>
        {t("sheet.cancel")}
      </button>
    </Show>
  );
}
