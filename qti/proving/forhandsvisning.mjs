// T7-prøven (docs/tao.md): åpne forhåndsvisningen av «Item 1» i TAO som admin og mål Setika der.
import { maal } from "./maal.mjs";
import { backoffice, login, open, ut } from "./tao.mjs";

const { ctx, page } = await open();
await login(page);
await backoffice(
  page,
  "https://community.tao.internal/backoffice/tao/Main/index?structure=items&ext=taoItems&section=manage_items",
);
await page.getByText("Item 1", { exact: true }).first().click();
await page.waitForTimeout(3000);
await page.getByText("Preview", { exact: true }).first().click();
await page.waitForTimeout(12000);
for (const f of page.frames())
  console.log("RAMME", f.url().slice(0, 90), await f.evaluate(() => crossOriginIsolated).catch(() => "?"));
const f = page.frames().find((x) => x.url().includes("/app/"));
console.log(f ? JSON.stringify(await maal(page, f), null, 1) : "Setika-rammen lastet ikke");
await page.screenshot({ path: ut("forhandsvisning.png") });
await ctx.close();
