//! Regresjon fra lister: modellene i [`RegressionOp`] (`RegLin(l)`, `RegPoly(l; n)` …), elevens
//! egen modell `RegModell(l; a·x² + b)` og forklaringsgraden `Forklaringsgrad(…)`. Selve
//! tilpasningen ligger i [`setika_num`].
//!
//! Kommandoene regnes ut av den symbolske motoren: svaret på `f(x) = RegLin(l)` er funksjonen
//! tilpasset punktene slik de står nå, så grafen følger punktene.
//!
//! **Egen modell.** Alle navn i modellen utenom `x` er konstanter som tilpasses, også et navn som
//! er et objekt i dokumentet (konstanten skygger det). Modellen må være lineær i konstantene; de
//! løses direkte med minste kvadrater (Q11 i docs/regresjon.md).

use setika_expr::Message;
use setika_expr::commands::{self, Arity, Op, Owner, RegressionOp};
use setika_expr::msg;
use setika_expr::{BinaryOp, BindVar, EmptyEnv, Env, Expr, Number, UnaryOp, eval_f64};
use setika_num::{
    Fit, exponential_regression, inverse_proportional_regression, linear_model, linear_regression,
    logarithmic_regression, logistic_regression, natural_exponential_regression,
    polynomial_regression, power_regression, proportional_regression, sine_regression,
};

