Kode: ui/src/components/common/Toasts.tsx, ui/src/state/toast.ts, ui/src/styles/layout-ux.css

# Varsel

Kort beskjed etter en handling som ikke kan ses direkte, eventuelt med mulighet for å angre. I koden heter det `toast`.

- `.toasts` ligger nederst midt over arbeidsflaten (maks 520px bred) og flytter ikke innholdet. I CAS står meldinger med handlingsknapp over inntastingsfeltet. Selve beskjeden er `.toast`: `flate`, `kontur`-kant, `radius-l` og en lukkeknapp (`.ikonknapp`). Området har `role="status"`, så skjermleseren leser opp nytt innhold. Beskjeden har en skygge, som et unntak fra «Kanter, ikke skygger», fordi den ligger over innhold.
- Teksten sier hva som skjedde, også det som fulgte med: «Slettet *A* og ett objekt som bygde på det.»
- Knappen kan også føre videre i stedet for å angre: «Innstillinger» i beskjeden om at låsen x:y styrte utsnittet (`graphics.windowLocked`) åpner innstillingene på fanen Grafikk.
- «Angre» er en `.tekstknapp.kant` (`.toast-action`), ikke en hovedknapp. En beskjed kan ha to slike knapper (`action` og `second`): webappen uten File System Access spør etter Lagre og Ctrl+S «Ble filen lagret?» med «Ja, lagret» og «Last ned på nytt» i stedet for en dialog, så arbeidet ikke stopper (E36 (5), sporets valg etter stedfortrederens føring). Til eleven svarer ja, regnes dokumentet som ulagret, og lukking av fanen advarer. Lagring fra spørsmålet før Ny/Åpne spør fortsatt i en dialog, fordi dokumentet byttes ut rett etterpå. Et tilbud om å angre trekkes tilbake når det ikke lenger gjelder (nytt dokument, annen flate eller ny endring).
- **Varighet:** en vanlig beskjed lukkes av seg selv etter 6 s pluss 60 ms per tegn, høyst 15 s (WCAG 2.2.1). En feilbeskjed (`kind: "error"`, `.error-toast`) får 8 s i stedet for 6 s. En kvittering uten knapp trekkes også når eleven bytter arbeidsområde eller forlater forhåndsvisningen. En beskjed med knapp («Angre») står til den lukkes, avløses eller trekkes (brukerens valg 2026-12-11). Tiden står stille mens pekeren eller fokus er på beskjeden. En ny beskjed avløser den forrige.
- **Feil som må tas stilling til** (`warnUser`) blir stående til de lukkes (`.toast.error-toast` med `role="alert"`). Opptil fire står under hverandre, og samme tekst vises bare én gang.
- Feilfargen er `penn` på `fysikk-flate` (`--danger` og `--danger-soft` peker på dem), aldri rød.
