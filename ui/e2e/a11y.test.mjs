// Universell utforming: tastatur, skjermleser og visning. axe på alle visninger og dialoger står i
// `a11y-axe.test.mjs`; tilstandene og oppsettet er felles (`a11y-scenarios.mjs`).
import assert from "node:assert/strict";
import { before, describe, it } from "node:test";
import { BROWSER } from "./harness.mjs";
import { EXAM_SKIP } from "./exam-off.mjs";
import { SCENARIOS, seed, submit, suite, t } from "./a11y-scenarios.mjs";

suite(() => {
  describe("tastatur, skjermleser og visning", () => {
    before(() => t.emulateMedia({ colorScheme: "light", reducedMotion: null, contrast: null }));
    keyboardTests();
    visualTests();
  });
});

// Tastatur og skjermleser.

const press = async (key) => {
  await t.idle();
  await t.page.keyboard.press(key);
};
/** WebKit på macOS tar bare tekstfelt med Tab; Alt (Option) går innom lenker og knapper også. */
const TAB = BROWSER === "webkit" ? "Alt+Tab" : "Tab";
/** Tab flytter bare fokus; i lange rekker ventes det ikke mellom hvert trykk. */
const tab = () => t.page.keyboard.press(TAB);
/** Det fokuserte elementets navn slik testene trenger det. */
const focused = () =>
  t.page.evaluate(() => {
    const e = document.activeElement;
    return (
      e?.getAttribute("aria-valuetext") ?? e?.getAttribute("aria-label") ?? e?.textContent.trim()
    );
  });
const focusIs = (pattern, what) => t.until(async () => pattern.test((await focused()) ?? ""), what);
const position = async (name) => (await t.named(name)).text;
// Samme kunngjøring to ganger får et hardt mellomrom til slutt annenhver gang (`announce`).
const announced = (pattern) =>
  t.until(
    async () => pattern.test((await t.page.locator("[data-announcer]").textContent()).trim()),
    `kunngjøringen ${pattern}`,
  );

/** Bytt avrunding i innstillingsdialogen. `idle: false` venter ikke på at grensesnittet blir ledig
 * etterpå (når testen holder igjen et kall). */
async function rounding(option, digits, { idle = true } = {}) {
  await t.menu("Innstillinger …");
  const box = t.dialog("Innstillinger");
  await box.getByRole("tab", { name: "Regning" }).click();
  await box
    .getByRole("combobox", { name: "Avrunding", exact: true })
    .selectOption({ label: option });
  if (digits) await box.getByRole("spinbutton", { name: "Antall" }).fill(digits);
  await box.getByRole("button", { name: "Bruk", exact: true }).click();
  if (idle) await t.closed(box);
  else await box.waitFor({ state: "detached" });
}
/** Skriv ned alt kunngjøreren sier fra nå av, i `window.__said`. */
const recordSaid = () =>
  t.page.evaluate(() => {
    const node = document.querySelector("[data-announcer]");
    window.__said = [];
    // Én lytter per side, også når testen begynner på nytt.
    if (window.__listening === node) return;
    window.__listening = node;
    new MutationObserver(() => window.__said.push(node.textContent)).observe(node, {
      childList: true,
      characterData: true,
      subtree: true,
    });
  });
const saidSoFar = async () =>
  (await t.page.evaluate(() => window.__said)).map((said) => said.trim()).filter(Boolean);
/** Vent til kunngjøreren har sagt noe som passer `pattern` siden `recordSaid`. */
const saidAgain = (pattern, what) =>
  t.until(async () => (await saidSoFar()).some((said) => pattern.test(said)), what);
/** Er grensesnittet ledig, er en ventende kunngjøring lagt i en tidtaker på 400 ms i siden; en
 * tidtaker satt etter den, i samme side, går alltid etter, uansett last. */
const afterAnnouncements = async () => {
  await t.idle();
  await t.page.evaluate(
    () => new Promise((done) => setTimeout(() => requestAnimationFrame(() => done()), 800)),
  );
};

async function openList() {
  await t.canvas().focus();
  await press("Enter");
  await t.page.locator(".a11y-navigator.open [data-a11y-object]").first().waitFor();
  await t.until(
    () => t.page.evaluate(() => document.activeElement?.hasAttribute("data-a11y-object")),
    "fokus i objektlisten",
  );
}

