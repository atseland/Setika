//! Tekst.

use super::*;

pub(super) const ENTRIES: &[Entry] = &[
    command(
        Category::Text,
        &["Tekst", "Text"],
        &[f(KF, &["\"Tekst\"", "Punkt"])],
        [
            "En tekst i grafikkfeltet, plassert i et punkt. %navn eller %Areal(t) i teksten viser verdien.",
            "Ein tekst i grafikkfeltet, plassert i eit punkt. %namn eller %Areal(t) i teksten viser verdien.",
            "A text in the graphics view, placed at a point. %name or %Area(t) in the text shows the value.",
        ],
        &[
            ex(KF, "Tekst(\"Toppunkt\", (1, 2))").gives("→ tekst1 = Tekst(\"Toppunkt\", (1, 2))"),
            with(TRIANGLE, "Tekst(\"Areal = %Areal(poly)\", (1, 2))").gives("→ tekst1 = Tekst(\"Areal = %Areal(poly)\", (1, 2))"),
        ],
    ),
    command(
        Category::Text,
        &["LaTeX"],
        &[f(KF, &["\"Formel\"", "Punkt"])],
        [
            "En formel skrevet med LaTeX i grafikkfeltet.",
            "Ein formel skriven med LaTeX i grafikkfeltet.",
            "A formula written in LaTeX in the graphics view.",
        ],
        &[ex(KF, "LaTeX(\"x^2 + y^2\", (1, 2))").gives("→ tekst1 = LaTeX(\"x^2 + y^2\", (1, 2))")],
    ),
    command(
        Category::Algebra,
        &["Determinant"],
        &[f(C | K, signature::MATRIX)],
        [
            "Determinanten til en kvadratisk matrise, skrevet [[1, 2], [3, 4]].",
            "Determinanten til ei kvadratisk matrise, skriven [[1, 2], [3, 4]].",
            "The determinant of a square matrix, written [[1, 2], [3, 4]].",
        ],
        &[ex(C | K, "Determinant([[1, 2], [3, 4]])").gives("= -2")],
    ),
    command(
        Category::Algebra,
        &["Invers", "Inverse"],
        &[f(C | K, signature::MATRIX), f(C | K, signature::FUNCTION)],
        [
            "Den inverse matrisen, eller den omvendte funksjonen til en funksjon som er én-til-én. Den omvendte funksjonen er definert på verdimengden til funksjonen.",
            "Den inverse matrisa, eller den omvende funksjonen til ein funksjon som er ein-til-ein. Den omvende funksjonen er definert på verdimengda til funksjonen.",
            "The inverse matrix, or the inverse of a one-to-one function. The inverse function is defined on the range of the function.",
        ],
        &[
            ex(C | K, "Invers([[1, 2], [3, 4]])").gives("= [[-2, 1], [3/2, -1/2]]"),
            cas_with(&["f(x) := 2x + 3, 0 <= x <= 1"], "Invers(f)").gives("→ x/2 - 3/2, 3 <= x <= 5"),
        ],
    )
    .terms(&["omvendt matrise", "invers matrise", "omvendt funksjon", "invers funksjon"]),
    command(
        Category::Algebra,
        &["Transponer", "Transpose"],
        &[f(C | K, signature::MATRIX)],
        [
            "Bytter rader og kolonner i en matrise.",
            "Byter rader og kolonnar i ei matrise.",
            "Swaps the rows and columns of a matrix.",
        ],
        &[ex(C | K, "Transponer([[1, 2, 3], [4, 5, 6]])").gives("= [[1, 4], [2, 5], [3, 6]]")],
    ),
    command(
        Category::Algebra,
        &["Rang", "Rank"],
        &[f(C | K, signature::MATRIX)],
        [
            "Rangen til en matrise: antall lineært uavhengige rader.",
            "Rangen til ei matrise: talet på lineært uavhengige rader.",
            "The rank of a matrix: the number of linearly independent rows.",
        ],
        &[ex(C | K, "Rang([[1, 2], [2, 4]])").gives("= 1")],
    ),
    command(
        Category::Algebra,
        &["Trappeform", "ReducedRowEchelon"],
        &[f(C | K, signature::MATRIX)],
        [
            "Redusert trappeform med Gauss–Jordan. Løs(matrise) løser systemet med denne totalmatrisen.",
            "Redusert trappeform med Gauss–Jordan. Løs(matrise) løyser systemet med denne totalmatrisa.",
            "Reduced row echelon form by Gauss–Jordan. Solve(matrix) solves the system with this augmented matrix.",
        ],
        &[ex(C | K, "Trappeform([[1, 1, 3], [1, -1, 1]])").gives("= [[1, 0, 2], [0, 1, 1]]"), ex(C | K, "Løs([[1, 2], [3, 4]] x = [[5], [11]]; x)").gives("→ x = [[1], [2]]")],
    )
    .hidden(&["RREF", "ReducedRowEchelonForm"]),
    command(
        Category::Algebra,
        &["Identitet", "Identity"],
        &[f(C | K, signature::NUMBER)],
        [
            "Identitetsmatrisen med n rader og kolonner.",
            "Identitetsmatrisa med n rader og kolonnar.",
            "The identity matrix with n rows and columns.",
        ],
        &[ex(C | K, "Identitet(3)").gives("= [[1, 0, 0], [0, 1, 0], [0, 0, 1]]")],
    ),
    command(
        Category::Functions,
        &["LøsODE", "SolveODE"],
        &[
            f(C | K, &["Differensiallikning"]),
            f(SYM, signature::ODE),
            f(SYM, &["Differensiallikning", "Betingelse", "Betingelse"]),
        ],
        [
            "Løser en differensiallikning eksakt: separabel eller lineær av første orden, eller lineær av andre orden med konstante koeffisienter. Skriv den deriverte y', y'' eller dy/dx, og gi startverdier som y(0) = 3.",
            "Løyser ei differensiallikning eksakt: separabel eller lineær av første orden, eller lineær av andre orden med konstante koeffisientar. Skriv den deriverte y', y'' eller dy/dx, og gi startverdiar som y(0) = 3.",
            "Solves a differential equation exactly: separable or linear of first order, or linear of second order with constant coefficients. Write the derivative as y', y'' or dy/dx, and give initial values such as y(0) = 3.",
        ],
        &[
            ex(SYM, "LøsODE(y' = 2y, y(0) = 3)").gives("→ y = 3*e^(2*x)"),
            ex(SYM, "LøsODE(y'' + y = 0, y(0) = 0, y'(0) = 1)").gives("→ y = sin(x)"),
            ex(C | K, "LøsODE(y' = 0.2 y*(1 - y/100))").gives("→ y = 100/(C_1*e^(-0.2*x) + 1) ∨ y = 0"),
        ],
    )
    .hidden(&["Losode", "LøysODE"]),
    command(
        Category::Functions,
        &["NLøsODE", "NSolveODE"],
        &[
            f(KF, &["f(x, y)", "x0", "y0"]),
            f(KF, &["f(x, y)", "x0", "y0", "Slutt"]),
            f(KF, &["f(x, y)", "Punkt"]),
        ],
        [
            "Tegner løsningen av y' = f(x, y) gjennom et startpunkt, regnet ut numerisk (Runge–Kutta). Uten sluttverdi følges kurven begge veier over hele utsnittet. Med sluttverdi blir løsningen en kurve (et sted) som du kan sette punkter på og skjære med andre objekter; punktene er ujevnt fordelt, tettest der kurven krummer.",
            "Teiknar løysinga av y' = f(x, y) gjennom eit startpunkt, rekna ut numerisk (Runge–Kutta). Utan sluttverdi blir kurva følgd begge vegar over heile utsnittet. Med sluttverdi blir løysinga ei kurve (eit stad) du kan setje punkt på og skjere med andre objekt; punkta er ujamt fordelte, tettast der kurva krummar.",
            "Draws the solution of y' = f(x, y) through a starting point, computed numerically (Runge–Kutta). Without an end value the curve is followed both ways across the view. With an end value the solution becomes a curve (a locus) you can put points on and intersect with other objects; its points are unevenly spaced, densest where the curve bends.",
        ],
        &[
            ex(KF, "NLøsODE(y' = x - y; 0, 1)").gives("→ kurve1 = NLøsODE(y' = x - y; 0, 1)"),
            ex(KF, "NLøsODE(y' = y*(1 - y/5); 0, 1, 10)").gives("→ sted1 = NLøsODE(y' = y*(1 - y/5); 0, 1, 10)"),
            with(&["A = (0, 1)"], "NLøsODE(y' = x - y; A)").gives("→ kurve1 = NLøsODE(y' = x - y; A)"),
        ],
    )
    .hidden(&["NLøysODE"]),
    command(
        Category::Functions,
        &["Retningsfelt", "SlopeField"],
        &[f(KF, &["f(x, y)"]), f(KF, &["f(x, y)", "Antall"])],
        [
            "Tegner retningsfeltet til y' = f(x, y): en kort strek med stigningen f i hvert punkt i et rutenett.",
            "Teiknar retningsfeltet til y' = f(x, y): ein kort strek med stigninga f i kvart punkt i eit rutenett.",
            "Draws the slope field of y' = f(x, y): a short dash with slope f at each point of a grid.",
        ],
        &[ex(KF, "Retningsfelt(y' = x - y)").gives("→ kurve1 = Retningsfelt(y' = x - y)"), ex(KF, "Retningsfelt(x/y, 15)").gives("→ kurve1 = Retningsfelt(x/y, 15)")],
    ),
    command(
        Category::Functions,
        &["Taylor", "TaylorPolynomial", "Taylorpolynom"],
        &[f(SYM, signature::TAYLOR), f(SYM, &["Funksjon", "Punkt", "Orden"])],
        [
            "Taylorpolynomet til en funksjon om et punkt, eksakt, opp til oppgitt orden.",
            "Taylorpolynomet til ein funksjon om eit punkt, eksakt, opp til oppgjeven orden.",
            "The exact Taylor polynomial of a function about a point, up to the given order.",
        ],
        &[ex(SYM, "Taylor(sin(x); x, 0, 5)").gives("= x - x^3/6 + x^5/120"), ex(SYM, "Taylor(ln(x); 1, 3)").gives("= x - 1 - (x - 1)^2/2 + (x - 1)^3/3")],
    ),
    command(
        Category::Lists,
        &["Rekke", "Series"],
        &[f(SYM, signature::SERIES)],
        [
            "Summen av en rekke, også uendelig. En geometrisk rekke med bokstav som kvotient får konvergensvilkåret med.",
            "Summen av ei rekkje, òg uendeleg. Ei geometrisk rekkje med bokstav som kvotient får konvergensvilkåret med.",
            "The sum of a series, also infinite. A geometric series with a symbolic ratio states when it converges.",
        ],
        &[ex(SYM, "Rekke(1/2^k; k, 1, ∞)").gives("= 1"), ex(C | K, "Rekke(r^k; k, 0, ∞)").gives("= -1/(r - 1) gjelder når |r| < 1")],
    )
    .hidden(&["Rekkje"]),
    command(
        Category::Lists,
        &["AritmetiskLedd", "ArithmeticTerm"],
        &[f(SYM, signature::ARITHMETIC)],
        [
            "Ledd nummer n i en aritmetisk følge med første ledd a1 og differanse d.",
            "Ledd nummer n i ei aritmetisk følgje med første ledd a1 og differanse d.",
            "Term number n of an arithmetic sequence with first term a1 and difference d.",
        ],
        &[ex(SYM, "AritmetiskLedd(2, 3, 10)").gives("= 29")],
    ),
    command(
        Category::Lists,
        &["AritmetiskSum", "ArithmeticSum"],
        &[f(SYM, signature::ARITHMETIC)],
        [
            "Summen av de n første leddene i en aritmetisk rekke.",
            "Summen av dei n første ledda i ei aritmetisk rekkje.",
            "The sum of the first n terms of an arithmetic series.",
        ],
        &[ex(SYM, "AritmetiskSum(2, 3, 10)").gives("= 155"), ex(C | K, "AritmetiskSum(1, 1, n)").gives("= n*(n + 1)/2")],
    ),
    command(
        Category::Lists,
        &["GeometriskLedd", "GeometricTerm"],
        &[f(SYM, signature::GEOMETRIC)],
        [
            "Ledd nummer n i en geometrisk følge med første ledd a1 og kvotient k.",
            "Ledd nummer n i ei geometrisk følgje med første ledd a1 og kvotient k.",
            "Term number n of a geometric sequence with first term a1 and ratio k.",
        ],
        &[ex(SYM, "GeometriskLedd(3, 2, 5)").gives("= 48")],
    )
    .terms(&["rente", "renter", "rentesrente", "sparing", "interest", "savings"]),
    command(
        Category::Lists,
        &["GeometriskSum", "GeometricSum"],
        &[f(SYM, signature::GEOMETRIC)],
        [
            "Summen av de n første leddene i en geometrisk rekke; med n = ∞ summen når |k| < 1.",
            "Summen av dei n første ledda i ei geometrisk rekkje; med n = ∞ summen når |k| < 1.",
            "The sum of the first n terms of a geometric series; with n = ∞ the sum when |k| < 1.",
        ],
        &[ex(SYM, "GeometriskSum(1, 2, 10)").gives("= 1023"), ex(SYM, "GeometriskSum(1, 1/2, ∞)").gives("= 2"), ex(C | K, "GeometriskSum(a, k, n)").gives("= (a*k^n - a)/(k - 1) gjelder når k ≠ 1")],
    )
    .terms(&["rente", "renter", "lån", "annuitet", "annuitetslån", "sparing", "interest", "loan", "savings"]),
    command(
        Category::Algebra,
        &["Standardform", "ScientificNotation"],
        &[f(SYM, signature::STANDARD_FORM)],
        [
            "Skriver et tall på standardform a·10^n med 1 ≤ |a| < 10. Uten antall siffer må tallet ha endelig mange siffer; med antall siffer rundes tallet først: Standardform(123456; 3) er 1.23*10^5.",
            "Skriv eit tal på standardform a·10^n med 1 ≤ |a| < 10. Utan tal på siffer må talet ha endeleg mange siffer; med tal på siffer blir talet runda først: Standardform(123456; 3) er 1.23*10^5.",
            "Writes a number in scientific notation a·10^n with 1 ≤ |a| < 10. Without a number of digits the number must have finitely many digits; with one the number is rounded first: ScientificNotation(123456; 3) is 1.23*10^5.",
        ],
        &[ex(SYM, "Standardform(0.000023)").gives("= 2.3*10^-5"), ex(SYM, "Standardform(123456; 3)").gives("≈ 1.23*10^5")],
    )
    .terms(&["tierpotens", "vitenskapelig notasjon", "scientific notation", "eksponentiell"]),
    command(
        Category::Algebra,
        &["Prosent", "Percent"],
        &[f(SYM, signature::PERCENT)],
        [
            "Så mange prosent av en helhet: Prosent(20, 500) er 100.",
            "Så mange prosent av ein heilskap: Prosent(20, 500) er 100.",
            "That percentage of a whole: Percent(20, 500) is 100.",
        ],
        &[ex(SYM, "Prosent(20, 500)").gives("= 100")],
    ),
    command(
        Category::Algebra,
        &["Vekstfaktor", "GrowthFactor"],
        &[f(SYM, signature::GROWTH_FACTOR)],
        [
            "Vekstfaktoren for en endring i prosent; negativ prosent er en nedgang.",
            "Vekstfaktoren for ei endring i prosent; negativ prosent er ein nedgang.",
            "The growth factor of a percentage change; a negative percentage is a decrease.",
        ],
        &[ex(SYM, "Vekstfaktor(-15)").gives("= 0.85")],
    )
    .terms(&["rente", "renter", "rentesrente", "lån", "sparing", "interest", "loan", "savings"]),
    command(
        Category::Algebra,
        &["ProsentFraVekstfaktor", "PercentFromFactor"],
        &[f(SYM, signature::PERCENT_FROM_FACTOR)],
        [
            "Endringen i prosent som svarer til en vekstfaktor.",
            "Endringa i prosent som svarer til ein vekstfaktor.",
            "The percentage change that matches a growth factor.",
        ],
        &[ex(SYM, "ProsentFraVekstfaktor(0.85)").gives("= -15")],
    ),
    command(
        Category::Algebra,
        &["Prosentendring", "PercentChange"],
        &[f(SYM, signature::PERCENT_CHANGE)],
        [
            "Endringen i prosent fra en gammel til en ny verdi.",
            "Endringa i prosent frå ein gammal til ein ny verdi.",
            "The change in percent from an old value to a new one.",
        ],
        &[ex(SYM, "Prosentendring(80, 100)").gives("= 25")],
    ),
];
