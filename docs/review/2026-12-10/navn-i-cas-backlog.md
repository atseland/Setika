# Backlog: navnene fra grafikken i CAS-radene (2026-12-10)

Grenen `worktree-agent-a97a0d29e68176d83` er flettet etter to rettingsrunder og to Codex-runder.
Brukerens krav: et objekt som har navn i grafikken, har det samme navnet i CAS-raden. Oppdatert 2026-12-12 (E30).

| Kode | Status | Test |
|---|---|---|
| F5 | Visning og sletting bruker samme eierskap fra `Groups::of`. | `cas_consistency.rs` sletter hver av to like rader og sjekker ID-ene til begge gjenværende punkter. |
| F1b | Navngitte skjæringspunkter får oppdatert svar ved panorering. Den generelle løsningen for Nullpunkt(sin) er uavhengig av utsnittet. | `cas_consistency.rs` og `cas_names.rs` sjekker lagring og Markdown. |
| F3 | Målefunksjoner registreres under symbolsk utvidelse og hindrer falsk eksakt løsning. | `cas_consistency.rs` tester skjæring med en sirkel med målt sentrum. |

Agentens valg (V1/V2 er senere avgjort av brukeren 2026-12-10, se `docs/ARCHITECTURE.md`; de to første
punktene under gjelder ikke lenger):
- ~~Navnet i raden følger navnelappen.~~ Navnet står alltid i raden.
- ~~Punkter fra løsninger av en likning står alltid med ≈.~~ De står eksakt når motoren gir en
  strukturert eksakt løsning (`cas_points.rs`), ellers med ≈.
- `follows_text` gjenkjenner kommandoomskrivinger via registeret. Kjente: `Skjæring` til
  `GrafSkjæring`, og løsningsnummer eller søkevindu til slutt. En ukjent omskriving gir i verste
  fall et punkt uten navn i raden, ikke feil navn.
