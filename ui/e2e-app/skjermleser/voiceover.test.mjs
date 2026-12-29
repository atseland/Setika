// Skjermlesertest mot den ekte appen (WKWebView): VoiceOver leser mens WebDriver gjør handlingene, og
// testen sjekker teksten VoiceOver sa (ikke stemmen) for de viktigste CAS-flytene. Kjøres med
// `pnpm -C ui a11y:voiceover`, ikke i pre-push. Krever opplåst Mac; VoiceOver snakker høyt mens testen
// går. Se docs/TESTING.md («Skjermleser»).
//
// Arbeidsdeling: WebDriver gir fokus, fyller ut tekst og sender tastetrykk (JS-hendelser i webvisningen,
// ikke ekte tastetrykk fra operativsystemet), mens VoiceOver reagerer på fokus og endringer og leser
// opp. Testen leser «last phrase» fra VoiceOver og sjekker den (se voiceover.mjs). Tastene fra
// WebDriver er ikke det en bruker trykker, så det som er sjekket er hva VoiceOver leser ved fokus og
// i varslingsflaten, ikke at VoiceOver styrer tastene.
//
// Teksten som sjekkes er appens egen (varslingsflaten «Rad N: …», feltnavn og feilmeldinger), ikke
// rollenavnene skjermleseren legger til, for de følger systemspråket til VoiceOver.
import assert from "node:assert/strict";
import { after, before, describe, it } from "node:test";
import { assertWebviewVisible, casFocus, casSet, startApp } from "../app.mjs";
import { bringToFront, sleep, startVoiceOver } from "./voiceover.mjs";

let app;
let b;
let sr;

/** Antall CAS-rader (den siste er inntastingsraden). */
const rowCount = () => b.execute(() => document.querySelectorAll("[data-cas-row]").length);

/** CAS-raden som har fokus, eller `null`. */
const activeRow = () =>
  b.execute(() => {
    const row = document.activeElement?.getAttribute("data-cas-row");
    return row ? Number(row) : null;
  });

/** Handlingen `hear` gjør om når et annet vindu tok VoiceOver, eller `undefined` når den ikke kan. */
let redo;

/**
 * Tøm loggen (F5), gjør handlingen, og la VoiceOver lese. Loggen tømmes før HVER handling. Startet
 * handlingen i en CAS-rad, kan den gjøres om fra samme rad (`again` når den ikke er det).
 */
async function act(action, again) {
  sr.clear();
  const start = again ? null : await activeRow();
  redo =
    again ??
    (start === null
      ? undefined
      : async () => {
          await b.execute(() => document.activeElement?.blur());
          await casFocus(b, start);
          sr.clear();
          await action();
        });
  await action();
}

/** Gi rad `row` fokus og la VoiceOver lese den. */
const focusRow = (row) =>
  act(
    () => casFocus(b, row),
    async () => {
      await b.execute(() => document.activeElement?.blur());
      sr.clear();
      await casFocus(b, row);
    },
  );

/**
 * `sr.heard`, men tok et annet vindu VoiceOver (et systemvindu, #170), gjøres handlingen om med appen
 * fremst, høyst to ganger. Det som ble sagt i det andre vinduet, teller aldri.
 */
async function hear(pattern, options) {
  for (let attempt = 1; ; attempt++) {
    try {
      return await sr.heard(pattern, options);
    } catch (error) {
      if (attempt === 3 || !redo || !sr.interrupted(app.pid)) throw error;
      console.log(`# et annet vindu tok VoiceOver, forsøk ${attempt} gjøres om:\n${error.message}`);
      bringToFront(app.pid);
      await sleep(1500);
      await redo();
    }
  }
}

/** Fyll rad `row` ferdig og trykk Enter. Fyllingen tømmer loggen først, så bare svaret teller. */
async function enterRow(row, text) {
  await casSet(b, row, text);
  await act(() => b.keys("Enter"));
}

