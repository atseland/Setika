// T7-prøven (docs/tao.md): måler hva som skal til for at Setika er cross-origin-isolert i en ramme.
//   node qti/proving/ramme.mjs
// Starter to tjenere:
//   http://127.0.0.1:8700/?coop=1&coep=require-corp&allow=1&nivaa=1&mal=corp
//     siden rundt (et annet nettsted enn Setika). coep: av | require-corp | credentialless,
//     coop: 0|1, allow: 0|1 (allow="cross-origin-isolated"), nivaa: antall rammer imellom (1 eller 2),
//     mellom: headere på mellomrammen (0 = ingen, 1 = samme som siden rundt), mal: corp | uten
//   http://localhost:8701/  proxy til den utrullede webappen som legger til
//     Cross-Origin-Resource-Policy: cross-origin; http://localhost:8702/ samme proxy uten.
//   SETIKA_URL=… gir en annen Setika enn https://cas.lektorseland.no.
//   Proxyen er verten i prøven: den svarer selv på tao.json (opprinnelsene som får vise Setika med
//   ?tao=1, docs/drift.md), med TAO_OPPRINNELSER (kommaskilt, standard prøve-TAO-en og siden over).
// localhost og 127.0.0.1 er sikre kontekster og to ulike nettsteder.
import { createServer } from "node:http";

const UPSTREAM = process.env.SETIKA_URL ?? "https://cas.lektorseland.no";

const TAO_OPPRINNELSER = (process.env.TAO_OPPRINNELSER ?? "https://community.tao.internal,http://127.0.0.1:8700")
  .split(",")
  .filter(Boolean);

function proxy(corp) {
  return async (req, res) => {
    if (new URL(req.url, "http://x").pathname.endsWith("/tao.json")) {
      const body = JSON.stringify({ opprinnelser: TAO_OPPRINNELSER });
      res.writeHead(200, { "content-type": "application/json", "cache-control": "no-store", ...(corp ? { "cross-origin-resource-policy": "cross-origin" } : {}) }).end(body);
      return;
    }
    const up = await fetch(UPSTREAM + req.url, { headers: { "accept-encoding": "identity" } });
    const headers = {};
    for (const [k, v] of up.headers) {
      if (["content-encoding", "content-length", "transfer-encoding", "connection", "alt-svc", "strict-transport-security"].includes(k)) continue;
      headers[k] = v;
    }
    // Kontrollen uten CORP fjerner headeren også når Setika selv sender den (cas.lektorseland.no gjør det).
    if (corp) headers["cross-origin-resource-policy"] = "cross-origin";
    else delete headers["cross-origin-resource-policy"];
    const body = Buffer.from(await up.arrayBuffer());
    headers["content-length"] = String(body.length);
    res.writeHead(up.status, headers).end(body);
  };
}

function frameHeaders(q) {
  const h = { "content-type": "text/html; charset=utf-8", "cache-control": "no-store" };
  if (q.get("coop") !== "0") h["cross-origin-opener-policy"] = "same-origin";
  const coep = q.get("coep") ?? "require-corp";
  if (coep !== "av") h["cross-origin-embedder-policy"] = coep;
  return h;
}

createServer((req, res) => {
  const url = new URL(req.url, "http://127.0.0.1:8700");
  const q = url.searchParams;
  const allow = q.get("allow") !== "0" ? ' allow="cross-origin-isolated"' : "";
  const mal = q.get("mal") === "uten" ? "http://localhost:8702/app/" : "http://localhost:8701/app/";
  if (url.pathname === "/mellom") {
    const h = q.get("mellom") === "1" ? frameHeaders(q) : { "content-type": "text/html; charset=utf-8" };
    res.writeHead(200, h).end(`<!doctype html><body style="margin:0"><iframe id="setika" src="${mal}"${allow} style="border:0;width:100vw;height:100vh"></iframe>`);
    return;
  }
  const src = q.get("nivaa") === "2" ? `/mellom?${q}` : mal;
  // Mellomrammen ligger på samme origin som siden rundt og trenger selv allow for å gi det videre.
  res.writeHead(200, frameHeaders(q)).end(`<!doctype html><title>ramme</title><body style="margin:0"><iframe id="ytre" src="${src}"${allow} style="border:0;width:100vw;height:100vh"></iframe>`);
}).listen(8700, "127.0.0.1");
// SETIKA_CORP=0 tar CORP bort også på 8701, som den utrullede webappen i dag (prøven med TAO).
createServer(proxy(process.env.SETIKA_CORP !== "0")).listen(8701, "localhost");
createServer(proxy(false)).listen(8702, "localhost");
console.log("ramme 8700, setika med CORP 8701, uten CORP 8702");
