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
            ex(SYM, "Løs(x^2 - 5x + 6 = 0)"),
            ex(SYM, "Løs(sin(x) = 1/2, 0 <= x <= 2π)"),
            ex(SYM, "Løs(cos(x) = x)"),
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
        &[ex(SYM, "Forenkle((x^2 - 1)/(x - 1))"), ex(SYM, "Forenkle(sqrt(50))")],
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
        &[ex(SYM, "Utvid((x + 2)^3)"), ex(C | K, "Utvid((a - b)(a + b))")],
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
        &[ex(SYM, "CFaktoriser(x^2 + 1)")],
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
        &[ex(SYM, "Faktoriser(x^2 - 9)"), ex(SYM, "Faktoriser(360)")],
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
        &[ex(SYM, "Delbrøk(1/(x^2 - 1))"), ex(SYM, "Delbrøk((3x + 5)/(x^2 + 3x + 2); x)")],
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
        &[ex(SYM, "Bytt(x^2 + 1; x = 3)"), ex(SYM, "Bytt(a*b + 1; a = 2, b = 5)")],
    ),
    constant(
        &["pi", "π"],
        CONSTANT,
        [
            "Tallet pi, forholdet mellom omkretsen og diameteren i en sirkel.",
            "Talet pi, forholdet mellom omkrinsen og diameteren i ein sirkel.",
            "The number pi, the ratio of a circle's circumference to its diameter.",
        ],
        &[ex(ALL, "2*pi*3")],
    ),
    constant(
        &["e"],
        CONSTANT,
        [
            "Eulers tall, grunntallet i den naturlige logaritmen.",
            "Eulers tal, grunntalet i den naturlege logaritmen.",
            "Euler's number, the base of the natural logarithm.",
        ],
        &[ex(ALL, "e^2")],
    ),
    constant(
        &["i"],
        IMAGINARY,
        [
            "Den imaginære enheten, der i² er lik −1.",
            "Den imaginære eininga, der i² er lik −1.",
            "The imaginary unit, where i² equals −1.",
        ],
        &[ex(C | K, "(1 + i)^2")],
    ),
    constant(
        &["inf", "infinity", "uendelig", "∞"],
        SYMBOLIC_CONSTANT,
        [
            "Uendelig, brukt blant annet i grenser og integraler.",
            "Uendeleg, brukt mellom anna i grenser og integral.",
            "Infinity, used for instance in limits and integrals.",
        ],
        &[ex(SYM, "Grense(1/x; x, uendelig)")],
    ),
];
