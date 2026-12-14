VERDICT: BLOCKERS (V9). V1, V5, V6 og V8 ser rettet ut. V4 fantes på main, bekreftet med gap_runner: samme nuller, men med = i stedet for ≈. Ingen ny påvist regresjon i Rounded, same_value eller negative trinn. Grenen er kontrollert statisk, ikke kjørt.

Review comment:

- [P2] V9: Velg nærmeste eksakte rot innenfor søkeintervallet — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-1efe8e27-5ce5c6eb246e692d/crates/skolecas-cas/src/command/counts.rs:273-278
  [kode] Bevist, kanttilfelle, regresjon fra grenen. `NLøs(AritmetiskLedd(1, 1, (10000000n)^2) = 1, 0 <= n <= 1; n)` gir på main korrekt `n = 10^-7`. I `exact_near` ligger begge røttene ±10^-7 innenfor toleransen 10^-6. `find_map` velger den første, negative roten, og `whole_numeric` kontrollerer bare likningen, ikke søkeintervallet. Dermed kan svaret få feil fortegn. Velg nærmeste kandidat og kontroller intervallet før retur. [CLAUDE.md:41](CLAUDE.md#L41)