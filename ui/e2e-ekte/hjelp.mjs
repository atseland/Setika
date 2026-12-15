// Hjelpere for flytene i ekte nettlesere: elementer finnes på rolle og navn (XPath), og mattefeltet
// (CAS-rader) skrives med ekte tastetrykk. `t` er oppsettet fra `start()` i harness.mjs.
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { inflateSync } from "node:zlib";

const AXE = readFileSync(createRequire(import.meta.url).resolve("axe-core/axe.min.js"), "utf8");

/** Teksten som XPath-streng. */
const lit = (text) =>
  text.includes('"') ? `concat("${text.split('"').join('", \'"\', "')}")` : `"${text}"`;

/** Tasten som markerer alt i et felt sammen med «a» (CodeMirror og mattefeltet følger plattformen). */
export const MOD = process.platform === "darwin" ? "Meta" : "Control";

/**
 * Antall ulike farger i et PNG-skjermbilde (8 bit, RGB eller RGBA, uten fletting, som
 * WebDriver gir). Et tomt lerret er én farge; en tegnet flate og aksene gir mange.
 */
export function distinctColors(base64) {
  const png = Buffer.from(base64, "base64");
  const width = png.readUInt32BE(16);
  const height = png.readUInt32BE(20);
  const channels = { 2: 3, 6: 4 }[png[25]];
  if (png[24] !== 8 || !channels || png[28] !== 0) throw new Error("PNG-formatet støttes ikke");
  const parts = [];
  for (let at = 8; at < png.length; ) {
    const size = png.readUInt32BE(at);
    if (png.toString("latin1", at + 4, at + 8) === "IDAT")
      parts.push(png.subarray(at + 8, at + 8 + size));
    at += 12 + size;
  }
  const data = inflateSync(Buffer.concat(parts));
  const stride = width * channels;
  const rows = [];
  const seen = new Set();
  for (let y = 0; y < height; y++) {
    const filter = data[y * (stride + 1)];
    const line = Buffer.from(data.subarray(y * (stride + 1) + 1, (y + 1) * (stride + 1)));
    const prev = y > 0 ? rows[y - 1] : null;
    for (let x = 0; x < stride; x++) {
      const a = x >= channels ? line[x - channels] : 0;
      const b = prev ? prev[x] : 0;
      const c = prev && x >= channels ? prev[x - channels] : 0;
      const p = a + b - c;
      const pa = Math.abs(p - a);
      const pb = Math.abs(p - b);
      const pc = Math.abs(p - c);
      const paeth = pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
      const add = [0, a, b, (a + b) >> 1, paeth][filter];
      line[x] = (line[x] + add) & 255;
    }
    rows.push(line);
    for (let x = 0; x < width; x++) seen.add(line.readUIntBE(x * channels, 3));
  }
  return seen.size;
}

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
