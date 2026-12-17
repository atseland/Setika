//! Avhengige objekter definert med CAS-kommandoer.

use setika_expr::to_text;
use setika_geo::{Construction, GeoError, ObjectId, ObjectKind};

fn add(c: &mut Construction, text: &str) -> ObjectId {
    let expr = c.parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    c.input_with(expr, setika_geo::Sliders::Create).unwrap_or_else(|e| panic!("{text}: {e}"))[0]
}

fn result(c: &Construction, id: ObjectId) -> String {
    let object = c.get(id).unwrap();
    match object.symbolic_result() {
        Some(Ok(e)) => to_text(e),
        other => panic!("{}: {other:?}", object.name),
    }
}

fn definition(c: &Construction, id: ObjectId) -> String {
    to_text(&c.definition_expr(id).unwrap())
}

fn named(c: &Construction, name: &str) -> ObjectId {
    c.find(name).unwrap_or_else(|| panic!("mangler {name}"))
}

#[test]
fn derivative_follows_function_slider_and_undo() {
    let mut c = Construction::new();
    let f = add(&mut c, "f(x) = a x^2");
    let g = add(&mut c, "g(x) = Deriver(f)");
    assert_eq!(c.get(g).unwrap().kind, ObjectKind::Function);
    assert_eq!(definition(&c, g), "g(x) = Deriver(f)");
    assert_eq!(result(&c, g), "g(x) = 2*x");
    c.set_number(named(&c, "a"), 3.0).unwrap();
    assert_eq!(result(&c, g), "g(x) = 6*x");
    assert_eq!(c.eval_function(g, &[2.0]), Some(12.0));
    let expr = c.parse("f(x) = x^3").unwrap();
    c.input(expr).unwrap();
    assert_eq!(result(&c, g), "g(x) = 3*x^2");
    assert!(c.undo());
    assert_eq!(result(&c, g), "g(x) = 6*x");
    c.rename(f, "q").unwrap();
    assert_eq!(definition(&c, g), "g(x) = Deriver(q)");
    assert_eq!(result(&c, g), "g(x) = 6*x");
}

#[test]
fn unnamed_derivative_and_primes() {
    let mut c = Construction::new();
    add(&mut c, "f(x) = x^3");
    let d = add(&mut c, "Derivative(f)");
    assert_eq!(definition(&c, d), "f'(x) = Derivative(f)");
    let h = add(&mut c, "h(x) = f''(x) + 1");
    assert_eq!(result(&c, h), "h(x) = 6*x + 1");
    let n = add(&mut c, "n = f'(2)");
    // `f'` finnes nå som objekt, så kallet er et vanlig funksjonskall.
    assert_eq!(c.value(n).and_then(setika_geo::GeoValue::as_number), Some(12.0));
}

#[test]
fn numbers_lists_and_lines() {
    let mut c = Construction::new();
    add(&mut c, "f(x) = x^2");
    let a = add(&mut c, "Integral(f; 0, 2)");
    assert_eq!(c.get(a).unwrap().kind, ObjectKind::Number);
    assert_eq!(result(&c, a), "8/3");
    assert!(c.get(a).unwrap().slider.is_none());
    let l = add(&mut c, "Løs(x^2 = 4)");
    assert_eq!(c.get(l).unwrap().kind, ObjectKind::List);
    assert_eq!(result(&c, l), "{x = -2, x = 2}");
    let t = add(&mut c, "t = Tangent(1, f)");
    assert_eq!(c.get(t).unwrap().kind, ObjectKind::Line);
    assert_eq!(result(&c, t), "y = 2*x - 1");
    let area = add(&mut c, "b = Integral(f; 0, k)");
    assert_eq!(result(&c, area), "1/3");
    c.set_number(named(&c, "k"), 3.0).unwrap();
    assert_eq!(result(&c, area), "9");
    let expr = c.parse("F(x) = Integral(f)").unwrap();
    let id = c.input(expr).unwrap()[0];
    assert_eq!(result(&c, id), "F(x) = x^3/3");
}

#[test]
fn bound_variables_override_constants_and_objects() {
    let mut c = Construction::new();
    let s = add(&mut c, "s = sum(i^2; i, 1, 3)");
    assert_eq!(result(&c, s), "14");
    let p = add(&mut c, "p = Produkt(e; e, 1, 4)");
    assert_eq!(result(&c, p), "24");
    add(&mut c, "n = 4");
    let q = add(&mut c, "L = Følge(n^2; 1 <= n <= 3)");
    assert_eq!(result(&c, q), "{1, 4, 9}");
    let total = add(&mut c, "T = Sum(k; k, 1, n)");
    assert_eq!(result(&c, total), "10");
    c.set_number(named(&c, "n"), 3.0).unwrap();
    assert_eq!(result(&c, total), "6");
    assert_eq!(result(&c, q), "{1, 4, 9}");
}

