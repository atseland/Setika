// Besvarelsen som PDF i den ekte appen (docs/besvarelse.md, fase 4): «Eksporter PDF …» skriver ut
// gjennom webviewen (WKWebView på macOS, WebView2 på Windows, WebKitGTK på Linux) til fila testkroken
// gir. PDF-en leses i node (pdf.mjs), så samme test kan kjøres i Windows-VM-en (windows/kjor.sh) og på
// hermes (linux/kjor.sh). Den samme kroken
// gir lagring og åpning av en fil med to oppgaver, og at en fil i format 2 avvises.
import assert from "node:assert/strict";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import path from "node:path";
import { after, before, describe, it } from "node:test";
import { SHOTS, startApp } from "./app.mjs";
import { isA4, readPdf } from "./pdf.mjs";

let app;
let b;
let out;

/** Hvor mange oppføringer i GTKs «Nylige filer» som er utskriftsfiler fra appen (bare Linux). */
const printsInRecent = () => {
  try {
    const xbel = readFileSync(path.join(homedir(), ".local/share/recently-used.xbel"), "utf8");
    return xbel.split("setika-utskrift-").length - 1;
  } catch {
    return 0;
  }
};

const until = (what, check, timeout = 60_000) =>
  b.waitUntil(check, { timeout, timeoutMsg: `ventet på: ${what}`, interval: 100 });

/** En motorkommando gjennom skallets kø, som i oppgaver.test.mjs. */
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

/** Neste fil-dialog svarer `file` (testkroken `e2e_next_path`, bare i debug-bygget). */
const nextPath = (file) =>
  b.execute((path) => window.__TAURI_INTERNALS__.invoke("e2e_next_path", { path }), file);

/**
 * En filkommando i skallet: `{ ok }` eller `{ refused }` (feilen som JSON). Ikke `error`: et svar
 * med den nøkkelen tolker WebDriver som en feil og prøver på nytt, og da ville neste dialog vært
 * den ekte.
 */
const file = (command, args = {}) =>
  b.execute(
    (command, args) =>
      window.__TAURI_INTERNALS__.invoke("file", { command, args }).then(
        (ok) => ({ ok }),
        (error) => ({ refused: JSON.stringify(error) }),
      ),
    command,
    args,
  );

const tab = (name) =>
  b.$(`//nav[@aria-label="Oppgaver"]//*[@role="tab"][normalize-space()="${name}"]`);
const button = (name) => b.$(`//button[normalize-space()="${name}"]`);

/** Raden `text` sist i CAS i oppgaven som er valgt. */
async function row(text) {
  const n = (await engine("cas_rows")).length + 1;
  await engine("cas_eval", { row: n, text, mode: "exact" });
}

const inputs = async () => (await engine("cas_rows")).map((r) => r.input);

