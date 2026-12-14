Kode: ui/src/design/components.css, ui/src/components/settings/SettingsPreferences.tsx

# Avkrysning

Flervalg og enkeltstående ja/nei-valg som brukes først når brukeren trykker Bruk eller Lagre.

- `.avkryss` er en `<label>` rundt en ekte `<input type="checkbox">` (22px, `accent-color: blekk`). Hele raden er klikkbar og minst 44px høy.
- Grupper får `<fieldset>` med `<legend>`.
- Bruk heller `.bryter` når valget virker med en gang.
- Eksempel: «Arbeidsområder i toppfeltet» i Innstillinger (2D, Regneark, 3D, …): hvert arbeidsområde er en avkrysning som tas ut av eller settes inn i fanerekken.
