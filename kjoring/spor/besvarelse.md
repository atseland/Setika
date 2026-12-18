# Spor `besvarelse` (D341/T18, D347-delen, D343-delen, Q28)

Gren: `t3/answer-preview-editor`. Ført av sporet.

## Valg (agentens, før i docs/besvarelse.md når bygget)
- Redigering i besvarelsen adresseres med oppgave-id (`source`) for det som ikke er i angreloggen
  (tekstsvar, utsnitt, vedlegg). ●/○ (angres i CAS) velger oppgaven først, så angre treffer riktig.
- Punktene radene finner leses fra radens eget svar (`output.text`, motorens tekstform) og fra
  punktobjektene raden viser; ingen ny løsning i `assignments/`. Tangent(a, f) gir (a, f(a)).
- Formler i tekstsvar lagres som `\(...\)` i teksten; `\` i vanlig tekst lagres som `\\`.
- Figuren 340×255 px i både forhåndsvisning og PDF.

## Ferdig
- Utsnittet i besvarelsen (D341): `assignments/figure_points.rs` (punktene radene finner) og
  `render/view_fit.rs` (`fitted_points`, `fitted_points_stretching`; «Vis alt» urørt). Alt figuren
  viser som ikke er graf/kurve/linje teller også (trekant, histogram fra regnearket). Tester:
  `it::answers::d341_*`, b25-testene skrevet om; gamle A3-tester fjernet (regelen er erstattet).
  `cargo nextest run -p setika-api`: 1487/1487.

## Pågår
- DTO-er og kommandoer med `source`, så UI.

## Til PL
- Utkastet a5-besvarelse-1 viser «Tekstsvar:» under en oppgave uten bokstav (Oppgave 2). Modellen
  nøkler svar på a–z; bygger ikke tekstsvar uten bokstav uten beskjed.

## Forkastet
- Eksponere motorverdien fra `cas/rows/memo.rs` (motor eier) for Løs-punktene: unødvendig, svarteksten
  kan leses av parseren.

## Neste
- DTO: `DeliveryRow.included`, vedlegg per oppgave, figur 340×255, `source` på redigeringskommandoene,
  fjern rpc `answer_view`.
