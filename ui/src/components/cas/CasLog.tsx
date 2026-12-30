// Loggen i CAS-flaten: den nummererte lista med lagrede rader (én `CasRow` per rad) og
// tastehjelpen som inntastingen nederst viser til.
import { createEffect, For, onSettled, Show, untrack } from "solid-js";
import { watchTips } from "../../shared/tips";
import { t } from "../../i18n";
import { casRows } from "../../state";
import { stacked } from "../../state/viewport";
import CasRow from "./CasRow";
import { type CasCtx } from "./CasController";

export default function CasLog(props: { ctx: CasCtx }) {
  let list!: HTMLOListElement;
  // Hintet på svarformknappen i radene (D337).
  onSettled(() => watchTips(list));
  // På smal skjerm (D405) står siste rad rett over feltet, også når tastaturet tar plass og når rader
  // kommer til. Har eleven rullet opp, blir lista stående.
  let atEnd = true;
  const toEnd = () => {
    if (untrack(stacked) && atEnd) list.scrollTop = list.scrollHeight;
  };
  onSettled(() => {
    const scrolled = () => {
      atEnd = list.scrollHeight - list.scrollTop - list.clientHeight < 12;
    };
    const watch = new ResizeObserver(toEnd);
    watch.observe(list);
    list.addEventListener("scroll", scrolled);
    return () => {
      watch.disconnect();
      list.removeEventListener("scroll", scrolled);
    };
  });
  createEffect(
    () => [casRows().length, stacked()],
    () => {
      requestAnimationFrame(toEnd);
    },
  );
  return (
    <>
      <Show when={casRows().length === 0}>
        {/* Rolig tomtilstand til første rad finnes; eksemplene skrives av eleven selv. */}
        <div class="cas-empty tomtilstand">
          <p class="cas-empty-title">{t("cas.empty.title")}</p>
          <ul class="cas-empty-examples">
            <li class="kode">2/3 + 1/4</li>
            <li class="kode">f(x) := x^2 - 2</li>
            <li class="kode">{t("cas.empty.solve")}</li>
          </ul>
        </div>
      </Show>
      <ol
        ref={(el) => {
          list = el;
          props.ctx.setList(el);
        }}
        class={["cas-rows liste", { "cas-rows-tom": casRows().length === 0 }]}
        aria-label={t("cas.rows")}
      >
        {/* Index, ikke For: feltene beholder fokus når radene endres. */}
        <For keyed={false} each={casRows()}>
          {(slot, index) => <CasRow ctx={props.ctx} slot={slot} index={index} />}
        </For>
      </ol>
      <p id="cas-keys" class="cas-keys visually-hidden">
        {t("cas.keys")} · {t("cas.keys.solve")}
      </p>
    </>
  );
}
