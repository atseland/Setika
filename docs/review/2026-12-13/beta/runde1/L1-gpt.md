# L1 – Første møte med SkoleCAS på lærer-PC

### L1-G-1: Kalkulatoren kan skjule både svaret og inntastingen
- Alvor: viktig
- Hvor: Kalkulator, bokmål, særlig ved 125 % og 150 %.
- Gjenskaping: Bruk 1093 × 614 eller 911 × 512 CSS-piksler i innholdsflaten. Regn ut 2+3 med Enter. Slå på «Talltaster». Se etter 5 og feltet «Regnestykke». Slå av talltastene ved 911 × 512 og sjekk igjen.
- Observert: [kjørt] skjermbilde 15-kalkulator.png viser tre funksjonsrader og bare deler av den tredje historikkraden ved full størrelse. [kode] Ved bredde ≤1100 kommer tre tallrader under funksjonene. Tastene med mellomrom og polstring krever minst 409 px (6 × 56 + 5 × 8 + 33). Toppfelt, oppgaverad, bunnluft, kalkulatorvalg og inntasting krever i tillegg minst 64 + 44 + 12 + 72 + 100 px, selv uten feltetiketten. Summen er minst 701 px. Historikken kan krympe til null, resten klippes i panelet. Selv uten tallradene kreves minst 509 px før etikett og svar. Å slå av talltaster gir en vei tilbake ved 125 %.
- Forventet: Siste svar og feltet er tilgjengelige samtidig, også med talltaster.
- Bevis: [kode] ui/src/components/CalculatorPanel.tsx:357,472,506–532, ui/src/styles/calculator.css:34–49,110–135,156–180, ui/src/design/components.css:278,380, ui/src/styles/input-menu.css:4–9, ui/src/styles/shell.css:37,248–269, ui/src/styles/tasks.css:6.
- Forslag: Reserver høyde til minst ett svar og feltet. La tasteområdet rulle separat når høyden ikke strekker til.
- Sikkerhet: høy for plassmangelen, Windows-vinduets faktiske mål er ikke målt.

### L1-G-2: PDF-hjelpen lover at utelatte rader er borte også når loggen legges ved
- Alvor: viktig
- Hvor: Besvarelse og Forhåndsvis PDF, bokmål.
- Gjenskaping: Skriv 2+3 og 4+5 på hver sin rad. Åpne Besvarelse og slå av første rad med ●. Velg Forhåndsvis PDF, huk av «Legg ved CAS-loggen» og se nederst i vedlegget.
- Observert: [kjørt] skjermbilde 23-eksport.png viser «Rader merket ○ og rader med feil er ikke med» rett under avkryssingen. [kode] Teksten står også når valget er på. Vedlegget tar med samtlige rader, så en lærer kan dele utregninger som er valgt bort.
- Forventet: Det er tydelig hva mottakeren får i hoveddelen og i vedlegget.
- Bevis: [kode] ui/src/components/DeliveryPreview.tsx:84–93, ui/src/i18n/nb.json:1283, crates/skolecas-api/src/delivery.rs:151–160, ui/src/components/DeliveryPages.tsx:237–253,478.
- Forslag: Skriv «Rader merket ○ og rader med feil er utelatt fra besvarelsen.» Når loggen er valgt, vis «Vedlegget viser alle CAS-rader, også dem du har valgt bort og rader med feil.» Behold informasjonen om ubesvarte deloppgaver.
- Sikkerhet: høy

### L1-G-3: PDF-knappen ser klar ut mens eksporten pågår
- Alvor: mindre
- Hvor: Oppgaveraden og Forhåndsvis PDF, alle språk.
- Gjenskaping: Åpne et dokument med mange oppgaver, velg Forhåndsvis PDF og trykk Eksporter PDF to ganger raskt før filvelgeren åpner.
- Observert: Før første svar er feltene deaktivert og sideområdet tomt uten lastetekst. Ved eksport ignoreres andre trykk mens appen henter data og setter sidene. Knappen endrer verken tekst eller tilgjengelighet. [kjørt] skjermbilde 23b-eksport-ferdig.png viser derimot tydelig kvittering etterpå.
- Forventet: Læreren ser at appen arbeider, slik Python viser «Venter på svar» og «Ferdig».
- Bevis: [kode] ui/src/components/DeliveryPreview.tsx:31–39,70,124–126, ui/src/components/TaskTabs.tsx:217–223, ui/src/delivery.ts:114–128,153–162. [kjørt] skjermbilde 28-python-venter.png og 28b-python-ferdig.png.
- Forslag: Vis «Henter forhåndsvisning …» frem til svar eller feil. Bind knappen til eksportstatus og vis «Lager PDF …» mens den er deaktivert.
- Sikkerhet: høy

### L1-G-4: Filknappen forklarer status, men ikke hva den åpner
- Alvor: mindre
- Hvor: Toppfeltet i alle arbeidsområder, bokmål.
- Gjenskaping: Start med et nytt dokument, hold pekeren over «Uten navn» og finn Lagre som eller Åpne uten hurtigtaster.
- Observert: [kjørt] skjermbilde 01-cas-tom.png viser dokumentnavn, «Ikke lagret», en pil og en separat menyknapp. [kode] Begge åpner Arkiv. Verktøytipset på navnet gjentar navn og status, og det andre sier «Meny». «Arkiv» er skjult visuelt. PDF-eksport er langt lettere å oppdage enn lagring av redigerbart dokument.
- Forventet: Pekeren gir et konkret hint om hvor Åpne og Lagre finnes.
- Bevis: [kode] ui/src/components/FileMenu.tsx:15–37,58–60,111–128, ui/src/i18n/nb.json:161,928.
- Forslag: Bruk «Arkiv – åpne eller lagre dokument» i verktøytipset på filknappen og «Arkiv» på menyknappen. Behold dokumentnavn og status.
- Sikkerhet: høy

**Dekket:** Alle 27 PNG-bilder i lys-1366 og lys-1366-ekstra. [kjørt] skjermbilde 01-cas-tom.png gir en brukbar start med eksempel og Enter. 02-cas.png viser funksjoner og graf sammen. 30-cas-feil.png viser feilen ved uttrykket, men gir lite hjelp til å fullføre det. 29-fokus-toppfelt.png og 29b-fokus-verktoy.png viser tydelig fokus. Ved 1366 × 768 er det tett, men plass til både arbeid og inntasting. Bokmål fremstår konsekvent. [kode] Pluss oppretter oppgave, filmenyen gir åpne/lagre og oppgaveraden gir PDF (ui/src/components/TaskTabs.tsx:190–223, ui/src/files.ts:19–35,94–106). Ingen sikker blokker i disse flytene.

**Ikke dekket:** Andre språk, mørkt tema, matematisk fasit og kontroll av lagrede dokumenter etter gjenåpning.

**Ikke verifisert:** Ingen egen appkjøring, Windows-filvelger eller WebView2-test. Bildene er fra macOS. 1366 × 768 ved 125 % og 150 % gir omtrent 1093 × 614 og 911 × 512 før vindusramme og oppgavelinje. [kode] Begge bredder ligger over grensen for stablede paneler (ui/src/styles/shell.css:364), toppfeltet måler faktisk plass (ui/src/components/Header.tsx:32–48). Ved høyde ≤480 kan hele siden rulle (ui/src/styles/a11y.css:169). Vinduet er konfigurert til 1200 × 780, minimum 720 × 480 (src-tauri/tauri.conf.json:14, src-tauri/src/lib.rs:477–484). Hvordan Windows begrenser startvinduet og hvilken innholdshøyde læreren faktisk får, må sjekkes på Windows.
