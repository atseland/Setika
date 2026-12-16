// Vektorfunksjoner i 3D i den ekte appen (WKWebView, B27): kurven fra `r(t)`, punktet `Punkt(r)`
// og tangentpilen, og at pilen følger punktet når det flyttes fra objektlisten med tastaturet.
// Dragingen med musa prøves i e2e/space.test.mjs. Scenen leses fra motoren i appen (det samme
// `scene3` som visningen tegner av), og visningen følges gjennom `data-`-attributtene og
// punktmerkene over lerretet. At WebGL faktisk tegner en kurve eller pil, sjekkes ved å skjule
// objektet med øyet på raden og telle pikslene i lerretet som endres. Skjermbildene i
// `skjermbilder/vektorfunksjon-<navn>.png` er til å se på og sammenliknes ikke med noe. Vi venter på
// tilstand, aldri på tid.
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { afterEach, beforeEach, describe, it } from "node:test";
import { assertWebviewVisible, casSet, startApp, SHOTS } from "./app.mjs";
import { changedPixels, decodePng } from "./png.mjs";

let app;
let b;

const until = (what, check, timeout = 30_000) =>
  b.waitUntil(check, { timeout, timeoutMsg: `ventet på: ${what}`, interval: 100 });
const tab = (name) => b.$(`//*[@role="tab"][normalize-space()="${name}"]`);
const near = (a, c) => Math.abs(a - c) < 1e-3;
/** Så mange endrede piksler må et skjult objekt gi; to tegninger av samme scene gir ingen. */
const DRAWN = 40;

/**
 * En motorkommando på 3D-flaten gjennom skallets kø, slik grensesnittet sender den (`call` i
 * backend/transport.ts). Svaret kommer på en Tauri-kanal, som i oppgaver.test.mjs.
 */
const engine = (command, args = {}) =>
  b.execute(
    (command, args) =>
      new Promise((resolve, reject) => {
        const tauri = window.__TAURI_INTERNALS__;
        const id = tauri.transformCallback((raw) => {
          if ("end" in raw) return;
          const m = raw.message;
          if (m.error != null) reject(new Error(JSON.stringify(m.error)));
          else resolve(m.ok ?? null);
        });
        tauri.invoke("engine", { command, args, reply: `__CHANNEL__:${id}` }).catch(reject);
      }),
    command,
    { ...args, surface: "space" },
  );

/** Objektet `name` i objektlisten til motoren. */
async function object(name) {
  const { items } = (await engine("ui_snapshot")).objects;
  const found = items.find((o) => o.name === name);
  assert.ok(found, `${name} mangler blant ${items.map((o) => o.name).join(", ")}`);
  return found;
}

const floats = (text) => [...new Float32Array(new Uint8Array(Buffer.from(text, "base64")).buffer)];

/** Det scenen tegner av objektet `name`: linjene (tallene etter hverandre) og punktet. */
async function drawn(name) {
  const { id } = await object(name);
  const view = { min: [-10, -10, -10], max: [10, 10, 10] };
  const { items } = await engine("scene3", { view, quality: "fine" });
  const own = items.filter((i) => i.object === id);
  return {
    lines: own.filter((i) => i.type === "polyline").map((i) => floats(i.points)),
    point: own.find((i) => i.type === "point"),
  };
}

/** Pilen `name`: fra og til (første strek i tegningen er skaftet). */
async function arrow(name) {
  const [shaft] = (await drawn(name)).lines;
  assert.ok(shaft, `${name} tegnes ikke som pil`);
  return [shaft.slice(0, 3), shaft.slice(3, 6)];
}

/** Skriv en ny rad på rad `row` og vent til motoren har den og har laget et svar uten feil. */
async function enter(row, text) {
  await casSet(b, row, text);
  await b.keys("Enter");
  await until(`rad ${row} «${text}»`, async () => (await engine("cas_rows")).length >= row);
  const saved = (await engine("cas_rows"))[row - 1];
  assert.equal(saved.error ?? null, null, `${text}: ${JSON.stringify(saved.error)}`);
}

/** Det visningen har tegnet: revisjonen den står på, og hvor merket til punktet står. */
const shown = (id) =>
  b.execute((object) => {
    const space = document.querySelector(".space");
    const mark = document.querySelector(`.space-point[data-object="${object}"]`);
    return {
      quality: space?.dataset.quality,
      revision: Number(space?.dataset.revision),
      draggable: mark?.hasAttribute("data-draggable") ?? false,
      // Et nytt merke har ingen plass før visningen er tegnet.
      at: (!mark?.hidden && mark?.style.transform) || null,
    };
  }, id);

/**
 * Vent til visningen har punktet tegnet i full oppløsning. Med `before` (en tidligere tilstand) også
 * til den står på en nyere revisjon og merket er flyttet.
 */
