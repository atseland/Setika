Kode: ui/src/components/app/HelpPanel.tsx, ui/src/styles/guide.css, ui/src/guide/state.ts

# Hjelpepanel

Brukerhjelpen i appen (D356): et panel til høyre for arbeidsflaten, ikke en modal dialog, så eleven kan lese og skrive i CAS samtidig. Innholdet er beskrevet i `docs/hjelp.md`.

- Åpnes fra hovedmenyen («Brukerhjelp») og fra lenkeknappen «Les mer i hjelpen» i kommandohjelpen (F1). F1 åpner fortsatt kommandohjelpen.
- Øverst står `Panelhode` med tittelen «Brukerhjelp», en tilbakepil til innholdslista når en side eller et oppslag er åpent, og en lukkeknapp. Lukkes panelet, får elementet som åpnet det, fokus tilbake. En ny side flytter fokus til sidetittelen.
- Bredden er 400px, høyst 40 % av vinduet. Under 760px står panelet under arbeidsflaten i full bredde og er like høyt som vinduet, med egen rulling; når det åpnes, rulles siden ned til det. Arbeidsflaten over beholder hele bredden.
- Innholdslista har seksjonene Veiledninger, Feilsøking og Kommandooppslag (bare oppføringer med en fil i `hjelp/kommandoer/`). Hver oppføring er en `Lenkeknapp` med sammendraget under i `liten dempet`.
- Eksemplene står som rader: «Inndata» i kodeskrift og «Svar» med tegnet (→ = ≈ ≟) og formelen i MathML, som i CAS. Meldinger og feil står under svaret. Svarene kommer fra motoren gjennom `hjelp.json`, aldri skrevet for hånd.
- Et kommandooppslag har navnet og beskrivelsen, «Svaret», skrivemåtene, eksemplene, «Begrensninger» og «Se også». Seksjonene fra kommandofila står som HTML laget av `ui/scripts/hjelp.mjs`; lenkene i dem åpner et annet oppslag i panelet.
- Teksten er bare på bokmål (`lang="nb"`). Med nynorsk eller engelsk viser panelet en linje om det over teksten.