describe("besvarelsen som PDF i den ekte appen", () => {
  before(
    async () => {
      out = mkdtempSync(path.join(tmpdir(), "setika-pdf-"));
      app = await startApp();
      b = app.browser;
    },
    { timeout: 120_000 },
  );
  after(async () => {
    await app?.stop();
    if (out) rmSync(out, { recursive: true, force: true });
  });

  it("første eksport fra Arbeid trenger ikke Besvarelse eller ny utskrift", async () => {
    await until(
      "Oppgave 1",
      async () => (await (await tab("Oppgave 1")).getAttribute("aria-selected")) === "true",
    );
    await row("a)");
    await row("1234 + 1");
    await engine("answer_set", { letter: "a", text: "Direkte utskrift" });
    const file = path.join(out, "direkte.pdf");
    await nextPath(file);
    const recentBefore = printsInRecent();
    const started = Date.now();
    await (await button("Eksporter PDF …")).click();
    await until("direkte PDF", async () => existsSync(file) && statSync(file).size > 0);
    const printed = await readPdf(file);
    assert.ok(printed.pages.some((p) => p.text.includes("Direkte utskrift")));
    // E73 (2): WebKitGTK skrev en dato mange timer feil.
    if (printed.created) {
      const off = Math.abs(printed.created.getTime() - started);
      assert.ok(off < 10 * 60_000, `opprettet ${printed.created.toISOString()}`);
    }
    // E73 (1): den midlertidige utskriftsfila blir ikke stående i «Nylige filer» (GTK).
    if (process.platform === "linux") {
      await new Promise((done) => setTimeout(done, 3000));
      assert.equal(printsInRecent(), recentBefore, "utskriftsfila står i «Nylige filer»");
    }
    if (process.platform !== "win32") {
      assert.equal(statSync(path.join(app.dir, "pdf-attempts")).size, 1);
    }
    await app.stop();
    app = await startApp();
    b = app.browser;
  });

  it("«Eksporter PDF …» gir A4-sider med topptekst, svar og vedlegg, uten bilder og uten knapper", async () => {
    await until(
      "Oppgave 1",
      async () => (await (await tab("Oppgave 1")).getAttribute("aria-selected")) === "true",
    );
    for (const text of ["a)", "2 + 3", "A := (1, 2)", "b)", "x^2 = 4", "u := [3, 4]"])
      await row(text);
    await engine("answer_set", { letter: "a", text: "Summen er fem, skrevet med æøå." });
    await (await b.$('button[aria-label="Ny oppgave"]')).click();
    await until(
      "Oppgave 2",
      async () => (await (await tab("Oppgave 2")).getAttribute("aria-selected")) === "true",
    );
    for (const text of ["a)", "1 + 1"]) await row(text);
    // Toppteksten og valgene står i sidekolonnen i Besvarelse.
    await (await button("Besvarelse")).click();
    await until(
      "topptekst",
      async () => (await b.$$(".delivery-side input[type=text]:enabled")).length === 3,
    );
    const fields = await b.$$(".delivery-side input[type=text]");
    for (const [i, text] of ["1234", "Matematikk 1T", "10.12.2026"].entries()) {
      await fields[i].setValue(text);
    }
    // Første avkrysning er «Legg ved CAS-loggen»; den andre skjuler «(ikke besvart)» (W22).
    await (await b.$$(".delivery-side input[type=checkbox]"))[0].click();
    await until("lagret topptekst og logg", async () => {
      const view = await engine("delivery_view");
      return (
        view.casLogAttached &&
        view.header.candidate === "1234" &&
        view.header.subject === "Matematikk 1T" &&
        view.header.date === "10.12.2026"
      );
    });
    await (await button("Arbeid")).click();

    const target = path.join(out, "besvarelse.pdf");
    await nextPath(target);
    await (await button("Eksporter PDF …")).click();
    await until("PDF-fila", async () => existsSync(target) && statSync(target).size > 0);
    await until("kvitteringen", async () =>
      (await b.$("body").getText()).includes("PDF-en er lagret"),
    );
    if (process.platform !== "win32") {
      assert.equal(
        statSync(path.join(app.dir, "pdf-attempts")).size,
        1,
        "første utskrift skal ha innhold",
      );
    }
    // Til å se på etterpå, som skjermbildene.
    mkdirSync(SHOTS, { recursive: true });
    copyFileSync(target, path.join(SHOTS, "besvarelse.pdf"));
    const { pages } = await readPdf(target);
    // Oppgave 1, oppgave 2 og vedlegget, hver fra ny side.
    assert.equal(pages.length, 3, pages.map((p) => p.text).join("\n---\n"));
    for (const [n, page] of pages.entries()) {
      assert.ok(isA4(page), `side ${n + 1}: ${page.width}×${page.height}`);
      assert.match(page.lines, /Kandidat 1234 · Matematikk 1T/, `toppteksten på side ${n + 1}`);
      assert.match(page.lines, new RegExp(`side ${n + 1}`));
      assert.equal(page.images, 0, `side ${n + 1} har bilder; matten skal være tekst`);
      assert.doesNotMatch(page.text, /Eksporter|Juster|Arbeid/, "ingen knapper i PDF-en");
    }
    // a) har en figur (punktet A). Den skrives ut som vektorgrafikk (ingen bilder, se over) med
    // aksetekstene og punktnavnet som egne tekstbiter. Kontroller også loggen uten figur.
    assert.match(pages[2].text, /A\s*≔/);
    assert.match(pages[2].text, /x\s*2\s*=\s*4/);
    for (const label of ["x", "y", "A"]) {
      assert.ok(
        pages[0].items.includes(label),
        `figuren til a): «${label}» i ${JSON.stringify(pages[0].items)}`,
      );
    }
    assert.ok(
      pages[0].items.some((item) => /^[-−]2$/.test(item)),
      "figuren til a): et tall på aksen",
    );
    // B21: en vektor skrives med hakeparenteser, i besvarelsen og i vedlegget.
    for (const n of [0, 2]) {
      assert.match(pages[n].text, /\[\s*3\s*,\s*4\s*\]/, `side ${n + 1}: [3, 4]`);
    }
    assert.match(pages[0].text, /Summen er fem, skrevet med æøå\./);
    assert.match(pages[0].text, /\(ikke besvart\)/);
    assert.match(pages[1].text, /Oppgave 2/);
    assert.match(pages[2].text, /Vedlegg: CAS-logg/);
  });

  it("tar med 3D som bilde og regneark og Python som søkbar tekst", async () => {
    await engine("sheet_set", { cell: "A1", text: "98765" });
    await engine("python_set_code", {
      text: "print(2468)\n# " + "a".repeat(40000) + "\nprint(97531)",
    });
    await engine("answer_attachments", { sheet: true, python: true });
    await engine("cas_eval", { surface: "space", row: 1, text: "a)", mode: "exact" });
    await engine("cas_eval", { surface: "space", row: 2, text: "P := (1,2,3)", mode: "exact" });
    const view = await engine("delivery_view");
    assert.equal(view.tasks[1].sections[0].spaceFigure, true);
    const target = path.join(out, "vedlegg.pdf");
    await nextPath(target);
    await (await button("Eksporter PDF …")).click();
    await until("PDF med vedlegg", async () => existsSync(target) && statSync(target).size > 0);
    const { pages } = await readPdf(target);
    assert.ok(
      pages.some((p) => p.text.includes("print(97531)")),
      "slutten av koden mangler",
    );
    assert.equal(
      pages
        .flatMap((p) => p.items)
        .join("")
        .match(/a{10,}/g)
        ?.join("").length,
      40000,
    );
    assert.ok(
      pages.some((p) => p.images > 0 && p.hasDrawing),
      "3D-bildet mangler eller er tomt",
    );
    assert.ok(
      pages.some((p) => p.text.includes("98765")),
      "celleverdien mangler",
    );
    assert.ok(
      pages.some((p) => p.text.includes("print(2468)")),
      "koden mangler",
    );
  });

  it("lagrer to oppgaver og åpner dem igjen, med toppteksten", async () => {
    const saved = path.join(out, "to oppgaver.setika");
    await nextPath(saved);
    assert.deepEqual(await file("save", { saveAs: true }), { ok: { done: true } });
    await engine("new_document");
    await nextPath(saved);
    assert.deepEqual(await file("open", { path: null }), { ok: { done: true } });

    const tasks = (await engine("task_list")).tasks;
    assert.deepEqual(
      tasks.map((t) => t.name),
      ["Oppgave 1", "Oppgave 2"],
    );
    await engine("task_select", { id: tasks[0].id });
    assert.deepEqual(await inputs(), [
      "a)",
      "2 + 3",
      "A := (1, 2)",
      "b)",
      "x^2 = 4",
      "u := [3, 4]",
    ]);
    await engine("task_select", { id: tasks[1].id });
    assert.deepEqual(await inputs(), ["a)", "1 + 1"]);
    const view = await engine("delivery_view");
    assert.deepEqual(view.header, {
      candidate: "1234",
      subject: "Matematikk 1T",
      date: "10.12.2026",
    });
    assert.equal(view.casLogAttached, true);
  });

  it("brede rader får plass på sidene, og besvarelsen skjermer arbeidet", async () => {
    await (await b.$('button[aria-label="Ny oppgave"]')).click();
    await until(
      "Oppgave 3",
      async () => (await (await tab("Oppgave 3")).getAttribute("aria-selected")) === "true",
    );
    await row("a)");
    await row("A := (1,2)");
    await row(Array.from({ length: 90 }, (_, i) => `y_${i + 1}`).join(" + "));
    for (let i = 1; i <= 40; i++) await row(`${i} + ${i}`);
    await engine("answer_set", { letter: "a", text: "Ord ".repeat(1500).trim() });
    const before = await inputs();
    await (await button("Besvarelse")).click();
    await until(
      "radene i besvarelsen",
      async () =>
        await b.execute(() => document.querySelectorAll(".answer-sheet .d-row").length >= 42),
      5000,
    );
    // Sifrene i besvarelsen velger ikke verktøy i arbeidet under. Ctrl+Z angrer som Angre i
    // toppfeltet (E122) og prøves i e2e/besvarelse.test.mjs.
    const hidden = await b.execute(() => {
      const scroll = document.querySelector(".answer-scroll");
      scroll.dispatchEvent(new KeyboardEvent("keydown", { key: "2", bubbles: true }));
      return document.querySelector(".body > .content").hasAttribute("inert");
    });
    assert.equal(hidden, true, "arbeidet er inert under besvarelsen");
    // Sidene finnes bare under eksporten (`.delivery-print`). Sidedelingen er synkron, så siste
    // måling med sider i er oppsettet som skrives ut.
    await b.execute(() => {
      window.__layout = null;
      new MutationObserver(() => {
        const bodies = [...document.querySelectorAll(".delivery-print .d-body")];
        if (!bodies.length) return;
        window.__layout = {
          rows: document.querySelectorAll(".delivery-print .d-row").length,
          stacked: !!document.querySelector(".delivery-print .d-stacked .d-figure"),
          pages: bodies.length > 1,
          overflow: bodies.some((el) => el.scrollHeight > el.clientHeight + 1),
          clipped: bodies.flatMap((el) =>
            [...el.querySelectorAll(".d-row")]
              .filter(
                (r) =>
                  r.scrollWidth > r.clientWidth + 1 ||
                  r.getBoundingClientRect().right > el.getBoundingClientRect().right + 1,
              )
              .map((r) => [
                r.scrollWidth,
                r.clientWidth,
                r.style.transform,
                r.innerText.slice(0, 20),
              ]),
          ),
        };
      }).observe(document.body, { childList: true, subtree: true });
    });
    assert.deepEqual(await inputs(), before);
    const target = path.join(out, "brede-rader.pdf");
    await nextPath(target);
    await (await button("Eksporter PDF …")).click();
    await until("brede rader i PDF", () => existsSync(target) && statSync(target).size > 0);
    const layout = await b.execute(() => window.__layout);
    assert.ok(layout, "sidene ble aldri lagt ut");
    const { rows, ...checks } = layout;
    assert.ok(rows >= 42, `${rows} rader på sidene`);
    // D341: brede rader brytes ved siden av figuren i stedet for å skyve den under.
    assert.deepEqual(checks, { stacked: false, pages: true, overflow: false, clipped: [] });
    const pdf = await readPdf(target);
    assert.ok(
      pdf.pages.some((page) => /y\s*90/.test(page.text)),
      "siste ledd mangler i PDF",
    );
    await (await button("Arbeid")).click();
  });
});
