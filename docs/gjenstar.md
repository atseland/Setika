# Gjenstår: alt vi må gjøre eller ta stilling til

Én liste over åpne punkter, laget 2026-12-09 etter bestilling fra brukeren. Kildefilene beholdes og er
sannhet for detaljene; denne filen peker dit og kopierer ikke lange notater.

## Slik holdes lista ved like
- Et punkt fjernes når det er **bygget og sjekket i koden**, i samme commit som bygger det. Flytt det til
  «Lukket ved rydding» nederst med commit eller filbevis, og fjern det neste gang lista ryddes.
- Nytt åpent punkt, ny feil eller nytt valg som venter på brukeren: legg det inn her i samme commit som
  det oppstår, med lenke til kilden.
- Oppdater kilden også (backlog-filen punktet kommer fra), men ikke kopier teksten hit.
- Kodene her (B1, V1, E1, S1, P1 …) gjelder bare denne filen. Kildens egen kode står i kolonnen «Kilde»
  (F4, A9, V5 …), fordi kildene bruker samme bokstaver om andre ting (V1–V6 i `en-flate.md` er historiske).
- Merking: **[kode]** = sjekket i koden 2026-12-09 (fil og linje oppgitt der det går). **[docs]** = står i
  et dokument, ikke sjekket i koden. **[forslag]** = agentens forslag, ikke vedtatt av brukeren.
- Kun brukerens valg er «bestemt». Alt agentene har valgt eller foreslått, står som forslag eller under
  «Må tas stilling til».

## Bestemt av brukeren, ikke bygget (B)

| Kode | Punkt | Kilde | Status |
|---|---|---|---|
| B1 | Vindusbytte med halvferdig tekst. Gjenstår på Linux (WebKitGTK). | F3 i [lærerinnspill](review/2026-12-08/laererinnspill-backlog.md) | [kode] Sjekket på macOS og i [Windows 11](windows-test.md) uten WebDriver-økt. |
| B5 | Prøv filvelger, skalering og grensesnitt på en fysisk Windows-PC. | [Windows-test](windows-test.md), H4 og Q8 i [TESTING.md](TESTING.md) | [kode] Windows 11-VM på hermes har kjørt WebView2, Python, systemets åpne-dialog og stor tekst. Windows-skjermskalering på fysisk maskin gjenstår. |
| B18 | Tierpotens skrives som 10^n, med støtte for e-notasjon (brukerens valg 2026-12-13). Gjenstår: numerisk CAS-modus skriver svar under 10^-7 som lange desimaltall (`1e-20` gir `≈ 0.00000000000000000001`); eksakt modus viser `≈ 1·10^-20`. Kjent begrensning ved fletting (orkestratorens valg etter to rettingsrunder): omskrivingen av eldre filer kontrolleres mot mains lesing uten dokumentets egne navn. Et listeledd i sannsynlighetspanelet der begge lesingene feiler uten navnene (variabel `tco = 2`, leddet `tcosin.4+sin.5e-3`), kan derfor få endret betydning uten feilkode. [forslag] Sammenlign med konstruksjonens navnekontekst, eller avvis når begge feiler. | L3-C-3 i [beta runde 1](review/2026-12-13/beta/runde1/funn.md) | [kode] E-notasjon i inndata og omskriving av filer før format 3.4 er bygget (`lexer/literals.rs`, `skolecas-api/src/legacy_exponents.rs`, [inntasting.md](inntasting.md)). Det små svaret lages i `decimal_expr` (`skolecas-cas/src/numeric.rs`), som skriver standardform fra 10^15 (R-CAS). Prøvd 2026-12-13: samme `standard_form` under 10^-7 brøt mellomregninger, fordi `decimal_expr` også lager tall inni uttrykk (`x Integral(sin(x^2); x, 0, 1)` ga `3.102683017*10^11*x*10^-12`, test `g5_decimals`). [forslag] Skriv tierpotensen først når hele svaret vises, ikke i `decimal_expr`. |

## Må tas stilling til (V)

V1–V3 er fra webappen (W1 fase 1, [webapp.md](webapp.md)).

| Kode | Punkt | Kilde | Status |
|---|---|---|---|
| V1 | Webappen husker ingenting etter omlasting: dokumentet, appvalg, perspektiver, verktøybibliotek og sikkerhetskopi. | «Virker ikke» i [webapp.md](webapp.md) | [kode] Ingen datamappe i `skolecas-web`. [forslag] Appvalg og sikkerhetskopi i nettleserens lager (IndexedDB). |
| V2 | Lagring i webappen er en ny nedlasting hver gang, og navnet brukeren velger, når ikke appen (tittelen blir «Uten navn»). | «Virker ikke» i [webapp.md](webapp.md) | [kode] `Chooser::save_path` i `skolecas-web/src/engine.rs`. [forslag] File System Access i Chromium, med nedlasting som reserve. |
| V3 | Hosting og domene for webappen. Hosten må sende COOP, COEP og CSP som `ui/scripts/serve-web.mjs`. | W1-oppdraget | Ikke startet (utenfor fase 1). |

## Kjente feil elever eller lærere kan treffe (E)

Alle er ikke rettet. Størrelse S/M fra kilden. «Ikke gjenskapt» betyr lest i koden eller beskrevet, ikke sett i appen.

