// KR15: skriv ut TAOs bakgrunnsjobber (import) med rapporten, så en feilet import sier hvorfor.
import { backoffice, login, open } from "./tao.mjs";

const { ctx, page } = await open("tao-admin");
await login(page);
await backoffice(page);
const svar = await page.evaluate(async () => (await fetch("/backoffice/tao/TaskQueueWebApi/getAll?limit=5", { headers: { "X-Requested-With": "XMLHttpRequest", Accept: "application/json" } })).json());
const flat = (r, d = 0) => (r ? [`${"  ".repeat(d)}${r.type ?? ""}: ${r.message ?? ""}`, ...(r.children ?? []).flatMap((c) => flat(c, d + 1))] : []);
for (const t of svar.data ?? []) {
  console.log(t.taskLabel, t.status, t.id);
  const r = await page.evaluate(async (id) => (await fetch(`/backoffice/tao/TaskQueueWebApi/get?taskId=${encodeURIComponent(id)}`, { headers: { "X-Requested-With": "XMLHttpRequest", Accept: "application/json" } })).text(), t.id);
  console.log(JSON.stringify(JSON.parse(r).data.report, null, 1).replace(/\\n/g, "\n").split("\n").filter((l) => !/MathML|XMLSchema}/.test(l)).join("\n").slice(0, 4000));
}
await ctx.close();