use crate::construction::{literal, literal_value, same_number};
use crate::lists::{self, Literal};
use crate::symbolic::{self, Lookup};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Model {
    Proportional,
    Linear,
    InverseProportional,
    Polynomial,
    Exponential,
    NaturalExponential,
    Power,
    Logarithmic,
    Logistic,
    Sine,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Command {
    Fit(Model),
    RSquared,
}

/// Operasjonen i kommandoregisteret ([`setika_expr::commands`]) som utføres her.
fn command(op: RegressionOp) -> Command {
    match op {
        RegressionOp::Proportional => Command::Fit(Model::Proportional),
        RegressionOp::Linear => Command::Fit(Model::Linear),
        RegressionOp::InverseProportional => Command::Fit(Model::InverseProportional),
        RegressionOp::Polynomial => Command::Fit(Model::Polynomial),
        RegressionOp::Exponential => Command::Fit(Model::Exponential),
        RegressionOp::NaturalExponential => Command::Fit(Model::NaturalExponential),
        RegressionOp::Power => Command::Fit(Model::Power),
        RegressionOp::Logarithmic => Command::Fit(Model::Logarithmic),
        RegressionOp::Logistic => Command::Fit(Model::Logistic),
        RegressionOp::Sine => Command::Fit(Model::Sine),
        RegressionOp::Custom => Command::Fit(Model::Custom),
        RegressionOp::RSquared => Command::RSquared,
    }
}

/// Regresjonskommandoen med dette navnet, og hvor mange argumenter den tar.
fn lookup(name: &str) -> Option<(Command, Arity)> {
    let row = commands::find(Owner::Regression, name)?;
    match row.op {
        Op::Regression(op) => Some((command(op), row.arity)),
        _ => None,
    }
}

/// Er dette et kall av en regresjonskommando? Et objekt med samme navn går foran.
pub(crate) fn claims(name: &str, args: &[Expr], lookup: &dyn Lookup) -> Option<Command> {
    let (command, arity) = self::lookup(name)?;
    (arity.accepts(args.len()) && !lookup.defines(name)).then_some(command)
}

/// Modellen en definisjon tilpasser, når hele uttrykket er en regresjonskommando.
pub(crate) fn model_of(expr: &Expr) -> Option<Model> {
    let expr = match expr {
        Expr::Assign { .. } => expr.assigned_value()?,
        other => other,
    };
    let Expr::Call { name, args } = expr else { return None };
    match lookup(name)?.0 {
        Command::Fit(model) if !args.is_empty() => Some(model),
        _ => None,
    }
}

fn coordinate(e: &Expr) -> Result<f64, Message> {
    eval_f64(e, &EmptyEnv).ok().filter(|v| v.is_finite()).ok_or_else(|| msg!("fit.needsNumbers"))
}

/// Datapunktene fra en liste med punkter, eller fra en liste med x-verdier og en med y-verdier.
pub(crate) fn data(args: &[Expr]) -> Result<Vec<(f64, f64)>, Message> {
    match args {
        [points] => points_of_list(points),
        [xs, ys] => columns(xs, ys),
        _ => Err(msg!("list.pointsForm")),
    }
}

/// Datapunktene til `Forklaringsgrad(data; f)`: løse punkter, eller en liste med punkter.
pub(crate) fn r_squared_data(args: &[Expr]) -> Result<Vec<(f64, f64)>, Message> {
    if args.len() > 1 && args.iter().all(is_point) {
        return custom_points(args);
    }
    data(args)
}

fn points_of_list(points: &Expr) -> Result<Vec<(f64, f64)>, Message> {
    lists::items(&Literal, points)?
        .iter()
        .map(|p| match p {
            Expr::Tuple(v) if v.len() == 2 => Ok((coordinate(&v[0])?, coordinate(&v[1])?)),
            _ => Err(msg!("list.needsPoints")),
        })
        .collect()
}

fn columns(xs: &Expr, ys: &Expr) -> Result<Vec<(f64, f64)>, Message> {
    let xs = lists::numbers(&Literal, &lists::items(&Literal, xs)?)?;
    let ys = lists::numbers(&Literal, &lists::items(&Literal, ys)?)?;
    if xs.len() != ys.len() {
        return Err(msg!("list.equalLength"));
    }
    Ok(xs.into_iter().zip(ys).collect())
}

fn is_point(e: &Expr) -> bool {
    matches!(e, Expr::Tuple(v) if v.len() == 2)
}

/// Datapunktene og graden etter reglene til U1: punktene som argumenter, eller én liste med
/// punkter, foran semikolonet; kolonnene `RegLin(0, 1, 2; 1, 3, 4)` er x-verdiene foran og
/// y-verdiene etter; graden til `RegPoly` står etter semikolonet.
fn direct_fit(model: Model, args: &[Expr]) -> bool {
    matches!(model, Model::Power | Model::Exponential | Model::NaturalExponential)
        && matches!(Expr::call_groups("",args).1,Some([Expr::Text(method)]) if method == "L2")
}

pub(crate) fn points(model: Model, args: &[Expr]) -> Result<(Vec<(f64, f64)>, usize), Message> {
    if model == Model::Custom {
        let (data, _) = custom_parts(args)?;
        return Ok((custom_points(data)?, 0));
    }
    let (main, options) = Expr::call_groups("", args);
    let options = if direct_fit(model, args) { None } else { options };
    let degree = match (model, options) {
        (Model::Polynomial, Some([degree])) => {
            let n = coordinate(degree)?;
            if n.fract() != 0.0 || n < 1.0 {
                return Err(msg!("list.degree"));
            }
            n as usize
        }
        (Model::Polynomial, _) => return Err(msg!("list.degree")),
        _ => 1,
    };
    let columns_given = options.is_some() && model != Model::Polynomial;
    let points = match (main, options) {
        ([xs], Some([ys])) if columns_given && !is_point(xs) && !is_point(ys) => columns(xs, ys)?,
        (main, Some(ys)) if columns_given => {
            if main.len() != ys.len() {
                return Err(msg!("list.equalLength"));
            }
            main.iter()
                .zip(ys)
                .map(|(x, y)| Ok((coordinate(x)?, coordinate(y)?)))
                .collect::<Result<_, Message>>()?
        }
        (main, _) if !main.is_empty() && main.iter().all(is_point) => main
            .iter()
            .map(|p| match p {
                Expr::Tuple(v) => Ok((coordinate(&v[0])?, coordinate(&v[1])?)),
                _ => Err(msg!("list.needsPoints")),
            })
            .collect::<Result<_, Message>>()?,
        ([points], _) => points_of_list(points)?,
        ([xs, ys], _) if model == Model::Polynomial => columns(xs, ys)?,
        _ => return Err(msg!("list.pointsForm")),
    };
    Ok((points, degree))
}

/// Datapunktene og modellen i `RegModell`: modellen står etter semikolonet, eller sist.
pub(crate) fn custom_parts(args: &[Expr]) -> Result<(&[Expr], &Expr), Message> {
    match Expr::call_groups("", args) {
        (data, Some([model])) if !data.is_empty() => Ok((data, model)),
        (main, None)
            if main.len() >= 2
                && let Some((model, data)) = main.split_last() =>
        {
            Ok((data, model))
        }
        _ => Err(msg!("fit.customForm")),
    }
}

/// Datapunktene foran modellen: punkter, en liste med punkter, eller x-liste og y-liste.
fn custom_points(data: &[Expr]) -> Result<Vec<(f64, f64)>, Message> {
    if data.iter().all(is_point) {
        data.iter()
            .map(|p| match p {
                Expr::Tuple(v) => Ok((coordinate(&v[0])?, coordinate(&v[1])?)),
                _ => Err(msg!("list.needsPoints")),
            })
            .collect()
    } else {
        self::data(data)
    }
}

/// Tilpass en av de faste modellene til argumentene, der alle navn er satt inn.
fn fit(model: Model, args: &[Expr]) -> Result<Fit, Message> {
    let direct = direct_fit(model, args);
    let (points, degree) = points(model, args)?;
    match model {
        Model::Proportional => proportional_regression(&points),
        Model::Linear => linear_regression(&points),
        Model::InverseProportional => inverse_proportional_regression(&points),
        Model::Polynomial => polynomial_regression(&points, degree),
        Model::Power if direct => setika_num::power_least_squares(&points),
        Model::Exponential if direct => setika_num::exponential_least_squares(&points),
        Model::NaturalExponential if direct => {
            setika_num::natural_exponential_least_squares(&points)
        }
        Model::Exponential => exponential_regression(&points),
        Model::NaturalExponential => natural_exponential_regression(&points),
        Model::Power => power_regression(&points),
        Model::Logarithmic => logarithmic_regression(&points),
        Model::Logistic => logistic_regression(&points),
        Model::Sine => sine_regression(&points),
        Model::Custom => unreachable!("egen modell tilpasses i custom_expression"),
    }
    .map_err(|e| e.message())
}

/// Verdiene til konstantene og variabelen når en egen modell regnes ut. Regnes i radianer, som
/// tilpasningen.
struct Values<'a> {
    names: &'a [String],
    values: &'a [f64],
    var: &'a str,
    x: f64,
}

