// Serverer webappen (`pnpm build:web`, docs/webapp.md) lokalt, med headerne siden trenger:
// cross-origin-isolering (COOP og COEP) for Python og avbryt, og samme CSP som appen. Ikke en del av
// appen; hosting er ikke bestemt.
//
//   pnpm -C ui serve:web                 http://127.0.0.1:4173
//   node scripts/serve-web.mjs --port 0 --stdin   (testene: ledig port, avslutter når stdin lukkes)
//   --log                                skriver «GET /sti» for hver forespørsel (e2e/web-pyodide.test.mjs)
//   --base /v/V26/                       serverer bygget under en annen sti, som en låst versjon (KR4,
//                                        docs/drift.md); alt utenfor stien gir 404
import { readFileSync } from "node:fs";
import { readFile, stat } from "node:fs/promises";
import { createServer } from "node:http";
import { dirname, extname, join, normalize, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const ui = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const option = (name, fallback) => {
  const at = args.indexOf(name);
  return at >= 0 && at + 1 < args.length ? args[at + 1] : fallback;
};
const dist = resolve(option("--dist", join(ui, "dist-web")));
const port = Number(option("--port", "4173"));
const base = option("--base", "/");
if (!base.startsWith("/") || !base.endsWith("/"))
  throw new Error("--base må starte og slutte med /");

const csp = JSON.parse(readFileSync(join(ui, "../src-tauri/tauri.conf.json"), "utf8")).app.security
  .csp;
const HEADERS = {
  "Cross-Origin-Opener-Policy": "same-origin",
  "Cross-Origin-Embedder-Policy": "require-corp",
  "Content-Security-Policy": csp,
  "Cache-Control": "no-cache",
};

const TYPES = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript",
  ".mjs": "text/javascript",
  ".css": "text/css",
  ".json": "application/json",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".woff2": "font/woff2",
  ".woff": "font/woff",
  ".ttf": "font/ttf",
  ".wasm": "application/wasm",
  ".zip": "application/zip",
  ".whl": "application/zip",
  ".txt": "text/plain; charset=utf-8",
  ".md": "text/markdown; charset=utf-8",
};

async function file(path) {
  const full = normalize(join(dist, decodeURIComponent(path)));
  if (full !== dist && !full.startsWith(dist + sep)) return undefined;
  const found = await stat(full).catch(() => undefined);
  if (!found) return undefined;
  const target = found.isDirectory() ? join(full, "index.html") : full;
  const body = await readFile(target).catch(() => undefined);
  return body && { body, type: TYPES[extname(target)] ?? "application/octet-stream" };
}

// Som tjeneren (`setika.caddy` i inngang-repoet): Pyodide-filene som finnes, hurtigbufres for alltid, siden
// nøkkelen i stien følger innholdet. En 404 får `no-cache`.
const IMMUTABLE = "public, max-age=31536000, immutable";
const log = args.includes("--log");

async function serve(request, response) {
  if (log) console.log(`${request.method} ${request.url}`);
  if (request.method !== "GET" && request.method !== "HEAD") {
    response.writeHead(405, HEADERS).end();
    return;
  }
  const full = new URL(request.url ?? "/", "http://localhost").pathname;
  const path = full.startsWith(base) ? full.slice(base.length - 1) : undefined;
  const found = path === undefined ? undefined : await file(path);
  if (!found) {
    response.writeHead(404, { ...HEADERS, "Content-Type": "text/plain" }).end("finnes ikke");
    return;
  }
  const cache = path.startsWith("/pyodide/") ? { "Cache-Control": IMMUTABLE } : {};
  // Med oppgitt lengde sendes svaret samlet. Uten den går det i biter («chunked»), og en røyktest
  // mistet motoren med ERR_INVALID_CHUNKED_ENCODING (2026-12-28, ikke gjenskapt).
  response.writeHead(200, {
    ...HEADERS,
    ...cache,
    "Content-Type": found.type,
    "Content-Length": found.body.length,
  });
  response.end(request.method === "HEAD" ? undefined : found.body);
}

const server = createServer((request, response) => {
  serve(request, response).catch(() => {
    if (!response.headersSent) response.writeHead(400, HEADERS);
    response.end();
  });
});

server.listen(port, "127.0.0.1", () => {
  const { port: bound } = server.address();
  console.log(`listening http://127.0.0.1:${bound}${base === "/" ? "" : base}`);
});

// Testene holder standard inn åpen; når den lukkes, er de ferdige (som e2e_server.rs).
if (args.includes("--stdin")) {
  process.stdin.on("end", () => process.exit(0));
  process.stdin.resume();
}
