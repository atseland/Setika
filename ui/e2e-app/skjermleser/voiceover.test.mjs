// Skjermlesertest mot den ekte appen (WKWebView): VoiceOver styres med Guidepup, og testen sjekker
// teksten VoiceOver sier (ikke stemmen) for de viktigste CAS-flytene. Kjøres med
// `pnpm -C ui a11y:voiceover`, ikke i pre-push. Krever opplåst Mac; VoiceOver snakker høyt og tar
// tastaturet mens testen går. Se docs/TESTING.md («Skjermleser»).
//
// Arbeidsdeling: WebDriver setter opp tilstand (fokus, ferdig utfylt tekst) og leser DOM, mens tastetrykk
// og lesing går gjennom skjermleseren, slik en bruker ville gjort. Flytene bruker bare det Guidepup har
// felles for VoiceOver og NVDA (se skjermleser.mjs), så NVDA kan bruke dem uendret.
//
// Teksten som sjekkes er appens egen (varslingsflaten «Rad N: …», feltnavn og feilmeldinger), ikke
// rollenavnene skjermleseren legger til, for de følger systemspråket til VoiceOver.
import assert from "node:assert/strict";
import { after, before, describe, it } from "node:test";
import { assertWebviewVisible, casFocus, casSet, startApp } from "../app.mjs";
import {
  bringToFront,
  heard,
  sleep,
  speakDuring,
  startScreenReader,
  stopScreenReader,
} from "./skjermleser.mjs";

let app;
let b;
let sr;

/** Antall CAS-rader (den siste er inntastingsraden). */
const rowCount = () => b.execute(() => document.querySelectorAll("[data-cas-row]").length);

/** Gi rad `row` fokus (WebDriver) og la VoiceOver lese den; det som sies, havner i loggen. */
const focusRow = (row) => speakDuring(sr, () => casFocus(b, row));

/** Fyll rad `row` ferdig, og la brukeren trykke Enter gjennom skjermleseren. */
async function enterRow(row, text) {
  await casSet(b, row, text);
  await sr.clearSpokenPhraseLog();
  await sr.press("Enter");
}

describe("VoiceOver mot den ekte appen (WKWebView)", () => {
  before(
    async () => {
      // Appen må ha vanlig vindu (ikke bakgrunn) for at VoiceOver skal lese den.
      process.env.E2E_APP_FOCUS = "1";
      app = await startApp();
      b = app.browser;
      await assertWebviewVisible(b);
      sr = await startScreenReader();
      bringToFront(app.pid);
      await sleep(1500);
    },
    { timeout: 180_000 },
  );

  after(
    async () => {
      await stopScreenReader();
      await app?.stop();
    },
    { timeout: 60_000 },
  );

  // Den risikable: når VoiceOver i det hele tatt innholdet i WKWebView, og fanger Guidepup det som blir sagt?
  it("leser navnet på CAS-feltet når det får fokus", async () => {
    await focusRow(1);
    await heard(sr, /CAS-inntasting for rad 1/);
  });

  it("leser svaret på en rad skrevet med ekte tastetrykk", async () => {
    await focusRow(1);
    await sr.clearSpokenPhraseLog();
    // Tegn for tegn uten å vente på tale mellom dem; svaret høres etter Enter.
    await sr.type("2+3", { capture: false });
    await sr.press("Enter");
    await heard(sr, /Rad 1: 5\b/);
  });

  it("leser en brøk som teller og nevner", async () => {
    await focusRow(2);
    await enterRow(2, "1/3 + 1/4");
    await heard(sr, /Rad 2: brøk: teller 7, nevner 12/);
  });

  // Et omtrentlig svar: motoren gir et desimaltall. Testen sjekker bare tallet og at raden nevnes;
  // om «omtrent» sies, er et åpent funn (E66 i gjenstar.md), og skilletegnet (punktum eller komma)
  // følger desimalvisningen, så begge godtas.
  it("leser et omtrentlig svar (desimaltall)", async () => {
    await focusRow(3);
    await enterRow(3, "Solve(x^3 + x = 1)");
    const said = await heard(sr, /Rad 3:.*\b0[.,]6823/);
    assert.doesNotMatch(said, /undefined|NaN/);
  });

  it("flytter mellom radene med piltastene og leser hver rad", async () => {
    const rows = await rowCount();
    await focusRow(rows);
    await sr.clearSpokenPhraseLog();
    await sr.press("ArrowUp");
    await heard(sr, new RegExp(`CAS-inntasting for rad ${rows - 1}\\b`));
    await sr.press("ArrowUp");
    await heard(sr, new RegExp(`CAS-inntasting for rad ${rows - 2}\\b`));
    await sr.press("ArrowDown");
    await heard(sr, new RegExp(`CAS-inntasting for rad ${rows - 1}\\b`));
  });

  it("leser en feilmelding når raden ikke kan regnes ut", async () => {
    const row = await rowCount();
    await focusRow(row);
    await enterRow(row, "1/0");
    await heard(sr, new RegExp(`Rad ${row}: Uttrykket er ikke definert`));
  });

  it("leser deloppgaven når markøren kommer til raden etter et deloppgavemerke", async () => {
    const marker = await rowCount();
    await focusRow(marker);
    await enterRow(marker, "a)");
    // Fokus står nå i inntastingsraden under merket; pil opp går til merket.
    await focusRow(marker + 1);
    await sr.clearSpokenPhraseLog();
    await sr.press("ArrowUp");
    await heard(sr, /Deloppgave a\)/, { what: "«Deloppgave a)»" });
  });
});
