// Brukerhjelpen (D356): et panel til høyre for arbeidsflaten som kan stå åpent mens eleven
// arbeider. Innholdet ble laget da appen ble bygget (`virtual:hjelp`, ui/scripts/hjelp.mjs), så
// panelet virker uten nett, i webappen og i eksamensprofilen. Se docs/hjelp.md.
import { createEffect, createSignal, For, Show } from "solid-js";
import { CATEGORIES } from "../../backend/helpApi";
import { closeGuide, guideView, openGuide, viewOfLink, type GuideView } from "../../guide/state";
import type { Guide, GuideCommand, GuidePage } from "../../guide/types";
import { language, t } from "../../i18n";
import Formula from "../common/Formula";
import Panelhode from "../common/Panelhode";
import { Glyph } from "../common/Icon";
import address from "virtual:hjelp-adresse";

/** Sidetypene i den rekkefølgen innholdslista viser dem. */
const KINDS = ["kom-i-gang", "veiledning", "verktøy", "begrep", "feilsøking"] as const;

const [guide, setGuide] = createSignal<Guide>();
/** Innholdet når det er lastet; «Se også» i Kommandohjelpen bruker sidene (#56). */
export { guide };
const [failed, setFailed] = createSignal(false);
let loading: Promise<void> | undefined;
// Forsøkene som har feilet. Et nytt forsøk bruker en ny URL, for nettleseren kan huske at en
// modulimport feilet og ellers gi samme feil uten å spørre serveren igjen.
let attempts = 0;

/** Innholdet ligger i appen. Det lastes når panelet åpnes, og ellers kort tid etter oppstart, så
    webappen (uten service worker) har det også når nettet forsvinner etterpå. */
export function preloadGuide() {
  setTimeout(load, 3000);
}

/** Last innholdet om det ikke alt er lastet. */
export function load() {
  if (guide()) return;
  loading ??= (
    attempts > 0 && address
      ? (import(/* @vite-ignore */ `${address}?forsok=${attempts}`) as Promise<{ default: Guide }>)
      : import("virtual:hjelp")
  ).then(
    (module) => {
      setFailed(false);
      setGuide(module.default);
    },
    () => {
      attempts += 1;
      loading = undefined;
      setFailed(true);
    },
  );
}

/** HTML fra hjelpen (en side eller en seksjon i en kommandofil). */
function Html(props: { html: string }) {
  // oxlint-disable-next-line solid/no-innerhtml -- laget av ui/scripts/hjelp.mjs fra hjelp/ i repoet da appen ble bygget; rå HTML i markdown avvises der.
  return <div lang="nb" innerHTML={props.html} />;
}

function Contents(props: { guide: Guide }) {
  const commands = () => props.guide.commands.filter((c) => c.doc);
  return (
    <div class="hjelp-liste">
      <For each={KINDS}>
        {(kind) => (
          <Show when={props.guide.pages.filter((p) => p.type === kind).length > 0}>
            <section>
              <h3>{t(`guide.kind.${kind}`)}</h3>
              <ul lang="nb">
                <For each={props.guide.pages.filter((p) => p.type === kind)}>
                  {(page) => (
                    <li>
                      <button
                        type="button"
                        class="lenkeknapp"
                        onClick={() => openGuide({ kind: "page", id: page.id })}
                      >
                        {page.title}
                      </button>
                      <span class="liten dempet">{page.summary}</span>
                    </li>
                  )}
                </For>
              </ul>
            </section>
          </Show>
        )}
      </For>
      <Show when={commands().length > 0}>
        <section>
          <h3>{t("guide.commands")}</h3>
          {/* Gruppert per kategori i registeret, så lista er til å finne fram i med mange oppslag. */}
          <For
            each={CATEGORIES.filter((c) => commands().some((command) => command.category === c))}
          >
            {(category) => {
              const inCategory = () => commands().filter((c) => c.category === category);
              return (
                <details class="hjelp-gruppe">
                  <summary>
                    {t(`help.category.${category}`)}{" "}
                    <span class="liten dempet">({inCategory().length})</span>
                  </summary>
                  <ul lang="nb">
                    <For each={inCategory()}>
                      {(command) => (
                        <li>
                          <button
                            type="button"
                            class="lenkeknapp"
                            onClick={() => openGuide({ kind: "command", id: command.id })}
                          >
                            {command.name}
                          </button>
                          <span class="liten dempet">{command.description.split(". ")[0]}.</span>
                        </li>
                      )}
                    </For>
                  </ul>
                </details>
              );
            }}
          </For>
        </section>
      </Show>
    </div>
  );
}

function Page(props: { page: GuidePage }) {
  return (
    <article class="hjelp-side">
      <h3 tabindex="-1">{props.page.title}</h3>
      <Html html={props.page.html} />
    </article>
  );
}