| Kode | Feil | Kilde | Status |
|---|---|---|---|
| E10 | Store dokumenter. | [Ytelse](ytelse.md) | Ny CAS-rad i stor fil tok sist 270 ms i median. Grafikksvar kontrolleres bare for etterspurte rader. Gjenstår å redusere gjennomganger i `sync_where` ved endringer over mange viste rader og arbeidet med øyeblikksbilder under drag. K3 (egen stiltabell) er et forslag som endrer kontrakten. |
| E20a | Smale topper, øvrige irrasjonale grenser og røtter uten fortegnsskifte i generelle uttrykk. | [Begrensninger](../crates/skolecas-cas/LIMITATIONS.md) | Tester dekker tredjegradsgrense, skalert dobbeltrot og smal topp ved begge endepunkter. Ukjente topper og røtter mellom prøvepunkter kan fortsatt overses. 2ef62f35 skrev i LIMITATIONS.md at kjente punkter over 100 ganger høyere enn naboene prøves ned til avstand 10⁻²⁰. [kode] Grensene ble ikke funnet i `skolecas-cas` 2026-12-13, så setningen er tatt ut til den er bygget og testet. |
| E20b | Faktorer med mange kandidater og høy grad. | [Begrensninger](../crates/skolecas-cas/LIMITATIONS.md) | Eksakt differanse av kvadrater dekker flere tilfeller. Variabelskifte gir også faktorer av grad 9 i et polynom av grad 18. Generelt søk er fortsatt begrenset. |
| E21 | Punkt på en funksjonsgraf (`PunktPå(f, 1)`, verktøyene «Punkt på objekt» og «Punkt» på grafen) og tangentverktøy på en graf mangler. Den skrevne `Tangent((1,1), f)` virker. Omvei: glider `a` og `P=(a, f(a))`. | L3-C-4 i [beta runde 1](review/2026-12-13/beta/runde1/funn.md) | [kode] Ikke bygget i R-GEO (forslag fra agenten, ikke brukerens valg): en graf er `GeoValue::Function` uten data, så `curves::point_at` og `compute::project` (dra) har ingenting å regne på. Det trengs: `Function` (og grafer av `Equation`) inn i `ObjectKind::is_path` (`definition.rs`), `x` som parameter i `points::on_object`/`on_object_kind`, projeksjon ved dra (`construction/drag.rs`, `compute::project`) og ved klikk (`tools/resolve.rs`), treff på grafen i `hit.rs`, sted/bevegelse (`locus.rs`, `motion.rs`), og `Tangents` i `tools/slots.rs` og `tools/build.rs` med `Tangent`-definisjonen for grafer. Det er flere lag og kontrakter, ikke en liten endring. |
| E22 | Små funn fra R-GEO som ikke er rettet: smal topp og tett sinus (periode ≈ 2 piksler) tegnes flatt, L3-G-3 (`sample.rs`); to sirkler med avstand 10⁻⁹ over radiussummen får tangeringspunkt, L3-G-5 (`geom.rs`, toleranse); navnene `e` og `ln` gir «likning må inneholde x eller y» i stedet for «reservert navn», L3-C-5 (`expression.rs`); 3D-definisjoner viser `Sphere`/`Volume`/`Plane` slik de ble skrevet, L3-C-7; en kryssende mangekant med CAS-funksjon i et hjørne (`f(x) := 2*x`, `Areal(Mangekant((0,0),(f(2),3),(0,3),(1,0)))`) får fortsatt areal, fordi `CornerEnv` i `cas_rows.rs` ikke slår opp funksjonskall (GPT-kontroll av R-GEO, fantes på main). | L3-G-3, L3-G-5, L3-C-5, L3-C-7 i [beta runde 1](review/2026-12-13/beta/runde1/funn.md) | [kode] Ikke rettet i R-GEO: de lå ikke i filene som ble endret, og G-3 og G-5 er avveininger (kryssvurderingen godtok dem som mindre). |
| E24 | Kjente kanttilfeller etter R-STAT (flettet etter to rettingsrunder, orkestratorens valg): `AntallHvis` rundt 2⁵³ kan telle ulikt i sortert og vanlig telling (toleransen hopper ved terskelen, `statistics.rs`); et område skrevet som `C1:C9999` oppfører seg som `C:C` ved innsetting av rader (`scan.rs`, `Shift::range`); klassebredder rundt 10¹⁵ som er eksakt ulike, kan regnes som like (`stats.rs`, `grouped_heights`). Også utelatt: binomisk test som valg (L4-C-7), `Histogram(rådata, grenser)`, feil for `Binomisk(10,0.3,3,4)` og ikke-heltall k. | GPT-kontroll av R-STAT 2026-12-13, L4-C-4/-5/-7 i [beta runde 1](review/2026-12-13/beta/runde1/funn.md) | [kode] Ingen av kanttilfellene treffes med vanlige tall i skolen. |
| E25 | Lange avhengighetskjeder (`a1 = a0 + 1`, `a2 = a1 + 1` …) gjør åpning og hvert øyeblikksbilde kvadratisk: 6000 i kjede åpnes på 16,7 s (debug), mot 1,8 s for 6000 uavhengige objekter, og åpningen kan ikke avbrytes. Mulig del av E10. | L5-C-4 i [beta runde 1](review/2026-12-13/beta/runde1/L5-claude.md) | [kode] Ikke rettet i R-FIL (agentens valg, ikke brukerens): årsaken ligger i `objects`/`ui_snapshot`, ikke i fillagringen, og krever profilering før en rettelse. Treffes bare av filer med tusenvis av objekter i kjede. |
| E26 | Restpunkter etter R-FIL (agentens avgrensning, ikke brukerens valg): (1) Ligger det flere sikkerhetskopier etter krasj, tilbys bare den eldste lesbare per oppstart; de andre blir liggende og tilbys ved neste oppstart. (2) Filsystemer uten fillåsing (enkelte nettverksstasjoner): en kopi overtas bare når prosessen med PID-en i navnet bevislig ikke kjører (rustix på macOS/Linux, windows-sys på Windows); kan verken lås eller PID avgjøre det, overtas og slettes ingenting, og kopien blir liggende. En økt på en annen maskin mot samme mappe kan da ikke avgjøres, så kopien tilbys ikke. En låsfil uten kopi rører andre økter først når den er over ett minutt gammel (lukker vinduet mellom opprettelse og låsing). Filer som ikke har det genererte navnet (`autosave-<tid>-<pid>-<teller>`), og alt som ikke er en vanlig fil, røres aldri; unntaket er den gamle `autosave.skcas`. (3) Mellom sjekken av filen på disk og selve skrivingen er det et lite vindu (TOCTOU) der en synkronisering kan lande. (4) Sjekken «endret på disk» og de nye sikkerhetskopiene er ikke prøvd mot OneDrive eller på Windows; Windows 11-VM-en på hermes krever at grenen er pushet. (5) Kjente kanttilfeller etter GPT-kontrollen (flettet med dem, orkestratorens valg; grenen er tryggere enn main, der to vinduer slettet hverandres kopi i vanlig bruk): PID-reserven uten fillåsing sjekker bare lokale prosesser, så to maskiner mot samme datamappe uten låsing kan overta hverandres kopi; en midlertidig låsefeil regnes som manglende låsstøtte; pauses oppretteren over 60 s mellom `create_new` og `try_lock`, kan låsfilen bli slettet under den; en hengende symbolsk lenke som låsfil regnes som fravær av lås (`recovery.rs`). | L5-G-1, L5-C-1/G-2 i [beta runde 1](review/2026-12-13/beta/runde1/funn.md) | [kode] Dokumentert i `docs/ARCHITECTURE.md` (sikkerhetskopi per økt, innholdsavtrykk). Windows/OneDrive: ikke verifisert. |
| E33 | Rester etter R-CAS: `Løs(cos(x)/(1 + sin(x)) = 0)` og andre familier med unntak uten intervall sier «svært mange løsninger» (med intervall løses de); `Løs(abs(x - 3) + abs(x + 1) = 4)` avvises fordi løsningen er et helt intervall (ulikheten løses); en sum i en definisjon, en radreferanse eller et likningssystem gir fortsatt negativt antall ledd (`S(n) := Sum(2k; k, 1, n)`, `Løs(S(n) = 110)` gir `n = -11 ∨ n = 10`; [forslag] geometrilaget må sende definisjonen slik den er skrevet til `eval_command_written`); `Bytt` kan vise samme rot to ganger (`x = -2 ∨ x = -2`); i gradmodus står `asin(sin(40))` uforenklet uten gradtegn; en tilnærming nær 10^15 (`Numerisk(9999999999.7)`) kan vises som heltall. Ikke rettet: L2-C-8 (`Arg` i grader), L2-C-9, L2-C-10, L2-C-11 og `e^(iπ) = -1`. [forslag] G-2/G-3 kunne fått sifrene tilbake med π-reduksjon og `log1p` i stedet for melding. | R-CAS i [beta runde 1](review/2026-12-13/beta/runde1/funn.md), [Begrensninger](../crates/skolecas-cas/LIMITATIONS.md) | [kode] Gjenskapt med `gap_runner` 2026-12-13. Ingen av dem gir et galt svar som vises som riktig, unntatt summen bak en definisjon, en referanse eller i et system (negativ rot). |
| E34 | Rester etter R2-GEO (agentens avgrensning, ikke brukerens valg): (1) arealet av en kryssende mangekant blir `?` uten forklaring i 2D, L3-C-6 (`compute/measure.rs` gir `None`; objektet har ikke noe felt for en feilkode, så det trengs en DTO-endring og visning); (2) vinkelverktøyet tar bare tre punkter (`tools/slots.rs`), mens skrevet `Vinkel(linje, linje)` virker etter L3-C-7; verktøyet trenger en ny definisjon i dokumentformatet og en vinkelbue mellom linjer; (3) eksakt r² i skjæring med graf gjelder sirkler med skrevet radius (navn som `r` og `Avstand(A, B)` settes inn), sentrum og punkt, og kjeglesnitt skrevet som likning; andre sirkler og kjeglesnitt (tre punkter, brennpunkter, verktøy) bruker flyttallskoeffisientene; (4) i CAS blir `Skjæring(f, g)` uten skjæringspunkter (`x^2` og `x^2 + 1`) stående uregnet uten melding (fantes på main). (5) L3-C-1 er rettet bare for hele kvarte omdreininger (`geom::sin_cos`); to ganger 45° eller tre ganger 60° gir fortsatt flyttallsstøy (`10^-16`) i punkter og linjelikninger. (6) Like grafer og `geo.graphsOverlap` etter runde 2 (flettet med kjent begrensning, orkestratorens valg 2026-12-14): to stykkevise grafer som bare møtes i ett punkt (`f(x) := x, x <= 0` og `g(x) := x, x >= 0`) gir `geo.graphsOverlap` i stedet for (0, 0), fordi «null overalt» meldes før vilkårene filtreres (`graph.rs` `overlap`, regresjon fra grenen); `defined_everywhere(0^x)` svarer ja (konstant grunntall med variabel eksponent sjekkes ikke, `skolecas-cas/src/lib.rs`, regresjon fra grenen); vilkår i en funksjon som settes inn (`f(x) := h(x)` der `h` har vilkår) forsvinner i `symbolic::expand`, så `geo.sameGraphs` kan gis for ulike definisjonsmengder (fantes på main); like grafer på et avgrenset intervall (`f(x) := x` og `g(x) := x, 0 <= x <= 1`) gir tomt svar uten `geo.graphsOverlap` (fantes på main). | L3-C-6, L3-C-7 i [beta runde 2](review/2026-12-13/beta/runde2/funn.md) | [kode] (1), (2) og (5) er lest i koden, (4) er kjørt med `gap_runner`. (3) er lest i `graph.rs` (`radius_squared`, `written_equation`); sirkel gjennom tre punkter med radius 1.1 ga riktig berøringspunkt i en prøve, så det er uvisst om noe elev treffer det. (6) er fra GPT-kontrollen etter runde 2 ([R2-GEO-kontroll2-gpt.md](review/2026-12-13/beta/runde2/R2-GEO-kontroll2-gpt.md)), lest i koden, ikke kjørt. |

