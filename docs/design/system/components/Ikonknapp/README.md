Kode: ui/src/design/components.css, ui/src/components/common/Icon.tsx

# Ikonknapp

Kvadratiske knapper med bare ikon (44 × 44px). Ikonene tegnes i `components/common/Icon.tsx` (`Icon`, `ToolIcon`, og `Glyph` for et ikon med én sti), eller som `<svg>` i komponenten som bruker dem.

- Navnet ligger i `aria-label`, og det samme står i `title`, med hurtigtast der det finnes en: «Kommandohjelp (F1)». I verktøylinja står navnet i `data-tips` i stedet for `title`, så tipset også vises ved tastaturfokus (se Verktoykolonne).
- Knapper som slås av og på, bruker `aria-pressed`. Trykket gir `matte-flate` med `matte`-kant.
- `.ikonknapp.kant` brukes i lister med flere like knapper. Den som ikke kan brukes, får `aria-disabled="true"`.
- Mindre knapper finnes der de står tett i en rad og ikke er hovedhandling: øyet på CAS-rader (`.cas-eye`, 44 × 36px, og 30px høy i et lavt vindu) og «+» og × i oppgaveraden (32 × 32px). De er et avvik fra 44px som er bygget slik.
- Knappene i regnearkets verktøylinje (`.ikonknapp.sheet-tool`, D339) er 36 px brede, ikke 44 px, så linja får plass på én rad i panelet på 680 px. 36 px er over minstemålet i WCAG 2.5.8 (24 px). Avviket er godkjent av stedfortrederen 2026-12-18. Høyden følger `mal-min`. Se Regneark-panel i `arbeidsomrader.md`.
- Svarformen på CAS-rader (`.cas-form`, D337) er en ikonknapp med tynn kant som viser formen svaret står i nå: `=` eksakt, `≈` desimaltall, `✓` beholdt. Se CASrad.
