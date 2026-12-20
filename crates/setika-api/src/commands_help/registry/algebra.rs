//! Algebra.

use super::*;

pub(super) const ENTRIES: &[Entry] = &[
    command(
        Category::Algebra,
        &["Løs", "Solve", "NLøs", "NSolve"],
        &[
            f(SYM, signature::SOLVE),
            f(SYM, &["Likning"]),
            f(SYM, &["Likning", "Antakelse"]),
            f(C | K, &["Matrise"]),
        ],
        [
            "Løser en likning, en ulikhet eller et system. NLøs er et annet navn på samme kommando. Når eksakt løsning mangler, søker Løs numerisk og merker tilnærminger med ≈; et søk uten treff er ikke bevis for at det ikke finnes løsninger. En betingelse som v > 0 eller 0 <= x <= 2π avgrenser svaret. Ukjente skrives etter semikolon.",
            "Løyser ei likning, ein ulikskap eller eit system. NLøs er eit anna namn på same kommando. Når eksakt løysing manglar, søkjer Løys numerisk og merkjer tilnærmingar med ≈; eit søk utan treff er ikkje prov for at det ikkje finst løysingar. Eit vilkår som v > 0 eller 0 <= x <= 2π avgrensar svaret. Ukjende skrivast etter semikolon.",
            "Solves an equation, inequality or system. NSolve is another name for the same command. When an exact solution is unavailable, Solve searches numerically and marks approximations with ≈; a search that finds nothing does not prove there are no solutions. A condition such as v > 0 or 0 <= x <= 2π narrows the answer. Unknowns go after a semicolon.",
        ],
        &[
            ex(SYM, "Løs(x^2 - 5x + 6 = 0)").gives("→ x = 2 ∨ x = 3"),
            ex(SYM, "Løs(sin(x) = 1/2, 0 <= x <= 2π)").gives("→ x = π/6 ∨ x = 5*π/6"),
            ex(SYM, "Løs(cos(x) = x)").gives("≈ x = 0.739"),
        ],
    )
    .hidden(&["Los", "NLos", "Løys", "NLøys"])
    .terms(&["omvendt funksjon", "invers funksjon", "inverse function", "omvendt"]),
    command(
        Category::Algebra,
        &["Forenkle", "Simplify"],
        &[f(SYM, signature::EXPRESSION)],
        [
            "Skriver et uttrykk på en enklere form.",
            "Skriv eit uttrykk på ei enklare form.",
            "Rewrites an expression in a simpler form.",
        ],
        &[ex(SYM, "Forenkle((x^2 - 1)/(x - 1))").gives("= x + 1"), ex(SYM, "Forenkle(sqrt(50))").gives("= 5*sqrt(2)")],
    ),
    command(
        Category::Algebra,
        &["Utvid", "Expand"],
        &[f(SYM, signature::EXPRESSION)],
        [
            "Ganger ut parenteser og samler like ledd.",
            "Gongar ut parentesar og samlar like ledd.",
            "Multiplies out brackets and collects like terms.",
        ],
        &[ex(SYM, "Utvid((x + 2)^3)").gives("= x^3 + 6*x^2 + 12*x + 8"), ex(C | K, "Utvid((a - b)(a + b))").gives("= a^2 - b^2")],
    ),
    command(
        Category::Algebra,
        &["CFaktoriser", "CFactor"],
        &[f(SYM, signature::EXPRESSION)],
        [
            "Faktoriserer også med komplekse røtter.",
            "Faktoriserer òg med komplekse røter.",
            "Factors using complex roots as well.",
        ],
        &[ex(SYM, "CFaktoriser(x^2 + 1)").gives("= (x - i)*(x + i)")],
    ),
    command(
        Category::Algebra,
        &["Faktoriser", "Factor"],
        &[f(SYM, signature::EXPRESSION)],
        [
            "Faktoriserer med reelle røtter. Bruk CFaktoriser for komplekse røtter. Heltall deles i primfaktorer.",
            "Faktoriserer med reelle røter. Bruk CFaktoriser for komplekse røter. Heiltal blir delte i primfaktorar.",
            "Factors using real roots. Use CFactor for complex roots. Integers are split into prime factors.",
        ],
        &[ex(SYM, "Faktoriser(x^2 - 9)").gives("= (x - 3)*(x + 3)"), ex(SYM, "Faktoriser(360)").gives("= 2^3*3^2*5")],
    ),
    command(
        Category::Algebra,
        &["Delbrøk", "PartialFractions"],
        &[f(SYM, &["Brøk"]), f(SYM, signature::PARTIAL_FRACTIONS)],
        [
            "Spalter en rasjonal funksjon i en sum av delbrøker.",
            "Spaltar ein rasjonal funksjon i ein sum av delbrøkar.",
            "Splits a rational function into a sum of partial fractions.",
        ],
        &[ex(SYM, "Delbrøk(1/(x^2 - 1))").gives("= -1/(2*(x + 1)) + 1/(2*(x - 1))"), ex(SYM, "Delbrøk((3x + 5)/(x^2 + 3x + 2); x)").gives("= 1/(x + 2) + 2/(x + 1)")],
    ),
    command(
        Category::Algebra,
        &["Bytt", "Substitute"],
        &[f(SYM, signature::SUBSTITUTE)],
        [
            "Setter en verdi eller et annet uttrykk inn for en variabel.",
            "Set ein verdi eller eit anna uttrykk inn for ein variabel.",
            "Puts a value or another expression in place of a variable.",
        ],
        &[ex(SYM, "Bytt(x^2 + 1; x = 3)").gives("= 10"), ex(SYM, "Bytt(a*b + 1; a = 2, b = 5)").gives("= 11")],
    ),
    command(
        Category::Algebra,
        &["Høyreside", "Hoyreside", "Høgreside", "RightSide"],
        &[f(SYM, signature::SIDE), f(SYM, &["Likning"])],
        [
            "Høyresiden av likning nummer n, for eksempel løsning n fra Løs i en rad over ($3). Uten nummer gir én likning høyresiden sin og flere en liste av høyresidene.",
            "Høgresida av likning nummer n, til dømes løysing n frå Løys i ei rad over ($3). Utan nummer gir éi likning høgresida si og fleire ei liste av høgresidene.",
            "The right side of equation number n, for example solution n from Solve in a row above ($3). Without a number, one equation gives its right side and several give a list of right sides.",
        ],
        &[ex(SYM, "Høyreside(Løs(x^2 = 4), 2)").gives("= 2"), ex(SYM, "Høyreside(x + 1 = 3)").gives("= 3")],
    ),
    command(
        Category::Algebra,
        &["Venstreside", "LeftSide"],
        &[f(SYM, signature::SIDE), f(SYM, &["Likning"])],
        [
            "Venstresiden av likning nummer n. Uten nummer gir én likning venstresiden sin og flere en liste av venstresidene.",
            "Venstresida av likning nummer n. Utan nummer gir éi likning venstresida si og fleire ei liste av venstresidene.",
            "The left side of equation number n. Without a number, one equation gives its left side and several give a list of left sides.",
        ],
        &[ex(SYM, "Venstreside(x^2 + 1 = 5)").gives("= x^2 + 1"), ex(SYM, "Venstreside({x + y = 3, x - y = 1}, 2)").gives("= x - y")],
    ),
    constant(
        &["pi", "π"],
        CONSTANT,
        [
            "Tallet pi, forholdet mellom omkretsen og diameteren i en sirkel.",
            "Talet pi, forholdet mellom omkrinsen og diameteren i ein sirkel.",
            "The number pi, the ratio of a circle's circumference to its diameter.",
        ],
        &[ex(ALL, "2*pi*3").gives("= 6*π")],
    ),
    constant(
        &["e"],
        CONSTANT,
        [
            "Eulers tall, grunntallet i den naturlige logaritmen.",
            "Eulers tal, grunntalet i den naturlege logaritmen.",
            "Euler's number, the base of the natural logarithm.",
        ],
        &[ex(ALL, "e^2").gives("= e^2")],
    ),
    constant(
        &["i"],
        IMAGINARY,
        [
            "Den imaginære enheten, der i² er lik −1.",
            "Den imaginære eininga, der i² er lik −1.",
            "The imaginary unit, where i² equals −1.",
        ],
        &[ex(C | K, "(1 + i)^2").gives("= 2*i")],
    ),
    constant(
        &["inf", "infinity", "uendelig", "∞"],
        SYMBOLIC_CONSTANT,
        [
            "Uendelig, brukt blant annet i grenser og integraler.",
            "Uendeleg, brukt mellom anna i grenser og integral.",
            "Infinity, used for instance in limits and integrals.",
        ],
        &[ex(SYM, "Grense(1/x; x, uendelig)").gives("= 0")],
    ),
];