## Senere (S)

| Kode | Punkt | Kilde | Hvem sa det |
|---|---|---|---|
| S1 | Prøv lineær matematikk og «Kopier som tekst» med fysisk leselist før lansering. Bryteren og kopieringen er testet i `cas-rows.test.mjs`. | F20a | brukerens valg |
| S2 | macOS App Store (sandkasse, sertifikater). | F23b | brukerens valg, senere release |
| S11 | Solid 2 i utviklingsmodus. | [fase2.md](review/2026-12-11/solid2-grunnlag/fase2.md) | Objektmerking filtreres fra siste verdi i skriveren. Regnearket deler abonnementer per rad. Utviklingsbygget med 8 480 celler ga ingen feil eller `HUGE_FAN_OUT`. `STRICT_READ_UNTRACKED` gjenstår for bevisst usporede lesinger. |

## Uprøvd (P)

Gjenstående kontroller og målinger.

| Kode | Punkt | Kilde | Status |
|---|---|---|---|
| P1 | VoiceOver (WKWebView), NVDA og JAWS er ikke prøvd. Sjekklisten i `universell-utforming.md` («Sjekkliste for VoiceOver») har ingen avkrysning. Navnet på en rad og hva VoiceOver leser først må sjekkes. | [universell-utforming.md](universell-utforming.md), [python-ui-forslag.md](python-ui-forslag.md) | [kode] Alle punktene er `[ ]`. |
| P4 | Webappen: Firefox og Safari, ny motor etter en ekte panic (omstarten er prøvd med en simulert `crashed`), Python-kode som var på vei da motoren stoppet (svarutkast flyttes og er prøvd; Python-koden er ikke fulgt opp; er kopien eldre enn siste fanebytte, kan et utkast erstatte et svar i feil oppgave, se `webapp.md`, kjent begrensning etter to GPT-runder, orkestratorens valg), import av CSV, egne verktøy og Python-filer, GIF- og verktøyeksport, PDF-en nettleserens utskriftsdialog lager, og lastetid for 12 MB wasm over nett. | «Virker ikke» og «Målinger» i [webapp.md](webapp.md) | Bare Chromium lokalt er kjørt (`smoke:web`, `e2e:web`). |
| P3 | Bildebudsjett ved tung tegning og gliderslipp. | [Ytelse](ytelse.md) | Første tegning 35 ms i median. Siste slipp i scenario g 161 ms i median med parallelle midtpunkter. Minne for 100 angresteg med 9 000 endrede celler gikk fra 143 til 104 MiB. |


