// KR3: byggesjekken (scripts/check-offsite.mjs) slår til på hver måte et bygg kan hente fra et annet
// domene, og slipper gjennom adresser som bare står som tekst.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, it } from "vitest";
import { findOffsite } from "../scripts/check-offsite.mjs";

let dir;
afterEach(() => dir && rmSync(dir, { recursive: true, force: true }));

/** Et bygg med filene i `tree` (sti → innhold). */
function build(tree) {
  dir = mkdtempSync(join(tmpdir(), "offsite-"));
  for (const [path, text] of Object.entries(tree)) {
    mkdirSync(dirname(join(dir, path)), { recursive: true });
    writeFileSync(join(dir, path), text);
  }
  return findOffsite(dir).map(({ file, url }) => `${file} ${url}`);
}

describe("check-offsite", () => {
  it("finner skript, stilark, fonter, bilder, fetch og Pyodide-pakker fra andre domener", () => {
    assert.deepEqual(
      build({
        "index.html":
          '<script src="https://cdn.example.net/a.js"></script><link href="//fonts.example.net/f.css">',
        "assets/a.css":
          "@font-face{src:url(https://fonts.example.net/x.woff2)}@import 'http://x.example.net/b.css';",
        "assets/b.css": 'body{background:url("//img.example.net/bg.png")}',
        "assets/c.js":
          'fetch("https://api.example.net/v1");loadPyodide({indexURL:`https://cdn.jsdelivr.net/pyodide/`})',
        "assets/d.json": '{"url":"https://pypi.org/simple/"}',
      }),
      [
        "assets/a.css https://fonts.example.net/x.woff2",
        "assets/a.css http://x.example.net/b.css",
        "assets/b.css //img.example.net/bg.png",
        "assets/c.js https://api.example.net/v1",
        "assets/c.js https://cdn.jsdelivr.net/pyodide/",
        "assets/d.json https://pypi.org/simple/",
        "index.html https://cdn.example.net/a.js",
        "index.html //fonts.example.net/f.css",
      ],
    );
  });

  it("godtar egne stier, navnerom og adresser i løpende tekst", () => {
    assert.deepEqual(
      build({
        "index.html":
          '<script src="./assets/a.js"></script><svg xmlns="http://www.w3.org/2000/svg"></svg>',
        "assets/a.js":
          'fetch("./engine/x.wasm");const t="Se https://www.apache.org/licenses/ for vilkårene";',
        "assets/a.css": 'body{background:url("../img/a.png")}',
      }),
      [],
    );
  });

  it("et unntak gjelder bare filene det er gitt for", () => {
    assert.deepEqual(
      build({
        "pyodide/0123abcd/pyodide.mjs": "const cdn=`https://cdn.jsdelivr.net/pyodide/v1/full/`;",
        "index.html": '<script src="https://cdn.jsdelivr.net/npm/x.js"></script>',
      }),
      ["index.html https://cdn.jsdelivr.net/npm/x.js"],
    );
  });

  it("finner HTML-attributter uten anførselstegn og hver adresse i srcset", () => {
    assert.deepEqual(
      build({
        "index.html":
          "<script src=https://cdn.example.net/a.js></script>" +
          '<img srcset="./a.png 1x, https://img.example.net/b.png 2x,//img.example.net/c.png 3x">',
      }),
      [
        "index.html https://cdn.example.net/a.js",
        "index.html https://img.example.net/b.png",
        "index.html //img.example.net/c.png",
      ],
    );
  });

  it("W3C-unntaket gjelder bare navnerommene, ikke andre adresser hos W3C", () => {
    assert.deepEqual(
      build({
        "index.html":
          '<svg xmlns="http://www.w3.org/2000/svg"></svg><script src="https://www.w3.org/x.js"></script>',
        "assets/a.js": 'fetch("http://www.w3.org/2000/svg/data.json")',
      }),
      ["assets/a.js http://www.w3.org/2000/svg/data.json", "index.html https://www.w3.org/x.js"],
    );
  });
});
