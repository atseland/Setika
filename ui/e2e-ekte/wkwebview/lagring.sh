#!/bin/sh
# KR11-prøven (docs/webapp.md «Safe Exam Browser»): hvilke lagringsveier overlever at prosessen drepes
# og startes igjen med det SEB tømmer ved start? Dette er ikke SEB, men samme WebKit og samme lager
# (SEB bruker standard `WKWebViewConfiguration`, `SEBBrowserController.m`).
#   pnpm -C ui build:web && pnpm -C ui serve:web &
#   sh ui/e2e-ekte/wkwebview/lagring.sh [url] [ventetid før drap i ms]
# Kjøring 1 tømmer alt, skriver en verdi til hver lagringsvei og to CAS-rader, venter og dreper seg selv
# (SIGKILL). Kjøring 2 tømmer det SEB tømmer, starter appen og leser. Kjøring 3 prøver krasj i
# innholdsprosessen (SEB laster da om i samme økt).
url=${1:-http://127.0.0.1:4173}
vent=${2:-2000}
here=$(dirname "$0")

rad() { echo "window.__setikaRpc('cas_eval', { row: $1, text: '$2', mode: 'exact', request: 10$1 }).then((r) => r.error ?? r.ok.status)"; }
rader="window.__setikaRpc('cas_rows', {}).then((r) => r.ok ? r.ok.map((row) => row.output?.text ?? null) : r.error)"
tilstand="({ type: performance.getEntriesByType('navigation')[0]?.type, tab: sessionStorage.getItem('setika.tab') })"

idb='(navn, lager, ver, f) => new Promise((ok, feil) => { const r = indexedDB.open(navn, ver); r.onupgradeneeded = () => r.result.createObjectStore(lager); r.onerror = () => feil(r.error); r.onsuccess = () => { const db = r.result; if (!db.objectStoreNames.contains(lager)) { db.close(); return ok(null); } const t = db.transaction(lager, "readwrite"); const q = f(t.objectStore(lager)); t.oncomplete = () => { db.close(); ok(q?.result ?? null); }; t.onerror = () => feil(t.error); }; })'

skriv="(async () => {
  const idb = $idb;
  const v = 'merke-' + Date.now();
  localStorage.setItem('kr11', v);
  sessionStorage.setItem('kr11', v);
  await idb('kr11', 's', 1, (s) => s.put(v, 'k'));
  let opfs;
  try { const d = await navigator.storage.getDirectory(); const h = await d.getFileHandle('kr11.txt', { create: true });
    if (h.createWritable) { const w = await h.createWritable(); await w.write(v); await w.close(); opfs = 'skrevet'; } else opfs = 'createWritable mangler (bare i worker)'; }
  catch (e) { opfs = 'feil: ' + e; }
  let cache;
  try { const c = await caches.open('kr11'); await c.put('/kr11', new Response(v)); cache = 'skrevet'; } catch (e) { cache = 'feil: ' + e; }
  return { v, opfs, cache, persisted: await navigator.storage.persisted?.(), isSecureContext };
})()"

les="(async () => {
  const idb = $idb;
  const out = { localStorage: localStorage.getItem('kr11'), sessionStorage: sessionStorage.getItem('kr11') };
  out.indexedDB = await idb('kr11', 's', undefined, (s) => s.get('k')).catch((e) => 'feil: ' + e);
  try { const d = await navigator.storage.getDirectory(); const f = await (await d.getFileHandle('kr11.txt')).getFile(); out.opfs = await f.text(); } catch (e) { out.opfs = 'borte: ' + e.name; }
  try { const r = await (await caches.open('kr11')).match('/kr11'); out.cache = r ? await r.text() : null; } catch (e) { out.cache = 'feil: ' + e; }
  out.setikaKopier = await idb('setika-web', 'copies', undefined, (s) => s.getAllKeys()).catch((e) => 'feil: ' + e);
  out.setikaMarkorer = Object.keys(localStorage).filter((k) => k.startsWith('setika.'));
  return out;
})()"

echo "== kjøring 1: skriv, vent ${vent} ms, drep"
swift "$here/prove.swift" "$url" --seb "$tilstand" "$skriv" "$(rad 1 1+1)" "$(rad 2 'a := 5')" "$rader" \
  "new Promise((ferdig) => setTimeout(() => ferdig('ventet'), $vent))" "$les" --drep
echo "== kjøring 2: ny prosess, SEBs tømming ved start"
swift "$here/prove.swift" "$url" --seb --behold "$tilstand" "$les" "$rader"
echo "== kjøring 3: krasj i innholdsprosessen"
swift "$here/prove.swift" "$url" --seb "$(rad 1 '2+2')" "$tilstand" \
  "new Promise((ferdig) => setTimeout(() => ferdig('ventet'), 2000))" --krasj-side "$tilstand" "$rader"
