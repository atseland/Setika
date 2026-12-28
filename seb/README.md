# Ferdige SEB-filer (KR14)

To oppsett for [Safe Exam Browser](https://safeexambrowser.org). Innstillingene følger
[docs/webapp.md](../docs/webapp.md) «Safe Exam Browser» og eksamensprofilen i
[docs/eksamensmodus.md](../docs/eksamensmodus.md).

| Fil | Starter på | Til |
| --- | --- | --- |
| `setika.seb` | `https://cas.lektorseland.no/app/?profil=matematikk` | Prøver der Setika er det eneste verktøyet. Ingen andre adresser kan nås (ingen adresselinje, ingen lenker ut). |
| `setika-og-proveplattform.seb` | Prøveplattformen (`https://SKOLEN.inspera.no/`, byttes) | Prøver i Inspera eller Dugga. Setika åpnes i et eget SEB-vindu fra en lenke læreren legger i prøven. URL-filteret slipper bare inn `cas.lektorseland.no` og `*.inspera.no`; for Dugga byttes regelen til Duggas adresse. |

Før bruk (i SEB Config Tool):

- **Sett et passord for avslutning.** Filene har ingen passord-hash, fordi repoet er offentlig.
- Bytt `?profil=matematikk` til `?profil=matematikk-uten-steg` når Steg for steg skal stenges.
- I `setika-og-proveplattform.seb`: bytt `startURL` og filterreglene til skolens adresse.
- Lagre fila som «starting an exam», og regn ut kontrollkoden eksamensvakten skal se i toppfeltet:
  `sh seb/kontrollkode.sh <Config Key> [startadresse]`. Config Key står i SEB Config Tool. Koden er
  ikke Config Key selv: SEB gir siden SHA-256 av adressen pluss Config Key (seb-mac
  `configKeyForURL`, seb-win `CalculateConfigurationKeyHash`) **[kode]**, så koden hører til både
  fila og startadressen. Setika endrer ikke adressen etter start.

Fast i begge: `removeBrowserProfile` (en vanlig avslutning på Windows sletter nettleserlageret),
moderne WebView (`browserWindowWebView` 3), nedlasting og opplasting med filpanel, omlasting tillatt,
ingen utskrift, privat utklippstavle, ikke i virtuelle maskiner.

**Prøvd** [kjørt] 2026-12-19: `setika.seb` (med VM tillatt i en kopi) i SEB 3.10.3 i Windows-VM-en
startet Setika fra `cas.lektorseland.no`. Profilen, kontrollkoden og gjenopprettingen etter krasj er
prøvd i SEB for macOS 2026-12-28 med et mykere oppsett ([docs/webapp.md](../docs/webapp.md)); `setika.seb`
uendret er **ikke prøvd** på macOS. `setika-og-proveplattform.seb` er ikke prøvd (krever en Inspera- eller
Dugga-prøve, T1), heller ikke om URL-filteret slipper gjennom nedlastingen (`blob:`).

Prøveverktøyet i `windows-prove/` er bare til prøver.
