// T7-prøven (docs/tao.md): måler Setika i rammen fra ramme.mjs (eller en annen side med Setika).
//   node qti/proving/funksjon.mjs chromium|webkit "http://127.0.0.1:8700/?coop=1&coep=require-corp&allow=1&mal=corp"
import { chromium, webkit } from "../../ui/node_modules/playwright-core/index.mjs";
import { maal } from "./maal.mjs";

const [motor, url] = process.argv.slice(2);
const b = await ({ chromium, webkit })[motor].launch();
const page = await b.newPage({ viewport: { width: 1400, height: 900 } });
await page.goto(url);
let f;
for (let i = 0; i < 60 && !f; i++) {
  f = page.frames().find((fr) => fr.url().includes("/app/"));
  await page.waitForTimeout(250);
}
console.log(url, f ? JSON.stringify(await maal(page, f), null, 1) : "Setika-rammen lastet ikke");
await b.close();
