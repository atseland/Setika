// Skjermbilder av hovedflatene i den ekte appen (WKWebView), lyst tema, standard vindusstørrelse.
// Miljøvariabler (standard uendret):
//   UI_REVIEW_THEME=dark|light   temaet (lyst som standard)
//   UI_REVIEW_SIZE=BxH           vindusstørrelsen, f.eks. 1440x900 (loggføres med faktisk størrelse)
//   UI_REVIEW_DESKTOP=1          Windows: ta også hele skrivebordet (`<navn>-skjerm.png`, windows/skjerm.ps1)
//   UI_REVIEW_SET=extra          et ekstra sett (dialoger, sannsynlighet, Python, fokus, feil, glidere)
//                                i stedet for standardsettet
//   UI_REVIEW_SET=verktoy        verktøylinja i fire bredder og menyene Algebra, Kalkulus, Graf,
//                                Figur og Vektor
//   UI_REVIEW_SET=svarform       CAS-rader med svarformknappen i alle former (D337)
//   UI_REVIEW_SET=radmeny        radmenyen i CAS, «Flere», Innstillinger for et kjeglesnitt (D344)
//   UI_REVIEW_SET=besvarelse     besvarelsen (D341): tom, CAS med figur, tekstsvar i tre tilstander,
//                                regneark med diagram og Python
//   UI_REVIEW_SET=klikk          klikk på svar (D342): ramme under pekeren, Alt+↑ og →, verdien satt
//                                inn, formel i et tekstsvar, et svar med «gjelder når», Lineær matematikk
//   UI_REVIEW_SET=eksamen        startdialogen for eksamensmodus med kandidatnummer og profil, og
//                                banneret etter start (KR1, KR10)
//   UI_REVIEW_SET=hjelp          brukerhjelpen: innholdslista, panelet med veiledningen ved siden
//                                av CAS, kommandooppslaget for Løs, Nullpunkt med oppsettlinjen, veiledningen om
//                                ulikheter, og panelet og
//                                arbeidsflaten i et vindu 700 px bredt
//   UI_REVIEW_SET=deloppgave     bokstavlista «Start deloppgave» åpen i CAS (D347)
//   UI_REVIEW_SET=regresjon      regresjonen i tre steg (D338): tabellen med sju punkter (T37),
//                                modellvalget åpent med grå modeller, steg 3 og etter «Velg denne modellen»
//   UI_REVIEW_SET=regneark       regnearket (D339): verktøylinja, galleriet åpent med grå typer, et
//                                diagram med tittel og akse under redigering, desimalknappene brukt
//   UI_REVIEW_SET=statistikk     statistikkdialogen i regnearket med to tallkolonner merket (D348), og
//                                regresjonsflaten etter «Regresjon …»
//   UI_REVIEW_SET=sannsynlighet  sannsynlighetspanelet (D340, D346): binomisk, hypergeometrisk,
//                                tabell, deloppgavebaren, bokstavlista, «Angre», hypotesetest og
//                                bildet i besvarelsen
//   UI_REVIEW_SET=python         Python-baren (D343): «Gjør til deloppgave», faner og «+», bokstavlista
//                                fra fanen, ⋯-menyen med «Slett programmet», «Angre» og ▶/■
// Brukes til UI-review fra bilder (orkestratorens UI-runder). Ikke en test: kjøres gjennom køen med
//   pnpm -C ui skjermbilder:app [mappe]
// Standardmappe: ui/e2e-app/skjermbilder/ui-review/. Samme eksempelinnhold hver gang, så rundene
// kan sammenlignes.
import { execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { cropToPng, decodePng } from "./png.mjs";
import {
  assertWebviewVisible,
  casFocus,
  casSet,
  MOD,
  resizeWindow,
  startApp,
  SHOTS,
} from "./app.mjs";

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
/** En motorkommando gjennom skallet, som grensesnittet sender den (se e2e-app/oppgaver.test.mjs). */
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
    args,
  );