function keyboardTests() {
  it("flytter gliderfelt og tekst med N og Skift+piltast", async () => {
    await seed(["k = 2", 'Tekst("Hei", (1, 2))']);
    const { id } = await t.named("k");
    await t.rpc("update_object", { ids: [id], patch: { sliderShown: true, sliderAt: [-2, 1] } });
    await t.reload();
    await t.canvas().focus();
    const widgets = async () =>
      (await t.drawList()).filter((i) => i.type === "slider" || i.type === "textBox");
    const before = await widgets();
    assert.equal(before.length, 2);
    for (const item of before) {
      await press("n");
      await press("Shift+ArrowRight");
      await t.until(
        async () => (await widgets()).find((i) => i.object === item.object).pos[0] > item.pos[0],
        item.type,
      );
    }
  });

  it("har en hopplenke til inntastingen som første stopp", async () => {
    // En side som nettopp er åpnet, starter med fokus i inntastingen (E103).
    await t.reload();
    await focusIs(/^CAS-inntasting for rad 1$/, "inntastingsfeltet ved oppstart");
    // Hopplenken er første stopp i tabulatorrekkefølgen: ingen annen kontroll står foran den.
    const first = await t.page.evaluate(() => {
      const link = document.querySelector(".skip-link");
      const stops = document.querySelectorAll(
        'a[href], button, input, select, textarea, math-field, [tabindex]:not([tabindex="-1"])',
      );
      return [...stops].every(
        (e) => e === link || !(e.compareDocumentPosition(link) & Node.DOCUMENT_POSITION_FOLLOWING),
      );
    });
    assert.ok(first, "hopplenken står først");
    await t.page.locator(".skip-link").focus();
    await focusIs(/^Hopp til inntastingen$/, "hopplenken");
    assert.ok((await t.page.locator(".skip-link").boundingBox()).y >= 0, "synlig med fokus");
    await press("Enter");
    await focusIs(/^CAS-inntasting for rad 1$/, "inntastingsfeltet");
  });

  it("flytter et punkt med tastaturet fra objektlisten, med rutesteg og finsteg", async () => {
    await seed(["A = (1, 2)"]);
    await openList();
    await focusIs(/^Punkt A i \(1, 2\)$/, "punktet i listen");
    await press("Enter");
    await announced(/A er valgt og kan flyttes/);
    await press("ArrowRight");
    await t.until(async () => (await position("A")) === "A = (3, 2)", "ett rutesteg");
    await press("Shift+ArrowUp");
    await t.until(async () => (await position("A")) === "A = (3, 2.2)", "finsteget");
    await focusIs(/^Punkt A i \(3, 2\.2\)$/, "ny beskrivelse");
    await announced(/Punkt A i \(3, 2\.2\)/);
    assert.match(
      await t.page.locator("#graphics-description").textContent(),
      /Valgt punkt A = \(3, 2\.2\)/,
    );
    // Egenskapene nås uten høyreklikk, og fokus kommer tilbake til listen.
    await press("Shift+F10");
    await t.properties().waitFor();
    await press("Escape");
    await t.properties().waitFor({ state: "detached" });
    await focusIs(/^Punkt A/, "fokus tilbake i listen");
    // Escape slipper punktet, neste lukker listen og går tilbake til knappen.
    await press("Escape");
    await press("Escape");
    await t.page.locator(".a11y-navigator:not(.open)").waitFor();
    await focusIs(/^Objektliste$/, "knappen til listen");
  });

  it("justerer en glider med piltaster, Page Up, Home og End", async () => {
    await seed(["a = 1"]);
    await openList();
    const slider = t.page.getByRole("slider", { name: "Glider a" }).last();
    await slider.focus();
    const value = async () => (await t.named("a")).slider;
    const { step, min, max } = await value();
    const becomes = (wanted) =>
      t.until(async () => Math.abs((await value()).value - wanted) < 1e-9, `verdien ${wanted}`);
    await press("ArrowRight");
    await becomes(1 + step);
    await press("PageUp");
    await becomes(1 + 11 * step);
    await press("Home");
    await becomes(min);
    await press("End");
    await becomes(max);
  });

  it("bruker verktøy med objekter fra listen og punkter skrevet med koordinater", async () => {
    await seed(["A = (0, 0)", "B = (2, 1)"]);
    await t.show("Verktøy");
    await t.tool("Linjestykke");
    await openList();
    await focusIs(/^Punkt A/, "første punkt");
    await press("Enter");
    await announced(/Venter på mer.*Punkt A/);
    await press("ArrowDown");
    await press("Enter");
    await t.until(
      async () => (await t.objects()).some((o) => o.kind === "segment"),
      "linjestykket",
    );
    await announced(/Laget: Linjestykke .* fra A til B/);

    await t.tool("Punkt");
    await openList();
    const list = t.page.locator(".a11y-navigator");
    await list.getByRole("textbox", { name: "x" }).fill("-3");
    await list.getByRole("textbox", { name: "y" }).fill("1.5");
    await press("Enter");
    await t.until(
      async () => (await t.objects()).some((o) => o.text.endsWith("= (-3, 1.5)")),
      "punktet fra koordinatene",
    );
  });

  it("flytter punkter i 3D fra objektlisten, også i høyden", async () => {
    await seed(["P = (1, 1, 0)"], "space");
    await t.app("3D");
    await t.page.locator(".space[data-quality]").waitFor();
    await t.page.locator(".space canvas").focus();
    await press("Enter");
    await focusIs(/^Punkt P i \(1, 1, 0\)$/, "punktet");
    await press("Enter");
    await press("PageUp");
    // Steget følger rammen i 3D (W29 rammer inn objektene), så løftet kan være 0.5.
    await t.until(
      async () => /^P = \(1, 1, (0\.\d*[1-9]|[1-9])/.test(await position("P")),
      "løftet",
    );
    await press("ArrowLeft");
    await t.until(async () => !/^P = \(1, /.test(await position("P")), "flyttet");
  });

  it("holder fokus i dialoger og gir det tilbake", async () => {
    const file = t.page.getByRole("button", { name: /^Arkiv:/ });
    await file.focus();
    await press("Enter");
    const item = t.page.getByRole("menuitem", { name: "Innstillinger …" });
    await item.waitFor();
    await item.focus();
    await press("Enter");
    await t.dialog("Innstillinger").waitFor();
    await t.idle();
    for (let i = 0; i < 25; i++) {
      await tab();
      assert.ok(
        await t.page.evaluate(() => {
          const e = document.activeElement;
          return e === document.body || e.closest("dialog") !== null;
        }),
        "fokus slapp ut av dialogen",
      );
    }
    await press("Escape");
    await t.dialog("Innstillinger").waitFor({ state: "detached" });
    await focusIs(/^Arkiv:/, "fokus tilbake");
  });

  for (const app of ["2D", "Sannsynlighet", "Kalkulator", "3D"]) {
    it(`har synlig fokus og ingen tastaturfeller i ${app}`, async () => {
      await seed(["f(x) = x^2", "A = (1, 1)", "a = 2"]);
      await t.app(app);
      await t.page.evaluate(() => document.activeElement?.blur());
      await t.page.mouse.click(1279, 799);
      await t.page.evaluate(() => document.activeElement?.blur());
      const seen = new Set();
      let wrapped = false;
      await t.idle();
      for (let i = 0; i < 250 && !wrapped; i++) {
        await tab();
        const found = await t.page.evaluate(() => {
          const e = document.activeElement;
          if (!e || e === document.body) return null;
          e.dataset.visited ??= String(Math.random());
          // Fokuset kan vises på elementet selv eller på merkingen det styrer (regnearket).
          const shown = (n) => {
            const s = getComputedStyle(n);
            return (
              (s.outlineStyle !== "none" && parseFloat(s.outlineWidth) >= 2) ||
              n.matches(".sheet-editor, .splitter") ||
              (n.matches(".inntasting input") &&
                parseFloat(getComputedStyle(n.parentElement).outlineWidth) >= 2) ||
              // Mattefeltet i komponisten: ringen sitter på hele inntastingen.
              (n.matches(".inntasting math-field") &&
                parseFloat(getComputedStyle(n.closest(".inntasting")).outlineWidth) >= 2)
            );
          };
          const box = e.getBoundingClientRect();
          return {
            id: e.dataset.visited,
            ok: shown(e) && box.width > 1 && box.height > 1,
            html: e.outerHTML.slice(0, 120),
          };
        });
        if (!found) continue;
        assert.ok(found.ok, `usynlig fokus: ${found.html}`);
        wrapped = seen.has(found.id) && seen.size > 5;
        seen.add(found.id);
      }
      assert.ok(wrapped, `Tab kom ikke rundt etter ${seen.size} elementer`);
    });
  }

  // E133: fanelinja i toppfeltet er ett tabstopp (den valgte fanen); piltastene flytter mellom fanene.
  it("gir hovedfanene ett tabstopp med piltaster mellom", async () => {
    const tabs = t.page.locator(".hovedfane");
    const stops = await tabs.evaluateAll((all) => all.filter((e) => e.tabIndex === 0).length);
    assert.equal(stops, 1);
    const selected = t.page.locator('.hovedfane[aria-selected="true"]');
    await selected.focus();
    const before = await selected.innerText();
    await t.page.keyboard.press("ArrowRight");
    const now = await t.page.evaluate(() => document.activeElement?.textContent);
    assert.notEqual(now, before);
    assert.equal(await t.page.evaluate(() => document.activeElement?.tabIndex), -1);
  });

  // WCAG 4.1.2: et navn (`aria-label`) på et element uten rolle leses ikke alltid (ARIA 1.2 forbyr det
  // på generiske elementer). axe lar dette stå som «incomplete», så testen sjekker det selv.
  it("gir hvert element med aria-label en rolle", async () => {
    await seed(["f(x) = x^2 - 3", "A = (1, 2)"]);
    await t.type("1 + 1");
    // Radene som ikke redigeres, vises som tekst med navnet til feltet.
    await t.page.locator(".cas-input-vist").first().waitFor();
    const generic = await t.page.evaluate(() =>
      [...document.querySelectorAll("div[aria-label], span[aria-label]")]
        .filter((e) => !e.hasAttribute("role"))
        .map((e) => e.outerHTML.slice(0, 100)),
    );
    assert.deepEqual(generic, []);
    // NVDA leste `<mark name="…"/>` i navnet til CAS-feltet (KR7, 2026-12-19). MathLive setter navnet
    // på tastemottakeren i skyggetreet, så det leses derfra, med en formel i feltet og etter fokus.
    const field = t.field();
    await field.focus();
    await field.pressSequentially("x^2+1");
    await t.page.keyboard.press("ArrowLeft");
    await t.page.locator(".skip-link").focus();
    await field.focus();
    const labels = await t.page.evaluate(() =>
      [document, ...[...document.querySelectorAll("math-field")].map((m) => m.shadowRoot)]
        .filter(Boolean)
        .flatMap((root) => [...root.querySelectorAll("[aria-label]")])
        .map((e) => e.getAttribute("aria-label")),
    );
    assert.deepEqual(
      labels.filter((label) => /<[a-z]/i.test(label)),
      [],
    );
  });

  // B13 (WCAG 3.1.2): formelen i CAS-feltets navn og i MathLives `aria-live` leses på appens språk
  // (Speech Rule Engine, `src/cas/speech.ts`), også etter et språkbytte uten omlasting. Reglene
  // kommer fra eget bygg, og bare for språket som brukes.

  it("leser formelen i CAS-feltet på appens språk", async () => {
    const field = t.field();
    const sink = (what) =>
      field.evaluate((m, what) => {
        const sink = m.shadowRoot.querySelector(".ML__keyboard-sink");
        if (what === "label") return sink.getAttribute("aria-label");
        if (what === "value") return sink.textContent;
        return m.shadowRoot.querySelector("[role=status]").textContent;
      }, what);
    // Formelen står i verdien til tastemottakeren, slik SRE leser den (#116); navnet er Setikas alene.
    let last = "";
    const named = (pattern, what) =>
      t
        .until(async () => {
          await t.page.locator(".skip-link").focus();
          await new Promise((done) => setTimeout(done, 100));
          await field.click();
          // Et usynlig tegn står sist ved markøren, så NVDA ikke sier «blank» (#116).
          last = (await sink("value")).replace(/\u200b$/, "");
          return pattern.test(last) && !(await sink("label")).includes(":");
        }, what)
        .catch((error) => {
          throw new Error(`${error.message}; verdien var «${last}»`);
        });
    const loaded = () =>
      t.page.evaluate(() =>
        performance
          .getEntriesByType("resource")
          .map((e) => new URL(e.name))
          .map((u) => (u.origin === location.origin ? u.pathname.split("/").at(-1) : u.href)),
      );
    await field.evaluate((m) => m.setText("sqrt(x) + 1"));
    await named(/^kvadratroten av x slutt rot pluss 1$/, "navnet på bokmål");
    // Inn i roten bakfra: «x; end of …» fra MathLive blir «x; slutt på …». Tastene sendes på nytt
    // i hvert forsøk: under last kan de komme før MathLive har fokus i feltet, og da sier feltet
    // ingenting (én gang i S3 2026-12-21). End setter markøren tilbake, så hvert forsøk er likt.
    let live = "";
    await t
      .until(async () => {
        await t.page.keyboard.press("End");
        for (let i = 0; i < 3; i++) await t.page.keyboard.press("ArrowLeft");
        live = await sink("live");
        return /^x; slutt på /.test(live);
      }, "aria-live på bokmål")
      .catch((error) => {
        throw new Error(`${error.message}; teksten var «${live}»`);
      });
    assert.doesNotMatch(await sink("live"), /\b(of|start|end|deleted|selected)\b/);
    const files = await loaded();
    assert.deepEqual(
      files.filter((f) => /^https?:/.test(f)),
      [],
      "ingen forespørsel ut av domenet",
    );
    assert.ok(
      files.some((f) => /^nb-[\w-]+\.js$/.test(f)),
      `nb-reglene lastet: ${files.join(" ")}`,
    );
    assert.ok(!files.some((f) => /^nn-[\w-]+\.js$/.test(f)), "nn-reglene lastes ikke på bokmål");

    await t.language("nn");
    await named(/^kvadratrota av x slutt rot pluss 1$/, "navnet på nynorsk");
    await t.language("en");
    await named(/^the square root of x end root plus 1$/, "navnet på engelsk");
    await t.language("nb");
    await named(/^kvadratroten av x slutt rot pluss 1$/, "navnet på bokmål igjen");
    // Et kommandonavn er ett ord, ikke bokstaver med «ganger» mellom.
    await field.evaluate((m) => m.setText("Løs(x^2 = 4)"));
    await named(/^Løs av venstre parentes x kvadrat er lik 4 høyre parentes$/, "kommandonavnet");
    await field.evaluate((m) => m.setText("Derivert(x^2)"));
    await named(/^Derivert av venstre parentes x kvadrat høyre parentes$/, "en annen skrivemåte");
    // En funksjon i dokumentet leses som kall, som motoren regner den (`a(2)` er 3).
    await field.evaluate((m) => m.setText("a(2)"));
    // Uten definisjon er `a(2)` en feil (G4), og feltet leser det som står.
    await named(/^a venstre parentes 2 høyre parentes$/, "a uten definisjon er ingen funksjon");
    await t.casType("a(x) := x + 1");
    await field.evaluate((m) => m.setText("a(2)"));
    await named(/^a av 2$/, "a som funksjon er et kall");
  });
  // Skriver eleven før talereglene er lastet, får feltet verdien når de blir klare, uten at eleven
  // trykker en tast til eller flytter fokus (R2). Talereglene holdes igjen til teksten er skrevet;
  // mens de holdes, blir siden ikke ledig, så testen venter med nettleserens egne midler.
  it("gir feltet verdien når talereglene blir klare etter at eleven har skrevet (R2)", async () => {
    let release;
    const gate = new Promise((done) => (release = done));
    const hold = async (route) => {
      await gate;
      await route.fallback();
    };
    const sre = /\/sre[-.][^/]*\.js(\?|$)/;
    const value = () =>
      t.page.evaluate(
        () => document.activeElement?.shadowRoot?.querySelector(".ML__keyboard-sink")?.textContent,
      );
    await t.page.route(sre, hold);
    try {
      await t.page.reload();
      await t.page.waitForFunction(() => document.activeElement?.dataset?.casRow === "1");
      await t.page.waitForFunction(
        () =>
          document.activeElement?.shadowRoot?.querySelector(".ML__keyboard-sink") ===
          document.activeElement.shadowRoot.activeElement,
      );
      await t.page.keyboard.type("2+3");
      await t.page.waitForFunction(() => document.activeElement?.getValue?.() === "2+3");
      assert.equal(await value(), "", "talereglene er ikke klare");
    } finally {
      release();
      await t.page.unroute(sre, hold);
    }
    await t.page.waitForFunction(
      () =>
        document.activeElement?.shadowRoot?.querySelector(".ML__keyboard-sink")?.textContent ===
        "2 pluss 3\u200b",
    );
    assert.equal(await t.page.evaluate(() => document.activeElement?.dataset?.casRow), "1");
  });
  it("leser verdien i CAS-feltet uten LaTeX, XML-feil eller dobbelt svar (#116, #117, #118)", async () => {
    const field = t.field();
    // Feltet med fokus: etter pil opp er det radens felt, ikke inntastingen nederst.
    const state = () =>
      t.page.evaluate(() => {
        const m = document.activeElement;
        const sink = m.shadowRoot.querySelector(".ML__keyboard-sink");
        const selection = document.getSelection();
        return {
          label: sink.getAttribute("aria-label"),
          value: sink.textContent.replace(/\u200b$/, ""),
          raw: sink.textContent,
          caret:
            selection?.isCollapsed && sink.contains(selection.anchorNode)
              ? selection.anchorOffset
              : -1,
          live: m.shadowRoot.querySelector("[role=status]").textContent,
          selected: document.getSelection()?.toString() ?? "",
        };
      });
    const until = (check, what) => {
      let seen;
      return t
        .until(async () => check((seen = await state())), what)
        .catch((error) => {
          throw new Error(`${error.message}; ${JSON.stringify(seen)}`);
        });
    };
    const clean = ({ value, live, selected }) =>
      ![value, live, selected].some((text) => /\\|placeholder|error|\?/i.test(text));
    // #117: en tom plass leses som et ord, aldri som LaTeX eller nettleserens XML-feilside.
    await field.click();
    await t.page.keyboard.type("2/");
    await until(
      (s) => s.value === "tom plass" && s.selected === "tom plass" && clean(s),
      "tom plass",
    );
    // Et utvalg ut av brøken leses som hele formelen, ikke som tallet 23.
    await t.page.keyboard.type("3");
    await t.page.keyboard.press("Shift+Home");
    await until(
      (s) => s.value === "to tredje" && s.selected === "" && clean(s),
      "utvalget ut av brøken",
    );
    // Et utvalg på samme nivå er merket i verdien (markøren etter brøken).
    await t.page.keyboard.press("End");
    await t.page.keyboard.press("ArrowRight");
    await t.page.keyboard.press("Shift+Home");
    await until(
      (s) => s.selected === "to tredje" && s.value === "to tredje" && clean(s),
      "utvalget",
    );
    await t.page.keyboard.press("End");
    await t.page.keyboard.press("Enter");
    // #116: radens inntasting er verdien når pil opp henter den; navnet er uten formel.
    await announced(/^Rad \d+: brøk: teller 2, nevner 3/);
    await press("ArrowUp");
    await until(
      (s) => /^CAS-inntasting for rad \d+$/.test(s.label) && s.value === "to tredje" && clean(s),
      "verdien ved pil opp",
    );
    // #116: markøren står foran et usynlig tegn til slutt, ikke i slutten av teksten (der NVDA sier
    // «blank» ved venstre og høyre pil).
    await press("End");
    await until((s) => s.raw === "to tredje\u200b" && s.caret === 9, "tegnet ved markøren");
    // #118: bare kunngjøreren er live; svaret i raden og i kalkulatoren leses ikke en gang til.
    const live = await t.page.evaluate(() =>
      [...document.querySelectorAll("output, [role=status], [aria-live]")]
        .filter((e) => e.getAttribute("aria-live") !== "off" && !e.matches("[data-announcer]"))
        .filter((e) => e.textContent.trim() !== "")
        .map((e) => e.outerHTML.slice(0, 80)),
    );
    assert.deepEqual(live, [], "svaret står ikke i en live-region utenom kunngjøreren");
  });
  it("flytter fokus fra «Lukk» (ikke til body) når eksamensvarselet lukkes", {
    skip: EXAM_SKIP,
  }, async () => {
    await t.menu("Start eksamensmodus …");
    const ask = t.dialog("Starte eksamensmodus?");
    await ask.getByRole("textbox", { name: "Kandidatnummer" }).fill("1001");
    await ask.getByRole("button", { name: "Start eksamensmodus" }).click();
    await t.page.getByRole("region", { name: "Eksamensmodus" }).waitFor();
    await t.idle();
    await t.page.evaluate(() => window.dispatchEvent(new Event("blur")));
    await t.page.evaluate(() => window.dispatchEvent(new Event("focus")));
    const close = t.page.locator(".exam-warning").getByRole("button", { name: "Lukk" });
    await close.focus();
    await press("Enter");
    await t.page.locator(".exam-warning").waitFor({ state: "detached" });
    assert.notEqual(
      await t.page.evaluate(() => document.activeElement === document.body),
      true,
      "fokus falt til body",
    );
    await t.page.getByRole("region", { name: "Eksamensmodus" }).getByRole("button").click();
    await t
      .dialog("Avslutte eksamensmodus?")
      .getByRole("button", { name: "Avslutt eksamensmodus" })
      .click();
    await t.dialog("Eksamensmodus er avsluttet").waitFor();
  });

  it("gir formler og rader en opplest etikett fra motoren", async () => {
    await t.type("f(x) = x^2 - 1/2");
    await t.page
      .getByRole("math", { name: /f av x er lik x i andre minus brøk: teller 1, nevner 2/ })
      .first()
      .waitFor();
    assert.ok((await t.page.locator(".cas-row math").count()) > 0, "MathML finnes");
    // Med etiketten skjules MathML-en, så formelen ikke leses to ganger.
    await t.until(async () => {
      const labelled = t.page.locator('.cas-row .math[role="math"]');
      const hidden = await labelled.locator('math[aria-hidden="true"]').count();
      const shown = await labelled.locator('math:not([aria-hidden="true"])').count();
      return hidden > 0 && shown === 0;
    }, "MathML under en etikett er aria-hidden");
    // CAS leser opp raden med svaret («Rad 1: …»), ikke «Lagt til» som Utforsk.
    await announced(/Rad 1: f av x er lik/);
    const description = t.page.locator("#graphics-description");
    await t.until(
      async () => /Grafikkfeltet viser x fra .* 1 objekt/.test(await description.textContent()),
      "oppsummeringen",
    );
    // Rad 1 er funksjonen; regnestykket står på rad 2.
    const field = t.casField(2);
    await field.fill("sqrt(8)");
    await submit(field);
    await announced(/Rad 2: 2 ganger kvadratroten av 2|Rad 2: 2 kvadratroten av 2/);
  });

  // MathLive kaller flere deler «parent»; `aria-live` sier i stedet hvor markøren står (#36).
  it("sier hvilken del av formelen markøren går inn i og ut av (#36)", async () => {
    const field = t.field();
    const live = () =>
      field.evaluate((m) => m.shadowRoot.querySelector("[role=status]").textContent);
    const plain = async () => (await live()).replace(/[\s\u00a0\u202f]+/g, " ").trim();
    await field.click();
    await field.evaluate((m) => m.setText("2 + 3"));
    // Talereglene lastes etter oppstarten.
    await t.until(async () => {
      await t.page.keyboard.press("Home");
      await t.page.keyboard.press("ArrowRight");
      return (await plain()).startsWith("2");
    }, "talen");
    const reads = async (text, wanted) => {
      await field.evaluate((m, text) => m.setText(text), text);
      await field.click();
      await t.page.keyboard.press("End");
      const said = [];
      while (said.length < wanted.length) {
        await t.page.keyboard.press("ArrowLeft");
        said.push(await plain());
      }
      assert.deepEqual(said, wanted, text);
    };
    await reads("sqrt(x)", [
      "x; slutt på rotuttrykket",
      "start på rotuttrykket:",
      "ut av roten;start på feltet:",
    ]);
    await reads("abs(x)", [
      "x; slutt på tallverdien",
      "start på tallverdien:",
      "ut av tallverdien;start på feltet:",
    ]);
    await reads("sqrt(1/x)", [
      "1 delt på x slutt brøk; slutt på rotuttrykket",
      "x; slutt på nevneren",
      "start på nevneren:",
      "1; slutt på telleren",
      "start på telleren:",
      "ut av brøken;start på rotuttrykket:",
    ]);
    await t.language("en");
    await reads("abs(x)", ["x; end of absolute value", "start of absolute value:"]);
    await t.language("nb");
  });

  // Ugyldig MathML ga nettleserens XML-feilside som tale. Den stoppes i `speech.ts`, og formelen
  // leses; gammel tekst står ikke igjen i statusfeltet når feltet får nytt innhold (#156).
  it("leser ≠ og tomme plasser uten XML-feil, og tømmer statusfeltet for en ny rad (#156)", async () => {
    const field = t.field();
    const read = () =>
      field.evaluate((m) => ({
        value: m.shadowRoot.querySelector(".ML__keyboard-sink").textContent.replace(/\u200b$/, ""),
        live: m.shadowRoot.querySelector("[role=status]").textContent,
      }));
    await field.click();
    await field.evaluate((m) => {
      m.setValue("x\\ne2");
      m.focus();
    });
    let seen;
    await t
      .until(async () => {
        await t.page.keyboard.press("Home");
        await t.page.keyboard.press("End");
        seen = await read();
        return /^x .*lik 2$/.test(seen.value);
      }, "≠ leses")
      .catch((error) => {
        throw new Error(`${error.message}; ${JSON.stringify(seen)}`);
      });
    // MathLive har ingen tekst for ≠ alene, så tegnet leses av oss (#215).
    await t.page.keyboard.press("Home");
    await t.page.keyboard.press("ArrowRight");
    assert.match((await read()).live, /^x/);
    await t.page.keyboard.press("ArrowRight");
    assert.match((await read()).live, /^er ikke lik\s*$/);
    for (const latex of ["\\mathrm{eexp}(\\placeholder{})", "\\frac{2}{\\placeholder{}}"]) {
      await field.evaluate((m, latex) => m.setValue(latex), latex);
      for (const key of ["Home", "ArrowRight", "ArrowRight", "End", "ArrowLeft", "Shift+Home"]) {
        await t.page.keyboard.press(key);
        const { value, live } = await read();
        assert.doesNotMatch(`${value} ${live}`, /error|xml|\\/i, `${latex} ${key}`);
      }
    }
    await field.evaluate((m) => m.setText("1 + 1"));
    await field.click();
    await t.page.keyboard.press("End");
    await t.page.keyboard.press("ArrowLeft");
    assert.notEqual((await read()).live, "");
    await t.page.keyboard.press("Enter");
    await t.until(async () => (await t.casRows()).length === 1, "raden");
    await t.idle();
    assert.equal((await read()).live, "", "den forrige raden står ikke i statusfeltet");
  });

  it("leser := fra skjermtastaturet, overstrek og ≠, i feltet og ved markøren (#215)", async () => {
    const field = t.field();
    const read = async () => {
      const said = await field.evaluate((m) =>
        [".ML__keyboard-sink", "[role=status]"].map(
          (s) => m.shadowRoot.querySelector(s).textContent,
        ),
      );
      return said.map((text) => text.replace(/[\s\u200b\u00a0\u202f]+/g, " ").trim());
    };
    const show = async (latex, value) => {
      let seen;
      await t
        .until(async () => {
          await field.evaluate((m, latex) => {
            m.setValue(latex);
            m.focus();
          }, latex);
          await t.page.keyboard.press("Home");
          await t.page.keyboard.press("End");
          seen = await read();
          return seen[0] === value;
        }, `verdien «${value}»`)
        .catch((error) => {
          throw new Error(`${error.message}; ${JSON.stringify(seen)}`);
        });
    };
    /** Det som sies for hvert trykk på pil høyre fra starten. */
    const steps = async (count) => {
      await t.page.keyboard.press("Home");
      const said = [];
      while (said.length < count) {
        await t.page.keyboard.press("ArrowRight");
        said.push((await read())[1]);
      }
      return said;
    };
    for (const [language, assign, bar, unequal, end, deleted] of [
      ["nn", "kolon er lik", "strek", "er ikkje lik", "slutt på feltet", "sletta"],
      ["en", "colon equals", "bar", "is not equal to", "end of mathfield", "deleted"],
      ["nb", "kolon er lik", "strek", "er ikke lik", "slutt på feltet", "slettet"],
    ]) {
      await t.language(language);
      await show("b\\coloneqq2", `b ${assign} 2`);
      assert.deepEqual(await steps(3), ["b", assign, `2; ${end}`], language);
      for (let i = 0; i < 2; i++) await t.page.keyboard.press("Shift+ArrowLeft");
      // MathLive kunngjør ikke utvalget her; skjermleseren leser det som feltets verdi.
      assert.equal((await read())[0], `${assign} 2`, language);
      await steps(2);
      await t.page.keyboard.press("Backspace");
      assert.deepEqual(await read(), ["b 2", `${deleted}: ${assign}`], language);
      await show("x\\ne2", `x ${unequal} 2`);
      assert.deepEqual(await steps(3), ["x", unequal, `2; ${end}`], language);
      await show("\\overline{7}", `7 ${bar}`);
      await t.page.keyboard.press("Shift+Home");
      assert.equal((await read())[0], `7 ${bar}`, language);
    }
  });

  // Feltet som får fokus, leser inntastingen selv (B15); kunngjøringen sier radnummeret og svaret
  // (V5), og ingenting når svaret bare gjentar inntastingen.
  it("leser svaret når piltastene går mellom radene", async () => {
    await t.type("1/3 + 1/4");
    await t.type("2^3");
    await t.type("b := 5");
    await announced(/^Rad 3: /);
    // Fra inntastingen nederst opp til rad 3, 2 og 1.
    await t.casFocus(4);
    await recordSaid();
    await press("ArrowUp");
    await focusIs(/^CAS-inntasting for rad 3$/, "rad 3");
    await afterAnnouncements();
    assert.deepEqual(await saidSoFar(), [], "definisjonen er lest av feltet");
    await press("ArrowUp");
    await announced(/^Rad 2: er lik 8$/);
    await press("ArrowUp");
    await announced(/^Rad 1: er lik brøk: teller 7, nevner 12$/);
    // Går eleven fort, leses raden en stopper på, ikke de en går forbi.
    await press("ArrowDown");
    await focusIs(/^CAS-inntasting for rad 2$/, "rad 2");
    await press("ArrowDown");
    await focusIs(/^CAS-inntasting for rad 3$/, "rad 3");
    await press("ArrowUp");
    await announced(/^Rad 2: er lik 8$/);
  });

  // En rad som får nytt svar uten Enter på den, leses med radnummeret av kunngjøreren, siden svaret
  // i raden ikke er en live-region (B15, R1, V6). Raden Enter regnet ut, leses først.
  it("leser svar som endres uten Enter på raden: svarform, andre rader, angre (R1, V6)", async () => {
    await t.type("f(x) := x + 1");
    await t.type("f(2)");
    await t.type("1/3");
    await announced(/^Rad 3: /);
    // Svarformen byttes med knappen på raden.
    await t.casLine(3).locator(".cas-form").click();
    await announced(/^Rad 3: er omtrent lik 0\.333$/);
    // En annen rad endres: raden som avhenger av den, leses etter den.
    await t.casField(1).fill("f(x) := x + 5");
    await submit(t.casField(1));
    await announced(/^Rad 1: f av x er lik x pluss 5\. Rad 2: er lik 7$/);
    // Flere enn tre rader med nytt svar gir antallet.
    await t.type("f(3)");
    await t.type("f(4)");
    await t.type("f(5)");
    await announced(/^Rad 6: /);
    await t.casField(1).fill("f(x) := x + 7");
    await submit(t.casField(1));
    await announced(/^Rad 1: f av x er lik x pluss 7\. 4 rader fikk nytt svar$/);
    // Angre leser raden som ble endret, og så følgene.
    await t.page.getByRole("button", { name: "Angre", exact: true }).click();
    await announced(/^Rad 1: f av x er lik x pluss 5\. 4 rader fikk nytt svar$/);
  });

  // Sa pil opp ingenting (svaret gjentar inntastingen, V5), er raden likevel den sist leste, og et
  // bytte av svarform leser den igjen (#146). Et bytte som ikke endret noen rad, gjør ikke neste
  // svarendring stille (R1).
  it("leser raden etter et bytte også når pil opp bare lot feltet lese (V5, #146, R1)", async () => {
    const choose = async (name, label) => {
      await t.menu("Innstillinger …");
      const box = t.dialog("Innstillinger");
      await box.getByRole("tab", { name: "Regning" }).click();
      await box.getByRole("combobox", { name, exact: true }).selectOption({ label });
      await box.getByRole("button", { name: "Bruk", exact: true }).click();
      await t.closed(box);
    };
    await t.type("1/3");
    await t.type("2^3");
    await announced(/^Rad 2: 8$/);
    await t.casFocus(3);
    await press("ArrowUp");
    await announced(/^Rad 2: er lik 8$/);
    await press("ArrowUp");
    await focusIs(/^CAS-inntasting for rad 1$/, "rad 1");
    await afterAnnouncements();
    await recordSaid();
    await choose("Svar som", "Desimal");
    await saidAgain(/^Rad 1: .*0\.333$/, "rad 1 med desimalsvaret");
    // Vinkelenheten endrer ingen av radene; svarformknappen leses fortsatt.
    await choose("Vinkelenhet", "Grader overalt");
    await afterAnnouncements();
    await recordSaid();
    await t.casLine(1).locator(".cas-form").click();
    await saidAgain(/^Rad 1: /, "rad 1 etter svarformknappen");
  });

  // Glideren sier verdien selv. Rader som avhenger av den, leses først når den står stille, ikke
  // for hvert steg (V6); ingen strøm av kunngjøringer.
  it("leser raden som følger en glider én gang når glideren står stille (V6)", async () => {
    await t.casTypeWithSliders("f(x) := a x");
    await t.type("f(2)");
    await announced(/^Rad 2: /);
    const slider = t.casLine(1).getByRole("slider", { name: "Glider a" });
    await slider.waitFor();
    await recordSaid();
    await slider.focus();
    for (let i = 0; i < 6; i++) await t.page.keyboard.press("ArrowRight");
    await afterAnnouncements();
    // Stegene slås sammen (400 ms i `announce`); under last kan det bli mer enn én kunngjøring,
    // men aldri én per steg.
    const said = await saidSoFar();
    assert.ok(said.length >= 1 && said.length < 6, JSON.stringify(said));
    assert.match(said.at(-1), /^Rad 2: er lik /);
  });

  // Raden til et punkt som dras, får ny inntasting for hvert steg. Teksten til den lages først når
  // punktet slippes, og bare én gang.
  it("leser raden til et punkt som dras én gang, når punktet slippes", async () => {
    await t.type("A = (0, 0)");
    await t.type("2 + 3");
    await afterAnnouncements();
    await recordSaid();
    let asked = 0;
    const count = (r) => (asked += r.postDataJSON?.()?.command === "a11y_row" ? 1 : 0);
    t.page.on("request", count);
    try {
      const from = await t.screen(0, 0);
      const to = await t.screen(2, 1);
      await t.page.mouse.move(...from);
      await t.idle();
      await t.page.mouse.down();
      await t.idle();
      for (let i = 1; i <= 4; i++) {
        await t.page.mouse.move(...from.map((v, a) => v + ((to[a] - v) * i) / 4));
        await t.idle();
      }
      assert.equal(asked, 0, "talen hentes ikke mens punktet dras");
      await t.page.mouse.up();
      await saidAgain(/^Rad 1: .*2.*1/, "raden etter slippet");
    } finally {
      t.page.off("request", count);
    }
    await afterAnnouncements();
    assert.equal((await saidSoFar()).length, 1, JSON.stringify(await saidSoFar()));
    assert.equal(asked, 1);
    // Angre er ikke et drag: raden leses igjen, der punktet sto.
    await recordSaid();
    await t.page.getByRole("button", { name: "Angre", exact: true }).click();
    await saidAgain(/^Rad 1: .*0.*0/, "raden etter angre");
  });

  // En rad som får ny inntasting uten Enter i feltet («Sjekk i stedet», angre), leses med
  // inntastingen, også når den ikke var raden sist lest; og bare én gang (K1).
  it("leser raden som skrives om uten Enter i feltet: sjekk og angre (K1)", async () => {
    await t.type("1/3 + 1/4 = 7/12");
    await t.type("a := 2");
    await t.type("a + 1");
    await announced(/^Rad 3: /);
    await recordSaid();
    await t
      .casLine(1)
      .getByRole("button", { name: /^Sjekk i stedet om / })
      .click();
    await saidAgain(/^Rad 1: .*sann$/, "rad 1 med svaret sann");
    await t.casField(2).fill("a := 5");
    await submit(t.casField(2));
    await announced(/^Rad 2: a er lik 5\. Rad 3: er lik 6$/);
    // Pil opp fra feltet nederst gjør rad 3 til den sist leste.
    await t.casFocus(4);
    await press("ArrowUp");
    await announced(/^Rad 3: er lik 6$/);
    await afterAnnouncements();
    await recordSaid();
    await t.page.getByRole("button", { name: "Angre", exact: true }).click();
    await saidAgain(/^Rad 2: a er lik 2\. Rad 3: er lik 3$/, "rad 2 og følgen etter angre");
    await afterAnnouncements();
    const said = await saidSoFar();
    assert.ok(!said.some((s) => /Rad 3: a pluss 1/.test(s)), JSON.stringify(said));
  });

  // En rad med et utkast eleven ikke har sendt, viser ikke svaret; da leses det heller ikke (K2).
  it("leser ikke svaret til en rad med et utkast uten Enter (K2)", async () => {
    await t.type("f(x) := x + 1");
    await t.type("f(2)");
    await announced(/^Rad 2: /);
    await t.casField(2).fill("f(9)");
    await t.casField(1).fill("f(x) := x + 5");
    await recordSaid();
    await submit(t.casField(1));
    await saidAgain(/^Rad 1: f av x er lik x pluss 5/, "rad 1");
    await afterAnnouncements();
    const said = await saidSoFar();
    assert.ok(!said.some((s) => /Rad 2/.test(s)), JSON.stringify(said));
  });

  // Feilen i en rad som endres av en annen rad, leses av kunngjøreren, ikke en gang til av raden (K3).
  it("leser feilen i en annen rad én gang (K3)", async () => {
    await t.type("a := 2");
    await t.type("1/a");
    await announced(/^Rad 2: /);
    await t.casField(1).fill("a := 0");
    await submit(t.casField(1));
    await announced(/^Rad 1: a er lik 0\. Rad 2: .+/);
    const error = t.casLine(2).locator(".error");
    await error.waitFor();
    const live = await error.evaluate(
      (e) => !!e.closest('[role="status"], [role="alert"], [aria-live]:not([aria-live="off"])'),
    );
    assert.equal(live, false, "feilen i raden er ikke en live-region");
  });

  // Talen til rad 2 holdes igjen til eleven står i feltet nederst, så testen ikke avhenger av hvor
  // fort maskinen er. Mens kallet holdes, blir grensesnittet ikke ledig: bare `casFocus` og tastene,
  // ikke `t.idle`/`t.until`. Hvert felt ventes klart før neste tast; tastene går til MathLives
  // tastemottaker, som får fokus litt etter feltet, og en tast før det går tapt (#145).
  it("leser ikke raden eleven alt har forlatt", async () => {
    await t.type("1/3 + 1/4");
    await t.type("2^3");
    await announced(/^Rad 2: 8$/);
    await t.page.evaluate(() => {
      const node = document.querySelector("[data-announcer]");
      window.__said = [];
      new MutationObserver(() => window.__said.push(node.textContent)).observe(node, {
        childList: true,
        characterData: true,
        subtree: true,
      });
    });
    await t.casFocus(1);
    await t.idle();
    let release;
    let asked;
    const gate = new Promise((done) => (release = done));
    const speaking = new Promise((done) => (asked = done));
    const hold = async (route) => {
      if (JSON.parse(route.request().postData() ?? "{}").command !== "a11y_row")
        return route.fallback();
      asked();
      await gate;
      await route.fallback();
    };
    await t.page.route("**/rpc", hold);
    try {
      await t.page.keyboard.press("ArrowDown");
      await Promise.race([
        speaking,
        new Promise((_, failed) =>
          setTimeout(() => failed(new Error("talen til rad 2 ble aldri bedt om")), 30_000),
        ),
      ]);
      await t.casFocus(2);
      await t.page.keyboard.press("ArrowDown");
      await t.casFocus(3);
    } finally {
      release();
      await t.page.unroute("**/rpc", hold);
    }
    await focusIs(/^CAS-inntasting for rad 3$/, "inntastingen nederst");
    // Talen er laget (`focusIs` venter til grensesnittet er ledig). En kunngjøring venter 400 ms i
    // en tidtaker i siden; en tidtaker satt etter den, i samme side, går alltid etter, uansett last.
    await t.page.evaluate(
      () => new Promise((done) => setTimeout(() => requestAnimationFrame(() => done()), 800)),
    );
    assert.deepEqual((await t.page.evaluate(() => window.__said)).filter(Boolean), []);
  });

  // Slettes en rad mens kunngjøringen venter i tidtakeren sin, flytter radene seg (#214).
  it("sier det nye radnummeret når en rad over slettes før svaret er lest (#214)", async () => {
    for (const text of ["7 + 7", "a := 2", "a + 1", "a + 5"]) await t.type(text);
    await afterAnnouncements();
    /** Endre glideren, slett rad `row` før kunngjøringen kommer, og gi det som ble sagt. */
    const change = async (value, slider, row) => {
      await recordSaid();
      // Kunngjøringen holdes til raden er slettet, så rekkefølgen er fast.
      await t.page.evaluate(() => {
        window.realTimeout = window.setTimeout;
        window.setTimeout = (run, ms = 0, ...rest) =>
          window.realTimeout(run, ms === 400 ? 2500 : ms, ...rest);
      });
      await t.casLine(slider).getByRole("slider", { name: "Glider a" }).fill(value);
      const before = (await t.casRows()).length;
      await t.idle();
      await t.page.getByRole("button", { name: `Slett rad ${row}`, exact: true }).click();
      await t.until(async () => (await t.casRows()).length === before - 1, "raden er slettet");
      await t.page.evaluate(() => {
        window.setTimeout = window.realTimeout;
      });
      await t.until(async () => (await saidSoFar()).length > 0, "kunngjøringen");
      return (await saidSoFar()).join(" ");
    };
    const moved = await change("3", 2, 1);
    assert.match(moved, /Rad 2: er lik 4\b.*Rad 3: er lik 8\b/);
    assert.doesNotMatch(moved, /Rad 4/);
    // Svaret til raden som slettes, faller bort; det andre leses fortsatt.
    const rest = await change("4", 1, 2);
    assert.match(rest, /Rad 2: er lik 9\b/);
    assert.doesNotMatch(rest, /er lik 5\b|Rad 3/);
  });

  // Svaret på Enter har samme ventetid, og følger raden på samme måte (#214).
  it("leser svaret på Enter med det nye radnummeret, og ikke når raden er slettet (#214)", async () => {
    for (const text of ["7 + 7", "1 + 1"]) await t.type(text);
    await afterAnnouncements();
    /** Regn ut radene `add`, slett rad `row` før kunngjøringen kommer, og gi det som ble sagt. */
    const removed = async (add, row) => {
      await recordSaid();
      // Kunngjøringen holdes til raden er slettet, så rekkefølgen er fast.
      await t.page.evaluate(() => {
        window.realTimeout = window.setTimeout;
        window.setTimeout = (run, ms = 0, ...rest) =>
          window.realTimeout(run, ms === 400 ? 2500 : ms, ...rest);
      });
      for (const text of add) await t.type(text);
      const before = (await t.casRows()).length;
      await t.page.getByRole("button", { name: `Slett rad ${row}`, exact: true }).click();
      await t.until(async () => (await t.casRows()).length === before - 1, "raden er slettet");
      await t.page.evaluate(() => {
        window.setTimeout = window.realTimeout;
      });
      await t.until(async () => (await saidSoFar()).length > 0, "kunngjøringen");
      return (await saidSoFar()).join(" ");
    };
    const moved = await removed(["2 + 3"], 1);
    assert.match(moved, /Rad 2: 5\b/);
    assert.doesNotMatch(moved, /Rad 3/);
    // Svaret til raden som slettes, faller bort; det andre leses fortsatt.
    const rest = await removed(["3 + 3", "4 + 4"], 3);
    assert.match(rest, /Rad 3: 8\b/);
    assert.doesNotMatch(rest, /: 6\b|Rad 4/);
  });

  // NVDA i Edge tier når teksten i kunngjøreren er den samme som sist, selv om den ble tømt (#204).
  it("leser den samme raden igjen med en tekst som er ny for skjermleseren (#204)", async () => {
    const said = () => t.page.locator("[data-announcer]").textContent();
    await t.type("1 + 1");
    await announced(/^Rad 1: /);
    await t.casFocus(2);
    const read = [];
    for (let time = 0; time < 3; time++) {
      await recordSaid();
      await press("ArrowUp");
      await saidAgain(/^Rad 1: er lik 2$/, "raden er lest");
      read.push(await said());
      await press("ArrowDown");
      await afterAnnouncements();
    }
    assert.notEqual(read[0], read[1]);
    assert.notEqual(read[1], read[2]);
  });

  // Et bytte av avrunding gir nye svar; skjermleseren skal ikke stå med det gamle (#146).
  it("leser raden på nytt med det nye svaret når avrundingen byttes (#146)", async () => {
    const said = () => t.page.locator("[data-announcer]").textContent();
    await t.type("1 + 1");
    await t.type("123456.789*2");
    await announced(/^Rad 2: /);
    assert.doesNotMatch(await said(), /246913\.578/);
    // Etter Enter står eleven i feltet nederst; raden som sist ble lest, leses igjen, og bare den.
    await rounding("Antall desimaler", "3");
    await announced(/^Rad 2: .*246913\.578/);
    assert.doesNotMatch(await said(), /Rad 1/);
    // Med piltastene til rad 2, og tilbake til standard.
    await t.casFocus(3);
    await press("ArrowUp");
    await announced(/^Rad 2: .*er lik 246913\.578$/);
    await rounding("Standard (3 desimaler)");
    await announced(/^Rad 2: .*er omtrent lik 2\.47 ganger 10 i femte$/);
  });

  // Det er byttet av avrunding som leser raden igjen, ikke en senere endring av svaret (#146).
  it("leser ikke raden igjen når svaret endres etter et bytte som ikke endret det (#146)", async () => {
    await t.type("a := 2");
    await announced(/^Rad 1: /);
    await recordSaid();
    await rounding("Antall desimaler", "3");
    await afterAnnouncements();
    assert.deepEqual(await saidSoFar(), [], "avrundingen endret ikke svaret");
    await t.casLine(1).getByRole("slider", { name: "Glider a" }).fill("3");
    await t.until(async () => /3/.test(await t.casLine(1).innerText()), "raden viser a = 3");
    await afterAnnouncements();
    assert.deepEqual(await saidSoFar(), []);
  });

  // Går eleven videre mens det nye svaret lages, også til det tomme feltet nederst, leses ikke
  // raden eleven forlot. Talen holdes igjen til eleven står der, så rekkefølgen er fast (#146).
  it("leser ikke raden igjen etter et bytte når eleven alt har gått videre (#146)", async () => {
    await t.type("123456.789*2");
    await announced(/^Rad 1: /);
    await t.casFocus(2);
    // Lesingen ved pil opp er lik den etter Enter (V5), så det er en ny kunngjøring som ventes.
    await recordSaid();
    await press("ArrowUp");
    await saidAgain(/^Rad 1: er omtrent lik/, "pil opp til rad 1");
    await recordSaid();
    let release;
    let asked;
    const gate = new Promise((done) => (release = done));
    const speaking = new Promise((done) => (asked = done));
    const hold = async (route) => {
      if (JSON.parse(route.request().postData() ?? "{}").command !== "a11y_row")
        return route.fallback();
      asked();
      await gate;
      await route.fallback();
    };
    await t.page.route("**/rpc", hold);
    try {
      await rounding("Antall desimaler", "3", { idle: false });
      await Promise.race([
        speaking,
        new Promise((_, failed) =>
          setTimeout(() => failed(new Error("talen til rad 1 ble aldri bedt om")), 30_000),
        ),
      ]);
      await t.casFocus(1);
      await t.page.keyboard.press("ArrowDown");
      await t.casFocus(2);
    } finally {
      release();
      await t.page.unroute("**/rpc", hold);
    }
    await focusIs(/^CAS-inntasting for rad 2$/, "inntastingen nederst");
    await afterAnnouncements();
    assert.deepEqual(await saidSoFar(), []);
  });

  // En kunngjøring som alt venter i tidtakeren sin, fjernes når eleven går videre (B29). Siden
  // holder tidtakerne på 400 ms igjen, så rekkefølgen er fast (#145).
  it("fjerner lesingen av en rad som venter, når eleven går videre", async () => {
    await t.type("1/3 + 1/4");
    await t.type("2^3");
    await announced(/^Rad 2: 8$/);
    await recordSaid();
    await t.casFocus(1);
    await t.idle();
    await t.page.evaluate(() => {
      window.__held = [];
      window.__setTimeout = window.setTimeout;
      window.setTimeout = (run, ms, ...rest) =>
        ms === 400 ? (window.__held.push(run), 0) : window.__setTimeout(run, ms, ...rest);
    });
    try {
      await t.page.keyboard.press("ArrowDown");
      // Lesingen av rad 2 er laget og venter.
      await t.page.waitForFunction(() => window.__held.length > 0, null, { timeout: 30_000 });
      await t.casFocus(2);
      await t.page.keyboard.press("ArrowDown");
      await t.casFocus(3);
      await focusIs(/^CAS-inntasting for rad 3$/, "inntastingen nederst");
    } finally {
      await t.page.evaluate(() => {
        window.setTimeout = window.__setTimeout;
        for (const run of window.__held) run();
      });
    }
    await afterAnnouncements();
    assert.deepEqual(await saidSoFar(), []);
  });

  // En lesing som ble fjernet før den ble sagt, er ikke raden eleven sist hørte (#146). Siden holder
  // tidtakerne på 400 ms igjen, så rekkefølgen er fast.
  it("leser ikke en rad eleven aldri fikk høre, når avrundingen byttes", async () => {
    await t.type("1 + 1");
    await t.type("123456.789*2");
    await t.casFocus(2);
    await press("ArrowUp");
    await announced(/^Rad 1: .*er lik 2$/);
    await t.casFocus(1);
    await t.idle();
    await t.page.evaluate(() => {
      window.__held = [];
      window.__setTimeout = window.setTimeout;
      window.setTimeout = (run, ms, ...rest) =>
        ms === 400 ? (window.__held.push(run), 0) : window.__setTimeout(run, ms, ...rest);
    });
    try {
      await t.page.keyboard.press("ArrowDown");
      // Lesingen av rad 2 er laget og venter.
      await t.page.waitForFunction(() => window.__held.length > 0, null, { timeout: 30_000 });
      await t.casFocus(2);
      await t.page.keyboard.press("ArrowDown");
      await t.casFocus(3);
      await focusIs(/^CAS-inntasting for rad 3$/, "inntastingen nederst");
    } finally {
      await t.page.evaluate(() => {
        window.setTimeout = window.__setTimeout;
        for (const run of window.__held) run();
      });
    }
    await afterAnnouncements();
    await recordSaid();
    await rounding("Antall desimaler", "3");
    await afterAnnouncements();
    assert.deepEqual(await saidSoFar(), []);
  });

  // Som over, og en rad settes inn over mens lesingen venter: raden som aldri ble lest, og den som
  // ble det, følger begge med (#169).
  it("leser ikke en ulest rad etter at en rad er satt inn over den", async () => {
    await t.type("1 + 1");
    await t.type("5 + 5");
    await t.type("123456.789*2");
    await t.rpc("cas_delete", { row: 2 });
    await t.reload();
    await t.casFocus(2);
    await press("ArrowUp");
    await announced(/^Rad 1: .*er lik 2$/);
    await t.casFocus(1);
    await t.idle();
    await t.page.evaluate(() => {
      window.__held = [];
      window.__setTimeout = window.setTimeout;
      window.setTimeout = (run, ms, ...rest) =>
        ms === 400 ? (window.__held.push(run), 0) : window.__setTimeout(run, ms, ...rest);
    });
    try {
      await t.page.keyboard.press("ArrowDown");
      await t.page.waitForFunction(() => window.__held.length > 0, null, { timeout: 30_000 });
      await t.page.getByRole("button", { name: "Angre", exact: true }).click();
      await t.page.waitForFunction(() => document.querySelectorAll(".cas-row").length === 3);
      await t.casFocus(4);
      await focusIs(/^CAS-inntasting for rad 4$/, "inntastingen nederst");
    } finally {
      await t.page.evaluate(() => {
        window.setTimeout = window.__setTimeout;
        for (const run of window.__held) run();
      });
    }
    await afterAnnouncements();
    await recordSaid();
    await rounding("Antall desimaler", "3");
    await afterAnnouncements();
    assert.deepEqual(await saidSoFar(), []);
  });

  it("har deloppgaven i navnet til merkeraden", async () => {
    await t.casTypeAll("a)", "2 + 3");
    await t.casFocus(2);
    await press("ArrowUp");
    await focusIs(/^CAS-inntasting for rad 1, Deloppgave a\)$/, "merkeraden");
  });

  it("leser hintet under svaret, etter Enter og ved piltastene", async () => {
    await t.type("2e-1");
    await announced(/^Rad 1: .*\. .*e-notasjon er en tierpotens/);
    await t.casType("(1200 + 0,45*x)/x");
    await announced(/^Rad 2: .*\. Tolket som et par\. Mente du 0\.45\?/);
    await t.casFocus(3);
    await recordSaid();
    await press("ArrowUp");
    // Feltet leser inntastingen (V5); kunngjøringen har svaret, feilen og hintet, uten inntastingen.
    await saidAgain(
      /^Rad 2: (?!.*1200).*Tolket som et par\. Mente du 0\.45\?/,
      "hintet ved pil opp",
    );
  });
}

// Visning.

/** Kontrasten mellom to farger slik nettleseren gir dem (`tokens` normaliserer til `rgb(...)`). */
function contrast(a, b) {
  const luminance = (color) => {
    const numbers = color.match(/-?[\d.]+/g)?.map(Number);
    assert.ok(numbers && numbers.length >= 3, `ukjent farge: ${color}`);
    const scale = color.startsWith("color(") ? 1 : 255;
    const [r, g, bl] = numbers.slice(0, 3).map((v) => {
      const c = v / scale;
      return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * bl;
  };
  const [high, low] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (high + 0.05) / (low + 0.05);
}

const tokens = (names) =>
  t.page.evaluate((names) => {
    const css = getComputedStyle(document.documentElement);
    // Stilarket kan skrive fargen kort (`#fff`, minifisert) eller som uttrykk; nettleseren løser den opp.
    const probe = document.body.appendChild(document.createElement("span"));
    const resolved = Object.fromEntries(
      names.map((n) => {
        probe.style.color = "";
        probe.style.color = css.getPropertyValue(`--${n}`).trim();
        return [n, getComputedStyle(probe).color];
      }),
    );
    probe.remove();
    return resolved;
  }, names);

function visualTests() {
  for (const theme of ["light", "dark"]) {
    for (const more of [false, true]) {
      it(`har nok kontrast på objektfarger og fokusring (${theme}${more ? ", høy kontrast" : ""})`, async () => {
        await t.emulateMedia({ colorScheme: theme, contrast: more ? "more" : "no-preference" });
        const objects = [1, 2, 3, 4, 5, 6].map((n) => `obj-${n}`);
        const other = ["ink", "muted", "axis", "axis-label", "geo-ink", "geo-dependent", "focus"];
        const found = await tokens([
          ...objects,
          ...other,
          "surface",
          "panel",
          "accent-soft",
          "bar",
        ]);
        // Objektfargene bærer også etiketter, så de skal holde kravet til tekst.
        for (const name of [...objects, "ink", "muted", "axis-label", "geo-ink", "geo-dependent"]) {
          for (const back of ["surface", "panel"]) {
            const ratio = contrast(found[name], found[back]);
            assert.ok(ratio >= (more ? 7 : 4.5), `${name} mot ${back}: ${ratio.toFixed(2)}`);
          }
        }
        // Tokenene de nye flatene bruker direkte, følger også «Mer kontrast».
        if (more) {
          const text = ["blekk", "blekk-dempet", "algebra", "graf", "geometri", "matte", "fysikk"];
          const now = await tokens([...text, "linje", "kontur", "flate", "papir", "matte-flate"]);
          for (const back of ["flate", "papir"]) {
            for (const name of text) {
              const ratio = contrast(now[name], now[back]);
              assert.ok(ratio >= 7, `${name} mot ${back}: ${ratio.toFixed(2)}`);
            }
            for (const name of ["linje", "kontur"]) {
              const ratio = contrast(now[name], now[back]);
              assert.ok(ratio >= 4.5, `${name} mot ${back}: ${ratio.toFixed(2)}`);
            }
          }
          assert.ok(contrast(now.blekk, now["matte-flate"]) >= 7, "teksten på et valgt felt");
          assert.equal(new Set(objects.map((name) => found[name])).size, objects.length);
        }
        // Aksene og aksenavnene i 3D tegnes i --axis (blekk, A42); stilarket lastes sammen med 3D-visningen.
        await t.app("3D");
        await t.page.locator(".space canvas").waitFor();
        for (const [name, value] of Object.entries(await tokens(["axis"]))) {
          const ratio = contrast(value, found.surface);
          assert.ok(ratio >= 4.5, `${name}: ${ratio.toFixed(2)}`);
        }
        for (const back of ["surface", "panel", "accent-soft"]) {
          const ratio = contrast(found.focus, found[back]);
          assert.ok(ratio >= 3, `fokusringen mot ${back}: ${ratio.toFixed(2)}`);
        }
        assert.ok(contrast(found.focus, found.bar) >= 3, "fokusringen i topplinjen");
        await t.emulateMedia({ colorScheme: "light", contrast: "no-preference" });
      });
    }
  }

  it("består axe også med høy kontrast", async () => {
    for (const theme of ["light", "dark"]) {
      await t.emulateMedia({ colorScheme: theme, contrast: "more" });
      await SCENARIOS["CAS med figur"](`${theme} høy kontrast: CAS med figur`);
      await t.reset();
    }
    await t.emulateMedia({ colorScheme: "light", contrast: "no-preference" });
  });

  for (const [width, height] of [
    [640, 400],
    [320, 640],
  ]) {
    it(`taper ikke innhold ved ${width} × ${height} (forstørret visning)`, async () => {
      await t.page.setViewportSize({ width, height });
      await seed(["f(x) = x^2 - 3", "A = (1, 2)"]);
      // Regnearkets rutenett og grafikken er todimensjonalt innhold (unntatt i WCAG 1.4.10); siden
      // rundt skal likevel ikke rulle sidelengs.
      for (const name of ["2D", "Sannsynlighet", "Kalkulator", "3D", "Regneark", "Python"]) {
        await t.app(name);
        const over = await t.page.evaluate(
          () => document.scrollingElement.scrollWidth - window.innerWidth,
        );
        assert.ok(over <= 1, `${name}: ${over} px vannrett rulling`);
        const panels = t.page.locator(".workspace > .panel");
        // To paneler deler høyden eller bredden (D405): grafikken har minst 160 px og panelet med
        // feltet minst 240. Alene har panelet minst 300.
        const shared = (await panels.count()) > 1;
        for (let i = 0; i < (await panels.count()); i++) {
          await panels.nth(i).scrollIntoViewIfNeeded();
          const box = await panels.nth(i).boundingBox();
          const graphics = await panels.nth(i).evaluate((e) => /panel-graphics/.test(e.className));
          const least = shared ? (graphics ? 160 : 240) : 300;
          assert.ok(
            box.height >= least && box.x >= -1 && box.x + box.width <= width + 1,
            `${name}: panel ${i}`,
          );
        }
      }
      await t.menu("Innstillinger …");
      const box = await t.dialog("Innstillinger").boundingBox();
      assert.ok(
        box.x >= 0 && box.x + box.width <= width && box.height <= height,
        "dialogen får plass",
      );
    });
  }

  // WCAG 1.4.12 (B10): tekstavstanden fra kriteriet skal ikke kutte tekst i noen visning.
  it("kutter ikke tekst med økt tekstavstand", async () => {
    await t.page.setViewportSize({ width: 1280, height: 800 });
    await seed(["f(x) = x^2 - 3", "A = (1, 2)"]);
    await t.page.addStyleTag({
      content: `* { line-height: 1.5 !important; letter-spacing: 0.12em !important;
        word-spacing: 0.16em !important; } p { margin-bottom: 2em !important; }`,
    });
    const clipped = () =>
      t.page.evaluate(() =>
        [...document.querySelectorAll("button, a, label, h1, h2, h3, h4, p, li, span, b, strong")]
          .filter((e) => {
            if (
              !e.offsetParent ||
              ![...e.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim())
            )
              return false;
            const style = getComputedStyle(e);
            const hides = /hidden|clip/.test(style.overflowX + style.overflowY);
            return (
              hides &&
              // Visuelt skjult med vilje (1 px), for skjermlesere.
              e.getBoundingClientRect().width > 1 &&
              !e.closest(".tips") &&
              (e.scrollWidth > e.clientWidth + 1 || e.scrollHeight > e.clientHeight + 1)
            );
          })
          .map(
            (e) =>
              `${e.tagName.toLowerCase()}.${e.className}: ${e.textContent.trim().slice(0, 30)}`,
          ),
      );
    const found = [];
    for (const name of ["2D", "Sannsynlighet", "Kalkulator", "3D", "Regneark", "Python"]) {
      await t.app(name);
      found.push(...(await clipped()).map((e) => `${name}: ${e}`));
    }
    assert.deepEqual([...new Set(found)], []);
  });

  it("skiller objekter med mønster som standard, og kan slås av", async () => {
    const choice = async () => {
      await t.menu("Innstillinger …");
      const box = t.dialog("Innstillinger");
      await box.getByRole("tab", { name: "Lesing og syn" }).click();
      return {
        box,
        toggle: box.getByRole("switch", { name: "Skill objekter med mønster og form" }),
      };
    };
    let { box, toggle } = await choice();
    assert.equal(await toggle.getAttribute("aria-checked"), "true");
    await toggle.click();
    await box.getByRole("button", { name: "Bruk", exact: true }).click();
    await t.closed(box);
    await t.reload();
    ({ box, toggle } = await choice());
    assert.equal(await toggle.getAttribute("aria-checked"), "false");
    await box.getByRole("button", { name: "Avbryt", exact: true }).click();
    await t.closed(box);
  });

  it("beholder elevens prikkede og heltrukne grafer med mønstre på", async () => {
    await t.casTypeAll("f(x) := x", "g(x) := x+1");
    const f = await t.named("f");
    const g = await t.named("g");
    await t.rpc("update_object", { ids: [f.id], patch: { dash: "dotted" } });
    await t.rpc("update_object", { ids: [g.id], patch: { dash: "solid" } });
    await t.reload();
    await t.casOpen();
    await t.until(async () => {
      const badges = await t.page
        .locator(".cas-row .pattern-badge")
        .evaluateAll((all) => all.map((b) => b.dataset.patternDash));
      return badges.join("|") === "2 4|solid";
    }, "egne streker ved øyet");
  });

  it("gir to funksjoner og to punkter ulike merker ved øyet, og ingen med valget av", async () => {
    const badges = () =>
      t.page
        .locator(".cas-row .pattern-badge")
        .evaluateAll((all) => all.map((b) => `${b.dataset.patternDash}|${b.dataset.patternShape}`));
    await t.type("f(x) = x");
    await t.type("g(x) = x + 1");
    await t.type("A = (1, 2)");
    await t.type("B = (3, 4)");
    await t.idle();
    const on = await badges();
    assert.equal(on.length, 4, `merke på hver rad: ${on}`);
    assert.notEqual(on[0], on[1], "funksjonene har ulik strek");
    assert.notEqual(on[2], on[3], "punktene har ulikt merke");
    // Samme lerret og objekter, uten ny innlasting. Punkt B skifter fra firkant til prikk.
    const drawing = () => t.canvas().evaluate((canvas) => canvas.toDataURL());
    const before = await drawing();
    await t.menu("Innstillinger …");
    const box = t.dialog("Innstillinger");
    await box.getByRole("tab", { name: "Lesing og syn" }).click();
    await box.getByRole("switch", { name: "Skill objekter med mønster og form" }).click();
    await box.getByRole("button", { name: "Bruk", exact: true }).click();
    await t.closed(box);
    await t.idle();
    assert.deepEqual(await badges(), []);
    await t.until(
      async () => (await drawing()) !== before,
      "grafikken tegnes om uten ny inntasting",
    );
  });

  it("animerer i rolige hopp når mindre bevegelse er ønsket", async () => {
    await t.emulateMedia({ reducedMotion: "reduce" });
    // Glideren står i CAS-raden som eier a; et objekt laget uten rad har ingen glider å vise.
    await t.type("a = 1");
    const values = [];
    await t.idle();
    await t.page.getByRole("button", { name: "Start animasjon av a" }).click();
    // Her måles det over tid. På en travel maskin varer målingen lenger, så grensen følger den:
    // ett hopp i sekundet, utgangsverdien og ett for hvor målingen begynte.
    const started = Date.now();
    while (Date.now() - started < 1600) {
      values.push((await t.named("a")).slider.value);
      await new Promise((done) => setTimeout(done, 50));
    }
    const allowed = Math.floor((Date.now() - started) / 1000) + 2;
    await t.page.getByRole("button", { name: "Stopp animasjon av a" }).click();
    assert.ok(
      new Set(values).size <= allowed,
      `${new Set(values).size} verdier, ventet ≤ ${allowed}`,
    );
    await t.emulateMedia({ reducedMotion: "no-preference" });
  });
}
