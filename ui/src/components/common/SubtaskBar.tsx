// Deloppgavebaren over en flate med én del per deloppgave (D343 Python, D346 Sannsynlighet): først
// «Gjør til deloppgave», så «Deloppgaver:» med én fane per deloppgave og «+». Den valgte fanen har ▾
// og åpner bokstavlista. Baren viser og velger; flaten eier delene og avgjør hva et valg gjør.
// API-et står i docs/design/system/components/Deloppgavebar/README.md.
import { createSignal, For, Show } from "solid-js";
import { t } from "../../i18n";
import { ariaBool } from "../../shared/aria";
import LetterList from "./LetterList";
import { nextLetter } from "./letters";

export interface SubtaskBarProps {
  /** Delene på flaten, i den rekkefølgen fanene står: bokstaven (`"d"`), eller `""` for delen uten
   * bokstav. Tom eller bare `""`: baren viser «Gjør til deloppgave». */
  tabs: readonly string[];
  /** Delen som vises nå (`""`: uten bokstav). */
  selected: string;
  /** Bokstavene som er i bruk på flaten (C1). Uten den: bokstavene i `tabs`. */
  used?: readonly string[];
  /** «Gjør til deloppgave»: delen uten bokstav skal få bokstaven. */
  onMake: (letter: string) => void;
  /** «+»: en ny del med bokstaven. */
  onAdd: (letter: string) => void;
  /** Klikk på en annen fane: vis den delen. */
  onSelect: (letter: string) => void;
  /** Ny bokstav på den valgte delen fra lista bak ▾; `""` er «Ingen deloppgave», som bare finnes
   * når delen er den eneste. */
  onRelabel: (letter: string) => void;
  /** Et valg nederst i lista bak ▾, etter en strek (Sannsynlighet: «Slett deloppgaven»). */
  remove?: { label: string; onPick: () => void };
  /** Ingen knapp virker (f.eks. mens et program kjører); fanene står. */
  disabled?: boolean;
}

/** Hvilken liste som er åpen, og knappen den hører til. */
type Open = { kind: "make" | "add" | "relabel"; anchor: HTMLElement };

const label = (letter: string) => (letter === "" ? t("subtask.none") : `${letter})`);

export default function SubtaskBar(props: SubtaskBarProps) {
  const [open, setOpen] = createSignal<Open>();
  const lettered = () => props.tabs.filter((l) => l !== "");
  const used = () => props.used ?? lettered();
  /** Bare delen uten bokstav (eller ingen del): baren er knappen «Gjør til deloppgave». */
  const making = () => lettered().length === 0 && props.selected === "";
  const toggle = (kind: Open["kind"], anchor: HTMLElement) => {
    if (props.disabled) return;
    setOpen(open()?.kind === kind ? undefined : { kind, anchor });
  };
  const expanded = (kind: Open["kind"]) => ariaBool(open()?.kind === kind);

  let tablist: HTMLDivElement | undefined;
  /** ←/→, Home og End flytter fokus mellom fanene; Enter og mellomrom velger (manuell aktivering). */
  function onTabKey(event: KeyboardEvent) {
    const tabs = [...(tablist?.querySelectorAll<HTMLButtonElement>('[role="tab"]') ?? [])];
    const at = tabs.indexOf(document.activeElement as HTMLButtonElement);
    if (at < 0) return;
    const to =
      event.key === "ArrowRight"
        ? (at + 1) % tabs.length
        : event.key === "ArrowLeft"
          ? (at - 1 + tabs.length) % tabs.length
          : event.key === "Home"
            ? 0
            : event.key === "End"
              ? tabs.length - 1
              : -1;
    if (to < 0) return;
    event.preventDefault();
    tabs[to].focus();
  }

  return (
    <div class="deloppgavebar">
      <Show
        when={!making()}
        fallback={
          <button
            type="button"
            class="tekstknapp deloppgavebar-gjor"
            aria-haspopup="menu"
            aria-expanded={expanded("make")}
            aria-disabled={ariaBool(props.disabled)}
            onClick={(e) => toggle("make", e.currentTarget)}
          >
            <svg class="ik ik-s" viewBox="0 0 24 24" aria-hidden="true">
              <path d="M5 7h14M5 12h10M5 17h6" />
            </svg>
            {t("subtask.make")}
          </button>
        }
      >
        <span class="deloppgavebar-etikett" aria-hidden="true">
          {t("subtask.tabs")}
        </span>
        <div
          class="deloppgavebar-faner"
          role="tablist"
          aria-label={t("subtask.tabsLabel")}
          ref={tablist}
          onKeyDown={onTabKey}
        >
          <For each={props.tabs}>
            {(letter) => {
              const chosen = () => letter === props.selected;
              return (
                <button
                  type="button"
                  role="tab"
                  class="fane deloppgavefane"
                  data-letter={letter}
                  aria-selected={ariaBool(chosen())}
                  tabindex={chosen() ? 0 : -1}
                  aria-haspopup={chosen() ? "menu" : undefined}
                  aria-expanded={chosen() ? expanded("relabel") : undefined}
                  aria-disabled={ariaBool(props.disabled)}
                  title={chosen() ? t("subtask.relabel") : undefined}
                  onClick={(e) => {
                    if (chosen()) toggle("relabel", e.currentTarget);
                    else if (!props.disabled) props.onSelect(letter);
                  }}
                >
                  {label(letter)}
                  <Show when={chosen()}>
                    <svg class="ik ik-s" viewBox="0 0 24 24" aria-hidden="true">
                      <path d="m6 9 6 6 6-6" />
                    </svg>
                  </Show>
                </button>
              );
            }}
          </For>
        </div>
        <button
          type="button"
          class="ikonknapp deloppgavebar-ny"
          aria-label={t("subtask.add")}
          title={t("subtask.add")}
          aria-haspopup="menu"
          aria-expanded={expanded("add")}
          aria-disabled={ariaBool(props.disabled)}
          onClick={(e) => toggle("add", e.currentTarget)}
        >
          <svg class="ik ik-s" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M12 5v14M5 12h14" />
          </svg>
        </button>
      </Show>
      <Show when={open()}>
        {(list) => {
          const kind = list().kind;
          const relabel = kind === "relabel";
          return (
            <LetterList
              anchor={list().anchor}
              label={t("subtask.list")}
              used={relabel ? used().filter((l) => l !== props.selected) : used()}
              selected={relabel && props.selected !== "" ? props.selected : undefined}
              preferred={relabel ? undefined : nextLetter(used())}
              none={
                relabel && props.tabs.length === 1 && props.selected !== ""
                  ? { onPick: () => props.onRelabel("") }
                  : undefined
              }
              remove={relabel ? props.remove : undefined}
              onPick={(letter) =>
                kind === "make"
                  ? props.onMake(letter)
                  : kind === "add"
                    ? props.onAdd(letter)
                    : props.onRelabel(letter)
              }
              onClose={() => setOpen(undefined)}
            />
          );
        }}
      </Show>
    </div>
  );
}