## Utsatt til SEB er på plass

**P2 og eksamensdelen av B9.** Brukerens beslutning 2026-12-12 gjelder både vindushåndtering og PDF-eksport i eksamensmodus. Når SEB er på plass, gjenstår testing i appen på hver plattform. Simulert eksport og avbrudd er testet i `tests/delivery.rs`. Se [eksamensmodus.md](eksamensmodus.md).

## Lukket ved rydding (2026-12-12) + tidligere rettelser

Bygget og sjekket. Fjernes neste gang lista ryddes. (Punktene fra ryddingen 2026-12-09 er fjernet; de står i git-historikken.)

| Punkt | Bevis |
|---|---|
| B9 | Første PDF-utskrift kontrollert i to nye Mac-økter med og uten forhåndsvisning. Begge brukte ett utskriftsforsøk. Automatisk nytt forsøk er beholdt. Se [besvarelse](besvarelse.md). |
| E19 | Brukeren bekreftet at det ikke finnes eldre dokumenter. Ingen omnummerering av rader ved åpning. |
| S15 | Vurdert. Beholder ES2022 og eksisterende mengdeoperasjoner. Se [F5](review/2026-12-11/lint-kartlegging.md). |
| E23 | Forhåndskompilering bekreftet på Windows i [2ef62f35](windows-test.md). Alle 25 Python-sjekker og 37 app-tester besto. |
| E13 | Import beholder objektene og fyller bare ledige rader. `legacy_objects_do_not_overflow_the_saved_row_limit` tester ny lagring og gjenåpning. |
| S8 | Avtalt testregime finnes i [TESTING.md](TESTING.md), med Vitest, fasit og flyttede tester. 18 enhetstester besto. |
| S9 | Brukeren forkastet egen konvertering til matematikkpunktskrift. |
| S12 | `content.ts` venter på lagret kamera. Motoren avslutter stegvisning før oppgavebytte. Testet med `leaving_a_task_ends_its_step_preview` og `ytelse-ui.mjs`. |
| S13 | Lint i UI og Rust er aktivert. Også `src-tauri/build.rs` har nå unwrap- og expect-lint. Se [lintkartlegging](review/2026-12-11/lint-kartlegging.md). |
| S14 | `record.rs` komprimerer plassnumre ved import. `a_huge_order_keeps_ids_inside_the_surface_range` dekker duplikater nær 2⁵³ og neste nye objekt. |
| P11 | [Målt i Chromium](ytelse.md) 2026-12-12. Ett `ui_snapshot` og ett `a11y_view` ved oppstart og bytte til CAS-fil. |
| P12 | [Udirs liste for EPS](besvarelse.md) er kontrollert. PDF er tillatt. |
| S3 | Avbryt etter ett sekund i skrivebordsappens CAS. Regnemotoren sjekker avbrudd når den teller arbeid. Se `budget.rs` og `selftest/run.ts`. |
| S4 | Brukeren forkastet flytende paneler. |
| S5 | Numeriske, isolerte treff for kurve mot kurve eller flate i 3D. Se `isolated_curve_hits` i `space.rs`. |
| S6 | Kommandoer, komplekse punkter og grafikk som PDF. Se `vectors.rs`, `cas_matrix_series.rs`, `paths.rs`, `viewstate.ts` og `export.rs`. Flytende paneler er forkastet av brukeren (S4, 2026-12-12). |
| S7 | Pandas er med i den lokale Python-pakken. Se `python-packages.test.mjs` og `selftest/run.ts`. |
| P5 | Ekte Tauri-app prøvd på Mac og i Windows 11-VM, både med og uten WebDriver-økt. Se [Windows-test](windows-test.md) og P4. Fysisk PC følges i B5. |
| P8 | Escape lukker «Om SkoleCAS» i Windows 11 både fra WebDriver og via systemets tastatur. Se `Dialog.tsx` og `smoke.test.mjs`. |
| P4 | Alle fem flytene prøvd direkte i Mac-appen 2026-12-12. [Observasjoner](review/2026-12-09/en-flate-backlog.md) og `gjennomgang.test.mjs`. |
| E22 | Tastatur for gliderfelt, tekst og fyll mot høyre i `a11y.test.mjs` og `sheet.test.mjs`. Bildebeskrivelser i `export.rs` og `animate/job.rs`. Samme 40 feilkoder for egne verktøy og animasjon på alle tre språk. |
| P7 | `cas-rows.test.mjs` sjekker at siste svar er synlig, kan rulles opp og går klar av parameterhjelpen etter rulling. |
| E20c | Brukerens valg O1 og O2. Matrise ganger punkt eller vektor følger endringer i 2D og 3D. `Element(A; rad,kolonne)` teller fra 1. Testet i `cas_matrix_series.rs` og `cas.test.mjs`. O3 følger også polygoner, linjer, linjestykker og kjeglesnitt i 2D. Se `values.rs` og `matrix_figures_in_cas`. |
| B16 | [Gjennomgang](review/2026-12-08/tester/README.md). Styrket tester og erstattet faste pauser. Flyttet 60 Python-eksempler og matematiske kontroller i grafikk og 3D til lavere testlag. Agentens begrunnelse for å beholde tester av brukerhandlinger står i gjennomgangen. |
| B12 | `pnpm -C ui python:core` kjører 67 tester uten UI. Lagt til i `.githooks/pre-push` etter brukerens valg. |
| B15 | MathLive i CAS er bygget og testet i `mattefelt.test.mjs`, `cas.test.mjs` og Mac-appen (`smoke.test.mjs`). Brukerens valg er bevart i [arkitekturen](ARCHITECTURE.md#latex-inngangen-cas-feltet-i-mathlive-b15). |
| E20d | Alle åtte eksempler gir eksakte antideriverte. `numeric_leftovers.rs` sammenligner den numeriske deriverte med integranden. |
| E20e | `Rekke(r^k; k,0,∞)` gir symbolsk sum med konvergensvilkår i `cas_matrix_series.rs` og `cas.test.mjs`. |
| B17 | «Forkast utkast» gjenoppretter godkjente punkter etter avvisning. Oppgavebytte er testet i `regresjon.test.mjs`. |
| B2 | Brukerens valg B2a og B2b: aksenavn kan redigeres i 3D og under eksamen. At de lagres og kan angres, er agentens utforming. Testet i `space.test.mjs` og `session/tests/settings.rs`. |
| B13 | Brukerens valg. `smoke.mjs` krever elleve beståtte elevflyter i hver av Chromium og WebKit før push. |
| V1 | Brukerens valg. Forklaringer, ukjent Q, formel, rullemerke, fokus og forslag er sjekket i `CasRow`, `Clip`, `SettingsProperties`, `cas_tool_rows.rs` og `ytelse.test.mjs`. Merknaden om definisjoner utgår. |
| V2 | Brukerens valg. Radmerking, feil ved senere definisjon, innsetting ved markøren og dialogene beholdes. Punkt får form og farge. `cas_tool_rows.rs` tester `LinjestykkeMedLengde(A, 3)` fra verktøy og tastatur. |
| V3 | Brukeren sa ja til agentens anbefaling «gjennomgå og godkjenn» (V3a, samlet svar 2026-12-12). Agenten kontrollerte mot koden og slettet og slo sammen tester. Brukeren har ikke godkjent hver sletting. Se B16. |
| V4 | Brukerens valg. Vitest, lagret SymPy-fasit, fem samtidige testfiler, testvalg fra stier og to nettlesere. Se `TESTING.md`. Ingen samling av alle testbinærer uten målt gevinst. |
| V6 | Brukerens valg. Fra regneark og markerte punkter til regresjon. Direkte minste kvadrater er valgfritt. Testet i `regresjon.test.mjs`, `sheet.test.mjs` og `regression_view.rs`. |
| V7 | Brukerens valg. `Skjæring(kurve, plan)` søker numerisk i parameterintervallet, ellers i [−10, 10]. Se `space_rows.rs` og `space.rs`. |
| V8 | Brukerens valg. Desimalregelen i kalkulatoren med eksakt verdi for videre regning. Se `calculator.rs`. |
| V9 | Brukerens valg. Eksakt buelengde ved fullstendig kvadrat og utelatelse av terrassepunkter er dekket i `arc_length.rs` og `extreme_points.rs`. |
| V11 | Brukerens valg. Dokumentvalg angres i rekkefølge med objektendringer. Standardvalg holdes utenfor. Se `document_choices_follow_edits_in_history`. |
| V13 | Brukerens valg. Om viser lisensopplysninger for pakkene i Mac- og Windows-byggene. Oppdater listen med `python3 ui/scripts/licenses.py` etter endringer i avhengigheter. |
| V17 | Brukerens valg. Bruker knappene fra designsystemet og samme varsel i app og forhåndsvisning. Gjenbrukte regler fra Utforsk ligger i `input-menu.css`. |
| V18 | Brukerens valg. Semikolon, parametre og symbolske grenser. Se `semicolon.rs` og `piecewise_commands.rs`. |
| V5: Senere valg av parameterverdi | Brukeren regner dette som løst med `Bytt(f; a=2)`. Automatisk visning ved endring av en annen rad er ikke bygget. |
| E9: Redigering til eget verktøy | [kode] `eval_custom_at` setter utdata på radens plass. M14 i `en_flate_review.rs` tester flere resultater, referanser og Angre. Egne verktøy er fortsatt av i grensesnittet. |
| E24: Stopp under pakkeinnlasting | [kode] Python-workeren kobler av avbruddssignalet utenfor elevkoden. `python-packages.test.mjs` bremser scipy, stopper en løkke og sjekker nye importer. Et tidlig avbrudd i modulklargjøringen ble gjenskapt i Chromium etter at Windows-kjøring 49014497891 feilet på Stopp. `skolepy.py` håndterer også dette avbruddet. Se `python-core.test.mjs`. Windows-loggen viste ikke hvor avbruddet oppsto. |
| E28: Mellomrom i produkter | [kode] Redigerbar LaTeX bevarer skillet i `a b` før navnet `ab` finnes. Testet i `latex_input.rs` og `to-flater.test.mjs`. |
| E29: Samtidige handlinger | [kode] F2, F3, F6, F11 og F12 er dekket med forsinkede svar og hentefeil i `to-flater.test.mjs`. Se [to-flater-backlog.md](review/2026-12-10/to-flater-backlog.md). |
| E2: Rettet graf | [kode] Direkte retting fra `a*x` til `2*x` viser grafen automatisk. En bevisst skjult graf forblir skjult. Begge virket allerede. Se `cas_consistency.rs`. V5 er avklart med Bytt. |
| E7: Glidernavn gjennom flere ledd | [kode] `with_parameters` lar g og h arve glidernavnet i visningen. `cas_consistency.rs` sjekker også tallverdien av h(2) etter flytting. |
| E12: Tolkning og utkast | [kode] `cas_consistency.rs` tester punktalias og parenteser rundt ==. `cas.test.mjs` holder igjen svaret fra «Sjekk i stedet» mens eleven skriver. |
| E14: Måling ved navnekollisjon | [kode] `measured_from` henter figurens parameter. Testet i `cas_consistency.rs` og `exact_measure.rs`. |
| E15: Funksjon definert under | [kode] Virket allerede. `cas_consistency.rs` tester f(2) over og under definisjonen, også etter redigering. |
| E16: Vis skjult funksjon igjen | [kode] `set_shown` beholder koblingen til funksjonen når en annen graf bruker den. Testet i `cas_consistency.rs` og i Mac-appen med `gjennomgang.test.mjs`. |
| E17: Sirkelreferanser | [kode] `cas_consistency.rs` tester at # kopierer likningen og at Løs med $ følger endringer i sirkelen. |
| E30: Skjæringspunkter | [kode] `Groups::of` fordeler punkter likt ved visning og sletting. `cas_points` registrerer numeriske målinger. `cas_consistency.rs` og `cas_names.rs` sjekker også lagring og Markdown etter panorering. |
| B3 Faktorisering | Brukerens valg. `Faktoriser` deler andregradsfaktorer med reelle røtter, `CFaktoriser` tar også komplekse. Testet i `cas_consistency.rs`. |
| B4 Numerisk reserve | Brukerens valg. `Løs` merker numeriske svar med ≈ og forklaring. Eksakt verdi følger videre ved avrundet visning. Testet i `cas_consistency.rs` og `calculator.rs`. |
| B7 Delt integral | [kode] `symbolic/piecewise.rs` skjøter primitive funksjoner med én konstant per sammenhengende intervall. Sprang gir forklaring. |
| V8 Lokale ekstremalpunkter | Brukerens valg. Ender utelates lokalt. `Maks` og `Min` sammenligner oppnådde verdier og grenser for avgrensede intervaller. Testet i `extreme_points.rs` og `piecewise_graph.rs`. |
| E20 Numeriske eksempler | [kode] Testet 59, 60, 61 og 100 perioder med og uten lineært ledd, avvisning ved for mange topper og røtter ved en åpen kant og en pol i `numeric_leftovers.rs`. Tidligere rettelser dekker flate spisser, avrunding i If, ceil og floor og vinkler i CAS. |
| E1: Eulers tall | [kode] `latex.rs` bruker `\mathrm{e}` for konstanten og `exp`. Testet i `table.rs` og `school.rs`. |
| E3: Klikkbart forslag ved desimalkomma | [kode] `InputError.tsx` retter tallet i CAS og Kalkulator og regner på nytt. Testet i `numbers.test.mjs` og Mac-appen. |
| E4: Gradmodus ved eksakt måling | [kode] `measured_from` i `cas_rows.rs` gjør innsatte koordinater om til radianer. I `school.rs` gir avstanden fra `(cos(60), 0)` til origo 1/2. |
| E5: Konstant derivert | [kode] `cas_rows.rs` tilbyr øyet i 2D. Mac-testen i `gjennomgang.test.mjs` viser grafen til `Deriver(2x + 3)`. |
| E8: Elevens strekvalg | [kode] `a11y.ts` beholder streken fra tegningen. `solidLine` skiller heltrukken fra automatisk. `a11y.test.mjs` sjekker prikket og heltrukken graf. |
| E18: Likningssett fra Markdown | [kode] `skolecas-doc/src/export.rs` gir ett sett med klammer. `school.rs` limer resultatet tilbake i CAS. |
| P9: Mønstre i 2D | [kode] A5 i `gjennomgang.test.mjs` og skjermbilder fra Mac-appen viser at B skifter fra firkant til prikk uten ny innlasting. |
| P10: Fokus ved Home | [kode] `ProtocolPanel.tsx` beholder tabellradene ved oppdatering. `cas-tools.test.mjs` kontrollerer fokus etter Home og End. |
| V14: Versjonsnumre | [kode] `app_versions_match_workspace` i `tests/contract/main.rs` sammenligner Tauri og UI med Cargo-versjonen. |
| V10: «Punkter» | Brukerens valg O3. [kode] `cas.newPoints` i de tre språkkatalogene, `cas_tool_rows.rs` og `besvarelse-pdf.test.mjs`. |
| B14: Felles verktøyhode i 2D og 3D | [kode] `e6c67fff`, visuelt kontrollert i Mac-appen på UI-grenen. `cas.test.mjs` bruker det nye hodet ved sirkelkonstruksjon. |
| E6: Opplesing av ≈ og ∨ | [kode] `speech.rs` og `approximate_answers_are_spoken` i `school.rs` dekker enkeltstående svar og alternativer på nb, nn og en. |
| E11: Angremelding og strekmerke | [kode] `layout-ux.css` og A3 i `gjennomgang.test.mjs` holder sendeknappen fri. «Alle verktøy» står øverst. `PatternBadge.tsx` beholder strektykkelsen. F5 lot seg ikke gjenskape i 3D med `z = 5` eller `z = x^2 + y^2`. |
| E21: Python og varig lagring | [kode] `sandbox.ts` sperrer også `navigator.storageBuckets`. Kontrollert i `python-sandbox.test.mjs` uten eksamensmodus. |
| E25: Valgt punkt i skjermleserteksten | [kode] `GraphicsView.tsx` følger koordinatene. `a11y.test.mjs` sjekker teksten etter tastaturflytting. |
| E31: Komma i statistikk og summering | Brukerens valg O1. [kode] `decimal_comma.rs` og `DecimalSuggestion.tsx`. Mellomrom og retting testet i `numbers.test.mjs`, summen også i `gjennomgang.test.mjs`. |
| E32: Kontaktfeil i statistikkdialogen | [kode] `SheetStatsDialog.tsx` viser feil for begge visninger. `sheet.test.mjs` simulerer brudd og gjenoppretting. |
| S10: Midlertidige pakkeunntak | [kode] Fjernet fra `ui/pnpm-workspace.yaml`. Alle fem versjonene ble publisert 10. desember. pnpm godkjente låsefilen uten unntak. |
| P6: 3D-bilde | [kode] [Nytt bilde med CAS-logg](screenshots/3d.png) fra `space-screenshot.mjs`. |
| E26: typebevisste lint-funn i `ui/` (F8) | [kode] `345a0e3f`. «[object Object]» kunne ikke nås med dagens kontrakt (motorens avvisninger er `EngineFailure`/`EngineCrashed` med `toString`); `reasonText` i `transport.ts` gjør det umulig også for ukjente former. Ni async-handlere går gjennom `.catch(fail)` eller fanger selv. Ett hull kunne nås: «Lagre» av en turtle-tegning når `canvas.toBlob` gir `null` (`turtleScene.ts:120`); avvisningen ble borte og leses nå opp. Python-figurer har en ferdig `Blob` og kan ikke feile der. Kopiering viste «Kopiering feilet» også før; nå også ved et synkront kast fra tegningen (forsvar). De andre sju fanget allerede selv (forsvar). De tre switchene hadde bevisst `default`; nå eksplisitte tilfeller. Reglene er `error`. E2e: to nye tester i `besvarelse.test.mjs` (for langt svar, avvisning uten kjent form); 9 berørte filer, 125 tester, 124 bestått og 1 hoppet over (eksamensmodus). At den andre testen ville vist «[object Object]» før, er utledet fra `send()`/`engineError`, ikke kjørt mot gammel kode. |
| E27: lexeren og byteindekser (F6) | [kode] `9a0d24e9`. Ingen panikk: alle indekser flyttes med `len_utf8`, et `starts_with`-treff eller over et ASCII-tegn (`.`, `"`, `_`, `{`), og `Known` bruker `str::get`. `lexer/unicode_tests.rs` låser det: alle par og tripler av 33 biter (æøå, ²³⁻ⁿ₁, gresk, emoji, kombinerende tegn) og 6000 lengre strenger mot `lex` og `parse_with`, med to kontekster; hvert spenn må ligge på tegngrense. Testen fanger en innsatt feil (`start + 2` i `string`). |
| B6: G3-hook før push av `main` (brukerens valg) | [kode] `.githooks/pre-push`, slås på med `git config core.hooksPath .githooks`. Prøvd mot en lokal bare-remote: grønne kjøringer på 92 og 151 s uten lagrede testresultater og 42 s med køens lagrede e2e-resultat (0 s på samme commit som har bestått); en uformatert linje stoppet pushen ved `cargo fmt` etter 1 s; push til annen gren, endret arbeidstre og pushet sha ulik `HEAD` oppførte seg som ventet. LP og røyktesten per område finnes ikke ennå (B12, B13). |
| B11: lint trinn 1 (brukerens valg 2026-12-11) | [kode] Flettet til main i `a1234acb`: `ui/.oxlintrc.json` (oxlint 1.97, `eslint-plugin-solid` 0.20.1 v2, `oxlint-tsgolint`; alle regler `error`), `pnpm -C ui lint` i `build`, tsconfig-flagg, `rust-version = "1.100"` og åtte clippy-lints i rot-`Cargo.toml`. Clippy `-D warnings`, nextest, `pnpm build`, 16 e2e-filer (246/246) og `e2e:app` (24/24) grønne. Utsatt til S13: `solid/reactivity`, typebevisste med treff, `nonminimal_bool`, lint av `ui/e2e*` og `ui/scripts`. |
| B10: Biome som formatter for `ui/` (brukerens valg 2026-12-11) | [kode] `ui/biome.json` (bare formatter, TS/JS, linjebredde 100, `src/generated` utenfor), `pnpm -C ui format`, og `pnpm -C ui build` kjører `biome format .` etter `check-design`. Hele `ui/` formatert i én commit etter Solid 2-flettingen; 8 e2e-filer (112/113) og `e2e:app` (24/24) grønne etterpå. |
| B9: oppgaver som faner, deloppgavemerker, besvarelse og PDF-eksport (brukerens valg 2026-12-10) | [kode] Fase 1–4 flettet inn i main etter Codex-review og én rettingsrunde hver: oppgavefaner, deloppgavemerker `b)` med Alt+D, besvarelsespanelet (svar, ●/○, «mangler svar», figur med «Juster») og PDF-eksport med forhåndsvisning, topptekst og CAS-loggen som vedlegg (filformat 3.2). Sjekket i den ekte appen på macOS og i Windows-VM-en (GitHub-kjøring 48627773929, `oppgaver` og `pdf`, 7 av 7). Rester står i B9 over. |
