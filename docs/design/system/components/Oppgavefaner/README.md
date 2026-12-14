Kode: ui/src/components/app/TaskTabs.tsx, ui/src/styles/tasks.css, ui/src/document/tasks.ts

# Oppgavefaner

Knappen «Besvarelse» står foran Arbeid og Forhåndsvis PDF. Den åpner sidepanelet uavhengig av arbeidsområde. En skillelinje skiller «Besvarelse» fra visningsvalgene. Aktiv oppgave og aktiv visning har understreking. «Eksporter PDF …» har synlig kant i arbeidsvisningen.

En egen rad (`nav.task-row`) rett under toppfeltet, felles for alle arbeidsområder. Hver oppgave har sin egen CAS-logg, grafikk, regneark og sitt eget Python-program. Raden velger oppgave. Den er ikke en visning inne i et panel, så regelen om at paneler aldri har faner gjelder fortsatt.

- Fanene (`.task-tabs`, `role="tablist"` med navnet «Oppgave») bruker designets `.fane` i en `.task-tab`. Valgt oppgave har `aria-selected="true"`, fet tekst og en 3px `blekk`-strek under (den vanlige `.fane`-tilstanden; fyll og kant i `matte` er forbeholdt hovedfanene). Piltaster, Home og End flytter mellom fanene.
- «+» (`.task-add`, «Ny oppgave») legger til en oppgave bakerst.
- Dobbeltklikk eller F2 gir nytt navn: fanen blir et tekstfelt (`.task-name`). Enter lagrer, Esc avbryter.
- × (`.task-close`) og Delete sletter, og vises bare på den valgte fanen (alle fanene holder plassen, så de ikke flytter seg). Den vises ikke når det bare finnes én oppgave. En oppgave med innhold slettes først etter spørsmålet «Slette *navn*?». Slettingen kan angres fra beskjeden etterpå.
- En liten prikk (`.task-missing`) på fanen betyr at en deloppgave mangler svar. Prikken er skjult for skjermleser; fanen får «Mangler svar: a), c)» som beskrivelse.
- Til høyre (`.delivery-actions`, bak `.fyll`): segmentet Arbeid / Forhåndsvis PDF og «Eksporter PDF …» (`.tekstknapp.kant` i Arbeid, `.primar` i Forhåndsvis PDF). Se Levering.
- Hele raden er 44px høy og ligger på `papir` med `linje` under.
