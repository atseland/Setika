// Bildene fra siste Python-kjøring (figurer og turtle-tegningen) og bildepostene satt inn i
// besvarelsen (`answer_add_image`), slik besvarelsen og PDF-en viser dem. Rust eier bildene
// (docs/besvarelse.md, B26, D341); `delivery_view` gir bare
// listen med avtrykk, og PNG-en hentes her. Avtrykket er innholdet, så en hentet PNG kan
// gjenbrukes så lenge avtrykket er det samme, og et bilde fra en nyere kjøring har et annet.
import { call } from "../backend/transport";
import { onNewDocument } from "../state/documentScope";

const urls = new Map<string, Promise<string>>();

/** Bildet som en `data:`-adresse (virker både i panelet og på PDF-sidene). Feiler med
 * `python.imageGone` når en nyere kjøring har byttet det ut; den som viser bildet henter da listen
 * på nytt. */
export function pythonImageUrl(source: number, letter: string | null, id: string): Promise<string> {
  let url = urls.get(id);
  if (!url) {
    url = call("answer_python_image", { source, letter, id }).then(
      ({ base64 }) => `data:image/png;base64,${base64}`,
    );
    urls.set(id, url);
    // Et mislykket svar kan prøves igjen.
    url.catch(() => urls.delete(id));
  }
  return url;
}

const posts = new Map<string, Promise<string>>();

/** En bildepost i besvarelsen som en `data:`-adresse. Avtrykket er innholdet, som for Python-bildene. */
export function answerImageUrl(source: number, letter: string | null, id: string): Promise<string> {
  let url = posts.get(id);
  if (!url) {
    url = call("answer_image", { source, letter, id }).then(
      ({ base64 }) => `data:image/png;base64,${base64}`,
    );
    posts.set(id, url);
    url.catch(() => posts.delete(id));
  }
  return url;
}

onNewDocument(() => {
  urls.clear();
  posts.clear();
});
