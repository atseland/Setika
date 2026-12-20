//! CAS.

use super::*;

pub(super) const ENTRIES: &[Entry] = &[
    command(
        Category::Cas,
        &["KLøs", "CSolve"],
        &[f(C | K, &["Likning"]), f(C | K, signature::COMPLEX_SOLVE)],
        [
            "Løser en likning over de komplekse tallene.",
            "Løyser ei likning over dei komplekse tala.",
            "Solves an equation over the complex numbers.",
        ],
        &[ex(C | K, "KLøs(x^2 + 4 = 0)").gives("→ x = -2*i ∨ x = 2*i")],
    )
    .hidden(&["KLos", "KLøys"]),
    command(
        Category::Cas,
        &["Numerisk", "Numeric", "Tilnærm"],
        &[f(SYM, &["Uttrykk"]), f(SYM, signature::NUMERIC)],
        [
            "Regner ut et uttrykk som desimaltall med så mange gjeldende siffer du ønsker.",
            "Reknar ut eit uttrykk som desimaltal med så mange gjeldande siffer du vil ha.",
            "Evaluates an expression as a decimal number with the number of digits you choose.",
        ],
        &[
            ex(SYM, "Numerisk(pi; 12)").gives("≈ 3.14159265359"),
            ex(SYM, "Numerisk(sqrt(2))").gives("≈ 1.414"),
        ],
    ),
];
