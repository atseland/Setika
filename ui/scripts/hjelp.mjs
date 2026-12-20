// Brukerhjelpen som HTML (docs/hjelp.md). Leser `hjelp/*.md` og `ui/src/generated/hjelp.json` og
// gjør markdown om til HTML når appen eller nettsidene bygges: appen gjennom Vite-pluginen i
// `vite.config.ts` (modulen `virtual:hjelp`), nettsidene i portal/setika ved å importere denne fila.
// Ingen markdown leses mens appen kjører.
//
// Matematikk (`$…$`) og svarene i `cas`-blokkene settes med appens KaTeX som MathML, slik
// `Formula.tsx` gjør, så sidene trenger verken KaTeX-CSS eller skrifter fra et annet sted.
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import katex from "katex";
import remarkFrontmatter from "remark-frontmatter";
import remarkMath from "remark-math";
import remarkParse from "remark-parse";
import remarkRehype from "remark-rehype";
import rehypeStringify from "rehype-stringify";
import { unified } from "unified";
import { visit } from "unist-util-visit";

/** Repoets rot. */
export const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
export const sourceDir = join(root, "hjelp");
export const generatedFile = join(root, "ui/src/generated/hjelp.json");

const MACROS = { "\\vec": "\\overrightarrow{#1}" };

/** LaTeX som MathML, med samme valg som `Formula.tsx`. */
export const mathml = (latex, display = false) =>
  `<span class="math">${katex.renderToString(latex, {
    throwOnError: true,
    output: "mathml",
    displayMode: display,
    macros: { ...MACROS },
  })}</span>`;

const escape = (text) =>
  String(text).replace(
    /[&<>"]/g,
    (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c],
  );

/** `kode` i baktikker som `<code>`; resten escapes. For fakta i registeret, som ikke er markdown. */
export const inline = (text) =>
  escape(text).replace(/`([^`]+)`/g, (_, code) => `<code>${code}</code>`);

/** Ett svar slik motoren ga det: tegnet og formelen per resultatlinje. */
export const answerHtml = (shown) => {
  const lines = shown.answer.map(
    (line) =>
      `<span class="hjelp-svarlinje"><span class="hjelp-tegn">${escape(line.sign)}</span> ${mathml(line.latex)}</span>`,
  );
  const note = shown.note ? `<p class="hjelp-merknad">${escape(shown.note)}</p>` : "";
  const error = shown.error ? `<p class="hjelp-feil">${escape(shown.error)}</p>` : "";
  return lines.join("") + note + error;
};

/** Radene i én `cas`-blokk: inndata og svar hver for seg, så inndataen kan kopieres alene. */
const blockHtml = (rows) =>
  `<ol class="hjelp-rader">${rows
    .map(
      (row) =>
        `<li class="hjelp-rad"><div class="hjelp-inndata"><span class="hjelp-etikett">Inndata</span><code>${escape(row.input)}</code></div>` +
        (row.shown.answer.length > 0 || row.shown.note
          ? `<div class="hjelp-svar"><span class="hjelp-etikett">Svar</span>${answerHtml({ ...row.shown, error: null })}</div>`
          : "") +
        (row.shown.error
          ? `<div class="hjelp-svar"><span class="hjelp-etikett">Melding</span><p class="hjelp-feil">${escape(row.shown.error)}</p></div>`
          : "") +
        (row.flipped
          ? `<div class="hjelp-svar"><span class="hjelp-etikett">Etter klikk på =</span>${answerHtml(row.flipped)}</div>`
          : "") +
        "</li>",
    )
    .join("")}</ol>`;

/** Sidene fra `hjelp.json`, med teksten fra `hjelp/` gjort om til HTML.
 *  `links.page(id)` og `links.command(id)` gir adressene for `side.md` og `kommando:Navn`.
 *  `headingOffset` flytter overskriftene i teksten ned (`##` blir h2 + offset).
 *  `from` er repoets rot når denne fila er bundlet et annet sted (Astro), ellers `root`. */
export function loadHelp({ links, headingOffset = 0, from = root }) {
  const data = JSON.parse(readFileSync(join(from, "ui/src/generated/hjelp.json"), "utf8"));
  const ids = new Set(data.pages.map((p) => p.id));
  const commands = new Set(data.commands.map((c) => c.id));
  const pages = data.pages.map((page) => {
    const markdown = readFileSync(join(from, "hjelp", page.file), "utf8");
    return { ...page, html: render(page, markdown, { links, headingOffset, ids, commands }) };
  });
  return { commands: data.commands, pages };
}

function render(page, markdown, { links, headingOffset, ids, commands }) {
  const where = `hjelp/${page.file}`;
  let block = 0;
  const cas = () => (tree) => {
    visit(tree, (node, index, parent) => {
      if (node.type === "html") throw new Error(`${where}: rå HTML er ikke lov i hjelpen`);
      if (node.type === "code" && node.lang === "cas") {
        const rows = page.blocks[block++];
        const written = node.value.split("\n").filter((l) => l.trim() !== "");
        if (!rows || rows.some((r) => !written.includes(r.input)))
          throw new Error(
            `${where}: cas-blokk ${block} stemmer ikke med hjelp.json. Kjør UPDATE_HJELP=1 cargo test -p setika-api --test hjelp`,
          );
        parent.children[index] = { type: "html", value: blockHtml(rows) };
      } else if (node.type === "inlineMath" || node.type === "math") {
        parent.children[index] = { type: "html", value: mathml(node.value, node.type === "math") };
      } else if (node.type === "link") {
        node.url = target(node.url);
      } else if (node.type === "heading") {
        node.depth = Math.min(6, node.depth + headingOffset);
      }
    });
    if (block !== page.blocks.length)
      throw new Error(`${where}: ${block} cas-blokker, hjelp.json har ${page.blocks.length}`);
  };
  const target = (url) => {
    const command = url.match(/^kommando:(.+)$/);
    if (command) {
      if (!commands.has(command[1])) throw new Error(`${where}: ukjent kommando ${command[1]}`);
      return links.command(command[1]);
    }
    const local = url.match(/^([a-z0-9-]+)\.md$/);
    if (local) {
      if (!ids.has(local[1])) throw new Error(`${where}: ukjent side ${url}`);
      return links.page(local[1]);
    }
    throw new Error(`${where}: lenken ${url} går ut av hjelpen`);
  };
  // Forsiden (`---`) leses av testen i Rust; her tas den bare bort.
  return String(
    unified()
      .use(remarkParse)
      .use(remarkFrontmatter)
      .use(remarkMath)
      .use(cas)
      .use(remarkRehype, { allowDangerousHtml: true })
      .use(rehypeStringify, { allowDangerousHtml: true })
      .processSync(markdown),
  );
}
