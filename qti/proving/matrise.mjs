// T7-prøven (docs/tao.md): ser om Setika er isolert i rammen fra ramme.mjs, for hver header-kombinasjon.
//   node qti/proving/matrise.mjs chromium|webkit "coop=1&coep=require-corp&allow=1&mal=corp" …
// Skriptene i mappa trenger `pnpm -C ui install` (playwright-core og nettleserne).
import { chromium, webkit } from "../../ui/node_modules/playwright-core/index.mjs";
const cases = process.argv.slice(3);
const b = await ({ chromium, webkit })[process.argv[2]].launch();
const page = await b.newPage();
for (const c of cases) {
  await page.goto("http://127.0.0.1:8700/?" + c);
  await page.waitForTimeout(4000);
  const top = await page.evaluate(() => `sc=${isSecureContext} coi=${crossOriginIsolated}`);
  const f = page.frames().find((fr) => fr.url().includes("/app/"));
  let inner = "ingen ramme";
  if (f) inner = await f.evaluate(() => `coi=${crossOriginIsolated} sab=${typeof SharedArrayBuffer} root=${document.getElementById("root")?.childElementCount ?? "-"}`).catch((e) => "feil " + String(e).slice(0, 100));
  console.log(c.padEnd(62), "| topp", top, "| setika", inner);
}
await b.close();
