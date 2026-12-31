//! Numerikk: funksjonssampling, implisitte kurver, rotsøk ([`search`]), integrasjon
//! ([`quadrature`]), grenseanslag ([`limit`]), regresjon og sannsynlighet. Bygger bare på `setika-expr`; den symbolske
//! motoren bygger på denne craten.
// unwrap/expect bare i src, ikke i hjelpekode under tests/ og examples/ (S13, orkestratorens forslag).
#![warn(clippy::unwrap_used, clippy::expect_used)]

mod dist;
pub mod fraction;
mod func;
mod implicit;
pub mod interval;
pub mod limit;
pub mod linear;
mod ode;
pub mod quadrature;
mod regression;
mod sample;
pub mod search;
mod special;
mod stats;
mod tails;
mod viewport;

pub use dist::{
    Binomial, ChiSquared, Continuous, Discrete, Exponential, Hypergeometric, Normal, Poisson,
    StudentT, Uniform,
};
pub use implicit::implicit_curve;
pub use ode::{Effort, slope_field, solve_ivp, solve_path};
pub use regression::{
    Curve, Fit, Polynomial, RegressionError, exponential_least_squares, exponential_regression,
    inverse_proportional_regression, is_least_squares, linear_model, linear_regression,
    logarithmic_regression, logistic_regression, natural_exponential_least_squares,
    natural_exponential_regression, polynomial_regression, power_least_squares, power_regression,
    proportional_regression, r_squared, sine_regression,
};
pub use sample::{Polyline, sample_function, sample_parametric};
pub use search::{Roots, roots_in_checked};
pub use stats::{
    Bin, Quartiles, RunningSum, grouped_heights, histogram, histogram_equal_width, maximum, mean,
    median, median_by, median_places, minimum, mode_groups, product, quartile_halves, quartiles,
    quartiles_by, same_value, stddev_population, stddev_sample, sum, summarize,
    variance_population, variance_sample,
};
pub use viewport::Viewport;

mod commands;
pub mod exact;
mod inference;

pub use commands::{
    CUMULATIVE_FLAGS, DistributionCommand, cumulative_flag, distribution_command,
    distribution_command_names, leading_digits,
};
pub use inference::{
    Alternative, ChiTest, Test, binomial_test, chi_squared_fit, chi_squared_independence,
    proportion_test, t_test, two_sided_binomial_tails, welch_test, z_test,
};
pub use setika_expr::commands::Distribution as DistributionFamily;

/// `n` jevnt fordelte verdier fra og med `start` til og med `end`.
pub fn linspace(start: f64, end: f64, n: usize) -> Vec<f64> {
    match n {
        0 => Vec::new(),
        1 => vec![start],
        _ => {
            let last = (n - 1) as f64;
            (0..n).map(|i| start + (end - start) * (i as f64 / last)).collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_both_ends() {
        assert_eq!(linspace(0.0, 1.0, 3), vec![0.0, 0.5, 1.0]);
    }

    #[test]
    fn small_counts() {
        assert!(linspace(0.0, 1.0, 0).is_empty());
        assert_eq!(linspace(2.0, 3.0, 1), vec![2.0]);
    }
}
