---
id: safe-exam-browser
type: veiledning
title: For lærere: Safe Exam Browser
summary: Det du må vite før elevene bruker webappen i Safe Exam Browser: innstillinger, kontrollkode, lagring og PDF.
---

Webappen kan brukes i Safe Exam Browser (SEB) med en eksamensprofil i adressen. Se [For lærere: eksamensprofilen og kandidatnummeret](eksamensprofil.md). Prøv alltid oppsettet i den SEB-en elevene skal bruke. Ikke alt her er prøvd i ekte SEB på Windows og iPad.

## Før prøven

- Sett startadressen i `.seb`-filen til webappen med profilen, som `https://cas.lektorseland.no/app/?profil=matematikk`.
- Tillat nedlasting og opplasting, så elevene kan lagre og levere: `allowDownUploads`, `allowDownloads`, og på macOS `allowUploads` og `allowOpenAndSavePanel`. På iPad trengs `allowUploadsiOS`.
- Velg den moderne nettvisningen: `browserWindowWebView` = 3.
- La `browserWindowAllowReload` være på, og la `useTemporaryDownUploadDirectory` være av. En midlertidig mappe slettes av SEB, med besvarelsene i.
- Prøv hele løypa i den oppsatte SEB-en før elevene får den: skriv i CAS, lagre, last siden på nytt og eksporter PDF. Sjekk at **Åpne …** ikke står i filmenyen, for eksamensprofilen åpner ingen filer. Prøv gjenopprettingen også: avslutt SEB midt i arbeidet, åpne adressen igjen og skriv samme kandidatnummer.

## Kontrollkoden

Under SEB viser toppfeltet **Kontrollkode** med åtte tegn når SEB gir Setika nøkkelen til oppsettet. Koden er den samme for samme `.seb`-fil og startadresse. Står det ingen kontrollkode, har du ikke fått bekreftet oppsettet. Sjekk da at den moderne nettvisningen er valgt (`browserWindowWebView` = 3). Sammenlign den med koden skriptet `seb/kontrollkode.sh` i Setika-repoet gir for fila: er den lik, kjører eleven Setika med den fila.

## Under prøven

- Laster eleven siden på nytt i SEB, er arbeidet med videre.
- Lagre laster ned en `.setika`-fil til nedlastingsmappen. Eleven bør lagre underveis.
- Utskrift på papir finnes ikke i SEB. **Eksporter PDF …** lager PDF-en av bilder av sidene og laster den ned. Teksten i den PDF-en kan ikke markeres eller søkes i.
- Krasjer eller avsluttes SEB, tilbys arbeidet igjen når eleven åpner adressen og skriver samme kandidatnummer, innen 12 timer.

## Mellom to elever på samme maskin

- Avslutt SEB, eller start en ny økt. I samme økt gir en omlasting den forrige elevens arbeid.
- Samle inn besvarelsene og fjern dem fra maskinen. Å avslutte SEB sletter ikke nedlastede filer, så de ligger ellers igjen til neste elev.
