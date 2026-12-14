//! Låser utdata fra intervallmatten (haler, kvantiler, standardgrenser) til det som ble regnet ut
//! før den flyttet fra api-laget. `interval_snapshot.txt` er skrevet av den gamle koden.

use skolecas_num::interval::{
    DefaultSpan, Tail, default_bounds_continuous, default_bounds_discrete, discrete_cdf,
    discrete_upper, round_to_spread, solve_continuous, solve_discrete, spread, upper_bound,
};
use skolecas_num::{
    Binomial, ChiSquared, Continuous, Discrete, Exponential, Hypergeometric, Normal, Poisson,
    StudentT, Uniform,
};

enum M {
    D(Box<dyn Discrete>),
    C(Box<dyn Continuous>, DefaultSpan),
}

fn model(family: &str, v: &[f64]) -> M {
    let d = |d: Box<dyn Discrete>| M::D(d);
    let c = |d: Box<dyn Continuous>, s| M::C(d, s);
    match (family, v) {
        ("binomial", &[n, p]) => d(Box::new(Binomial::new(n as u64, p).unwrap())),
        ("hypergeometric", &[a, b, c]) => {
            d(Box::new(Hypergeometric::new(a as u64, b as u64, c as u64).unwrap()))
        }
        ("poisson", &[l]) => d(Box::new(Poisson::new(l).unwrap())),
        ("normal", &[m, s]) => c(Box::new(Normal::new(m, s).unwrap()), DefaultSpan::MeanSd),
        ("studentT", &[df]) => c(Box::new(StudentT::new(df).unwrap()), DefaultSpan::Unit),
        ("exponential", &[l]) => c(Box::new(Exponential::new(l).unwrap()), DefaultSpan::Quartiles),
        ("chiSquared", &[df]) => c(Box::new(ChiSquared::new(df).unwrap()), DefaultSpan::Quartiles),
        ("uniform", &[a, b]) => c(Box::new(Uniform::new(a, b).unwrap()), DefaultSpan::Quartiles),
        _ => unreachable!(),
    }
}

#[test]
fn interval_math_matches_the_old_output() {
    let mut out = String::new();
    let cases: &[(&str, &[f64])] = &[
        ("binomial", &[10.0, 0.5]),
        ("binomial", &[1000.0, 0.01]),
        ("binomial", &[10.0, 0.0]),
        ("binomial", &[10.0, 1.0]),
        ("binomial", &[20.0, 0.0001]),
        ("binomial", &[20.0, 0.9999]),
        ("hypergeometric", &[50.0, 10.0, 5.0]),
        ("poisson", &[0.001]),
        ("poisson", &[4.0]),
        ("poisson", &[1000.0]),
        ("normal", &[0.0, 1.0]),
        ("normal", &[1000.0, 0.001]),
        ("studentT", &[10.0]),
        ("exponential", &[1.0]),
        ("chiSquared", &[4.0]),
        ("uniform", &[0.0, 1.0]),
    ];
    let ps = [1e-9, 0.01, 0.05, 0.171875, 0.5, 0.95, 0.99999, 1.0 - 1e-12, 1.0];
    let xs = [
        -1.0,
        -1e-9,
        0.0,
        1e-9,
        0.5,
        2.9999999999,
        3.0,
        3.0000000001,
        3.0000000011,
        10.0,
        1e6,
        f64::INFINITY,
    ];
    let tails = [("Left", Tail::Lower), ("Right", Tail::Upper), ("Between", Tail::Between)];
    for (family, v) in cases {
        let m = model(family, v);
        out += &format!("# {family} {v:?}\n");
        let variance = match &m {
            M::D(d) => d.variance(),
            M::C(d, _) => d.variance(),
        };
        let bounds = match &m {
            M::D(d) => default_bounds_discrete(d.as_ref()),
            M::C(d, span) => default_bounds_continuous(d.as_ref(), *span),
        };
        out += &format!("spread {:?} bounds {bounds:?}\n", spread(variance));
        for digits in [0, 2, 6] {
            out += &format!(
                "rounded {digits} {:?}\n",
                round_to_spread(1234.56789, spread(variance), digits)
            );
        }
        if let M::D(d) = &m {
            for x in xs {
                out += &format!(
                    "x {x:?} cdf {:?} upper {:?}\n",
                    discrete_cdf(d.as_ref(), x),
                    discrete_upper(d.as_ref(), x)
                );
            }
            for p in [0.0, 1e-10, 1e-9, 0.9999999999] {
                out += &format!("ub {p:?} {:?}\n", upper_bound(d.as_ref(), p));
            }
        }
        for p in ps {
            for (name, tail) in tails {
                let solved = match &m {
                    M::D(d) => solve_discrete(d.as_ref(), tail, p),
                    M::C(d, _) => solve_continuous(d.as_ref(), tail, p),
                };
                out += &format!("solve {name} {p:?} {solved:?}\n");
            }
        }
    }
    assert_eq!(out, include_str!("interval_snapshot.txt"));
}

#[test]
fn a_known_discrete_quantile() {
    // Binomial(10, 0,5): P(X ≤ 3) = 0,171875 er nøyaktig, så grensen er 3 og ikke 4.
    let d = Binomial::new(10, 0.5).unwrap();
    assert_eq!(solve_discrete(&d, Tail::Lower, 0.171875), Some((None, Some(3.0))));
    assert_eq!(solve_discrete(&d, Tail::Upper, 0.171875), Some((Some(7.0), None)));
}
