//! Det geometrien leser ut av oppbygningen til et uttrykk uten den symbolske motoren: polynomgrad
//! og koeffisienter. Linjer, plan, kjeglesnitt og grafsøk spør her.

use setika_expr::polynomial::{Expansion, Polynomial, mentions};
use setika_expr::{BinaryOp, BindVar, Env, Expr, UnaryOp, eval_f64};
use setika_space::Sphere;

/// Hva en gradsjekk regner som polynom.
pub(crate) struct Rules {
    variables: &'static [&'static str],
    /// Høyeste grad noe ledd kan ha; over den er graden ukjent.
    max: u32,
    /// Eksponentene som godtas når grunntallet har en variabel.
    exponents: &'static [u32],
}

/// Linjer i planet.
pub(crate) const LINE: Rules = Rules { variables: &["x", "y"], max: u32::MAX, exponents: &[1] };
/// Plan i rommet. Her godtas ingen potens av en variabel, heller ikke `^1`.
pub(crate) const PLANE: Rules =
    Rules { variables: &["x", "y", "z"], max: u32::MAX, exponents: &[] };
/// Funksjoner av `x`: en graf av grad høyst én er en rett linje.
pub(crate) const GRAPH: Rules = Rules { variables: &["x"], max: u32::MAX, exponents: &[1] };
/// Kjeglesnitt: høyst andre grad.
pub(crate) const CONIC: Rules = Rules { variables: &["x", "y"], max: 2, exponents: &[0, 1, 2] };

impl Rules {
    #[expect(clippy::float_cmp, reason = "eksponenten er et heltall")]
    fn exponent(&self, expr: &Expr) -> Option<u32> {
        let Expr::Number(n) = expr else { return None };
        let value = n.to_f64();
        self.exponents.iter().copied().find(|e| f64::from(*e) == value)
    }
}

/// Polynomgraden så langt den kan ses av oppbygningen; `None` når den ikke kan det.
pub(crate) fn degree(expr: &Expr, rules: &Rules) -> Option<u32> {
    let go = |e: &Expr| degree(e, rules);
    let constant = |e: &Expr| go(e) == Some(0);
    let found = match expr {
        Expr::Number(_) | Expr::Constant(_) => 0,
        Expr::Symbol(s) => u32::from(rules.variables.contains(&s.as_str())),
        Expr::Unary { op: UnaryOp::Neg, expr } => go(expr)?,
        Expr::Unary { expr, .. } if constant(expr) => 0,
        Expr::Binary { op, lhs, rhs } => match op {
            BinaryOp::Add | BinaryOp::Sub => go(lhs)?.max(go(rhs)?),
            BinaryOp::Mul => go(lhs)?.saturating_add(go(rhs)?),
            BinaryOp::Div if constant(rhs) => go(lhs)?,
            BinaryOp::Pow if constant(lhs) && constant(rhs) => 0,
            BinaryOp::Pow => go(lhs)?.saturating_mul(rules.exponent(rhs)?),
            _ => return None,
        },
        Expr::Call { args, .. } if args.iter().all(constant) => 0,
        _ => return None,
    };
    (found <= rules.max).then_some(found)
}

/// Er begge sidene av grad høyst én?
pub(crate) fn is_linear(lhs: &Expr, rhs: &Expr, rules: &Rules) -> bool {
    [lhs, rhs].into_iter().all(|side| degree(side, rules).is_some_and(|d| d <= 1))
}

// Koeffisientene. Selve utmultipliseringen er [`setika_expr::polynomial`].

/// Koeffisientene `[x², xy, y², x, y, 1]`.
type Quadratic = [f64; 6];

/// Koeffisientene til et uttrykk av høyst andre grad i `x` og `y`. De regnes ut ledd for ledd, så
/// store konstantledd ikke spiser presisjonen i de andre.
pub(crate) fn quadratic(expr: &Expr, env: &dyn Env) -> Option<Quadratic> {
    settled(&expanded(expr, env)?)
}

/// Kulen `f = 0` står for: like andregradsledd i `x`, `y` og `z`, ingen blandede ledd og en positiv
/// radius.
pub(crate) fn sphere(f: &Expr, env: &dyn Env) -> Option<Sphere> {
    let variables = &["x", "y", "z"];
    let constant = |e: &Expr| !mentions(e, variables);
    let p = Expansion { variables, env, max_degree: 2, constant: &constant }.polynomial(f)?;
    if p.undecided() {
        return None;
    }
    let k = p.coefficient([2, 0, 0]);
    let same = |v: f64| (v - k).abs() <= ROUNDING * k.abs();
    let mixed = [[1, 1, 0], [1, 0, 1], [0, 1, 1]].iter().any(|m| p.coefficient(*m) != 0.0);
    if k == 0.0 || mixed || !same(p.coefficient([0, 2, 0])) || !same(p.coefficient([0, 0, 2])) {
        return None;
    }
    let center = [[1, 0, 0], [0, 1, 0], [0, 0, 1]].map(|m| 0.0 - p.coefficient(m) / (2.0 * k));
    // `f` i sentrum er `−k·r²`. Lest av konstantleddet er radien forskjellen på to store tall når
    // sentrum er langt fra origo (`(x − 10⁸)² + y² + z² = 9`).
    let [x, y, z] = center;
    let env = BindVar { name: "x", value: x, parent: env };
    let env = BindVar { name: "y", value: y, parent: &env };
    let env = BindVar { name: "z", value: z, parent: &env };
    let squared = -eval_f64(f, &env).ok()? / k;
    Sphere::new(setika_space::Vec3::from(center), squared.sqrt()).ok()
}

