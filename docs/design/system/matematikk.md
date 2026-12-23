# Matematisk notasjon

Brukerens valg er Lete Sans Math som standard og STIX Two Math som alternativ. Innstillinger → Lesing og syn → Matematikkskrift viser et eksempel før eleven trykker «Bruk». Valget følger appen på tvers av dokumenter. MathML setter brøker og røtter. MathLive bruker Lete eller STIX Two Text for bokstaver og tall og beholder egne spesialtegn. Lineær inntasting og lesemodus er uavhengige valg.

Vist matematikk skal se ut som i læreboka og kunne leses høyt. Lineær inntasting bruker `mono` med tegnene på tastaturet.

## Skrift og tegn

- Sett vist matematikk i `matte` (`.mat`): Lete Sans Math eller STIX Two Math, 21px i lister; i løpende tekst får MathML (`math` i `ui/src/styles.css`) størrelsen til teksten rundt; 22–26px i kalkulatoren (`ui/src/styles/calculator.css`).
- Skriv variabler og objektnavn i kursiv (`<i>x</i>`, `<i>f</i>`). Funksjons- og kommandonavn står rett: sin, ln, Kule, Nullpunkt.
- Bruk ekte minus (U+2212 −), gangetegn · og ≈ for tilnærminger. I inntasting skriver eleven `-`, `*` og `^`.
- `=` bare når tallet som står der, er verdien uten avrunding; ellers `≈` (en avrundet verdi skal aldri se ut som et eksakt svar). I sannsynlighetsvisningen avgjør motoren det per tall (`probability_exact`, `percent_exact`, `shows_exactly` i `probability.rs`): `=` når avrundingen ikke endret verdien (toleranse 1e-12), f.eks. 0.5, 1 og 0.171875; `≈` ellers, f.eks. 0.945313 og 94.53 %. Gjelder overskriften over grafen, tegnet foran sannsynlighetsfeltet, den skjulte `<output>`, målingen når pekeren står i grafen og forklaringsteksten («er omtrent 94.53 %», nn «er om lag», en «is about»). Skjermleseren får «er omtrent lik» (`a11y.approx`) der tegnet er ≈. Normaltilnærmingen står med kolon, uten likhetstegn.
- Desimaltegnet er punktum i hele appen (`0.5`, `6.75`). Det er et bevisst valg.
- Svar vises med tre desimaler som standard (brukerens valg 2026-12-15); står tallet ikke ut med tre desimaler (rundes til 0) eller er det fra 100 000, står det på standardform. Regelen står i `docs/ARCHITECTURE.md` («Avrunding av svar»). En regnearkcelle med «Automatisk» viser i stedet den lengste skrivemåten med høyst tre desimaler som får plass i kolonnen, som Excel: `275431.6` blir `275432` i standardbredden, og standardform brukes først når heltallsdelen ikke får plass (#67, D5). Sannsynlighetsfeltet løser også på Enter, for det viser ofte alt eleven skriver (0.975), og da kommer ingen endringshendelse.
- Eksponenter er `<sup>` (0,66 em) og indekser `<sub>`.

## Brøker

- **Alle brøker i vist matematikk er stablet med vannrett brøkstrek.** Bruk `.brok` med teller og nevner som to `<span>`:
  `<span class="brok"><span>π</span><span>4</span></span>`.
- Skråstrek (/ eller ⁄) brukes aldri i vist matematikk. Det gjelder også eksponenter (16 opphøyd i en stablet halv), tastetekster (1/x vises som 1 over *x*) og formler i 3D-panelet.
- En brøk i eksponent er litt mindre (`sup .brok`), en brøk på en tast enda mindre (`.kalk-tast .brok`).
- Unngå tegn som kan leses som brøk. Ikke bruk skråstrek som skilletegn mellom tall («Minste / største: 2 / 9»). Del heller opp i egne rader.
- Eksempler på inntasting i hjelpetekster bruker helst kommandoer i stedet for skråstrek: «Avstand(A, B)», ikke «AB / 2».

## Uttale for skjermleser

Hver matematisk rad har et navn på norsk som leser hele innholdet:

- «*f* av *x* er lik *x* i andre minus *y* i andre, delt på 8, minus 2»
- «16 opphøyd i en halv er lik 4, ans1. Velg for å sette inn svaret.»

Selve formelen er `aria-hidden`, og navnet ligger på raden eller formelen (`role="img"` og `aria-label`).

I inntastingsfeltet (`math-field`) leser Speech Rule Engine formelen på appens språk («CAS-inntasting for rad 1: kvadratroten av x slutt rot pluss 1»), slik CAS tolker uttrykket (`speechMathml.ts`: kall, produkt og slutt på rot, brøk, absoluttverdi og eksponent), og MathLives ord når markøren flyttes, er byttet med appens (`ui/src/cas/speech.ts`, `liveSpeech.ts`, B13 i `docs/universell-utforming.md`).

## Svar og ans

- Eksakte svar vises først. Desimalverdien står under i `blekk-dempet`, med `≈` når siffer er falt bort (1/3 ≈ 0.333…) og `=` når den er nøyaktig lik (1/2 = 0.5). Kalkulatoren og CAS-radene bruker samme regel (`result::shows_exactly`, `decimal_lines`), og skjermleseren sier «er lik» / «er omtrent lik».
- Kalkulatorsvar får navnene ans1, ans2 … i en pille til venstre for regnestykket. Pillen er `radnummer` i `blekk-dempet` på en svak tone av `blekk`, med lik bredde på alle radene.
- CAS-rader nummereres 1, 2, 3 … i `blekk-dempet` til venstre.
