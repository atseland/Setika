//! `×` er alltid vektorproduktet: aldri gange, og uten tallverdi.

use setika_expr::{BinaryOp, EmptyEnv, EvalError, Expr, eval_f64, parse, to_latex, to_text};

fn op(text: &str) -> BinaryOp {
    match parse(text).unwrap() {
        Expr::Binary { op, .. } => op,
        other => panic!("{text}: {other:?}"),
    }
}

#[test]
fn cross_is_always_the_cross_product() {
    assert_eq!(op("a × b"), BinaryOp::Cross);
    assert_eq!(op("(1, 2, 3) × (4, 0, -1)"), BinaryOp::Cross);
    assert_eq!(op("2 × x"), BinaryOp::Cross);
    assert_eq!(op("a · b"), BinaryOp::Mul);
    assert_eq!(eval_f64(&parse("2 × 3").unwrap(), &EmptyEnv), Err(EvalError::Cross));
}

#[test]
fn cross_survives_the_text_round_trip() {
    let e = parse("a × (b + c)").unwrap();
    assert_eq!(parse(&to_text(&e)).unwrap(), e);
    assert!(to_latex(&e).contains(r"\times"));
}

/// T10: et produkt av to vektorer er skalarproduktet og står med `·`; tall ganger variabel står
/// fortsatt uten tegn.
#[test]
fn a_product_of_two_vectors_is_written_with_a_dot() {
    let vectors = || ["u".to_owned(), "v".to_owned()].into();
    let shown =
        |text: &str| setika_expr::with_vectors(vectors(), || to_latex(&parse(text).unwrap()));
    assert_eq!(shown("u*v"), r"u \cdot v");
    assert_eq!(shown("2u*v"), r"2 u \cdot v");
    assert_eq!(shown("(u + v)*v"), r"(u + v) \cdot v");
    assert_eq!(shown("[1, 2]*[3, 4]"), r"[1, 2] \cdot [3, 4]");
    assert_eq!(shown("(u/2)*v"), r"\frac{u}{2} \cdot v");
    // Tall ganger vektor, tall ganger variabel og to tall-navn står som før.
    assert_eq!(shown("2u"), "2 u");
    assert_eq!(shown("2x"), "2 x");
    assert_eq!(shown("a*b"), "a b");
    // Uten navnene er `u v` et vanlig produkt.
    assert_eq!(to_latex(&parse("u*v").unwrap()), "u v");
}
