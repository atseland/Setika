//! Funksjoner.

use super::*;

const PARABOLA: &[&str] = &["f(x) = x^2 - 4"];
const CUBIC: &[&str] = &["f(x) = x^3 - 3x"];
/// Definisjonsmengden hører til funksjonen.
const DOMAIN: &[&str] = &["f(x) := x^3, -1 <= x <= 2"];

pub(super) const ENTRIES: &[Entry] = &[
    command(
        Category::Functions,
        &["Deriver", "Derivative", "Derivert"],
        &[f(SYM, &["Funksjon"]), f(SYM, &["Funksjon", "Variabel"]), f(SYM, signature::DERIVATIVE)],
        [
            "Finner den deriverte av en funksjon eller et uttrykk, også av høyere orden.",
            "Finn den deriverte av ein funksjon eller eit uttrykk, òg av høgare orden.",
            "Finds the derivative of a function or expression, also of higher order.",
        ],
        &[ex(SYM, "Deriver(x^3 - 2x)").gives("= 3*x^2 - 2"), ex(SYM, "Deriver(sin(t)^2; t, 2)").gives("= 2*cos(t)^2 - 2*sin(t)^2")],
    ),
    command(
        Category::Functions,
        &["Integral", "Integrate", "Integrer"],
        &[
            f(SYM, &["Funksjon"]),
            f(SYM, &["Funksjon", "Variabel"]),
            f(SYM, &["Funksjon", "Fra", "Til"]),
            f(SYM, signature::INTEGRAL),
        ],
        [
            "Finner en antiderivert eller et bestemt integral. For delt forskrift skjøtes delene med én konstant per sammenhengende intervall.",
            "Finn ein antiderivert eller eit bestemt integral. For delt forskrift blir delane skøytte med éin konstant per samanhengande intervall.",
            "Finds an antiderivative or a definite integral. Piecewise primitives share one constant per connected interval.",
        ],
        &[ex(SYM, "Integral(3x^2)").gives("= x^3"), ex(SYM, "Integral(x^2; x, 0, 3)").gives("= 9")],
    ),
    command(
        Category::Functions,
        &["IntegralMellom", "IntegralBetween"],
        &[f(SYM, signature::BETWEEN), f(SYM, &["Funksjon", "Funksjon", "Variabel", "Fra", "Til"])],
        [
            "Integralet av differansen mellom to funksjoner fra a til b, med fortegn. IntegralMellom(f, g; a, b) gir det samme som Integral(f - g; a, b).",
            "Integralet av differansen mellom to funksjonar frå a til b, med forteikn. IntegralMellom(f, g; a, b) gir det same som Integral(f - g; a, b).",
            "The integral of the difference between two functions from a to b, with sign. IntegralBetween(f, g; a, b) gives the same as Integral(f - g; a, b).",
        ],
        &[
            ex(SYM, "IntegralMellom(x + 2, x^2; -1, 2)").gives("= 9/2"),
            with(PARABOLA, "IntegralMellom(0, f; -2, 2)").gives("= 32/3"),
        ],
    )
    .terms(&["areal", "mellom", "grafer", "integral", "area", "between", "graphs"]),
    command(
        Category::Functions,
        &["NedreTrappesum", "LowerSum", "SumUnder"],
        &[f(SYM, signature::STEP_SUM)],
        [
            "Nedre trappesum: summen av n like brede rektangler mellom a og b, med minste verdi i hver del som høyde. Skriv NedreTrappesum(f; a, b, n) eller SumUnder(f; a, b, n).",
            "Nedre trappesum: summen av n like breie rektanglar mellom a og b, med minste verdi i kvar del som høgd. Skriv NedreTrappesum(f; a, b, n) eller SumUnder(f; a, b, n).",
            "The lower step sum: the sum of n equally wide rectangles between a and b, with the smallest value in each part as height. Write LowerSum(f; a, b, n).",
        ],
        &[ex(SYM, "NedreTrappesum(x^2; 0, 4, 4)").gives("= 14"), with(PARABOLA, "NedreTrappesum(f; 3, 7, 4)").gives("= 70")],
    )
    .terms(&["rektangler", "riemann", "areal", "integral", "rectangles", "area"]),
    command(
        Category::Functions,
        &["ØvreTrappesum", "UpperSum", "OvreTrappesum"],
        &[f(SYM, signature::STEP_SUM)],
        [
            "Øvre trappesum: summen av n like brede rektangler mellom a og b, med største verdi i hver del som høyde. Skriv ØvreTrappesum(f; a, b, n).",
            "Øvre trappesum: summen av n like breie rektanglar mellom a og b, med største verdi i kvar del som høgd. Skriv ØvreTrappesum(f; a, b, n).",
            "The upper step sum: the sum of n equally wide rectangles between a and b, with the largest value in each part as height. Write UpperSum(f; a, b, n).",
        ],
        &[ex(SYM, "ØvreTrappesum(x^2; 0, 4, 4)").gives("= 30"), with(PARABOLA, "ØvreTrappesum(f; 3, 7, 4)").gives("= 110")],
    )
    .terms(&["rektangler", "riemann", "areal", "integral", "rectangles", "area"]),
    command(
        Category::Functions,
        &["Trapesmetoden", "TrapezoidalRule", "Trapessum"],
        &[f(SYM, signature::STEP_SUM)],
        [
            "Trapesmetoden: tilnærmer integralet fra a til b med n like brede trapeser. Skriv Trapesmetoden(f; a, b, n).",
            "Trapesmetoden: tilnærmar integralet frå a til b med n like breie trapesar. Skriv Trapesmetoden(f; a, b, n).",
            "The trapezoidal rule: approximates the integral from a to b with n equally wide trapezoids. Write TrapezoidalRule(f; a, b, n).",
        ],
        &[ex(SYM, "Trapesmetoden(x^2; 0, 4, 4)").gives("= 22"), with(PARABOLA, "Trapesmetoden(f; 3, 7, 4)").gives("= 90")],
    )
    .terms(&["trapes", "areal", "integral", "numerisk", "trapezoid", "area"]),
    command(
        Category::Functions,
        &["Grense", "Limit", "Grenseverdi"],
        &[f(SYM, &["Funksjon", "Verdi"]), f(SYM, signature::LIMIT)],
        [
            "Finner grenseverdien når variabelen nærmer seg en verdi. Fjerde argument er + for grensen ovenfra eller - for grensen nedenfra; utelat det for tosidig grense.",
            "Finn grenseverdien når variabelen nærmar seg ein verdi. Fjerde argument er + for grensa ovanfrå eller - for grensa nedanfrå; utelat det for tosidig grense.",
            "Finds the limit as the variable approaches a value. The fourth argument is + for the limit from above or - for the limit from below; leave it out for a two-sided limit.",
        ],
        &[
            ex(SYM, "Grense(sin(x)/x; x, 0)").gives("= 1"),
            ex(SYM, "Grense((2x + 1)/(x - 3); x, uendelig)").gives("= 2"),
            ex(SYM, "Grense(abs(x)/x; x, 0, +)").gives("= 1"),
        ],
    ),
    command(
        Category::Functions,
        &["Nullpunkt", "Zeros"],
        &[f(SYM, signature::FUNCTION), f(C | K, &["Funksjon", "Variabel"])],
        [
            "Finner nullpunktene til en funksjon.",
            "Finn nullpunkta til ein funksjon.",
            "Finds the zeros of a function.",
        ],
        &[with(PARABOLA, "Nullpunkt(f)").gives("→ A = (-2, 0)\n→ B = (2, 0)"), ex(SYM, "Nullpunkt(x^2 - 2)").gives("→ x = -sqrt(2) ∨ x = sqrt(2)"), with(PARABOLA, "N = Nullpunkt(f)").gives("→ N = (-2, 0)\n→ A = (2, 0)")],
    ),
    command(
        Category::Functions,
        &["Ekstremalpunkt", "Extremum"],
        &[f(SYM, signature::FUNCTION), f(C | K, &["Funksjon", "Variabel"])],
        [
            "Finner lokale topp- og bunnpunkter i det indre av definisjonsmengden. Bruk Maks eller Min for å ta med lukkede endepunkter.",
            "Finn lokale topp- og botnpunkt i det indre av definisjonsmengda. Bruk Maks eller Min for å ta med lukka endepunkt.",
            "Finds local maxima and minima inside the domain. Use Max or Min to include closed endpoints.",
        ],
        &[
            with(CUBIC, "Ekstremalpunkt(f)").gives("→ {Toppunkt = (-1, 2), Bunnpunkt = (1, -2)}\n→ A = (-1, 2)\n→ B = (1, -2)"),
            ex(C | K, "Ekstremalpunkt(x^2 - 4x + 1)").gives("→ {Bunnpunkt = (2, -3)}"),
            with(&["f(x) := x^2, -1 <= x <= 2"], "Ekstremalpunkt(f)").gives("→ {Bunnpunkt = (0, 0)}\n→ A = (0, 0)"),
        ],
    )
    .terms(&[
        "domene", "domain", "toppunkt", "bunnpunkt", "botnpunkt", "maksimum", "minimum", "maximum",
    ]),
    command(
        Category::Functions,
        &["Toppunkt", "LocalMaximum"],
        &[f(SYM, signature::FUNCTION), f(C | K, &["Funksjon", "Variabel"])],
        [
            "Finner lokale toppunkter i det indre av definisjonsmengden. Bruk Maks eller Min for å ta med lukkede endepunkter.",
            "Finn lokale toppunkt i det indre av definisjonsmengda. Bruk Maks eller Min for å ta med lukka endepunkt.",
            "Finds local maxima inside the domain. Use Max or Min to include closed endpoints.",
        ],
        &[
            ex(SYM, "Toppunkt(x^3 - 3x)").gives("= {(-1, 2)}"),
            with(CUBIC, "T = Toppunkt(f)").gives("→ T = (-1, 2)"),
            with(DOMAIN, "Toppunkt(f)").gives("= {}"),
        ],
    )
    .terms(&["domene", "domain"]),
    command(
        Category::Functions,
        &["Bunnpunkt", "LocalMinimum"],
        &[f(SYM, signature::FUNCTION), f(C | K, &["Funksjon", "Variabel"])],
        [
            "Finner lokale bunnpunkter i det indre av definisjonsmengden. Bruk Maks eller Min for å ta med lukkede endepunkter.",
            "Finn lokale botnpunkt i det indre av definisjonsmengda. Bruk Maks eller Min for å ta med lukka endepunkt.",
            "Finds local minima inside the domain. Use Max or Min to include closed endpoints.",
        ],
        &[
            ex(SYM, "Bunnpunkt(x^3 - 3x)").gives("= {(1, -2)}"),
            with(CUBIC, "B = Bunnpunkt(f)").gives("→ B = (1, -2)"),
            with(DOMAIN, "Bunnpunkt(f)").gives("= {}"),
        ],
    )
    .hidden(&["Botnpunkt"])
    .terms(&["domene", "domain"]),
    command(
        Category::Functions,
        &["Terrassepunkt", "StationaryInflection"],
        &[f(SYM, signature::FUNCTION), f(C | K, &["Funksjon", "Variabel"])],
        [
            "Finner terrassepunktene til en funksjon: der den deriverte er null uten å skifte fortegn, som x^3 i origo.",
            "Finn terrassepunkta til ein funksjon: der den deriverte er null utan å skifte forteikn, som x^3 i origo.",
            "Finds the stationary inflection points of a function: where the derivative is zero without changing sign, like x^3 at the origin.",
        ],
        &[
            ex(SYM, "Terrassepunkt(x^3)").gives("= {(0, 0)}"),
            with(&["f(x) := x^3 + 1"], "T = Terrassepunkt(f)").gives("→ T = (0, 1)"),
        ],
    ),
    command(
        Category::Functions,
        &["Vendepunkt", "InflectionPoint"],
        &[f(SYM, signature::FUNCTION), f(SYM, &["Funksjon", "Variabel"])],
        [
            "Finner punktene der grafen skifter krumning.",
            "Finn punkta der grafen skiftar krumming.",
            "Finds the points where the graph changes its curvature.",
        ],
        &[
            ex(SYM, "Vendepunkt(x^3 - 3x^2)").gives("= {(1, -2)}"),
            with(CUBIC, "V = Vendepunkt(f)").gives("→ V = (0, 0)"),
        ],
    ),
    command(
        Category::Functions,
        &["Tangent"],
        &[
            f(SYM, signature::TANGENT),
            f(KF, &["Punkt", "Sirkel"]),
            f(KF, &["Punkt", "Sirkel", "Nummer"]),
            f(KF, &["Punkt", "Kjeglesnitt"]),
        ],
        [
            "Tangenten til en graf ved en x-verdi, eller tangentene fra eller i et punkt til en sirkel eller et kjeglesnitt.",
            "Tangenten til ein graf ved ein x-verdi, eller tangentane frå eller i eit punkt til ein sirkel eller eit kjeglesnitt.",
            "The tangent to a graph at an x value, or the tangents from or at a point to a circle or conic.",
        ],
        &[
            ex(SYM, "Tangent(2, x^2)").gives("→ l: y = 4*x - 4"),
            with(&["M = (0, 0)", "c = Sirkel(M, 2)", "P = (4, 0)"], "Tangent(P, c)").gives("→ y = sqrt(3)*x/3 - 4*sqrt(3)/3 ∨ y = 4*sqrt(3)/3 - sqrt(3)*x/3\n→ l: y = sqrt(3)*x/3 - 4*sqrt(3)/3\n≈ l: y = 0.577x - 2.309\n→ m: y = 4*sqrt(3)/3 - sqrt(3)*x/3\n≈ m: y = -0.577x + 2.309"),
            with(POLE, "Tangent(P, k)").gives("→ y = 2*sqrt(181)*x/39 + 16*x/39 - 16*sqrt(181)/39 - 50/39 ∨ y = -2*sqrt(181)*x/39 + 16*x/39 + 16*sqrt(181)/39 - 50/39\n→ l: y = 2*sqrt(181)*x/39 + 16*x/39 - 16*sqrt(181)/39 - 50/39\n≈ l: y = 1.1x - 6.801\n→ m: y = -2*sqrt(181)*x/39 + 16*x/39 + 16*sqrt(181)/39 - 50/39\n≈ m: y = -0.28x + 4.237"),
        ],
    ),
    command(
        Category::Functions,
        &["SkjæringYAkse", "YIntercept"],
        &[f(KF, &["Funksjon"])],
        [
            "Punktet der grafen skjærer y-aksen.",
            "Punktet der grafen skjer y-aksen.",
            "The point where the graph crosses the y-axis.",
        ],
        &[with(PARABOLA, "SkjæringYAkse(f)").gives("→ A = (0, -4)")],
    )
    .hidden(&["SkjeringYAkse"]),
    command(
        Category::Functions,
        &["GrafSkjæring", "GraphIntersect"],
        &[f(KF, &["Funksjon", "Funksjon", "Nummer", "Fra", "Til"])],
        [
            "Skjæringspunkt nummer n mellom to grafer i et intervall.",
            "Skjeringspunkt nummer n mellom to grafar i eit intervall.",
            "Intersection number n of two graphs within an interval.",
        ],
        &[with(TWO_GRAPHS, "GrafSkjæring(f, g, 1, -10, 10)").gives("→ A = (-2, 0)")],
    )
    .hidden(&["GrafSkjering"]),
    command(
        Category::Functions,
        &["Kurve", "Curve"],
        &[
            f(KF, &["x(t)", "y(t)", "Parameter", "Fra", "Til"]),
            f(KF, &["x(t)", "y(t)", "z(t)", "Parameter", "Fra", "Til"]),
        ],
        [
            "En parameterkurve i planet eller i rommet. c(2) gir punktet og c'(t) den deriverte vektoren.",
            "Ein parameterkurve i planet eller i rommet. c(2) gir punktet og c'(t) den deriverte vektoren.",
            "A parametric curve in the plane or in space. c(2) gives the point and c'(t) the derivative vector.",
        ],
        &[
            ex(KF, "Kurve(3cos(t), 2sin(t), t, 0, 2pi)").gives("→ kurve1 = Kurve(3*cos(t), 2*sin(t), t, 0, 2*π)"),
            ex(KF, "Kurve(cos(t), sin(t), t/4, t, 0, 4pi)"),
        ],
    ),
    function(
        Category::Functions,
        &["sin"],
        ANGLE,
        ["Sinus til en vinkel.", "Sinus til ein vinkel.", "The sine of an angle."],
        &[ex(ALL, "sin(pi/6)").gives("= 1/2"), ex(SYM, "sin(30°)").gives("= 1/2")],
    )
    .terms(&["grader", "gradar", "degrees", "radianer", "radianar", "radians", "periode", "period"]),
    function(
        Category::Functions,
        &["cos"],
        ANGLE,
        ["Cosinus til en vinkel.", "Cosinus til ein vinkel.", "The cosine of an angle."],
        &[ex(ALL, "cos(pi/3)").gives("= 1/2"), ex(SYM, "cos(60°)").gives("= 1/2")],
    )
    .terms(&["grader", "gradar", "degrees", "radianer", "radianar", "radians", "periode", "period"]),
    function(
        Category::Functions,
        &["tan"],
        ANGLE,
        ["Tangens til en vinkel.", "Tangens til ein vinkel.", "The tangent of an angle."],
        &[ex(ALL, "tan(pi/4)").gives("= 1"), ex(SYM, "tan(45°)").gives("= 1")],
    )
    .terms(&["grader", "gradar", "degrees", "radianer", "radianar", "radians", "periode", "period"]),
    function(
        Category::Functions,
        &["cot"],
        ANGLE,
        ["Cotangens til en vinkel.", "Cotangens til ein vinkel.", "The cotangent of an angle."],
        &[ex(ALL, "cot(pi/4)").gives("= 1")],
    ),
    function(
        Category::Functions,
        &["sec"],
        ANGLE,
        ["Sekans, 1 delt på cosinus.", "Sekans, 1 delt på cosinus.", "Secant, 1 over cosine."],
        &[ex(ALL, "sec(pi/3)").gives("= 2")],
    ),
    function(
        Category::Functions,
        &["csc"],
        ANGLE,
        ["Kosekans, 1 delt på sinus.", "Kosekans, 1 delt på sinus.", "Cosecant, 1 over sine."],
        &[ex(ALL, "csc(pi/6)").gives("= 2")],
    ),
    function(
        Category::Functions,
        &["asin", "arcsin"],
        NUMBER,
        [
            "Vinkelen som har den gitte sinusverdien.",
            "Vinkelen som har den gitte sinusverdien.",
            "The angle with the given sine.",
        ],
        &[ex(ALL, "asin(0.5)").gives("≈ 0.524")],
    )
    .terms(&["grader", "gradar", "degrees", "radianer", "radianar", "radians"]),
    function(
        Category::Functions,
        &["acos", "arccos"],
        NUMBER,
        [
            "Vinkelen som har den gitte cosinusverdien.",
            "Vinkelen som har den gitte cosinusverdien.",
            "The angle with the given cosine.",
        ],
        &[ex(ALL, "acos(0.5)").gives("≈ 1.047")],
    )
    .terms(&["grader", "gradar", "degrees", "radianer", "radianar", "radians"]),
    function(
        Category::Functions,
        &["atan", "arctan"],
        NUMBER,
        [
            "Vinkelen som har den gitte tangensverdien.",
            "Vinkelen som har den gitte tangensverdien.",
            "The angle with the given tangent.",
        ],
        &[ex(ALL, "atan(1)").gives("= π/4")],
    )
    .terms(&["grader", "gradar", "degrees", "radianer", "radianar", "radians"]),
    function(
        Category::Functions,
        &["acot"],
        NUMBER,
        [
            "Vinkelen som har den gitte cotangensverdien.",
            "Vinkelen som har den gitte cotangensverdien.",
            "The angle with the given cotangent.",
        ],
        &[ex(ALL, "acot(1)").gives("= π/4")],
    ),
    function(
        Category::Functions,
        &["atan2"],
        &[f(ALL, &["y", "x"])],
        [
            "Retningsvinkelen til punktet (x, y), i riktig kvadrant.",
            "Retningsvinkelen til punktet (x, y), i rett kvadrant.",
            "The direction angle of the point (x, y), in the correct quadrant.",
        ],
        &[ex(ALL, "atan2(1, -1)").gives("= 3*π/4")],
    ),
    function(
        Category::Functions,
        &["sinh"],
        NUMBER,
        ["Hyperbolsk sinus.", "Hyperbolsk sinus.", "Hyperbolic sine."],
        &[ex(ALL, "sinh(1)").gives("= sinh(1)\n≈ 1.175")],
    ),
    function(
        Category::Functions,
        &["cosh"],
        NUMBER,
        ["Hyperbolsk cosinus.", "Hyperbolsk cosinus.", "Hyperbolic cosine."],
        &[ex(ALL, "cosh(1)").gives("= cosh(1)\n≈ 1.543")],
    ),
    function(
        Category::Functions,
        &["tanh"],
        NUMBER,
        ["Hyperbolsk tangens.", "Hyperbolsk tangens.", "Hyperbolic tangent."],
        &[ex(ALL, "tanh(1)").gives("= tanh(1)\n≈ 0.762")],
    ),
    function(
        Category::Functions,
        &["asinh"],
        NUMBER,
        ["Invers hyperbolsk sinus.", "Invers hyperbolsk sinus.", "Inverse hyperbolic sine."],
        &[ex(ALL, "asinh(1)").gives("= asinh(1)\n≈ 0.881")],
    ),
    function(
        Category::Functions,
        &["acosh"],
        NUMBER,
        ["Invers hyperbolsk cosinus.", "Invers hyperbolsk cosinus.", "Inverse hyperbolic cosine."],
        &[ex(ALL, "acosh(2)").gives("= acosh(2)\n≈ 1.317")],
    ),
    function(
        Category::Functions,
        &["atanh"],
        NUMBER,
        ["Invers hyperbolsk tangens.", "Invers hyperbolsk tangens.", "Inverse hyperbolic tangent."],
        &[ex(ALL, "atanh(0.5)").gives("≈ 0.549")],
    ),
    function(
        Category::Functions,
        &["sqrt"],
        NUMBER,
        ["Kvadratroten av et tall.", "Kvadratrota av eit tal.", "The square root of a number."],
        &[ex(ALL, "sqrt(144)").gives("= 12")],
    ),
    function(
        Category::Functions,
        &["cbrt"],
        NUMBER,
        ["Tredjeroten av et tall.", "Tredjerota av eit tal.", "The cube root of a number."],
        &[ex(ALL, "cbrt(27)").gives("= 3")],
    ),
    function(
        Category::Functions,
        &["nroot", "nrot"],
        &[f(ALL, &["Tall", "n"])],
        ["Den n-te roten av et tall.", "Den n-te rota av eit tal.", "The n-th root of a number."],
        &[ex(ALL, "nroot(32, 5)").gives("= 2")],
    ),
    function(
        Category::Functions,
        &["exp"],
        NUMBER,
        ["e opphøyd i et tall.", "e opphøgd i eit tal.", "e raised to a number."],
        &[ex(ALL, "exp(2)").gives("= e^2")],
    ),
    function(
        Category::Functions,
        &["ln"],
        NUMBER,
        [
            "Den naturlige logaritmen, med grunntall e.",
            "Den naturlege logaritmen, med grunntal e.",
            "The natural logarithm, base e.",
        ],
        &[ex(ALL, "ln(e^3)").gives("= 3")],
    ),
    function(
        Category::Functions,
        &["lg", "log10"],
        NUMBER,
        [
            "Briggs logaritme, med grunntall 10.",
            "Briggs logaritme, med grunntal 10.",
            "The common logarithm, base 10.",
        ],
        &[ex(ALL, "lg(1000)").gives("= 3")],
    ),
    function(
        Category::Functions,
        &["log"],
        &[f(ALL, &["Grunntall", "Tall"]), f(ALL, &["Tall"])],
        [
            "Logaritmen med et valgt grunntall. Med ett argument brukes grunntall 10.",
            "Logaritmen med eit valt grunntal. Med eitt argument blir grunntal 10 brukt.",
            "The logarithm to a chosen base. With one argument the base is 10.",
        ],
        &[ex(ALL, "log(2, 8)").gives("= 3")],
    ),
    function(
        Category::Functions,
        &["log2"],
        NUMBER,
        ["Logaritmen med grunntall 2.", "Logaritmen med grunntal 2.", "The logarithm base 2."],
        &[ex(ALL, "log2(64)").gives("= 6")],
    ),
    function(
        Category::Functions,
        &["abs"],
        NUMBER,
        [
            "Absoluttverdien, avstanden fra tallet til null.",
            "Absoluttverdien, avstanden frå talet til null.",
            "The absolute value, the distance from the number to zero.",
        ],
        &[ex(ALL, "abs(-7)").gives("= 7")],
    ),
    function(
        Category::Functions,
        &["erf"],
        NUMBER,
        [
            "Feilfunksjonen, 2/√π ganger integralet av e^(-t^2) fra 0 til x.",
            "Feilfunksjonen, 2/√π gonger integralet av e^(-t^2) frå 0 til x.",
            "The error function, 2/√π times the integral of e^(-t^2) from 0 to x.",
        ],
        &[ex(ALL, "erf(1)").gives("= erf(1)\n≈ 0.843"), ex(SYM, "Deriver(erf(x))").gives("= 2*e^-x^2/sqrt(π)")],
    )
    .terms(&["feilfunksjon", "error function", "normalfordeling"]),
    function(
        Category::Functions,
        &["floor"],
        NUMBER,
        [
            "Runder ned til nærmeste hele tall.",
            "Rundar ned til næraste heile tal.",
            "Rounds down to the nearest integer.",
        ],
        &[ex(ALL, "floor(3.7)").gives("= 3")],
    ),
    function(
        Category::Functions,
        &["ceil"],
        NUMBER,
        [
            "Runder opp til nærmeste hele tall.",
            "Rundar opp til næraste heile tal.",
            "Rounds up to the nearest integer.",
        ],
        &[ex(ALL, "ceil(3.2)").gives("= 4")],
    ),
    function(
        Category::Functions,
        &["round"],
        NUMBER,
        [
            "Runder av til nærmeste hele tall.",
            "Rundar av til næraste heile tal.",
            "Rounds to the nearest integer.",
        ],
        &[ex(ALL, "round(2.5)").gives("= 3")],
    ),
    function(
        Category::Functions,
        &["sign"],
        NUMBER,
        [
            "Fortegnet til et tall: −1, 0 eller 1.",
            "Forteiknet til eit tal: −1, 0 eller 1.",
            "The sign of a number: −1, 0 or 1.",
        ],
        &[ex(ALL, "sign(-12)").gives("= -1")],
    ),
    function(
        Category::Functions,
        &["mod"],
        &[f(ALL, &["Tall", "Divisor"])],
        [
            "Resten når et tall deles på et annet.",
            "Resten når eit tal blir delt på eit anna.",
            "The remainder when one number is divided by another.",
        ],
        &[ex(ALL, "mod(17, 5)").gives("= 2")],
    ),
    function(
        Category::Functions,
        &["gcd"],
        &[f(C | K, &["Heltall", "Heltall"])],
        [
            "Største felles divisor av hele tall.",
            "Største felles divisor av heile tal.",
            "The greatest common divisor of integers.",
        ],
        &[ex(C | K, "gcd(84, 36)").gives("= 12")],
    ),
    function(
        Category::Functions,
        &["lcm"],
        &[f(C | K, &["Heltall", "Heltall"])],
        [
            "Minste felles multiplum av hele tall.",
            "Minste felles multiplum av heile tal.",
            "The least common multiple of integers.",
        ],
        &[ex(C | K, "lcm(4, 6)").gives("= 12")],
    ),
];