#[test]
fn failures_are_rejected_with_the_engine_message() {
    let mut c = Construction::new();
    let expr = c.parse("g(x) = Deriver(h)").unwrap();
    assert_eq!(c.input(expr), Err(GeoError::UnknownName("h".to_owned())));
    let expr = c.parse("Integral(x^x)").unwrap();
    assert!(matches!(c.input(expr), Err(GeoError::Symbolic(_))));
    assert!(c.is_empty());
}

#[test]
fn symbolic_objects_survive_export_and_import() {
    let mut c = Construction::new();
    add(&mut c, "f(x) = a x^2");
    add(&mut c, "Derivative(f)");
    add(&mut c, "L = Løs(f(x) = 4)");
    add(&mut c, "S = sum(i; i, 1, 4)");
    let loaded = Construction::import(&c.export().unwrap(), Vec::new()).unwrap();
    for name in ["f'", "L", "S"] {
        assert_eq!(result(&loaded, named(&loaded, name)), result(&c, named(&c, name)));
        assert_eq!(definition(&loaded, named(&loaded, name)), definition(&c, named(&c, name)));
    }
}

#[test]
fn a_primed_call_is_the_derivative_named_with_primes() {
    // D335: `f'(x)` heter `f'` og er `Deriver(f)`, så det ikke viser til seg selv.
    let mut c = Construction::new();
    let f = add(&mut c, "f(x) = x^3");
    let d = add(&mut c, "f'(x)");
    assert_eq!(definition(&c, d), "f'(x) = Deriver(f)");
    let dd = add(&mut c, "f''(x)");
    assert_eq!(definition(&c, dd), "f''(x) = Deriver(f; 2)");
    assert_eq!(result(&c, dd), "f''(x) = 6*x");
    let ddd = add(&mut c, "Deriver(f; 3)");
    assert_eq!(definition(&c, ddd), "f'''(x) = Deriver(f; 3)");
    // Nytt navn på `f` gir nye navn på de deriverte.
    c.rename(f, "q").unwrap();
    assert_eq!(named(&c, "q'"), d);
    assert_eq!(named(&c, "q''"), dd);
    // Bare den deriverte kan hete `q'`.
    let other = add(&mut c, "h(x) = x + 1");
    assert_eq!(c.rename(other, "q''''"), Err(GeoError::NameInUse("q''''".to_owned())));
    let expr = c.parse("q''''(x) = 2x").unwrap();
    assert_eq!(c.input(expr), Err(GeoError::NameInUse("q''''".to_owned())));
}

#[test]
fn a_new_name_moves_the_derivatives_in_one_step_or_not_at_all() {
    let mut c = Construction::new();
    let f = add(&mut c, "f(x) = x^3");
    let d = add(&mut c, "f'(x)");
    let dd = add(&mut c, "f''(x)");
    // Ett angresteg: `f`, `f'` og `f''` får de gamle navnene tilbake sammen.
    c.rename(f, "q").unwrap();
    assert_eq!((named(&c, "q"), named(&c, "q'"), named(&c, "q''")), (f, d, dd));
    assert!(c.undo());
    assert_eq!((named(&c, "f"), named(&c, "f'"), named(&c, "f''")), (f, d, dd));
    // `p''` er et annet objekt: `f` kan ikke hete `p`, og ingenting får nytt navn.
    let other = add(&mut c, "p''(x) = 2x");
    assert_eq!(c.rename(f, "p"), Err(GeoError::NameInUse("p''".to_owned())));
    assert_eq!((named(&c, "f"), named(&c, "f'"), named(&c, "f''")), (f, d, dd));
    assert_eq!(named(&c, "p''"), other);
}

#[test]
fn a_function_cannot_take_a_name_whose_derivative_is_something_else() {
    // `f'` skrevet før `f`: da kan ingen funksjon hete `f`, ellers ville `f'(2)` vært to ting.
    let mut c = Construction::new();
    add(&mut c, "f'(x) = 2x");
    let expr = c.parse("f(x) = x^3").unwrap();
    assert_eq!(c.input(expr), Err(GeoError::NameInUse("f'".to_owned())));
    // Uten navn får funksjonen et annet.
    let g = add(&mut c, "x^3");
    assert_eq!(c.get(g).unwrap().name, "g");
    // Et punkt `A'` hindrer ikke punktet `A`.
    add(&mut c, "A' = (1, 2)");
    add(&mut c, "A = (3, 4)");
}
