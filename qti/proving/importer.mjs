// KR15 (docs/tao.md): importer QTI-pakken (qti/bygg.sh) som oppgave i TAO, som admin i backoffice.
// node qti/proving/importer.mjs [pakke.zip] [--prove]  (--prove: som test under Tests, med oppgaven)
import { resolve } from "node:path";
import { backoffice, login, open, ut } from "./tao.mjs";

const prove = process.argv.includes("--prove");
const pakke = resolve(process.argv.slice(2).find((a) => !a.startsWith("--")) ?? new URL("../setika-qti.zip", import.meta.url).pathname);
const { ctx, page } = await open("tao-admin");
page.on("console", (m) => m.type() === "error" && console.log("konsoll:", m.text()));
await login(page);
await backoffice(page, prove
    ? "https://community.tao.internal/backoffice/tao/Main/index?structure=tests&ext=taoTests"
    : "https://community.tao.internal/backoffice/tao/Main/index?structure=items&ext=taoItems");
await page.locator("#decline-cookies").click().catch(() => {});
await page.locator("a, button").filter({ hasText: /^\s*Import\s*$/ }).first().click();
await page.waitForTimeout(3000);
await page.screenshot({ path: ut("import-1.png") });
const formater = await page.locator("label").allInnerTexts();
console.log("formater:", formater.filter((t) => /qti|apip|pci/i.test(t)));
await page.locator("#importHandler_0").check();
await page.waitForTimeout(1500);
await page.locator("input[type=file]").first().setInputFiles(pakke);
await page.waitForTimeout(1500);
await page.waitForTimeout(4000);
await page.locator("form").last().locator("button, .btn-success, .form-submitter").filter({ hasText: /Import/ }).last().click({ force: true });
await page.waitForTimeout(20000);
await page.screenshot({ path: ut("import-2.png") });
console.log("svar:", (await page.locator(".feedback, .feedback-success, .feedback-error, .ui-dialog, .report").allInnerTexts()).join(" | ").slice(0, 2000));
await ctx.close();