async function drawnPoint(id, before) {
  let state;
  await until(before ? "merket flyttet i visningen" : "punktet tegnet i visningen", async () => {
    state = await shown(id);
    const newer = !before || (state.revision > before.revision && state.at !== before.at);
    return state.quality === "fine" && state.at !== null && newer;
  });
  return state;
}

/**
 * Velg punktet `id` i objektlisten til 3D-lerretet med tastaturet og trykk `key` én gang: Enter på
 * lerretet åpner listen, Enter på punktet tar tak i det.
 */
async function moveFromList(id, key) {
  await b.execute(() => document.querySelector(".space canvas").focus());
  await b.keys("Enter");
  // Listen flytter selv fokus til et punkt i den når den er lastet; velg først etter det.
  await until("fokus i objektlisten", () =>
    b.execute(() => document.activeElement?.matches(".a11y-list [data-a11y-object]") ?? false),
  );
  const item = `[data-a11y-object="${id}"]`;
  await until("punktet i objektlisten", () =>
    b.execute((selector) => {
      const button = document.querySelector(selector);
      button?.focus();
      return button !== null && document.activeElement === button;
    }, item),
  );
  await b.keys("Enter");
  await until("punktet er valgt", () =>
    b.execute(
      (selector) => document.querySelector(selector)?.getAttribute("aria-pressed") === "true",
      item,
    ),
  );
  await b.keys(key);
}

/** Trykk på øyet på rad `row` til objektet er `visible`, og vent til 3D har tegnet det. */
async function setShown(row, visible) {
  const eye = () =>
    b.execute((n) => {
      const button = document.querySelectorAll(".cas-row")[n - 1]?.querySelector(".cas-eye");
      return button?.getAttribute("aria-pressed") ?? null;
    }, row);
  await until(`øyet på rad ${row}`, async () => (await eye()) !== null);
  if ((await eye()) === String(visible)) return;
  const before = await b.execute(() => Number(document.querySelector(".space").dataset.revision));
  await (await (await b.$$(".cas-row"))[row - 1].$(".cas-eye")).click();
  await until(`3D tegnet på nytt etter øyet på rad ${row}`, async () => {
    const { quality, revision } = await b.execute(() => {
      const { dataset } = document.querySelector(".space");
      return { quality: dataset.quality, revision: dataset.revision };
    });
    return (await eye()) === String(visible) && quality === "fine" && Number(revision) > before;
  });
}

/** Lerretet alene: uten fokusring, og med det som ligger over det gjort gjennomsiktig. */
async function canvasPicture() {
  const rect = await b.execute(() => {
    document.activeElement?.blur();
    for (const el of document.querySelector(".space").children)
      if (el.tagName !== "CANVAS") el.style.opacity = "0";
    const r = document.querySelector(".space canvas").getBoundingClientRect();
    return { x: r.x, y: r.y, w: r.width, h: r.height, wide: innerWidth };
  });
  // To bildeoppdateringer, så visningen har tegnet før bildet tas.
  await b.execute(
    () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => done()))),
  );
  const png = decodePng(Buffer.from(await b.takeScreenshot(), "base64"));
  await b.execute(() => {
    for (const el of document.querySelector(".space").children) el.style.opacity = "";
  });
  const scale = png.width / rect.wide;
  const box = {
    x: Math.round(rect.x * scale),
    y: Math.round(rect.y * scale),
    w: Math.round(rect.w * scale),
    h: Math.round(rect.h * scale),
  };
  return { png, box };
}

/** WebGL tegner objektet på rad `row`: lerretet er et annet når det er skjult enn når det vises. */
async function assertPainted(row) {
  await setShown(row, false);
  const hidden = await canvasPicture();
  await setShown(row, true);
  const visible = await canvasPicture();
  const changed = changedPixels(hidden.png, visible.png, visible.box);
  assert.ok(changed > DRAWN, `rad ${row} tegnes ikke i lerretet: ${changed} piksler endret`);
}

async function shot(name) {
  mkdirSync(SHOTS, { recursive: true });
  const file = path.join(SHOTS, `vektorfunksjon-${name}.png`);
  writeFileSync(file, Buffer.from(await b.takeScreenshot(), "base64"));
  console.log(`skjermbilde: ${file}`);
}