/** Besvarelsen (D341): bildene sporet sammenligner med utkastene a5-besvarelse-*. */
/** Sannsynlighetspanelet (D340, D346), med bildet fra «Sett inn i besvarelsen» i besvarelsen. */
async function probabilitySet(names) {
  const prob = names.find((n) => /Sannsynlighet/.test(n));
  await (await tab(prob)).click();
  await b.pause(800);
  const region = '//*[contains(@class, "panel-probability")]';
  const choose = async (label) => {
    await b.execute(() => document.querySelector("#probability-distribution")?.click());
    await b.pause(200);
    await b.execute((/** @type {string} */ wanted) => {
      const item = [...document.querySelectorAll('[role="menu"] [role="menuitemradio"]')].find(
        (o) => o.textContent.replace("✓", "").trim() === wanted,
      );
      if (!item) throw new Error(`fant ikke fordelingen «${wanted}»`);
      item.click();
    }, label);
    await b.pause(500);
  };
  const letter = async (button, value) => {
    await clickX(`${region}//button[normalize-space()="${button}" or @aria-label="${button}"]`);
    await until("bokstavlista", () => b.execute(() => !!document.querySelector(".bokstavliste")));
    await clickX(`//*[contains(@class, "bokstavliste")]//*[@data-letter="${value}"]`);
    await b.pause(500);
  };
  const field = (key) => `${region}//input[@id="probability-${key}"]`;

  await step("70-binomisk", async () => {
    await settle();
    await shot("70-binomisk");
  });
  await step("71-hypergeometrisk", async () => {
    await choose("Hypergeometrisk fordeling");
    await settle();
    await shot("71-hypergeometrisk");
    await choose("Binomisk fordeling");
  });
  await step("72-tabell", async () => {
    await clickX(`${region}//button[normalize-space()="Tabell"]`);
    await settle();
    await shot("72-tabell");
    await clickX(`${region}//button[normalize-space()="Graf"]`);
  });
  await step("73-deloppgavebar", async () => {
    await letter("Gjør til deloppgave", "a");
    await letter("Ny deloppgave", "b");
    await fill("#probability-bound-b", "4");
    await settle();
    await shot("73-deloppgavebar");
  });
  await step("74-bokstavliste", async () => {
    await clickX(`${region}//*[@role="tab"][@data-letter="b"]`);
    await until("bokstavlista", () => b.execute(() => !!document.querySelector(".bokstavliste")));
    await b.pause(400);
    await shot("74-bokstavliste");
  });
  await step("75-angre", async () => {
    await clickX('//*[@role="menuitem"][contains(., "Slett deloppgaven")]');
    await b.pause(600);
    await shot("75-angre");
    await clickX('//button[contains(@class, "toast-action")][contains(., "Angre")]');
    await b.pause(600);
  });
  await step("76-hypotesetest", async () => {
    await clickX(`${region}//*[@role="tab"][normalize-space()="Hypotesetest"]`);
    await b.pause(400);
    await b.execute(() => {
      const select = /** @type {HTMLSelectElement} */ (document.querySelector("#probability-test"));
      select.value = "binomial";
      select.dispatchEvent(new Event("change", { bubbles: true }));
    });
    await b.pause(500);
    await fill(field("p0"), "0.3");
    await fill(field("successes"), "12");
    await fill(field("n"), "25");
    await clickX(`${region}//button[contains(., "Høyresidig (>)")]`);
    await settle();
    await shot("76-hypotesetest");
  });
  await step("77-besvarelse", async () => {
    await clickX(`${region}//button[normalize-space()="Sett inn i besvarelsen"]`);
    await b.pause(800);
    await clickX(`${region}//*[@role="tab"][normalize-space()="Fordelinger"]`);
    await b.pause(400);
    await clickX(`${region}//button[normalize-space()="Sett inn i besvarelsen"]`);
    await b.pause(800);
    await clickX('//button[normalize-space()="Besvarelse"]');
    await b.pause(1500);
    await shot("77-besvarelse");
    await clickX('//button[normalize-space()="Arbeid"]');
    await b.pause(500);
  });
}

