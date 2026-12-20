//! Sannsynlighet.

use super::*;

pub(super) const ENTRIES: &[Entry] = &[
    command(
        Category::Probability,
        &["Fakultet", "Factorial"],
        &[f(SYM, signature::FACTORIAL)],
        [
            "Fakultetet n!, produktet av de hele tallene fra 1 til n.",
            "Fakultetet n!, produktet av dei heile tala frå 1 til n.",
            "The factorial n!, the product of the integers from 1 to n.",
        ],
        &[ex(SYM, "Fakultet(6)").gives("= 720")],
    ),
    function(
        Category::Probability,
        &["factorial", "fakultet"],
        &[f(ALL, &["Heltall"])],
        [
            "Fakultetet n!, antall måter å ordne n elementer på.",
            "Fakultetet n!, talet på måtar å ordne n element på.",
            "The factorial n!, the number of ways to order n items.",
        ],
        &[ex(ALL, "factorial(5)").gives("= 120")],
    ),
    function(
        Category::Probability,
        &["nCr", "binom"],
        &[f(ALL, &["n", "r"])],
        [
            "Antall måter å velge r av n elementer på når rekkefølgen ikke teller.",
            "Talet på måtar å velje r av n element på når rekkjefølgja ikkje tel.",
            "The number of ways to choose r of n items when order does not matter.",
        ],
        &[ex(ALL, "nCr(10, 3)").gives("= 120")],
    ),
    function(
        Category::Probability,
        &["nPr"],
        &[f(ALL, &["n", "r"])],
        [
            "Antall ordnede utvalg av r blant n elementer.",
            "Talet på ordna utval av r blant n element.",
            "The number of ordered selections of r from n items.",
        ],
        &[ex(ALL, "nPr(10, 3)").gives("= 720")],
    ),
    command(
        Category::Probability,
        &["Binomisk", "Binomial"],
        &[
            f(M, &["Antall forsøk", "Sannsynlighet", "k"]),
            f(M, &["Antall forsøk", "Sannsynlighet", "k", "Kumulativ"]),
        ],
        [
            "Binomisk fordeling: P(X = k), eller P(X ≤ k) når kumulativ er sann.",
            "Binomisk fordeling: P(X = k), eller P(X ≤ k) når kumulativ er sann.",
            "Binomial distribution: P(X = k), or P(X ≤ k) when cumulative is true.",
        ],
        &[
            ex(M, "Binomisk(10, 0.5, 3)").gives("≈ 0.117"),
            ex(M, "Binomisk(10, 0.5, 3, sann)").gives("≈ 0.172"),
        ],
    ),
    command(
        Category::Probability,
        &["InversBinomisk", "InverseBinomial"],
        &[f(M, &["Antall forsøk", "Sannsynlighet", "p"])],
        [
            "Minste k der P(X ≤ k) er minst p i en binomisk fordeling.",
            "Minste k der P(X ≤ k) er minst p i ei binomisk fordeling.",
            "The smallest k with P(X ≤ k) at least p in a binomial distribution.",
        ],
        &[ex(M, "InversBinomisk(10, 0.5, 0.9)").gives("≈ 7")],
    ),
    command(
        Category::Probability,
        &["Hypergeometrisk", "Hypergeometric", "HyperGeometric"],
        &[
            f(M, &["Populasjon", "Antall merkede", "Utvalg", "k"]),
            f(M, &["Populasjon", "Antall merkede", "Utvalg", "k", "Kumulativ"]),
        ],
        [
            "Hypergeometrisk fordeling: trekk uten tilbakelegging.",
            "Hypergeometrisk fordeling: trekk utan tilbakelegging.",
            "Hypergeometric distribution: drawing without replacement.",
        ],
        &[ex(M, "Hypergeometrisk(20, 8, 5, 2)").gives("= 385/969")],
    ),
    command(
        Category::Probability,
        &["InversHypergeometrisk", "InverseHypergeometric"],
        &[f(M, &["Populasjon", "Antall merkede", "Utvalg", "p"])],
        [
            "Minste k der den kumulative sannsynligheten er minst p.",
            "Minste k der det kumulative sannsynet er minst p.",
            "The smallest k where the cumulative probability is at least p.",
        ],
        &[ex(M, "InversHypergeometrisk(20, 8, 5, 0.5)").gives("≈ 2")],
    ),
    command(
        Category::Probability,
        &["Poisson"],
        &[f(M, &["Forventning", "k"]), f(M, &["Forventning", "k", "Kumulativ"])],
        [
            "Poissonfordeling: antall hendelser når forventningen er kjent.",
            "Poissonfordeling: talet på hendingar når forventinga er kjend.",
            "Poisson distribution: the number of events when the expectation is known.",
        ],
        &[ex(M, "Poisson(3, 2)").gives("≈ 0.224"), ex(M, "Poisson(3, 2, sann)").gives("≈ 0.423")],
    ),
    command(
        Category::Probability,
        &["InversPoisson", "InversePoisson"],
        &[f(M, &["Forventning", "p"])],
        [
            "Minste k der P(X ≤ k) er minst p i en poissonfordeling.",
            "Minste k der P(X ≤ k) er minst p i ei poissonfordeling.",
            "The smallest k with P(X ≤ k) at least p in a Poisson distribution.",
        ],
        &[ex(M, "InversPoisson(3, 0.95)").gives("≈ 6")],
    ),
    command(
        Category::Probability,
        &["Normalfordeling", "Normal"],
        &[
            f(M, &["Forventning", "Standardavvik", "x"]),
            f(M, &["Forventning", "Standardavvik", "x", "Kumulativ"]),
        ],
        [
            "Normalfordeling: P(X ≤ x), eller tettheten når kumulativ er usann. Den kan også skrives Normal(μ, σ, x) med tall.",
            "Normalfordeling: P(X ≤ x), eller tettleiken når kumulativ er usann. Ho kan òg skrivast Normal(μ, σ, x) med tal.",
            "Normal distribution: P(X ≤ x), or the density when cumulative is false. Normal(μ, σ, x) with numbers means the same.",
        ],
        &[
            ex(M, "Normalfordeling(0, 1, 1.96)").gives("≈ 0.975"),
            ex(M, "Normalfordeling(100, 15, 120, usann)").gives("≈ 0.011"),
        ],
    ),
    command(
        Category::Probability,
        &["InversNormal", "InverseNormal"],
        &[f(M, &["Forventning", "Standardavvik", "p"])],
        [
            "Verdien x der P(X ≤ x) er lik p i en normalfordeling.",
            "Verdien x der P(X ≤ x) er lik p i ei normalfordeling.",
            "The value x with P(X ≤ x) equal to p in a normal distribution.",
        ],
        &[ex(M, "InversNormal(0, 1, 0.975)").gives("≈ 1.96")],
    ),
    command(
        Category::Probability,
        &["Uniform"],
        &[f(M, &["Fra", "Til", "x"]), f(M, &["Fra", "Til", "x", "Kumulativ"])],
        [
            "Uniform (jevn) fordeling på et intervall.",
            "Uniform (jamn) fordeling på eit intervall.",
            "Uniform distribution on an interval.",
        ],
        &[ex(M, "Uniform(0, 10, 3)").gives("= 0.3")],
    ),
    command(
        Category::Probability,
        &["InversUniform", "InverseUniform"],
        &[f(M, &["Fra", "Til", "p"])],
        [
            "Verdien x der P(X ≤ x) er lik p i en uniform fordeling.",
            "Verdien x der P(X ≤ x) er lik p i ei uniform fordeling.",
            "The value x with P(X ≤ x) equal to p in a uniform distribution.",
        ],
        &[ex(M, "InversUniform(0, 10, 0.25)").gives("= 2.5")],
    ),
    command(
        Category::Probability,
        &["Eksponential", "Exponential"],
        &[f(M, &["Rate", "x"]), f(M, &["Rate", "x", "Kumulativ"])],
        [
            "Eksponentialfordeling, ofte brukt om ventetider.",
            "Eksponentialfordeling, ofte brukt om ventetider.",
            "Exponential distribution, often used for waiting times.",
        ],
        &[ex(M, "Eksponential(0.5, 2)").gives("≈ 0.632")],
    ),
    command(
        Category::Probability,
        &["InversEksponential", "InverseExponential"],
        &[f(M, &["Rate", "p"])],
        [
            "Verdien x der P(X ≤ x) er lik p i en eksponentialfordeling.",
            "Verdien x der P(X ≤ x) er lik p i ei eksponentialfordeling.",
            "The value x with P(X ≤ x) equal to p in an exponential distribution.",
        ],
        &[ex(M, "InversEksponential(0.5, 0.5)").gives("≈ 1.386")],
    ),
    command(
        Category::Probability,
        &["TFordeling", "StudentT"],
        &[f(M, &["Frihetsgrader", "x"]), f(M, &["Frihetsgrader", "x", "Kumulativ"])],
        ["Students t-fordeling.", "Students t-fordeling.", "Student's t distribution."],
        &[ex(M, "TFordeling(10, 2)").gives("≈ 0.963")],
    ),
    command(
        Category::Probability,
        &["InversT", "InverseT"],
        &[f(M, &["Frihetsgrader", "p"])],
        [
            "Verdien t der P(T ≤ t) er lik p i en t-fordeling.",
            "Verdien t der P(T ≤ t) er lik p i ei t-fordeling.",
            "The value t with P(T ≤ t) equal to p in a t distribution.",
        ],
        &[ex(M, "InversT(10, 0.975)").gives("≈ 2.228")],
    ),
    command(
        Category::Probability,
        &["Kjikvadrat", "ChiSquared"],
        &[f(M, &["Frihetsgrader", "x"]), f(M, &["Frihetsgrader", "x", "Kumulativ"])],
        ["Kjikvadratfordeling.", "Kjikvadratfordeling.", "Chi-squared distribution."],
        &[ex(M, "Kjikvadrat(4, 9.49)").gives("≈ 0.95")],
    ),
    command(
        Category::Probability,
        &["InversKjikvadrat", "InverseChiSquared"],
        &[f(M, &["Frihetsgrader", "p"])],
        [
            "Verdien x der P(X ≤ x) er lik p i en kjikvadratfordeling.",
            "Verdien x der P(X ≤ x) er lik p i ei kjikvadratfordeling.",
            "The value x with P(X ≤ x) equal to p in a chi-squared distribution.",
        ],
        &[ex(M, "InversKjikvadrat(4, 0.95)").gives("≈ 9.488")],
    ),
];
