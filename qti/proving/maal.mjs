// T7-prøven (docs/tao.md): måler det eleven bruker i Setika-rammen f i siden page. Hvert steg måles for seg,
// så et steg som feiler (som input() uten isolering) ikke skjuler de andre.
export async function maal(page, f) {
  const r = {};
  await f.waitForFunction(() => typeof window.__setikaRpc === "function", null, { timeout: 60000 });
  r.coi = await f.evaluate(() => crossOriginIsolated);
  r.lagring = await f.evaluate(async () => {
    try {
      localStorage.setItem("t7", "1");
      const db = indexedDB.open("t7");
      await new Promise((ok, feil) => {
        db.onsuccess = ok;
        db.onerror = feil;
      });
      return "localStorage og IndexedDB virker";
    } catch (e) {
      return "feil " + e;
    }
  });
  r.casRad = await f
    .evaluate(
      async () =>
        (await window.__setikaRpc("cas_eval", { row: 1, text: "Løs(x^2-5x+6=0)", mode: "exact", request: 9001 })).ok
          ?.row?.output?.text,
    )
    .catch((e) => "feil " + e);
  // Som Avbryt-knappen (ui/e2e/web.test.mjs): en faktorisering som når tidsgrensen på 4 s uten avbrudd.
  const slow = `Faktoriser(${Array.from({ length: 99 }, (_, i) => `${((i * 7919 + 7) % 23) + 1}*x^${i}`).join("+")})`;
  r.avbryt = await f
    .evaluate(async (text) => {
      const t0 = performance.now();
      const reply = window.__setikaRpc("cas_eval", { row: 1, text, mode: "exact", request: 9002 });
      setTimeout(() => void window.__setikaCancel(9002), 300);
      const res = await reply;
      const kode = res.ok?.code ?? res.ok?.row?.error?.code ?? JSON.stringify(res).slice(0, 120);
      return `${kode} etter ${Math.round(performance.now() - t0)} ms`;
    }, slow)
    .catch((e) => "feil " + e);

  const kode = async (tekst) => {
    await f.locator(".cm-content").click();
    await page.keyboard.press("Meta+a");
    await page.keyboard.insertText(tekst);
    await f.getByRole("button", { name: "Kjør", exact: true }).click();
  };
  const ferdig = () =>
    f
      .locator(
        '.python-panel[data-phase="ready"], .python-panel[data-phase="done"], .python-panel[data-phase="stopped"], .python-panel[data-phase="error"]',
      )
      .first()
      .waitFor({ timeout: 30000 });
  const steg = async (navn, fn) => {
    try {
      r[navn] = await fn();
    } catch (e) {
      const fase = await f.locator(".python-panel").getAttribute("data-phase").catch(() => "?");
      const melding = await f
        .locator(".python-panel [role=alert], .python-panel .melding, .python-panel h3")
        .first()
        .innerText()
        .catch(() => "");
      r[navn] = `nei (fase ${fase}${melding ? `, «${melding.split("\n")[0]}»` : ""}): ${String(e).split("\n")[0].slice(0, 80)}`;
    }
  };

  await steg("python", async () => {
    await f.getByRole("tab", { name: "Python", exact: true }).click();
    await f.locator('.python-panel[data-phase="ready"]').waitFor({ timeout: 90000 });
    return "klar";
  });
  if (r.python !== "klar") return r;
  await steg("pythonPrint", async () => {
    await kode("print(6*7*1000+1)\n");
    await f.getByText("42001").first().waitFor({ timeout: 30000 });
    await ferdig();
    return "42001 vist";
  });
  await steg("pythonInput", async () => {
    await kode("navn = input('Navn? ')\nprint(f'Hei, {navn}!')\n");
    const svar = f.getByPlaceholder("Skriv svaret, og trykk Enter");
    await svar.waitFor({ timeout: 15000 });
    await svar.fill("T7");
    await svar.press("Enter");
    await f.getByText("Hei, T7!").first().waitFor({ timeout: 30000 });
    return "besvart, «Hei, T7!» vist";
  });
  await ferdig().catch(() => {});
  await steg("pythonStopp", async () => {
    await kode("while True:\n    pass\n");
    await f.locator('.python-panel[data-phase="running"]').waitFor({ timeout: 15000 });
    await page.waitForTimeout(1500);
    const t0 = Date.now();
    await f.getByRole("button", { name: "Stopp", exact: true }).click();
    await f
      .locator('.python-panel[data-phase="stopped"], .python-panel[data-phase="ready"]')
      .first()
      .waitFor({ timeout: 15000 });
    const ms = Date.now() - t0;
    await kode("print(6*7*1000+2)\n");
    await f.getByText("42002").first().waitFor({ timeout: 60000 });
    return `stoppet etter ${ms} ms, ny kjøring virker`;
  });
  return r;
}