async function answerSet(names, casTab) {
  const find = (re) => names.find((n) => re.test(n));
  const tabByName = async (name) => {
    await (await tab(name)).click();
    await b.pause(500);
  };
  const toSheet = async () => {
    await clickX('//button[normalize-space()="Besvarelse"]');
    await b.pause(1500);
  };
  const toWork = async () => {
    await clickX('//button[normalize-space()="Arbeid"]');
    await b.pause(500);
  };
  const newTask = async () => {
    await clickX('//button[@aria-label="Ny oppgave"]');
    await b.pause(800);
  };
  const scrollTo = async (selector) => {
    await b.execute((q) => document.querySelector(q)?.scrollIntoView({ block: "start" }), selector);
    await b.pause(400);
  };
  const mode = () =>
    b.execute(
      () => document.querySelector(".ta-box[data-mode]:not([data-mode=done])")?.dataset.mode,
    );

  await step("d341-tom", async () => {
    await toSheet();
    await shot("d341-tom");
    await toWork();
  });

  await step("d341-cas-figur", async () => {
    await tabByName(casTab);
    for (const text of ["a)", "f(x) := x^2 - 2x - 3", "Løs(f(x) = 0)", "b)", "Ekstremalpunkt(f)"])
      await type(text);
    await toSheet();
    await settle();
    await shot("d341-cas-figur");
    // a) og b) hver for seg, for utsnittet og aksetallene (G1).
    await scrollTo('.answer-section[data-letter="a"]');
    await shot("d341-a-etter");
    await scrollTo('.answer-section[data-letter="b"]');
    await shot("d341-b-etter");
  });

  await step("d341-tekstsvar", async () => {
    const field = await b.$('[role="textbox"][aria-label="Svar på a)"]');
    await field.click();
    await until("tekst", async () => (await mode()) === "text");
    await b.keys("Nullpunktene er ");
    await b.pause(300);
    await shot("d341-tekstsvar-tekst");
    await b.keys([MOD, "m"]);
    await until("formel", async () => (await mode()) === "math");
    await until("formelen har fokus", () =>
      b.execute(() => document.activeElement?.tagName === "MATH-FIELD"),
    );
    await b.keys("x=-1");
    await b.pause(400);
    await shot("d341-tekstsvar-formel");
    await b.keys(["Space", "Space"]);
    await b.keys("og ");
    await b.keys([MOD, "m"]);
    await until("formelen har fokus", () =>
      b.execute(() => document.activeElement?.tagName === "MATH-FIELD"),
    );
    await b.keys("x=3");
    // → på slutten går ut uten mellomrom, så punktumet står inntil formelen.
    await b.keys("ArrowRight");
    await b.keys(".");
    await b.keys("Escape");
    await b.pause(600);
    await settle();
    await shot("d341-tekstsvar-ferdig");
    await toWork();
  });

  await step("d341-regneark", async () => {
    await newTask();
    await engine("sheet_paste", {
      cell: "A1",
      text: "x\ty\n1\t=A2^2\n2\t=A3^2\n3\t=A4^2\n4\t=A5^2",
    });
    await engine("sheet_style", { range: "A1", property: "marker", value: "a" });
    await engine("sheet_chart", {
      range: "A1:B5",
      kind: "line",
      title: "Kvadrattall",
      x: "x",
      y: "y",
      showValues: false,
      frequency: false,
      valueNote: "",
    });
    await engine("answer_attachments", { sheet: true });
    await toSheet();
    await scrollTo(".answer-task:nth-of-type(2)");
    await settle();
    await shot("d341-regneark");
    await scrollTo(".answer-task:nth-of-type(2) .d-charts");
    await shot("d341-regneark-etter");
    await toWork();
  });

  await step("d341-python", async () => {
    await newTask();
    await tabByName(find(/Python/));
    await until(
      "Python klar",
      () => b.execute(() => !!document.querySelector('.python-panel[data-phase="ready"]')),
      120_000,
    );
    const code = `import matplotlib.pyplot as plt

xs = list(range(1, 6))
ys = [x**2 for x in xs]
for x, y in zip(xs, ys):
    print(x, y)
plt.plot(xs, ys)
plt.title("x^2")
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
    await clickX('//*[contains(@class,"python-head")]//button[@aria-label="Kjør"]');
    await until(
      "programmet er ferdig",
      () =>
        b.execute(
          () =>
            !!document.querySelector(
              ".python-end, .python-figure, .python-console canvas, .python-console img",
            ),
        ),
      120_000,
    );
    await b.pause(2500);
    await engine("answer_attachments", { python: true });
    await toSheet();
    await scrollTo(".answer-task:nth-of-type(3)");
    await settle();
    await shot("d341-python");
    await toWork();
  });
}

/** Regnearket (D339): bildene sporet sammenligner med utkastet a3-regneark.html. */
async function sheetSet() {
  const goTo = async (range) => {
    await clickX('//input[@aria-label="Celle eller område"]');
    await b.keys([MOD, "a"]);
    await b.keys(range);
    await b.keys("Enter");
    await b.pause(300);
  };
  const button = (name) =>
    `//*[@role="toolbar"]//button[@aria-label="${name}" or normalize-space()="${name}"]`;
  await step("80-verktoylinje", async () => {
    await engine("sheet_paste", {
      cell: "A1",
      text: "Transport\tAntall elever\nBuss\t12\nBil\t7\nSykkel\t5\nGange\t9",
    });
    await engine("sheet_paste", { cell: "A6", text: "Lengde\n1.6\n1234.5\n0.25" });
    await (await tab("Regneark")).click();
    await until("arket", () => b.execute(() => !!document.querySelector('[data-cell="A1"]')));
    await goTo("A1:B5");
    await settle();
    await shot("80-verktoylinje");
  });
  await step("81-galleri", async () => {
    await clickX(button("Diagram"));
    await until("kortene", () =>
      b.execute(() => document.querySelectorAll(".sheet-gallery-card").length === 6),
    );
    await b.pause(400);
    await shot("81-galleri");
  });
  await step("82-diagram-redigering", async () => {
    await clickX('//*[contains(@class,"sheet-gallery-card")][@data-kind="column"]');
    await until("diagrammet", () => b.execute(() => !!document.querySelector(".sheet-chart")));
    await clickX('//*[contains(@class,"sheet-chart")]//input[@aria-label="Tittel"]');
    await b.keys("Transport til skolen");
    await b.pause(400);
    await shot("82-diagram-redigering");
    await b.keys("Enter");
    await b.pause(300);
    await clickX('//*[contains(@class,"sheet-chart")]//button[@aria-label="Diagramvalg"]');
    await b.pause(400);
    await shot("83-diagrammeny");
    await press("Escape");
  });
  await step("84-desimaler", async () => {
    await goTo("A7:A9");
    await clickX(button("Flere desimaler"));
    await b.pause(300);
    await clickX(button("Tusenskille"));
    await b.pause(300);
    await goTo("F8");
    await settle();
    await shot("84-desimaler");
  });
}

/** Statistikkdialogen med to tallkolonner merket (D348), og regresjonsflaten den åpner. */
async function statsSet() {
  const goTo = async (range) => {
    await clickX('//input[@aria-label="Celle eller område"]');
    await b.keys([MOD, "a"]);
    await b.keys(range);
    await b.keys("Enter");
    await b.pause(300);
  };
  const dialog = "//dialog";
  await step("90-statistikk", async () => {
    await engine("sheet_paste", {
      cell: "A1",
      text: "1\t2.1\n2\t3.9\n3\t6.2\n4\t7.8\n5\t10.1\n6\t12.2",
    });
    await (await tab("Regneark")).click();
    await until("arket", () => b.execute(() => !!document.querySelector('[data-cell="A1"]')));
    await goTo("A1:B6");
    await clickX(
      '//*[@role="toolbar"]//button[@aria-label="Statistikk" or normalize-space()="Statistikk"]',
    );
    await until("dialogen", () => b.execute(() => !!document.querySelector("dialog .stats-body")));
    await b.pause(600);
    await shot("90-statistikk");
  });
  await step("91-regresjonsflaten", async () => {
    await clickX(`${dialog}//button[normalize-space()="Regresjon …"]`);
    await until("regresjonsflaten", () =>
      b.execute(() => !!document.querySelector(".regression-panel")),
    );
    await settle();
    await shot("91-regresjonsflaten");
  });
}

/** Python-programmene som deloppgaver (D343): bildene sporet sammenligner med utkastene a8-python-*. */
/** Klikk på svar (D342). Sjekker også at Alt+↑, → og Enter virker i WKWebView. */
async function clickSet(names, casTab) {
  const marked = () =>
    b.execute(() => {
      const el = document.querySelector(".svar-markert");
      return el ? (el.classList.contains("svar-flate") ? el.textContent : "hele") : null;
    });
  const fieldValue = (row) =>
    b.execute(
      (q) => document.querySelector(q)?.getValue?.("ascii-math"),
      `[data-cas-row="${row}"]`,
    );
  await (await tab(casTab)).click();
  for (const text of ["Løs(x^2 + x = 0)", "Løs(x^2 = a; x)"]) await type(text);
  await step("70-flate-under-pekeren", async () => {
    await settle();
    const flate = await b.$('li:has([data-cas-row="1"]) .svar-flate[data-part="1"]');
    await flate.moveTo();
    await b.pause(300);
    const hovered = await b.execute(() => !!document.querySelector(".svar-flate:hover"));
    // `moveTo` gir ikke alltid :hover i WKWebView (se verktoylinje.test.mjs); da tegnes rammen slik
    // CSS-en gjør det under pekeren, og loggen sier fra.
    if (!hovered) {
      console.log("70: :hover kom ikke fra moveTo, rammen er satt fra siden");
      await b.execute(() => {
        const el = document.querySelector('li:has([data-cas-row="1"]) .svar-flate[data-part="1"]');
        el.style.outline = "1px solid var(--fokus)";
        el.style.outlineOffset = "1px";
        el.style.borderRadius = "3px";
      });
    }
    await shot("70-flate-under-pekeren");
    await b.execute(() => {
      for (const el of document.querySelectorAll(".svar-flate")) el.removeAttribute("style");
    });
  });
  await step("71-alt-pil-opp", async () => {
    await casFocus(b, 3);
    await b.keys(["Alt", "ArrowUp"]);
    await b.keys(["ArrowUp"]);
    await until("hele svaret på rad 1 markert", async () => (await marked()) === "hele");
    await b.pause(300);
    await shot("71-alt-pil-opp-hele-svaret");
    await b.keys(["ArrowRight"]);
    await b.keys(["ArrowRight"]);
    await until("løsning 2 markert", async () => (await marked()) !== "hele");
    await b.pause(300);
    await shot("72-pil-hoyre-losning-2");
    await b.keys(["Enter"]);
    await until("verdien satt inn", async () => (await fieldValue(3)) === "0");
    await b.pause(300);
    await shot("73-verdien-satt-inn");
    await b.keys([MOD, "a"]);
    await b.keys("Backspace");
  });
  await step("74-gjelder-naar", async () => {
    await settle();
    await b.execute(() =>
      document.querySelector('li:has([data-cas-row="2"])')?.scrollIntoView({ block: "center" }),
    );
    await shot("74-gjelder-naar");
  });
  await step("76-lang-flate-brytes", async () => {
    await type("f(x) := x^9 + 2x^8 + 3x^7 + 4x^6 + 5x^5 + 6x^4 + 7x^3 + 8x^2 + 9x + 10");
    await settle();
    const lines = await b.execute(() => {
      const line = document.querySelector('li:has([data-cas-row="3"]) .result-line');
      const tops = new Set(
        [...(line?.querySelectorAll(".math-part") ?? [])].map((p) =>
          Math.round(p.getBoundingClientRect().top),
        ),
      );
      return { lines: tops.size, flates: line?.querySelectorAll('[data-part="1"]').length ?? 0 };
    });
    console.log(`76: ${lines.lines} linjer, ${lines.flates} biter av flaten`);
    if (lines.lines < 2) throw new Error("den lange høyresiden ble ikke brutt");
    await shot("76-lang-flate-brytes");
  });
  await step("77-lineaer-flate", async () => {
    // «Lineær matematikk» på: svaret er tekst med de samme flatene (R6).
    const linear = () =>
      b.execute(() => {
        const label = [...document.querySelectorAll("[id$='-l']")].find(
          (el) => el.textContent.trim() === "Lineær matematikk",
        );
        document.querySelector(`[aria-labelledby="${label?.id}"]`)?.click();
      });
    await clickX('//button[contains(normalize-space(), "Visning")]');
    await b.pause(300);
    await linear();
    await press("Escape");
    await settle();
    await b.execute(() => {
      document.querySelector('li:has([data-cas-row="1"])')?.scrollIntoView({ block: "start" });
      const el = document.querySelector('li:has([data-cas-row="1"]) .svar-flate[data-part="1"]');
      if (el) Object.assign(el.style, { outline: "1px solid var(--fokus)", borderRadius: "3px" });
    });
    await b.pause(300);
    await shot("77-lineaer-flate");
    await b.execute(() => {
      for (const el of document.querySelectorAll(".svar-flate")) el.removeAttribute("style");
    });
    await clickX('//button[contains(normalize-space(), "Visning")]');
    await b.pause(300);
    await linear();
    await press("Escape");
    await settle();
  });
  await step("75-tekstsvar", async () => {
    await clickX('//button[normalize-space()="Besvarelse"]');
    await b.pause(1500);
    const field = await b.$('.ta-box [role="textbox"]');
    await field.click();
    await b.keys("Løsningene er ");
    await b.pause(300);
    const flate = await b.$(
      '(//*[contains(@class, "answer-section")]//*[contains(@class, "svar-flate")][@data-part="1"])[1]',
    );
    await flate.click();
    await until("formelen i tekstsvaret", () =>
      b.execute(() => !!document.querySelector(".ta-box .ta-math")),
    );
    await b.pause(600);
    await shot("75-tekstsvar-formel-satt-inn");
  });
  await step("78-apen-formel-far-verdien", async () => {
    // R7: klikk på en verdi mens en formel er åpen, setter den inn i samme formel (WKWebView).
    await clickX('//button[contains(@class, "ta-mode")]');
    await until("formelfeltet", () =>
      b.execute(() => !!document.querySelector(".ta-editing math-field")),
    );
    await b.keys("x=");
    await b.pause(300);
    const flate = await b.$(
      '(//*[contains(@class, "answer-section")]//*[contains(@class, "svar-flate")][@data-part="3"])[1]',
    );
    await flate.click();
    await b.pause(600);
    const value = await b.execute(() =>
      document.activeElement?.closest(".ta-editing")
        ? document.querySelector(".ta-editing math-field")?.getValue?.("latex")
        : "(uten fokus)",
    );
    console.log(`78: formelen er «${value}»`);
    if (!/^x=0$/.test(value)) throw new Error(`verdien havnet ikke i den åpne formelen: ${value}`);
    await shot("78-apen-formel-far-verdien");
  });
}

async function regressionSet() {
  await step("70-tre-steg", async () => {
    await b.execute(() =>
      [...document.querySelectorAll(".verktoyhode button")]
        .find((el) => (el.getAttribute("aria-label") ?? el.textContent.trim()) === "Regresjon")
        ?.click(),
    );
    await clickX('//input[@aria-label="x i rad 1"]');
    for (const [x, y] of [
      ["0", "12.1"],
      ["1", "13.4"],
      ["2", "15.2"],
      ["3", "16.6"],
      ["4", "18.9"],
      ["5", "21"],
      ["6", "23.4"],
    ]) {
      await b.keys(x);
      await b.keys("Tab");
      await b.keys(y);
      await b.keys("Enter");
      await b.pause(150);
    }
    await until("R²", () =>
      b.execute(() =>
        /\d/.test(document.querySelector(".regression-result .model-r2")?.textContent ?? ""),
      ),
    );
    await settle();
    await shot("70-tre-steg");
  });
  await step("71-modellvalg-apent", async () => {
    await clickX('//button[contains(@class,"model-picker")]');
    await until("lista", () => b.execute(() => !!document.querySelector(".regression-model-list")));
    await press("ArrowDown");
    await press("ArrowDown");
    await b.pause(600);
    await shot("71-modellvalg-apent");
  });
  await step("72-steg3-eksponentiell", async () => {
    await press("Enter");
    await until("eksponentiell", () =>
      b.execute(
        () => document.querySelector(".regression-result")?.dataset.model === "exponential",
      ),
    );
    await settle();
    await shot("72-steg3-eksponentiell");
  });
  await step("73-etter-velg", async () => {
    await clickX('//button[normalize-space()="Velg denne modellen"]');
    await b.pause(500);
    await shot("73-etter-velg");
    await clickX('//button[@aria-label="Tilbake til CAS"]');
    await settle();
    await shot("74-cas-rad");
  });
}

async function pythonSet(names) {
  const python = names.find((n) => /Python/.test(n));
  await (await tab(python)).click();
  await until(
    "Python klar",
    () => b.execute(() => !!document.querySelector('.python-panel[data-phase="ready"]')),
    120_000,
  );
  const bar = (q) => `//*[contains(@class,"deloppgavebar")]${q}`;
  const pick = (letter) =>
    clickX(`//*[contains(@class,"bokstavliste")]//*[@data-letter="${letter}"]`);
  const subtask = async (letter) =>
    until(`deloppgave ${letter})`, () =>
      b.execute(
        (l) => document.querySelector(".python-panel")?.getAttribute("data-subtask") === l,
        letter,
      ),
    );
  const paste = async (code) => {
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
    await b.pause(600);
  };
  await step("01-gjor-til-deloppgave", async () => {
    await settle();
    await shot("01-gjor-til-deloppgave");
  });
  await step("02-faner", async () => {
    await clickX(bar('//button[normalize-space()="Gjør til deloppgave"]'));
    await pick("a");
    await subtask("a");
    await paste("print('a')");
    for (const letter of ["b", "c"]) {
      await clickX(bar('//button[@aria-label="Ny deloppgave"]'));
      await pick(letter);
      await subtask(letter);
      await paste(`print('${letter}')`);
    }
    await settle();
    await shot("02-faner");
  });
  await step("03-bokstavliste-fra-fanen", async () => {
    await clickX(bar('//*[@role="tab"][@aria-selected="true"]'));
    await until("bokstavlista", () => b.execute(() => !!document.querySelector(".bokstavliste")));
    await b.pause(400);
    await shot("03-bokstavliste-fra-fanen");
    await press("Escape");
  });
  await step("04-kjor-stopp", async () => {
    await paste("import time\nfor i in range(200):\n    print(i)\n    time.sleep(0.05)");
    await clickX('//*[contains(@class,"python-head")]//button[@aria-label="Kjør"]');
    await until("programmet går", () =>
      b.execute(() => !!document.querySelector('.python-panel[data-phase="running"]')),
    );
    await b.pause(1200);
    await shot("04-kjor-stopp-under-kjoring");
    await clickX('//*[contains(@class,"python-head")]//button[@aria-label="Stopp"]');
    await b.pause(1500);
    await settle();
    await shot("04b-kjor-stopp-ferdig");
  });
  await step("05-meny-slett", async () => {
    await clickX('//button[@aria-label="Program: åpne, eksporter og del"]');
    await until("menyen", () => b.execute(() => !!document.querySelector(".python-menu-panel")));
    await b.pause(300);
    await shot("05-meny-slett");
  });
  await step("06-angre", async () => {
    await clickX(
      '//*[contains(@class,"python-menu-panel")]//*[normalize-space()="Slett programmet"]',
    );
    await until("meldingen", () => b.execute(() => !!document.querySelector(".toast")));
    await b.pause(400);
    await shot("06-angre");
  });
}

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
    // Besvarelsen (D341) er visningen av det som eksporteres.
    await clickX('//button[normalize-space()="Besvarelse"]');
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
  // Fordelingsvelgeren er en knapp med appens meny (T30): åpne den og klikk valget.
  const chooseDistribution = async (label) => {
    await b.execute(() => document.querySelector("#probability-distribution")?.click());
    await b.pause(200);
    await b.execute((/** @type {string} */ wanted) => {
      const item = [...document.querySelectorAll('[role="menu"] [role="menuitemradio"]')].find(
        (o) => o.textContent.replace("✓", "").trim() === wanted,
      );
      if (!item) throw new Error(`fant ikke fordelingen «${wanted}»`);
      item.click();
    }, label);
  };
  await step("24-sannsynlighet-to-grenser", async () => {
    await tabByName(prob);
    await probMode(2);
    await settle();
    await shot("24-sannsynlighet-to-grenser");
  });
  // Fordelingsmenyen åpen (T30), med gruppene Diskret og Kontinuerlig.
  await step("24b-sannsynlighet-fordelingsmeny", async () => {
    await tabByName(prob);
    await b.execute(() => document.querySelector("#probability-distribution")?.click());
    await until("fordelingsmenyen", () =>
      b.execute(() => document.querySelectorAll('[role="menu"] [role="menuitemradio"]').length > 0),
    );
    await b.pause(300);
    await shot("24b-sannsynlighet-fordelingsmeny");
    await b.keys("Escape");
    await b.pause(300);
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
    const chosen = await b.execute(() =>
      document.querySelector("#probability-distribution")?.textContent.trim(),
    );
    if (chosen !== "Normalfordeling") throw new Error(`fordelingen er «${chosen}», ikke normal`);
    await settle();
    await shot("26-sannsynlighet-normal");
  });
  await step("27-hypotesetest", async () => {
    await tabByName(prob);
    await clickX(
      '//*[@role="tablist"][@aria-label="Deler av sannsynlighetspanelet"]//*[@role="tab"][contains(., "Hypotesetest")]',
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
    await clickX('//*[contains(@class,"python-head")]//button[@aria-label="Kjør"]');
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
  await b.execute((t) => localStorage.setItem("setika.theme", t), scheme);
  await reload();
  await b.pause(1500);
  await (await b.$('[data-cas-row="1"]')).waitForDisplayed({ timeout: 60_000 });
  await until("temaet", () =>
    b.execute((t) => document.documentElement.dataset.theme === t, scheme),
  );
  if (process.env.UI_REVIEW_SIZE) {
    await resizeWindow(b, process.env.UI_REVIEW_SIZE);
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
  if (process.env.UI_REVIEW_SET === "verktoy") {
    for (const text of ["f(x) = x^2 - 2", "h(x) := x^3 - 3x"]) await type(text);
    await step("40-verktoylinje", async () => {
      await settle();
      await shot("40-verktoylinje");
    });
    // Full og kompakt form (D344): linja måler seg selv etter bredden.
    for (const size of ["1280x800", "1024x768", "900x700", "800x700"]) {
      await step(`40-verktoylinje-${size}`, async () => {
        await resizeWindow(b, size);
        await settle();
        await shot(`40-verktoylinje-${size}`);
      });
    }
    await resizeWindow(b, process.env.UI_REVIEW_SIZE ?? "1280x800");
    for (const [i, name] of ["Algebra", "Kalkulus", "Graf", "Figur", "Vektor"].entries()) {
      await step(`4${i + 1}-meny-${slug(name)}`, async () => {
        await clickX(`//button[@aria-label="Flere varianter for ${name}"]`);
        await until("menyen", () => b.execute(() => !!document.querySelector('[role="menu"]')));
        await b.pause(300);
        await shot(`4${i + 1}-meny-${slug(name)}`);
        await press("Escape");
      });
    }
    // En meny med et valgt verktøy: haken står etter navnet (T23).
    await step("45-meny-linje-valgt", async () => {
      await clickX('//button[@aria-label="Flere varianter for Linje"]');
      await clickX('//*[@role="menuitemradio"][normalize-space()="Normal"]');
      await clickX('//button[@aria-label="Flere varianter for Linje"]');
      await until("menyen", () => b.execute(() => !!document.querySelector('[role="menu"]')));
      await b.pause(300);
      await shot("45-meny-linje-valgt");
      await press("Escape");
    });
  } else if (process.env.UI_REVIEW_SET === "radmeny") {
    // D344 K2/C2/Q60 og PLs S1/S2: radmenyen på en funksjonsrad, ingen meny på en rad uten objekt,
    // «Flere» ved inntastingen, Innstillinger for et kjeglesnitt, ekte minus i «Ikke definert for»
    // og ingen øye på et uttrykk uten navn.
    for (const text of [
      "f(x) := x^2 - 2",
      "c: x^2/9 + y^2/4 = 1",
      "(x + 2)^2",
      "g(x) := 1/(x + 2)",
      "g(-2)",
    ])
      await type(text);
    const menuOn = async (row) => {
      await b.execute((selector) => {
        const body = document.querySelector(selector);
        const r = body.getBoundingClientRect();
        body.dispatchEvent(
          new MouseEvent("contextmenu", {
            bubbles: true,
            cancelable: true,
            clientX: r.left + r.width / 2,
            clientY: r.top + r.height / 2,
          }),
        );
      }, `li:has([data-cas-row="${row}"]) .row-body`);
      await b.pause(400);
    };
    await step("50-radmeny-funksjon", async () => {
      await settle();
      await menuOn(1);
      await until("radmenyen", () => b.execute(() => !!document.querySelector('[role="menu"]')));
      await shot("50-radmeny-funksjon");
      await press("Escape");
    });
    await step("51-radmeny-uten-objekt", async () => {
      await settle();
      await menuOn(3);
      await shot("51-radmeny-uten-objekt");
      await press("Escape");
    });
    await step("53-flere", async () => {
      await casSet(b, (await savedRows()) + 1, "x^2 - 4");
      await clickX(
        '//*[@role="group"][@aria-label="Hjelpeknapper for inntastingen"]//button[normalize-space()="Flere" or @aria-label="Flere"]',
      );
      await until("Flere", () => b.execute(() => !!document.querySelector('[role="menu"]')));
      await b.pause(300);
      await shot("53-flere");
      await press("Escape");
      await press("Escape");
      await b.keys([MOD, "a"]);
      await b.keys("Delete");
    });
    await step("52-innstillinger-kjeglesnitt", async () => {
      await settle();
      await menuOn(2);
      await clickX('//*[@role="menuitem"][normalize-space()="Innstillinger …"]');
      await b.pause(800);
      // Bryteren «Vis med sentrum og …» (Q60) står lenger ned i dialogen.
      const found = await b.execute(() => {
        const label = [...document.querySelectorAll("dialog label")].find((e) =>
          e.textContent.includes("Vis med sentrum og"),
        );
        for (const e of document.querySelectorAll("dialog *")) {
          if (e.scrollHeight > e.clientHeight + 4 && getComputedStyle(e).overflowY !== "visible")
            e.scrollTop = label ? label.offsetTop - e.clientHeight / 2 : 0;
        }
        return label ? true : document.querySelector("dialog")?.innerText.replace(/\s+/g, " ");
      });
      console.log(`Q60-bryteren funnet: ${found}`);
      await b.pause(300);
      await shot("52-innstillinger-kjeglesnitt");
      await press("Escape");
    });
  } else if (process.env.UI_REVIEW_SET === "besvarelse") {
    await answerSet(names, casTab);
  } else if (process.env.UI_REVIEW_SET === "regresjon") {
    await regressionSet();
  } else if (process.env.UI_REVIEW_SET === "regneark") {
    await sheetSet();
  } else if (process.env.UI_REVIEW_SET === "statistikk") {
    await statsSet();
  } else if (process.env.UI_REVIEW_SET === "sannsynlighet") {
    await probabilitySet(names);
  } else if (process.env.UI_REVIEW_SET === "python") {
    await pythonSet(names);
  } else if (process.env.UI_REVIEW_SET === "klikk") {
    await clickSet(names, casTab);
  } else if (process.env.UI_REVIEW_SET === "eksamen") {
    await step("70-eksamen-start", async () => {
      await clickX('//button[contains(@class, "filknapp")]');
      await clickX('//*[@role="menuitem"][normalize-space()="Start eksamensmodus …"]');
      const field = await b.$('//dialog//input[@type="text"]');
      await field.waitForDisplayed();
      await field.setValue("1001");
      await b.pause(300);
      await shot("70-eksamen-start");
      await clickX('//dialog//button[normalize-space()="Start eksamensmodus"]');
      await until("banneret", () => b.execute(() => !!document.querySelector(".exam-banner")));
      await b.pause(800);
      await shot("71-eksamen-banner");
    });
  } else if (process.env.UI_REVIEW_SET === "hjelp") {
    await type("Løs(x^2 - 5x + 6 = 0)");
    await step("79-hjelp-innhold", async () => {
      await clickX('//button[contains(@class, "filknapp")]');
      await clickX('//*[@role="menuitem"][normalize-space()="Brukerhjelp"]');
      await until("innholdslista", () =>
        b.execute(() => !!document.querySelector(".hjelp-panel .hjelp-liste")),
      );
      await settle();
      await shot("79-hjelp-innhold");
    });
    await step("80-hjelp-veiledning", async () => {
      await clickX(
        '//*[contains(@class,"hjelp-panel")]//button[normalize-space()="Løs en andregradslikning i CAS"]',
      );
      await until("veiledningen", () =>
        b.execute(() => !!document.querySelector(".hjelp-panel .hjelp-rader")),
      );
      await settle();
      await shot("80-hjelp-veiledning");
    });
    await step("81-hjelp-kommando", async () => {
      await clickX(
        '//*[contains(@class,"hjelp-panel")]//a[contains(., "kommandooppslaget for Løs")]',
      );
      await until("oppslaget", () =>
        b.execute(() => document.querySelector(".hjelp-panel h3[tabindex]")?.textContent === "Løs"),
      );
      await settle();
      await shot("81-hjelp-kommando");
    });
    // Et eksempel med oppsett («Lager først: f(x) = x^2 - 4») over inndataene.
    await step("84-hjelp-oppsett", async () => {
      await clickX('//*[contains(@class,"hjelp-panel")]//a[normalize-space()="Nullpunkt"]');
      await until("oppslaget", () =>
        b.execute(
          () => document.querySelector(".hjelp-panel h3[tabindex]")?.textContent === "Nullpunkt",
        ),
      );
      await settle();
      await shot("84-hjelp-oppsett");
    });
    // En veiledning med svar som mengder (∧ og klammer), åpnet fra innholdslista.
    await step("85-hjelp-ulikhet", async () => {
      await clickX('//*[contains(@class,"hjelp-panel")]//button[@aria-label="Lukk brukerhjelpen"]');
      await clickX('//button[contains(@class, "filknapp")]');
      await clickX('//*[@role="menuitem"][normalize-space()="Brukerhjelp"]');
      await clickX(
        '//*[contains(@class,"hjelp-panel")]//button[normalize-space()="Løs en ulikhet i CAS"]',
      );
      await until("veiledningen", () =>
        b.execute(() => !!document.querySelector(".hjelp-panel .hjelp-rader")),
      );
      await settle();
      await shot("85-hjelp-ulikhet");
    });
    // En verktøyside (G2), åpnet fra innholdslista.
    await step("86-hjelp-verktoy", async () => {
      await clickX('//*[contains(@class,"hjelp-panel")]//button[@aria-label="Lukk brukerhjelpen"]');
      await clickX('//button[contains(@class, "filknapp")]');
      await clickX('//*[@role="menuitem"][normalize-space()="Brukerhjelp"]');
      await clickX(
        '//*[contains(@class,"hjelp-panel")]//button[normalize-space()="Verktøyene i Punkt"]',
      );
      await until("siden", () =>
        b.execute(() => !!document.querySelector(".hjelp-panel .hjelp-rader")),
      );
      await settle();
      await shot("86-hjelp-verktoy");
    });
    // En veiledning for geometri (G2) med lagrede svar fra Trekant.
    await step("87-hjelp-trekant", async () => {
      await clickX('//*[contains(@class,"hjelp-panel")]//button[@aria-label="Lukk brukerhjelpen"]');
      await clickX('//button[contains(@class, "filknapp")]');
      await clickX('//*[@role="menuitem"][normalize-space()="Brukerhjelp"]');
      await clickX(
        '//*[contains(@class,"hjelp-panel")]//button[normalize-space()="Regn ut sider og vinkler i en trekant"]',
      );
      await until("siden", () =>
        b.execute(() => !!document.querySelector(".hjelp-panel .hjelp-rader")),
      );
      await settle();
      await shot("87-hjelp-trekant");
    });
    // To sider fra innholdslista: en veiledning med panelsteg og en kom-i-gang-side uten CAS.
    for (const [name, title] of [
      ["88-hjelp-binomisk", "Regn ut binomiske sannsynligheter"],
      ["89-hjelp-kom-i-gang-regneark", "Kom i gang med regnearket"],
    ]) {
      await step(name, async () => {
        await clickX(
          '//*[contains(@class,"hjelp-panel")]//button[@aria-label="Tilbake til Innhold"]',
        );
        await until("innholdslista", () =>
          b.execute(() => !!document.querySelector(".hjelp-panel .hjelp-liste")),
        );
        await clickX(`//*[contains(@class,"hjelp-panel")]//button[normalize-space()="${title}"]`);
        await until("siden", () =>
          b.execute(
            (t) => document.querySelector(".hjelp-panel h3[tabindex]")?.textContent === t,
            title,
          ),
        );
        await settle();
        await shot(name);
      });
    }
    // Under 760 px står panelet under arbeidsflaten i full bredde (guide.css).
    await step("82-hjelp-smalt", async () => {
      await resizeWindow(b, "700x800");
      await b.pause(500);
      // Panelet rulles inn når det åpnes (HelpPanel.tsx); her lukkes og åpnes det i smalt vindu.
      await clickX('//*[contains(@class,"hjelp-panel")]//button[@aria-label="Lukk brukerhjelpen"]');
      await clickX('//button[contains(@class, "filknapp")]');
      await clickX('//*[@role="menuitem"][normalize-space()="Brukerhjelp"]');
      await until("innholdslista", () =>
        b.execute(() => !!document.querySelector(".hjelp-panel .hjelp-liste")),
      );
      await settle();
      await shot("82-hjelp-smalt");
    });
    await step("83-hjelp-smalt-arbeidsflaten", async () => {
      await b.execute(() => window.scrollTo(0, 0));
      await settle();
      await shot("83-hjelp-smalt-arbeidsflaten");
    });
  } else if (process.env.UI_REVIEW_SET === "deloppgave") {
    // a) og c) er i bruk (c i loggen etter at a og b ble gjort på papir); d) er markert.
    for (const text of ["a)", "f(x) = x^2 - 2", "c)", "f(3)"]) await type(text);
    await step("60-bokstavliste", async () => {
      await settle();
      await clickX('//button[contains(@class, "cas-new-subtask")]');
      await until("bokstavlista", () => b.execute(() => !!document.querySelector(".bokstavliste")));
      await b.pause(400);
      await shot("60-bokstavliste");
      await press("Escape");
    });
  } else if (process.env.UI_REVIEW_SET === "svarform") {
    // Klikk svarformknappen på raden til den viser formen (= exact, ≈ decimal, ✓ keep).
    const cycleTo = async (row, form) => {
      const sel = `li:has([data-cas-row="${row}"]) .cas-form`;
      for (let i = 0; i < 3; i++) {
        const now = await b.execute((q) => document.querySelector(q)?.dataset.form, sel);
        if (now === form) return;
        await b.execute((q) => document.querySelector(q)?.click(), sel);
        await b.pause(600);
      }
      throw new Error(`rad ${row} kom ikke til ${form}`);
    };
    await step("50-svarform", async () => {
      for (const text of [
        "f(x) := x^3 - 2x",
        "Løs(x^2 = 2)",
        "Løs(cos(x) = x)",
        "2/3 + 1/4",
        "(x + 1)^2",
      ])
        await type(text);
      // Definisjonen først, så (x + 1)^2 får et annet navn enn f.
      await cycleTo(4, "decimal");
      await cycleTo(5, "keep");
      await settle();
      await b.execute(() => document.querySelector('li:has([data-cas-row="1"])')?.scrollIntoView());
      await b.pause(300);
      await shot("50-svarform");
    });
  } else if (!extra) {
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

    // Forslagslisten (T2): én linje per forslag med (i)-knapp. Tastene skrives ekte, så listen kommer.
    await step("cas-forslag", async () => {
      await casFocus(b, (await savedRows()) + 1);
      await b.keys(["M", "i", "d", "t"]);
      await until("forslagslisten", () =>
        b.execute(() => document.querySelectorAll("#completions [role=option]").length > 0),
      );
      await b.pause(300);
      await shot("03b-cas-forslag");
      await b.keys("Escape");
      await b.execute(() => document.activeElement.setText(""));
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
