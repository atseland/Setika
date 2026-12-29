//! Fordelingskommandoene i uttrykk: `Binomisk(10, 0.5, 3, sann)`, `Normal(μ, σ, x)` …
//!
//! Selve utregningen ligger i [`setika_num::distribution_command`]; her er koblingen til
//! konstruksjonen. Et objekt brukeren har gitt samme navn, går foran kommandoen. Fordelingen heter
//! `Normalfordeling`; `Normal` er også det gamle navnet på `Vinkelrett`. `Normal` tolkes etter
//! argumentene: tre eller fire tall er fordelingen, geometri er den vinkelrette linjen.

use setika_expr::{EmptyEnv, Expr, eval_f64};
use setika_num::distribution_command;

use crate::ObjectKind;
use crate::construction::State;

pub(crate) use setika_num::cumulative_flag as flag_value;

pub(crate) fn flag_names() -> impl Iterator<Item = &'static str> {
    setika_num::CUMULATIVE_FLAGS.iter().map(|(n, _)| *n)
}

/// Er dette et kall av en fordelingskommando med så mange argumenter?
pub(crate) fn is_call(name: &str, arity: usize) -> bool {
    distribution_command(name).is_some_and(|c| c.accepts(arity))
}

/// Er argumentet et tall (og ikke geometri)?
pub(crate) fn is_numeric(state: &State, arg: &Expr) -> bool {
    match arg {
        Expr::Symbol(name) => match state.by_name(name) {
            Ok(object) => object.kind.is_numeric() || object.kind == ObjectKind::Function,
            Err(_) => true,
        },
        Expr::Tuple(_) | Expr::List(_) | Expr::Equation { .. } => false,
        Expr::Call { name, args } => !crate::command::takes(state, name, args),
        _ => true,
    }
}

/// Skal kallet tolkes som en fordeling? Fordelingene tar bare tall, så `Normal` med geometri som
/// argumenter går videre til konstruksjonen.
pub(crate) fn claims(state: &State, name: &str, args: &[Expr]) -> bool {
    is_call(name, args.len()) && args.iter().all(|a| is_numeric(state, a))
}

/// Sannhetsordet argumentet på plass `position` er, når det er plassen til `kumulativ`.
pub(crate) fn flag_argument<'a>(name: &str, position: usize, arg: &'a Expr) -> Option<&'a str> {
    let Expr::Symbol(word) = arg else { return None };
    let place =
        distribution_command(name).and_then(setika_num::DistributionCommand::cumulative_position);
    (place == Some(position) && flag_value(word).is_some()).then_some(word)
}

/// Verdien av et kall med bare tall, `sann` og `usann` som argumenter: regnet eksakt og avrundet
/// én gang der det går, så `1 - sum` ikke blir avrundingsstøy.
pub(crate) fn value(name: &str, args: &[Expr]) -> Option<f64> {
    let command = distribution_command(name).filter(|c| c.accepts(args.len()))?;
    let number = |arg: &Expr| match arg {
        Expr::Symbol(word) => flag_value(word),
        other => eval_f64(other, &EmptyEnv).ok(),
    };
    let values = args.iter().map(number).collect::<Option<Vec<_>>>()?;
    let value = command.exact_decimal(args).unwrap_or_else(|| command.evaluate(&values));
    value.is_finite().then_some(value)
}

/// Kallet med tallargumenter; `None` når navnet ikke er en fordelingskommando.
pub(crate) fn call(name: &str, args: &[f64]) -> Option<f64> {
    let command = distribution_command(name)?;
    command.accepts(args.len()).then(|| command.evaluate(args))
}

#[cfg(test)]
mod tests {
    use crate::{Construction, ObjectKind};

    fn input(c: &mut Construction, text: &str) -> f64 {
        let expr = c.parse(text).expect(text);
        let ids = c.input(expr).expect(text);
        assert_eq!(ids.len(), 1, "{text} skal ikke lage glidere");
        c.value(ids[0]).and_then(crate::GeoValue::as_number).expect(text)
    }

    #[test]
    fn distribution_commands_are_numbers() {
        let mut c = Construction::new();
        assert!((input(&mut c, "Binomial(10, 0.5, 3, true)") - 0.171875).abs() < 1e-14);
        assert!((input(&mut c, "p = Binomisk(10, 0.5, 3, sann)") - 0.171875).abs() < 1e-14);
        // `usann` og `false` gir punktsannsynligheten, aldri den kumulative.
        let point = 120.0 / 1024.0;
        for text in
            ["Binomial(10, 0.5, 3, false)", "Binomisk(10, 0.5, 3, usann)", "Binomisk(10, 0.5, 3)"]
        {
            assert!((input(&mut c, text) - point).abs() < 1e-14, "{text}");
        }
        assert!(
            (input(&mut c, "Normal(0, 1, 1.96, sann)") - 0.975_002_104_851_779_5).abs() < 1e-14
        );
        assert!((input(&mut c, "InversNormal(0, 1, 0.975)") - 1.959_963_984_540_054).abs() < 1e-11);
        assert!((input(&mut c, "Poisson(3, 2)") - 4.5 * (-3.0f64).exp()).abs() < 1e-14);
        // Ugyldige parametre gir en udefinert verdi, ikke en feil.
        let expr = c.parse("Normal(0, -1, 2)").unwrap();
        let id = c.input(expr).unwrap()[0];
        assert!(c.value(id).is_some_and(|v| !v.is_defined()));
    }