impl Env for Values<'_> {
    fn var(&self, name: &str) -> Option<f64> {
        if name == self.var {
            return Some(self.x);
        }
        self.names.iter().position(|n| n == name).map(|i| self.values[i])
    }
}

/// Konstantene i en egen modell: alle navn utenom variabelen.
pub(crate) fn constants(model: &Expr, var: &str) -> Vec<String> {
    model.free_symbols().into_iter().filter(|n| n != var).collect()
}

/// Elevens egen modell tilpasset dataene: konstantene løst med minste kvadrater og satt inn.
fn custom_expression(args: &[Expr], var: &str) -> Result<Expr, Message> {
    let (data, model) = custom_parts(args)?;
    let points = custom_points(data)?;
    let names = constants(model, var);
    if names.is_empty() {
        return Err(msg!("fit.noConstants", variable = var));
    }
    let at = |values: &[f64], x: f64| {
        eval_f64(model, &Values { names: &names, values, var, x }).unwrap_or(f64::NAN)
    };
    let zero = vec![0.0; names.len()];
    let offset: Vec<f64> = points.iter().map(|p| at(&zero, p.0)).collect();
    let columns: Vec<Vec<f64>> = (0..names.len())
        .map(|k| {
            let mut unit = zero.clone();
            unit[k] = 1.0;
            points.iter().zip(&offset).map(|(p, o)| at(&unit, p.0) - o).collect()
        })
        .collect();
    if let Some(i) = (0..points.len())
        .find(|&i| !offset[i].is_finite() || columns.iter().any(|c| !c[i].is_finite()))
    {
        return Err(msg!("fit.modelUndefined", x = points[i].0));
    }
    // Lineær i konstantene: verdien for et valg av konstanter er summen av leddene.
    let linear_at = |values: &[f64]| {
        points.iter().enumerate().all(|(i, p)| {
            let parts = (0..names.len()).map(|k| values[k] * columns[k][i]);
            let expected = offset[i] + parts.clone().sum::<f64>();
            let size = offset[i].abs() + parts.map(f64::abs).sum::<f64>();
            (at(values, p.0) - expected).abs() <= 1e-9 * size.max(1e-300)
        })
    };
    let not_linear = || msg!("fit.notLinear", names = names.join(", "));
    // Spredte valg med begge fortegn, små og store tall og desimaler avslører de fleste ledd som
    // `a^2` eller `abs(a + 3)`; nabokonstantene får motsatt fortegn.
    for trial in [0.7, -2.3, -7.9, 13.7, -0.37, 101.3, -997.1] {
        let values: Vec<f64> = (0..names.len())
            .map(|k| {
                let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
                sign * trial * (1.0 + 0.61 * k as f64)
            })
            .collect();
        if !linear_at(&values) {
            return Err(not_linear());
        }
    }
    let found = linear_model(&points, &offset, &columns).map_err(|e| e.message())?;
    // Og i løsningen selv: ellers er kurven som tegnes, ikke den som ble tilpasset
    // (`abs(a + 5000) x` ser lineær ut for alle valgene over).
    if !linear_at(&found) {
        return Err(not_linear());
    }
    let values = names
        .iter()
        .zip(found)
        .map(|(n, v)| Ok((n.clone(), literal(v).map_err(|e| e.message())?)))
        .collect::<Result<Vec<_>, Message>>()?;
    let filled = symbolic::rewrite(model, &|e| match e {
        Expr::Symbol(s) => values.iter().find(|(n, _)| n == s).map(|(_, v)| v.clone()),
        _ => None,
    });
    Ok(with_minus(&tidy(&filled)?))
}

