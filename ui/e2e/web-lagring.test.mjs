// Lagring per fane i webappen (V1, E36 (1) og (5), E39, docs/webapp.md «Lagring per fane»):
// omlasting, to faner, lukking med bekreftelse og krasj. Kjøres med
// `pnpm -C ui e2e:web e2e/web-lagring.test.mjs`; utenfor webmodus hoppes fila over.
//
// Faner i samme nettleserkontekst deler lager (IndexedDB, localStorage), men ikke sessionStorage,
// som i en ekte nettleser. Et krasj er en side som lukkes uten at `pagehide` når appen
// (`crash`); i Chromium er det også prøvd med et ekte krasj av siden (CDP).
import assert from "node:assert/strict";
import { existsSync, statSync } from "node:fs";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { BROWSER, start, WEB } from "./harness.mjs";

let t;

describe("Webappen husker dokumentet per fane", {
  skip: !WEB && "bare i webmodus (E2E_WEB=1)",
}, () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(async () => {
    await t.reset();
    // En markør fra en lukket fane regnes som gammel med en gang, så testene slipper å vente ut
    // betenkningstiden (`CLOSED_GRACE_MS` i `web/persist.ts`). Omlasting bruker bare at markøren finnes.
    await t.context.addInitScript(() => {
      // Før appens egen lytter, så `crash` kan hindre at den får vite at siden forlates.
      addEventListener(
        "pagehide",
        (event) => {
          if (window.name === "krasjer") event.stopImmediatePropagation();
        },
        true,
      );
      // Bare appens sider har lageret; en markør av nuller tilhører en levende fane (`ALIVE`).
      if (!location.protocol.startsWith("http")) return;
      // Testene av ny lasting av samme adresse trenger markørens ekte tidspunkt.
      if (sessionStorage.getItem("test.fersk")) return;
      for (const key of Object.keys(localStorage)) {
        if (key.startsWith("setika.closed.") && /[^0]/.test(localStorage.getItem(key))) {
          localStorage.setItem(key, "1");
        }
      }
    });
    // Reset åpnet siden før skriptet var satt inn; last den på nytt, så alle faner starter likt.
    await t.page.reload();
    await ready(t.page);
  });
  afterEach(async () => {
    for (const page of t.context.pages()) {
      if (page !== t.page && !page.isClosed()) await page.close().catch(() => undefined);
    }
    assert.deepEqual(
      t.errors.filter((error) => !/motoren stoppet/.test(error)),
      [],
      "feil i konsollen",
    );
  });

  const ready = (page) =>
    page.getByRole("tablist", { name: /^(Arbeidsområde|Workspace)$/ }).waitFor();
  /** Kall en kommando i motoren i `page` (utenom grensesnittet). */
  /** Vent til `check` gir sant. Harnessens `until` hviler på `t.page`, som testene her lukker. */
  const until = async (check, what, timeout = 20_000) => {
    const end = Date.now() + timeout;
    while (!(await check())) {
      if (Date.now() > end) throw new Error(`ventet forgjeves på ${what}`);
      await new Promise((done) => setTimeout(done, 100));
    }
  };
  const READS = new Set(["cas_rows", "app_settings"]);
  const edited = new WeakMap();
  const call = async (page, command, args = {}) => {
    await page.waitForFunction(() => window.__setikaRpc);
    // Tidspunktet tas i siden når svaret kommer: kopien motoren tar etter endringen, skrives etter
    // det. Tatt her etter rundturen kunne kopien under last alt være skrevet, og `kept` ventet
    // forgjeves.
    const [reply, at] = await page.evaluate(
      async ([c, a]) => [await window.__setikaRpc(c, a), Date.now()],
      [command, args],
    );
    if (reply.error) throw new Error(reply.error.message);
    if (!READS.has(command)) edited.set(page, at);
    return reply.ok;
  };
  /** Skriv en CAS-rad i `page` som siste rad. */
  const enter = async (page, text) => {
    const row = (await call(page, "cas_rows")).length + 1;
    await call(page, "cas_eval", { row, text, mode: "exact", request: 100 + row });
  };
  const outputs = async (page) =>
    (await call(page, "cas_rows")).map((row) => row.output?.text ?? null);
  /** Det som ligger i lageret nå: nøkkel, fane og om kopien har noe ulagret. */
  const stored = (page) =>
    page.evaluate(
      () =>
        new Promise((done, failed) => {
          const opening = indexedDB.open("setika-web");
          opening.onerror = () => failed(opening.error);
          opening.onsuccess = () => {
            const db = opening.result;
            const all = db.transaction("copies").objectStore("copies").getAll();
            all.onerror = () => failed(all.error);
            all.onsuccess = () => {
              db.close();
              done(
                all.result.map((r) => ({
                  key: r.key,
                  tab: r.tab,
                  rescue: r.rescue,
                  dirty: r.copy.dirty,
                  title: r.copy.title,
                  savedAt: r.savedAt,
                })),
              );
            };
          };
        }),
    );
  /**
   * Vent til fanen har skrevet en kopi av det som står nå. Motoren tar kopien 300 ms etter siste
   * endring og lageret skriver den med tidspunktet. En kopi skrevet etter testens siste endring
   * (`since`, ellers siste kall som endret noe) inneholder altså alt testen har gjort.
   */
  const kept = async (page, what, since = edited.get(page) ?? 0) => {
    const tab = await page.evaluate(() => sessionStorage.getItem("setika.tab"));
    await until(
      async () => (await stored(page)).some((r) => r.key === tab && r.savedAt > since),
      what,
    );
  };
  /** Gi siden en brukeraktivering (klikk), som filvelgeren krever når kallet kommer utenfra. */
  const activate = (page) => page.locator("body").click({ position: { x: 2, y: 2 } });
  /** Åpne en ny fane i samme kontekst. */
  const newTab = async () => {
    const page = await t.context.newPage();
    page.setDefaultTimeout(30_000);
    await page.goto(t.url);
    await ready(page);
    return page;
  };
  /**
   * Et krasj: fanen forsvinner uten at `pagehide` når appen, så markøren for lukking mangler.
   * (I en ekte nettleser skjer det når prosessen dør; `pagehide` kommer aldri.)
   */
  const crash = async (page) => {
    await page.evaluate(() => {
      window.name = "krasjer";
    });
    await page.close({ runBeforeUnload: false });
  };
  const dialog = (page, name) => page.getByRole("dialog", { name, exact: true });
  /** Vent til lageret har akkurat disse fanene (nøkler uten rescue). */
  const tabsIn = async (page) =>
    (await stored(page)).filter((record) => !record.rescue).map((record) => record.tab);

  // V1 punkt 1: omlasting i samme fane gir tilbake dokumentet og appvalgene (verktøybiblioteket
  // i testen under); ingen dialog (det er ikke et krasj).
  it("gir tilbake dokument og appvalg etter omlasting", async () => {
    const page = t.page;
    await enter(page, "a := 5");
    await enter(page, "b := a + 1");
    const settings = await call(page, "app_settings");
    await call(page, "set_app_settings", { settings: { ...settings, dyslexia: true } });
    await kept(page, "kopien av dokumentet");
    await page.reload();
    await ready(page);
    assert.deepEqual(await outputs(page), ["a = 5", "b = 6"]);
    assert.equal((await call(page, "app_settings")).dyslexia, true, "appvalget");
    assert.equal(
      await dialog(page, "Gjenopprette arbeid?").count(),
      0,
      "ingen gjenopprettingsdialog",
    );
    // Fanen har fortsatt bare ett sett kopier, under samme id.
    assert.equal((await tabsIn(page)).length, 1);
  });

  // V1: egne verktøy i appens bibliotek er en del av kopien.
  it("gir tilbake verktøybiblioteket etter omlasting", async () => {
    const page = t.page;
    await enter(page, "A = (0, 0)");
    await enter(page, "B = (2, 1)");
    await enter(page, "s = Segment(A, B)");
    const objects = (await call(page, "ui_snapshot")).objects.items;
    const id = (name) => objects.find((o) => o.name === name)?.id;
    await call(page, "customtool_create", {
      name: "MinLinje",
      inputs: [id("A"), id("B")],
      outputs: [id("s")],
      library: true,
    });
    assert.equal((await call(page, "customtool_list")).library[0]?.name, "MinLinje");
    await kept(page, "kopien med verktøyet");
    await page.reload();
    await ready(page);
    assert.equal((await call(page, "customtool_list")).library[0]?.name, "MinLinje");
  });

  // Q21/E36 (1): to faner deler ikke tilstand; hver er en egen versjon av appen.
  it("gir hver fane sitt eget dokument, også gjennom omlasting", async () => {
    const first = t.page;
    await enter(first, "a := 1");
    await kept(first, "kopien i fane 1");
    const second = await newTab();
    assert.deepEqual(await outputs(second), [], "den nye fanen starter tom");
    await enter(second, "b := 2");
    await kept(second, "kopien i fane 2");
    assert.deepEqual(await outputs(first), ["a = 1"], "fane 1 er urørt");
    assert.equal((await tabsIn(first)).length, 2, "to kopier, én per fane");
    await first.reload();
    await ready(first);
    await second.reload();
    await ready(second);
    assert.deepEqual(await outputs(first), ["a = 1"]);
    assert.deepEqual(await outputs(second), ["b = 2"]);
    for (const page of [first, second]) {
      assert.equal(await dialog(page, "Gjenopprette arbeid?").count(), 0);
    }
  });

  // Samme fil åpnet i to faner er to separate dokumenter: å endre det ene rører ikke det andre.
  it("gjør samme fil åpnet i to faner til to separate dokumenter", async () => {
    const first = t.page;
    await enter(first, "a := 1");
    await t.rpc("test_set_dialog_path", { name: "Delt.setika" });
    await call(first, "save", { saveAs: true });
    const file = `${t.work}/Delt.setika`;
    await until(() => existsSync(file) && statSync(file).size > 0, "filen i arbeidsmappen");
    const second = await newTab();
    // Velgeren til den første siden gir filen testen har valgt (harnessen); den andre får den her.
    second.on("filechooser", (chooser) => chooser.setFiles([file]));
    await call(first, "new_document");
    await activate(first);
    await call(first, "open", {});
    await activate(second);
    await call(second, "open", {});
    assert.deepEqual(await outputs(first), ["a = 1"]);
    assert.deepEqual(await outputs(second), ["a = 1"]);
    await enter(first, "p := 10");
    await enter(second, "q := 20");
    await kept(first, "kopien i fane 1");
    await kept(second, "kopien i fane 2");
    await first.reload();
    await ready(first);
    await second.reload();
    await ready(second);
    assert.deepEqual(await outputs(first), ["a = 1", "p = 10"]);
    assert.deepEqual(await outputs(second), ["a = 1", "q = 20"]);
  });

  // En duplisert fane arver sessionStorage, og dermed id-en til den som lever. Den skal ikke ta over
  // kopien til den andre: Web Lock på id-en viser at den er i bruk.
  it("lar en duplisert fane starte tom uten å røre kopien til originalen", async () => {
    const first = t.page;
    await enter(first, "a := 1");
    await kept(first, "kopien i fane 1");
    const id = await first.evaluate(() => sessionStorage.getItem("setika.tab"));
    const copy = await t.context.newPage();
    await copy.addInitScript((value) => {
      if (!sessionStorage.getItem("setika.tab")) sessionStorage.setItem("setika.tab", value);
    }, id);
    await copy.goto(t.url);
    await ready(copy);
    assert.deepEqual(await outputs(copy), [], "dupliseringen starter tom");
    const mine = await copy.evaluate(() => sessionStorage.getItem("setika.tab"));
    assert.notEqual(mine, id, "den fikk en ny id");
    await enter(copy, "r := 3");
    await kept(copy, "kopien i den duplisterte fanen");
    await first.reload();
    await ready(first);
    await copy.reload();
    await ready(copy);
    assert.deepEqual(await outputs(first), ["a = 1"]);
    assert.deepEqual(await outputs(copy), ["r = 3"]);
  });

  // E36 (1), E39 og punkt 3: lukker eleven fanen, spør nettleseren; blir hen stående, tilbys
  // nedlasting; lukkes fanen, slettes kopien i nettleseren, og ingen gjenopprettingsdialog kommer.
  describe("lukking med bekreftelse", () => {
    /** Lukk fanen slik brukeren gjør, og svar på spørsmålet fra nettleseren med `accept`. */
    const closeAsking = async (page, accept) => {
      page.removeAllListeners("dialog");
      // `close` venter ikke på spørsmålet: siden blir stående til det er besvart.
      const asking = page.waitForEvent("dialog", { timeout: 5000 }).catch(() => null);
      await page.close({ runBeforeUnload: true });
      const question = await asking;
      if (!question) return false;
      if (accept) await question.accept();
      else await question.dismiss();
      return question.type() === "beforeunload";
    };

    it("blir stående med tilbud om nedlasting når eleven avbryter lukkingen", async () => {
      const page = t.page;
      await t.show("CAS");
      const since = Date.now();
      await t.casEnter(1, "a := 5");
      await until(async () => (await t.casRows()).length === 1, "rad 1");
      await kept(page, "kopien", since);
      // Nettleseren spør bare etter at siden har fått et klikk eller en tast; testen har skrevet.
      assert.equal(await closeAsking(page, false), true, "nettleseren spurte");
      const offer = dialog(page, "Dokumentet er ikke lagret");
      await offer.waitFor();
      assert.equal(page.isClosed(), false, "fanen står");
      await t.answerDownloads();
      const download = page.waitForEvent("download");
      await offer.getByRole("button", { name: "Last ned dokumentet", exact: true }).click();
      assert.match((await download).suggestedFilename(), /\.setika$/);
      await offer.waitFor({ state: "detached" });
      // En egen nedlasting, ikke en lagring: ingen spørsmål om den, og dokumentet er ikke lagret.
      await t.idle();
      assert.equal(await dialog(page, "Ble filen lagret?").count(), 0);
      assert.equal(await page.locator(".filstatus").innerText(), "Ikke lagret");
      // T31: med kopien lastet ned går ingenting tapt, så omlasting og lukking spør ikke, før neste endring.
      const asks = () =>
        page.evaluate(() => {
          const event = new Event("beforeunload", { cancelable: true });
          window.dispatchEvent(event);
          return event.defaultPrevented;
        });
      assert.equal(await asks(), false, "spør ikke etter nedlastingen");
      await t.casEnter(2, "b := 7");
      await until(async () => (await t.casRows()).length === 2, "rad 2");
      assert.equal(await asks(), true, "spør igjen etter en ny endring");
    });

    // T31: i appens dialog kan eleven laste siden på nytt likevel. Det siste eleven skrev, er med
    // (kopien tas og skrives før omlastingen), og nettleseren spør ikke igjen.
    it("laster siden på nytt fra dialogen, uten nytt spørsmål og uten å miste det siste", async () => {
      const page = t.page;
      await t.show("CAS");
      await t.casEnter(1, "a := 5");
      await until(async () => (await t.casRows()).length === 1, "rad 1");
      await kept(page, "kopien");
      await t.casEnter(2, "b := 7");
      await until(async () => (await t.casRows()).length === 2, "rad 2");
      // Omlasting med en gang: nettleseren spør, eleven blir stående, og appens dialog kommer.
      page.removeAllListeners("dialog");
      const asking = page.waitForEvent("dialog", { timeout: 5000 }).catch(() => null);
      void page.reload().catch(() => undefined);
      const question = await asking;
      assert.equal(question?.type(), "beforeunload", "nettleseren spurte");
      await question.dismiss();
      const offer = dialog(page, "Dokumentet er ikke lagret");
      await offer.waitFor();
      // Dialogen krever et svar: ingen lukkekryss (D334).
      assert.equal(await offer.getByRole("button", { name: "Lukk dialogen" }).count(), 0);
      let asked = 0;
      page.on("dialog", (d) => {
        asked++;
        void d.accept();
      });
      const loaded = page.waitForEvent("load");
      // Dialogen står åpen og sperrer arbeidsflaten mens kopien tas, så ingenting skrives etter
      // kopien (F1). Sjekkes rett etter klikket (Solid oppdaterer siden etter hendelsen), før
      // kopien er tatt og siden lastes på nytt.
      const during = await page.evaluate(async () => {
        const button = [...document.querySelectorAll("dialog[open] button")].find(
          (b) => b.textContent === "Last inn siden på nytt",
        );
        button.click();
        await new Promise((resolve) => setTimeout(resolve, 0));
        const open = document.querySelector("dialog[open]");
        return {
          open: open !== null,
          disabled: [...(open?.querySelectorAll("button") ?? [])].every((b) => b.disabled),
        };
      });
      assert.deepEqual(during, { open: true, disabled: true }, "dialogen sperrer mens kopien tas");
      await loaded;
      await ready(page);
      await until(async () => (await outputs(page)).length === 2, "radene etter omlastingen");
      assert.deepEqual(await outputs(page), ["a = 5", "b = 7"]);
      assert.equal(asked, 0, "nettleseren spurte ikke ved omlastingen");
      assert.equal(await dialog(page, "Dokumentet er ikke lagret").count(), 0);
      assert.equal(await dialog(page, "Gjenopprette arbeid?").count(), 0);
      // Arbeidet er tilbake, men fortsatt ikke lagret som fil.
      await t.idle();
      assert.equal(await page.locator(".filstatus").innerText(), "Ikke lagret");
    });

    it("laster ikke på nytt når fanens id ikke overlever omlastingen, og spør igjen etterpå", async () => {
      const page = t.page;
      await t.show("CAS");
      await t.casEnter(1, "a := 5");
      await until(async () => (await t.casRows()).length === 1, "rad 1");
      await kept(page, "kopien");
      // Som når `sessionStorage` ikke kunne skrives: etter omlastingen ville siden fått en ny id, og
      // kopien regnes som lukket (F3).
      await page.evaluate(() => sessionStorage.removeItem("setika.tab"));
      const ask = async () => {
        page.removeAllListeners("dialog");
        const asking = page.waitForEvent("dialog", { timeout: 5000 }).catch(() => null);
        void page.reload().catch(() => undefined);
        const question = await asking;
        assert.equal(question?.type(), "beforeunload", "nettleseren spurte");
        await question.dismiss();
      };
      await ask();
      const offer = dialog(page, "Dokumentet er ikke lagret");
      await offer.waitFor();
      await offer.getByRole("button", { name: "Last inn siden på nytt", exact: true }).click();
      await page.getByText("Siden ble ikke lastet på nytt").waitFor();
      // Dialogen står der fortsatt, og eleven kan velge igjen.
      await offer.getByRole("button", { name: "Fortsett å arbeide", exact: true }).click();
      await offer.waitFor({ state: "detached" });
      assert.deepEqual(await outputs(page), ["a = 5"]);
      // Etter en ny endring spør nettleseren igjen før omlasting: unntaket gjaldt ikke (F2).
      await t.casEnter(2, "b := 7");
      await until(async () => (await t.casRows()).length === 2, "rad 2");
      await ask();
      await dialog(page, "Dokumentet er ikke lagret").waitFor();
    });

    // En lukket fane som åpnes igjen, har fanens sessionStorage og markøren, men er ingen omlasting.
    it("sletter kopien, og viser den ikke, når siden kommer tilbake uten omlasting", async () => {
      const page = t.page;
      await enter(page, "a := 5");
      await kept(page, "kopien");
      const before = await tabsIn(page);
      await page.goto("about:blank");
      await page.goto(t.url);
      await ready(page);
      assert.deepEqual(await outputs(page), []);
      assert.ok(!(await tabsIn(page)).includes(before[0]), "kopien slettet");
      assert.equal(await dialog(page, "Gjenopprette arbeid?").count(), 0);
    });

    // Rader som ikke er regnet ut, er ikke med i dokumentet eller nedlastingen (D396, #220).
    it("spør når bare en rad ikke er regnet ut, og tilbudet om nedlasting sier hvilken", async () => {
      const page = t.page;
      await t.show("CAS");
      const note = (row) => page.getByText(`blir ikke lagret: rad ${row}.`);
      // Dokumentet er tomt og ikke ulagret; bare det skrevne ville gått tapt.
      await t.casSet(1, "a + 1");
      await t.idle();
      assert.equal(await closeAsking(page, false), true, "nettleseren spurte");
      const rows = dialog(page, "Ikke alt er regnet ut");
      await rows.waitFor();
      assert.equal(await rows.locator(note(1)).count(), 1);
      await rows.getByRole("button", { name: "Gå tilbake", exact: true }).click();
      await rows.waitFor({ state: "detached" });
      await t.casEnter(1, "a := 5");
      await until(async () => (await t.casRows()).length === 1, "rad 1");
      await t.casSet(2, "a + 1");
      await t.idle();
      assert.equal(await closeAsking(page, false), true, "nettleseren spurte");
      const offer = dialog(page, "Dokumentet er ikke lagret");
      await offer.waitFor();
      assert.equal(await offer.locator(note(2)).count(), 1);
      await t.answerDownloads();
      const download = page.waitForEvent("download");
      await offer.getByRole("button", { name: "Last ned dokumentet", exact: true }).click();
      await download;
      await offer.waitFor({ state: "detached" });
      await page.getByRole("status").filter({ hasText: "blir ikke lagret: rad 2." }).waitFor();
    });

    it("sletter kopien når lukkingen er bekreftet, og tilbyr den ikke senere", async () => {
      const page = t.page;
      await t.show("CAS");
      const since = Date.now();
      await t.casEnter(1, "a := 5");
      await until(async () => (await t.casRows()).length === 1, "rad 1");
      await kept(page, "kopien", since);
      const before = await tabsIn(page);
      assert.equal(before.length, 1);
      assert.equal(await closeAsking(page, true), true, "nettleseren spurte");
      await until(() => page.isClosed(), "at fanen lukkes");
      // En ny fane rydder (markøren er gammel): kopien er borte, og ingenting tilbys.
      const next = await newTab();
      await until(
        async () => (await tabsIn(next)).every((tab) => tab !== before[0]),
        "kopien slettet",
      );
      assert.equal(await dialog(next, "Gjenopprette arbeid?").count(), 0);
      assert.deepEqual(await outputs(next), []);
    });

    it("sletter også en kopi uten ulagrede endringer når fanen lukkes", async () => {
      const page = t.page;
      await enter(page, "a := 1");
      await call(page, "new_document");
      await kept(page, "kopien av det tomme dokumentet");
      assert.equal((await stored(page)).length, 1);
      // En tom side er ikke ulagret etter omlasting heller: nettleseren spør ikke ved lukking.
      await page.reload();
      await ready(page);
      await activate(page);
      // Mens oppstartens kall er underveis, spør siden uansett (`hasUnsentEdits`); vent til de er ferdige.
      await page.waitForTimeout(1000);
      assert.equal(await closeAsking(page, true), false, "ingen spørsmål for et tomt dokument");
      await until(() => page.isClosed(), "at fanen lukkes");
      const next = await newTab();
      await until(async () => (await stored(next)).length === 0, "kopien slettet");
      assert.equal(await dialog(next, "Gjenopprette arbeid?").count(), 0);
    });
  });

  // E39: krasjer nettleseren, blir dataene liggende og tilbys neste gang appen åpnes.
  describe("krasj", () => {
    const recover = (page) => dialog(page, "Gjenopprette arbeid?");

    it("tilbyr kopien neste gang appen åpnes, og gjenoppretter den", async () => {
      const page = t.page;
      await enter(page, "a := 5");
      await enter(page, "b := a * 2");
      await kept(page, "kopien");
      await crash(page);
      const next = await newTab();
      await recover(next).waitFor();
      assert.equal(await recover(next).getByRole("listitem").count(), 1);
      await recover(next).getByRole("button", { name: "Gjenopprett", exact: true }).click();
      await recover(next).waitFor({ state: "detached" });
      await until(async () => (await outputs(next)).join() === "a = 5,b = 10", "dokumentet");
      // Fanen har nå sin egen kopi; originalen står, men tilbys ikke mer (F11).
      await kept(next, "kopien i den nye fanen");
      assert.equal((await tabsIn(next)).length, 2);
      await next.reload();
      await ready(next);
      assert.deepEqual(await outputs(next), ["a = 5", "b = 10"]);
      assert.equal(await recover(next).count(), 0);
    });

    it("lar eleven laste ned kopien og forkaste den, og tilbyr ikke en forkastet kopi igjen", async () => {
      const page = t.page;
      await enter(page, "a := 5");
      await kept(page, "kopien");
      await crash(page);
      const next = await newTab();
      await recover(next).waitFor();
      const download = next.waitForEvent("download");
      await recover(next).getByRole("button", { name: "Last ned", exact: true }).click();
      assert.match((await download).suggestedFilename(), /\.setika$/);
      assert.equal(await recover(next).count(), 1, "nedlasting forkaster ikke kopien");
      // Forkasting krever en bekreftelse.
      await recover(next).getByRole("button", { name: "Forkast …", exact: true }).click();
      await recover(next).getByRole("button", { name: "Behold", exact: true }).click();
      assert.equal(await recover(next).count(), 1);
      await recover(next).getByRole("button", { name: "Forkast …", exact: true }).click();
      await recover(next).getByRole("button", { name: "Forkast", exact: true }).click();
      await recover(next).waitFor({ state: "detached" });
      assert.deepEqual(await outputs(next), [], "den tomme fanen er urørt");
      const later = await newTab();
      await later.waitForTimeout(500);
      assert.equal(await recover(later).count(), 0, "ikke tilbudt igjen");
      // Fanen kan leve ennå (F11): kopien er skjult, ikke slettet.
      assert.ok((await stored(later)).some((record) => record.dirty));
    });

    it("tilbyr det samme igjen etter «Ikke nå», til kopien er forkastet", async () => {
      await enter(t.page, "a := 5");
      await kept(t.page, "kopien");
      await crash(t.page);
      const next = await newTab();
      await recover(next).getByRole("button", { name: "Ikke nå", exact: true }).click();
      await recover(next).waitFor({ state: "detached" });
      // Også mens fanen som sa «ikke nå», er åpen.
      const again = await newTab();
      await recover(again).waitFor();
    });

    it("gjenoppretter ikke over ulagret arbeid i fanen, men i en ny", async () => {
      const first = t.page;
      await enter(first, "p := 1");
      await kept(first, "kopien i fane 1");
      const second = await newTab();
      await enter(second, "a := 5");
      await kept(second, "kopien i fane 2");
      await crash(second);
      await first.reload();
      await ready(first);
      await recover(first).waitFor();
      await recover(first).getByText("Dette vinduet har ulagret arbeid").waitFor();
      const restore = (page) =>
        recover(page).getByRole("button", { name: "Gjenopprett", exact: true });
      assert.equal(await restore(first).count(), 0);
      await recover(first).getByRole("button", { name: "Ikke nå", exact: true }).click();
      const third = await newTab();
      await restore(third).click();
      await recover(third).waitFor({ state: "detached" });
      await until(async () => (await outputs(third)).join() === "a = 5", "dokumentet");
      assert.deepEqual(await outputs(first), ["p = 1"], "fane 1 er urørt");
    });

    it("beholder kopien når den ikke lar seg flytte (fullt lager)", async () => {
      await enter(t.page, "a := 5");
      await kept(t.page, "kopien");
      const id = (await tabsIn(t.page))[0];
      await crash(t.page);
      const next = await newTab();
      await recover(next).waitFor();
      await next.evaluate(() => {
        IDBObjectStore.prototype.put = function () {
          this.transaction.abort();
        };
      });
      await recover(next).getByRole("button", { name: "Gjenopprett", exact: true }).click();
      await next.getByText("Setika fikk ikke plass til å gjenopprette kopien").waitFor();
      assert.ok((await tabsIn(next)).includes(id), "originalen står");
      assert.equal(await recover(next).count(), 1);
      t.errors.length = 0;
    });

    // Motoren regner dokumentet som lagret, men eleven har ikke bekreftet at filen finnes.
    it("tilbyr kopien etter krasj når nedlastingen ikke er bekreftet", async () => {
      const page = t.page;
      await t.answerDownloads();
      await t.show("CAS");
      await t.casEnter(1, "a := 5");
      await until(async () => (await t.casRows()).length === 1, "rad 1");
      await page.keyboard.press("Control+s");
      // Spørsmålet i beskjeden blir stående ubesvart (E36 (5)).
      await page.getByRole("button", { name: "Ja, lagret", exact: true }).waitFor();
      // Kopien etter lagringen tas 300 ms etter endringen.
      await page.waitForTimeout(1000);
      assert.deepEqual(
        (await stored(page)).map((record) => record.dirty),
        [true],
      );
      await crash(page);
      const next = await newTab();
      await recover(next).waitFor();
    });

    // Kopien har egne appvalg og egen visning, som grensesnittet må hente etter gjenopprettingen.
    it("viser appvalgene og visningen fra den gjenopprettede kopien", async () => {
      const page = t.page;
      const settings = await call(page, "app_settings");
      await call(page, "set_app_settings", { settings: { ...settings, dyslexia: true } });
      await t.show("Regneark");
      await enter(page, "a := 5");
      await kept(page, "kopien");
      await crash(page);
      const next = await newTab();
      await recover(next).waitFor();
      const dyslexia = () => next.evaluate(() => "dysleksi" in document.documentElement.dataset);
      const sheet = () =>
        next.getByRole("tab", { name: "Regneark", exact: true }).getAttribute("aria-selected");
      assert.equal(await dyslexia(), false);
      assert.notEqual(await sheet(), "true");
      await recover(next).getByRole("button", { name: "Gjenopprett", exact: true }).click();
      await until(async () => (await dyslexia()) && (await sheet()) === "true", "valg og visning");
    });

    // F11: en fane nettleseren har lagt bort (Memory Saver), ser krasjet ut for de andre til den
    // kommer tilbake. Det en annen fane gjør i mellomtiden, tar ikke arbeidet fra den.
    it("gir fanen arbeidet tilbake etter at en annen fane har gjenopprettet det", async () => {
      const page = t.page;
      await enter(page, "a := 5");
      await kept(page, "kopien");
      await page.evaluate(() => {
        window.name = "krasjer";
      });
      await page.goto("about:blank");
      const next = await newTab();
      await recover(next).getByRole("button", { name: "Gjenopprett", exact: true }).click();
      await recover(next).waitFor({ state: "detached" });
      await until(async () => (await outputs(next)).join() === "a = 5", "dokumentet");
      await page.goto(t.url);
      await ready(page);
      assert.deepEqual(await outputs(page), ["a = 5"]);
    });

    it("tilbyr ikke en fane uten ulagrede endringer", async () => {
      await enter(t.page, "a := 1");
      await call(t.page, "new_document");
      await kept(t.page, "kopien av det tomme dokumentet");
      assert.equal((await stored(t.page)).length, 1);
      await crash(t.page);
      const next = await newTab();
      await next.waitForTimeout(500);
      assert.equal(await recover(next).count(), 0);
    });

    it("tilbyr ikke kopien til en fane som fortsatt lever", async () => {
      await enter(t.page, "a := 5");
      await kept(t.page, "kopien");
      const other = await newTab();
      await other.waitForTimeout(500);
      assert.equal(await recover(other).count(), 0);
      assert.equal((await tabsIn(other)).length, 1, "kopien står i lageret");
    });

    // Grensene: høyst fem tilbys; bare de som er eldre enn én dag slettes, og eleven får vite det.
    it("tilbyr høyst fem forlatte kopier og sier fra om de som var for gamle", async () => {
      const page = t.page;
      await page.evaluate(
        () =>
          new Promise((done, failed) => {
            const opening = indexedDB.open("setika-web");
            opening.onerror = () => failed(opening.error);
            opening.onsuccess = () => {
              const db = opening.result;
              const transaction = db.transaction("copies", "readwrite");
              for (let i = 0; i < 8; i++) {
                transaction.objectStore("copies").put({
                  key: `falsk-${i}`,
                  tab: `falsk-${i}`,
                  rescue: false,
                  copy: {
                    document: new Uint8Array(4),
                    settings: "{}",
                    extras: "{}",
                    title: `Kopi ${i}`,
                    dirty: true,
                    active: 0,
                  },
                  savedAt: Date.now() - (i < 6 ? i * 1000 : 25 * 3_600_000),
                  bytes: 4,
                });
              }
              transaction.oncomplete = () => {
                db.close();
                done(undefined);
              };
              transaction.onerror = () => failed(transaction.error);
            };
          }),
      );
      const next = await newTab();
      const box = recover(next);
      await box.waitFor();
      assert.equal(await box.getByRole("listitem").count(), 5);
      await box.getByText("2 kopier fra faner som krasjet").waitFor();
      assert.deepEqual(
        (await stored(next))
          .map((r) => r.tab)
          .filter((tab) => tab.startsWith("falsk"))
          .sort(),
        ["falsk-0", "falsk-1", "falsk-2", "falsk-3", "falsk-4", "falsk-5"],
        "den sjette venter, de gamle er slettet",
      );
    });

    // Et ekte krasj av siden, ikke bare en lukking uten `pagehide` (bare Chromium har CDP).
    // Safe Exam Browser laster siden på nytt med `load(url)`, ikke `reload` (Reload-knappen og Cmd+R),
    // så nettleseren melder `navigate`. Det samme gjør Enter i adressefeltet.
    describe("når samme adresse lastes på nytt i fanen", () => {
      const fresh = (page) => page.evaluate(() => sessionStorage.setItem("test.fersk", "1"));
      const navigation = (page) =>
        page.evaluate(() => performance.getEntriesByType("navigation")[0].type);
      const seb = () =>
        t.context.addInitScript(() => {
          window.SafeExamBrowser = { version: "test", security: {} };
        });
      const ways = {
        "goto til samme adresse": (page) => page.goto(t.url),
        "location.assign(location.href)": (page) =>
          Promise.all([
            page.waitForEvent("load"),
            page.evaluate(() => location.assign(location.href)),
          ]),
      };

      for (const [name, again] of Object.entries(ways)) {
        it(`gir arbeidet tilbake etter ${name}`, async () => {
          const page = t.page;
          await enter(page, "a := 5");
          await kept(page, "kopien");
          await fresh(page);
          const before = await tabsIn(page);
          await again(page);
          await ready(page);
          assert.equal(await navigation(page), "navigate", "ikke en omlasting for nettleseren");
          assert.deepEqual(await outputs(page), ["a = 5"]);
          assert.deepEqual(await tabsIn(page), before, "samme fane-id");
        });
      }

      it("sletter kopien når eleven går til en annen side og tilbake, også like etter", async () => {
        const page = t.page;
        await enter(page, "a := 5");
        await kept(page, "kopien");
        await fresh(page);
        await page.goto("about:blank");
        await page.goto(t.url);
        await ready(page);
        assert.equal(await navigation(page), "navigate");
        assert.deepEqual(await outputs(page), []);
      });

      // H8: Safe Exam Browser tømmer SessionStorage, men ikke IndexedDB, mellom to elever.
      it("gir under Safe Exam Browser bare fanens egen kopi, ikke andre faners", async () => {
        await enter(t.page, "a := 1");
        await kept(t.page, "kopien");
        await seb();
        await crash(t.page);
        const next = await newTab();
        assert.deepEqual(await outputs(next), []);
        assert.equal(await dialog(next, "Gjenopprette arbeid?").count(), 0);
        assert.equal((await stored(next)).filter((r) => r.dirty).length, 1, "kopien ligger urørt");
        // Fanens egen kopi kommer fortsatt tilbake etter SEBs omlasting.
        await enter(next, "b := 2");
        await kept(next, "kopien i den nye fanen");
        await fresh(next);
        await next.goto(t.url);
        await ready(next);
        assert.deepEqual(await outputs(next), ["b = 2"]);
      });
    });

    it("tilbyr kopien etter at nettleseren har krasjet siden", {
      skip: BROWSER !== "chromium" && "bare Chromium (CDP)",
    }, async () => {
      const page = t.page;
      await enter(page, "a := 5");
      await kept(page, "kopien");
      const cdp = await t.context.newCDPSession(page);
      const crashed = page.waitForEvent("crash");
      // Svaret på kommandoen kommer aldri; siden er borte.
      cdp.send("Page.crash").catch(() => undefined);
      await crashed;
      t.errors.length = 0;
      await page.close({ runBeforeUnload: false }).catch(() => undefined);
      const next = await newTab();
      await recover(next).waitFor();
      await recover(next).getByRole("button", { name: "Gjenopprett", exact: true }).click();
      // Motoren byttes ut under gjenopprettingen; spør den først når dialogen er borte.
      await recover(next).waitFor({ state: "detached" });
      await until(async () => (await outputs(next)).join() === "a = 5", "dokumentet");
    });
  });

  // #264: hentes siden fra nettleserens hurtigbuffer, kan låsen være sluppet imens. Uten den regner
  // andre faner denne som lukket. Playwright slår av hurtigbufferen, så hendelsen sendes herfra.
  it("tar låsen på dokumentet igjen når siden kommer fra hurtigbufferen", async () => {
    const page = t.page;
    const holders = () =>
      page.evaluate(async () => {
        const name = `setika-tab-${sessionStorage.getItem("setika.tab")}`;
        const { held } = await navigator.locks.query();
        return held.filter((lock) => lock.name === name).length;
      });
    const back = () =>
      page.evaluate(() => {
        dispatchEvent(new PageTransitionEvent("pageshow", { persisted: true }));
      });
    assert.equal(await holders(), 1);
    await page.evaluate(() =>
      navigator.locks.request(
        `setika-tab-${sessionStorage.getItem("setika.tab")}`,
        { steal: true },
        () => undefined,
      ),
    );
    assert.equal(await holders(), 0, "låsen er borte");
    // En annen fane som rydder, kan låne låsen akkurat da (`sweep`): siden får den etterpå.
    await page.evaluate(
      () =>
        new Promise((borrowed) => {
          const name = `setika-tab-${sessionStorage.getItem("setika.tab")}`;
          const borrowing = navigator.locks.request(name, () => {
            borrowed();
            return new Promise((end) => (window.endLoan = end));
          });
          window.giveBack = () => {
            window.endLoan();
            return borrowing;
          };
        }),
    );
    await back();
    await page.evaluate(() => window.giveBack());
    await until(async () => (await holders()) === 1, "at siden har låsen igjen");
    // Har siden låsen fortsatt, er alt som før.
    await back();
    assert.equal(await holders(), 1);
  });

  // Nettleserens egen kvote, ikke en `put` som later som (#28): kopien går ikke inn, eleven får vite
  // det én gang og arbeider videre, og når det er plass igjen, tas kopien som før.
  it("sier fra når nettleserens lager er fullt, og tar kopien igjen når det er plass", {
    skip: BROWSER !== "chromium" && "bare Chromium (CDP)",
  }, async () => {
    // Egen kontekst med kvoten satt før appen lastes: Chromium husker den ledige plassen en stund
    // etter en vellykket skriving, og da slår ikke kvoten til.
    const context = await t.context.browser().newContext({ locale: "nb-NO" });
    try {
      const page = await context.newPage();
      page.setDefaultTimeout(30_000);
      const cdp = await context.newCDPSession(page);
      const origin = new URL(t.url).origin;
      await cdp.send("Storage.overrideQuotaForOrigin", { origin, quotaSize: 1 });
      await page.goto(t.url);
      await ready(page);
      await enter(page, "a := 5");
      const warning = page.getByText(/lageret er fullt eller stengt/);
      await warning.waitFor();
      await enter(page, "a + 7");
      assert.deepEqual(await outputs(page), ["a = 5", "12"], "motoren regner videre");
      assert.equal(await warning.count(), 1, "varselet vises én gang");
      await cdp.send("Storage.overrideQuotaForOrigin", { origin });
      await enter(page, "c := 1");
      await kept(page, "kopien etter at det ble plass");
      await page.reload();
      await ready(page);
      await until(
        async () => (await outputs(page)).join() === "a = 5,12,c = 1",
        "hele dokumentet etter omlasting",
      );
    } finally {
      await context.close();
    }
  });
});
