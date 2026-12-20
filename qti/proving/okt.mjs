// KR15: lag en økt i TAO-portalen for gruppen Demo med leveransen av «Setika-prøve».
// node qti/proving/okt.mjs <navn på økten>
import { login, open, ut } from "./tao.mjs";
const prove = process.env.PROVE ?? "Setika-prøve"; // samme navn som bygg.sh fikk

const navn = process.argv[2] ?? "KR15 Setika";
const { ctx, page } = await open("tao-admin");
await login(page);
await page.goto("https://community.tao.internal/portal/sessions");
await page.waitForTimeout(4000);
await page.getByRole("button", { name: /create session/i }).or(page.getByRole("link", { name: /create session/i })).first().click();
await page.waitForTimeout(3000);
await page.locator("input[name=name]").fill(navn);
await page.getByText("Select group", { exact: true }).first().click();
await page.waitForTimeout(1000);
await page.getByRole("option", { name: /Demo/ }).or(page.getByText(/^Demo/)).first().click();
await page.getByText("Select delivery", { exact: true }).first().click();
await page.waitForTimeout(1500);
console.log("leveranser:", await page.getByRole("option").allInnerTexts());
await page.getByRole("option", { name: prove }).first().click();
await page.waitForTimeout(500);
const knapper = await page.locator("button").allInnerTexts();
console.log("knapper:", knapper.filter((t) => t.trim()).slice(-6));
await page.locator("form button[type=submit], button").filter({ hasText: /^\s*(Create|Save|Create session)\s*$/ }).last().click();
await page.waitForTimeout(5000);
await page.screenshot({ path: ut("okt.png") });
console.log("url:", page.url());
await ctx.close();
