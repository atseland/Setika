//! Enhetstester for uttrykksevaluering: grenser, hukommelse og målefunksjoner.

use super::*;
use crate::{Construction, ObjectId};

fn define(c: &mut Construction, text: &str) -> ObjectId {
    let expr = c.parse(text).unwrap_or_else(|e| panic!("{text}: {}", e.message));
    c.input(expr).unwrap_or_else(|e| panic!("{text}: {e}"))[0]
}

/// `e_n(x) = e_{n-1}(x) + e_{n-1}(x + 2^-n)`: alle argumentene er ulike, så hukommelsen treffer
/// aldri, og `e_14` trenger 32 767 kall.
fn exploding(c: &mut Construction, top: i32) -> ObjectId {
    let mut id = define(c, "e_0(x) = x");
    for i in 1..=top {
        let step = 0.5f64.powi(i);
        id = define(c, &format!("e_{i}(x) = e_{p}(x) + e_{p}(x + {step})", p = i - 1));
    }
    id
}

#[test]
fn a_value_reached_at_the_limit_is_not_remembered() {
    let mut c = Construction::new();
    let top = exploding(&mut c, 14);
    // Taket gir NaN i betingelsen, men `g` får likevel et tall; det må ikke huskes.
    let g = define(&mut c, "g(x) = If(e_14(x) > 0, 1, 2)");
    let h = define(&mut c, "h(x) = g(x) + g(x)");
    let env = GeoEnv::new(&c.state);
    assert!(env.function(h, &[1.0]).is_some());
    assert!(env.limit_reached());
    let known = env.known.borrow();
    for id in [g, top] {
        assert!(!known.keys().any(|(k, ..)| *k == id), "{id:?} er husket");
    }
    // Kall som ble ferdige før taket, er ekte verdier og huskes.
    assert!(!known.is_empty());
    assert!(known.values().all(|(v, _)| v.is_finite()));
}

#[test]
fn the_depth_limit_holds_even_when_the_bottom_is_known() {
    let mut c = Construction::new();
    let mut ids = vec![define(&mut c, "a_0(x) = x")];
    for i in 1..=70 {
        ids.push(define(&mut c, &format!("a_{i}(x) = a_{}(x) + 1", i - 1)));
    }
    // Taket går ved samme ledd med og uten husket bunn: 64 nivåer går, 65 går ikke.
    for warm in [false, true] {
        let env = GeoEnv::new(&c.state);
        if warm {
            // `a_20(1)` husker `a_0` … `a_19` ved 1.
            assert_eq!(env.function(ids[20], &[1.0]), Some(21.0));
            assert!(env.known.borrow().keys().any(|(k, ..)| *k == ids[0]));
        }
        assert_eq!(env.function(ids[63], &[1.0]), Some(64.0), "{warm}");
        assert!(!env.limit_reached(), "{warm}");
        assert!(env.function(ids[64], &[1.0]).is_some_and(f64::is_nan), "{warm}");
        assert!(env.limit_reached(), "{warm}");
        assert!(env.function(ids[70], &[1.0]).is_some_and(f64::is_nan), "{warm}");
    }
}

/// Et husket kall som ikke får plass i dybden herfra, regnes ut på nytt, så svaret blir det
/// samme som uten hukommelse. `b(x)^0` gir 1 også når `b` når taket (NaN^0 = 1).
#[test]
fn a_remembered_call_too_deep_here_gives_the_same_answer_as_without_memory() {
    let mut c = Construction::new();
    define(&mut c, "b(x) = x");
    let f = define(&mut c, "f(x) = b(x)^0");
    let shallow = define(&mut c, "w(x) = f(x)");
    let mut chain = vec![define(&mut c, "c_0(x) = f(x)")];
    for i in 1..=66 {
        chain.push(define(&mut c, &format!("c_{i}(x) = c_{}(x)", i - 1)));
    }
    for (i, top) in chain.into_iter().enumerate() {
        let cold = GeoEnv::new(&c.state).function(top, &[1.0]);
        let warm = GeoEnv::new(&c.state);
        warm.function(shallow, &[1.0]);
        assert!(remembers(&warm, f));
        let warm = warm.function(top, &[1.0]);
        assert_eq!(cold.map(f64::to_bits), warm.map(f64::to_bits), "c_{i}");
    }
}

/// Grensene i en delt forskrift typesjekkes ikke som kroppen, så slike kall huskes ikke.
#[test]
fn a_piecewise_function_with_bounds_is_not_remembered() {
    let mut c = Construction::new();
    let p = define(&mut c, "p(x) := 7, x > 0; 3, x <= 0");
    let q = define(&mut c, "q(x) = p(x) + p(x)");
    let env = GeoEnv::new(&c.state);
    assert_eq!(env.function(q, &[1.0]), Some(14.0));
    assert!(!remembers(&env, p));
}

fn remembers(env: &GeoEnv<'_>, id: ObjectId) -> bool {
    env.known.borrow().keys().any(|(k, ..)| *k == id)
}

/// En ekte udefinert verdi (utenfor definisjonsmengden) er en verdi som kan huskes.
#[test]
fn an_undefined_value_is_remembered() {
    let mut c = Construction::new();
    let h = define(&mut c, "h(x) = sqrt(x)");
    let k = define(&mut c, "k(x) = h(x) + h(x)");
    let env = GeoEnv::new(&c.state);
    assert!(env.function(k, &[-1.0]).is_some_and(f64::is_nan));
    assert!(!env.limit_reached());
    assert!(remembers(&env, h));
}

/// Hukommelsen bygger på at en funksjon ikke kan måle et skrevet objekt, som regnes ut i en
/// kladd med tidsgrenser. Utenfor funksjoner går det.
#[test]
fn a_function_cannot_measure_a_written_object() {
    let mut c = Construction::new();
    define(&mut c, "A = (0, 3)");
    assert_eq!(c.eval(&c.parse("Distance(A, Line((0, 0), (1, 0)))").unwrap()), Ok(3.0));
    let f = c.parse("f(x) = x + Distance(A, Line((0, 0), (1, 0)))").unwrap();
    assert!(c.input(f).is_err());
}
