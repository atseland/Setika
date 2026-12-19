// Funksjonsmålingen fra funksjon.mjs, for en Playwright-ramme f i siden page.
export async function maal(page, f) {
  const r = {};
  await f.waitForFunction(() => typeof window.__setikaRpc === "function", null, { timeout: 60000 });
  r.coi = await f.evaluate(() => crossOriginIsolated);
  r.casRad = await f.evaluate(async () => (await window.__setikaRpc("cas_eval", { row: 1, text: "Løs(x^2-5x+6=0)", mode: "exact", request: 9001 })).ok?.row?.output?.text).catch((e) => "feil " + e);
  const slow = `Faktoriser(${Array.from({ length: 99 }, (_, i) => `${((i * 7919 + 7) % 23) + 1}*x^${i}`).join("+")})`;
  r.avbryt = await f.evaluate(async (text) => { const t0 = performance.now(); const reply = window.__setikaRpc("cas_eval", { row: 1, text, mode: "exact", request: 9002 }); setTimeout(() => void window.__setikaCancel(9002), 300); const res = await reply; return (res.ok?.code ?? res.ok?.row?.error?.code) + " etter " + Math.round(performance.now() - t0) + " ms"; }, slow).catch((e) => "feil " + e);
  try {
    await f.getByRole("tab", { name: "Python", exact: true }).click();
    await f.locator('.python-panel[data-phase="ready"]').waitFor({ timeout: 90000 });
    await f.locator(".cm-content").click();
    await page.keyboard.press("Meta+a");
    await page.keyboard.insertText("navn = input('Navn? ')\nprint(f'Hei, {navn}!')\nprint(6*7*1000+1)\n");
    await f.getByRole("button", { name: "Kjør", exact: true }).click();
    const svar = f.getByPlaceholder("Skriv svaret, og trykk Enter");
    await svar.waitFor({ timeout: 30000 });
    await svar.fill("T7"); await svar.press("Enter");
    await f.getByText("Hei, T7!").first().waitFor({ timeout: 30000 });
    await f.getByText("42001").first().waitFor({ timeout: 30000 });
    r.python = "input() besvart, «Hei, T7!» og 42001 vist";
    await f.locator(".cm-content").click();
    await page.keyboard.press("Meta+a");
    await page.keyboard.insertText("while True:\n    pass\n");
    await f.getByRole("button", { name: "Kjør", exact: true }).click();
    await page.waitForTimeout(1500);
    const t0 = Date.now();
    await f.getByRole("button", { name: "Stopp", exact: true }).click();
    await f.locator('.python-panel[data-phase="stopped"], .python-panel[data-phase="ready"]').first().waitFor({ timeout: 15000 });
    r.pythonStopp = `stoppet etter ${Date.now() - t0} ms`;
  } catch (e) {
    r.pythonFeil = String(e).split("\n")[0].slice(0, 160);
    r.pythonFase = await f.locator(".python-panel").getAttribute("data-phase").catch(() => "?");
  }
  return r;
}
