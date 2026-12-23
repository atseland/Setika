// «Se også» i Kommandohjelpen (#56): sidene i Brukerhjelpen som har ordene i søket.
import assert from "node:assert/strict";
import { describe, it } from "vitest";
import { pagesMatching } from "../src/guide/search";
import type { GuidePage } from "../src/guide/types";

const page = (id: string, title: string, summary: string, html: string): GuidePage => ({
  id,
  type: "veiledning",
  title,
  summary,
  commands: [],
  errors: [],
  html,
});

const pages = [
  page(
    "gangetegn",
    "Mangler gangetegn",
    "Når CAS ber om *.",
    "<p>En <b>enhet</b> etter et tall gir en feil.</p>",
  ),
  page("vektor", "Vektorer", "Lag enhetsvektorer.", "<p>Klikk en vektor.</p>"),
  page(
    "diagram",
    "Lag et diagram i regnearket",
    "Marker dataene.",
    "<p>Skriv enheten i aksenavnet.</p>",
  ),
  page("cas", "Kom i gang med CAS", "Skriv en rad.", "<p>Trykk Enter.</p>"),
];
const ids = (query: string) => pagesMatching(pages, query).map((p) => p.id);

describe("Se også i Kommandohjelpen", () => {
  it("finner ordet i tittelen, sammendraget og teksten, tittelen først", () => {
    assert.deepEqual(ids("diagram"), ["diagram"]);
    assert.deepEqual(ids("Enhet"), ["vektor", "gangetegn", "diagram"]);
  });

  it("alle ordene må stå på siden, og HTML-merkene teller ikke", () => {
    assert.deepEqual(ids("enhet tall"), ["gangetegn"]);
    assert.deepEqual(ids("enhet regnearket"), ["diagram"]);
    assert.deepEqual(ids("<b>"), []);
  });

  it("korte og tomme søk gir ingen sider", () => {
    assert.deepEqual(ids(""), []);
    assert.deepEqual(ids("  "), []);
    assert.deepEqual(ids("ve"), []);
  });

  it("gir høyst fire sider", () => {
    const many = Array.from({ length: 6 }, (_, i) =>
      page(`p${i}`, `Side ${i}`, "", "<p>felles</p>"),
    );
    assert.equal(pagesMatching(many, "felles").length, 4);
  });
});
