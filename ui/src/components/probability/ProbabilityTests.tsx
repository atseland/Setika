// Hypotesetest (D346): testen, tallene og den alternative hypotesen i venstre panel, regnet ut mens
// eleven skriver. Grafikkfeltet viser fordelingen under H₀ med p-verdien merket, og boksen med H₀, H₁,
// α, utvalget, p-verdien og konklusjonen.
import { createEffect, createMemo, createSignal, createUniqueId, For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { t, type Key } from "../../i18n";
import {
  commit,
  fieldErrorText,
  panel,
  probabilityApi,
  settings,
  TEST_SIDES,
  TESTS,
  type Panel,
  type Settings,
  type TestKind,
  type TestOutcome,
  type TestReply,
  type TestSettings,
  type TestSide,
} from "../../probability/probability";
import { fail, revision } from "../../state";
import { inform } from "../../state/toast";
import { newest } from "../../backend/queue";
import { insertFigure } from "../../probability/image";
import { currentTab } from "../../probability/tabs";
import { arrowNav } from "../../shared/focus";
import ProbabilityChart from "./ProbabilityChart";
import CopyButton from "./CopyButton";
import ProbabilitySwitch from "./ProbabilitySwitch";
import { ariaBool } from "../../shared/aria";
import { Glyph } from "../common/Icon";

interface Field {
  key: string;
  label: Key;
  /** Symbolet foran teksten, som i Fordelinger (S3); datalister og tabeller har ingen. */
  symbol?: string;
  /** Flere linjer (datalister og tabeller). */
  area?: boolean;
  placeholder?: string;
}

const field = (key: string, symbol: string, label = key): Field => ({
  key,
  symbol,
  label: `probability.field.${label}` as Key,
});
const area = (key: string, placeholder?: string): Field => ({
  key,
  label: `probability.field.${key}` as Key,
  area: true,
  placeholder,
});

const SUB: Record<string, string> = { "": "", "1": "₁", "2": "₂" };

/** Oppsummerte tall, og datalisten som kan brukes i stedet. */
const sample = (suffix: string) => [
  field(`mean${suffix}`, `x̄${SUB[suffix]}`),
  field(`s${suffix}`, `s${SUB[suffix]}`),
  field(`n${suffix}`, `n${SUB[suffix]}`),
  area(`data${suffix}`),
];

/** En andel: p₀, n, x og α, i den rekkefølgen (S3, som i utkastet). */
const proportion = [field("p0", "p₀"), field("n", "n", "trials"), field("successes", "x")];

const FIELDS: Record<TestKind, Field[]> = {
  zMean: [
    field("mu0", "μ₀"),
    field("sigma", "σ"),
    field("mean", "x̄"),
    field("n", "n"),
    area("data"),
  ],
  tMean: [field("mu0", "μ₀"), ...sample("")],
  proportion,
  binomial: proportion,
  welch: [...sample("1"), ...sample("2")],
  chiFit: [area("observed", "18 22 20"), area("expected", "1 1 1")],
  chiIndependence: [area("table", "10 20\n20 10")],
};

const Chevron = () => <Glyph d="m6 9 6 6 6-6" />;

/** Parameteren og verdien den sammenlignes med, i valget av alternativ hypotese. */
const COMPARED: Partial<Record<TestKind, [string, string]>> = {
  zMean: ["μ", "μ₀"],
  tMean: ["μ", "μ₀"],
  proportion: ["p", "p₀"],
  binomial: ["p", "p₀"],
  welch: ["μ₁", "μ₂"],
};
const SIGN: Record<TestSide, string> = { two: "≠", less: "<", greater: ">" };

/** Teksten under x-aksen for fordelingen under H₀. */
const AXIS: Record<string, string> = { binomial: "", normal: "Z", studentT: "T", chiSquared: "χ²" };

export default function ProbabilityTests() {
  const s = () => settings() as Settings;
  /** Det eleven holder på å skrive i et felt, før feltet forlates og verdien lagres. */
  const [draft, setDraft] = createSignal<TestSettings>();
  const test = () => draft() ?? s().test;
  /** Hva et svar gjelder: fanen, testen og dokumentets versjon (R3). */
  const keyOf = (x: TestSettings) =>
    JSON.stringify([currentTab(panel() as Panel).letter, x, revision()]);
  const [answer, setAnswer] = createSignal<{ key: string; reply: TestReply }>();
  const reply = () => answer()?.reply;
  /** Gjelder svaret det som vises nå? Ellers venter det på et nytt, og innsetting er sperret. */
  const current = () => answer()?.key === keyOf(test());
  const errorId = createUniqueId();
  const titleId = createUniqueId();
  const ask = newest();

  // Regn ut på nytt ved hver endring, også mens eleven skriver; bare det siste svaret vises.
  createEffect(
    // Et nytt objekt hver gang, så også en ny versjon av dokumentet gir et nytt svar med riktig nøkkel.
    () => ({ version: revision(), asked: test() }),
    ({ asked }) => {
      const valid = ask();
      const key = keyOf(asked);
      probabilityApi.test(asked).then((r) => valid() && setAnswer({ key, reply: r }), fail);
    },
  );
  // En annen fane eller et nytt dokument: det som ble skrevet, hører til den forrige.
  createEffect(
    () => panel()?.selected,
    () => setDraft(undefined),
  );

  const result = () => reply()?.result ?? undefined;
  /** Ingen felt for testen er fylt ut: da er det ikke noe å si fra om ennå (α er fylt ut fra før). */
  const untouched = () =>
    FIELDS[test().kind].every(({ key }) => (test().fields[key] ?? "").trim() === "");
  const error = () => {
    const found = reply()?.error ?? undefined;
    return found && untouched() && found.field !== "alpha" ? undefined : found;
  };

  const save = (patch: Partial<TestSettings>) => {
    setDraft(undefined);
    commit({ ...s(), test: { ...s().test, ...patch } });
  };
  const type = (patch: Partial<TestSettings>) => setDraft({ ...test(), ...patch });
  const fields = (key: string, value: string) => ({ fields: { ...test().fields, [key]: value } });

  const invalid = (key: string) => error()?.field === key;
  const describedBy = (key: string) => (invalid(key) ? errorId : undefined);

  const distributionName = (r: TestOutcome) =>
    t("probability.underNull", {
      distribution: t(`probability.distribution.${r.null.distribution}` as Key),
    });
  const titleText = (r: TestOutcome) =>
    [distributionName(r), ...r.null.params.map((q) => `${q.symbol} = ${q.text}`)].join(", ");
  const hypotheses = (r: TestOutcome) => ({
    null: r.hypotheses?.null ?? t(`probability.null.${test().kind}` as Key),
    alternative: r.hypotheses?.alternative ?? t(`probability.alt.${test().kind}` as Key),
  });
  const conclusion = (r: TestOutcome) => t(r.reject ? "probability.reject" : "probability.keep");
  /** Radene i boksen: hypotesene, α, utvalget, teststatistikken og p-verdien. */
  const rows = (r: TestOutcome): [string, string][] => {
    const h = hypotheses(r);
    const out: [string, string][] = [
      ["H₀", h.null],
      ["H₁", h.alternative],
      ["α", r.alphaText],
      ...r.sample.map((q): [string, string] => [q.symbol, q.text]),
    ];
    if (test().kind !== "binomial") out.push([r.symbol, r.statisticText]);
    if (r.df) out.push([t("probability.df"), r.df]);
    out.push([t("probability.pValue"), `≈ ${r.pValueText}`]);
    return out;
  };

  async function insert() {
    const r = result();
    const p = panel();
    if (!current() || !r || !p) return;
    const letter = currentTab(p).letter;
    const title = titleText(r);
    const box = rows(r);
    const id = await insertFigure(letter, {
      title,
      chart: r.chart,
      look: look(r),
      box,
      note: conclusion(r),
      command: `${t("probability.command")} ${r.command}`,
      alt: `${title}. ${box.map(([k, v]) => `${k}: ${v}`).join(", ")}. ${conclusion(r)}`,
    });
    if (id !== undefined) inform(() => t("probability.inserted"));
  }

  const look = (r: TestOutcome) => ({
    discrete: r.null.distribution === "binomial",
    cumulative: false,
    axis: AXIS[r.null.distribution] || t("probability.axis.successes"),
  });

  /** Et tekstfelt i skjemaet: regner mens eleven skriver, lagrer når feltet forlates. */
  const input = (
    key: string,
    text: () => string,
    patch: (value: string) => Partial<TestSettings>,
    id?: string,
  ) => (
    <input
      id={id}
      class="felt liten-felt"
      type="text"
      inputmode="decimal"
      autocomplete="off"
      name={key}
      value={text()}
      aria-invalid={ariaBool(invalid(key))}
      aria-describedby={[`probability-about-${key}`, describedBy(key)].filter(Boolean).join(" ")}
      onInput={(e) => type(patch(e.currentTarget.value))}
      onChange={(e) => save(patch(e.currentTarget.value))}
    />
  );

  /** En rad som i Fordelinger: symbolet (feltets navn), en kort tekst og feltet (S3). */
  const row = (key: string, symbol: string, about: string, control: JSX.Element) => (
    <div class="probability-parameter-top probability-field">
      <label for={`probability-${key}`} class="mat">
        <i>{symbol}</i>
      </label>
      <span id={`probability-about-${key}`} class="liten dempet">
        {about}
      </span>
      {control}
    </div>
  );

  return (
    <div class="probability-layout">
      <div class="probability-controls">
        <ProbabilitySwitch />
        <div class="probability-body rullesignal">
          <label class="visually-hidden" for="probability-test">
            {t("probability.test")}
          </label>
          <span class="velg">
            <select
              id="probability-test"
              class="felt tekst"
              title={t(`probability.test.${test().kind}`)}
              value={test().kind}
              onChange={(e) => save({ kind: e.currentTarget.value as TestKind })}
            >
              <For each={TESTS}>
                {(kind) => (
                  <option value={kind} selected={kind === test().kind}>
                    {t(`probability.test.${kind}`)}
                  </option>
                )}
              </For>
            </select>
            <Chevron />
          </span>
          <div class="probability-params probability-fields">
            <For each={FIELDS[test().kind]}>
              {(item) => {
                const text = createMemo(() => test().fields[item.key] ?? "");
                return (
                  <Show
                    when={!item.area && item.symbol}
                    fallback={
                      <label class="probability-field wide">
                        <span class="liten">{t(item.label)}</span>
                        <textarea
                          class="felt probability-area"
                          rows={item.key === "table" ? 4 : 2}
                          spellcheck="false"
                          name={item.key}
                          placeholder={item.placeholder}
                          value={text()}
                          aria-invalid={ariaBool(invalid(item.key))}
                          aria-describedby={describedBy(item.key)}
                          onInput={(e) => type(fields(item.key, e.currentTarget.value))}
                          onChange={(e) => save(fields(item.key, e.currentTarget.value))}
                        />
                      </label>
                    }
                  >
                    {(symbol) =>
                      row(
                        item.key,
                        symbol(),
                        t(item.label),
                        input(
                          item.key,
                          text,
                          (v) => fields(item.key, v),
                          `probability-${item.key}`,
                        ),
                      )
                    }
                  </Show>
                );
              }}
            </For>
            {row(
              "alpha",
              "α",
              t("probability.field.alpha"),
              input(
                "alpha",
                () => test().alpha,
                (alpha) => ({ alpha }),
                "probability-alpha",
              ),
            )}
          </div>
          <div class="probability-calc">
            <Show when={COMPARED[test().kind]}>
              {(pair) => (
                <div
                  class="segment probability-mode"
                  role="group"
                  aria-label={t("probability.alternative")}
                  onKeyDown={arrowNav}
                >
                  <For each={TEST_SIDES}>
                    {(side) => (
                      <button
                        type="button"
                        aria-pressed={ariaBool(test().alternative === side)}
                        onClick={() => save({ alternative: side })}
                      >
                        <span class="mat" aria-hidden="true">
                          <i>{pair()[0]}</i> {SIGN[side]} <i>{pair()[1]}</i>
                        </span>
                        <span class="visually-hidden">{t(`probability.alternative.${side}`)}</span>
                      </button>
                    )}
                  </For>
                </div>
              )}
            </Show>
            <div class="mat probability-formula">
              <span>
                <i>p</i>-{t("probability.value")}
              </span>
              <span aria-hidden="true">≈</span>
              <output class="formelfelt bred" data-result="p" aria-live="polite">
                {result()?.pValueText ?? ""}
              </output>
            </div>
            <Show when={error()}>
              {(e) => (
                <p id={errorId} class="error" role="alert">
                  {fieldErrorText(e())}
                </p>
              )}
            </Show>
            <For each={result()?.warnings}>
              {(warning) => <p class="liten dempet">{t(`probability.warning.${warning}`)}</p>}
            </For>
            <Show when={result()?.expected}>
              {(table) => (
                <table class="tabell tett probability-expected">
                  <caption class="liten">{t("probability.expected")}</caption>
                  <tbody>
                    <For each={table()}>
                      {(row) => (
                        <tr>
                          <For each={row}>{(cell) => <td class="tall">{cell}</td>}</For>
                        </tr>
                      )}
                    </For>
                  </tbody>
                </table>
              )}
            </Show>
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

      <section
        class={["probability-display", { stale: !result() && reply() !== undefined }]}
        aria-labelledby={titleId}
      >
        <Show
          when={result()}
          fallback={
            <>
              <h2 id={titleId}>{t("probability.section.tests")}</h2>
              <p class="hjelp dempet">{t("probability.testsEmpty")}</p>
            </>
          }
        >
          {(r) => (
            <>
              <div class="probability-top">
                <h2 id={titleId}>
                  {distributionName(r())}
                  <For each={r().null.params}>
                    {(q) => (
                      <>
                        {", "}
                        <span class="mat">
                          <i>{q.symbol}</i> = {q.text}
                        </span>
                      </>
                    )}
                  </For>
                </h2>
                <dl class="probability-box probability-test-result">
                  <For each={rows(r())}>
                    {([name, value]) => (
                      <div>
                        <dt>{name}</dt>
                        <dd>{value}</dd>
                      </div>
                    )}
                  </For>
                  <p class="probability-conclusion">{conclusion(r())}</p>
                </dl>
              </div>
              <ProbabilityChart chart={r().chart} {...look(r())} />
              <p class="probability-cas">
                {t("probability.command")} <code>{r().command}</code>
                <CopyButton text={r().command} />
              </p>
            </>
          )}
        </Show>
      </section>
    </div>
  );
}
