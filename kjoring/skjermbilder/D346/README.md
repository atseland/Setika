# D346: deloppgavebar og Hypotesetest i Sannsynlighet

Tatt i den ekte appen (lyst tema, 1200x750) med `UI_REVIEW_SET=sannsynlighet pnpm -C ui skjermbilder:app <mappe>`.

- `73-deloppgavebar.png`: «Deloppgaver:» med fanene a) og b) og +.
- `74-bokstavliste.png`: bokstavlista fra b) ▾, a) grå fordi den er i bruk, «Slett deloppgaven» nederst.
- `75-angre.png`: varselet «Deloppgave b) er slettet.» med «Angre».
- `76-hypotesetest.png`: binomisk test, grafen under H₀ med p-verdiens søyler fargelagt og klamme, boksen med H₀, H₁, α, p̂, p-verdi og konklusjon, og CAS-linja.
- `77-besvarelse.png`: bildet fra 76 satt inn i deloppgave b) i besvarelsen.

Avvik fra `docs/design/utkast/d346-sannsynlighet.png` (agentens valg):
- Skjemafeltene i Hypotesetest har tekstetikettene fra før («Antall suksesser», «Antall n» osv.) uten symbol foran, i den rekkefølgen testen hadde. Utkastet viser symbol pluss kort tekst.
- Søylene i testgrafen har ikke verditekst over seg når det er mange søyler (n = 25), og tallet 12 på aksen er ikke uthevet. Klammen sier hvor området starter.
- Samme høyde- og knappeavvik som i D340.
