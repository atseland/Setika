Kode: ui/src/components/app/HelpPanel.tsx, ui/src/styles/guide.css, ui/src/guide/state.ts

# Hjelpepanel

Brukerhjelpen i appen (D356): et panel til høyre for arbeidsflaten, ikke en modal dialog, så eleven kan lese og skrive i CAS samtidig. Innholdet er beskrevet i `docs/hjelp.md`.

- Åpnes fra hovedmenyen («Brukerhjelp») og fra lenkeknappen «Les mer i hjelpen» i kommandohjelpen (F1). F1 åpner fortsatt kommandohjelpen.
- Søket i kommandohjelpen viser under kommandotreffene «Se også i brukerhjelpen» (`.help-pages`, #56): høyst fire sider der hvert ord i søket står i tittelen, sammendraget eller teksten, tittelen først (`ui/src/guide/search.ts`, minst 3 tegn). Hver side er en lenke (`<a href="#hjelp/side/<id>">`, 44px høy, understreket) som lukker dialogen og åpner siden i panelet; lenkene nås med Tab, ikke med pilene i lista.
- Øverst står `Panelhode` med tittelen «Brukerhjelp», en tilbakepil til innholdslista når en side eller et oppslag er åpent, og en lukkeknapp. Lukkes panelet (også med Escape når fokus er i panelet), får elementet som åpnet det, fokus tilbake. Escape i panelet går ikke videre til snarveiene i arbeidsflaten; med fokus i arbeidsflaten avbryter Escape verktøyet som før. Lenker i panelet navigerer aldri bort fra appen. Feiler lastingen (uten nett), prøver panelet igjen neste gang det åpnes. En ny side flytter fokus til sidetittelen.
- Bredden er 400px, høyst 40 % av vinduet. Under 760px står panelet under arbeidsflaten i full bredde og er like høyt som vinduet, med egen rulling; når det åpnes, rulles siden ned til det. Arbeidsflaten over beholder hele bredden.
- Innholdslista har seksjonene Kom i gang, Veiledninger, Verktøy, Begreper, Feilsøking og Kommandooppslag (bare oppføringer med en fil i `hjelp/kommandoer/`). En sidetype uten sider vises ikke. Kommandooppslagene står gruppert per kategori i registeret, hver gruppe en lukket `<details>` (`.hjelp-gruppe`) med navnet og antallet. Hver oppføring er en `Lenkeknapp` med sammendraget under i `liten dempet`.
- Eksemplene står som rader: «Inndata» i kodeskrift og «Svar» med tegnet (→ = ≈ ≟) og formelen i MathML, som i CAS. Bygger eksempelet på andre rader (som `f(x) = x^2 - 4` for `Nullpunkt(f)`), står «Lager først: …» i `liten dempet` over inndataene. Meldinger og feil står under svaret. Svarene kommer fra motoren gjennom `hjelp.json`, aldri skrevet for hånd.
- Tabeller i teksten (markdown med `|`) står med tynne linjer (`--linje`) rundt cellene. En tabell som ikke blir lest som tabell, stopper bygget.
- Et kommandooppslag har navnet og beskrivelsen, «Svaret», skrivemåtene, eksemplene, «Begrensninger» og «Se også». Seksjonene fra kommandofila står som HTML laget av `ui/scripts/hjelp.mjs`; lenkene i dem åpner et annet oppslag i panelet.
- Teksten er bare på bokmål (`lang="nb"`). Med nynorsk eller engelsk viser panelet en linje om det over teksten.