/// `u + (−v)` skrevet `u − v`, også `u + (−v)·w`.
fn with_minus(expr: &Expr) -> Expr {
    let inner = expr.map_children(with_minus);
    let Expr::Binary { op: BinaryOp::Add, lhs, rhs } = &inner else { return inner };
    let positive = match rhs.as_ref() {
        Expr::Unary { op: UnaryOp::Neg, expr } => Some(expr.as_ref().clone()),
        Expr::Binary { op: BinaryOp::Mul, lhs: factor, rhs: rest } => match factor.as_ref() {
            Expr::Unary { op: UnaryOp::Neg, expr } => {
                Some(Expr::binary(BinaryOp::Mul, expr.as_ref().clone(), rest.as_ref().clone()))
            }
            _ => None,
        },
        _ => None,
    };
    match positive {
        Some(v) => Expr::binary(BinaryOp::Sub, lhs.as_ref().clone(), v),
        None => inner,
    }
}

/// Fjern avrundingsstøyen fra minste kvadrater (`2.0000000000000004`), og leddene og faktorene
/// som ikke sier noe: `1.9*x + 0`, `1*x^2`, og for like y-verdier `0*x + 2`, `2*1^x` og `2*x^0`.
fn tidy(expr: &Expr) -> Result<Expr, Message> {
    // `tidy` har gjort hele tall til heltall, så en 0 eller 1 står som `Integer`.
    let number = |e: &Expr, text: &str| matches!(e, Expr::Number(Number::Integer(n)) if n == text);
    Ok(match expr {
        Expr::Number(Number::Decimal { value, .. }) => symbolic::number(*value)?,
        other => match other.try_map_children(tidy)? {
            Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub, lhs, rhs } if number(&rhs, "0") => {
                *lhs
            }
            Expr::Binary { op: BinaryOp::Add, lhs, rhs } if number(&lhs, "0") => *rhs,
            Expr::Binary { op: BinaryOp::Sub, lhs, rhs } if number(&lhs, "0") => Expr::negate(*rhs),
            Expr::Binary { op: BinaryOp::Mul, lhs, rhs } if number(&lhs, "1") => *rhs,
            Expr::Binary { op: BinaryOp::Mul, lhs, rhs } if number(&rhs, "1") => *lhs,
            Expr::Binary { op: BinaryOp::Mul, lhs, rhs }
                if number(&lhs, "0") || number(&rhs, "0") =>
            {
                Expr::int(0)
            }
            Expr::Binary { op: BinaryOp::Pow, lhs, rhs }
                if number(&lhs, "1") || number(&rhs, "0") =>
            {
                Expr::int(1)
            }
            tidied => tidied,
        },
    })
}

