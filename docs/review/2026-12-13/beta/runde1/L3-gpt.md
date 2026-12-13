# L3, geometri, grafikk og 3D

Alle funn er fra den undersøkte hovedgrenen. Kommandoene nedenfor kjøres fra `/tmp/skolecas-beta-r1/L3-gpt/`. I inndatafilene skiller `|` radene i samme dokument. `session` bruker Session::cas_eval i eksakt modus, `probe` bruker Construction direkte. Alvor og rettinger er mine forslag.

### L3-G-1: Avstand fra linjestykke til plan eller annet linjestykke blir null
- Alvor: blokker
- Hvor: 3D, bokmål, CAS-rader
- Gjenskaping: Skriv `A:=(0,0,1)`, `B:=(0,0,2)`, `s:=Linjestykke(A,B)`, `p:=Plan((0,0,0),(1,0,0),(0,1,0))`, `Avstand(s,p)`, `t:=Linjestykke((0,0,4),(0,0,5))`, `Avstand(s,t)`.
- Observert: Begge svar er 0 uten feil. Koden forlenger linjestykkene uendelig i begge retninger.
- Forventet: 1 til planet z=0 og 2 mellom intervallene [1,2] og [4,5] på z-aksen. Dette rammer vanlige oppgaver om avstand fra kanter i romfigurer.
- Bevis: [kjørt] `head -1 api | target/debug/session`. [kode] `crates/skolecas-geo/src/space/measure.rs:90-101`.
- Forslag: Bruk parametergrensene for begge objektene når avstanden minimeres. Test også en stråle som peker bort fra planet.
- Sikkerhet: høy

### L3-G-2: Skjæring utelater berøringspunktet mellom parabel og sirkel eller ellipse
- Alvor: blokker
- Hvor: 2D, bokmål, CAS-rader og konstruerte punkter
- Gjenskaping: Skriv `c:=Sirkel((0,0),1)`, `f(x):=1-x^2`, `Skjæring(f,c)`. Prøv også i nytt dokument med x-utsnitt [−10,10] og `c:x^2/9+y^2/4=1`, `f(x):=2-x^2`, `Skjæring(f,c)`.
- Observert: Bare (−1,0) og (1,0) opprettes for sirkelen. Ellipsen får bare de to punktene med y=−14/9. Ingen radfeil. Med konstantfunksjonen f(x)=1 mot enhetssirkelen opprettes ingen punkter.
- Forventet: Også (0,1) på sirkelen og (0,2) på ellipsen. Innsetting i sirkellikningen gir x²(x²−1)=0. Dette er en vanlig oppgave der to riktige treff skjuler det manglende tredje.
- Bevis: [kjørt] `sed -n '2,3p' api | target/debug/session` og `echo 'c:x^2/9+y^2/4=1|f(x):=2-x^2|Skjæring(f,c)' | target/debug/session`. [kode] `crates/skolecas-geo/src/graph.rs:709-711,747-764`, `crates/skolecas-num/src/search/roots.rs:285-296`.
- Forslag: Bevar kontrollerte røtter fra grovsøket når finere prøver bommer. Test dobbeltrøtter sammen med enkle røtter og bruk polynomløsning når mulig.
- Sikkerhet: høy

### L3-G-3: En smal topp og en hel sinuskurve tegnes som x-aksen
- Alvor: viktig
- Hvor: 2D, bokmål, radianer, kurvedata før tegning
- Gjenskaping: Bruk utsnitt [−10,10] på begge akser, 800 × 600 piksler. Skriv `f(x)=exp(-100000*(x-0.012)^2)` og `Ekstremalpunkt(f)`. Prøv deretter `f(x)=sin(40*pi*x)` i ny konstruksjon.
- Observert: Største tegnede y er henholdsvis 0,0000005574 og 3,41·10⁻¹³. Ekstremalpunktet i første forsøk beregnes korrekt til (0,012,1), 30 piksler over den tegnede kurven.
- Forventet: Begge når 1. Sinus har periode 0,05, akkurat to piksler. Endepunktene og midtpunktet i hvert prøveintervall er null, så ingen videre oppdeling skjer.
- Bevis: [kjørt] `sed -n '8p' more | target/debug/probe` og `sed -n '6p' next | target/debug/probe`. [kode] `crates/skolecas-num/src/sample.rs:118-141,331-332`.
- Forslag: Bruk kjente ekstremalpunkter som ekstra prøver og sjekk også punkter utenfor det regelmessige rutenettet før et tilsynelatende flatt område godtas.
- Sikkerhet: høy for kurvedata, faktisk visning avhenger av utsnittet

