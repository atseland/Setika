// Skjermbilder av hovedflatene i den ekte appen (WKWebView), lyst tema, standard vindusstørrelse.
// Miljøvariabler (standard uendret):
//   UI_REVIEW_THEME=dark|light   temaet (lyst som standard)
//   UI_REVIEW_SIZE=BxH           vindusstørrelsen, f.eks. 1440x900 (loggføres med faktisk størrelse)
//   UI_REVIEW_DESKTOP=1          Windows: ta også hele skrivebordet (`<navn>-skjerm.png`, windows/skjerm.ps1)
//   UI_REVIEW_SET=extra          et ekstra sett (dialoger, sannsynlighet, Python, fokus, feil, glidere)
//                                i stedet for standardsettet
// Brukes til UI-review fra bilder (orkestratorens UI-runder). Ikke en test: kjøres gjennom køen med
//   pnpm -C ui skjermbilder:app [mappe]
// Standardmappe: ui/e2e-app/skjermbilder/ui-review/. Samme eksempelinnhold hver gang, så rundene
// kan sammenlignes.
import { execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { cropToPng, decodePng } from "./png.mjs";
import { assertWebviewVisible, casSet, MOD, startApp, SHOTS } from "./app.mjs";

const dir = path.resolve(process.argv[2] ?? path.join(SHOTS, "ui-review"));
mkdirSync(dir, { recursive: true });

const app = await startApp();
const b = app.browser;
const until = (what, check, timeout = 30_000) =>
  b.waitUntil(check, { timeout, timeoutMsg: `ventet på: ${what}`, interval: 100 });
// Laster siden på nytt etter at skriptet har returnert: WebView2 (Windows) svarer ikke på et skript som laster siden selv.
const reload = () => b.execute(() => void setTimeout(() => location.reload(), 500));
const tab = (name) =>
  b.$(
    `//*[@role="tablist"][@aria-label="Arbeidsområde"]//*[@role="tab"][normalize-space()="${name}"]`,
  );
const savedRows = () =>
  b.execute(() => document.querySelectorAll('[aria-label^="CAS-inntasting for rad "]').length - 1);

async function type(text) {
  const row = (await savedRows()) + 1;
  await casSet(b, row, text);
  await b.keys("Enter");
  await until(`rad ${row} «${text}» lagret`, async () => (await savedRows()) >= row);
}

async function settle() {
  await b.execute(() => document.activeElement?.blur?.());
  // To animasjonsrammer og litt tid til grafikken (3D finjusterer etter en stund).
  await b.execute(
    () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))),
  );
  await b.pause(600);
}

