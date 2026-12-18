// Oppsett for Python-testene: Setika sin harness (motor, testserver og nettleser) med delappen
// Python framme, pluss hjelpere for editoren, Kjør og resultatfeltet. Én oppstart per testfil;
// testene bytter koden i editoren i stedet for å laste siden på nytt, så Pyodide starter én gang.
import { start as startApp } from "./harness.mjs";

/** Visningsvalgene slik Rust gir dem som standard (`PythonSettings`). */
export const PYTHON_DEFAULTS = {
  completion: true,
  completionKeywords: true,
  liveCheck: true,
  wrap: false,
  layout: "auto",
  verbosity: "summary",
  fontSize: 15,
  fontSizeLarge: 24,
  split: 50,
};

/**
 * Start appen med Python-delappen. `isolated: false` fjerner COOP/COEP fra alle svar, så siden
 * mangler delt minne (reserveveien for Stopp og input()).
 */
export async function start({ isolated = true, ...options } = {}) {
  const app = await startApp(options);
  const stopApp = app.stop;

  await app.reset({ start: null });
  if (!isolated) {
    await app.page.context().route("**/*", async (route) => {
      const response = await route.fetch();
      const headers = { ...response.headers() };
      delete headers["cross-origin-opener-policy"];
      delete headers["cross-origin-embedder-policy"];
      await route.fulfill({ response, headers });
    });
    await app.page.reload();
    await app.idle();
  }
  await app.app("Python");
  await ready();

  /** Vent til Python er klar (etter oppstart eller omstart). */
  async function ready() {
    await app.page.locator('.python-panel[data-phase="ready"]').waitFor({ timeout: 120_000 });
  }

  /** Bytt ut koden i editoren. */
  async function setCode(code) {
    const p = app.page;
    await p.locator(".cm-content").click();
    await p.keyboard.press("ControlOrMeta+a");
    await p.keyboard.press("Delete");
    // Lim inn i stedet for å skrive, så automatisk innrykk og parenteser ikke endrer koden.
    await p.evaluate((text) => {
      const data = new DataTransfer();
      data.setData("text/plain", text);
      document
        .querySelector(".cm-content")
        .dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true }));
    }, code);
  }

  const output = () => app.page.locator(".python-console");
  const panel = () => app.page.locator(".python-panel");
  let runs = 0;
  /** Trykk Kjør. Vent på resultatet med finished(). */
  async function run() {
    runs = Number(await panel().getAttribute("data-runs"));
    await runButton().click();
  }
  /** ▶ først i kodehodet (D343). */
  const runButton = () =>
    app.page.locator(".python-head").getByRole("button", { name: "Kjør", exact: true });
  const bar = () => app.page.locator(".deloppgavebar");
  /** Fanen til programmet med bokstaven (`""`: uten deloppgave, når det står ved siden av andre). */
  const tab = (letter) => bar().locator(`[role="tab"][data-letter="${letter}"]`);
  /** Velg en bokstav i bokstavlista som er åpen. */
  const pickLetter = (letter) =>
    app.page.locator(`.bokstavliste .menyvalg[data-letter="${letter}"]`).click();
  /**
   * Vis programmet til deloppgaven `letter` slik eleven gjør det i baren (D343): klikk på fanen når
   * den finnes, ellers «+» og bokstaven, eller «Gjør til deloppgave» og bokstaven når programmet
   * ikke har bokstav ennå (da flytter koden med).
   */
  async function subtask(letter) {
    const at = panel();
    if ((await at.getAttribute("data-subtask")) === letter) return;
    if (await tab(letter).count()) await tab(letter).click();
    else if (await bar().locator(".deloppgavebar-gjor").count()) {
      await bar().locator(".deloppgavebar-gjor").click();
      await pickLetter(letter);
    } else {
      await bar().getByRole("button", { name: "Ny deloppgave" }).click();
      await pickLetter(letter);
    }
    await app.page.locator(`.python-panel[data-subtask="${letter}"]`).waitFor();
  }
  /** Vent til kjøringen er ferdig og utskriften er tegnet. */
  const finished = () => app.page.locator(`.python-panel[data-runs="${runs + 1}"]`).waitFor();

  /** Tom motor, nytt dokument og ny side med Python framme: tom kode, tomme filer, standardvalg. */
  async function fresh() {
    await app.reset({ start: null });
    await app.rpc("set_app_settings", {
      settings: { ...(await app.rpc("app_settings")), python: PYTHON_DEFAULTS, largeScreen: false },
    });
    await app.page.reload();
    await app.idle();
    await app.app("Python");
    await ready();
  }

  /** Svarfeltet for input(). */
  const answerField = () => app.page.locator(".python-answer-form input");
  /** Det skjermleseren får lest (høflig region og varsler). */
  const spoken = () => app.page.locator('.python-panel [aria-live="polite"]');
  const alerted = () => app.page.locator('.python-panel [role="alert"]');

  return {
    ...app,
    get page() {
      return app.page;
    },
    setCode,
    output,
    panel,
    run,
    runButton,
    bar,
    tab,
    pickLetter,
    subtask,
    finished,
    ready,
    fresh,
    answerField,
    spoken,
    alerted,
    // Rutene uten COOP/COEP kan ha en henting i gang når nettleseren lukkes; uten unrouteAll gir det
    // en feil i `before` etter at testene er ferdige.
    stop: async () => {
      await app.page.context().unrouteAll({ behavior: "ignoreErrors" });
      await stopApp();
    },
  };
}
