//! Regneark.

use super::*;

pub(super) const ENTRIES: &[Entry] = &[
    command(
        Category::Sheet,
        &["OG", "AND"],
        &[f(S, &["Vilkår", "Vilkår", "…"])],
        [
            "Alle vilkårene må være sanne.",
            "Alle vilkåra må vere sanne.",
            "All conditions must be true.",
        ],
        &[ex(S, "OG(1 < 2, 2 < 3)")],
    ),
    command(
        Category::Sheet,
        &["ELLER", "OR"],
        &[f(S, &["Vilkår", "Vilkår", "…"])],
        [
            "Minst ett vilkår må være sant.",
            "Minst eitt vilkår må vere sant.",
            "At least one condition must be true.",
        ],
        &[ex(S, "ELLER(1 < 2, 2 > 3)")],
    ),
    command(
        Category::Sheet,
        &["Avrund"],
        &[f(S, &["Tall", "Tall"])],
        [
            "Avrunder til valgt antall desimaler.",
            "Rundar av til valt tal på desimalar.",
            "Rounds to the chosen number of decimal places.",
        ],
        &[ex(S, "Avrund(1.234, 2)")],
    ),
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
        &[ex(S, "Antall(3, 8, 12)"), ex(SYM, "Antall({3, 8, 12})").gives("= 3"), ex(SYM, "Antall(3, 8, 12)").gives("= 3")],
    )
    .hidden(&["Antal"]),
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
    )
    .hidden(&["ANTALL.HVIS"]),
    command(
        Category::Sheet,
        &["SummerProdukt", "SumProduct"],
        &[f(S, &["Område", "Område", "…"])],
        [
            "Ganger tilsvarende celler i områdene og legger sammen produktene, for eksempel verdi ganger frekvens. Områdene må være like store.",
            "Gongar tilsvarande celler i områda og legg saman produkta, til dømes verdi gonger frekvens. Områda må vere like store.",
            "Multiplies the matching cells in the ranges and adds the products, for example value times frequency. The ranges must be the same size.",
        ],
        &[ex(S, "SummerProdukt(B2:B6; C2:C6)")],
    )
    .terms(&["vektet sum", "vektet snitt", "frekvenstabell", "weighted", "frequency table"]),
    command(
        Category::Sheet,
        &["Hvis", "If", "if"],
        &[f(KF | S, &["Vilkår", "Hvis sant"]), f(KF | S, &["Vilkår", "Hvis sant", "Hvis usant"])],
        [
            "Velger mellom to verdier etter om et vilkår er sant.",
            "Vel mellom to verdiar etter om eit vilkår er sant.",
            "Chooses between two values depending on whether a condition is true.",
        ],
        &[ex(KF | S, "Hvis(3 > 2, 10, 20)").gives("= 10")],
    )
    .hidden(&["Viss"])
    .terms(&["stykkevis", "stykkevis funksjon", "piecewise", "tilfeller", "grenvis"]),
];