async function shot(name) {
  const file = path.join(dir, `${name}.png`);
  let png = Buffer.from(await b.takeScreenshot(), "base64");
  // Skjermbildet er av hele vinduet (ytre størrelse); beskjær til nettsiden (innerWidth x innerHeight).
  const [w, h] = await b.execute(() => [window.innerWidth, window.innerHeight]);
  const decoded = decodePng(png);
  if (decoded.width !== w || decoded.height !== h) png = cropToPng(decoded, { x: 0, y: 0, w, h });
  writeFileSync(file, png);
  console.log(`skjermbilde: ${file}`);
  if (process.env.UI_REVIEW_DESKTOP) {
    const script = path.join(path.dirname(fileURLToPath(import.meta.url)), "windows", "skjerm.ps1");
    const out = path.join(dir, `${name}-skjerm.png`);
    execFileSync("powershell", ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", script, out]);
  }
}

const failed = [];
/** Kjør ett steg; en feil i ett steg stopper ikke de andre bildene. */
async function step(name, fn) {
  try {
    await fn();
  } catch (error) {
    failed.push(name);
    console.error(`steg ${name} feilet: ${error.message}`);
  }
}

/** Vindusstørrelsen fra UI_REVIEW_SIZE: først WebDriver, så Tauri-vinduet selv. */
async function resize(spec) {
  const [width, height] = spec.split("x").map(Number);
  const inner = () => b.execute(() => [window.innerWidth, window.innerHeight]);
  const ok = async () => {
    const [w, h] = await inner();
    return Math.abs(w - width) <= 2 && Math.abs(h - height) <= 2;
  };
  try {
    await b.setWindowSize(width, height);
  } catch (error) {
    console.log(`setWindowSize virker ikke: ${error.message}`);
  }
  await b.pause(500);
  // setWindowSize gjelder ytre størrelse (med tittellinje); legg til det som mangler i innerflaten.
  const [iw, ih] = await inner();
  console.log(`etter setWindowSize: ${iw}x${ih}`);
  if (!(await ok())) {
    await b.setWindowSize(width + (width - iw), height + (height - ih));
    await b.pause(500);
  }
  if (!(await ok())) {
    try {
      await b.execute(
        (w, h) =>
          window.__TAURI_INTERNALS__.invoke("plugin:window|set_size", {
            label: window.__TAURI_INTERNALS__.metadata?.currentWindow?.label ?? "main",
            value: { Logical: { width: w, height: h } },
          }),
        width,
        height,
      );
    } catch (error) {
      console.log(`Tauri-vinduet kan ikke endres: ${String(error.message).split("\n")[0]}`);
    }
    await b.pause(800);
  }
  const [w, h] = await inner();
  console.log(
    `vindusstørrelse: ønsket ${width}x${height}, faktisk innerWidth x innerHeight ${w}x${h}`,
  );
  if (!(await ok())) console.error("vindusstørrelsen ble ikke som ønsket");
}

/** Klikk i et felt, bytt innholdet og forlat feltet (commit på change). */
async function fill(selector, text) {
  const el = await b.$(selector);
  await el.click();
  await b.keys([MOD, "a"]);
  await b.keys(text);
  await b.keys("Tab");
  await b.pause(300);
}
const clickX = async (xpath) => {
  const el = await b.$(xpath);
  await el.waitForDisplayed({ timeout: 10_000 });
  await el.click();
};
const slug = (name) =>
  name
    .toLowerCase()
    .replace(/æ/g, "ae")
    .replace(/ø/g, "o")
    .replace(/å/g, "a")
    .replace(/[^a-z0-9]+/g, "-");
const press = async (key) => {
  await b.keys(key);
  await b.pause(150);
};
/**
 * WebDriver-tastene i Tauri flytter fokus, men gir ikke `:focus-visible` (ikke ekte tastaturinput).
 * Da kopieres appens egne `:focus-visible`-regler til `:focus`, så ringen vises slik appen tegner
 * den. Gir true når kopien var nødvendig.
 */
const mirrorFocusVisible = () =>
  b.execute(() => {
    if (document.querySelector(":focus-visible")) return false;
    // Vinduet har ikke fokus under skjermbildet, så :focus slår ikke inn; merk elementet selv.
    document.activeElement?.setAttribute("data-ui-review-focused", "");
    const rules = [];
    const walk = (list) => {
      for (const rule of list) {
        if (rule.selectorText?.includes(":focus-visible"))
          rules.push(rule.cssText.replaceAll(":focus-visible", "[data-ui-review-focused]"));
        else if (rule.cssRules && !rule.selectorText) walk(rule.cssRules);
      }
    };
    for (const sheet of document.styleSheets) walk(sheet.cssRules);
    const style = document.createElement("style");
    style.dataset.uiReviewFocus = "";
    style.textContent = rules.join("\n");
    document.head.append(style);
    return true;
  });
const unmirror = () =>
  b.execute(() => {
    document.querySelectorAll("[data-ui-review-focus]").forEach((e) => e.remove());
    document
      .querySelectorAll("[data-ui-review-focused]")
      .forEach((e) => e.removeAttribute("data-ui-review-focused"));
  });
const describeFocus = () =>
  b.execute(() => {
    const e = document.activeElement;
    return `${e?.tagName} role=${e?.getAttribute("role")} «${(e?.getAttribute("aria-label") || e?.textContent || "").trim().slice(0, 30)}» visible=${e?.matches(":focus-visible")}`;
  });

const CAS_ROWS = [
  "f(x) = x^2 - 2",
  "g(x) = sin(x)",
  "h(x) := x^3 - 3x",
  "Derivert(h)",
  "Løs(h(x) = 0)",
  "A = (1, 2)",
];

/** Det ekstra settet: dialoger, sannsynlighet, Python, tastaturfokus, feil og glidere. */
async function extraSet(names, casTab) {
  const find = (re) => names.find((n) => re.test(n));
  const tabByName = async (name) => {
    await (await tab(name)).click();
    await b.pause(500);
  };
  const closeDialog = async () => {
    await b.keys("Escape");
    await b.pause(400);
  };
  const dialogOpen = () =>
    until(
      "dialogen er åpen",
      () => b.execute(() => !!document.querySelector("dialog[open]")),
      10_000,
    );

  for (const text of CAS_ROWS) await type(text);
  await settle();

  await step("20-innstillinger", async () => {
    await clickX('//button[@aria-label="Meny"]');
    await until("menyen", () => b.execute(() => !!document.querySelector('[role="menu"]')), 10_000);
    await b.pause(300);
    await clickX('//*[@role="menuitem"][contains(., "Innstillinger")]');
    await dialogOpen();
    await b.pause(500);
    await shot("20-innstillinger");
    const tabs = await b.execute(() =>
      [...document.querySelectorAll('dialog[open] [role="tab"]')].map((t) => t.textContent.trim()),
    );
    console.log(`faner i innstillinger: ${tabs.join(", ")}`);
    for (const [i, name] of tabs.entries()) {
      if (i === 0) continue;
      await step(`20-${name}`, async () => {
        await clickX(`//dialog[@open]//*[@role="tab"][normalize-space()="${name}"]`);
        await b.pause(500);
        await shot(`20${"bcdefgh"[i - 1]}-innstillinger-${slug(name)}`);
      });
    }
    await closeDialog();
  });

  await step("21-egenskaper", async () => {
    await closeDialog();
    await clickX('//button[@aria-label="Egenskaper for rad 1"]');
    await dialogOpen();
    await b.pause(500);
    await shot("21-egenskaper");
    await closeDialog();
  });

  await step("22-alle-verktoy", async () => {
    await tabByName(casTab);
    await clickX('//button[@data-key="all"]');
    await b.pause(600);
    await shot("22-alle-verktoy");
    await b.keys("Escape");
    await b.pause(300);
    // Lukk om den fortsatt står åpen.
    if (
      await b.execute(
        () => document.querySelector('button[data-key="all"][aria-expanded="true"]') !== null,
      )
    )
      await clickX('//button[@data-key="all"]');
  });

  await step("23-eksport", async () => {
    await tabByName(casTab);
    const file = path.join(dir, "eksport-test.pdf");
    await clickX('//button[normalize-space()="Forhåndsvis PDF"]');
    await b.pause(1500);
    await shot("23-eksport");
    await b.execute((f) => window.__TAURI_INTERNALS__.invoke("e2e_next_path", { path: f }), file);
    await clickX('//button[normalize-space()="Eksporter PDF …"]');
    await b.pause(2500);
    await shot("23b-eksport-ferdig");
    await clickX('//button[normalize-space()="Arbeid"]');
    await b.pause(300);
  });

  const prob = find(/Sannsynlighet/);
  const probMode = (i) => clickX(`(//*[@role="group"][@aria-label="Intervall"]//button)[${i}]`);
  // selectByVisibleText virker ikke på en <select> i WKWebView: sett valget og send «change» selv.
  const chooseDistribution = (label) =>
    b.execute((/** @type {string} */ wanted) => {
      const select = document.querySelector("#probability-distribution");
      const option = [...select.options].find((o) => o.textContent.trim() === wanted);
      if (!option) throw new Error(`fant ikke fordelingen «${wanted}»`);
      select.value = option.value;
      select.dispatchEvent(new Event("change", { bubbles: true }));
    }, label);
  await step("24-sannsynlighet-to-grenser", async () => {
    await tabByName(prob);
    await probMode(2);
    await settle();
    await shot("24-sannsynlighet-to-grenser");
  });
  await step("25-sannsynlighet-eksakt", async () => {
    await tabByName(prob);
    await chooseDistribution("Binomisk fordeling");
    await b.pause(300);
    await fill("#probability-n", "4");
    await fill("#probability-p", "0.5");
    await probMode(1);
    await fill("#probability-bound-b", "1");
    await settle();
    await shot("25-sannsynlighet-eksakt");
    const text = await b.execute(() => document.querySelector(".probability-value")?.textContent);
    console.log(`25: ${text}`);
  });
  await step("26-sannsynlighet-normal", async () => {
    await tabByName(prob);
    await chooseDistribution("Normalfordeling");
    await b.pause(300);
    const chosen = await b.execute(
      () => document.querySelector("#probability-distribution")?.selectedOptions[0]?.textContent,
    );
    if (chosen !== "Normalfordeling") throw new Error(`fordelingen er «${chosen}», ikke normal`);
    await settle();
    await shot("26-sannsynlighet-normal");
  });
  await step("27-hypotesetest", async () => {
    await tabByName(prob);
    await clickX(
      '//*[@role="group"][@aria-label="Deler av sannsynlighetspanelet"]//button[contains(., "Hypotesetest")]',
    );
    await settle();
    await shot("27-hypotesetest");
  });

  await step("28-python", async () => {
    await tabByName(find(/Python/));
    await until(
      "Python klar",
      () => b.execute(() => !!document.querySelector('.python-panel[data-phase="ready"]')),
      120_000,
    );
    const code = `import matplotlib.pyplot as plt

navn = input("Hva heter du? ")
print("Hei,", navn)
plt.plot([1, 2, 3], [1, 4, 9], label="x^2")
plt.title("Hei " + navn)
plt.legend()
plt.show()
`;
    await (await b.$(".cm-content")).click();
    await b.keys([MOD, "a"]);
    await b.keys("Delete");
    await b.execute((text) => {
      const data = new DataTransfer();
      data.setData("text/plain", text);
      document
        .querySelector(".cm-content")
        .dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true }));
    }, code);
    await b.pause(500);
    await clickX('//button[normalize-space()="Kjør main.py"]');
    await (await b.$(".python-answer-form input")).waitForDisplayed({ timeout: 120_000 });
    await settle();
    await shot("28-python-venter");
    await (await b.$(".python-answer-form input")).click();
    await b.keys("Ola");
    await b.keys("Enter");
    await until(
      "programmet er ferdig",
      () =>
        b.execute(
          () =>
            !document.querySelector(".python-answer-form") &&
            !!document.querySelector(
              ".python-end, .python-figure, .python-console canvas, .python-console img, .python-console svg:not(.ik)",
            ),
        ),
      120_000,
    );
    await b.pause(2500);
    await settle();
    await shot("28b-python-ferdig");
  });

  await step("29-fokus-toppfelt", async () => {
    await reload();
    await b.pause(1500);
    await (await tab(casTab)).waitForDisplayed({ timeout: 60_000 });
    await tabByName(casTab);
    await (await b.$('[data-cas-row="1"]')).waitForDisplayed({ timeout: 60_000 });
    await b.execute(() => document.activeElement?.blur?.());
    let on = false;
    for (let i = 0; i < 25 && !on; i++) {
      await press("Tab");
      on = await b.execute(() => {
        const e = document.activeElement;
        return e?.getAttribute("role") === "tab" && !!e.closest('[aria-label="Arbeidsområde"]');
      });
    }
    console.log(`29: fokus ${await describeFocus()}`);
    if (!on) throw new Error("fant ikke en arbeidsområdefane med Tab");
    if (await mirrorFocusVisible())
      console.log("29: :focus-visible gjenskapt via attributt (WebDriver-taster)");
    await b.pause(300);
    await shot("29-fokus-toppfelt");
    await unmirror();
  });
  await step("29b-fokus-verktoy", async () => {
    await b.execute(() => document.querySelector(".verktoykolonne button, [data-key] ")?.focus());
    await press("Tab");
    await press(["Shift", "Tab"]);
    const info = await describeFocus();
    console.log(`29b: fokus ${info}`);
    const inColumn = await b.execute(
      () => !!document.activeElement?.closest(".verktoykolonne, [class*=verktoy]"),
    );
    if (!inColumn) throw new Error(`fokus ikke i verktøykolonnen: ${info}`);
    await mirrorFocusVisible();
    await b.pause(300);
    await shot("29b-fokus-verktoy");
    await unmirror();
  });

  await step("30-cas-feil", async () => {
    await tabByName(casTab);
    const row = (await savedRows()) + 1;
    await casSet(b, row, "Løs(x^2 = ");
    await b.keys("Enter");
    await b.pause(600);
    await settle();
    await shot("30-cas-feil");
  });

  await step("31-cas-glidere", async () => {
    await tabByName(casTab);
    await type("p(x) = a x^2 + b");
    await clickX('//button[contains(., "Lag glidere")]');
    await b.pause(1000);
    await settle();
    await shot("31-cas-glidere");
  });
}