describe("vektorfunksjoner i 3D i den ekte appen (WKWebView)", () => {
  beforeEach(
    async () => {
      app = await startApp();
      b = app.browser;
      await (await tab("3D")).waitForDisplayed();
      await assertWebviewVisible(b);
      await (await tab("3D")).click();
      await (await b.$(".space[data-quality]")).waitForExist();
    },
    { timeout: 120_000 },
  );
  afterEach(() => app?.stop());

  it("tegner r(t) som kurve, og tangentpilen følger punktet som flyttes langs den", async () => {
    await enter(1, "r(t) = [cos(t), sin(t), t], 0 <= t <= 6");
    await enter(2, "A := Punkt(r)");
    await enter(3, "v := Tangentvektor(r, A)");

    // Kurven står i objektlisten og har mange punkter, alle på skruen x = cos z, y = sin z.
    const curve = (await drawn("r")).lines.flat();
    assert.ok(curve.length >= 300, `kurven har bare ${curve.length / 3} punkter`);
    for (let i = 0; i < curve.length; i += 3) {
      const [x, y, z] = curve.slice(i, i + 3);
      assert.ok(Math.hypot(x - Math.cos(z), y - Math.sin(z)) < 1e-3, `(${x}, ${y}, ${z})`);
    }
    // Hele 0 <= t <= 6 ligger i boksen.
    const heights = curve.filter((_, i) => i % 3 === 2);
    const [low, high] = [Math.min(...heights), Math.max(...heights)];
    assert.ok(low < 0.1 && high > 5.9, `kurven går bare fra z = ${low} til ${high}`);
    const rows = await engine("cas_rows");
    assert.equal(rows[1].rowSliders.length, 1, "Punkt(r) har en radglider");

    /** Pilen går fra A, som ligger på kurven, til A pluss den deriverte. Gir z til A. */
    const arrowFollows = async () => {
      const [x, y, z] = (await drawn("A")).point.pos;
      const [from, to] = await arrow("v");
      assert.ok(near(x, Math.cos(z)) && near(y, Math.sin(z)), `A (${x}, ${y}, ${z}) utenfor r`);
      assert.ok(near(from[0], x) && near(from[1], y) && near(from[2], z), `pilen fra ${from}`);
      const d = to.map((value, i) => value - from[i]);
      assert.ok(
        near(d[0], -Math.sin(z)) && near(d[1], Math.cos(z)) && near(d[2], 1),
        `pilen går ${d}`,
      );
      return z;
    };
    const before = await arrowFollows();

    const { id } = await object("A");
    const still = await drawnPoint(id);
    assert.ok(still.draggable, "A kan dras");
    await shot("kurve");
    await assertPainted(1);
    await assertPainted(3);
    const placed = await drawnPoint(id);

    await moveFromList(id, "PageUp");
    await until("A flyttet oppover kurven", async () => {
      return (await drawn("A")).point.pos[2] > before + 0.05;
    });
    await arrowFollows();
    await drawnPoint(id, placed);
    await shot("kurve-flyttet");
    await assertPainted(3);
  });

  it("gir en punktfunksjon tangentpil, og pilen følger punktet", async () => {
    await enter(1, "P(t) = (t, t^2, 1)");
    await enter(2, "u := Tangentvektor(P, 1)");
    assert.deepEqual(await arrow("u"), [
      [1, 1, 1],
      [2, 3, 1],
    ]);
    await enter(3, "B := Punkt(P)");
    await enter(4, "w := Tangentvektor(P, B)");

    // Kurven P er en parabel i planet z = 1, med utstrekning til begge sider.
    const curve = (await drawn("P")).lines.flat();
    const xs = curve.filter((_, i) => i % 3 === 0);
    assert.ok(Math.min(...xs) < -2 && Math.max(...xs) > 2, `P går bare over x i ${xs.length} tall`);
    for (let i = 0; i < curve.length; i += 3) {
      const [x, y, z] = curve.slice(i, i + 3);
      // Endene klippes mot boksen mellom to utregnede punkter, derfor slingringsmonnet.
      assert.ok(Math.abs(y - x * x) < 0.01 && near(z, 1), `(${x}, ${y}, ${z}) utenfor P`);
    }
    /** `w` går fra B, som ligger på kurven, til B pluss den deriverte. */
    const arrowFollows = async () => {
      const [x, y, z] = (await drawn("B")).point.pos;
      const [from, to] = await arrow("w");
      assert.ok(near(y, x * x) && near(z, 1), `B (${x}, ${y}, ${z}) utenfor P`);
      assert.ok(near(from[0], x) && near(from[1], y) && near(from[2], z), `pilen fra ${from}`);
      assert.ok(near(to[0], x + 1) && near(to[1], y + 2 * x) && near(to[2], 1), `pilen til ${to}`);
    };
    await arrowFollows();

    const [start] = (await drawn("B")).point.pos;
    const { id } = await object("B");
    await drawnPoint(id);
    await assertPainted(1);
    // `u` ligger oppå `w` så lenge B står i t = 1, så den skjules mens `w` sjekkes.
    await setShown(2, false);
    await assertPainted(4);
    const still = await drawnPoint(id);

    await moveFromList(id, "ArrowRight");
    await until("B flyttet langs kurven", async () => {
      return (await drawn("B")).point.pos[0] > start + 0.02;
    });
    await arrowFollows();
    await drawnPoint(id, still);
    await assertPainted(4);
    // Pilen med fast parameter står.
    await setShown(2, true);
    assert.deepEqual(await arrow("u"), [
      [1, 1, 1],
      [2, 3, 1],
    ]);
    await shot("punktfunksjon");
  });
});
