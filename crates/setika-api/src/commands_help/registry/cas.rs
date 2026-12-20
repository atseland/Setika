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
            "Regner ut et uttrykk som desimaltall, med opptil 15 gjeldende siffer.",
            "Reknar ut eit uttrykk som desimaltal, med opptil 15 gjeldande siffer.",
            "Evaluates an expression as a decimal number, with up to 15 significant digits.",
        ],
        &[
            ex(SYM, "Numerisk(pi; 12)").gives("≈ 3.14159265359"),
            ex(SYM, "Numerisk(sqrt(2))").gives("≈ 1.414"),
        ],
    ),
];
