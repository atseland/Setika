// KR15: registrer PCI-en (qti/setika-pci.zip fra qti/bygg.sh) i TAOs PCI-register gjennom PCI-managerens
// endepunkter verify og add, som admin. Skriver svarene.
import { readFileSync } from "node:fs";
import { backoffice, login, open } from "./tao.mjs";

const zip = readFileSync(new URL("../setika-pci.zip", import.meta.url));
const { ctx, page } = await open("tao-admin");
await login(page);
await backoffice(page);
const svar = await page.evaluate(async (bytes) => {
  const send = async (action) => {
    const form = new FormData();
    form.append("content", new Blob([new Uint8Array(bytes)], { type: "application/zip" }), "setika-pci.zip");
    const r = await fetch(`/backoffice/qtiItemPci/PciManager/${action}`, {
      method: "POST",
      body: form,
      headers: { "X-Requested-With": "XMLHttpRequest" },
    });
    return `${r.status} ${(await r.text()).slice(0, 1500)}`;
  };
  return { verify: await send("verify"), add: await send("add") };
}, [...zip]);
console.log(svar.verify, "\n", svar.add);
await ctx.close();