/// Avrundingen i forholdet mellom to koeffisienter (`x²/3 + y²/3`).
const ROUNDING: f64 = 16.0 * f64::EPSILON;

fn expanded(expr: &Expr, env: &dyn Env) -> Option<Polynomial> {
    degree(expr, &CONIC)?;
    let constant = |e: &Expr| degree(e, &CONIC) == Some(0);
    let expansion = Expansion { variables: &["x", "y"], env, max_degree: 2, constant: &constant };
    expansion.polynomial(expr)
}

fn settled(p: &Polynomial) -> Option<Quadratic> {
    // En koeffisient som nesten forsvinner i leddene den er summen av, har [`Expansion`] alt regnet
    // eksakt eller med mange siffer (#178, #225). Da er null null (`0.1 y² + 0.2 y² − 0.3 y²`), og en
    // liten koeffisient den eleven skrev (#103). Lot det seg ikke avgjøre, er det ingen kurve.
    let powers = [[2, 0, 0], [1, 1, 0], [0, 2, 0], [1, 0, 0], [0, 1, 0], [0, 0, 0]];
    (!p.undecided()).then(|| powers.map(|powers| p.sum(powers)))
}

/// Koeffisientene `[a, b, c]` i `a·x + b·y + c` for et uttrykk av grad høyst én.
pub(crate) fn linear(expr: &Expr, env: &dyn Env) -> Option<[f64; 3]> {
    (degree(expr, &LINE)? <= 1).then_some(())?;
    let [.., x, y, one] = quadratic(expr, env)?;
    Some([x, y, one])
}

/// Koeffisientene `[a, b, c]` i `a·x + b·y + c` for linjen `lhs = rhs`. Regnet som ett uttrykk, så
/// ledd som opphever hverandre på tvers av likhetstegnet, blir null.
pub(crate) fn line(lhs: &Expr, rhs: &Expr, env: &dyn Env) -> Option<[f64; 3]> {
    linear(&Expr::binary(BinaryOp::Sub, lhs.clone(), rhs.clone()), env)
}

#[cfg(test)]
mod tests {
    use super::*;
    use setika_expr::{EmptyEnv, parse};

    /// Linjer, plan og kjeglesnitt deler gradsjekken; forskjellene står i [`Rules`].
    #[test]
    fn the_rules_share_one_degree_check() {
        // Uttrykket, og graden for linjer, plan og kjeglesnitt.
        type Case = (&'static str, Option<u32>, Option<u32>, Option<u32>);
        const CASES: &[Case] = &[
            ("2 pi + sqrt(2)", Some(0), Some(0), Some(0)),
            ("x/2 - 3 y + 1", Some(1), Some(1), Some(1)),
            ("x + z", Some(1), Some(1), Some(1)),
            ("x y", Some(2), Some(2), Some(2)),
            ("x y x", Some(3), Some(3), None),
            ("x^1", Some(1), None, Some(1)),
            ("(x + y)^2", None, None, Some(2)),
            ("x^0", None, None, Some(0)),
            ("x^3", None, None, None),
            ("1/x", None, None, None),
            ("sin(x)", None, None, None),
        ];
        for (text, line, plane, conic) in CASES {
            let expr = parse(text).unwrap();
            let found = [&LINE, &PLANE, &CONIC].map(|rules| degree(&expr, rules));
            assert_eq!(found, [*line, *plane, *conic], "{text}");
        }
    }

    /// Det som ikke er et polynom, og randtilfellene, for kjeglesnitt.
    #[test]
    fn what_conics_refuse() {
        let conic = |text: &str| quadratic(&parse(text).unwrap(), &EmptyEnv);
        assert_eq!(conic("x^0 + y"), None);
        assert_eq!(conic("x/(y - y)"), None);
        assert_eq!(conic("x y/4 - 2^2"), Some([0.0, 0.25, 0.0, 0.0, 0.0, -4.0]));
    }

    /// #178: den eksakte differansen av to lange tall er en koeffisient, ikke avrunding.
    #[test]
    fn a_difference_of_long_numbers_is_a_coefficient() {
        let conic = |text: &str| quadratic(&parse(text).unwrap(), &EmptyEnv);
        for long in ["100000000000000", "200000000000000", "10^17"] {
            let text = format!("x^2 + ({long} + 1) y^2 - {long} y^2 - y");
            assert_eq!(conic(&text), Some([1.0, 0.0, 1.0, 0.0, -1.0, 0.0]), "{text}");
        }
        assert_eq!(
            conic("x^2 + 0.1 y^2 + 0.2 y^2 - 0.3 y^2 - y"),
            Some([1.0, 0.0, 0.0, 0.0, -1.0, 0.0])
        );
        let line = |text: &str| linear(&parse(text).unwrap(), &EmptyEnv);
        assert_eq!(line("x + (10^17 + 1) y - 10^17 y"), Some([1.0, 1.0, 0.0]));
    }

    #[test]
    fn coefficients_of_lines_and_conics() {
        let linear = |text: &str| linear(&parse(text).unwrap(), &EmptyEnv);
        assert_eq!(linear("3 (x - 2) - y/4 + x^1"), Some([4.0, -0.25, -6.0]));
        assert_eq!(linear("x y"), None);
        let q = quadratic(&parse("(x - 1)^2 + 2 x y - y").unwrap(), &EmptyEnv);
        assert_eq!(q, Some([1.0, 2.0, 0.0, -2.0, -1.0, 1.0]));
    }
}