function Command(props: { command: GuideCommand }) {
  const c = () => props.command;
  return (
    <article class="hjelp-side">
      <h3 tabindex="-1">{c().name}</h3>
      <p lang="nb">{c().description}</p>
      <Show when={c().doc}>
        {(doc) => (
          <>
            <h4>{t("guide.answer")}</h4>
            <Html html={doc().answer} />
          </>
        )}
      </Show>
      <h4>{t("help.syntax")}</h4>
      <ul class="hjelp-skrivemater">
        <For each={c().signatures}>
          {(signature) => (
            <li>
              <code>{signature.label}</code>
            </li>
          )}
        </For>
      </ul>
      <h4>{t("help.examples")}</h4>
      <ol class="hjelp-rader">
        <For each={c().examples}>
          {(example) => (
            <li class="hjelp-rad">
              {/* Radene eksempelet bygger på (som `f(x) = x^2 - 4` for `Nullpunkt(f)`), før inndataene. */}
              <Show when={example.setup.length > 0}>
                <p class="liten dempet">{t("help.setup", { lines: example.setup.join("; ") })}</p>
              </Show>
              <div class="hjelp-inndata">
                <span class="hjelp-etikett">{t("guide.input")}</span>
                <code>{example.line}</code>
              </div>
              <Show when={example.shown}>
                {(shown) => (
                  <div class="hjelp-svar">
                    <span class="hjelp-etikett">{t("guide.result")}</span>
                    <For each={shown().answer}>
                      {(line) => (
                        <span class="hjelp-svarlinje">
                          <span class="hjelp-tegn">{line.sign}</span>{" "}
                          <Formula
                            latex={line.latex}
                            text={line.text}
                            approximate={line.sign === "≈"}
                          />
                        </span>
                      )}
                    </For>
                    <Show when={shown().note}>
                      {(note) => <p class="hjelp-merknad">{note()}</p>}
                    </Show>
                  </div>
                )}
              </Show>
            </li>
          )}
        </For>
      </ol>
      <Show when={c().doc?.limits}>
        {(limits) => (
          <>
            <h4>{t("guide.limits")}</h4>
            <Html html={limits()} />
          </>
        )}
      </Show>
      <Show when={c().doc?.seeAlso}>
        {(seeAlso) => (
          <>
            <h4>{t("guide.seeAlso")}</h4>
            <Html html={seeAlso()} />
          </>
        )}
      </Show>
    </article>
  );
}

export default function HelpPanel() {
  let body!: HTMLDivElement;
  let aside: HTMLElement | undefined;
  // Fokus før panelet ble åpnet, så det kan gis tilbake når panelet lukkes.
  let before: Element | null = null;

  createEffect(
    () => guideView(),
    (view, previous) => {
      if (!view) {
        if (previous && before instanceof HTMLElement && before.isConnected) before.focus();
        return;
      }
      if (!previous) before = document.activeElement;
      load();
      // En ny side begynner øverst, med fokus på tittelen.
      requestAnimationFrame(() => {
        // I et smalt vindu står panelet under arbeidsflaten (guide.css); det rulles inn når det
        // åpnes, ellers ser eleven ikke at noe skjedde.
        if (!previous && matchMedia("(max-width: 760px)").matches)
          aside?.scrollIntoView({ block: "start" });
        body.scrollTop = 0;
        (body.querySelector<HTMLElement>("h3[tabindex]") ?? body).focus({ preventScroll: true });
      });
    },
  );

  const page = (view: GuideView) =>
    view.kind === "page" ? guide()?.pages.find((p) => p.id === view.id) : undefined;
  const command = (view: GuideView) =>
    view.kind === "command" ? guide()?.commands.find((c) => c.id === view.id) : undefined;

  /** Lenkene i sidene åpner en annen side i panelet. Ingen lenke her navigerer bort fra appen,
      heller ikke en med en adresse panelet ikke kjenner. */
  function follow(event: MouseEvent) {
    const link = event.target instanceof Element ? event.target.closest("a[href]") : null;
    if (!link) return;
    event.preventDefault();
    const view = event.type === "click" && viewOfLink(link.getAttribute("href") ?? "");
    if (view) openGuide(view);
  }

  /** Escape med fokus i panelet lukker panelet og gir fokus tilbake, og når ikke snarveiene i
      App.tsx (der avbryter den verktøyet eller en ventende operasjon). Lytteren står på panelet
      selv, så den kommer før `window`. */
  function escape(event: KeyboardEvent) {
    if (event.key !== "Escape" || event.defaultPrevented) return;
    event.preventDefault();
    event.stopPropagation();
    closeGuide();
  }

  return (
    <Show when={guideView()}>
      {(view) => (
        <aside
          ref={(element) => {
            aside = element;
            element.addEventListener("keydown", escape);
          }}
          class="hjelp-panel"
          aria-label={t("guide.title")}
        >
          <Panelhode
            title={t("guide.title")}
            back={
              view().kind === "contents"
                ? undefined
                : { label: t("guide.contents"), onClick: () => openGuide() }
            }
          >
            <button
              type="button"
              class="ikonknapp"
              aria-label={t("guide.close")}
              title={t("guide.close")}
              onClick={closeGuide}
            >
              <Glyph d="M6 6l12 12M18 6 6 18" />
            </button>
          </Panelhode>
          <div
            ref={body}
            class="hjelp-innhold scroll"
            tabindex="-1"
            onClick={follow}
            onAuxClick={follow}
          >
            <Show when={language() !== "nb"}>
              <p class="hint" lang={language()}>
                {t("guide.onlyNb")}
              </p>
            </Show>
            <Show
              when={guide()}
              fallback={failed() && <p class="error">{t("guide.loadFailed")}</p>}
            >
              {(loaded) => (
                <Show
                  when={page(view())}
                  fallback={
                    <Show when={command(view())} fallback={<Contents guide={loaded()} />}>
                      {(found) => <Command command={found()} />}
                    </Show>
                  }
                >
                  {(found) => <Page page={found()} />}
                </Show>
              )}
            </Show>
          </div>
        </aside>
      )}
    </Show>
  );
}
