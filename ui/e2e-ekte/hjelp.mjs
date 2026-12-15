// Hjelpere for flytene i ekte nettlesere: elementer finnes på rolle og navn (XPath), og mattefeltet
// (CAS-rader) skrives med ekte tastetrykk. `t` er oppsettet fra `start()` i harness.mjs.
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

const AXE = readFileSync(createRequire(import.meta.url).resolve("axe-core/axe.min.js"), "utf8");

/** Teksten som XPath-streng. */
const lit = (text) =>
  text.includes('"') ? `concat("${text.split('"').join('", \'"\', "')}")` : `"${text}"`;

/** Tasten som markerer alt i et felt sammen med «a» (CodeMirror og mattefeltet følger plattformen). */
export const MOD = process.platform === "darwin" ? "Meta" : "Control";

export function helpers(t) {
  const { b } = t;

  /** Elementet (uansett tagg) med rollen og navnet, der navnet er `aria-label` eller teksten. */
  const byRole = (role, name) =>
    b.$(
      `//*[@role=${lit(role)}][normalize-space(@aria-label)=${lit(name)} or normalize-space(.)=${lit(name)}]`,
    );
  /** En knapp med navnet (`aria-label` eller teksten), også i en åpen dialog. */
  const button = (name) =>
    b.$(`//button[normalize-space(@aria-label)=${lit(name)} or normalize-space(.)=${lit(name)}]`);
  const tab = (name) => byRole("tab", name);
  /** Dialogen med navnet (`<dialog open>` eller `role=dialog`). */
  const dialog = (name) =>
    b.$(
      `//*[(self::dialog and @open) or @role="dialog"][@aria-label=${lit(name)} or .//h2[normalize-space()=${lit(name)}]]`,
    );

  /** Klikk når elementet er klikkbart, og vent til grensesnittet har tatt igjen. */
  async function press(element) {
    await t.idle();
    await element.waitForClickable({ timeout: 30_000 });
    await element.click();
    await t.idle();
  }

  /** Bytt arbeidsområde (fanene i toppfeltet). */
  const app = async (name) => press(await tab(name));

  /** Velg i Arkiv-menyen. */
  async function menu(item) {
    await t.idle();
    await (await b.$("button.filknapp")).click();
    // Menyvalg med «…» etter navnet har et spesialmellomrom; `item` er derfor starten av navnet.
    await (
      await b.$(`//*[@role="menuitem"][starts-with(normalize-space(.), ${lit(item)})]`)
    ).click();
    await t.idle();
  }

  // CAS-rad `row` er et mattefelt (`<math-field>`) mens den redigeres. WebDriver sin `setValue` virker
  // ikke på mattefeltet, så tekst skrives med ekte tastetrykk (`b.keys`) og leses med `text`.
  const casField = (row) => b.$(`[data-cas-row="${row}"]`);

  /** Gi CAS-rad `row` fokus og vent til mattefeltet har tastemottakeren aktiv. */
  async function casFocus(row) {
    await t.idle();
    await (await casField(row)).click();
    await b.waitUntil(
      () =>
        b.execute((n) => {
          const el = document.activeElement;
          const ready = el?.shadowRoot?.activeElement?.classList.contains("ML__keyboard-sink");
          return (
            el?.localName === "math-field" && el.getAttribute("data-cas-row") === String(n) && ready
          );
        }, row),
      { timeout: 30_000, timeoutMsg: `ventet på mattefeltet på rad ${row}`, interval: 100 },
    );
  }

  /** Teksten i CAS-rad `row` slik motoren leser den. */
  const casValue = (row) =>
    b.execute((n) => {
      const el = document.querySelector(`[data-cas-row="${n}"]`);
      return !el ? null : "setText" in el ? el.text : (el.dataset.text ?? "");
    }, row);

  /** Skriv `text` på rad `row` med tastetrykk, og trykk Enter. */
  async function casEnter(row, text, key = "Enter") {
    await casFocus(row);
    await b.keys(text);
    await b.keys(key);
    await t.idle();
  }

  const casRows = () => t.rpc("cas_rows");
  /** Svarene i CAS-loggen som tekst, rad for rad. */
  const outputs = async () => (await casRows()).map((r) => r.output?.text);
  /** Vent til svarene i loggen er nøyaktig `wanted`. */
  const expectOutputs = (wanted, what) =>
    t.until(async () => JSON.stringify(await outputs()) === JSON.stringify(wanted), what);

  const objects = async () => (await t.rpc("ui_snapshot")).objects.items;

  /** Kjør axe (WCAG A og AA) på siden slik den står, og gi brudd som «regel: mål». */
  async function axeViolations() {
    await t.idle();
    await b.execute(AXE);
    return b.execute(() =>
      window.axe
        .run(document, {
          runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"] },
        })
        .then((result) =>
          result.violations.map(
            (v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join("; ")}`,
          ),
        ),
    );
  }

  return {
    byRole,
    button,
    tab,
    dialog,
    press,
    app,
    menu,
    casField,
    casFocus,
    casValue,
    casEnter,
    casRows,
    outputs,
    expectOutputs,
    objects,
    axeViolations,
  };
}