describe("VoiceOver mot den ekte appen (WKWebView)", () => {
  before(
    async () => {
      // Appen må ha vanlig vindu (ikke bakgrunn) for at VoiceOver skal lese den.
      process.env.E2E_APP_FOCUS = "1";
      app = await startApp();
      b = app.browser;
      await assertWebviewVisible(b);
      sr = await startVoiceOver();
      bringToFront(app.pid);
      await sleep(1500);
    },
    { timeout: 180_000 },
  );

  after(
    async () => {
      // VoiceOver først (så den ikke prater mens appen lukkes), så appen. Begge forsøkes uansett.
      try {
        await sr?.stop();
      } finally {
        await app?.stop();
      }
    },
    { timeout: 60_000 },
  );

  // Den risikable: når VoiceOver i det hele tatt innholdet i WKWebView, og kan vi lese det den sier?
  //
  // E67: testen feilet én gang og besto neste gang, uten kjent årsak. VoiceOver kan si flere ting
  // rett etter oppstart, og «last phrase» viser bare den siste. Hvert forsøk er en ny fokusendring
  // (ikke bare lengre venting), og feilmeldingen fra `heard` viser alt som ble sagt.
  it("leser navnet på CAS-feltet når det får fokus", async () => {
    for (let attempt = 1; ; attempt++) {
      // Appen kan starte med fokus alt i feltet; da gir et klikk ingen fokusendring å lese.
      await b.execute(() => document.activeElement?.blur());
      await focusRow(1);
      try {
        await hear(/CAS-inntasting for rad 1/, { timeout: attempt < 3 ? 6000 : 15_000 });
        // B2 (KR7): MathLives SSML-merker skal ikke stå i navnet (NVDA leste dem 2026-12-19).
        assert.deepEqual(
          sr.log().filter((text) => /<mark|mark name/.test(text)),
          [],
        );
        return;
      } catch (error) {
        if (attempt === 3) throw error;
        console.log(`# forsøk ${attempt} ga ikke feltnavnet:\n${error.message}`);
      }
    }
  });

  // E74 (1): tastaturhjelpen beskriver feltet. Den står utenfor MathLives skyggetre, så den når
  // tastemottakeren som element (ARIA-refleksjon), ikke som ID. VoiceOver leser beskrivelsen etter
  // en pause.
  it("leser tastaturhjelpen som beskrivelse av CAS-feltet", async () => {
    await b.execute(() => document.activeElement?.blur());
    await focusRow(1);
    await hear(/Enter regner ut/, { timeout: 20_000, what: "tastaturhjelpen" });
  });

  it("leser svaret på en rad som tastes inn", async () => {
    await focusRow(1);
    // Tegn for tegn; svaret høres etter Enter, og loggen tømmes rett før Enter.
    await b.keys(["2", "+", "3"]);
    await act(() => b.keys("Enter"));
    await hear(/Rad 1: 5\b/);
  });

  it("leser en brøk som teller og nevner", async () => {
    await enterRow(2, "1/3 + 1/4");
    await hear(/Rad 2: brøk: teller 7, nevner 12/);
  });

  // Et omtrentlig svar leses «er omtrent lik» (E66, W26) med tallet slik det vises: tre desimaler
  // som standard (W22). Skilletegnet følger desimalvisningen, så begge godtas.
  it("leser et omtrentlig svar (desimaltall)", async () => {
    await enterRow(3, "Solve(x^3 + x = 1)");
    const said = await hear(/Rad 3:.*omtrent lik 0[.,]682\b/);
    assert.doesNotMatch(said, /undefined|NaN/);
  });

  // Etter Enter leses bare svaret. Med piltastene leser feltet inntastingen (verdien, B15), og
  // kunngjøringen sier radnummeret og svaret (V5): inntastingen én gang og svaret én gang.
  it("flytter mellom radene med piltastene og leser inntastingen og svaret", async () => {
    const rows = await rowCount();
    await focusRow(rows);
    await act(() => b.keys("ArrowUp"));
    await hear(new RegExp(`CAS-inntasting for rad ${rows - 1}\\b`));
    await act(() => b.keys("ArrowUp"));
    await hear(new RegExp(`CAS-inntasting for rad ${rows - 2}\\b`));
    await hear(/en tredje pluss en fjerde/, { what: "inntastingen i feltets verdi" });
    await hear(/Rad 2: er lik brøk: teller 7, nevner 12/);
    await sleep(1500);
    const log = sr.log();
    assert.equal(
      log.filter((text) => /en tredje pluss en fjerde/.test(text)).length,
      1,
      log.join(" | "),
    );
    assert.equal(log.filter((text) => /teller 7, nevner 12/.test(text)).length, 1, log.join(" | "));
    await act(() => b.keys("ArrowDown"));
    await hear(new RegExp(`CAS-inntasting for rad ${rows - 1}\\b`));
  });

  // Sjekklisten: dialogens tittel leses, og Escape gir fokus tilbake.
  it("leser tittelen på Innstillinger og gir fokus tilbake med Escape", async () => {
    await focusRow(1);
    // ⌘, er en menysnarvei i macOS og når ikke webvisningen fra WebDriver; menyen brukes i stedet.
    await (await b.$('[aria-label="Meny"]')).click();
    await act(async () =>
      (await b.$('//*[@role="menuitem"][contains(., "Innstillinger")]')).click(),
    );
    // Dialogen er åpen og har fokus, så «Innstillinger» er ikke bare menyvalget som leses (review F3).
    await b.waitUntil(
      () =>
        b.execute(() => {
          const open = document.querySelector("dialog[open]");
          const title = open && document.getElementById(open.getAttribute("aria-labelledby"));
          return (
            title?.textContent.includes("Innstillinger") && open.contains(document.activeElement)
          );
        }),
      { timeout: 5000, timeoutMsg: "Innstillinger åpnet ikke med fokus i dialogen" },
    );
    // Loggen ble tømt før klikket, så menyvalget kan stå i den. Det teller ikke (E135): setningen
    // med «Innstillinger» må være en annen enn den VoiceOver leser for et menyvalg.
    await hear(/^(?!.*(menyvalg|menu item|⌘|kommando)).*Innstillinger/i, {
      what: "dialogtittelen (ikke menyvalget)",
    });
    await act(() => b.keys("Escape"));
    await b.waitUntil(() => b.execute(() => !document.querySelector("dialog[open]")), {
      timeout: 5000,
    });
    // Fokus tilbake dit det var (menyknappen), eller til inntastingen når det er borte (Dialog.tsx).
    assert.ok(
      await b.execute(() => {
        const e = document.activeElement;
        return (
          e?.getAttribute("aria-label") === "Meny" ||
          e === document.querySelector(".panel-cas .inntasting math-field")
        );
      }),
      "fokus tilbake på menyknappen eller inntastingen etter Escape",
    );
  });

  it("leser en feilmelding når raden ikke kan regnes ut", async () => {
    const row = await rowCount();
    await enterRow(row, "1/0");
    await hear(new RegExp(`Rad ${row}: (Uttrykket er ikke|Ikke) definert`));
  });

  // E74 (4): tilbudet om glidere står i raden og leses med svaret.
  // Sjekklisten: «Løs» på `x^2 = 4` gir to løsninger, og begge leses.
  it("leser løsningene av Løs(x^2 = 4)", async () => {
    const row = await rowCount();
    await enterRow(row, "Løs(x^2 = 4)");
    await hear(new RegExp(`Rad ${row}:.*x er lik minus 2.*x er lik 2`), { what: "løsningene" });
  });

  it("leser tilbudet om glidere", async () => {
    const row = await rowCount();
    await enterRow(row, "f(x) := a x");
    await hear(new RegExp(`Rad ${row}: .*Lag glider a`));
  });

  // Q38: merknaden under svaret leses med, her om tallet i standardform.
  it("leser hintet i en CAS-rad", async () => {
    const row = await rowCount();
    await enterRow(row, "2e-1");
    await hear(new RegExp(`Rad ${row}: .*e-notasjon er en tierpotens`));
  });

  it("leser deloppgaven når markøren kommer til raden etter et deloppgavemerke", async () => {
    const marker = await rowCount();
    await enterRow(marker, "a)");
    // Fokus står nå i inntastingsraden under merket; pil opp går til merket.
    await focusRow(marker + 1);
    await act(() => b.keys("ArrowUp"));
    await hear(/Deloppgave a\)/, { what: "«Deloppgave a)»" });
  });

  // E74 (2): forslaget som velges med piltastene i fullføringslisten, leses der fokus er.
  it("leser forslaget som er valgt i fullføringslisten", async () => {
    const row = await rowCount();
    await focusRow(row);
    await b.keys(["L", "ø"]);
    await b.$("#completion-1").waitForExist({ timeout: 10_000 });
    const second = await b.execute(
      () => document.querySelector("#completion-1 .completion-label code")?.textContent ?? "",
    );
    await act(() => b.keys("ArrowDown"));
    const escaped = second.slice(0, 6).replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    await hear(new RegExp(escaped), { what: `forslaget «${second}»` });
    await b.keys("Escape");
    await casSet(b, row, "");
  });

  // Sjekklisten (#22): svaret på en ny funksjon leses. Om det leses én gang, kan ikke loggen vise
  // (den lagrer bare endringer i siste frase, så en gjentakelse ses ikke); det må et menneske høre.
  it("leser svaret når en ny funksjon regnes ut", async () => {
    const row = await rowCount();
    await enterRow(row, "q(x) = x^2 - 3");
    const said = await hear(new RegExp(`Rad ${row}:`), { what: "svaret på raden" });
    console.log(`# VoiceOver sa: ${said}`);
  });

  // Sjekklisten (#22): teller, nevner og rot er til å skille i det som leses.
  it("skiller teller og nevner i en funksjon", async () => {
    await enterRow(await rowCount(), "g(x) = (x + 1)/(x - 2)");
    const fraction = await hear(/teller.*nevner/, { what: "teller og nevner" });
    console.log(`# VoiceOver sa: ${fraction}`);
  });

  // #115: svaret på raden sier hvor roten slutter, også sist i raden, så `sqrt(x + 1)` ikke høres
  // som `sqrt(x) + 1`.
  it("leser hvor roten slutter i svaret på en rad", async () => {
    await enterRow(await rowCount(), "h(x) = sqrt(x + 1)");
    const root = await hear(/kvadratroten av/, { what: "roten" });
    console.log(`# VoiceOver sa: ${root}`);
    assert.match(root, /kvadratroten av x pluss 1,? slutt rot/);
  });

  // #157: glideren gir VoiceOver tallet eleven ser (aria-valuetext), ikke flyttallstøyen
  // 1.100000023841858 som WebKit lagrer som verdien.
  it("leser glidertallet slik raden viser det (#157)", async () => {
    const row = await rowCount();
    await enterRow(row, "k(x) := b x^2");
    // Raden med `f(x) := a x` over tilbyr fortsatt «Lag glider a»; denne raden tilbyr b.
    await (
      await b.$('//*[contains(@class,"cas-make-sliders")]//button[contains(., "glider b")]')
    ).click();
    const slider = await b.$('input[type="range"][aria-label="Glider b"]');
    await slider.waitForExist({ timeout: 10_000 });
    await slider.click();
    // Piltasten fra WebDriver når ikke glideren i WKWebView; `stepUp()` med en input-hendelse er
    // det samme ett tastetrykk gjør. VoiceOver leser ikke alltid opp en slik endring, så testen
    // leser teksten under VoiceOver-markøren.
    await act(() =>
      b.execute((el) => {
        el.stepUp();
        el.dispatchEvent(new Event("input", { bubbles: true }));
        el.dispatchEvent(new Event("change", { bubbles: true }));
      }, slider),
    );
    let shown = "1";
    await b.waitUntil(async () => (shown = await slider.getAttribute("aria-valuetext")) !== "1", {
      timeout: 5000,
      timeoutMsg: "glideren fikk ikke ny verdi",
    });
    assert.match(shown, /^1[.,]1$/, "glidertallet slik raden viser det");
    let item = "";
    await b.waitUntil(async () => /\b1[.,]1\b/.test((item = await sr.itemText())), {
      timeout: 10_000,
      timeoutMsg: `VoiceOver-markøren viste ikke 1.1: ${item}`,
    });
    console.log(`# VoiceOver-markøren: ${item}`);
    assert.doesNotMatch(item, /1[.,]10000/);
    assert.deepEqual(
      sr.log().filter((text) => /1[.,]10000/.test(text)),
      [],
    );
  });

  // #146: byttes avrundingen, leses raden som sist ble lest, på nytt med det nye svaret.
  it("leser raden på nytt med det nye svaret når avrundingen byttes (#146)", async () => {
    const rounding = async (mode, digits) => {
      await (await b.$('[aria-label="Meny"]')).click();
      await (await b.$('//*[@role="menuitem"][contains(., "Innstillinger")]')).click();
      await (await b.$('//dialog[@open]//*[@role="tab"][contains(., "Regning")]')).click();
      await b.execute(
        (m, d) => {
          const box = document.querySelector("dialog[open]");
          const label = [...box.querySelectorAll("label.field-row")].find(
            (l) => l.querySelector("span")?.textContent === "Avrunding",
          );
          const select = label.querySelector("select");
          select.value = m;
          select.dispatchEvent(new Event("change", { bubbles: true }));
          if (d !== null) {
            queueMicrotask(() => {
              const input = box.querySelector('input[type="number"]');
              input.value = String(d);
              input.dispatchEvent(new Event("input", { bubbles: true }));
            });
          }
        },
        mode,
        digits ?? null,
      );
      await sleep(300);
      await act(async () =>
        (await b.$('//dialog[@open]//button[normalize-space(.)="Bruk"]')).click(),
      );
      await b.waitUntil(() => b.execute(() => !document.querySelector("dialog[open]")), {
        timeout: 5000,
      });
    };
    const row = await rowCount();
    await enterRow(row, "123456.789*2");
    await hear(new RegExp(`Rad ${row}:.*2[.,]47`), { what: "svaret i standardform" });
    await rounding("decimals", 3);
    const said = await hear(new RegExp(`Rad ${row}:.*246913[.,]578`), {
      timeout: 15_000,
      what: "raden lest på nytt med tre desimaler",
    });
    console.log(`# VoiceOver sa: ${said}`);
    await rounding("standard");
  });

  // #204: svar som endres uten Enter i raden selv, leses med radnummeret, og følgene etter endringen.
  it("leser en avhengig rad, angre og «Sjekk i stedet» (#204)", async () => {
    const row = await rowCount();
    await enterRow(row, "m := 2");
    await hear(new RegExp(`Rad ${row}: m er lik 2`));
    await enterRow(row + 1, "m + 1");
    await hear(new RegExp(`Rad ${row + 1}: 3`));
    await enterRow(row, "m := 5");
    await hear(new RegExp(`Rad ${row}: m er lik 5\\.? Rad ${row + 1}: er lik 6`));
    await act(async () => (await b.$('[aria-label="Angre"]')).click());
    await hear(new RegExp(`Rad ${row}: m er lik 2\\.? Rad ${row + 1}: er lik 3`), {
      what: "angre",
    });
    await enterRow(row + 2, "1/3 + 1/4 = 7/12");
    const check = await b.$('//button[starts-with(normalize-space(.), "Sjekk i stedet om")]');
    await check.waitForExist({ timeout: 10_000 });
    await act(() => check.click());
    await hear(new RegExp(`Rad ${row + 2}:.*sann`), { what: "sjekken" });
  });

  // #204: pil opp til samme rad en gang til leser svaret igjen, og det usynlige mellomrommet som
  // skiller de to kunngjøringene, leses ikke.
  it("leser svaret igjen når piltasten går tilbake til samme rad (#204)", async () => {
    const row = await rowCount();
    await enterRow(row, "17 + 4");
    await hear(new RegExp(`Rad ${row}: 21`));
    await focusRow(row + 1);
    for (let turn = 1; turn <= 3; turn++) {
      await act(() => b.keys("ArrowUp"));
      const said = await hear(new RegExp(`Rad ${row}: er lik 21`), {
        what: `svaret, gang ${turn}`,
      });
      assert.doesNotMatch(said, /mellomrom|space|nbsp/i);
      await act(() => b.keys("ArrowDown"));
      await hear(new RegExp(`CAS-inntasting for rad ${row + 1}\\b`));
      await sleep(600);
    }
  });

  // B13 (WCAG 3.1.2): formelen i feltets navn leses på appens språk (Speech Rule Engine), ikke på
  // MathLives engelske («the square root of x plus 1»). Sist, for formelen blir stående i rad 1.
  it("leser formelen i CAS-feltet på bokmål", async () => {
    await casSet(b, 1, "sqrt(x) + 1");
    for (let attempt = 1; ; attempt++) {
      await b.execute(() => document.activeElement?.blur());
      await focusRow(1);
      try {
        await hear(/kvadratroten av x slutt rot pluss 1/, {
          timeout: 8000,
          what: "formelen på bokmål",
        });
        assert.deepEqual(
          sr.log().filter((text) => /square root|plus 1/.test(text)),
          [],
        );
        // #36 (2): verdien leses ikke som LaTeX («\sqrt{x}+1»).
        assert.deepEqual(
          sr.log().filter((text) => /\\[a-z]+|[{}]/.test(text)),
          [],
        );
        console.log(`# VoiceOver sa: ${sr.log().join(" | ")}`);
        break;
      } catch (error) {
        if (attempt === 3) throw error;
        console.log(`# forsøk ${attempt} ga ikke formelen:\n${error.message}`);
      }
    }
  });
});
