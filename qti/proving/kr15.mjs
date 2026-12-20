// KR15 (docs/tao.md): en demo-elev løser Setika-oppgaven i gjennomføringen, leverer PDF-en, laster siden
// på nytt og ser at arbeidet er tilbake. Skriver resultatet som JSON.
//   OKT="Økt 1" ELEV=demo01 node qti/proving/kr15.mjs   (Setika bak proxyen på localhost:8701, qti/proving/ramme.mjs)
import { login, open, ut } from "./tao.mjs";

const elev = process.env.ELEV ?? "demo01";
const navn = process.env.NAVN ?? elev;
const { ctx, page } = await open(`kr15-${elev}`);
const logg = [];
page.on("console", (m) => /setika|tao|feil|error/i.test(m.text()) && logg.push(m.text().slice(0, 200)));
const ut1 = {};

async function setika() {
  for (let i = 0; i < 60; i++) {
    const el = await page.$("iframe.setika-iframe");
    const f = el && (await el.contentFrame());
    if (f && (await f.evaluate(() => typeof window.__setikaRpc === "function").catch(() => false))) return f;
    await page.waitForTimeout(1000);
  }
  await page.screenshot({ path: ut(`kr15-${navn}-feil.png`) });
  console.log("rammer:", page.frames().map((x) => x.url().slice(0, 120)), logg);
  throw new Error("Setika-rammen lastet ikke");
}
const rows = (f) => f.evaluate(async () => (await window.__setikaRpc("cas_rows", {})).ok);

await login(page, elev, "password");
await page.waitForTimeout(3000);
// OKT velger økten etter navn (okt.mjs); uten den tas første økt i lista.
const okt = process.env.OKT;
const kort = okt ? page.locator("div, li, article").filter({ hasText: okt }).filter({ has: page.getByRole("button") }).last() : page;
const start = kort.getByRole("button", { name: /start|enter|begin|resume|continue/i }).first();
if (await start.count()) await start.click();
let f = await setika();
ut1.isolert = await f.evaluate(() => crossOriginIsolated);
ut1.radFør = (await rows(f)).length;
await page.evaluate(() => {
  window.__meldinger = [];
  addEventListener("message", (e) => e.data && e.data.setika && window.__meldinger.push(e.data.setika));
});
await f.evaluate(() => window.__setikaRpc("cas_eval", { row: 1, text: "Løs(x^2-5x+6=0)", mode: "exact", request: 1 }));
await page.waitForTimeout(1500);
// MODUS: lever (standard) eksporterer før omlasting, uten-eksport lar være, endret eksporterer og endrer
// dokumentet etterpå (da skal svaret være borte).
const modus = process.env.MODUS ?? "lever";
ut1.modus = modus;
if (modus !== "uten-eksport") {
  await f.getByRole("button", { name: /^Eksporter PDF/ }).click();
  const levert = f.getByText(/levert som besvarelse/);
  ut1.levert = await levert.waitFor({ timeout: 60000 }).then(() => true, () => false);
}
if (modus === "endret") {
  await f.evaluate(() => window.__setikaRpc("cas_eval", { row: 2, text: "b:=7", mode: "exact", request: 2 }));
  await page.waitForTimeout(1500);
}
await page.screenshot({ path: ut(`kr15-${navn}-levert.png`) });
ut1.meldinger = await page.evaluate(() => window.__meldinger);
ut1.raderFør = (await rows(f)).length;

// TAO henter tilstanden fra PCI-en bare med jevne mellomrom (localItemState.triggerUpdate, docs/tao.md).
await page.waitForTimeout(Number(process.env.VENT ?? 8000));
await page.reload();
await page.waitForTimeout(3000);
const igjen = page.getByRole("button", { name: /start|enter|begin|resume|continue/i }).first();
if (await igjen.count()) await igjen.click().catch(() => {});
f = await setika();
await page.waitForTimeout(3000);
const etter = await rows(f);
ut1.raderEtterOmlasting = etter.length;
ut1.svarEtterOmlasting = etter[0]?.output?.text ?? null;
await page.screenshot({ path: ut(`kr15-${navn}-omlastet.png`) });

// Lever: elevens svar går til TAO når hen går videre. Viser om forespørselen har PDF-en med.
const sendt = [];
page.on("request", (r) => {
  const d = r.postData() ?? "";
  if (r.method() === "POST" && /RESPONSE/.test(d)) sendt.push({ url: r.url().slice(0, 100), fil: /application\/pdf/.test(d), lengde: d.length, start: d.slice(0, 160) });
});
page.on("response", async (r) => {
  if (r.request().method() === "POST" && /delivery-executions/.test(r.url()))
    sendt.push({ status: r.status(), svar: (await r.text().catch(() => "")).slice(0, 600) });
});
await page.getByRole("button", { name: /attempt|submit|end test|finish|next|lever/i }).last().click();
await page.waitForTimeout(2000);
const ok = page.getByRole("button", { name: /^(ok|yes|submit|end test|finish|confirm)/i });
if (await ok.count()) await ok.last().click().catch(() => {});
await page.waitForTimeout(6000);
ut1.sendt = sendt;
ut1.etterInnlevering = page.url().slice(0, 100);
await page.screenshot({ path: ut(`kr15-${navn}-innlevert.png`) });
ut1.konsoll = logg.slice(0, 10);
console.log(JSON.stringify(ut1, null, 1));
await ctx.close();
