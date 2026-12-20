// Brukerhjelpen (D356): et panel til høyre for arbeidsflaten som kan stå åpent mens eleven
// arbeider. Innholdet ble laget da appen ble bygget (`virtual:hjelp`, ui/scripts/hjelp.mjs), så
// panelet virker uten nett, i webappen og i eksamensprofilen. Se docs/hjelp.md.
import { createEffect, createSignal, For, Show } from "solid-js";
import { closeGuide, guideView, openGuide, viewOfLink, type GuideView } from "../../guide/state";
import type { Guide, GuideCommand, GuidePage } from "../../guide/types";
import { language, t } from "../../i18n";
import Formula from "../common/Formula";
import Panelhode from "../common/Panelhode";
import { Glyph } from "../common/Icon";

/** Sidetypene i den rekkefølgen innholdslista viser dem. */
const KINDS = ["veiledning", "feilsøking"] as const;

const [guide, setGuide] = createSignal<Guide>();
const [failed, setFailed] = createSignal(false);
let loading: Promise<void> | undefined;

/** Innholdet ligger i appen. Det lastes når panelet åpnes, og ellers kort tid etter oppstart, så
    webappen (uten service worker) har det også når nettet forsvinner etterpå. */
export function preloadGuide() {
  setTimeout(load, 3000);
}

function load() {
  loading ??= import("virtual:hjelp")
    .then((module) => void setGuide(module.default))
    .catch(() => void setFailed(true));
}

/** Tekst der `kode` står i baktikker (fakta i registeret). */
function Inline(props: { text: string }) {
  const parts = () => props.text.split("`").map((text, i) => ({ text, code: i % 2 === 1 }));
  return <For each={parts()}>{(part) => (part.code ? <code>{part.text}</code> : part.text)}</For>;
}

function Contents(props: { guide: Guide }) {
  const commands = () => props.guide.commands.filter((c) => c.facts);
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
      <section>
        <h3>{t("guide.commands")}</h3>
        <ul lang="nb">
          <For each={commands()}>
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
      </section>
    </div>
  );
}

function Page(props: { page: GuidePage }) {
  return (
    <article class="hjelp-side">
      <h3 tabindex="-1">{props.page.title}</h3>
      {/* oxlint-disable-next-line solid/no-innerhtml -- laget av ui/scripts/hjelp.mjs fra hjelp/ i repoet da appen ble bygget; rå HTML i markdown avvises der. */}
      <div lang="nb" innerHTML={props.page.html} />
    </article>
  );
}

function Command(props: { command: GuideCommand }) {
  const c = () => props.command;
  return (
    <article class="hjelp-side">
      <h3 tabindex="-1">{c().name}</h3>
      <p lang="nb">{c().description}</p>
      <Show when={c().facts}>
        {(facts) => (
          <>
            <h4>{t("guide.answer")}</h4>
            <p lang="nb">{facts().answer}</p>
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
      <Show when={c().facts}>
        {(facts) => (
          <>
            <h4>{t("guide.limits")}</h4>
            <ul lang="nb">
              <For each={facts().limits}>
                {(limit) => (
                  <li>
                    <Inline text={limit} />
                  </li>
                )}
              </For>
            </ul>
            <h4>{t("guide.seeAlso")}</h4>
            <ul lang="nb">
              <For each={facts().seeAlso}>
                {(other) => (
                  <li>
                    <button
                      type="button"
                      class="lenkeknapp"
                      onClick={() => openGuide({ kind: "command", id: other.id })}
                    >
                      {other.id}
                    </button>{" "}
                    {other.why}
                  </li>
                )}
              </For>
            </ul>
          </>
        )}
      </Show>
    </article>
  );
}

export default function HelpPanel() {
  let body!: HTMLDivElement;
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
        body.scrollTop = 0;
        (body.querySelector<HTMLElement>("h3[tabindex]") ?? body).focus({ preventScroll: true });
      });
    },
  );

  const page = (view: GuideView) =>
    view.kind === "page" ? guide()?.pages.find((p) => p.id === view.id) : undefined;
  const command = (view: GuideView) =>
    view.kind === "command" ? guide()?.commands.find((c) => c.id === view.id) : undefined;

  /** Lenkene i sidene åpner en annen side i panelet. */
  function follow(event: MouseEvent) {
    const link = event.target instanceof Element ? event.target.closest("a[href]") : null;
    const view = link && viewOfLink(link.getAttribute("href") ?? "");
    if (!view) return;
    event.preventDefault();
    openGuide(view);
  }

  return (
    <Show when={guideView()}>
      {(view) => (
        <aside class="hjelp-panel" aria-label={t("guide.title")}>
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
          <div ref={body} class="hjelp-innhold scroll" tabindex="-1" onClick={follow}>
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
