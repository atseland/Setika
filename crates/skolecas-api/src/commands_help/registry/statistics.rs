//! Statistikk.

use super::*;

pub(super) const ENTRIES: &[Entry] = &[
    command(
        Category::Statistics,
        &["Snitt", "Mean", "Gjennomsnitt", "Average"],
        &[f(S, &["Område"]), f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        ["Gjennomsnittet av tallene.", "Gjennomsnittet av tala.", "The mean of the numbers."],
        &[ex(ALL, "Snitt(3, 5, 10)"), ex(SYM, "Snitt({3, 5, 10})")],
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
        &[ex(ALL, "Median(7, 1, 4, 9)"), ex(SYM, "Median({7, 1, 4, 9})")],
    ),
    command(
        Category::Statistics,
        &["Standardavvik", "Stdev", "Stdav"],
        &[f(S, &["Område"]), f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        [
            "Standardavviket til et utvalg (deler på n − 1).",
            "Standardavviket til eit utval (deler på n − 1).",
            "The standard deviation of a sample (divides by n − 1).",
        ],
        &[ex(ALL, "Standardavvik(2, 4, 6, 8)"), ex(SYM, "Standardavvik({2, 4, 6, 8})")],
    )
    .hidden(&["stddev", "stdavs"]),
    command(
        Category::Statistics,
        &["StandardavvikP", "Stdevp", "Stdavp"],
        &[f(S, &["Område"]), f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        [
            "Standardavviket til en hel populasjon (deler på n).",
            "Standardavviket til ein heil populasjon (deler på n).",
            "The standard deviation of a whole population (divides by n).",
        ],
        &[ex(ALL, "StandardavvikP(2, 4, 6, 8)"), ex(SYM, "StandardavvikP({2, 4, 6, 8})")],
    )
    .hidden(&["stddevp"]),
    command(
        Category::Statistics,
        &["Varians", "Variance"],
        &[f(S, &["Område"]), f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        ["Variansen til et utvalg.", "Variansen til eit utval.", "The variance of a sample."],
        &[ex(ALL, "Varians(2, 4, 6, 8)"), ex(SYM, "Varians({2, 4, 6, 8})")],
    )
    .hidden(&["var"]),
    command(
        Category::Statistics,
        &["VariansP", "Variancep"],
        &[f(S, &["Område"]), f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        [
            "Variansen til en hel populasjon.",
            "Variansen til ein heil populasjon.",
            "The variance of a whole population.",
        ],
        &[ex(ALL, "VariansP(2, 4, 6, 8)"), ex(SYM, "VariansP({2, 4, 6, 8})")],
    )
    .hidden(&["varp"]),
    command(
        Category::Statistics,
        &["Kvartil1", "Quartile1"],
        &[f(S, &["Område"]), f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        ["Den nedre kvartilen.", "Den nedre kvartilen.", "The lower quartile."],
        &[ex(ALL, "Kvartil1(1, 3, 5, 7, 9)"), ex(SYM, "Kvartil1({1, 3, 5, 7, 9})")],
    )
    .hidden(&["Q1"]),
    command(
        Category::Statistics,
        &["Kvartil3", "Quartile3"],
        &[f(S, &["Område"]), f(ALL, &["Tall", "Tall", "…"]), f(SYM, &["Liste"])],
        ["Den øvre kvartilen.", "Den øvre kvartilen.", "The upper quartile."],
        &[ex(ALL, "Kvartil3(1, 3, 5, 7, 9)"), ex(SYM, "Kvartil3({1, 3, 5, 7, 9})")],
    )
    .hidden(&["Q3"]),
];
