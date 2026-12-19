// KR8 (docs/udir-krav.md): ingen tekst står uoversatt i nynorsk eller engelsk. At hvert språk har alle
// nøklene, sjekker `tsc` (src/i18n/index.ts) og `cargo test` (feilmeldingene); her fanges en tekst
// som er kopiert fra bokmål uten å bli oversatt. Gjelder både src/i18n/*.json og src/i18n/errors/.
//
//   node scripts/check-i18n.mjs        (kjøres av `pnpm build` og `pnpm build:web`)
//
// - Engelsk: en tekst som er lik bokmål, feiler, med mindre nøkkelen står i SAME_IN_EN.
// - Nynorsk: mange tekster er riktig like bokmål («Avbryt», «Prisme»), så en liste over dem ville
//   ikke vært kort. I stedet feiler en nynorsktekst som har et ord i BOKMAL: ord som er byttet ut i
//   tekstene som er oversatt, og som ikke finnes i nynorsk (agentens forslag, 2026-12-19). Et bokmålsord
//   som ikke står i lista, slipper gjennom; legg det til når det dukker opp.
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** Engelske tekster som med vilje er like bokmål: navn, forkortelser, tegn og ord som er like. */
export const SAME_IN_EN = new Set([
  "sheet.histogram",
  "app.threeD",
  "app.cas",
  "app.python",
  "panel.cas",
  "work.algebra",
  "toolcolumn.tip",
  "cas.placeholder",
  "cas.mode.integral",
  "tool.graphTangent",
  "ckey.pi",
  "ckey.minus",
  "probability.param.lambda",
  "probability.underNull",
  "probability.test",
  "sheet.stat.sum",
  "sheet.stat.median",
  "table.start",
  "sheet.stats.data",
  "prefs.tab.python",
  "export.data",
  "help.category.algebra",
  "help.category.space",
  "help.category.cas",
  "help.category.python",
  "tool.ellipse",
  "protocol.pause",
  "animation.format",
  "python.program",
  "python.send.submit",
  "panel.python",
  "about.python",
  "view.size.normal",
  "python.key.esc",
  "sheet.stats.histogram",
  "answers.space",
  "regression.stepData",
  "regression.form",
  "sheet.autoGlyph",
  "sheet.fxGlyph",
  "error.raw",
  "error.cas.what.determinant",
  "error.exam.log.start",
  "error.export.cas.row",
  "error.export.cas.integral",
  "error.math.value",
]);

/** Bokmålsord med en annen form på nynorsk (nynorsk i parentes). */
export const BOKMAL = new Set([
  "ikke", // ikkje
  "et", // eit
  "være", // vere
  "fra", // frå
  "bare", // berre
  "velg", // vel
  "finnes", // finst
  "ble", // vart, blei
  "uten", // utan
  "høyst", // høgst
  "noe", // noko
  "noen", // nokon
  "hver", // kvar
  "hvert", // kvart
  "hva", // kva
  "hvilken", // kva for
  "hvordan", // korleis
  "mye", // mykje
  "disse", // desse
  "ennå", // enno
  "sammen", // saman
  "samme", // same
  "selv", // sjølv
  "dem", // dei
  "hele", // heile
  "navn", // namn
  "tall", // tal
  "antall", // tal på
  "punkter", // punkt
  "løsning", // løysing
  "åpne", // opne
  "mens", // medan
  "annen", // annan
  "annet", // anna
  "siden", // sidan
  "flere", // fleire
  "allerede", // allereie
  "mer", // meir
  "tidligere", // tidlegare
  "visning", // vising
  "forventning", // forventing
  "nettleseren", // nettlesaren
]);

/** Ordene i en tekst, uten parametrene (`{name}`). */
const words = (text) =>
  text
    .toLowerCase()
    .replace(/\{\w+\}/g, " ")
    .match(/[a-zæøåéèêóòôü]+/g) ?? [];

/** Tekstene som står uoversatt, som `{ language, key, text, why }`. */
export function untranslated(nb, nn, en) {
  const found = [];
  for (const [key, text] of Object.entries(en))
    if (text === nb[key] && /\p{L}{2}/u.test(text) && !SAME_IN_EN.has(key))
      found.push({ language: "en", key, text, why: "lik bokmål" });
  for (const [key, text] of Object.entries(nn)) {
    const hits = words(text).filter((word) => BOKMAL.has(word));
    if (hits.length) found.push({ language: "nn", key, text, why: `bokmål: ${hits.join(", ")}` });
  }
  return found;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const dir = join(resolve(dirname(fileURLToPath(import.meta.url)), ".."), "src", "i18n");
  const read = (name) => JSON.parse(readFileSync(join(dir, name), "utf8"));
  const found = [
    ...untranslated(read("nb.json"), read("nn.json"), read("en.json")),
    ...untranslated(read("errors/nb.json"), read("errors/nn.json"), read("errors/en.json")),
  ];
  for (const { language, key, text, why } of found)
    console.error(`${language} ${key}: ${JSON.stringify(text)} (${why})`);
  if (found.length) {
    console.error(
      `check-i18n: ${found.length} tekst(er) står uoversatt (KR8). Oversett dem; er teksten med vilje lik ` +
        "bokmål på engelsk, legg nøkkelen i SAME_IN_EN i scripts/check-i18n.mjs.",
    );
    process.exit(1);
  }
  console.log("check-i18n: nynorsk og engelsk er oversatt");
}
