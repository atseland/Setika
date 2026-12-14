//! CAS.

use super::*;

pub(super) const ENTRIES: &[Entry] = &[
    command(
        Category::Cas,
        &["NLøs", "NSolve"],
        &[
            f(SYM, &["Likning"]),
            f(SYM, &["Likning", "Antakelse"]),
            f(SYM, signature::NUMERIC_SOLVE),
        ],
        [
            "Løser en likning numerisk, eventuelt innenfor et område gitt som betingelse: NLøs(sin(x) = 0.5, 6 <= x <= 12).",
            "Løyser ei likning numerisk, eventuelt innanfor eit område gitt som vilkår: NLøs(sin(x) = 0.5, 6 <= x <= 12).",
            "Solves an equation numerically, optionally within a range given as a condition: NSolve(sin(x) = 0.5, 6 <= x <= 12).",
        ],
        &[
            ex(SYM, "NLøs(cos(x) = x)"),
            ex(SYM, "NLøs(x^3 = 20, 0 <= x <= 5)"),
            ex(SYM, "NLøs(sin(x) = 0.5, 6 <= x <= 12)"),
        ],
    )
    .hidden(&["NLos"]),
    command(
        Category::Cas,
        &["KLøs", "CSolve"],
        &[f(C | K, &["Likning"]), f(C | K, signature::COMPLEX_SOLVE)],
        [
            "Løser en likning over de komplekse tallene.",
            "Løyser ei likning over dei komplekse tala.",
            "Solves an equation over the complex numbers.",
        ],
        &[ex(C | K, "KLøs(x^2 + 4 = 0)")],
    )
    .hidden(&["KLos"]),
    command(
        Category::Cas,
        &["Numerisk", "Numeric", "Tilnærm"],
        &[f(SYM, &["Uttrykk"]), f(SYM, signature::NUMERIC)],
        [
            "Regner ut et uttrykk som desimaltall med så mange gjeldende siffer du ønsker.",
            "Reknar ut eit uttrykk som desimaltal med så mange gjeldande siffer du vil ha.",
            "Evaluates an expression as a decimal number with the number of digits you choose.",
        ],
        &[ex(SYM, "Numerisk(pi; 12)"), ex(SYM, "Numerisk(sqrt(2))")],
    ),
];
