//! Regneark.

use super::*;

pub(super) const ENTRIES: &[Entry] = &[
    command(
        Category::Sheet,
        &["Antall", "Count"],
        &[
            f(S, &["Område"]),
            f(S, &["Verdi", "Verdi", "…"]),
            f(SYM, &["Liste"]),
            f(SYM, &["Tall", "Tall", "…"]),
        ],
        ["Hvor mange tall det er.", "Kor mange tal det er.", "How many numbers there are."],
        &[ex(S, "Antall(3, 8, 12)"), ex(SYM, "Antall({3, 8, 12})"), ex(SYM, "Antall(3, 8, 12)")],
    ),
    command(
        Category::Sheet,
        &["AntallHvis", "CountIf"],
        &[f(S, &["Område", "Vilkår"])],
        [
            "Teller verdiene som oppfyller et vilkår, f.eks. \">=4\" eller x > 4.",
            "Tel verdiane som oppfyller eit vilkår, t.d. \">=4\" eller x > 4.",
            "Counts the values that meet a condition, such as \">=4\" or x > 4.",
        ],
        &[ex(S, "AntallHvis({2, 5, 8}, \">=4\")"), ex(S, "AntallHvis({2, 5, 8}, x > 4)")],
    ),
    command(
        Category::Sheet,
        &["Hvis", "If", "if"],
        &[f(KF | S, &["Vilkår", "Hvis sant"]), f(KF | S, &["Vilkår", "Hvis sant", "Hvis usant"])],
        [
            "Velger mellom to verdier etter om et vilkår er sant.",
            "Vel mellom to verdiar etter om eit vilkår er sant.",
            "Chooses between two values depending on whether a condition is true.",
        ],
        &[ex(KF | S, "Hvis(3 > 2, 10, 20)")],
    ),
];
