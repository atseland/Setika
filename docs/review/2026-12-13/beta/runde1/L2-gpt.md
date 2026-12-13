# L2 CAS-matematikk, runde 1

Alle eksemplene er kjørt i ny økt per rad. Kjør fra reporoten med `cargo run -q -p skolecas-api --example gap_runner`. Eksempel for første funn:

```json
{"id":"L2-G-1","rows":[{"input":"Løs(sqrt(x)^2=x,x<0;x)"}]}
```

### L2-G-1: Løs gir et helt intervall der ingen verdier er lovlige
- Alvor: blokker
- Hvor: CAS, bokmål, eksakt, radianer
- Gjenskaping: Kjør `Løs(sqrt(x)^2=x,x<0;x)` og `Løs((x^2-1)/(x-1)=x+1,0<=x<=2;x)`.
- Observert: `{x < 0}` og `{0 <= x and x <= 2}`.
- Forventet: Tom mengde i første tilfelle fordi reell kvadratrot krever x ≥ 0. I andre tilfelle må x = 1 utelates fordi nevneren er null.
- Bevis: [kjørt] `target/debug/examples/gap_runner`. Også `Løs(ln(x^2)=2*ln(x),-2<=x<=-1;x)` gir hele det negative intervallet. [docs] `crates/skolecas-cas/LIMITATIONS.md` omtaler «alle reelle tall» ved identiteter. Dette blokkerer fordi en vanlig oppgave om definisjonsmengde med eksplisitt avgrensning får en konkret løsning der ingen punkter er gyldige.
- Forslag: Ta snittet av vilkårene fra opprinnelig uttrykk og angitt intervall også når likningen forenkles til en identitet.
- Sikkerhet: høy

### L2-G-2: Tallfølgen som skal nærme seg e, faller til 1
- Alvor: blokker
- Hvor: CAS, bokmål, desimal, radianer
- Gjenskaping: Velg `mode: "numeric"` og regn ut `(1+10^-12)^(10^12)`, `(1+10^-15)^(10^15)` og `(1+10^-16)^(10^16)`.
- Observert: 2.718523496, 3.035035207 og 1, alle med tilnærmingstegn.
- Forventet: Alle tre skal avrundes til 2.718281828 med ti gjeldende sifre. Feilen endrer konklusjonen når klassen utforsker e med økende tierpotenser.
- Bevis: [kjørt] `target/debug/examples/gap_runner` og SymPy `N(exp(log(1+h)/h,evaluate=False),30)` med `h=Rational(1,10**n)`. Siste verdi er 2.71828182845904509944619604840.
- Forslag: Behold tilveksten separat og bruk log1p ved potensberegning nær 1, eller varsle når presisjonen ikke holder.
- Sikkerhet: høy

### L2-G-3: Differansekvotienten for sinus får feil fortegn
- Alvor: blokker
- Hvor: CAS, bokmål, desimal, radianer
- Gjenskaping: Kjør `(sin(π+10^-16)-sin(π))/10^-16` i `numeric`. Prøv også `ln(1+10^-15)/10^-15`.
- Observert: Henholdsvis 1.224646799 og 1.110223025 med tilnærmingstegn.
- Forventet: Omtrent −1 og 1. Første teller er nøyaktig −sin(10⁻¹⁶). En lærer som demonstrerer numerisk derivasjon får positiv stigning ved π.
- Bevis: [kjørt] `target/debug/examples/gap_runner` og SymPy `N(sin(pi+h)/h,30)` og `N(log(1+h)/h,30)` med eksakte rasjonale h. Sistnevnte gir 0.999999999999999500000000000000.
- Forslag: Reduser eksakte multipler av π før overgang til flyttall. Bruk log1p for små tilvekster og varsle ved utilstrekkelig presisjon.
- Sikkerhet: høy

### L2-G-4: Gradtegnet forsvinner når samme vilkår står i en liste
- Alvor: mindre
- Hvor: CAS, bokmål, eksakt, grader
- Gjenskaping: Sett `degrees: true`. Sammenlign `Løs({sin(x)=1/2,0<=x<=180};x)` og `Løs(sin(x)=1/2,0<=x<=180;x)`.
- Observert: Første gir `x = 30 ∨ x = 150`, andre gir `x = 30° ∨ x = 150°`. Gradtegn mangler også i LaTeX for listeformen.
- Forventet: Begge viser gradtegn siden x er vinkelen i begge tilfeller.
- Bevis: [kjørt] `target/debug/examples/gap_runner`, feltene output.text og output.latex.
- Forslag: Undersøk også likningen inni listen når vinkelvariabelen bestemmes.
- Sikkerhet: høy

**Dekket:** 242 CAS-saker med SymPy-fasit, inkludert 160 varianter i åtte sett, 54 derivasjons- og integraloppgaver og 28 grenser. Sammenlignet svar side om side med hensyn til ekvivalente former og reelt domene. Korpuset omfatter likninger, systemer, ulikheter, trig i begge vinkelenheter, faktorisering, utvidelse, polynomdivisjon, determinanter, komplekse røtter, geometriske rekker, følger, eksakt og avrundet visning. Ingen panikk eller tidsavbrudd. Ekstraprøver omfattet blant annet definisjonsmengder, differansekvotienter og feilmeldinger ved divergens. Generator, inndata, fasit, svar og sammenstilling ligger midlertidig i `/tmp/skolecas-beta-r1/L2-gpt/` som `test.py`, `in`, `ref`, `out` og `cmp`.

**Ikke dekket:** Full bredde av matriseoperasjoner, rekursive følger og samspill mellom tidligere CAS-rader.

**Ikke verifisert:** Visningen i selve Windows- og Mac-appen. Resultatene gjelder CAS-radenes tekst, LaTeX og svarstatus fra motoren.
