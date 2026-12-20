# Sluttrapport: langkjøringen 2026-12-19 «Setika klar for Udir»

Skrevet av PL 2026-12-20. Mandatet står øverst i `CLAUDE.md`. Status per krav står i `docs/udir-krav.md`, og hvert valg er ført i `kjoring/logg.md`. Alle seks sporene er flettet og pushet. Siste app-commit er `def3ba9f`. Commitene etter den endrer bare docs, kjøringens filer og ett testskript for Linux.

## Ferdig når

| Punkt | Status |
|---|---|
| 1. KR1–KR16 har status med bevis, T7 er besvart | Ja. 10 krav er oppfylt, fem av dem med forbehold (KR6, KR8, KR9, KR11 og KR15), og 6 er tilrettelagt. For KR8 kan samisk ikke oppfylles i repoet. T7 er besvart med ja og vilkår |
| 2. KR12: benkene er kjørt på siste `main`, ingen galt svar, resultatsiden finnes | Ja, se under |
| 3. Eksamensprofilen er prøvd i den ekte appen, webappen og WKWebView | Ja, i sporet `eksamen` (`75026f20`). `e2e/web-profil.test.mjs` er grønn i full e2e på `def3ba9f` |
| 4. Ingen regresjon på samme commit | Ja, se under |
| 5. `main` er pushet, og sluttrapporten finnes | Ja |

## Sluttserien på `def3ba9f` [kjørt]

| Kjøring | Resultat |
|---|---|
| G3 (`.githooks/pre-push`: fmt, build, clippy, Rust- og doc-tester, `python:core`, `unit`, `smoke`, `e2e:app`, `build:web`, `smoke:web`, utrulling) | Bestått, webappen er rullet ut |
| Full e2e (`pnpm -C ui e2e`) | 752 tester: 748 ok, 0 feil, 4 hoppet over |
| Linux på hermes (`ui/e2e-app/linux/kjor.sh`) | 53 ok, 0 feil, 1 hoppet over (bare macOS). Første forsøk stoppet fordi mise ikke godtok `mise.toml` i klonen. Skriptet er rettet (`6852fd90`, bare testskriptet) |
| Windows-VM-en (`ui/e2e-app/windows/kjor.sh`, bygg 50568808588 fra `def3ba9f`) | 50 ok, 0 feil, 1 hoppet over |
| NDLA-benken (5646 saker) | 0 galt. Riktig 5494, fasit mistenkt 14, rigg 12, hull 1, feilkode 51 |
| Gap-benken (839 rader, 765 unike) | 0 galt. Hull 0, feilkode 10 |
| Eksamensbenken (67 sett, 2220 saker) | 0 galt. Riktig 2150, hull 1, feilkode 26 |

«Fasit mistenkt» og «rigg» er gjennomgått for hånd og kontrollert av Astra. «Uavklart» betyr at sammenligningen ikke kunne avgjøre saken. Ingen av disse sakene er et galt svar. Tallene per fag og årgang står i `docs/riktighet.md`.

## Krav for krav

