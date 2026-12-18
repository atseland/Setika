# D346: deloppgavebar og Hypotesetest i Sannsynlighet

Tatt i den ekte appen (lyst tema, 1200x750) med `UI_REVIEW_SET=sannsynlighet pnpm -C ui skjermbilder:app <mappe>`.

- `73-deloppgavebar.png`: «Deloppgaver:» med fanene a) og b) og +.
- `74-bokstavliste.png`: bokstavlista fra b) ▾, a) grå fordi den er i bruk, «Slett deloppgaven» nederst.
- `75-angre.png`: varselet «Deloppgave b) er slettet.» med «Angre».
- `76-hypotesetest.png`: binomisk test, grafen under H₀ med p-verdiens søyler fargelagt og klamme, boksen med H₀, H₁, α, p̂, p-verdi og konklusjon, og CAS-linja.
- `77-besvarelse.png`: bildet fra 76 satt inn i deloppgave b) i besvarelsen.

Avvik fra `docs/design/utkast/d346-sannsynlighet.png` (agentens valg):
- Skjemafeltene har symbol pluss kort tekst som i utkastet og Fordelinger, i rekkefølgen p₀, n, x, α (S3). Testnavnene er kortet så hele navnet står i velgeren, og fullt navn står også i verktøytipset (S4).
- Søylene i testgrafen har ikke verditekst når teksten ikke får plass (n = 25), etter samme regel som Fordelinger (S2). Tallet 12 på aksen er ikke uthevet; klammen sier hvor området starter.
- Samme høyde- og knappeavvik som i D340.
