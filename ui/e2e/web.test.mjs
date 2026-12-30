// Det bare webappen har (W1, docs/webapp.md): motoren i en Web Worker og avbrudd gjennom delt minne.
// Kjøres med `pnpm -C ui e2e:web e2e/web.test.mjs`; utenfor webmodus hoppes fila over.
import assert from "node:assert/strict";
import { existsSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { isA4, readPdf } from "../e2e-app/pdf.mjs";
import { start, WEB } from "./harness.mjs";

let t;

describe("Webappen", { skip: !WEB && "bare i webmodus (E2E_WEB=1)" }, () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  /** Faktorisering av et polynom av grad 59 (0,13 s i wasm 2026-12-22); `k` gir et nytt hver gang. */
  const slow = (k, terms = 60) =>
    `Faktoriser(${Array.from({ length: terms }, (_, i) => `${((i * 7919 + k) % 23) + 1}*x^${i}`).join("+")})`;

  /** Regn ut `text` som jobb `request` og avbryt etter `after` ms, som Avbryt-knappen gjør. */
  const cancelled = (text, request, after) =>
    t.page.evaluate(
      async ([text, request, after]) => {
        const started = performance.now();
        const reply = window.__setikaRpc("cas_eval", { row: 1, text, mode: "exact", request });
        setTimeout(() => void window.__setikaCancel(request), after);
        const { ok } = await reply;
        return { code: ok.code, ms: performance.now() - started };
      },
      [text, request, after],
    );

  /**
   * Åtte faktoriseringer av grad 98 med kort inndata: 4,8 s i wasm 2026-12-22, så knappen kommer
   * før svaret. Én `slow(7, 99)` tok bare 0,4 s etter at motoren ble raskere, og svaret kom før
   * knappen (#37). Inndata må også være korte: med åtte `slow(k, 99)` (rundt 800 ledd) avbrøt motoren
   * på 30 ms, men mattefeltet brukte 4 s på å tegne raden igjen med 4× brems.
   */
  const heavy = `{${[1, 2, 3, 4, 5, 6, 7, 8].map((k) => `Faktoriser(Utvid((x^2+x+10^9+${k})^49+x+1))`).join(", ")}}`;

  // Avbryt-knappen med jobbnumrene grensesnittet selv lager: før gikk de ikke gjennom `Int32Array`.
  // Knappen kommer etter ett sekund.
  it("Avbryt-knappen stopper en lang utregning", async () => {
    await t.show("CAS");
    const started = Date.now();
    await t.casEnter(1, heavy);
    const cancel = t.page.getByRole("button", { name: "Avbryt", exact: true });
    await cancel.waitFor({ timeout: 3000 }).catch(async (error) => {
      // Kom svaret før knappen, er utregningen blitt for rask for testen, ikke knappen borte.
      const saved = (await t.casRows()).length;
      if (saved)
        assert.fail(`utregningen ble ferdig på ${Date.now() - started} ms; velg en tyngre`);
      throw error;
    });
    const clicked = Date.now();
    await cancel.click();
    await t.page.getByText("Beregningen ble avbrutt.").first().waitFor({ timeout: 2000 });
    const ms = Date.now() - clicked;
    assert.ok(ms < 1500, `svaret kom ${ms} ms etter klikket`);
    assert.equal((await t.casRows()).length, 0, "den avbrutte raden er ikke lagret");
  });

  // R3 T3-C-6: lastes ikke motoren, sa webappen «Du kan arbeide videre» ved hvert kall. Det er
  // ikke sant (ingenting virker før siden lastes på nytt), og meldingen kom igjen etter hvert kall.
  // Nå sies det én gang, med hva eleven kan gjøre.
  it("sier én gang at motoren ikke ble lastet, ikke «Du kan arbeide videre» ved hvert kall", async () => {
    await t.page.route("**/setika_web_bg.wasm", (route) => route.abort());
    await t.page.reload();
    const unavailable = t.page.getByRole("alert").filter({ hasText: "ble ikke lastet" });
    await unavailable.first().waitFor();
    assert.equal(await t.page.getByRole("alert").count(), 1, "bare denne meldingen");
    await unavailable.getByRole("button").click();
    assert.equal(await t.page.getByRole("alert").count(), 0);
    // Flere kall etter at meldingen er lukket: ingen ny melding, og aldri den gale.
    for (let i = 0; i < 3; i++) {
      await t.page.keyboard.press("Control+z");
      await t.page.getByRole("button", { name: /^(Arkiv|File):/ }).click();
      await t.page.keyboard.press("Escape");
      // Lagre og Åpne feiler også, men sier ikke det samme igjen (W18 F3).
      await t.page.keyboard.press("Control+s");
      await t.page.getByRole("button", { name: /^(Arkiv|File):/ }).click();
      await t.page.getByRole("menuitem", { name: "Åpne …", exact: true }).click();
    }
    await t.page.waitForTimeout(500);
    assert.equal(await t.page.getByRole("alert").count(), 0, "bare én gang");
    assert.equal(await t.page.getByText("Du kan arbeide videre").count(), 0);
    t.errors.length = 0;
  });

  // W18 F4: stopper motoren og erstatteren ikke lar seg laste, står kopien av dokumentet i minnet.
  // Siden må ikke gi opp for godt (og be eleven laste siden på nytt, som fjerner kopien): neste kall
  // prøver igjen, som på main, og får tilbake dokumentet.
  it("prøver motoren igjen fra kopien når erstatteren ikke lot seg laste", async () => {
    await t.type("a = 5");
    await t.idle();
    await t.page.waitForTimeout(600);
    await t.page.route("**/setika_web_bg.wasm", (route) => route.abort());
    await crash();
    const alerts = t.page.getByRole("alert");
    await alerts.filter({ hasText: "ikke igjen" }).first().waitFor();
    assert.equal(await t.page.getByText("Last siden på nytt").count(), 0, "ber ikke om omlasting");
    // Meldingene lukkes, så den som kommer når motoren er tilbake, er ny.
    while ((await alerts.count()) > 0) await alerts.first().getByRole("button").click();
    await t.page.unroute("**/setika_web_bg.wasm");
    // Uten at eleven gjør noe, prøves motoren igjen og følges (kopien er ikke borte).
    await alerts.filter({ hasText: "Du kan arbeide videre" }).first().waitFor({ timeout: 15000 });
    await t.idle();
    await t.type("b = 7");
    await t.until(async () => (await t.named("b"))?.text === "b = 7", "b i den nye motoren");
    await t.until(async () => (await t.named("a"))?.text === "a = 5", "a fra kopien");
    t.errors.length = 0;
  });

  /**
   * Siden stopper workeren med en gang den får `crashed`; i WebKit når svaret fra `evaluate` aldri
   * fram, og Playwright melder at målet er lukket. Det er det testen vil ha.
   */
  const lost = (error) => {
    if (!/has been closed/.test(String(error))) throw error;
  };

  /** La motorens worker melde at den har stoppet, som ved en panic. */
  async function crash() {
    const engine = t.page.workers().find((w) => w.url().includes("engine.worker"));
    assert.ok(engine, "fant ikke motorens worker");
    await engine.evaluate(() => self.postMessage({ type: "crashed", reason: "test" })).catch(lost);
  }

  /** Meldingene om stoppet motor er ventet; de tas ut av konsollfeilene. */
  function expectStops(count) {
    const stopped = t.errors.filter((e) => e.includes("motoren stoppet"));
    assert.equal(stopped.length, count, t.errors.join("\n"));
    t.errors.splice(0, t.errors.length, ...t.errors.filter((e) => !stopped.includes(e)));
  }

  const taskTab = (name) =>
    t.page
      .getByRole("tablist", { name: "Oppgave", exact: true })
      .getByRole("tab", { name, exact: true });
  const selected = (name) =>
    t.until(async () => (await taskTab(name).getAttribute("aria-selected")) === "true", name);

  // Kopien tar med oppgaven som er valgt, og et rent fanebytte gir en ny kopi.
  it("velger samme oppgave i den nye motoren, også etter bare et fanebytte", async () => {
    await t.type("a = 5");
    await t.page.getByRole("button", { name: "Ny oppgave", exact: true }).click();
    await selected("Oppgave 2");
    await t.type("b = 7");
    await t.idle();
    await taskTab("Oppgave 1").click();
    await selected("Oppgave 1");
    await t.idle();
    await t.page.waitForTimeout(600);
    await taskTab("Oppgave 2").click();
    await selected("Oppgave 2");
    await t.idle();
    // Kopien tas 300 ms etter siste endring; her er bare fanen byttet.
    await t.page.waitForTimeout(600);
    await crash();
    await t.until(async () => (await t.named("b"))?.text === "b = 7", "b i den nye motoren");
    await selected("Oppgave 2");
    assert.ok(!(await t.named("a")), "a hører til oppgave 1");
    expectStops(1);
  });

  // To stopp tett etter hverandre, med en endring imellom som ikke kom med i kopien: grensesnittet
  // viser det den nye motoren har (før ble innholdet ikke hentet ved andre stopp innen to sekunder).
  it("viser innholdet fra den nye motoren også etter to stopp på rad", async () => {
    await t.show("CAS");
    await t.casEnter(1, "a := 5");
    await t.until(async () => (await t.casRows()).length === 1, "rad 1");
    await t.idle();
    await t.page.waitForTimeout(600);
    await crash();
    await t.until(async () => (await t.casRows())[0]?.output?.text === "a = 5", "rad 1 i motor 2");
    await t.idle();
    // Motor 2 tar ingen kopi, så rad 2 finnes ikke i motor 3.
    const second = await t.until(
      () =>
        t.page
          .workers()
          .filter((w) => w.url().includes("engine.worker"))
          .at(-1),
      "motor 2",
    );
    await second.evaluate(() => {
      const send = self.postMessage.bind(self);
      self.postMessage = (message, transfer) =>
        message?.type === "snapshot" ? undefined : send(message, transfer);
    });
    await t.casEnter(2, "b := 6");
    await t.until(async () => (await t.casRows()).length === 2, "rad 2");
    await t.idle();
    await second.evaluate(() => self.postMessage({ type: "crashed", reason: "test" })).catch(lost);
    await t.until(async () => (await t.casRows()).length === 1, "motor 3 uten rad 2");
    await t.until(
      async () => (await t.page.locator('[data-cas-row="3"]').count()) === 0,
      "grensesnittet viser ikke rad 2",
    );
    expectStops(2);
  });

  /** Den nyeste motorens worker. */
  const newest = () =>
    t.until(
      () =>
        t.page
          .workers()
          .filter((w) => w.url().includes("engine.worker"))
          .at(-1),
      "motoren",
    );

  /**
   * La motoren stoppe når svarutkastet kommer fram, som en panic midt i `answer_set`: svaret når
   * ikke motoren. (Workerens `onmessage` byttes; en lytter ved siden av kom etter den.)
   */
  const crashOnAnswer = async () =>
    (await newest()).evaluate(() => {
      const handle = self.onmessage;
      self.onmessage = (event) =>
        event.data?.command === "answer_set"
          ? self.postMessage({ type: "crashed", reason: "test" })
          : handle?.call(self, event);
    });

  /** Svarfeltet til a) i oppgave nr. `task` (fra 0): besvarelsen viser alle oppgavene. */
  const answerField = (task = 0) =>
    t.page
      .locator(".answer-sheet .answer-task")
      .nth(task)
      .getByRole("textbox", { name: "Svar på a)", exact: true });
  /** Svaret til a) i oppgave nr. `task` slik motoren har det. */
  const storedA = async (task = 0) =>
    (await t.rpc("delivery_view")).tasks[task]?.sections.find((s) => s.letter === "a")?.answer;

  const openAnswers = async () => {
    await t.page.getByRole("button", { name: "Besvarelse", exact: true }).click();
    await t.page.locator(".answer-sheet").waitFor();
    await answerField().waitFor();
    await t.idle();
  };

  // Et svarutkast motoren stoppet på, følger oppgaven til den nye motoren.
  it("sender et svarutkast fra før stoppet til den nye motoren", async () => {
    await t.casTypeAll("a)", "2 + 3");
    await openAnswers();
    await t.page.waitForTimeout(600);
    await crashOnAnswer();
    await answerField().fill("Summen er 5.");
    await t.until(async () => (await storedA()) === "Summen er 5.", "svaret i den nye motoren");
    await t.idle();
    assert.equal(await answerField().innerText(), "Summen er 5.");
    expectStops(1);
  });

  // Kopien er eldre enn siste fanebytte: teksten havner i oppgaven den ble skrevet i (utkastet har
  // oppgavens id, D341), er synlig der, og Ny stopper ikke på et utkast motoren ikke tar imot.
  it("beholder svarutkastet synlig når kopien er eldre enn fanebyttet", async () => {
    await t.casTypeAll("a)", "2 + 3");
    await t.page.getByRole("button", { name: "Ny oppgave", exact: true }).click();
    await selected("Oppgave 2");
    await t.casTypeAll("a)", "1 + 1");
    await taskTab("Oppgave 1").click();
    await selected("Oppgave 1");
    await t.idle();
    await t.page.waitForTimeout(600);
    // Ingen kopi etter dette: den nye motoren velger oppgave 1.
    await (await newest()).evaluate(() => {
      const send = self.postMessage.bind(self);
      self.postMessage = (message, transfer) =>
        message?.type === "snapshot" ? undefined : send(message, transfer);
    });
    await taskTab("Oppgave 2").click();
    await selected("Oppgave 2");
    await openAnswers();
    await crashOnAnswer();
    await answerField(1).fill("To.");
    await selected("Oppgave 1");
    await t.until(async () => (await storedA(1)) === "To.", "svaret i oppgave 2");
    await t.idle();
    assert.equal(await answerField(1).innerText(), "To.");
    // Kopien har begge oppgavene, så utkastet går til oppgaven på samme plass (`moveDrafts`).
    assert.equal(await storedA(0), "", "oppgave 1 har ikke fått svaret");
    await t.menu("Ny");
    await t.page
      .getByRole("dialog", { name: "Lagre endringene?", exact: true })
      .getByRole("button", { name: "Ikke lagre", exact: true })
      .click();
    await t.until(async () => (await t.casRows()).length === 0, "nytt dokument");
    expectStops(1);
  });

  // Rettingsrunden F3: etter Ny er kopien i minnet av det gamle dokumentet. Stopper motoren før neste
  // kopi, starter den nye tomt, ikke med det eleven la bort, og lageret får det ikke tilbake.
  it("starter ikke det forrige dokumentet igjen når motoren stopper rett etter Ny", async () => {
    await t.type("a = 5");
    await t.idle();
    await t.page.waitForTimeout(600);
    const engine = await newest();
    await engine.evaluate(() => {
      const send = self.postMessage.bind(self);
      self.postMessage = (message, transfer) =>
        message?.type === "snapshot" ? undefined : send(message, transfer);
    });
    const old = await storedDocument();
    assert.ok(old !== null, "kopien av det forrige dokumentet");
    await t.menu("Ny");
    await t.page
      .getByRole("dialog", { name: "Lagre endringene?", exact: true })
      .getByRole("button", { name: "Ikke lagre", exact: true })
      .click();
    await t.until(async () => !(await t.named("a")), "nytt dokument");
    await t.idle();
    await engine.evaluate(() => self.postMessage({ type: "crashed", reason: "test" })).catch(lost);
    await t.until(
      () => t.errors.filter((e) => e.includes("motoren stoppet")).length === 1,
      "stoppet",
    );
    await t.idle();
    await t.page.waitForTimeout(600);
    assert.ok(!(await t.named("a")), "det forrige dokumentet er tilbake");
    const now = await storedDocument();
    assert.ok(now === null || now !== old, "lageret har det forrige dokumentet");
    expectStops(1);
  });

  /** Dokumentet i kopien under fanens nøkkel, som tekst, eller `null`. */
  const storedDocument = () =>
    t.page.evaluate(
      () =>
        new Promise((done) => {
          const opening = indexedDB.open("setika-web");
          opening.onsuccess = () => {
            const objects = opening.result.transaction("copies").objectStore("copies");
            const found = objects.get(sessionStorage.getItem("setika.tab"));
            found.onsuccess = () => {
              opening.result.close();
              done(found.result ? [...found.result.copy.document].join() : null);
            };
          };
        }),
    );

  /** Ville nettleseren spurt før siden lukkes nå? */
  const asks = () =>
    t.page.evaluate(() => {
      const event = new Event("beforeunload", { cancelable: true });
      window.dispatchEvent(event);
      return event.defaultPrevented;
    });

  // `beforeunload` ser endringen med en gang, ikke først når kopien er tatt 300 ms senere.
  it("spør før siden lukkes rett etter en endring", async () => {
    await t.idle();
    assert.equal(await asks(), false, "et tomt dokument");
    await t.eval("c = 1");
    assert.equal(await asks(), true, "rett etter endringen");
  });

  // Nedlastingen kan avbrytes uten at siden får vite det: dokumentet byttes først når brukeren
  // bekrefter at filen er lagret. Til da regnes det som ulagret, også mens spørsmålet står og etter
  // et oppgavebytte.
  it("spør om filen ble lagret før dokumentet byttes, og beholder det ved nei", async () => {
    await t.answerDownloads();
    await t.type("a = 5");
    await t.page.getByRole("button", { name: "Ny oppgave", exact: true }).click();
    await selected("Oppgave 2");
    await taskTab("Oppgave 1").click();
    await selected("Oppgave 1");
    const dialog = (name) => t.page.getByRole("dialog", { name, exact: true });
    for (const [answer, kept] of [
      ["Nei, behold dokumentet", true],
      ["Ja, filen er lagret", false],
    ]) {
      await t.rpc("test_set_dialog_path", { name: "lagret.setika" });
      await t.menu("Ny");
      await dialog("Lagre endringene?")
        .getByRole("button", { name: /^Lagre/ })
        .click();
      const confirm = dialog("Ble filen lagret?");
      await confirm.waitFor();
      await t.idle();
      assert.equal(await asks(), true, `${answer}: mens spørsmålet står`);
      await confirm.getByRole("button", { name: answer, exact: true }).click();
      await t.idle();
      assert.equal((await t.named("a"))?.text === "a = 5", kept, answer);
      if (!kept) continue;
      // Et rent oppgavebytte gjør ikke dokumentet lagret; neste runde spør derfor på nytt.
      await taskTab("Oppgave 2").click();
      await selected("Oppgave 2");
      await taskTab("Oppgave 1").click();
      await selected("Oppgave 1");
      await t.idle();
      assert.equal(await asks(), true, "etter nei og oppgavebytte");
    }
  });

  // R2-WEB L1-G-1: også en vanlig lagring er en nedlasting siden ikke får vite utfallet av. «Lagret»
  // vises først etter ja; til da spør både Ny og nettleseren før dokumentet forkastes. Slik er det i
  // nettlesere uten File System Access (Firefox, Safari); harnessen tar API-et bort (B19). Spørsmålet
  // står i en beskjed som ikke stopper arbeidet, med en vei til å laste ned på nytt (E36 (5)).
  it("spør i en beskjed om filen ble lagret etter Ctrl+S, uten å stoppe arbeidet", async () => {
    assert.equal(await t.page.evaluate(() => typeof window.showSaveFilePicker), "undefined");
    await t.answerDownloads();
    await t.type("a = 5");
    const dialog = (name) => t.page.getByRole("dialog", { name, exact: true });
    const offer = t.page.getByRole("status").filter({ hasText: "Ble filen lagret?" });
    const yes = offer.getByRole("button", { name: "Ja, lagret", exact: true });
    const again = offer.getByRole("button", { name: "Last ned på nytt", exact: true });
    const receipt = t.page.getByRole("status").getByText(/^Lagret «/);
    // Filstatusen og markøren i tittelen viser ulagret til eleven har svart ja.
    const shown = async () => ({
      status: await t.page.locator(".filstatus").innerText(),
      marked: (await t.page.title()).includes("•"),
    });
    const unsaved = { status: "Ikke lagret", marked: true };
    const download = () => t.page.waitForEvent("download");
    let started = download();
    await t.page.keyboard.press("Control+s");
    await started;
    await yes.waitFor();
    await t.idle();
    assert.equal(await dialog("Ble filen lagret?").count(), 0, "ingen dialog");
    assert.equal(await asks(), true, "mens spørsmålet står");
    assert.equal(await receipt.count(), 0, "ingen kvittering før svaret");
    assert.deepEqual(await shown(), unsaved, "mens spørsmålet står");
    // Arbeidet går videre mens beskjeden står.
    await t.type("b = 6");
    assert.equal((await t.named("b"))?.text, "b = 6");
    await yes.waitFor();
    // Kom ikke filen, lastes den ned på nytt fra beskjeden.
    started = download();
    await again.click();
    await started;
    await yes.waitFor();
    // Lukkes beskjeden, er dokumentet fortsatt ulagret.
    await offer.getByRole("button", { name: "Lukk" }).click();
    await yes.waitFor({ state: "detached" });
    await t.idle();
    assert.equal(await asks(), true, "etter lukking");
    assert.deepEqual(await shown(), unsaved, "etter lukking");
    await t.menu("Ny");
    await dialog("Lagre endringene?").getByRole("button", { name: "Avbryt", exact: true }).click();
    await t.idle();
    assert.equal((await t.named("a"))?.text, "a = 5", "Ny spurte, og dokumentet står");
    // Beskjeden er borte, men Fil-menyen tilbyr fortsatt bekreftelsen.
    await t.menu("Bekreft at filen ble lagret");
    await receipt.waitFor();
    await t.idle();
    assert.equal(await asks(), false, "etter bekreftelse i menyen");
    assert.deepEqual(await shown(), { status: "Lagret", marked: false }, "etter bekreftelse");
    // En ny lagring bekreftes fra beskjeden; menyen har ikke valget lenger.
    await t.type("c = 7");
    await t.page.keyboard.press("Control+s");
    await yes.click();
    await receipt.waitFor();
    await t.idle();
    assert.equal(await asks(), false, "etter ja");
    assert.deepEqual(await shown(), { status: "Lagret", marked: false }, "etter ja");
    await t.page.getByRole("button", { name: /^(Arkiv|File):/ }).click();
    assert.equal(
      await t.page.getByRole("menuitem", { name: "Bekreft at filen ble lagret" }).count(),
      0,
    );
    await t.page.keyboard.press("Escape");
  });

  describe("File System Access (B19)", () => {
    /**
     * Velgerne og håndtakene i minnet, som i Chromium: `showSaveFilePicker` gir filen `next` (ellers
     * det foreslåtte navnet), `showOpenFilePicker` filen `next` fra `files`. `cancel` avbryter
     * dialogen, `failWrite` lar lukkingen av skrivingen feile med den grunnen, `denyWrite` avviser
     * skrivingen (`NotAllowedError`). En fil fra Åpne kan bare leses til siden har fått lov, som i
     * Chromium: `permission` er svaret på `queryPermission`, `request` svaret når nettleseren spør
     * eleven (`requestPermission`). `picks`, `writes` og `asked` er det som skjedde. `modified` er
     * når hver fil sist ble skrevet (`lastModified`), etter klokken `clock`. `nextOpen`: filen Åpne
     * gir i stedet for `next`. Velgerne krever brukeraktivering som i Chromium (E39): et klikk eller
     * en tast gir én, og hver velger bruker den opp (`enforce`). Uten aktivering avvises velgeren med
     * `NotAllowedError` og telles i `refused`. `deny` avviser neste Åpne-velger uansett. `delay`: millisekunder før en skriving lukkes.
     */
    const install = () =>
      t.page.evaluate(() => {
        /** @type {{ files: Map<string, Uint8Array>, modified: Map<string, number>, clock: number, next: string | null, nextOpen: string | null, enforce: boolean, active: boolean, refused: number, deny: boolean, delay: number, cancel: boolean, failWrite: string | null, denyWrite: boolean, permission: string, request: string, picks: { kind: string, suggested: string | null }[], writes: string[], asked: number }} */
        const fs = {
          files: new Map(),
          modified: new Map(),
          clock: 1,
          next: null,
          nextOpen: null,
          enforce: true,
          active: false,
          refused: 0,
          deny: false,
          delay: 0,
          cancel: false,
          failWrite: null,
          denyWrite: false,
          permission: "granted",
          request: "granted",
          picks: [],
          writes: [],
          asked: 0,
        };
        window.__fs = fs;
        // Chromium: et klikk eller en tast gir brukeraktivering, og en velger bruker den opp.
        for (const type of ["pointerdown", "keydown"])
          window.addEventListener(type, () => void (fs.active = true), true);
        const handle = (name, opened) => ({
          kind: "file",
          name,
          ...(opened && {
            queryPermission: async () => fs.permission,
            requestPermission: async () => {
              fs.asked++;
              if (fs.request === "granted") fs.permission = "granted";
              return fs.request;
            },
          }),
          getFile: async () =>
            new File([fs.files.get(name) ?? new Uint8Array()], name, {
              lastModified: fs.modified.get(name) ?? 0,
            }),
          createWritable: async () => {
            if (fs.denyWrite) throw new DOMException("nei", "NotAllowedError");
            const chunks = [];
            return {
              write: async (data) => void chunks.push(data),
              close: async () => {
                if (fs.delay) await new Promise((done) => setTimeout(done, fs.delay));
                if (fs.failWrite) throw new DOMException(fs.failWrite, "InvalidStateError");
                fs.files.set(name, new Uint8Array(await new Blob(chunks).arrayBuffer()));
                fs.modified.set(name, ++fs.clock);
                fs.writes.push(name);
              },
              abort: async () => undefined,
            };
          },
        });
        const pick = (kind, options) => {
          if ((fs.enforce && !fs.active) || (kind === "open" && fs.deny)) {
            fs.refused++;
            throw new DOMException("User activation required", "NotAllowedError");
          }
          fs.active = false;
          // `startIn` (filens navn) står bare med når siden ga den, så eldre sammenlikninger gjelder.
          fs.picks.push({
            kind,
            suggested: options.suggestedName ?? null,
            ...(options.startIn && { startIn: options.startIn.name }),
          });
          if (fs.cancel) throw new DOMException("avbrutt", "AbortError");
          return handle(
            (kind === "open" ? (fs.nextOpen ?? fs.next) : fs.next) ?? options.suggestedName,
            kind === "open",
          );
        };
        window.__fsHandle = handle;
        window.showSaveFilePicker = async (options) => pick("save", options);
        window.showOpenFilePicker = async (options) => [pick("open", options)];
      });
    /** Endre det velgerne gjør, og les det som skjedde. */
    const fs = (change = {}) =>
      t.page.evaluate((change) => {
        Object.assign(window.__fs, change);
        const { picks, writes, asked, files, refused } = window.__fs;
        return { picks, writes, asked, refused, names: [...files.keys()] };
      }, change);
    const dialog = (name) => t.page.getByRole("dialog", { name, exact: true });
    const receipt = (name) => t.page.getByRole("status").getByText(`Lagret «${name}».`);
    const shown = async () => ({
      status: await t.page.locator(".filstatus").innerText(),
      marked: (await t.page.title()).includes("•"),
    });
    const saved = { status: "Lagret", marked: false };
    const unsaved = { status: "Ikke lagret", marked: true };
    /** Ingen «Ble filen lagret?»: skrivingen er bekreftet. Harnessen ville ellers svart ja. */
    const noQuestion = async () => {
      await t.answerDownloads();
      assert.equal(await dialog("Ble filen lagret?").count(), 0);
      assert.equal(await t.page.getByRole("button", { name: "Ja, lagret" }).count(), 0);
    };

    beforeEach(install);

    it("lagrer under navnet eleven velger, og Ctrl+S skriver til samme fil uten dialog", async () => {
      await noQuestion();
      await t.type("a = 5");
      await fs({ next: "Prøve 1.setika" });
      await t.page.keyboard.press("Control+s");
      await receipt("Prøve 1").waitFor();
      await t.idle();
      let now = await fs();
      assert.deepEqual(now.picks, [{ kind: "save", suggested: "Uten navn.setika" }]);
      assert.deepEqual(now.writes, ["Prøve 1.setika"]);
      assert.deepEqual(await shown(), saved, "etter første lagring");
      assert.match(await t.page.title(), /^Prøve 1 /);
      assert.equal(await asks(), false);
      assert.equal(await dialog("Ble filen lagret?").count(), 0);

      await t.type("b = 7");
      assert.deepEqual(await shown(), unsaved, "etter en endring");
      await t.page.keyboard.press("Control+s");
      await t.until(async () => (await fs()).writes.length === 2, "andre skriving");
      await t.idle();
      now = await fs();
      assert.equal(now.picks.length, 1, "ingen ny dialog");
      assert.deepEqual(now.writes, ["Prøve 1.setika", "Prøve 1.setika"]);
      assert.deepEqual(await shown(), saved, "etter Ctrl+S");

      // Lagre som spør på nytt, og det nye navnet gjelder etterpå.
      await fs({ next: "Prøve 2.setika" });
      await t.menu("Lagre som …");
      await receipt("Prøve 2").waitFor();
      await t.idle();
      now = await fs();
      assert.deepEqual(now.picks.at(-1), {
        kind: "save",
        suggested: "Prøve 1.setika",
        startIn: "Prøve 1.setika",
      });
      assert.deepEqual(now.writes.at(-1), "Prøve 2.setika");
      assert.match(await t.page.title(), /^Prøve 2 /);
    });

    // E36 (4): er motoren opptatt lenger enn brukeraktiveringen varer, ville velgeren blitt
    // avvist. Velgeren åpnes derfor straks, og lagringen venter på motoren etterpå.
    it("åpner lagringsdialogen straks, også når motoren er opptatt", async () => {
      await t.type("a = 5");
      await t.idle();
      await fs({ next: "Prøve 1.setika" });
      // Motoren holdes opptatt: kallene til workeren venter til testen slipper dem.
      await t.page.evaluate(() => {
        // oxlint-disable-next-line typescript/unbound-method -- kalles med `call` og workeren som `this`
        const post = Worker.prototype.postMessage;
        const held = [];
        window.__release = () => {
          Worker.prototype.postMessage = post;
          for (const [worker, message] of held) post.call(worker, message);
        };
        Worker.prototype.postMessage = function (message, ...rest) {
          if (message?.type === "call") held.push([this, message]);
          else post.call(this, message, ...rest);
        };
      });
      await t.page.keyboard.press("Control+s");
      // Ikke `t.until`: den venter på et ledig grensesnitt, og det blir det ikke mens motoren venter.
      await t.page.waitForFunction(() => window.__fs.picks.length === 1, null, { timeout: 10_000 });
      assert.deepEqual((await fs()).picks, [{ kind: "save", suggested: "Uten navn.setika" }]);
      assert.equal((await fs()).writes.length, 0, "ingenting skrevet før motoren har lagret");
      await t.page.evaluate(() => window.__release());
      await receipt("Prøve 1").waitFor();
      await t.idle();
      assert.deepEqual((await fs()).writes, ["Prøve 1.setika"]);
      assert.equal((await fs()).refused, 0);
    });

    it("lager en egen nedlasting fra varselet ved lukking, uten å skrive til filen", async () => {
      await t.type("a = 5");
      await fs({ next: "Prøve 1.setika" });
      await t.page.keyboard.press("Control+s");
      await receipt("Prøve 1").waitFor();
      await t.type("b = 7");
      t.page.removeAllListeners("dialog");
      const asking = t.page.waitForEvent("dialog");
      await t.page.close({ runBeforeUnload: true });
      await (await asking).dismiss();
      const download = t.page.waitForEvent("download");
      await dialog("Dokumentet er ikke lagret")
        .getByRole("button", { name: "Last ned dokumentet", exact: true })
        .click();
      assert.equal((await download).suggestedFilename(), "Prøve 1.setika");
      await t.idle();
      assert.deepEqual((await fs()).writes, ["Prøve 1.setika"]);
      assert.deepEqual(await shown(), unsaved);
    });

    // E38 punkt 24: der webappen lagrer rett til fila, er «last ned» feil.
    it("sier i Arkiv «Lagre selv», ikke «last ned», når nettleseren lagrer rett til fila", async () => {
      await t.press(t.page.getByRole("button", { name: /^Arkiv:/ }));
      const note = t.page
        .getByRole("menu", { name: "Arkiv" })
        .getByRole("group", { name: /^Nettleserversjon: dokumentet huskes bare i denne fanen/ });
      await note.waitFor();
      assert.equal(
        await note.getAttribute("aria-label"),
        "Nettleserversjon: dokumentet huskes bare i denne fanen, og slettes når du lukker den. Lagre selv.",
      );
      await t.page.keyboard.press("Escape");
    });

    // Q22 (brukerens valg 2026-12-15): Ctrl+S skriver til filen uten å sjekke om en annen fane har
    // endret den.
    it("skriver Ctrl+S til filen uten å spørre, også når en annen fane har endret den", async () => {
      const content = () =>
        t.page.evaluate(() => new TextDecoder().decode(window.__fs.files.get("Delt.setika")));
      await noQuestion();
      await t.type("a = 5");
      await fs({ next: "Delt.setika" });
      await t.page.keyboard.press("Control+s");
      await receipt("Delt").waitFor();
      await t.idle();
      await t.type("b = 7");
      await t.page.evaluate(() => {
        const fs = window.__fs;
        fs.files.set("Delt.setika", new TextEncoder().encode("fra den andre fanen"));
        fs.modified.set("Delt.setika", ++fs.clock);
      });
      await t.page.keyboard.press("Control+s");
      await t.until(async () => (await fs()).writes.length === 2, "overskrivingen");
      await t.idle();
      assert.notEqual(await content(), "fra den andre fanen", "filen er skrevet");
      assert.deepEqual(await shown(), saved);
    });

    // E36 punkt 3: «Lagre som» skal starte i mappen dokumentet ligger i.
    it("starter lagringsdialogen i dokumentets mappe ved Lagre som", async () => {
      await noQuestion();
      await t.type("a = 5");
      await fs({ next: "Mappe.setika" });
      await t.page.keyboard.press("Control+s");
      await receipt("Mappe").waitFor();
      await t.idle();
      let now = await fs();
      assert.equal(now.picks.at(-1)?.startIn, undefined, "første lagring har ingen fil å starte i");

      await fs({ next: "Mappe 2.setika" });
      await t.menu("Lagre som …");
      await receipt("Mappe 2").waitFor();
      await t.idle();
      now = await fs();
      assert.equal(now.picks.at(-1)?.startIn, "Mappe.setika", "Lagre som");
    });

    it("åpner med filvelgeren, og Ctrl+S skriver tilbake til filen", async () => {
      await noQuestion();
      await t.type("a = 5");
      await fs({ next: "Elev.setika" });
      await t.page.keyboard.press("Control+s");
      await receipt("Elev").waitFor();
      // Ny glemmer filen: neste lagring av det nye dokumentet ville ellers skrevet over den.
      await t.menu("Ny");
      await t.until(async () => (await t.named("a")) === undefined, "tomt dokument");
      await t.menu("Åpne …");
      await t.until(async () => (await t.named("a"))?.text === "a = 5", "a fra filen");
      await t.idle();
      assert.match(await t.page.title(), /^Elev /);
      await t.type("c = 1");
      const picks = (await fs()).picks.length;
      // Filen fra Åpne kan bare leses: nettleseren spør eleven først. Nei lar dokumentet være ulagret.
      await fs({ permission: "prompt", request: "denied" });
      await t.page.keyboard.press("Control+s");
      await t.page.getByText(/ga ikke Setika lov til å skrive til «Elev\.setika»/).waitFor();
      await t.idle();
      assert.equal((await fs()).asked, 1);
      assert.equal((await fs()).writes.length, 1, "ingenting skrevet etter nei");
      assert.deepEqual(await shown(), unsaved, "etter nei");
      await fs({ request: "granted" });
      await t.page.keyboard.press("Control+s");
      await t.until(async () => (await fs()).writes.length === 2, "skrivingen tilbake");
      await t.idle();
      assert.equal((await fs()).asked, 2);
      assert.equal((await fs()).picks.length, picks, "ingen lagringsdialog");
      assert.deepEqual(await shown(), saved);
      // Det som ble skrevet, er dokumentet med c.
      await t.menu("Ny");
      await t.until(async () => (await t.named("c")) === undefined, "tomt dokument");
      await t.menu("Åpne …");
      await t.until(async () => (await t.named("c"))?.text === "c = 1", "c fra filen");
    });

    // Rettingsrunden F4: motoren kan ikke lese fila tilbake i nettleseren, så et åpnet dokument som
    // lagres uten endring, skal gi de samme bytene (samme `metadata.modified`).
    it("lagrer en åpnet fil uten endring med de samme bytene", async () => {
      await noQuestion();
      await t.type("a = 5");
      await fs({ next: "Elev.setika" });
      await t.page.keyboard.press("Control+s");
      await receipt("Elev").waitFor();
      const bytes = () =>
        t.page.evaluate(() => [...(window.__fs.files.get("Elev.setika") ?? [])].join());
      const first = await bytes();
      await t.menu("Ny");
      await t.until(async () => (await t.named("a")) === undefined, "tomt dokument");
      await t.menu("Åpne …");
      await t.until(async () => (await t.named("a"))?.text === "a = 5", "a fra filen");
      await t.idle();
      // Tidsstemplet er i millisekunder: uten grunnlaget fra åpningen ville det blitt nytt.
      await t.page.waitForTimeout(20);
      await t.page.keyboard.press("Control+s");
      await t.until(async () => (await fs()).writes.length === 2, "skrivingen tilbake");
      await t.idle();
      assert.equal(await bytes(), first, "nye bytes uten endring");
    });

    // E39: lagringsdialogen i «Lagre endringene?» bruker opp klikket, så Åpne viser velgeren først og
    // spør om lagring etter at eleven har valgt fil. Velgerne her krever aktivering som Chromium.
    describe("Åpne med ulagrede endringer (E39)", () => {
      /** Elev.setika (a = 5) er lagret; så er det et nytt dokument med b = 1, uten fil. */
      const prepare = async () => {
        await noQuestion();
        await t.type("a = 5");
        await fs({ next: "Elev.setika" });
        await t.page.keyboard.press("Control+s");
        await receipt("Elev").waitFor();
        await t.menu("Ny");
        await t.until(async () => (await t.named("a")) === undefined, "tomt dokument");
        await t.type("b = 1");
        await t.idle();
        await fs({ next: null, nextOpen: "Elev.setika" });
      };
      const ask = () => dialog("Lagre endringene?");
      const kinds = async () => (await fs()).picks.map((pick) => pick.kind);

      it("åpner fila eleven valgte etter Lagre, uten nytt klikk på Åpne", async () => {
        await prepare();
        await fs({ next: "Prøve.setika" });
        await t.menu("Åpne …");
        await ask().waitFor();
        assert.deepEqual(await kinds(), ["save", "open"], "velgeren kom før spørsmålet");
        // Uten fil heter knappen «Lagre …» (lagringsdialogen).
        await ask().getByRole("button", { name: "Lagre …", exact: true }).click();
        await t.until(async () => (await t.named("a"))?.text === "a = 5", "a fra den valgte fila");
        await t.idle();
        const now = await fs();
        assert.deepEqual(await kinds(), ["save", "open", "save"]);
        assert.equal(now.refused, 0, "ingen velger ble avvist");
        assert.deepEqual(now.writes, ["Elev.setika", "Prøve.setika"], "b ble lagret først");
        assert.equal(await t.named("b"), undefined, "b hører til den lagrede fila");
        assert.match(await t.page.title(), /^Elev /);
        assert.equal(await t.page.getByText(/viste ikke filvelgeren/).count(), 0);
        assert.deepEqual(await shown(), saved);
        // Det som ble lagret, er b: åpne Prøve.setika igjen.
        await fs({ nextOpen: "Prøve.setika" });
        await t.menu("Åpne …");
        await t.until(async () => (await t.named("b"))?.text === "b = 1", "b fra Prøve.setika");
        assert.equal(await t.named("a"), undefined, "a hører til Elev.setika");
      });

      // F1: Avbryt mens lagringen pågår skal ikke åpne fila etterpå og forkaste det eleven gjorde senere.
      it("åpner ingenting når eleven trykker Avbryt mens lagringen pågår", async () => {
        await prepare();
        await fs({ next: "Prøve.setika", delay: 1500 });
        await t.menu("Åpne …");
        await ask().getByRole("button", { name: "Lagre …", exact: true }).click();
        // `t.until` og `t.type` venter på at appen er ledig, og det er den ikke før skrivingen er ferdig.
        await t.page.waitForFunction(() => window.__fs.picks.length === 3);
        await ask().getByRole("button", { name: "Avbryt", exact: true }).click();
        await ask().waitFor({ state: "detached" });
        // Eleven skriver videre etter Avbryt; inntastingen venter til skrivingen er ferdig.
        await t.type("c = 2");
        await t.until(async () => (await fs()).writes.includes("Prøve.setika"), "skrivingen");
        await t.idle();
        await t.page.waitForTimeout(500);
        assert.equal(await t.named("a"), undefined, "Elev.setika ble ikke åpnet");
        assert.equal((await t.named("b"))?.text, "b = 1");
        assert.equal((await t.named("c"))?.text, "c = 2", "endringen etter Avbryt står");
        assert.equal(await ask().count(), 0);
      });

      it("åpner fila med en gang ved Ikke lagre", async () => {
        await prepare();
        await t.menu("Åpne …");
        await ask().getByRole("button", { name: "Ikke lagre", exact: true }).click();
        await t.until(async () => (await t.named("a"))?.text === "a = 5", "a fra den valgte fila");
        await t.idle();
        const now = await fs();
        assert.deepEqual(await kinds(), ["save", "open"]);
        assert.equal(now.refused, 0);
        assert.deepEqual(now.writes, ["Elev.setika"], "ingenting lagret");
        assert.equal(await t.named("b"), undefined, "b er forkastet");
      });

      it("lar dokumentet være som det var ved Avbryt i spørsmålet", async () => {
        await prepare();
        await t.menu("Åpne …");
        await ask().getByRole("button", { name: "Avbryt", exact: true }).click();
        await ask().waitFor({ state: "detached" });
        await t.idle();
        assert.equal((await t.named("b"))?.text, "b = 1");
        assert.equal(await t.named("a"), undefined, "ingenting åpnet");
        assert.equal((await fs()).writes.length, 1, "ingenting lagret");
        // Åpne igjen virker (et tilbud henger ikke igjen), og velgeren vises på nytt.
        await t.menu("Åpne …");
        await ask().getByRole("button", { name: "Ikke lagre", exact: true }).click();
        await t.until(async () => (await t.named("a"))?.text === "a = 5", "a ved andre forsøk");
        assert.equal((await fs()).refused, 0);
      });

      it("lar dokumentet være som det var ved Avbryt i filvelgeren, uten spørsmål", async () => {
        await prepare();
        await fs({ cancel: true });
        await t.menu("Åpne …");
        await t.idle();
        assert.equal(await ask().count(), 0, "ikke noe spørsmål uten valgt fil");
        assert.equal((await t.named("b"))?.text, "b = 1");
        assert.equal(await t.named("a"), undefined);
        assert.deepEqual(await shown(), unsaved);
        await fs({ cancel: false });
        await t.menu("Åpne …");
        await ask().waitFor();
        await ask().getByRole("button", { name: "Avbryt", exact: true }).click();
      });

      it("gir en knapp «Åpne fil» når nettleseren likevel ikke viser velgeren", async () => {
        await prepare();
        await fs({ deny: true });
        await t.menu("Åpne …");
        const button = t.page.getByRole("button", { name: "Åpne fil", exact: true });
        await button.waitFor();
        assert.equal(await ask().count(), 0);
        assert.equal((await t.named("b"))?.text, "b = 1");
        await fs({ deny: false });
        await button.click();
        await ask().getByRole("button", { name: "Ikke lagre", exact: true }).click();
        await t.until(async () => (await t.named("a"))?.text === "a = 5", "a etter knappen");
      });
    });

    /**
     * Slipp filen `name` på siden, som når eleven drar den fra Finder eller Utforsker. `bytes`: innholdet
     * (fra `__fs`); `withHandle`: nettleseren gir også et håndtak (`getAsFileSystemHandle`, Chromium).
     */
    const drop = (name, { withHandle = false, text = null } = {}) =>
      t.page.evaluate(
        ([name, withHandle, text]) => {
          const bytes = text ?? window.__fs.files.get(name) ?? new Uint8Array();
          const transfer = new DataTransfer();
          transfer.items.add(
            new File([bytes], name, { lastModified: window.__fs.modified.get(name) ?? 1 }),
          );
          if (withHandle) {
            const given = window.__fsHandle(name, true);
            DataTransferItem.prototype.getAsFileSystemHandle = async () => given;
          } else {
            DataTransferItem.prototype.getAsFileSystemHandle = async () => null;
          }
          const event = new DragEvent("drop", {
            dataTransfer: transfer,
            bubbles: true,
            cancelable: true,
          });
          document.body.dispatchEvent(event);
          return event.defaultPrevented;
        },
        [name, withHandle, text],
      );

    // R3 T3-C-4: en .setika som ble dratt inn i webappen, ble ikke åpnet (nettleseren forlot siden).
    // Slippet åpner den som Åpne: med håndtaket (Chromium) skriver Ctrl+S tilbake til filen.
    it("åpner en .setika som slippes på siden, og Ctrl+S skriver tilbake til filen", async () => {
      await noQuestion();
      await t.type("a = 5");
      await fs({ next: "Elev.setika" });
      await t.page.keyboard.press("Control+s");
      await receipt("Elev").waitFor();
      await t.menu("Ny");
      await t.until(async () => (await t.named("a")) === undefined, "tomt dokument");
      assert.equal(await drop("Elev.setika", { withHandle: true }), true, "slippet stoppes");
      await t.until(async () => (await t.named("a"))?.text === "a = 5", "a fra den slippede filen");
      await t.idle();
      assert.match(await t.page.title(), /^Elev /);
      assert.deepEqual(await shown(), saved);
      await t.type("c = 1");
      const picks = (await fs()).picks.length;
      const writes = (await fs()).writes.length;
      await t.page.keyboard.press("Control+s");
      await t.until(async () => (await fs()).writes.length === writes + 1, "skrivingen tilbake");
      await t.idle();
      assert.equal((await fs()).picks.length, picks, "ingen lagringsdialog");
      assert.deepEqual(await shown(), saved);
    });

    it("åpner en slippet .setika uten håndtak, og Lagre spør da hvor", async () => {
      await noQuestion();
      await t.type("a = 5");
      await fs({ next: "Elev.setika" });
      await t.page.keyboard.press("Control+s");
      await receipt("Elev").waitFor();
      await t.menu("Ny");
      await t.until(async () => (await t.named("a")) === undefined, "tomt dokument");
      await drop("Elev.setika");
      await t.until(async () => (await t.named("a"))?.text === "a = 5", "a fra den slippede filen");
      await t.idle();
      const picks = (await fs()).picks.length;
      await t.type("c = 1");
      await t.page.keyboard.press("Control+s");
      await t.until(async () => (await fs()).picks.length === picks + 1, "lagringsdialogen");
    });

    // Samme flyt som Åpne: ulagrede endringer gir «Lagre endringene?» før dokumentet byttes, og Avbryt
    // beholder det. Et tilbud som ikke ble brukt, henger ikke igjen til neste Åpne.
    it("spør om lagring før en slippet fil åpnes, og Avbryt beholder dokumentet", async () => {
      await noQuestion();
      await t.type("a = 5");
      await fs({ next: "Elev.setika" });
      await t.page.keyboard.press("Control+s");
      await receipt("Elev").waitFor();
      await t.menu("Ny");
      await t.until(async () => (await t.named("a")) === undefined, "tomt dokument");
      await t.type("b = 1");
      await drop("Elev.setika");
      const ask = dialog("Lagre endringene?");
      await ask.waitFor();
      await ask.getByRole("button", { name: "Avbryt", exact: true }).click();
      await t.idle();
      assert.equal((await t.named("b"))?.text, "b = 1", "dokumentet er beholdt");
      assert.equal(await t.named("a"), undefined, "ingenting åpnet");
      await drop("Elev.setika");
      await ask.waitFor();
      await ask.getByRole("button", { name: "Ikke lagre", exact: true }).click();
      await t.until(async () => (await t.named("a"))?.text === "a = 5", "a etter Ikke lagre");
      assert.equal(await t.named("b"), undefined, "b er forkastet");
    });

    // W18 F2: filen ble lest ved slippet, så «Lagre» i spørsmålet åpnet den gamle versjonen igjen.
    it("åpner den slippede filen slik den er etter Lagre i spørsmålet, ikke slik den var ved slippet", async () => {
      await noQuestion();
      await t.type("a = 5");
      await fs({ next: "Elev.setika" });
      await t.page.keyboard.press("Control+s");
      await receipt("Elev").waitFor();
      await t.menu("Ny");
      await t.until(async () => (await t.named("a")) === undefined, "tomt dokument");
      await drop("Elev.setika", { withHandle: true });
      await t.until(async () => (await t.named("a"))?.text === "a = 5", "a fra den slippede filen");
      await t.idle();
      await t.type("c = 1");
      await drop("Elev.setika", { withHandle: true });
      const ask = dialog("Lagre endringene?");
      await ask.waitFor();
      await ask.getByRole("button", { name: "Lagre", exact: true }).click();
      // Først når dokumentet er byttet ut (c finnes også i dokumentet før byttet).
      await ask.waitFor({ state: "detached" });
      await t.idle();
      assert.equal((await t.named("c"))?.text, "c = 1", "c fra den lagrede filen");
      assert.equal((await t.named("a"))?.text, "a = 5");
      assert.deepEqual(await shown(), saved, "ikke den gamle versjonen vist som lagret");
    });

    it("åpner ingenting når det slippes en annen fil enn .setika, og sier hvorfor", async () => {
      await noQuestion();
      await t.type("a = 5");
      assert.equal(await drop("tall.csv", { text: "1;2\n3;4" }), true, "slippet stoppes likevel");
      await t.page.getByText(/Bare Setika-dokumenter \(\.setika\) kan slippes her/).waitFor();
      assert.equal((await t.named("a"))?.text, "a = 5");
    });

    it("lar dokumentet være ulagret når eleven avbryter lagringsdialogen", async () => {
      await noQuestion();
      await t.type("a = 5");
      await fs({ cancel: true });
      await t.page.keyboard.press("Control+s");
      await t.until(async () => (await fs()).picks.length === 1, "dialogen");
      await t.idle();
      // Avbrutt er avbrutt: velgeren åpnes ikke på nytt, og ingen melding om utløpt klikk (A2).
      assert.equal((await fs()).picks.length, 1, "ingen ny velger");
      assert.equal((await fs()).refused, 0, "ingen avvist velger");
      assert.equal(await t.page.getByText(/viste ikke filvelgeren/).count(), 0);
      assert.deepEqual((await fs()).writes, []);
      assert.deepEqual(await shown(), unsaved);
      assert.equal(await asks(), true);
      assert.equal(
        await t.page
          .getByRole("status")
          .getByText(/^Lagret «/)
          .count(),
        0,
      );
    });

    it("gir en melding og lar dokumentet være ulagret når skrivingen feiler", async () => {
      await noQuestion();
      await t.type("a = 5");
      const failures = [
        {
          label: "skrivefeil",
          change: { next: "Feil.setika", failWrite: "Disken er full" },
          message: /kunne ikke skrive til «Feil\.setika»: Disken er full/,
        },
        {
          label: "uten tillatelse",
          change: { next: "Feil.setika", failWrite: null, denyWrite: true },
          message: /ga ikke Setika lov til å skrive til «Feil\.setika»/,
        },
      ];
      for (const { label, change, message } of failures) {
        await fs(change);
        await t.page.keyboard.press("Control+s");
        await t.page.getByText(message).waitFor();
        await t.idle();
        assert.deepEqual((await fs()).writes, [], label);
        assert.deepEqual(await shown(), unsaved, label);
        assert.equal(await asks(), true, label);
        assert.equal(
          await t.page
            .getByRole("status")
            .getByText(/^Lagret «/)
            .count(),
          0,
        );
        // Ingen nedlasting å bekrefte: Fil-menyen kan ikke gjøre dokumentet lagret (A1).
        await t.page.getByRole("button", { name: /^(Arkiv|File):/ }).click();
        assert.equal(
          await t.page.getByRole("menuitem", { name: "Bekreft at filen ble lagret" }).count(),
          0,
          label,
        );
        await t.page.keyboard.press("Escape");
      }
      // Lagre i spørsmålet før Ny: feiler skrivingen, står spørsmålet og dokumentet.
      await fs({ denyWrite: false, failWrite: "Disken er full" });
      await t.menu("Ny");
      const before = dialog("Lagre endringene?");
      await before.getByRole("button", { name: /^Lagre/ }).click();
      await t.idle();
      assert.equal(await before.count(), 1, "spørsmålet står");
      assert.equal((await t.named("a"))?.text, "a = 5", "dokumentet står");
      assert.deepEqual((await fs()).writes, []);
      await before.getByRole("button", { name: "Avbryt", exact: true }).click();
      await t.idle();
      // Navnet eleven valgte, står; neste Ctrl+S prøver samme fil igjen uten dialog.
      await fs({ failWrite: null });
      await t.page.keyboard.press("Control+s");
      await receipt("Feil").waitFor();
      await t.idle();
      assert.equal((await fs()).picks.length, 1, "dialogen bare første gang");
      assert.deepEqual((await fs()).writes, ["Feil.setika"]);
      assert.deepEqual(await shown(), saved);
    });

    // En ny motor (panic) starter fra kopien. Er kopien av dette dokumentet, skrives det til samme
    // fil; er den eldre enn siste Åpne, kan den nye motoren ha et annet dokument, og filen glemmes.
    it("lagrer til samme fil etter en ny motor bare når kopien er av dokumentet", async () => {
      await noQuestion();
      await t.type("a = 5");
      await fs({ next: "A.setika" });
      await t.page.keyboard.press("Control+s");
      await receipt("A").waitFor();
      await t.idle();
      // Kopien tas 300 ms etter siste endring.
      await t.page.waitForTimeout(600);
      const first = t.page.workers().find((w) => w.url().includes("engine.worker"));
      await crash();
      await t.until(async () => (await t.named("a"))?.text === "a = 5", "a i den nye motoren");
      await t.idle();
      await t.page.keyboard.press("Control+s");
      await t.until(async () => (await fs()).writes.length === 2, "skrevet etter ny motor");
      await t.idle();
      assert.equal((await fs()).picks.length, 1, "samme fil uten dialog");
      // Ingen kopi tas etter Åpne: den nye motoren starter tomt, ikke fra dokumentet før (rettingsrunden F3).
      const second = await t.until(
        () => t.page.workers().find((w) => w.url().includes("engine.worker") && w !== first),
        "den nye motoren",
      );
      await second.evaluate(() => {
        const post = self.postMessage.bind(self);
        self.postMessage = (message, transfer) => {
          if (message.type !== "snapshot") post(message, transfer);
        };
      });
      await t.menu("Åpne …");
      await t.idle();
      await t.page.waitForTimeout(600);
      await second
        .evaluate(() => self.postMessage({ type: "crashed", reason: "test" }))
        .catch(lost);
      await t.until(
        () => t.errors.filter((e) => e.includes("motoren stoppet")).length === 2,
        "den tredje motoren",
      );
      await t.idle();
      assert.ok(!(await t.named("a")), "dokumentet før Åpne er tilbake");
      await t.page.keyboard.press("Control+s");
      await t.until(async () => (await fs()).picks.length === 3, "lagringsdialogen");
      assert.equal((await fs()).picks.at(-1)?.kind, "save");
      await t.idle();
      expectStops(2);
    });
  });

  // R3 T3-C-3: Arkiv sier hva webappen ikke gjør, over Lagre.
  // E38 punkt 12 (T3-C-5): utskriftsdialogen sier ikke at PDF er valget, så siden forklarer først.
  it("forklarer «Lagre som PDF» før «Eksporter PDF …» åpner utskriftsdialogen", async () => {
    await t.page.evaluate(() => {
      window.__printed = 0;
      window.print = () => {
        window.__printed++;
      };
    });
    const printed = () => t.page.evaluate(() => window.__printed);
    const button = t.page.getByRole("button", { name: "Eksporter PDF …", exact: true });
    const hint = t.page.getByRole("dialog", { name: "Lagre som PDF", exact: true });
    await button.click();
    await hint.waitFor();
    assert.match(await hint.innerText(), /Velg «Lagre som PDF» som skriver/);
    assert.equal(await printed(), 0, "dialogen kom før utskriften");

    // Avbryt gjør ingenting, og knappen står ikke igjen i «Lager PDF …».
    await hint.getByRole("button", { name: "Avbryt" }).click();
    await hint.waitFor({ state: "detached" });
    await t.idle();
    assert.equal(await printed(), 0);
    await button.waitFor();

    await button.click();
    await hint.getByRole("button", { name: "Åpne utskriftsdialogen" }).click();
    await t.until(async () => (await printed()) === 1, "utskriften startet");
    await hint.waitFor({ state: "detached" });
  });

  // Q54: Safe Exam Browser har ingen utskrift (`window.print()` gjør ingenting, uten noen melding),
  // så PDF-en lages av bilder av sidene. SEB-merket er testbryteren som slår på den veien i Chromium.
  it("laster ned en PDF av sidebilder i Safe Exam Browser, uten utskriftsdialog", async () => {
    await t.context.addInitScript(() => {
      window.SafeExamBrowser = { version: "test", security: {} };
      window.__printed = 0;
      window.print = () => {
        window.__printed++;
      };
    });
    await t.page.reload();
    await t.page.getByRole("tablist", { name: "Arbeidsområde" }).waitFor({ timeout: 10_000 });
    // Matematikk, graf, bilde og nok kode til flere sider.
    await t.casTypeAll("a)", "f(x) = x^2 - 2", "1/3 + sqrt(2)/2");
    await t.rpc("answer_set", { letter: "a", text: "Nullpunktene er ±√2." });
    const code = Array.from({ length: 180 }, (_, i) => `print(${i})`).join("\n");
    await t.rpc("python_set_code", { text: code });
    const png = await t.page.evaluate(() => {
      const canvas = document.createElement("canvas");
      canvas.width = 320;
      canvas.height = 160;
      canvas.getContext("2d").fillRect(20, 20, 200, 100);
      return canvas.toDataURL("image/png").split(",")[1];
    });
    await t.rpc("python_set_run", { code, output: "0\n", images: [{ base64: png, alt: "Figur" }] });
    await t.rpc("answer_attachments", { python: true });
    // Sidene finnes bare under eksporten; tell dem mens de står.
    await t.page.evaluate(() => {
      window.__pages = 0;
      new MutationObserver(() => {
        const n = document.querySelectorAll(".delivery-print .d-page").length;
        window.__pages = Math.max(window.__pages, n);
      }).observe(document.body, { childList: true, subtree: true });
    });

    await t.rpc("test_set_dialog_path", { name: "besvarelse.pdf" });
    await t.page.getByRole("button", { name: "Eksporter PDF …", exact: true }).click();
    const hint = t.page.getByRole("dialog", { name: "Lagre som PDF", exact: true });
    assert.match(await hint.innerText(), /teksten kan ikke markeres/);
    const download = t.page.waitForEvent("download");
    await hint.getByRole("button", { name: "Last ned PDF", exact: true }).click();
    await (await download).path();
    await t.page
      .getByRole("status")
      .filter({ hasText: "Nettleseren har startet nedlastingen av PDF-en" })
      .waitFor();
    await t.idle();
    assert.equal(await t.page.evaluate(() => window.__printed), 0);
    const expected = await t.page.evaluate(() => window.__pages);
    assert.ok(expected >= 3, `${expected} sider`);

    const file = join(t.work, "besvarelse.pdf");
    await t.until(() => existsSync(file), "den nedlastede fila");
    const { pages } = await readPdf(file);
    assert.equal(pages.length, expected);
    for (const [i, page] of pages.entries()) {
      assert.ok(isA4(page), `side ${i + 1}: ${page.width} × ${page.height}`);
      // Ett bilde med synlig innhold, og ingen tekst.
      assert.deepEqual([page.images, page.hasDrawing, page.text], [1, true, ""], `side ${i + 1}`);
    }
    console.log(`PDF av ${pages.length} sider: ${Math.round(statSync(file).size / 1024)} kB`);
  });

  // E87 (3): `modern-screenshot` sier ikke fra når et bilde ikke kom med i kopien av siden. Her
  // byttes bildet i kopien ut med en hvit piksel; eksporten skal stoppe i stedet for å laste ned en
  // PDF uten figuren.
  it("laster ikke ned en PDF av sidebilder der et bilde mangler", async () => {
    await t.context.addInitScript(() => {
      window.SafeExamBrowser = { version: "test", security: {} };
      const cloneNode = Object.getOwnPropertyDescriptor(Node.prototype, "cloneNode").value;
      Node.prototype.cloneNode = function (deep) {
        const copy = Reflect.apply(cloneNode, this, [deep]);
        if (this instanceof HTMLImageElement && this.closest(".delivery-print"))
          copy.src =
            "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7";
        return copy;
      };
    });
    await t.page.reload();
    await t.page.getByRole("tablist", { name: "Arbeidsområde" }).waitFor({ timeout: 10_000 });
    const png = await t.page.evaluate(() => {
      const canvas = document.createElement("canvas");
      canvas.width = 320;
      canvas.height = 160;
      canvas.getContext("2d").fillRect(20, 20, 200, 100);
      return canvas.toDataURL("image/png").split(",")[1];
    });
    await t.rpc("python_set_code", { text: "print(1)" });
    await t.rpc("python_set_run", {
      code: "print(1)",
      output: "1\n",
      images: [{ base64: png, alt: "Figur" }],
    });
    await t.rpc("answer_attachments", { python: true });
    await t.rpc("test_set_dialog_path", { name: "uten-figur.pdf" });
    await t.page.getByRole("button", { name: "Eksporter PDF …", exact: true }).click();
    const hint = t.page.getByRole("dialog", { name: "Lagre som PDF", exact: true });
    let downloaded = false;
    t.page.on("download", () => {
      downloaded = true;
    });
    await hint.getByRole("button", { name: "Last ned PDF", exact: true }).click();
    await t.page.getByRole("alert").filter({ hasText: "kunne ikke tegnes" }).waitFor();
    await t.idle();
    assert.equal(downloaded, false);
    assert.equal(existsSync(join(t.work, "uten-figur.pdf")), false);
  });

  // Safe Exam Browser kan ikke skrive ut: valgene for utskrift vises ikke, og ⌘P/Ctrl+P gjør ingenting (F1).
  it("viser ingen «Skriv ut» i Safe Exam Browser", async () => {
    await t.context.addInitScript(() => {
      window.SafeExamBrowser = { version: "test", security: {} };
    });
    await t.page.reload();
    await t.casConstruct("Punkt", [1, 1]);
    await t.show("Steg for steg");
    await t.page.getByRole("button", { name: "Lagre HTML …" }).waitFor();
    assert.equal(await t.page.getByRole("button", { name: "Skriv ut forklaringen" }).count(), 0);
    await t.idle();
    await t.page.getByRole("button", { name: /^(Arkiv|File):/ }).click();
    await t.page.getByRole("menuitem", { name: "Innstillinger …" }).waitFor();
    assert.equal(await t.page.getByRole("menuitem", { name: "Skriv ut …" }).count(), 0);
    await t.page.keyboard.press("Escape");
    await t.page.keyboard.press("ControlOrMeta+p");
    await t.idle();
    assert.equal(await t.page.getByRole("dialog", { name: "Utskrift" }).count(), 0);
  });

  // WKWebView kan være cross-origin-isolert uten en global `SharedArrayBuffer`
  // (e6019582:docs/python-spike-tauri.md); avbryt bruker da delt WebAssembly-minne.
  it("starter og kan avbryte uten en global SharedArrayBuffer", async () => {
    await t.context.addInitScript(() => {
      delete globalThis.SharedArrayBuffer;
    });
    await t.page.reload();
    await t.page.getByRole("tablist", { name: "Arbeidsområde" }).waitFor({ timeout: 10_000 });
    assert.equal(
      await t.page.evaluate(() => `${typeof SharedArrayBuffer} ${globalThis.crossOriginIsolated}`),
      "undefined true",
    );
    const { code } = await cancelled(slow(1), 1, 50);
    assert.equal(code, "cas.cancelled");
  });

  it("sier i Arkiv at dokumentet bare huskes i denne fanen", async () => {
    await t.press(t.page.getByRole("button", { name: /^Arkiv:/ }));
    await t.page
      .getByRole("menu", { name: "Arkiv" })
      .getByRole("group", { name: /^Nettleserversjon: dokumentet huskes bare i denne fanen/ })
      .getByRole("menuitem", { name: "Lagre", exact: true })
      .waitFor();
    await t.page.keyboard.press("Escape");
  });

  // R2-WEB L5-G-2: det som står i en celle uten Enter, er ikke sendt til motoren.
  it("spør før siden lukkes når en celle er endret uten Enter, ikke for bare fokus", async () => {
    await t.show("Regneark");
    await t.page.locator('[data-cell="A1"]').waitFor();
    await t.idle();
    const formula = t.page.getByRole("combobox", { name: "Formellinje" });
    await formula.click();
    await t.idle();
    assert.equal(await asks(), false, "bare fokus");
    await formula.fill("=12345+67890");
    await t.idle();
    assert.equal(await asks(), true, "endret celle");
  });

  // R2-WEB L1-G-2: toppteksten sendes først 400 ms etter siste tastetrykk.
  it("spør før siden lukkes når toppteksten ikke er sendt ennå", async () => {
    await t.page.getByRole("button", { name: "Besvarelse", exact: true }).click();
    await t.page.locator(".answer-sheet .delivery-side input:not([disabled])").first().waitFor();
    await t.idle();
    assert.equal(await asks(), false, "før toppteksten");
    await t.page.getByRole("textbox", { name: "Fag", exact: true }).fill("Matematikk R1");
    // Ingen kall underveis, men tidtakeren har ikke sendt utkastet ennå.
    const unsent = await t.page.evaluate(async () => {
      await window.__setikaIdle();
      const event = new Event("beforeunload", { cancelable: true });
      window.dispatchEvent(event);
      return event.defaultPrevented;
    });
    assert.equal(unsent, true, "rett etter skrivingen");
  });

  it("avbryter en lang CAS-utregning, og motoren regner videre etterpå", async () => {
    const { code, ms } = await cancelled(slow(1), 1, 50);
    assert.equal(code, "cas.cancelled");
    assert.ok(ms < 500, `svaret kom etter ${Math.round(ms)} ms`);
    assert.equal((await t.casRows()).length, 0, "den avbrutte raden er ikke lagret");
    const reply = await t.rpc("cas_eval", { row: 1, text: "1/3 + 1/4", mode: "exact", request: 2 });
    assert.equal(reply.row.output.text, "7/12");
  });

  // En panic stopper hele WebAssembly-instansen. Release-bygget har ingen kommando som gir panic, så
  // testen sender workerens melding om det selv; siden skal starte en ny motor fra kopien.
  it("starter motoren på nytt fra kopien når den har stoppet", async () => {
    await t.show("CAS");
    await t.casEnter(1, "a := 5");
    await t.until(async () => (await t.casRows()).length === 1, "rad 1");
    await t.idle();
    // Kopien tas 300 ms etter siste endring.
    await t.page.waitForTimeout(600);
    const engine = t.page.workers().find((w) => w.url().includes("engine.worker"));
    assert.ok(engine, "fant ikke motorens worker");
    await engine.evaluate(() => self.postMessage({ type: "crashed", reason: "test" })).catch(lost);
    await t.until(
      async () => (await t.casRows())[0]?.output?.text === "a = 5",
      "rad 1 i den nye motoren",
    );
    await t.casEnter(2, "a + 1");
    await t.until(
      async () => (await t.casRows())[1]?.output?.text === "6",
      "rad 2 i den nye motoren",
    );
    // Meldingen om stoppet motor er ventet her.
    const stopped = t.errors.filter((e) => e.includes("motoren stoppet"));
    assert.equal(stopped.length, 1);
    t.errors.splice(0, t.errors.length, ...t.errors.filter((e) => !stopped.includes(e)));
  });

  /** Er filen i arbeidsmappen lagret med disse bytene (kommaskilt)? */
  const savedAs = (name, bytes) => {
    try {
      return [...readFileSync(join(t.work, name))].join() === bytes;
    } catch {
      return false;
    }
  };
  /** Ber siden nettleseren om å spørre før den lukkes? (`beforeunload`, uten å lukke den.) */
  const closingAsks = () =>
    t.page.evaluate(() => {
      const event = new Event("beforeunload", { cancelable: true });
      window.dispatchEvent(event);
      return event.defaultPrevented;
    });

  // E36 (2), L5-C-6: en kopi den nye motoren ikke kan bygge opp, skal ikke gå tapt. Testen legger en
  // ødelagt kopi inn som den siste (workeren melder `snapshot`, som siden tar imot) og lar så motoren stoppe.
  it("beholder kopien og tilbyr den som nedlasting når gjenopprettingen feiler", async () => {
    await t.show("CAS");
    await t.casEnter(1, "a := 5");
    await t.until(async () => (await t.casRows()).length === 1, "rad 1");
    await t.idle();
    await t.page.waitForTimeout(600);
    const engine = t.page.workers().find((w) => w.url().includes("engine.worker"));
    assert.ok(engine, "fant ikke motorens worker");
    await engine
      .evaluate(() => {
        const document = new Uint8Array([7, 8, 9]);
        self.postMessage({
          type: "snapshot",
          snapshot: { document, settings: "{}", extras: "{}", title: "", dirty: true, active: 0 },
        });
        self.postMessage({ type: "crashed", reason: "test" });
      })
      .catch(lost);
    const dialog = t.page.getByRole("dialog", { name: "Dokumentet kunne ikke hentes tilbake" });
    await dialog.waitFor();
    // Må besvares: Esc lukker ikke.
    await t.page.keyboard.press("Escape");
    await dialog.waitFor();
    // Den tomme motoren tar egne kopier; de skal ikke erstatte den eleven kan laste ned.
    await t.rpc("cas_eval", { row: 1, text: "b := 1", mode: "exact", request: 3 });
    await t.page.waitForTimeout(600);
    const saved = t.page.waitForEvent("download");
    await dialog.getByRole("button", { name: "Last ned kopien", exact: true }).click();
    const file = await saved;
    assert.equal(file.suggestedFilename(), "Setika-kopi.setika");
    const question = dialog.getByText("Ble filen lagret?");
    await question.waitFor();
    await t.until(() => savedAs("Setika-kopi.setika", "7,8,9"), "kopien ble lagret med innholdet");
    // Siden vet ikke om lagringen ble avbrutt: Esc og Nei forkaster ingenting.
    await t.page.keyboard.press("Escape");
    await question.waitFor();
    await dialog.getByRole("button", { name: "Nei, last ned på nytt", exact: true }).click();
    await dialog.getByRole("button", { name: "Last ned kopien", exact: true }).waitFor();
    const again = t.page.waitForEvent("download");
    await dialog.getByRole("button", { name: "Last ned kopien", exact: true }).click();
    await again;
    await question.waitFor();
    // Kopien står også mot lukking til eleven har svart ja.
    assert.equal(await closingAsks(), true, "spør ved lukking mens kopien står");
    await dialog.getByRole("button", { name: "Ja, filen er lagret", exact: true }).click();
    await dialog.waitFor({ state: "detached" });
    expectStops(1);
  });

  /** Kopien under fanens nøkkel (de tre første bytene) og redningskopien i lageret. */
  const storedCopies = () =>
    t.page.evaluate(
      () =>
        new Promise((done) => {
          const tab = sessionStorage.getItem("setika.tab");
          const opening = indexedDB.open("setika-web");
          opening.onsuccess = () => {
            const objects = opening.result.transaction("copies").objectStore("copies");
            const main = objects.get(tab);
            const rescue = objects.get(`${tab}/rescue`);
            const bytes = (found) => (found ? [...found.copy.document].slice(0, 3).join() : null);
            rescue.onsuccess = () => {
              opening.result.close();
              done({ main: bytes(main.result), rescue: bytes(rescue.result) });
            };
          };
        }),
    );

  /** Legg en kopi motoren ikke kan bygge opp, inn som den siste, og la motoren stoppe. */
  async function unreadableCopyThenCrash() {
    await t.show("CAS");
    await t.casEnter(1, "a := 5");
    await t.until(async () => (await t.casRows()).length === 1, "rad 1");
    await t.idle();
    await t.page.waitForTimeout(600);
    const engine = t.page.workers().find((w) => w.url().includes("engine.worker"));
    assert.ok(engine, "fant ikke motorens worker");
    await engine
      .evaluate(() => {
        const document = new Uint8Array([7, 8, 9]);
        self.postMessage({
          type: "snapshot",
          snapshot: { document, settings: "{}", extras: "{}", title: "", dirty: true, active: 0 },
        });
        self.postMessage({ type: "crashed", reason: "test" });
      })
      .catch(lost);
    const dialog = t.page.getByRole("dialog", { name: "Dokumentet kunne ikke hentes tilbake" });
    await dialog.waitFor();
    return dialog;
  }

  // E89: går flyttingen til redningskopien ikke (fullt lager), prøves den igjen ved neste kopi, så
  // nye kopier ikke venter på at eleven svarer i dialogen. Redningskopien går ikke tapt.
  it("prøver flyttingen til redningskopien igjen, så nye kopier tas før eleven har svart", async () => {
    await t.page.evaluate(() => {
      const put = Object.getOwnPropertyDescriptor(IDBObjectStore.prototype, "put").value;
      let failing = 1;
      IDBObjectStore.prototype.put = function (record, ...rest) {
        if (record?.rescue && failing-- > 0) throw new DOMException("fullt", "QuotaExceededError");
        return Reflect.apply(put, this, [record, ...rest]);
      };
    });
    await unreadableCopyThenCrash();
    await t.until(async () => (await storedCopies()).main === "7,8,9", "kopien står der den var");
    await t.rpc("cas_eval", { row: 1, text: "b := 1", mode: "exact", request: 3 });
    await t.until(async () => {
      const { main, rescue } = await storedCopies();
      return rescue === "7,8,9" && main !== null && main !== "7,8,9";
    }, "redningskopien er flyttet, og en ny kopi er tatt");
    expectStops(1);
  });

  // E36 (7): etter «Ja, filen er lagret» er den forkastede kopien ikke lenger den motoren starter fra,
  // så et nytt stopp før neste kopi gir ikke dialogen eller lukkeadvarselen tilbake.
  it("gir ikke dialogen tilbake når motoren stopper igjen etter at kopien er forkastet", async () => {
    const dialog = await unreadableCopyThenCrash();
    // «Forkast kopien …» spør først, og «Behold» går tilbake til valgene.
    await dialog.getByRole("button", { name: "Forkast kopien …", exact: true }).click();
    await dialog.getByRole("button", { name: "Forkast", exact: true }).waitFor();
    await dialog.getByRole("button", { name: "Behold", exact: true }).click();
    await dialog.getByRole("button", { name: "Last ned kopien", exact: true }).click();
    await dialog.getByText("Ble filen lagret?").waitFor();
    await dialog.getByRole("button", { name: "Ja, filen er lagret", exact: true }).click();
    await dialog.waitFor({ state: "detached" });
    await crash();
    await t.until(
      () => t.errors.filter((e) => e.includes("motoren stoppet")).length === 2,
      "stopp 2",
    );
    await t.show("CAS");
    await t.idle();
    await t.page.waitForTimeout(600);
    assert.equal(await dialog.count(), 0, "dialogen kom tilbake");
    assert.equal(await closingAsks(), false, "spør ved lukking");
    expectStops(2);
  });

  // F3 (W32): en gyldig kopi som ikke kan bygges opp av en annen grunn (innstillingene er ødelagt).
  // Testen tar den ekte kopien fra motoren, ødelegger bare innstillingene og lar motoren stoppe;
  // den nedlastede filen er dokumentet, og kan åpnes med elevens innhold.
  it("tilbyr en gyldig kopi som kan åpnes, når gjenopprettingen feiler av en annen grunn", async () => {
    await t.show("CAS");
    const engine = t.page.workers().find((w) => w.url().includes("engine.worker"));
    assert.ok(engine, "fant ikke motorens worker");
    // Husk siste kopi motoren melder, før siden får den.
    await engine.evaluate(() => {
      const post = self.postMessage.bind(self);
      self.postMessage = (message, transfer) => {
        if (message?.type === "snapshot") self.__copy = Array.from(message.snapshot.document);
        post(message, transfer);
      };
    });
    await t.casEnter(1, "a := 5");
    await t.until(async () => (await t.casRows()).length === 1, "rad 1");
    await t.idle();
    await t.until(() => engine.evaluate(() => self.__copy?.length > 0), "en kopi fra motoren");
    const copy = await engine.evaluate(() => self.__copy);
    await engine
      .evaluate(() => {
        self.postMessage({
          type: "snapshot",
          snapshot: {
            document: new Uint8Array(self.__copy),
            settings: "ikke json",
            extras: "{}",
            title: "",
            dirty: true,
            active: 0,
          },
        });
        self.postMessage({ type: "crashed", reason: "test" });
      })
      .catch(lost);
    const dialog = t.page.getByRole("dialog", { name: "Dokumentet kunne ikke hentes tilbake" });
    await dialog.waitFor();
    await dialog.getByRole("button", { name: "Last ned kopien", exact: true }).click();
    await dialog.getByText("Ble filen lagret?").waitFor();
    await dialog.getByRole("button", { name: "Ja, filen er lagret", exact: true }).click();
    await dialog.waitFor({ state: "detached" });
    const bytes = readFileSync(join(t.work, "Setika-kopi.setika"));
    assert.ok(bytes.length > 3, "filen er et dokument");
    assert.equal([...bytes].join(), copy.join(), "filen er kopien motoren tok");
    // Filen åpnes i den nye (tomme) motoren, og raden til eleven er der.
    await t.rpc("test_set_dialog_path", { name: "Setika-kopi.setika" });
    await t.rpc("open", {});
    await t.until(
      async () => (await t.casRows())[0]?.output?.text === "a = 5",
      "elevens rad i den åpnede kopien",
    );
    expectStops(1);
  });

  // En ekte panic skjer midt i et kall. Her svarer workeren «stoppet» på neste kall i stedet for å
  // regne, to ganger på rad innen to sekunder: hver nye motor har andre oppgave-id-er.
  it("regner videre når et kall stopper motoren, også to ganger på rad", async () => {
    await t.show("CAS");
    await t.casEnter(1, "a := 5");
    await t.until(async () => (await t.casRows()).length === 1, "rad 1");
    await t.idle();
    await t.page.waitForTimeout(600);
    let before;
    for (const round of [1, 2]) {
      const engine = await t.until(
        () => t.page.workers().find((w) => w.url().includes("engine.worker") && w !== before),
        `motor ${round}`,
      );
      before = engine;
      await engine.evaluate(() =>
        self.addEventListener(
          "message",
          (event) => {
            event.stopImmediatePropagation();
            self.postMessage({ type: "crashed", reason: "test" });
          },
          { capture: true, once: true },
        ),
      );
      await t.casEnter(2, `a + ${round}`);
      await t.idle();
    }
    await t.casEnter(2, "a + 1");
    await t.until(
      async () => (await t.casRows())[1]?.output?.text === "6",
      "rad 2 i den tredje motoren",
    );
    assert.equal((await t.casRows())[0]?.output?.text, "a = 5");
    const stopped = t.errors.filter((e) => e.includes("motoren stoppet"));
    assert.equal(stopped.length, 2, t.errors.join("\n"));
    t.errors.splice(0, t.errors.length, ...t.errors.filter((e) => !stopped.includes(e)));
  });
});
