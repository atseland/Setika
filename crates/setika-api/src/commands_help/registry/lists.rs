//! Lister.

use super::*;

pub(super) const ENTRIES: &[Entry] = &[
    command(
        Category::Lists,
        &["Sum", "sum", "Summer"],
        &[
            f(SYM, signature::SERIES),
            f(S, &["Område"]),
            f(ALL, &["Tall", "Tall", "…"]),
            f(SYM, &["Liste"]),
        ],
        [
            "Summerer et uttrykk over hele tall (også til en bokstavgrense), tallene i en liste eller celler i regnearket.",
            "Summerer eit uttrykk over heile tal (òg til ei bokstavgrense), tala i ei liste eller celler i reknearket.",
            "Adds up an expression over integers (also to a symbolic limit), the numbers in a list or cells in the spreadsheet.",
        ],
        &[ex(SYM, "Sum(k^2; k, 1, 10)").gives("= 385"), ex(C | K, "Sum(k^2; k, 1, n)").gives("= n*(2*n + 1)*(n + 1)/6"), ex(ALL, "Sum(2, 4, 9)").gives("= 15")],
    ),
    command(
        Category::Lists,
        &["Produkt", "Product", "product"],
        &[
            f(SYM, signature::SERIES),
            f(SYM, &["Tall", "Tall", "…"]),
            f(SYM, &["Liste"]),
        ],
        [
            "Ganger sammen et uttrykk for hele tall fra og til, eller tallene i en liste.",
            "Gongar saman eit uttrykk for heile tal frå og til, eller tala i ei liste.",
            "Multiplies an expression over a range of integers, or the numbers in a list.",
        ],
        &[
            ex(SYM, "Produkt(k; k, 1, 5)").gives("= 120"),
            ex(SYM, "Produkt(2, 3, 4)").gives("= 24"),
            ex(SYM, "Produkt({2, 3, 4})").gives("= 24"),
        ],
    ),
    command(
        Category::Lists,
        &["Liste", "List"],
        &[f(KF | C, &["Tall", "Tall", "…"])],
        [
            "Lager en liste av leddene. Det samme som å sette leddene i krøllparenteser.",
            "Lagar ei liste av ledda. Det same som å setje ledda i krøllparentesar.",
            "Makes a list of the items. The same as putting the items in braces.",
        ],
        &[ex(KF | C, "Liste(1, 2, 3)").gives("= {1, 2, 3}")],
    ),
    command(
        Category::Lists,
        &["Matrise", "Matrix"],
        &[f(C | K, &["Tall", "Tall", "…"])],
        [
            "Lager en matrise. Radene skilles med semikolon, tallene i en rad med komma.",
            "Lagar ei matrise. Radene blir skilde med semikolon, tala i ei rad med komma.",
            "Makes a matrix. Rows are separated by semicolons, the numbers in a row by commas.",
        ],
        &[ex(C | K, "Matrise(1, 2; 3, 4)").gives("= [[1, 2], [3, 4]]")],
    ),
    command(
        Category::Lists,
        &["Følge", "Sequence"],
        &[f(SYM, &["Uttrykk", "Betingelse"])],
        [
            "Følger. En endelig følge er en liste: Følge(2n + 1; 1 <= n <= 5). En eksplisitt følge defineres som a(n) := Følge(2n + 1; n >= 1), en rekursiv med startverdier: a(n) := Følge(2a(n - 1), a(1) = 2; n >= 2). Uten valg er første indeks 1. Indeksen er et helt tall, så a(1.5) gir en feil.",
            "Fylgjer. Ei endeleg fylgje er ei liste: Følge(2n + 1; 1 <= n <= 5). Ei eksplisitt fylgje blir definert som a(n) := Følge(2n + 1; n >= 1), ei rekursiv med startverdiar: a(n) := Følge(2a(n - 1), a(1) = 2; n >= 2). Utan val er første indeks 1. Indeksen er eit heilt tal, så a(1.5) gir ein feil.",
            "Sequences. A finite sequence is a list: Sequence(2n + 1; 1 <= n <= 5). An explicit sequence is defined as a(n) := Sequence(2n + 1; n >= 1), a recursive one with starting values: a(n) := Sequence(2a(n - 1), a(1) = 2; n >= 2). Without options the first index is 1. The index is an integer, so a(1.5) gives an error.",
        ],
        &[ex(SYM, "Følge(2n + 1; 1 <= n <= 5)").gives("= {3, 5, 7, 9, 11}"), ex(SYM, "Følge(k^2; 0 <= k <= 10)").gives("= {0, 1, 4, 9, 16, 25, 36, 49, 64, 81, 100}")],
    )
    .hidden(&["Følgje"]),
    command(
        Category::Lists,
        &["Element"],
        &[f(KF | C, &["Liste", "Nummer"]), f(KF | C, &["Matrise", "Rad", "Kolonne"])],
        [
            "Leddet med et bestemt nummer i en liste eller verdien i en matrise etter rad og kolonne. Tell fra 1.",
            "Leddet med eit bestemt nummer i ei liste eller verdien i ei matrise etter rad og kolonne. Tel frå 1.",
            "A list item by position or a matrix entry by row and column, counting from 1.",
        ],
        &[ex(KF | C, "Element({4, 7, 9}; 2)").gives("= 7"), ex(KF | C, "Element(Matrise(1, 2; 3, 4); 1, 2)").gives("= 2")],
    ),
    command(
        Category::Lists,
        &["Sorter", "Sort"],
        &[f(KF | C, &["Liste"])],
        [
            "Listen i stigende rekkefølge. Punkter sorteres etter x, deretter y.",
            "Lista i stigande rekkjefølgje. Punkt blir sorterte etter x, deretter y.",
            "The list in increasing order. Points are ordered by x, then y.",
        ],
        &[ex(KF | C, "Sorter({3, 1, 2})").gives("= {1, 2, 3}")],
    ),
    command(
        Category::Lists,
        &["Snu", "Reverse"],
        &[f(KF | C, &["Liste"])],
        [
            "Listen i motsatt rekkefølge.",
            "Lista i motsett rekkjefølgje.",
            "The list in reverse order.",
        ],
        &[ex(KF | C, "Snu({1, 2, 3})").gives("= {3, 2, 1}")],
    ),
    command(
        Category::Lists,
        &["Unik", "Unique"],
        &[f(KF | C, &["Liste"])],
        [
            "Listen uten gjentakelser; hvert ledd står der det først forekommer.",
            "Lista utan gjentakingar; kvart ledd står der det først førekjem.",
            "The list without repeats; each item stays where it first occurs.",
        ],
        &[ex(KF | C, "Unik({2, 1, 2, 3, 1})").gives("= {2, 1, 3}")],
    ),
    command(
        Category::Lists,
        &["Filtrer", "Filter"],
        &[f(KF | C, &["Liste", "Vilkår"]), f(KF | C, &["Liste", "Vilkår", "Variabel"])],
        [
            "Leddene som oppfyller vilkåret. Bruk x for leddet (x og y for punkter), eller oppgi variabelen.",
            "Ledda som oppfyller vilkåret. Bruk x for leddet (x og y for punkt), eller oppgi variabelen.",
            "The items that meet the condition. Use x for the item (x and y for points), or name the variable.",
        ],
        &[
            ex(KF | C, "Filtrer({1, 5, 2, 8}; x > 3)").gives("= {5, 8}"),
            ex(KF | C, "Filtrer({1, 5, 2, 8}; k < 3, k)").gives("= {1, 2}"),
        ],
    ),
    command(
        Category::Lists,
        &["Del", "Take"],
        &[f(KF | C, &["Liste", "Antall"]), f(KF | C, &["Liste", "Fra", "Til"])],
        [
            "De første leddene i en liste, eller leddene fra ett nummer til et annet.",
            "Dei første ledda i ei liste, eller ledda frå eitt nummer til eit anna.",
            "The first items of a list, or the items from one number to another.",
        ],
        &[ex(KF | C, "Del({4, 5, 6, 7}; 2)").gives("= {4, 5}"), ex(KF | C, "Del({4, 5, 6, 7}; 2, 3)").gives("= {5, 6}")],
    ),
    command(
        Category::Lists,
        &["Histogram"],
        &[
            f(KF | C, &["Liste"]),
            f(KF | C, &["Liste", "Antall"]),
            f(KF | C, &["Rådata", "Grenser"]),
            f(KF | C, &["Grenser", "Frekvenser"]),
        ],
        [
            "Tegner frekvenser i like brede klasser. Velg eventuelt antall klasser. Med rådata og klassegrenser telles verdiene i hver klasse. Med klassegrenser og en frekvens per klasse tegnes grupperte data: høyden er frekvensen, eller frekvens delt på bredde (frekvenstetthet) når klassene er ulikt brede. Kan to lister leses begge veier, skriver du rådata eller frekvenser til slutt.",
            "Teiknar frekvensar i like breie klassar. Vel eventuelt talet på klassar. Med rådata og klassegrenser blir verdiane i kvar klasse talde. Med klassegrenser og ein frekvens per klasse blir grupperte data teikna: høgda er frekvensen, eller frekvens delt på breidd (frekvenstettleik) når klassane er ulikt breie. Kan to lister lesast begge vegar, skriv du rådata eller frekvensar til slutt.",
            "Plots frequencies in equal-width bins with an optional bin count. With raw data and class limits it counts the values in each class. With class limits and one frequency per class it plots grouped data: the height is the frequency, or frequency divided by width (frequency density) when the classes differ in width. When two lists can be read either way, end with data or frequencies.",
        ],
        &[
            ex(KF | C, "Histogram({1, 2, 2, 3, 7}; {0, 4, 8})").gives("→ histogram1 = Histogram({1, 2, 2, 3, 7}; {0, 4, 8}, rådata)"),
            ex(KF | C, "Histogram({0, 10, 20, 50}; {5, 8, 3})").gives("→ histogram1 = Histogram({0, 10, 20, 50}; {5, 8, 3})"),
            ex(KF | C, "Histogram({1, 2, 3, 4}; {0, 2, 5}, data)").gives("→ histogram1 = Histogram({1, 2, 3, 4}; {0, 2, 5}, data)"),
        ],
    ),
    command(
        Category::Lists,
        &["Boksplott", "BoxPlot"],
        &[f(KF | C, &["Liste"])],
        [
            "Tegner et boksplott med minimum, kvartiler, median og maksimum.",
            "Teiknar eit boksplott med minimum, kvartilar, median og maksimum.",
            "Draws a box plot with minimum, quartiles, median and maximum.",
        ],
        &[ex(KF | C, "Boksplott({1, 2, 3, 4})").gives("→ boksplott1 = Boksplott({1, 2, 3, 4})")],
    ),
    command(
        Category::Lists,
        &["Zip"],
        &[f(KF | C, &["Uttrykk", "Variabel", "Liste", "Variabel", "Liste"])],
        [
            "Setter inn ett ledd fra hver liste om gangen. Stopper ved den korteste listen.",
            "Set inn eitt ledd frå kvar liste om gongen. Stoppar ved den kortaste lista.",
            "Evaluates the expression in parallel over the lists, stopping at the shortest.",
        ],
        &[ex(KF | C, "Zip(u + v; u, {1, 2}, v, {3, 4})").gives("= {4, 6}")],
    ),
    command(
        Category::Lists,
        &["Kombiner", "Join"],
        &[f(KF | C, &["Liste", "Liste", "…"])],
        [
            "Setter lister etter hverandre til én liste.",
            "Set lister etter kvarandre til éi liste.",
            "Puts lists one after another into one list.",
        ],
        &[ex(KF | C, "Kombiner({1, 2}, {3, 4})").gives("= {1, 2, 3, 4}")],
    ),
    command(
        Category::Lists,
        &["Punkter", "Points"],
        &[f(KF | C, &["x-liste", "y-liste"]), f(KF | C, &["Sted"])],
        [
            "Lager en liste med punkter av en liste med x-verdier og en med y-verdier, eller av punktene til et sted (GeometriskSted, Polylinje, løsning av en differensiallikning). Punktene fra en numerisk løsning av en differensiallikning er ujevnt fordelt: de ligger tett der kurven krummer mest. En liste med jevne x-verdier lager du med Følge og Verdi.",
            "Lagar ei liste med punkt av ei liste med x-verdiar og ei med y-verdiar, eller av punkta til eit stad (GeometriskSted, Polylinje, løysing av ei differensiallikning). Punkta frå ei numerisk løysing av ei differensiallikning er ujamt fordelte: dei ligg tett der kurva krummar mest. Ei liste med jamne x-verdiar lagar du med Følge og Verdi.",
            "Makes a list of points from a list of x values and a list of y values, or from the points of a locus (Locus, Polyline, a differential equation solution). The points of a numeric differential equation solution are unevenly spaced: they are dense where the curve bends most. A list with even x values is made with Sequence and ValueAt.",
        ],
        &[
            ex(KF | C, "Punkter({1, 2, 3}; {2, 4, 8})").gives("→ liste1 = {(1, 2), (2, 4), (3, 8)}"),
            with(&["s = Polylinje((0, 1), (2, 5), (4, 3))"], "Punkter(s)").gives("→ liste1 = {(0, 1), (2, 5), (4, 3)}"),
        ],
    ),
    command(
        Category::Lists,
        &["Polylinje", "Polyline"],
        &[f(KF, &["Punkt", "Punkt", "…"]), f(KF, &["Punktliste"])],
        [
            "Et sted (en kurve) gjennom punktene i en liste, i rekkefølgen de står. Listen kan bygge på objekter og følger dem. Et udefinert punkt deler kurven i grener. Stedet kan brukes med PunktPå, Skjæring, Verdi og Punkter.",
            "Eit stad (ei kurve) gjennom punkta i ei liste, i den rekkjefølgja dei står. Lista kan byggje på objekt og følgjer dei. Eit udefinert punkt deler kurva i greiner. Staden kan brukast med PunktPå, Skjæring, Verdi og Punkter.",
            "A locus (a curve) through the points of a list, in the order they stand. The list can build on objects and follows them. An undefined point splits the curve into branches. The locus works with PointOn, Intersect, ValueAt and Points.",
        ],
        &[
            ex(KF, "Polylinje((1, 2), (3, 4), (5, 1))").gives("→ polylinje1 = Polylinje({(1, 2), (3, 4), (5, 1)})"),
            with(&["A = (0, 0)", "B = (2, 3)"], "Polylinje(A, B, (4, 1))").gives("→ polylinje1 = Polylinje({A, B, (4, 1)})"),
        ],
    ),
    command(
        Category::Lists,
        &["Verdi", "ValueAt"],
        &[f(KF, &["Sted", "x-verdi"])],
        [
            "y-verdien til et sted ved x, med rett linje mellom nabopunktene. Stedet må være en graf: x vokser (eller avtar) hele veien i hver gren, uten loddrette stykker, og grenene overlapper ikke i x. Utenfor punktenes x-område er verdien udefinert. x kan være x(A), og verdien følger punktet.",
            "y-verdien til eit stad ved x, med rett line mellom nabopunkta. Staden må vere ein graf: x veks (eller minkar) heile vegen i kvar grein, utan loddrette stykke, og greinene overlappar ikkje i x. Utanfor x-området til punkta er verdien udefinert. x kan vere x(A), og verdien følgjer punktet.",
            "The y value of a locus at x, with straight lines between neighbouring points. The locus must be a graph: x keeps increasing (or decreasing) in every branch, with no vertical parts, and branches do not overlap in x. Outside the x range of the points the value is undefined. x can be x(A), and the value follows the point.",
        ],
        &[
            with(&["s = Polylinje((0, 0), (2, 4), (6, 0))"], "Verdi(s, 1)").gives("≈ 2"),
            with(&["s = Polylinje((0, 0), (2, 4), (6, 0))", "A = (5, 0)"], "Verdi(s, x(A))").gives("≈ 1"),
        ],
    ),
    command(
        Category::Lists,
        &["Min"],
        &[f(KF | C, &["Liste"]), f(C, &["Funksjon"])],
        [
            "Det minste tallet i en liste eller den minste verdien en funksjon oppnår på definisjonsmengden.",
            "Det minste talet i ei liste eller den minste verdien ein funksjon oppnår på definisjonsmengda.",
            "The minimum of a list or the smallest value a function attains on its domain.",
        ],
        &[ex(KF | C, "Min({4, 2, 9})").gives("= 2")],
    ),
    command(
        Category::Lists,
        &["Maks", "Max"],
        &[f(KF | C, &["Liste"]), f(C, &["Funksjon"])],
        [
            "Det største tallet i en liste eller den største verdien en funksjon oppnår på definisjonsmengden.",
            "Det største talet i ei liste eller den største verdien ein funksjon oppnår på definisjonsmengda.",
            "The maximum of a list or the largest value a function attains on its domain.",
        ],
        &[ex(KF | C, "Maks({4, 2, 9})").gives("= 9")],
    ),
    command(
        Category::Statistics,
        &["RegLin", "FitLine"],
        &[
            f(KF | C, &["Punkt", "Punkt", "…"]),
            f(KF | C, &["Punktliste"]),
            f(KF | C, &["x-liste", "y-liste"]),
        ],
        [
            "Rett linje tilpasset punktene med minste kvadraters metode. Punktene skrives som argumenter, som en liste, eller som x-verdiene og y-verdiene skilt med semikolon.",
            "Rett linje tilpassa punkta med minste kvadrats metode. Punkta blir skrivne som argument, som ei liste, eller som x-verdiane og y-verdiane skilde med semikolon.",
            "The least-squares straight line through the points. Write the points as arguments, as a list, or as the x-values and y-values separated by a semicolon.",
        ],
        &[
            ex(KF | C, "RegLin((0, 1), (1, 3), (2, 4))").gives("≈ f(x) = 1.5*x + 1.167"),
            ex(KF | C, "RegLin({(0, 1), (1, 3), (2, 4)})").gives("≈ f(x) = 1.5*x + 1.167"),
            ex(KF | C, "RegLin(0, 1, 2; 1, 3, 4)").gives("≈ f(x) = 1.5*x + 1.167"),
        ],
    ),
    command(
        Category::Statistics,
        &["RegProp", "FitProp"],
        &[f(KF | C, &["Punktliste"]), f(KF | C, &["x-liste", "y-liste"])],
        [
            "Proporsjonal sammenheng y = k·x tilpasset punktene: linjen gjennom origo.",
            "Proporsjonal samanheng y = k·x tilpassa punkta: linja gjennom origo.",
            "The proportional relation y = k·x fitted to the points: the line through the origin.",
        ],
        &[ex(KF | C, "RegProp((1, 2.1), (2, 3.9), (3, 6.2))").gives("≈ f(x) = 2.036*x")],
    ),
    command(
        Category::Statistics,
        &["RegOmvProp", "FitInvProp"],
        &[f(KF | C, &["Punktliste"]), f(KF | C, &["x-liste", "y-liste"])],
        [
            "Omvendt proporsjonal sammenheng y = k/x tilpasset punktene. Ingen x-verdi kan være 0.",
            "Omvendt proporsjonal samanheng y = k/x tilpassa punkta. Ingen x-verdi kan vere 0.",
            "The inverse proportional relation y = k/x fitted to the points. No x value can be 0.",
        ],
        &[ex(KF | C, "RegOmvProp((1, 12), (2, 6.1), (4, 2.9))").gives("≈ f(x) = 12.019/x")],
    ),
    command(
        Category::Statistics,
        &["RegPoly", "FitPoly"],
        &[f(KF | C, &["Punktliste", "Grad"])],
        [
            "Polynom av valgt grad tilpasset punktene.",
            "Polynom av vald grad tilpassa punkta.",
            "A polynomial of the chosen degree fitted to the points.",
        ],
        &[ex(KF | C, "RegPoly((0, 1), (1, 3), (2, 9), (3, 19); 2)").gives("→ f(x) = 2*x^2 + 1")],
    ),
    command(
        Category::Statistics,
        &["RegEksp", "FitExp"],
        &[f(KF | C, &["Punktliste"]), f(KF | C, &["x-liste", "y-liste"])],
        [
            "Eksponentialfunksjonen a·b^x tilpasset punktene. y-verdiene må være positive.",
            "Eksponentialfunksjonen a·b^x tilpassa punkta. y-verdiane må vere positive.",
            "The exponential a·b^x fitted to the points. The y values must be positive.",
        ],
        &[ex(KF | C, "RegEksp((0, 2), (1, 5), (2, 13))").gives("≈ f(x) = 1.987*2.55^x")],
    ),
    command(
        Category::Statistics,
        &["RegEkspE", "FitExpE"],
        &[f(KF | C, &["Punktliste"]), f(KF | C, &["x-liste", "y-liste"])],
        [
            "Eksponentialfunksjonen a·e^(kx) tilpasset punktene, samme kurve som a·b^x. y-verdiene må være positive.",
            "Eksponentialfunksjonen a·e^(kx) tilpassa punkta, same kurve som a·b^x. y-verdiane må vere positive.",
            "The exponential a·e^(kx) fitted to the points, the same curve as a·b^x. The y values must be positive.",
        ],
        &[ex(KF | C, "RegEkspE((0, 2), (1, 5), (2, 13))").gives("≈ f(x) = 1.987*e^(0.936*x)")],
    ),
    command(
        Category::Statistics,
        &["RegPot", "FitPow"],
        &[f(KF | C, &["Punktliste"]), f(KF | C, &["x-liste", "y-liste"])],
        [
            "Potensfunksjonen a·x^b tilpasset punktene. Alle verdier må være positive.",
            "Potensfunksjonen a·x^b tilpassa punkta. Alle verdiar må vere positive.",
            "The power function a·x^b fitted to the points. All values must be positive.",
        ],
        &[ex(KF | C, "RegPot((1, 3), (2, 11), (3, 28))").gives("≈ f(x) = 2.922*x^2.016")],
    ),
    command(
        Category::Statistics,
        &["RegLog", "FitLog"],
        &[f(KF | C, &["Punktliste"]), f(KF | C, &["x-liste", "y-liste"])],
        [
            "Logaritmefunksjonen a + b·ln x tilpasset punktene. x-verdiene må være positive.",
            "Logaritmefunksjonen a + b·ln x tilpassa punkta. x-verdiane må vere positive.",
            "The logarithmic function a + b·ln x fitted to the points. The x values must be positive.",
        ],
        &[ex(KF | C, "RegLog((1, 1), (2, 2), (4, 3))").gives("≈ f(x) = 1 + 1.443*ln(x)")],
    ),
    command(
        Category::Statistics,
        &["RegLogistisk", "FitLogistic"],
        &[f(KF | C, &["Punktliste"]), f(KF | C, &["x-liste", "y-liste"])],
        [
            "Logistisk funksjon tilpasset punktene, for vekst mot en øvre grense.",
            "Logistisk funksjon tilpassa punkta, for vekst mot ei øvre grense.",
            "A logistic function fitted to the points, for growth towards a limit.",
        ],
        &[ex(KF | C, "RegLogistisk((0, 1), (1, 2.3), (2, 4.5), (3, 7), (4, 8.6), (5, 9.5))").gives("≈ f(x) = 10.039/(1 + 9.217*e^(-1.011*x))")],
    ),
    command(
        Category::Statistics,
        &["RegSin", "FitSin"],
        &[f(KF | C, &["Punktliste"]), f(KF | C, &["x-liste", "y-liste"])],
        [
            "Sinusfunksjonen a·sin(bx + c) + d tilpasset punktene, for svingninger. Krever minst fire punkter.",
            "Sinusfunksjonen a·sin(bx + c) + d tilpassa punkta, for svingingar. Krev minst fire punkt.",
            "The sine function a·sin(bx + c) + d fitted to the points, for oscillations. Needs at least four points.",
        ],
        &[ex(KF | C, "RegSin((0, 3), (1, 5.5), (2, 4.8), (3, 1.9), (4, 0.6), (5, 2.4), (6, 5.1))").gives("≈ f(x) = 2.543*sin(1.207*x - 0.015) + 3.076")],
    )
    .terms(&["periode", "period", "svingning", "svingingar"]),
    command(
        Category::Statistics,
        &["RegModell", "FitModel"],
        &[f(KF | C, &["Punktliste", "Modell"])],
        [
            "Din egen modell tilpasset punktene. Skriv modellen etter semikolon med konstanter som skal finnes, som a x^2 + b*ln(x) + c. Alle navn utenom x er konstanter, og modellen må være en sum av ledd med én konstant foran hver.",
            "Din eigen modell tilpassa punkta. Skriv modellen etter semikolon med konstantar som skal finnast, som a x^2 + b*ln(x) + c. Alle namn utanom x er konstantar, og modellen må vere ein sum av ledd med éin konstant framfor kvart.",
            "Your own model fitted to the points. Write the model after a semicolon with the constants to find, as in a x^2 + b*ln(x) + c. Every name except x is a constant, and the model must be a sum of terms with one constant in front of each.",
        ],
        &[ex(KF | C, "RegModell((1, 2.4), (2, 7.5), (3, 16.3), (4, 29.6); a x^2 + b*ln(x) + c)").gives("≈ f(x) = 1.918*x^2 - 1.197*ln(x) + 0.519")],
    ),
    command(
        Category::Statistics,
        &["Forklaringsgrad", "R2", "RSquared"],
        &[f(KF | C, &["Regresjon"]), f(KF | C, &["Punktliste", "Funksjon"])],
        [
            "Forklaringsgraden R² til en regresjon, eller til en funksjon mot datapunkter.",
            "Forklaringsgraden R² til ein regresjon, eller til ein funksjon mot datapunkt.",
            "The coefficient of determination R² of a fit, or of a function against data points.",
        ],
        &[
            ex(KF | C, "Forklaringsgrad(RegLin((0, 1), (1, 3), (2, 4)))").gives("≈ 0.964"),
            with(&["l = {(0, 1), (1, 3), (2, 4)}", "f = RegLin(l)"], "Forklaringsgrad(f)").gives("≈ 0.964"),
            with(&["f(x) = 2x + 1"], "Forklaringsgrad((0, 1), (1, 3), (2, 4); f)").gives("≈ 0.786"),
        ],
    ),
    command(
        Category::Geometry,
        &["Skalarprodukt", "ScalarProduct"],
        &[f(KF | C, &["Vektor", "Vektor"])],
        [
            "Skalarproduktet u·v av to vektorer i planet.",
            "Skalarproduktet u·v av to vektorar i planet.",
            "The scalar product u·v of two plane vectors.",
        ],
        &[
            ex(KF | C, "Skalarprodukt((1, 2), (3, 4))").gives("= 11"),
            with(&["u = Vektor((1, 2))", "v = Vektor((3, 4))"], "Skalarprodukt(u, v)").gives("= 11"),
        ],
    ),
    command(
        Category::Geometry,
        &["Projeksjon", "Projection"],
        &[f(KF | C, &["Vektor", "Vektor"])],
        [
            "Projeksjonen av den første vektoren på den andre.",
            "Projeksjonen av den første vektoren på den andre.",
            "The projection of the first vector onto the second.",
        ],
        &[ex(KF | C, "Projeksjon((3, 4), (1, 1))").gives("→ u = [7/2, 7/2]")],
    ),
    command(
        Category::Geometry,
        &["Enhetsvektor", "UnitVector"],
        &[f(KF | C, &["Vektor"])],
        [
            "Vektoren med lengde 1 i samme retning.",
            "Vektoren med lengd 1 i same retning.",
            "The vector of length 1 in the same direction.",
        ],
        &[ex(KF | C, "Enhetsvektor((3, 4))").gives("→ u = [3/5, 4/5]")],
    )
    .hidden(&["Einingsvektor"]),
    command(
        Category::Geometry,
        &["ErParallell", "IsParallel"],
        &[f(KF, &["Vektor eller linje", "Vektor eller linje"])],
        [
            "Sant når to vektorer eller linjer er parallelle.",
            "Sant når to vektorar eller linjer er parallelle.",
            "True when two vectors or lines are parallel.",
        ],
        &[with(&["u = Vektor((1, 2))", "v = Vektor((2, 4))"], "ErParallell(u, v)").gives("→ sann")],
    ),
    command(
        Category::Geometry,
        &["ErVinkelrett", "IsPerpendicular"],
        &[f(KF, &["Vektor eller linje", "Vektor eller linje"])],
        [
            "Sant når to vektorer eller linjer står vinkelrett på hverandre.",
            "Sant når to vektorar eller linjer står vinkelrett på kvarandre.",
            "True when two vectors or lines are perpendicular.",
        ],
        &[with(&["u = Vektor((1, 2))", "v = Vektor((-2, 1))"], "ErVinkelrett(u, v)").gives("→ sann")],
    ),
    function(
        Category::Lists,
        &["min"],
        &[f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        ["Det minste av tallene.", "Det minste av tala.", "The smallest of the numbers."],
        &[ex(ALL, "min(4, 2, 9)").gives("= 2"), ex(SYM, "min({4, 2, 9})").gives("= 2")],
    )
    .hidden(&["minimum"]),
    function(
        Category::Lists,
        &["max"],
        &[f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        ["Det største av tallene.", "Det største av tala.", "The largest of the numbers."],
        &[ex(ALL, "max(4, 2, 9)").gives("= 9"), ex(SYM, "max({4, 2, 9})").gives("= 9")],
    )
    .hidden(&["maks", "maksimum"]),
];
