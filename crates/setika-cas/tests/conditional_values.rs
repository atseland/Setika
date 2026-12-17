//! E61 (12): et svar med vilkår (`1 når a ≠ 0`) kan regnes videre, og vilkåret følger med.

use setika_expr::{parse, to_text};

fn simplified(text: &str) -> String {
    setika_cas::simplify(&parse(text).unwrap())
        .map_or_else(|e| format!("ERR {e:?}"), |e| to_text(&e))
}

#[test]
fn a_value_with_a_condition_can_be_used_in_arithmetic() {
    assert_eq!(simplified("Når(1, a != 0) + 1"), "Når(2, a != 0)");
    assert_eq!(simplified("2*Når(1, a != 0)"), "Når(2, a != 0)");
    assert_eq!(simplified("sqrt(Når(a^2, a != 0))"), "Når(abs(a), a != 0)");
    assert_eq!(simplified("Når(1, a != 0) + Når(b, b > 0)"), "Når(b + 1, a != 0, b > 0)");
    // Samme vilkår to ganger står én gang.
    assert_eq!(simplified("Når(1, a != 0) + Når(2, a != 0)"), "Når(3, a != 0)");
    // Et vilkår som blir et sant tallutsagn, faller bort; et usant gir ingen verdi.
    assert_eq!(simplified("Når(1, 2 != 0) + 1"), "2");
}

/// C4: verdien regnes én gang. `Bytt` med `x = x + 1` i `Når(x, a ≠ 0) + 1` gir `x + 2`, ikke
/// innsettingen to ganger.
#[test]
fn a_lifted_value_is_rewritten_once() {
    let replaced = setika_cas::substitute_all(
        &parse("Når(x, a != 0) + 1").unwrap(),
        &[("x".to_owned(), parse("x + 1").unwrap())],
    )
    .unwrap();
    assert_eq!(to_text(&replaced), "Når(x + 2, a != 0)");
}

/// C5: `Når` uten verdi er ingen verdi med vilkår, og gir en feil i stedet for å henge.
#[test]
fn a_condition_without_a_value_is_refused() {
    assert!(simplified("Når() + 1").starts_with("ERR"));
}