### L3-G-4: Kryssende firkant får areal 0 uten forklaring
- Alvor: viktig
- Hvor: 2D, bokmål, CAS-rader
- Gjenskaping: Skriv `A:=(0,0)`, `B:=(2,2)`, `C:=(0,2)`, `D:=(2,0)`, `p:=Mangekant(A,B,C,D)`, `Areal(p)`.
- Observert: Svaret er 0. De to trekantene har motsatt orientering og kansellerer hverandre i summen før absoluttverdien tas.
- Forventet: Forklar at firkanten krysser seg selv hvis bare enkle polygoner støttes. Ved måling av fylt areal er svaret 2, én kvadratenhet i hver trekant. Null er korrekt for orientert areal, men den tolkningen fremgår ikke av svaret.
- Bevis: [kjørt] `sed -n '4p' api | target/debug/session`. [kode] `crates/skolecas-geo/src/compute/measure.rs:29-32`, `crates/skolecas-geo/src/geom.rs:225-228`.
- Forslag: Oppdag selvkryss ved måling, også etter drag, og gi en forklaring hvis arealet er tvetydig.
- Sikkerhet: høy for resultatet, middels for ønsket tolkning

### L3-G-5: To atskilte enhetssirkler får skjæringspunkter
- Alvor: mindre
- Hvor: 2D, bokmål, CAS-rader
- Gjenskaping: Skriv `c:=Sirkel((0,0),1)`, `d:=Sirkel((2.000000001,0),1)`, `Skjæring(c,d)`.
- Observert: To sammenfallende punkter opprettes ved x=1,0000000005. Raden viser A = (1.000000001, 0).
- Forventet: Ingen skjæring. Sentrumsavstanden overstiger radiussummen med 10⁻⁹. Dette er langt over avrundingsfeilen ved disse koordinatene, men sjelden i vanlig bruk.
- Bevis: [kjørt] `tail -1 api | target/debug/session`. [kode] `crates/skolecas-geo/src/geom.rs:181-194`.
- Forslag: Skill toleranse for visuell nærhet fra feilgrensen for geometrisk skjæring. Kontroller om avstanden tillater et treff før negativ radikand settes til null.
- Sikkerhet: høy

**Dekket:** [kjørt] `cargo test --locked -p skolecas-geo --tests -p skolecas-api --test roundtrip --test files --test extreme_points` ga 1 276 beståtte tester, to ignorerte tidsmålinger. Inkluderer konstruksjoner, kjeglesnitt, 3D-flater, legemer og dokumenter. Egne forsøk dekket linjer, sirkler, ellipser, funksjoner, null- og ekstremalpunkter, sprang, asymptoter, sampling, måling og nær tangering. To sirkler med radius 2 fikk udefinerte skjæringer etter drag av B fra (2,0) til (5,0). Angre, gjør om, eksport og import mens punktene var udefinerte og nytt drag tilbake ga riktige punkter (1,±√3). Et L-formet prisme ga riktig volum 21 og overflate 62.

**Ikke dekket:** Fri utforsking av alle verktøykombinasjoner, store 3D-modeller og andre språk.

**Ikke verifisert:** Windows, Mac-grensesnittet, WebGL og fysisk filåpning via dialog. Forsøkene gjelder Rust-motoren, Session-svarene og tegnedataene. Ingen e2e kjørt.
