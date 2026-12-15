// Bildene fra siste Python-kjøring (figurer og turtle-tegningen), slik besvarelsen og PDF-en viser
// dem. Rust eier bildene (docs/besvarelse.md, B26); `answer_view` og `delivery_view` gir bare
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

onNewDocument(() => urls.clear());
