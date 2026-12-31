// KR8 (docs/udir-krav.md): ingen tekst står uoversatt i nynorsk eller engelsk. At hvert språk har alle
// nøklene, sjekker `tsc` (src/i18n/index.ts) og `cargo test` (feilmeldingene); her fanges en tekst
// som er kopiert fra bokmål uten å bli oversatt. Gjelder både src/i18n/*.json og src/i18n/errors/.
//
//   node scripts/check-i18n.mjs        (kjøres av `pnpm build` og `pnpm build:web`)
//
// - Engelsk: en tekst som er lik bokmål, feiler, med mindre nøkkelen står i SAME_IN_EN.
// - Nynorsk, to sjekker (agentens forslag og PLs retting R4, 2026-12-19):
//   1. En nynorsktekst som er lik bokmål, feiler, med mindre nøkkelen og teksten står i
//      src/i18n/nn-lik-nb.json (tekster som er gjennomgått og er riktige på nynorsk, som «Avbryt»).
//      Verdien står med, så en endret bokmålstekst må vurderes på nytt: står nøkkelen der med en
//      annen tekst enn nb og nn har, feiler sjekken til lista er rettet.
//   2. En nynorsktekst med et ord i BOKMAL feiler også når den ellers er endret: ord som er byttet ut
//      i tekstene som er oversatt, og som ikke finnes i nynorsk.
// - Begge: en tom tekst der bokmål har tekst, feiler.
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** Engelske tekster som med vilje er like bokmål: navn, forkortelser, tegn og ord som er like. */
export const SAME_IN_EN = new Set([
  "sheet.histogram",
  "error.sheet.xlsxNotices",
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
  "error.word.parameter",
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
  "legeme", // lekam
  "legemer", // lekamar
]);

/** Ordene i en tekst, uten parametrene (`{name}`). */
const words = (text) =>
  text
    .toLowerCase()
    .replace(/\{\w+\}/g, " ")
    .match(/[a-zæøåéèêóòôü]+/g) ?? [];

const hasWords = (text) => /\p{L}{2}/u.test(text);
const isEmpty = (text, key, nb) => text.trim() === "" && (nb[key] ?? "").trim() !== "";

/**
 * Tekstene som står uoversatt, som `{ language, key, text, why }`. `sameNn` er nøkkel → tekst for
 * nynorsktekstene som er godkjent like bokmål (src/i18n/nn-lik-nb.json).
 */
export function untranslated(nb, nn, en, sameNn = {}) {
  const found = [];
  for (const [key, text] of Object.entries(en)) {
    if (isEmpty(text, key, nb)) found.push({ language: "en", key, text, why: "tom" });
    else if (text === nb[key] && hasWords(text) && !SAME_IN_EN.has(key))
      found.push({ language: "en", key, text, why: "lik bokmål" });
  }
  for (const [key, text] of Object.entries(nn)) {
    if (isEmpty(text, key, nb)) {
      found.push({ language: "nn", key, text, why: "tom" });
      continue;
    }
    if (text === nb[key] && hasWords(text) && sameNn[key] !== text)
      found.push({ language: "nn", key, text, why: "lik bokmål og ikke i nn-lik-nb.json" });
    const hits = words(text).filter((word) => BOKMAL.has(word));
    if (hits.length) found.push({ language: "nn", key, text, why: `bokmål: ${hits.join(", ")}` });
  }
  for (const [key, text] of Object.entries(sameNn))
    if (nn[key] !== text || nb[key] !== text)
      found.push({
        language: "nn",
        key,
        text,
        why: "står i nn-lik-nb.json, men nb eller nn er endret: vurder teksten på nytt og rett lista",
      });
  return found;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const dir = join(resolve(dirname(fileURLToPath(import.meta.url)), ".."), "src", "i18n");
  const read = (name) => JSON.parse(readFileSync(join(dir, name), "utf8"));
  const same = read("nn-lik-nb.json");
  const found = [
    ...untranslated(read("nb.json"), read("nn.json"), read("en.json"), same.main),
    ...untranslated(
      read("errors/nb.json"),
      read("errors/nn.json"),
      read("errors/en.json"),
      same.errors,
    ),
  ];
  for (const { language, key, text, why } of found)
    console.error(`${language} ${key}: ${JSON.stringify(text)} (${why})`);
  if (found.length) {
    console.error(
      `check-i18n: ${found.length} tekst(er) står uoversatt (KR8). Oversett dem. Er teksten riktig lik ` +
        "bokmål, legg nøkkelen i SAME_IN_EN i scripts/check-i18n.mjs (engelsk) eller nøkkelen og teksten " +
        "i src/i18n/nn-lik-nb.json (nynorsk).",
    );
    process.exit(1);
  }
  console.log("check-i18n: nynorsk og engelsk er oversatt");
}
