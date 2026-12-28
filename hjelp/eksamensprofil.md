---
id: eksamensprofil
type: veiledning
title: For lærere: eksamensprofilen og kandidatnummeret
summary: Hva eksamensprofilen og eksamensmodus stenger, hvordan du starter dem, og hvor kandidatnummeret står.
---

En eksamensprofil sier hva Setika stenger under en prøve. I appen kommer eksamensmodus i tillegg, med fullskjerm og logg. Setika er ikke en sikker eksamensnettleser: profilen og eksamensmodus er et hjelpemiddel for tilsynet, ikke en sperre mot juks.

## Profilene

- **Matematikk** stenger filer som leses: **Åpne …**, nylige filer, import av CSV, verktøyfiler og Python-filer, og verktøybiblioteket. Tekst lagret før prøven, som aksetitler fra standardvalgene, holdes utenfor.
- **Matematikk uten Steg for steg** stenger det samme, og i tillegg panelet **Steg for steg**.

Eleven kan fortsatt lagre og eksportere arbeidet. **Send tilbakemelding** vises ikke i **Arkiv**, og adressene i **Om Setika** står som tekst. Python kan ikke hente noe fra nettet, verken i eller utenfor profilen.

## Start profilen i appen

1. Velg **Arkiv** og **Start eksamensmodus …**.
2. Skriv kandidatnummeret. **Start eksamensmodus** er sperret til nummeret er skrevet.
3. Velg profil under **Eksamensprofil**.
4. **Sperr innliming av tekst fra andre programmer** er på fra start. Det kan bare endres før du starter.
5. Velg **Start eksamensmodus**. Har dokumentet endringer som ikke er lagret, spør appen først.

Appen åpner et nytt, tomt dokument i fullskjerm, med et oransje banner med klokke og antall hendelser. Lukking og minimering stoppes, og appen fører en logg over tapt fokus, forsøk på å lukke og stoppede innlimninger. Høyreklikk i et tekstfelt gir ingen meny, fordi den på Mac har søk på nettet og KI. Klipp ut, kopier og lim inn med tastaturet.

Velg **Avslutt eksamensmodus** i banneret og bekreft. Dokumentet blir stående, så eleven kan lagre det. Oppsummeringen kan lagres med **Lagre logg …**, og **Siste eksamenslogg …** i **Arkiv** henter den fram senere.

## Start profilen i webappen

Webappen har ingen meny for profilen. Gi elevene adressen med profilen i:

- `https://cas.lektorseland.no/app/?profil=matematikk`
- `https://cas.lektorseland.no/app/?profil=matematikk-uten-steg`

Profilen følger fanen, også når siden lastes på nytt. Den kan ikke byttes eller slås av i samme fane. Uten `?profil=` er webappen som vanlig. I webappen er det ingen fullskjerm, logg eller innlimingssperre; bruk Safe Exam Browser for det. Se [For lærere: Safe Exam Browser](safe-exam-browser.md).

## Kandidatnummeret

Webappen med profil spør etter kandidatnummeret når den starter, i dialogen **Kandidatnummer**. I appen skrives det når eksamensmodus startes. Nummeret står i toppfeltet, i oppgavehodet og på hver side i PDF-en, og i appen først i filnavnet til PDF-en, som `1234-prøve.pdf`. Uten kandidatnummer kan eleven ikke eksportere PDF-en.

## Etter et krasj

I webappen med profil tar Setika kopi av arbeidet med profilen og kandidatnummeret. Når eleven åpner adressen igjen og skriver det samme kandidatnummeret, tilbys kopien i **Gjenopprette arbeid?** Kopier eldre enn 12 timer slettes. Kopier uten profil tilbys aldri i profilen.

En annen elev som skriver samme kandidatnummer på samme maskin innen 12 timer, får også kopien. La elevene bruke hver sin maskin eller konto når det er mulig.