| Krav | Status | Bygget og verifisert | Ikke verifisert, eller eieren må |
|---|---|---|---|
| KR1 Eksamensprofil | Oppfylt | Profilene i appen og webappen (`?profil=`). Webappen er uendret uten profil [kjørt] | Ekte SEB (P21) |
| KR2 Kontrollkode | Tilrettelagt | Koden står i toppfeltet under SEB, `seb/kontrollkode.sh` [kjørt i etterliknet SEB] | Ekte SEB (P21) |
| KR3 Ingenting utenfor domenet | Oppfylt | `check-offsite` i bygget, `web-domene` [kjørt] | – |
| KR4 Låste versjoner | Tilrettelagt, utsatt (D355) | `--base` for `/v/V26/` [kjørt]. Math-RAG-grenen `setika-kr4-kr5` er parkert | Etter public beta: ta grenen i bruk |
| KR5 Egen hosting | Tilrettelagt (D355) | `deploy/Caddyfile`, `drift.md` med «Flytte hostingen», `sjekk:web` [kjørt lokalt over HTTP] | HTTPS med ekte sertifikat |
| KR6 Gjentakbart bygg | Oppfylt på macOS | Låste verktøy, `SHA256SUMS`, to like bygg [kjørt] | På tvers av OS |
| KR7 Universell utforming | Tilrettelagt | B1–B14, axe i begge temaer, VoiceOver 13/13, NVDA mot webappen [kjørt]. Utkast til erklæring | 3.1.2 er ikke oppfylt (MathLive leser formler på engelsk). Eieren må få T5 gjort med en skjermleserbruker, fylle inn kontaktpunkt og frist, og publisere på uustatus.no |
| KR8 Språk | Oppfylt for nn og en | `check-i18n` [kjørt] | Samisk trenger en menneskelig oversetter |
| KR9 Personvern | Oppfylt i appen | «Om Setika», `personvern.md`, ingen informasjonskapsler [kjørt]. Oppdateringen er beskrevet | Lenke fra landingssiden (eget repo) |
| KR10 Kandidatnummer | Oppfylt | Motor, banner og PDF-navn [kjørt] | – |
| KR11 Krasj i SEB | Oppfylt i webappen | Kopien tilbys i samme profil [kjørt]. SEB-lagring målt i WKWebView og i Windows SEB | Ekte SEB (P21) |
| KR12 Riktighet | Oppfylt | Tre benker, 0 galt, `docs/riktighet.md` [kjørt] | Fasiten er løsningsforslag skrevet av mennesker. For 10 sett finnes bare et maskinlaget løsningsforslag |
| KR13 Rask oppstart | Oppfylt | Bakgrunnslastingen er 16,9 MB [kjørt] | Billig PC (T8) |
| KR14 SEB-filer | Tilrettelagt | `seb/*.seb`, startet i SEB for Windows [kjørt] | Prøve i Inspera eller Dugga (T1), og P22 |
| KR15 TAO | Oppfylt i TAO CE med QTI 2.2 | PCI og pakke importert. En elev løste, lastet på nytt og leverte, med og uten headere [kjørt, Chromium]. `web-tao` 12/12 | TAO må hente tilstanden jevnlig og tillate flere forsøk. `tao.json` er tom på cas.lektorseland.no, så eieren må legge inn adressen til eksamenssystemet. QTI 3.0, andre nettlesere og Udirs EPS er ikke prøvd |
| KR16 Utrulling på skolene | Tilrettelagt | Installasjon som standardbruker i VM-en, installasjon, `.setika` og avinstallasjon [kjørt]. Alle pakker bygget i CI [kjørt]. App Store-sandkassen [kjørt] | Eieren må lage nøkkel og adresse for oppdateringer, sørge for kodesignering, kontoer og innsending (App Store, Microsoft Store, Snap Store), og laste opp til Intune og Jamf |

**T7:** ja, med tre vilkår:
- TAO sender COOP `same-origin` og COEP `require-corp`. Det gjør ikke TAO CE som standard.
- Setika sender CORP. Det gjør cas.lektorseland.no fra 2026-12-19, etter eieren sa ja.
- Rammen har `allow="cross-origin-isolated"`.

Uten headerne virker CAS, `print` og Stopp, men ikke avbryt og `input()`.

## Endringer på serveren i kjøringen

- **Utrulling av webappen ved hver push av `main`:** sju ganger, alle med G3 bestått.
- **CORP på `cas.lektorseland.no/app/*`:** Math-RAG `c40d62d`, etter eierens ja 2026-12-19. Den rulles tilbake ved å reverte commiten.

## Valg PL tok som eieren bør kjenne til

Valgene står med grunn i `kjoring/logg.md`.

- **KR11:** en kopi er knyttet til kandidatnummer og profil og må være under 12 timer gammel.
- **KR15:** TAO CE tar ikke imot QTI 3.0, så KR15 oppfylles med QTI 2.2. Ingen GPL-kode fra TAO ligger i repoet, og oppgaven lages ved import. Verten bestemmer i `tao.json` hvilke sider som får bygge inn Setika.
- **KR16:**
  - Oppdatering er av til eieren har lagt inn en nøkkel.
  - Skolens policy går foran elevens valg.
  - Det finnes ingen oppdatering under eksamen.
  - Linux-butikken er Snap Store i stedet for Flathub, fordi Flathub bygger uten nett.
- **KR12:** fasiten er løsningsforslag fra matematikk.net, fordi Udirs sensorveiledninger ikke har svar.

## Nye punkter i `docs/gjenstar.md`

E133–E135 er små UU-punkter. S21 er kommandoer benkene savner. P21 er ekte SEB. P22 er URL-filteret i plattformfila for SEB.

## Ikke verifisert

- Ekte SEB på Mac og Windows mot den utrullede webappen (P21).
- HTTPS for egen hosting. TAO i andre nettlesere enn Chromium. Udirs EPS.
- Oppdatering fra start til slutt. Installasjon av MSIX, pkg og snap. Ekte skolepolicy og konfigurasjonsprofil.
- T5 med en skjermleserbruker og T8 på en billig PC eller iPad.