/// Funksjonsuttrykket til den tilpassede modellen.
pub(crate) fn expression(model: Model, args: &[Expr], var: &str) -> Result<Expr, Message> {
    if model == Model::Custom {
        return custom_expression(args, var);
    }
    let fitted = fit(model, args)?;
    let expr = fitted.curve.to_expr(var).ok_or_else(|| msg!("fit.failed"))?;
    tidy(&expr)
}

/// `R² = 1 − SSres/SStot` for funksjonen `body` av `var` mot datapunktene.
pub(crate) fn r_squared(points: &[(f64, f64)], body: &Expr, var: &str) -> Result<f64, Message> {
    if points.is_empty() {
        return Err(msg!("list.empty"));
    }
    let predicted = |x: f64| {
        eval_f64(body, &BindVar { name: var, value: x, parent: &EmptyEnv }).unwrap_or(f64::NAN)
    };
    Ok(setika_num::r_squared(points, predicted))
}

/// Går modellen `body` nøyaktig gjennom alle punktene? `written` er dataene slik de er skrevet, for
/// et tall med flere siffer enn flyttallet har, er ikke det tallet modellen ble regnet mot.
pub(crate) fn passes_through(
    written: &[Expr],
    points: &[(f64, f64)],
    body: &Expr,
    var: &str,
) -> bool {
    fn short(e: &Expr) -> bool {
        literal_value(e).is_none_or(|v| same_number(e, v)) && e.children().into_iter().all(short)
    }
    written.iter().all(short)
        && points.iter().all(|&(x, y)| {
            let (Ok(x), Ok(y)) = (literal(x), literal(y)) else { return false };
            setika_cas::substitute(body, var, &x).is_ok_and(|v| setika_cas::same_value(&v, &y))
        })
}

/// Flest datapunkter [`is_exact`] prøver; med flere regnes tilpasningen som avrundet.
const MAX_CHECKED: usize = 300;

/// Er koeffisientene i tilpasningen `body` nøyaktig de minste kvadraters metode gir? De er flyttall, så
/// `RegLin((0, 0), (1, 1), (2, 1), (3, 2))` er `0.6x + 0.1`, mens `1/3` bare finnes avrundet. For et
/// polynom er avvikene ganget med hver potens av `x` da til sammen 0. Andre modeller er eksakte når de går
/// gjennom alle punktene.
pub(crate) fn is_exact(model: Model, written: &[Expr], body: &Expr, var: &str) -> bool {
    fn plain(e: &Expr) -> bool {
        match literal_value(e) {
            Some(v) => same_number(e, v),
            None => {
                (matches!(e, Expr::Tuple(_) | Expr::List(_)) || e.as_options().is_some())
                    && e.children().into_iter().all(plain)
            }
        }
    }
    let Ok((points, degree)) = points(model, written) else { return false };
    let powers = match model {
        Model::Proportional => 1..=1,
        Model::Linear | Model::Polynomial => 0..=degree,
        Model::Custom => return false,
        _ => return passes_through(written, &points, body, var),
    };
    if points.len() > MAX_CHECKED || !written.iter().all(plain) {
        return false;
    }
    setika_num::is_least_squares(&points, body, var, powers)
}

impl crate::Construction {
    /// Forklaringsgraden til et objekt definert av en regresjon; `None` for andre objekter.
    pub fn regression_r_squared(&self, id: crate::ObjectId) -> Option<f64> {
        let object = self.get(id)?;
        model_of(object.definition.expr()?)?;
        let ask = Expr::call(
            commands::norwegian(Op::Regression(RegressionOp::RSquared)),
            vec![Expr::symbol(object.name.clone())],
        );
        let answer = symbolic::evaluate(&ask, &symbolic::lookup(self)).ok()?;
        eval_f64(&answer, &EmptyEnv).ok().filter(|v| v.is_finite())
    }
}

impl crate::GeoObject {
    /// Er objektet definert av en regresjon?
    pub fn is_regression(&self) -> bool {
        self.definition.expr().and_then(model_of).is_some()
    }
}
