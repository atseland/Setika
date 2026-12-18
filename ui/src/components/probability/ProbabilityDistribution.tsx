// Fordelinger (D340): det eleven kan endre, står i venstre panel (visning, fordeling, valg, parametre,
// utregning og «Sett inn i besvarelsen»); det som utledes, i grafikkfeltet (tittel, forventning og
// spredning, graf eller tabell, og kommandoen i CAS).
import { glideFyll } from "../../shared/glidestil";
import { createEffect, createMemo, createSignal, createUniqueId, For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { documentEpoch } from "../../state/documentScope";
import { newest, serial } from "../../backend/queue";
import { arrowNav } from "../../shared/focus";
import { t, type Key } from "../../i18n";
import {
  commit,
  commitPanel,
  MODES,
  panel,
  preview,
  probabilityApi,
  setParameter,
  settings,
  settle,
  setView,
  view,
  type Computed,
  type BoundKey,
  type Distribution,
  type Mode,
  type Panel,
  type Parameter,
  type Settings,
  fieldErrorText,
} from "../../probability/probability";
import { fail, revision } from "../../state";
import { inform } from "../../state/toast";
import { currentTab, withTabSettings } from "../../probability/tabs";
import { distributionFigure } from "../../probability/figures";
import { insertFigure } from "../../probability/image";
import CopyButton from "./CopyButton";
import ContextMenu from "../common/ContextMenu";
import ProbabilityChart from "./ProbabilityChart";
import ProbabilitySwitch from "./ProbabilitySwitch";
import ProbabilityTable from "./ProbabilityTable";
import { ariaBool } from "../../shared/aria";

/** Fordelingene i velgeren, i to grupper (T30). Hver fordeling står i nøyaktig én gruppe. */
const DISTRIBUTION_GROUPS: { name: "discrete" | "continuous"; items: Distribution[] }[] = [
  { name: "discrete", items: ["binomial", "hypergeometric", "poisson"] },
  {
    name: "continuous",
    items: ["normal", "uniform", "exponential", "studentT", "chiSquared"],
  },
];

const MODE_LABEL: Record<Mode, string> = {
  left: "P(X ≤ b)",
  between: "P(a ≤ X ≤ b)",
  right: "P(X ≥ a)",
};

/** Intervallet slik det står på valget, med kursive variabler. */
const modeFace = (mode: Mode): JSX.Element =>
  mode === "left" ? (
    <>
      <i>P</i>(<i>X</i> ≤ <i>b</i>)
    </>
  ) : mode === "right" ? (
    <>
      <i>P</i>(<i>X</i> ≥ <i>a</i>)
    </>
  ) : (
    <>
      <i>P</i>(<i>a</i> ≤ <i>X</i> ≤ <i>b</i>)
    </>
  );

/** Grensene modusen bruker. */
const used = (mode: Mode): BoundKey[] =>
  mode === "left" ? ["b"] : mode === "right" ? ["a"] : ["a", "b"];

export default function ProbabilityDistribution() {
  const s = () => settings() as Settings;
  /** Hva et svar gjelder: fanen, innstillingene og dokumentets versjon (R3). */
  const keyOf = (x: Settings) =>
    JSON.stringify([currentTab(panel() as Panel).letter, x, revision()]);
  const [answer, setAnswer] = createSignal<{ key: string; reply: Computed }>();
  const computed = () => answer()?.reply;
  const setComputed = (reply: Computed) => setAnswer({ key: keyOf(s()), reply });
  /** Gjelder svaret det som vises nå? Ellers venter det på et nytt, og innsetting er sperret. */
  const current = () => answer()?.key === keyOf(s());
  /** Feilen og merknaden fra sist grensene ble løst fra en sannsynlighet. */
  const [solveError, setSolveError] = createSignal<string>();
  const [inexact, setInexact] = createSignal(false);
  const ids = { error: createUniqueId(), solve: createUniqueId(), result: createUniqueId() };
  const titleId = createUniqueId();
  let target: HTMLInputElement | undefined;
  const ask = newest();

  createEffect(
    // Et nytt objekt hver gang, så også en ny versjon av dokumentet gir et nytt svar med riktig nøkkel.
    () => ({ version: revision(), asked: s() }),
    ({ asked }) => {
      const valid = ask();
      const key = keyOf(asked);
      probabilityApi.compute(asked).then((reply) => valid() && setAnswer({ key, reply }), fail);
    },
  );

  const result = () => computed()?.result ?? undefined;
  const error = () => computed()?.error ?? undefined;
  // Mens en verdi er ugyldig, står grafen og grensene fra sist alt var gyldig.
  const lastValid = createMemo<Computed | undefined>((last) => {
    const now = computed();
    if (!now || now.result) return now;
    return last?.distribution === now.distribution ? last : now;
  });
  const drawn = () => lastValid()?.result ?? undefined;
  const stale = () => !result() && drawn() !== undefined;
  /** Står feilen ved et av feltene her? */
  const placed = (field: string) =>
    params().some((p) => p.key === field) || (used(s().mode) as string[]).includes(field);
  /** Feilen når den ikke hører til et av feltene her. */
  const looseError = () => {
    const e = error();
    return e && !placed(e.field) ? e : undefined;
  };
  const resultLabel = () => {
    const r = result();
    return r ? `${r.expression} ${r.probabilityExact ? "=" : "≈"} ${r.probabilityText}` : undefined;
  };

  /** Lagre en endring brukeren har gjort; merknader fra forrige løsning gjelder ikke lenger. */
  function change(next: Settings) {
    // Et avvist tall skal ikke bli stående i sannsynlighetsfeltet.
    if (target && solveError() !== undefined) target.value = probabilityText();
    setSolveError(undefined);
    setInexact(false);
    commit(next);
  }

  /** Hvor fordelingsmenyen står; `undefined` når den er lukket. */
  const [menuAt, setMenuAt] = createSignal<{ x: number; y: number }>();
  const choose = (distribution: Distribution) =>
    change({ ...s(), distribution, a: "", b: "", normalApproximation: false });

  /** Det en løsning bygger på, utenom grensene den skal finne. */
  const basis = (x: Settings) => JSON.stringify([x.distribution, x.mode, x.params[x.distribution]]);

  /** Finn grensene som gir sannsynligheten `text`, i fanen `letter` der utregningen startet, også
   * når eleven bytter fane mens det regnes (R4). */
  async function solve(text: string, letter = currentTab(panel() as Panel).letter): Promise<void> {
    if (text.trim() === "") return;
    const tab = () => panel()?.tabs.find((x) => x.letter === letter)?.settings;
    const asked = tab();
    if (!asked) return;
    const born = documentEpoch();
    try {
      const reply = await probabilityApi.compute(asked, text);
      // Innstillingene kan være endret mens det ble regnet.
      if (born !== documentEpoch()) return;
      const now = tab();
      if (!now) return;
      // Er grensene skrevet om, gjelder det brukeren skrev sist.
      if (now.a !== asked.a || now.b !== asked.b) return;
      if (basis(now) !== basis(asked)) return solve(text, letter);
      const here = () => currentTab(panel() as Panel).letter === letter;
      const solved = reply.result?.solved ? reply.result : undefined;
      if (!solved) {
        if (here()) setSolveError(reply.error ? fieldErrorText(reply.error) : undefined);
        return;
      }
      const bounds = Object.fromEntries(used(now.mode).map((k) => [k, solved[k].text]));
      if (!here()) {
        // Fanen vises ikke lenger: grensene lagres i den, uten å røre fanen som vises.
        const p = panel();
        if (p) void commitPanel(withTabSettings(p, letter, { ...now, ...bounds }));
        return;
      }
      change({ ...now, ...bounds });
      setComputed(reply);
      setInexact(solved.inexact);
      // Feltet viser sannsynligheten grensene faktisk gir, også når den er uendret.
      if (target) target.value = solved.probabilityText;
    } catch (reason) {
      fail(reason);
    }
  }

  const boundText = (key: "a" | "b") => s()[key] || drawn()?.[key].text || "";

  /** Stegene tas ett om gangen, så tette tastetrykk bygger på hverandre. */
  const nudges = serial();

  /** Flytt en grense ett steg; motoren regner steget, avrundingen og klemmingen. */
  function nudge(key: BoundKey, up: boolean) {
    const born = documentEpoch();
    // Steget hører til fanen det ble tatt i, også om det venter i køen mens eleven bytter (K1).
    const letter = currentTab(panel() as Panel).letter;
    const tab = () => panel()?.tabs.find((x) => x.letter === letter)?.settings;
    void nudges(async () => {
      const asked = tab();
      if (born !== documentEpoch() || !asked) return;
      const next = await probabilityApi.nudge(asked, key, up);
      const now = tab();
      // Har brukeren endret noe mens det ble regnet, gjelder det brukeren gjorde.
      if (!next || !now || born !== documentEpoch() || basis(now) !== basis(asked)) return;
      if (now.a !== asked.a || now.b !== asked.b) return;
      const moved = { ...now, a: next.a, b: next.b };
      if (currentTab(panel() as Panel).letter === letter) return change(moved);
      // Fanen vises ikke lenger: steget lagres i den, uten å røre fanen som vises.
      const p = panel();
      if (p) await commitPanel(withTabSettings(p, letter, moved));
    }).catch(fail);
  }

  /** Grafikkfeltet som et bilde i deloppgaven til fanen (D340, D341). Står tabellen, er bildet
   * likevel grafen (godkjent av stedfortrederen). Bare et svar som gjelder det som vises (R3). */
  async function insert() {
    const shown = computed();
    const r = result();
    const p = panel();
    if (!current() || !shown?.moments || !r || !p) return;
    const figure = distributionFigure(
      {
        title: titleText(),
        chart: r.chart,
        look: { discrete: discrete(), cumulative: s().cumulative, axis: axis() },
        moments: shown.moments,
        approximation: r.approximation,
        command: r.command,
        result: resultLabel(),
      },
      {
        approximation: t("probability.normalApproximation"),
        poor: t("probability.approximationPoor"),
        exact: t("probability.legend.exact"),
        normal: t("probability.legend.normal"),
        command: t("probability.command"),
      },
    );
    const id = await insertFigure(currentTab(p).letter, figure);
    if (id !== undefined) inform(() => t("probability.inserted"));
  }

  const parameterText = (p: Parameter) => s().params[s().distribution]?.[p.key] ?? p.text;
  const invalid = (field: string) => error()?.field === field;
  const describedBy = (field: string) => (invalid(field) ? ids.error : undefined);
  const params = () => {
    const shown = computed();
    return shown?.distribution === s().distribution ? shown.params : [];
  };
  const discrete = () => computed()?.discrete ?? false;
  const shownView = () => (discrete() ? view() : "chart");
  // Feltene skrives bare når teksten faktisk endres; ellers ville et svar fra motoren kunne
  // overskrive det brukeren holder på å skrive.
  const probabilityText = createMemo(() => result()?.probabilityText ?? "");

  /** Overskriften over grafen: «Binomisk fordeling, n = 10, p = 0.5». */
  const title = () => (
    <>
      {t(`probability.distribution.${s().distribution}`)}
      <For each={params()}>
        {(p) => (
          <>
            {", "}
            <span class="mat">
              <i>{p.symbol}</i> = {parameterText(p)}
            </span>
          </>
        )}
      </For>
    </>
  );

  /** Tittelen som ren tekst, til bildet: «Binomisk fordeling, n = 10, p = 0.5». */
  const titleText = () =>
    [
      t(`probability.distribution.${s().distribution}`),
      ...params().map((p) => `${p.symbol} = ${parameterText(p)}`),
    ].join(", ");

  /** Kommandoen som gir samme verdi i en CAS-rad, når intervallet har en. */
  const command = () =>
    computed()?.distribution === s().distribution ? (result()?.command ?? undefined) : undefined;

  /** Feltet for en grense, inne i formelen. */
  const boundField = (key: BoundKey) => {
    const text = createMemo(() => boundText(key));
    const id = `probability-bound-${key}`;
    return (
      <>
        <label class="visually-hidden" for={id}>
          {t(`probability.bound.${key}`)}
        </label>
        <input
          id={id}
          class="formelfelt"
          type="text"
          inputmode="decimal"
          autocomplete="off"
          value={text()}
          aria-invalid={ariaBool(invalid(key))}
          aria-describedby={describedBy(key)}
          onChange={(e) => change({ ...s(), [key]: e.currentTarget.value })}
          onKeyDown={(e) => {
            if (e.key !== "ArrowUp" && e.key !== "ArrowDown") return;
            e.preventDefault();
            nudge(key, e.key === "ArrowUp");
          }}
        />
      </>
    );
  };

  /** Uttrykket med grensene som felt: `P(X ≤ [b]) = [sannsynlighet]`. */
  // Bare byttet modus bygger feltene på nytt; en endring av en grense beholder dem (og fokuset).
  const mode = createMemo(() => s().mode);
  /** `=` når sannsynligheten står uavkortet i feltet, `≈` når den er avrundet; leses som «omtrent». */
  const sign = () =>
    result()?.probabilityExact === false ? (
      <>
        <span aria-hidden="true">≈</span>
        <span class="visually-hidden">{t("a11y.approx")}</span>
      </>
    ) : (
      <span>=</span>
    );
  const formula = () => {
    switch (mode()) {
      case "left":
        return (
          <>
            <span>
              <i>P</i>(<i>X</i> ≤
            </span>
            {boundField("b")}
            <span>)</span>
            {sign()}
          </>
        );
      case "right":
        return (
          <>
            <span>
              <i>P</i>(<i>X</i> ≥
            </span>
            {boundField("a")}
            <span>)</span>
            {sign()}
          </>
        );
      case "between":
        return (
          <>
            <span>
              <i>P</i>(
            </span>
            {boundField("a")}
            <span>
              ≤ <i>X</i> ≤
            </span>
            {boundField("b")}
            <span>)</span>
            {sign()}
          </>
        );
    }
  };

  /** Teksten under x-aksen. */
  const axis = () => {
    const kind = s().distribution as string;
    if (kind === "binomial" || kind === "hypergeometric") return t("probability.axis.successes");
    return kind === "poisson" ? t("probability.axis.events") : "X";
  };

  const toggle = (label: Key, checked: boolean, flip: () => void) => (
    <label class="avkryss">
      <input type="checkbox" checked={checked} onChange={flip} />
      {t(label)}
    </label>
  );

  return (
    <div class="probability-layout">
      <div class="probability-controls">
        <ProbabilitySwitch />
        <div class="probability-body rullesignal">
          <div class="segment probability-view" role="group" aria-label={t("probability.view")}>
            <For each={["chart", "table"] as const}>
              {(id) => (
                <button
                  type="button"
                  aria-pressed={ariaBool(shownView() === id)}
                  disabled={id === "table" && !discrete()}
                  title={id === "table" && !discrete() ? t("probability.noTable") : undefined}
                  onClick={() => setView(id)}
                >
                  {t(`probability.view.${id}` as Key)}
                </button>
              )}
            </For>
          </div>
          <span class="visually-hidden" id="probability-distribution-label">
            {t("probability.distribution")}
          </span>
          <span class="velg">
            <button
              type="button"
              id="probability-distribution"
              class="felt tekst probability-select"
              aria-haspopup="menu"
              aria-expanded={ariaBool(menuAt() !== undefined)}
              aria-labelledby="probability-distribution-label probability-distribution-value"
              onClick={(e) => {
                e.currentTarget.focus();
                const box = e.currentTarget.getBoundingClientRect();
                setMenuAt({ x: box.left, y: box.bottom + 4 });
              }}
            >
              <span id="probability-distribution-value">
                {t(`probability.distribution.${s().distribution}`)}
              </span>
            </button>
            <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
              <path d="m6 9 6 6 6-6" />
            </svg>
          </span>
          <Show when={menuAt()}>
            {(at) => (
              <ContextMenu
                x={at().x}
                y={at().y}
                label={t("probability.distribution")}
                onClose={() => setMenuAt(undefined)}
                sections={DISTRIBUTION_GROUPS.map((group) => ({
                  heading: t(`probability.group.${group.name}`),
                  items: group.items.map((id) => ({
                    label: t(`probability.distribution.${id}`),
                    checked: id === s().distribution,
                    run: () => {
                      if (id !== s().distribution) choose(id);
                    },
                  })),
                }))}
              />
            )}
          </Show>
          <div class="probability-toggles">
            {toggle("probability.cumulative", s().cumulative, () =>
              change({ ...s(), cumulative: !s().cumulative }),
            )}
            <Show when={discrete()}>
              {toggle("probability.normalApproximation", s().normalApproximation, () =>
                change({ ...s(), normalApproximation: !s().normalApproximation }),
              )}
            </Show>
          </div>
          {/* Alltid høyden av tre parametre, så utregningen under står fast (D340). */}
          <div class="probability-params">
            <For keyed={false} each={params()}>
              {(p) => {
                const text = createMemo(() => parameterText(p()));
                const described = () =>
                  [`probability-about-${p().key}`, describedBy(p().key)].filter(Boolean).join(" ");
                return (
                  <div class="probability-parameter">
                    <div class="probability-parameter-top">
                      <label for={`probability-${p().key}`} class="mat">
                        <i>{p().symbol}</i>
                      </label>
                      <span id={`probability-about-${p().key}`} class="liten dempet">
                        {t(`probability.param.${p().key}` as Key)}
                      </span>
                      <input
                        id={`probability-${p().key}`}
                        class="felt liten-felt"
                        type="text"
                        inputmode="decimal"
                        autocomplete="off"
                        value={text()}
                        aria-invalid={ariaBool(invalid(p().key))}
                        aria-describedby={described()}
                        onChange={(e) => change(setParameter(s(), p().key, e.currentTarget.value))}
                      />
                    </div>
                    <input
                      type="range"
                      class="glider"
                      aria-label={t("probability.slider", { name: p().symbol })}
                      min={p().min}
                      max={p().max}
                      step={p().step}
                      value={p().value ?? p().min}
                      style={glideFyll(p().min, p().max, p().value ?? p().min)}
                      onInput={(e) => preview(setParameter(s(), p().key, e.currentTarget.value))}
                      onPointerUp={settle}
                      onBlur={settle}
                      onChange={(e) => change(setParameter(s(), p().key, e.currentTarget.value))}
                    />
                    <Show when={invalid(p().key) && error()}>
                      {(e) => (
                        <p id={ids.error} class="error" role="alert">
                          {fieldErrorText(e())}
                        </p>
                      )}
                    </Show>
                  </div>
                );
              }}
            </For>
          </div>

          <div class="probability-calc">
            <div
              class="segment probability-mode"
              role="group"
              aria-label={t("probability.interval")}
              onKeyDown={arrowNav}
            >
              <For each={MODES}>
                {(mode) => (
                  <button
                    type="button"
                    aria-pressed={ariaBool(s().mode === mode)}
                    onClick={() => change({ ...s(), mode })}
                  >
                    <span class="mat" aria-hidden="true">
                      {modeFace(mode)}
                    </span>
                    <span class="visually-hidden">{MODE_LABEL[mode]}</span>
                  </button>
                )}
              </For>
            </div>
            <div class="mat probability-formula">
              {formula()}
              <label class="visually-hidden" for="probability-value">
                {t("probability.probability")}
              </label>
              <input
                id="probability-value"
                ref={target}
                class="formelfelt bred"
                type="text"
                inputmode="decimal"
                autocomplete="off"
                value={probabilityText()}
                aria-invalid={ariaBool(solveError() !== undefined)}
                aria-describedby={solveError() === undefined ? undefined : ids.solve}
                onChange={(e) => void solve(e.currentTarget.value)}
                // Med tre desimaler viser feltet ofte alt det eleven skriver (0.975), og da kommer
                // ingen change-hendelse; Enter løser likevel.
                onKeyDown={(e) => {
                  if (e.key === "Enter") void solve(e.currentTarget.value);
                }}
              />
            </div>
            <Show when={solveError()}>
              {(message) => (
                <p id={ids.solve} class="error" role="alert">
                  {message()}
                </p>
              )}
            </Show>
            <Show when={invalid("a") || invalid("b")}>
              <Show when={error()}>
                {(e) => (
                  <p id={ids.error} class="error" role="alert">
                    {fieldErrorText(e())}
                  </p>
                )}
              </Show>
            </Show>
            {/* Feil som ikke hører til et felt her. */}
            <Show when={looseError()}>
              {(e) => (
                <p id={ids.error} class="error" role="alert">
                  {fieldErrorText(e())}
                </p>
              )}
            </Show>
            <Show when={inexact()}>
              <p class="liten dempet">{t("probability.inexact")}</p>
            </Show>
            {/* Svaret for skjermleser; feltene over er for å endre det. */}
            <div id={ids.result} class="visually-hidden" aria-live="polite" aria-atomic="true">
              <Show when={result()}>
                {(outcome) => (
                  <p class="probability-value">
                    <output
                      aria-label={
                        outcome().probabilityExact
                          ? undefined
                          : `${outcome().expression} ${t("a11y.approx")} ${outcome().probabilityText}`
                      }
                    >
                      {resultLabel()}
                    </output>
                  </p>
                )}
              </Show>
            </div>
            <button
              type="button"
              class="tekstknapp primar probability-insert"
              disabled={!result() || !current()}
              onClick={() => void insert().catch(fail)}
            >
              {t("probability.insert")}
            </button>
          </div>
        </div>
      </div>

      <section class={["probability-display", { stale: stale() }]} aria-labelledby={titleId}>
        <div class="probability-top">
          <h2 id={titleId}>{title()}</h2>
          <Show when={computed()?.moments}>
            {(m) => (
              <dl class="probability-box">
                <div>
                  <dt>
                    <i>E</i>(<i>X</i>)
                  </dt>
                  <dd data-moment="mean">{m().mean}</dd>
                </div>
                <div>
                  <dt>
                    {"Var"}(<i>X</i>)
                  </dt>
                  <dd data-moment="variance">{m().variance}</dd>
                </div>
                <div>
                  <dt>
                    <i>σ</i>
                  </dt>
                  <dd data-moment="deviation">{m().deviation}</dd>
                </div>
                <Show when={result()?.approximation}>
                  {(approx) => (
                    <div class="probability-approximation">
                      <dt>{t("probability.normalApproximation")}</dt>
                      <dd data-moment="approximation">{approx().text}</dd>
                      <Show when={!approx().reasonable}>
                        <p class="liten dempet">{t("probability.approximationPoor")}</p>
                      </Show>
                    </div>
                  )}
                </Show>
              </dl>
            )}
          </Show>
        </div>
        <Show when={stale()}>
          <p class="hjelp probability-stale" role="status">
            {t("flow.stale")}
          </p>
        </Show>
        <Show when={shownView() === "chart"} fallback={<ProbabilityTable chart={drawn()?.chart} />}>
          <ProbabilityChart
            chart={drawn()?.chart}
            discrete={discrete()}
            cumulative={s().cumulative}
            describedBy={ids.result}
            axis={axis()}
            onMove={(shift, direction) => {
              const keys = used(s().mode);
              nudge(keys.length === 2 && shift ? "a" : keys[keys.length - 1], direction > 0);
            }}
          />
        </Show>
        <Show when={command()}>
          {(text) => (
            <p class="probability-cas">
              {t("probability.command")} <code>{text()}</code>
              <CopyButton text={text()} />
            </p>
          )}
        </Show>
      </section>
    </div>
  );
}
