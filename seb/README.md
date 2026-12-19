# Ferdige SEB-filer (KR14)

To oppsett for [Safe Exam Browser](https://safeexambrowser.org). Innstillingene følger
[docs/webapp.md](../docs/webapp.md) «Safe Exam Browser» og eksamensprofilen i
[docs/eksamensmodus.md](../docs/eksamensmodus.md).

| Fil | Starter på | Til |
| --- | --- | --- |
| `setika.seb` | `https://cas.lektorseland.no/app/?profil=matematikk` | Prøver der Setika er det eneste verktøyet. Ingen andre adresser kan nås (ingen adresselinje, ingen lenker ut). |
| `setika-og-proveplattform.seb` | Prøveplattformen (`https://SKOLEN.inspera.no/`, byttes) | Prøver i Inspera eller Dugga. Setika åpnes i et eget SEB-vindu fra en lenke læreren legger i prøven. URL-filteret slipper bare inn `cas.lektorseland.no` og `*.inspera.no`; for Dugga byttes regelen. |

Før bruk (i SEB Config Tool):

- **Sett et passord for avslutning.** Filene har ingen passord-hash, fordi repoet er offentlig.
- Bytt `?profil=matematikk` til `?profil=matematikk-uten-steg` når Steg for steg skal stenges.
- I `setika-og-proveplattform.seb`: bytt `startURL` og filterreglene til skolens adresse.
- Lagre fila som «starting an exam» og noter kontrollkoden toppfeltet i Setika viser under SEB (de
  første 8 tegnene av Config Key). Den endres med hver innstilling, også passordet, så eksamensvakten
  må få koden for skolens egen fil.

Fast i begge: `removeBrowserProfile` (en vanlig avslutning på Windows sletter nettleserlageret),
moderne WebView (`browserWindowWebView` 3), nedlasting og opplasting med filpanel, omlasting tillatt,
ingen utskrift, privat utklippstavle, ikke i virtuelle maskiner.

**Prøvd** [kjørt] 2026-12-19: `setika.seb` (med VM tillatt i en kopi) i SEB 3.10.3 i Windows-VM-en
startet Setika fra `cas.lektorseland.no` (skjermbilde i `kjoring/skjermbilder/KR14/`). Den utrullede
webappen hadde ennå ikke eksamensprofilen, så profilen, kontrollkoden og gjenopprettingen under SEB er
**ikke prøvd før utrulling**. `setika-og-proveplattform.seb` er ikke prøvd (krever en Inspera- eller
Dugga-prøve, T1), heller ikke om URL-filteret slipper gjennom nedlastingen (`blob:`).

Prøveverktøyet i `windows-prove/` er bare til prøver.
