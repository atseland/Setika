// Innhold som rulles sidelengs: «…» i kanten viser at det er mer, til man har rullet helt dit.
import { createSignal, onSettled } from "solid-js";
import type { JSX } from "@solidjs/web";

export default function Clip(props: { children: JSX.Element }) {
  let box!: HTMLDivElement;
  const [more, setMore] = createSignal(false);
  onSettled(() => {
    const scroller = box.firstElementChild as HTMLElement;
    const check = () => {
      const hidden = scroller.scrollWidth - scroller.clientWidth;
      setMore(hidden - scroller.scrollLeft > 1);
      // WebKit gir ikke en rulleflate fokus av seg selv, så den må ha det for å rulles med piltastene.
      if (hidden > 1) scroller.tabIndex = 0;
      else scroller.removeAttribute("tabindex");
    };
    // Formlene får sin bredde når skriften er hentet, og byttes når verdien endres. Et element som
    // begynner å observeres, meldes ved neste tegning, etter layout; å måle med en gang i `watch`
    // tvang fram en ekstra layout for hver endret rad, også under draing.
    const sizes = new ResizeObserver(check);
    const watch = () => {
      sizes.disconnect();
      for (const element of [scroller, ...scroller.querySelectorAll(".math")])
        sizes.observe(element);
    };
    const content = new MutationObserver(watch);
    content.observe(scroller, { childList: true, subtree: true });
    scroller.addEventListener("scroll", check);
    watch();
    return () => {
      sizes.disconnect();
      content.disconnect();
      scroller.removeEventListener("scroll", check);
    };
  });
  return (
    <div ref={box} class="clip" data-more={String(more())}>
      {props.children}
      <span class="clip-mark" aria-hidden="true">
        …
      </span>
    </div>
  );
}
