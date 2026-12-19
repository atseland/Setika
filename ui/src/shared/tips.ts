// Verktøytips for knapper som bare er ikon (T17). Knappen får `data-tips` med teksten (og
// `aria-label` med det samme for skjermleseren). Tipset vises under knappen etter en kort pause ved
// hover, og med en gang ved tastaturfokus. Det står i `body` med fast plass, så en flate med
// `overflow: hidden` (verktøylinja) ikke kutter det. Native `title` viser seg ikke ved fokus, og
// ikke alltid i appens webvisning.

const DELAY = 500;

// Ett tips for hele siden, delt av alle flatene som viser tips (verktøylinja, CAS-radene).
let shared: HTMLDivElement | undefined;
let users = 0;

/** Vis tips for `[data-tips]` inne i `root`. Returverdien fjerner tipset og lytterne. */
export function watchTips(root: HTMLElement): () => void {
  if (!shared?.isConnected) {
    shared = document.createElement("div");
    shared.className = "tips";
    shared.setAttribute("aria-hidden", "true");
    shared.hidden = true;
    document.body.append(shared);
  }
  const tip = shared;
  users++;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let shown: HTMLElement | undefined;

  const hide = () => {
    clearTimeout(timer);
    // Tipset en annen flate viser, står.
    if (shown) tip.hidden = true;
    shown = undefined;
  };
  const place = (el: HTMLElement) => {
    // Med større skrift er siden forstørret, og da regnes målene om til sidens egne piksler.
    const zoom = Number(document.documentElement.style.zoom) || 1;
    const box = el.getBoundingClientRect();
    tip.textContent = el.dataset.tips ?? "";
    tip.hidden = false;
    const width = window.innerWidth / zoom;
    const left = (box.left + box.width / 2) / zoom - tip.offsetWidth / 2;
    tip.style.left = `${Math.max(4, Math.min(left, width - tip.offsetWidth - 4))}px`;
    tip.style.top = `${box.bottom / zoom + 6}px`;
  };
  const show = (el: HTMLElement, delay: number) => {
    if (shown === el) return;
    hide();
    shown = el;
    timer = setTimeout(() => {
      if (shown === el && el.isConnected && el.dataset.tips) place(el);
    }, delay);
  };
  const target = (event: Event) => {
    const el = (event.target as Element).closest<HTMLElement>("[data-tips]");
    return el && root.contains(el) ? el : undefined;
  };
  const over = (event: Event) => {
    const el = target(event);
    if (el) show(el, DELAY);
    else hide();
  };
  const focus = (event: Event) => {
    const el = target(event);
    if (el?.matches(":focus-visible")) show(el, 0);
    else hide();
  };
  // WCAG 1.4.13: Escape lukker tipset der fokus enn står, og pekeren kan flyttes over tipset uten
  // at det forsvinner (`.tips::before` dekker mellomrommet ned fra knappen).
  const escape = (event: KeyboardEvent) => {
    if (event.key === "Escape") hide();
  };
  const leave = (event: Event) => {
    const to = (event as PointerEvent).relatedTarget as Node | null;
    if (to !== tip && !(shown && to && shown.contains(to))) hide();
  };
  const listeners: [string, EventListener][] = [
    ["pointerover", over],
    ["pointerleave", leave],
    ["pointerdown", hide],
    ["focusin", focus],
    ["focusout", hide],
  ];
  for (const [type, fn] of listeners) root.addEventListener(type, fn);
  tip.addEventListener("pointerleave", leave);
  document.addEventListener("keydown", escape);
  // Linja bytter form uten at pekeren flytter seg: forsvinner eller skjules knappen med tipset
  // (Verditabell og Regresjon i kompakt form), skjules tipset også.
  const gone = new MutationObserver(() => {
    if (shown && (!shown.isConnected || shown.offsetWidth === 0)) hide();
  });
  gone.observe(root, { attributes: true, childList: true, subtree: true });
  return () => {
    gone.disconnect();
    hide();
    for (const [type, fn] of listeners) root.removeEventListener(type, fn);
    tip.removeEventListener("pointerleave", leave);
    document.removeEventListener("keydown", escape);
    users--;
    if (users === 0) {
      tip.remove();
      shared = undefined;
    }
  };
}
