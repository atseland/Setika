// Brukerhjelpen som HTML (docs/hjelp.md). Leser `hjelp/*.md`, `hjelp/kommandoer/*.md` og `ui/src/generated/hjelp.json` og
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
import remarkGfm from "remark-gfm";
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

/** Sidene og kommandoene fra `hjelp.json`, med teksten fra `hjelp/` gjort om til HTML.
 *  `links.page(id)` gir adressen for `side.md`. `links.command(command)` gir adressen for
 *  `kommando:Navn` (oppføringen fra hjelp.json, med `slug` og `file`), eller `null` når lenken skal
 *  stå som `kode` (nettsidene har bare oppslag for oppføringer med kommandofil).
 *  `headingOffset` flytter overskriftene i teksten ned (`##` blir h2 + offset).
 *  `from` er repoets rot når denne fila er bundlet et annet sted (Astro), ellers `root`.
 *  Hver kommando med fil får `doc: { answer, limits, seeAlso }` (HTML, eller `null` for en
 *  seksjon som mangler); de andre får `doc: null`. */
export function loadHelp({ links, headingOffset = 0, from = root }) {
  const data = JSON.parse(readFileSync(join(from, "ui/src/generated/hjelp.json"), "utf8"));
  const context = {
    links,
    headingOffset,
    ids: new Set(data.pages.map((p) => p.id)),
    commands: new Map(data.commands.map((c) => [c.id, c])),
  };
  const pages = data.pages.map((page) => {
    const markdown = readFileSync(join(from, "hjelp", page.file), "utf8");
    return { ...page, html: render(`hjelp/${page.file}`, markdown, page.blocks, context) };
  });
  const commands = data.commands.map((command) => ({
    ...command,
    doc: command.file
      ? sections(
          `hjelp/${command.file}`,
          readFileSync(join(from, "hjelp", command.file), "utf8"),
          context,
        )
      : null,
  }));
  return { commands, pages };
}

/** Seksjonene i en kommandofil (`## Svaret`, `## Begrensninger`, `## Se også`) hver for seg som
 *  HTML, uten overskriften; appen og nettsidene setter registerdelene mellom dem. Formen sjekkes
 *  av testen i Rust. */
const SECTIONS = { Svaret: "answer", Begrensninger: "limits", "Se også": "seeAlso" };

function sections(where, markdown, context) {
  const body = markdown.replace(/\r\n/g, "\n").replace(/^---\n[\s\S]*?\n---\n/, "");
  /** @type {{ answer: string | null, limits: string | null, seeAlso: string | null }} */
  const doc = { answer: null, limits: null, seeAlso: null };
  for (const part of body.split(/^## /m).slice(1)) {
    const newline = part.indexOf("\n");
    const heading = part.slice(0, newline).trim();
    const key = SECTIONS[heading];
    if (!key) throw new Error(`${where}: ukjent overskrift ${heading}`);
    doc[key] = render(where, part.slice(newline + 1), [], context);
  }
  if (!doc.answer) throw new Error(`${where}: mangler ## Svaret`);
  return doc;
}

/** Teksten i en node, uten formatering. */
const text = (node) => node.value ?? (node.children ?? []).map(text).join("");

function render(where, markdown, blocks, { links, headingOffset, ids, commands }) {
  let block = 0;
  const cas = () => (tree) => {
    visit(tree, (node, index, parent) => {
      if (node.type === "html") throw new Error(`${where}: rå HTML er ikke lov i hjelpen`);
      // En tabell som ikke ble lest, står ellers som `|---|` i teksten.
      if (node.type === "text" && /^\s*\|.*\|\s*$/m.test(node.value))
        throw new Error(`${where}: en tabell ble ikke lest som tabell`);
      // Svar står bare i `cas`-blokker, som testen i Rust kjører; andre kodeblokker avvises.
      if (node.type === "code" && (node.lang !== "cas" || (node.meta && node.meta !== "nytt")))
        throw new Error(
          `${where}: ukjent markør «${[node.lang, node.meta].filter(Boolean).join(" ")}» på en kodeblokk`,
        );
      if (node.type === "code" && node.lang === "cas") {
        const rows = blocks[block++];
        const written = node.value.split("\n").filter((l) => l.trim() !== "");
        if (!rows || rows.some((r) => !written.includes(r.input)))
          throw new Error(
            `${where}: cas-blokk ${block} stemmer ikke med hjelp.json. Kjør UPDATE_HJELP=1 cargo test -p setika-api --test hjelp`,
          );
        parent.children[index] = { type: "html", value: blockHtml(rows) };
      } else if (node.type === "inlineMath" || node.type === "math") {
        parent.children[index] = { type: "html", value: mathml(node.value, node.type === "math") };
      } else if (node.type === "image" || node.type === "imageReference") {
        throw new Error(`${where}: bilder er ikke lov i hjelpen`);
      } else if (node.type === "definition") {
        // `[a]: adresse` bærer adressen for referanselenkene `[tekst][a]`; den sjekkes som en lenke.
        const url = target(node.url);
        if (url === null)
          throw new Error(`${where}: skriv lenken til ${node.url} som [tekst](${node.url})`);
        node.url = url;
      } else if (node.type === "link") {
        const url = target(node.url);
        if (url === null) {
          // Oppslaget har ingen side her: navnet står som kode i stedet for en død lenke.
          parent.children[index] = { type: "inlineCode", value: text(node) };
        } else node.url = url;
      } else if (node.type === "heading") {
        node.depth = Math.min(6, node.depth + headingOffset);
      }
    });
    if (block !== blocks.length)
      throw new Error(`${where}: ${block} cas-blokker, hjelp.json har ${blocks.length}`);
  };
  const target = (url) => {
    const command = url.match(/^kommando:(.+)$/);
    if (command) {
      const entry = commands.get(command[1]);
      if (!entry) throw new Error(`${where}: ukjent kommando ${command[1]}`);
      return links.command(entry);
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
      // Tabeller; `~` alene blir ikke gjennomstreking.
      .use(remarkGfm, { singleTilde: false })
      .use(remarkMath)
      .use(cas)
      .use(remarkRehype, { allowDangerousHtml: true })
      .use(rehypeStringify, { allowDangerousHtml: true })
      .processSync(markdown),
  );
}