try {
  await (await b.$('[data-cas-row="1"]')).waitForDisplayed({ timeout: 60_000 });
  await assertWebviewVisible(b);
  // Lyst tema er hovedtemaet (mørkt er sekundært); appen følger ellers systemet.
  const scheme = process.env.UI_REVIEW_THEME ?? "light";
  await b.execute((t) => localStorage.setItem("skolecas.theme", t), scheme);
  await reload();
  await b.pause(1500);
  await (await b.$('[data-cas-row="1"]')).waitForDisplayed({ timeout: 60_000 });
  await until("temaet", () =>
    b.execute((t) => document.documentElement.dataset.theme === t, scheme),
  );
  if (process.env.UI_REVIEW_SIZE) {
    await resize(process.env.UI_REVIEW_SIZE);
    await b.pause(500);
  }
  const names = (
    await b.execute(() =>
      [
        ...document.querySelectorAll('[role="tablist"][aria-label="Arbeidsområde"] [role="tab"]'),
      ].map((t) => t.textContent.trim()),
    )
  ).filter(Boolean);
  console.log(`faner: ${names.join(", ")}`);
  console.log(
    `skjerm: ${await b.execute(() => `devicePixelRatio ${window.devicePixelRatio}, innerWidth x innerHeight ${innerWidth}x${innerHeight}, screen ${screen.width}x${screen.height}`)}`,
  );
  const casTab = names[0];

  const extra = process.env.UI_REVIEW_SET === "extra";
  if (!extra) {
    await step("cas-tom", async () => {
      await settle();
      await shot("01-cas-tom");
    });

    await step("cas", async () => {
      for (const text of [
        "f(x) = x^2 - 2",
        "g(x) = sin(x)",
        "h(x) := x^3 - 3x",
        "Derivert(h)",
        "Løs(h(x) = 0)",
        "A = (1, 2)",
      ])
        await type(text);
      await settle();
      await shot("02-cas");
    });

    await step("cas-aktiv", async () => {
      await (await b.$('[data-cas-row="7"]')).click();
      await b.pause(400);
      await shot("03-cas-skriver");
    });

    for (const [i, name] of names.entries()) {
      if (name === casTab) continue;
      await step(name, async () => {
        await (await tab(name)).click();
        await b.pause(500);
        if (name === "3D") {
          await type("f(x, y) = (x^2 - y^2) / 8 - 2");
          await type("M = (-2, 2, 2)");
          await type("k = Kule(M, 1.5)");
          await b.pause(1500);
        }
        if (name === "Regneark") {
          const cells = [
            ["A1", "x"],
            ["B1", "y"],
            ["A2", "1"],
            ["B2", "3"],
            ["A3", "2"],
            ["B3", "5"],
            ["A4", "3"],
            ["B4", "8"],
            ["A5", "=Sum(B2:B4)"],
          ];
          for (const [cell, text] of cells) {
            await (await b.$(`[data-cell="${cell}"]`)).click();
            await b.keys(text);
            await b.keys("Enter");
          }
        }
        if (name === "Kalkulator") {
          for (const text of ["1/3 + 1/4", "sin(30°)", "2^10"]) {
            await (await b.$("#kalk-inn")).click();
            await b.pause(200);
            await b.keys(text);
            await b.keys("Enter");
            await b.pause(400);
          }
        }
        await settle();
        await shot(`${String(i + 10).padStart(2, "0")}-${slug(name)}`);
      });
    }
  } else await extraSet(names, casTab);
  console.log(failed.length ? `steg som feilet: ${failed.join(", ")}` : "alle steg gikk bra");
} finally {
  await app.stop();
}
