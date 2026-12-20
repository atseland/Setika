// Brukerhjelpen slik `virtual:hjelp` gir den (ui/scripts/hjelp.mjs, docs/hjelp.md): registeret på
// bokmål med svarene fra motoren, og sidene i `hjelp/` gjort om til HTML da appen ble bygget.
import type { Category, Field } from "../backend/helpApi";

/** Et svar slik motoren ga det, med tegnet foran hver linje (`→`, `=`, `≈`, `≟`). */
export interface Shown {
  answer: { sign: string; text: string; latex: string }[];
  note: string | null;
  error: string | null;
}

export interface GuideExample {
  index: number;
  line: string;
  setup: string[];
  fields: Field[];
  /** Det lagrede svaret; `shown` er det motoren ga da hjelpen ble laget. */
  answer: string | null;
  shown?: Shown;
}

export interface GuideCommand {
  id: string;
  name: string;
  aliases: string[];
  category: Category;
  description: string;
  signatures: { label: string; fields: Field[] }[];
  examples: GuideExample[];
  /** Adressedelen på nettet og filnavnet i `hjelp/kommandoer/` uten `.md`. */
  slug: string;
  /** `kommandoer/<slug>.md`, eller `null` når oppføringen ennå ikke har kommandofil. */
  file: string | null;
  /** Seksjonene i kommandofila som HTML, laget av ui/scripts/hjelp.mjs. */
  doc: {
    answer: string;
    limits: string | null;
    seeAlso: string | null;
  } | null;
}

export interface GuidePage {
  id: string;
  type: string;
  title: string;
  summary: string;
  commands: string[];
  errors: string[];
  /** Teksten som HTML, laget av ui/scripts/hjelp.mjs. */
  html: string;
}

export interface Guide {
  commands: GuideCommand[];
  pages: GuidePage[];
}
