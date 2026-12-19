// T7-prøven (docs/tao.md): logg inn som en demo-elev, start økten og mål Setika i gjennomføringen.
//   ELEV=demo01 node qti/proving/elev.mjs   (hver elev kan starte økten én gang)
import { maal } from "./maal.mjs";
import { login, open, ut } from "./tao.mjs";

const elev = process.env.ELEV ?? "demo01";
const { ctx, page } = await open(`profil-${elev}`);
await login(page, elev, "password");
await page.waitForTimeout(3000);
const start = page.getByRole("button", { name: /start|enter|begin/i }).first();
if (await start.count()) {
  await start.click();
  await page.waitForTimeout(15000);
}
for (const f of page.frames()) {
  const info = await f
    .evaluate(() => ({
      coi: crossOriginIsolated,
      frames: [...document.querySelectorAll("iframe")].map((i) => ({
        src: i.src.slice(0, 80),
        allow: i.getAttribute("allow"),
        sandbox: i.getAttribute("sandbox"),
      })),
    }))
    .catch(() => "utilgjengelig");
  console.log("RAMME", f.url().slice(0, 100), JSON.stringify(info));
}
const f = page.frames().find((x) => x.url().includes("/app/"));
console.log(f ? JSON.stringify(await maal(page, f), null, 1) : "Setika-rammen lastet ikke");
await page.screenshot({ path: ut(`gjennomforing-${elev}.png`) });
await ctx.close();
