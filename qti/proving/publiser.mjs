// KR15: publiser prøven «Setika-prøve» (importert med importer.mjs --prove) til en leveranse i TAO.
import { backoffice, login, open, ut } from "./tao.mjs";
const prove = process.env.PROVE ?? "Setika-prøve"; // samme navn som bygg.sh fikk

const { ctx, page } = await open("tao-admin");
await login(page);
await backoffice(page, "https://community.tao.internal/backoffice/tao/Main/index?structure=tests&ext=taoTests");
await page.locator("#decline-cookies").click().catch(() => {});
await page.getByText(prove, { exact: true }).last().click();
await page.waitForTimeout(3000);
await page.locator("a, button").filter({ hasText: /^\s*Publish\s*$/ }).first().click();
await page.waitForTimeout(4000);
const mål = page.locator("li, a, span").filter({ hasText: /^\s*Assembled Delivery\s*$/ });
await mål.last().locator("xpath=..").click();
await page.waitForTimeout(1000);
console.log("valgt:", await mål.last().locator("xpath=..").getAttribute("class"));
await page.waitForTimeout(1000);
// Knappen i skjemaet er en <button>; den i verktøylinja er en lenke og åpner skjemaet på nytt.
await page.locator("button").filter({ hasText: /Publish/ }).last().click();
await page.waitForTimeout(15000);
await page.screenshot({ path: ut("publiser.png") });
const svar = await page.evaluate(async () =>
  (await fetch("/backoffice/tao/TaskQueueWebApi/getAll?limit=3", { headers: { "X-Requested-With": "XMLHttpRequest" } })).json(),
);
for (const t of svar.data ?? []) console.log(t.taskLabel, t.status);
await ctx.close();
