import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { after, before, describe, it } from "node:test";
import { assertWebviewVisible, casFocus, casSet, casValue, startApp, SHOTS } from "./app.mjs";
import { contentIn, decodePng } from "./png.mjs";

let app;
let b;

/** Vent på en tilstand (ikke på tid) til den er sann. */
const until = (what, check, timeout = 30_000) =>
  b.waitUntil(check, { timeout, timeoutMsg: `ventet på: ${what}`, interval: 100 });
const tab = (name) => b.$(`//*[@role="tab"][normalize-space()="${name}"]`);
/** Svaret i en CAS-rad. Det vises som MathML (brøk), så teksten er tallene uten skilletegn: «712». */
const answer = (row) =>
  b.execute(
    (n) =>
      (
        document.querySelectorAll(".cas-row")[n - 1]?.querySelector("output")?.textContent ?? ""
      ).replace(/\s/g, ""),
    row,
  );

describe("den ekte Tauri-appen (WKWebView)", () => {
  before(
    async () => {
      app = await startApp();
      b = app.browser;
    },
    { timeout: 120_000 },
  );
  after(() => app?.stop());

  it("laster den innebygde UI-en med Tauri-IPC, ikke devUrl", async () => {
    const info = await b.execute(() => ({
      url: location.href,
      ipc: typeof window.__TAURI_INTERNALS__?.invoke,
      agent: navigator.userAgent,
      stored: localStorage.length,
    }));
    assert.equal(info.stored, 0, "webviewens lagring er ikke isolert fra dev-kjøringer");
    assert.equal(info.ipc, "function", "Tauri-IPC finnes ikke");
    assert.ok(!info.url.includes("localhost:1420"), `lastet devUrl: ${info.url}`);
    assert.match(info.agent, process.platform === "win32" ? /Edg\// : /AppleWebKit/);
  });

  // E103 (sett i Windows-appen): inntastingen har fokus ved oppstart, så et siffer eleven skriver
  // før de klikker, havner i CAS-feltet og velger ikke et verktøy.
  it("har fokus i CAS-inntastingen ved oppstart", async () => {
    await until("fokus i CAS-feltet", () =>
      b.execute(() => {
        const field = document.querySelector("#cas-ny");
        return (
          !!field && (field === document.activeElement || field.contains(document.activeElement))
        );
      }),
    );
    await b.keys("4");
    await until("4 i CAS-feltet", async () => (await casValue(b, 1)) === "4");
    const chosen = await b.execute(() =>
      [...document.querySelectorAll('[role="toolbar"] [aria-pressed="true"]')].map((e) =>
        (e.getAttribute("aria-label") || e.textContent || "").trim(),
      ),
    );
    assert.ok(!chosen.some((name) => /^Punkt\b/.test(name)), `4 valgte Punkt: ${chosen}`);
    await b.keys("Backspace");
    await until("tomt felt", async () => (await casValue(b, 1)) === "");
  });

  // Ekte tastetrykk i mattefeltet: «/» lager en brøk, mellomrom går ut av den (B15).
  it("skriver en CAS-rad og får svaret", async () => {
    await casFocus(b, 1);
    await b.keys("1/3 + 1/4");
    await until("teksten 1/3 + 1/4", async () =>
      /^1\/3\s*\+\s*1\/4$/.test((await casValue(b, 1)) ?? ""),
    );
    await b.keys("Enter");
    await until("svaret 7/12", async () => /7.?12/.test(await answer(1)));
  });

  // WebDriver sender tegnene, ikke fysiske taster: norsk tastatur og `^` som død tast må prøves
  // for hånd. Dette sjekker at tegnene gir det samme i WKWebView som i nettleseren.
  it("' gir derivert og ^ gir eksponent i mattefeltet", async () => {
    await casFocus(b, 2);
    await b.keys("f'(x)+x^2");
    const latex = await b.execute(() => document.activeElement.value);
    assert.match(latex, /^f\^\{\\prime\}\(x\)\+x\^\{?2\}?$/);
    await b.execute(() => document.activeElement.setText(""));
  });

  // K-mellomrom (D342): WKWebView regner bredden av en rot for bred når et svar står i
  // `inline-block`-deler, så delen før neste `=` fikk luft etter seg («x␣␣= √a»).
  it("delene i et brutt svar er like brede som formelen (ingen luft foran neste =)", async () => {
    const gaps = [];
    for (const [row, text] of [
      [2, "Løs(x^2 = a; x)"],
      [3, "Løs((x^2 - 2)(x - 1) = 0; x)"],
    ]) {
      await casSet(b, row, text);
      await b.keys("Enter");
      await until(`svaret i rad ${row}`, () =>
        b.execute(
          (n) =>
            document.querySelectorAll(".cas-row")[n - 1].querySelectorAll(".math-part msqrt")
              .length >= 2,
          row,
        ),
      );
      gaps.push(
        ...(await b.execute(
          (n) =>
            [...document.querySelectorAll(".cas-row")[n - 1].querySelectorAll(".math-part")].map(
              (part) =>
                Math.round(
                  part.getBoundingClientRect().right -
                    part.querySelector("math").getBoundingClientRect().right,
                ),
            ),
          row,
        )),
      );
    }
    assert.ok(gaps.length >= 6, `for få deler: ${gaps.join(", ")}`);
    assert.ok(
      gaps.every((g) => Math.abs(g) <= 1),
      `luft etter delene (px): ${gaps.join(", ")}`,
    );
  });

  // Pyodide ligger under pyodide/<nøkkel>/ (scripts/fetch-pyodide.mjs); appen må laste kjernen og
  // pakkene derfra i WKWebView og varme opp matplotlib.
  it("laster Pyodide fra pyodide/<nøkkel>/ og varmer opp matplotlib", async () => {
    await (await tab("Python")).click();
    await until(
      "Python klar med numpy og matplotlib, oppvarmet",
      () =>
        b.execute(() => {
          const panel = document.querySelector(".python-panel");
          const loaded = panel?.getAttribute("data-packages")?.split(",") ?? [];
          return (
            panel?.getAttribute("data-warmed") === "true" &&
            loaded.includes("numpy") &&
            loaded.includes("matplotlib")
          );
        }),
      120_000,
    );
    const dir = await b.execute(() =>
      document.querySelector(".python-panel")?.getAttribute("data-pyodide"),
    );
    assert.match(dir ?? "", /\/pyodide\/[0-9a-f]{16}\/$/, `Pyodide-adressen: ${dir}`);
    const lock = await b.execute(async (url) => {
      try {
        const r = await fetch(`${url}pyodide-lock.json`);
        return Object.keys((await r.json()).packages).length;
      } catch (error) {
        return String(error);
      }
    }, dir);
    assert.ok(typeof lock === "number" && lock > 0, `låsefila under nøkkelen: ${lock}`);
  });

  it("3D-lerretet (WebGL) har innhold i skjermbildet", async () => {
    await assertWebviewVisible(b);
    await (await tab("3D")).click();
    await (await b.$(".space[data-quality]")).waitForExist();
    // 3D-flaten har sin egen CAS-logg (to flater), så raden er den første der.
    await casFocus(b, 1);
    await b.keys("z = x^2 + y^2");
    await b.keys("Enter");
    await until("ett nett tegnet i full oppløsning", () =>
      b.execute(() => {
        const space = document.querySelector(".space");
        return space?.dataset.quality === "fine" && space.dataset.meshes === "1";
      }),
    );

    // Lerretet har en ekte WebGL-kontekst (getContext gir den eksisterende, ikke en ny).
    const gl = await b.execute(() => {
      const canvas = document.querySelector(".space canvas");
      const context = canvas.getContext("webgl2") ?? canvas.getContext("webgl");
      return context ? String(context.getParameter(context.VERSION)) : null;
    });
    assert.ok(gl, "lerretet har ingen WebGL-kontekst");
    console.log(`WebGL: ${gl}`);

    // Skjermbildet av hele vinduet, og utsnittet der lerretet står.
    const full = Buffer.from(await b.takeScreenshot(), "base64");
    mkdirSync(SHOTS, { recursive: true });
    const file = path.join(SHOTS, "3d.png");
    writeFileSync(file, full);
    const rect = await b.execute(() => {
      const r = document.querySelector(".space canvas").getBoundingClientRect();
      return { x: r.x, y: r.y, w: r.width, h: r.height, wide: innerWidth };
    });
    const png = decodePng(full);
    const scale = png.width / rect.wide;
    const content = contentIn(png, {
      x: Math.round(rect.x * scale),
      y: Math.round(rect.y * scale),
      w: Math.round(rect.w * scale),
      h: Math.round(rect.h * scale),
    });
    console.log(
      `skjermbilde ${file}: ${png.width}x${png.height}, lerret ${JSON.stringify(content)}`,
    );
    // Et tomt eller svart lerret er én flat farge; en tegnet flate gir mange farger og en merkbar andel.
    assert.ok(content.colors > 20, `lerretet har ${content.colors} farger`);
    assert.ok(
      content.share > 0.01,
      `bare ${(content.share * 100).toFixed(2)} % av lerretet avviker fra bakgrunnen`,
    );
  });

  it("viser «Om Setika» med NOTICE fra Arkiv, og skallet åpner bare lenkene i NOTICE og skjemaet", async () => {
    const notice = readFileSync(new URL("../../NOTICE", import.meta.url), "utf8");
    await (await b.$("button.filknapp")).click();
    await (await b.$('//*[@role="menuitem"][contains(normalize-space(), "Om Setika")]')).click();
    const box = await b.$('//dialog[@open][.//h2[normalize-space()="Om Setika"]]');
    await box.waitForDisplayed();
    const text = await box.getText();
    for (const line of notice.split("\n").filter((l) => l.trim())) {
      assert.ok(text.includes(line.trim()), `mangler «${line}»`);
    }
    const repo = "https://github.com/atseland/Setika";
    assert.ok(await (await box.$(`a[href="${repo}"]`)).isExisting(), "lenken til repoet");
    // Lenken klikkes ikke (den ville åpnet nettleseren); en annen adresse avvises av skallet.
    const refused = await b.execute(() =>
      window.__TAURI_INTERNALS__.invoke("open_link", { url: "https://example.com" }).then(
        () => "åpnet",
        (e) => e?.code ?? String(e),
      ),
    );
    assert.equal(refused, "app.badLink");
    // Fokus står på lukkeknappen, ikke på lenken i NOTICE: Enter skal ikke åpne nettleseren (E129).
    // WebDriver-tastene er syntetiske (`isTrusted` false), og i WebView2 gir en syntetisk Esc ingen
    // `cancel` på dialogen; ekte Esc gjør det (kjoring/2026-12-18/spor/windows-esc.md). Fra lukkeknappen tar
    // Dialog tasten selv.
    assert.equal(
      await b.execute(() => document.activeElement?.getAttribute("aria-label")),
      "Lukk Om Setika",
    );
    await b.keys("Escape");
    await box.waitForDisplayed({ reverse: true });
  });
});
