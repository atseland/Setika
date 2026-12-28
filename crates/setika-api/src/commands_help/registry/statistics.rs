//! Statistikk.

use super::*;

pub(super) const ENTRIES: &[Entry] = &[
    command(
        Category::Statistics,
        &["Snitt", "Mean", "Gjennomsnitt", "Average"],
        &[f(S, &["Område"]), f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        ["Gjennomsnittet av tallene.", "Gjennomsnittet av tala.", "The mean of the numbers."],
        &[ex(ALL, "Snitt(3, 5, 10)").gives("= 6"), ex(SYM, "Snitt({3, 5, 10})").gives("= 6")],
    ),
    command(
        Category::Statistics,
        &["Median"],
        &[f(S, &["Område"]), f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        [
            "Den midterste verdien når tallene sorteres.",
            "Den midtarste verdien når tala blir sorterte.",
            "The middle value when the numbers are sorted.",
        ],
        &[ex(ALL, "Median(7, 1, 4, 9)").gives("= 11/2"), ex(SYM, "Median({7, 1, 4, 9})").gives("= 11/2")],
    ),
    command(
        Category::Statistics,
        &["Standardavvik", "Stdev", "Stdav"],
        &[f(S, &["Område"]), f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        [
            "Standardavviket til tallene som en hel populasjon (deler på n). For et utvalg: UtvalgStandardavvik. I regnearket deler STDAV og STDEV på n − 1, som i Excel, så Stdav i CAS og STDAV i regnearket gir ulike tall.",
            "Standardavviket til tala som ein heil populasjon (deler på n). For eit utval: UtvalgStandardavvik. I reknearket deler STDAV og STDEV på n − 1, som i Excel, så Stdav i CAS og STDAV i reknearket gir ulike tal.",
            "The standard deviation of the numbers as a whole population (divides by n). For a sample, use SampleSD. In the spreadsheet, STDAV and STDEV divide by n − 1, as in Excel, so Stdav in CAS and STDAV in the spreadsheet give different numbers.",
        ],
        &[ex(ALL, "Standardavvik(2, 4, 6, 8)").gives("= sqrt(5)"), ex(SYM, "Standardavvik({2, 4, 6, 8})").gives("= sqrt(5)")],
    )
    .hidden(&["stddev", "STDAV.P", "STDEV.P"]),
    command(
        Category::Statistics,
        &["UtvalgStandardavvik", "SampleSD"],
        &[f(S, &["Område"]), f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        [
            "Standardavviket til et utvalg (deler på n − 1).",
            "Standardavviket til eit utval (deler på n − 1).",
            "The standard deviation of a sample (divides by n − 1).",
        ],
        &[
            ex(ALL, "UtvalgStandardavvik(2, 4, 6, 8)").gives("= 2*sqrt(15)/3"),
            ex(SYM, "UtvalgStandardavvik({2, 4, 6, 8})").gives("= 2*sqrt(15)/3"),
        ],
    )
    .hidden(&["stdavs", "STDAV.S", "STDEV.S"]),
    command(
        Category::Statistics,
        &["Varians", "Variance"],
        &[f(S, &["Område"]), f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        [
            "Variansen til tallene som en hel populasjon (deler på n). For et utvalg: VariansUtvalg. I regnearket deler VARIANS og VAR på n − 1, som i Excel, så Varians i CAS og VARIANS i regnearket gir ulike tall. VARIANS.P deler på n.",
            "Variansen til tala som ein heil populasjon (deler på n). For eit utval: VariansUtvalg. I reknearket deler VARIANS og VAR på n − 1, som i Excel, så Varians i CAS og VARIANS i reknearket gir ulike tal. VARIANS.P deler på n.",
            "The variance of the numbers as a whole population (divides by n). For a sample, use SampleVariance. In the spreadsheet, VARIANS and VAR divide by n − 1, as in Excel, so Varians in CAS and VARIANS in the spreadsheet give different numbers. VARIANS.P divides by n.",
        ],
        &[
            ex(SYM, "Varians(2, 4, 6, 8)").gives("= 5"),
            ex(SYM, "Varians({2, 4, 6, 8})").gives("= 5"),
            ex(S, "VARIANS.P(2, 4, 6, 8)"),
        ],
    )
    .hidden(&["VARIANS.P", "VAR.P"]),
    command(
        Category::Statistics,
        &["VariansUtvalg", "SampleVariance"],
        &[f(S, &["Område"]), f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        [
            "Variansen til et utvalg (deler på n − 1).",
            "Variansen til eit utval (deler på n − 1).",
            "The variance of a sample (divides by n − 1).",
        ],
        &[
            ex(ALL, "VariansUtvalg(2, 4, 6, 8)").gives("= 20/3"),
            ex(SYM, "VariansUtvalg({2, 4, 6, 8})").gives("= 20/3"),
        ],
    )
    .hidden(&["var", "VARIANS.S", "VAR.S"]),
    command(
        Category::Statistics,
        &["Kvartil1", "Quartile1"],
        &[f(S, &["Område"]), f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        ["Den nedre kvartilen.", "Den nedre kvartilen.", "The lower quartile."],
        &[ex(ALL, "Kvartil1(1, 3, 5, 7, 9)").gives("= 2"), ex(SYM, "Kvartil1({1, 3, 5, 7, 9})").gives("= 2")],
    )
    .hidden(&["Q1"]),
    command(
        Category::Statistics,
        &["Kvartil3", "Quartile3"],
        &[f(S, &["Område"]), f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        ["Den øvre kvartilen.", "Den øvre kvartilen.", "The upper quartile."],
        &[ex(ALL, "Kvartil3(1, 3, 5, 7, 9)").gives("= 8"), ex(SYM, "Kvartil3({1, 3, 5, 7, 9})").gives("= 8")],
    )
    .hidden(&["Q3"]),
    command(
        Category::Statistics,
        &["Variasjonsbredde", "Range"],
        &[f(S, &["Område"]), f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        [
            "Variasjonsbredden til tallene.",
            "Variasjonsbreidda til tala.",
            "The range of the numbers.",
        ],
        &[
            ex(ALL, "Variasjonsbredde(4, 7, 13)").gives("= 9"),
            ex(SYM, "Variasjonsbredde({4, 7, 13})").gives("= 9"),
        ],
    )
    .hidden(&["Variasjonsbreidd"]),
    command(
        Category::Statistics,
        &["Typetall", "Mode"],
        &[f(SYM, &["Liste"])],
        [
            "Typetallet: verdien som forekommer oftest. Svaret er en liste, fordi flere verdier kan forekomme like ofte.",
            "Typetalet: verdien som førekjem oftast. Svaret er ei liste, fordi fleire verdiar kan førekomme like ofte.",
            "The mode: the value that occurs most often. The answer is a list, because several values can occur equally often.",
        ],
        &[ex(SYM, "Typetall({1, 2, 2, 3})").gives("= {2}"), ex(SYM, "Typetall({4, 4, 7, 7, 9})").gives("= {4, 7}")],
    )
    .terms(&["oftest", "hyppigst", "frekvens", "most often", "frequent"]),
];
