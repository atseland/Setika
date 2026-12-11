Kode: ui/src/components/ToolColumn.tsx, ui/src/components/AllTools.tsx, ui/src/geometryTools.ts, ui/src/styles/geometri.css

# Verktoykolonne (verktøyhode i 2D og 3D)

Verktøyene i grafikken som ett fast horisontalt verktøyhode (`.verktoyhode`, 60 px høyt, i flukt med `.panelhode`) øverst i både 2D- og 3D-grafikkortet (`HEADER_APPS` i `ui/src/geometryTools.ts`). Regnearkets grafikk har intet verktøyhode. Verktøyene følger alltid arbeidsområdet, aldri hvilket panel som har tastaturfokus. Det verktøyene lager, blir rader i CAS-loggen.

- Hver gruppe (`.verktoy-gruppe`) har en hovedknapp (`.verktoyknapp`, ikon over kort norsk navn `.navn`) og — når gruppen har flere varianter — en separat pilknapp (`.verktoy-pil`, minst 24×44 px trefflate, `aria-haspopup="menu"`).
- **Forutsigbart klikk:** klikk på `.verktoyknapp` velger alltid gruppens sist brukte verktøy (fast standard første gang). Klikk på `.verktoy-pil` eller `Pil ned` åpner alltid variantmenyen rett under.
- **2D** (hurtigtast 1–6): Flytt, Punkt ▾, Linje ▾ (linjer + konstruksjoner), Mangekant ▾, Sirkel ▾ og Mål ▾. **3D** (hurtigtast 1–5): Flytt, Punkt ▾, Linje, Plan og Legeme ▾, pluss menyknappen `.visning-knapp` («Visning ▾») helt til høyre.
- Til høyre står `.alle-verktoy-knapp` («Alle verktøy», sekundær `.kant`, `Alt+V`). Når et verktøy utenfor de synlige gruppene er aktivt, får den `.er-valgt` (`matte-flate` + `matte`-kant), mens hjelpepillen viser verktøynavnet og neste steg. «Alle verktøy» har søk (med skoleord/aliaser), «Sist brukt» øverst og navngitte grupper, uten brukerstyrt festing (pin).
- **Målt bredde (alltid tekst):** `ResizeObserver` måler tilgjengelig bredde mot faktisk knappbredde og trekker ytterste grupper inn i «Alle verktøy» én og én når panelet blir smalt. I 3D forblir både «Alle verktøy» og «Visning ▾» alltid synlige.
- Aktiv gruppe: `.er-valgt` (`matte-flate` og `matte`-kant) og `aria-pressed="true"` på hovedknappen.
- Verktøyhodet er én horisontal `role="toolbar"` (`aria-orientation="horizontal"`) med roving tabindex.