    /// Et tall på plassen til `kumulativ` gir samme melding som i CAS, ikke et stille svar
    /// (`Binomisk(10, 0.3, 3, 4)` er nesten alltid ment som P(3 ≤ X ≤ 4)), også inne i et
    /// større uttrykk og i en funksjon.
    #[test]
    fn a_number_as_the_cumulative_flag_says_what_to_write() {
        let mut c = Construction::new();
        for (text, code) in [
            ("Binomisk(10, 0.3, 3, 4)", "dist.flagInterval"),
            ("p = 2 * Binomisk(10, 0.3, 3, 4)", "dist.flagInterval"),
            ("Binomisk(10, 0.5, 3, 0)", "dist.flagTruth"),
            ("Normal(0, 1, 1.96, 1)", "dist.flagTruth"),
            ("f(x) = Normal(0, 1, x, 2)", "dist.flagNumber"),
        ] {
            let expr = c.parse(text).unwrap();
            let found = c.input(expr);
            let Err(crate::GeoError::InvalidExpression(m)) = &found else {
                panic!("{text}: {found:?}")
            };
            assert_eq!(&*m.code, code, "{text}");
        }
    }

    #[test]
    fn parameters_become_sliders_when_asked_and_functions_work() {
        let mut c = Construction::new();
        let expr = c.parse("f(x) = Normal(0, s, x, usann)").unwrap();
        assert_eq!(
            c.input(expr.clone()),
            Err(crate::GeoError::UndefinedNames(vec!["s".to_owned()]))
        );
        let ids = c.input_with(expr, crate::Sliders::Create).unwrap();
        assert_eq!(ids.len(), 2, "funksjonen og glideren s");
        let value = c.eval_function(ids[0], &[0.0]).unwrap();
        assert!((value - 0.398_942_280_401_432_7).abs() < 1e-14);
        let expr = c.parse("g(x) = Normal(0, 1, x, true)").unwrap();
        let ids = c.input(expr).unwrap();
        assert_eq!(ids.len(), 1);
        assert!((c.eval_function(ids[0], &[0.0]).unwrap() - 0.5).abs() < 1e-14);
    }

    #[test]
    fn perpendicular_command_keeps_its_name() {
        let mut c = Construction::new();
        for text in ["A = (0, 0)", "B = (2, 0)", "C = (1, 1)", "g = Linje(A, B)"] {
            let expr = c.parse(text).unwrap();
            c.input(expr).unwrap();
        }
        let expr = c.parse("h = Normal(g, C)").unwrap();
        let id = c.input(expr).unwrap()[0];
        assert_eq!(c.get(id).unwrap().kind, ObjectKind::Line);
    }

    #[test]
    fn normal_is_read_from_its_arguments() {
        let mut c = Construction::new();
        for text in ["A = (0, 0)", "B = (2, 0)", "C = (1, 1)", "g = Linje(A, B)", "m = 0"] {
            let expr = c.parse(text).unwrap();
            c.input(expr).unwrap();
        }
        for text in ["Normal(g, C)", "Vinkelrett(g, C)", "Perpendicular(g, C)"] {
            let expr = c.parse(text).unwrap();
            let id = c.input(expr).unwrap()[0];
            assert_eq!(c.get(id).unwrap().kind, ObjectKind::Line, "{text}");
        }
        assert!((input(&mut c, "Normal(m, 1, 0, sann)") - 0.5).abs() < 1e-14);
        assert!((input(&mut c, "Normalfordeling(m, 1, 0)") - 0.5).abs() < 1e-14);
        // Geometri blir aldri en fordeling, og tall aldri en linje.
        for text in ["Normal(g, C, 1)", "Normal(1, 2)"] {
            let expr = c.parse(text).unwrap();
            let error = c.input(expr).expect_err(text).to_string();
            assert!(error.contains("Normal"), "{text}: {error}");
        }
    }

    #[test]
    fn saved_and_loaded() {
        let mut c = Construction::new();
        input(&mut c, "sannsynlighet = Binomisk(10, 0.5, 3, sann)");
        input(&mut c, "q = Normal(0, 1, 1, false)");
        let copy = Construction::import(&c.export().unwrap(), Vec::new()).unwrap();
        let values = |c: &Construction| {
            c.objects().map(|o| (o.name.clone(), o.value.as_number())).collect::<Vec<_>>()
        };
        assert_eq!(values(&copy), values(&c));
    }
}
