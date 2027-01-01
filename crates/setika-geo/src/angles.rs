//! Gradmodus ved grensen mot den symbolske motoren, som alltid regner i radianer.
//!
//! På vei inn skrives vinklene med `°` ([`radian_form`]), og navnene står fortsatt for tallene
//! brukeren ser. På vei ut skrives svaret tilbake slik det leses i gradmodus ([`degree_form`]).
//!
//! CAS-radene og Kalkulatoren går alle gjennom denne grensen, så vinkelenheten betyr det
//! samme overalt.

use setika_expr::{BinaryOp, Constant, Expr, Number, UnaryOp, gives_angle, takes_angle};

use crate::vectors;
use setika_expr::commands::{self, CasOp, Op};

/// Gir kallet en vinkel? Vinkelen mellom tallpar skrevet rett ut regnes som de innebygde
/// funksjonene som gir en vinkel.
pub fn angle_valued(expr: &Expr) -> bool {
    matches!(expr, Expr::Call { name, args }
        if gives_angle(name) || vectors::is_literal_angle(name, args) || argument(name, args))
}

/// `Arg(z)` gir vinkelen til et komplekst tall og følger vinkelenheten som `atan` (L2-C-8, E33).
fn argument(name: &str, args: &[Expr]) -> bool {
    args.len() == 1 && commands::named(name).any(|c| c.op == Op::Cas(CasOp::Argument))
}

fn half_turn() -> Expr {
    Expr::int(180)
}

fn pi() -> Expr {
    Expr::Constant(Constant::Pi)
}

/// `Vinkel` av navn som står for en vektor skrevet rett ut (`w = [3, 6, 15]`),
/// med verdiene satt inn, så den regnes som `Vinkel` av skrevne vektorer og omregnes til grader.
/// `value_of` gir verdien et navn er definert som. Kall med navn som ikke er slike verdier,
/// beholdes: dem måler geometrien.
pub fn with_written_vectors(expr: &Expr, value_of: &dyn Fn(&str) -> Option<Expr>) -> Expr {
    let vector = |name: &str| {
        value_of(name).filter(|v| v.vector_items().is_some() && vectors::is_written_vector(v))
    };
    let resolved = |arg: &Expr| match arg {
        // Et navn på et punkt (`A = (0, 0)`) er et objekt i figuren, og det måler geometrien.
        Expr::Symbol(name) => vector(name),
        // Et tallpar, `[a, b]`, et kall av en funksjon (`r(3)`) eller et regnestykke av slike,
        // også med navngitte vektorer (`2u`), regnes ut uten figuren.
        other => Some(with_vectors(other, &vector)).filter(vectors::is_written_argument),
    };
    let rewritten = match expr {
        Expr::Call { name, args } if vectors::is_angle_command(name, args.len()) => args
            .iter()
            .map(resolved)
            .collect::<Option<Vec<_>>>()
            .map(|args| Expr::call(name.clone(), args)),
        _ => None,
    };
    rewritten.unwrap_or_else(|| expr.map_children(|c| with_written_vectors(c, value_of)))
}

/// `expr` med navnene `vector` gir en vektor for, byttet ut med vektoren.
fn with_vectors(expr: &Expr, vector: &dyn Fn(&str) -> Option<Expr>) -> Expr {
    match expr {
        Expr::Symbol(name) => vector(name).unwrap_or_else(|| expr.clone()),
        other => other.map_children(|c| with_vectors(c, vector)),
    }
}

/// Et uttrykk skrevet i gradmodus, gjort om til radianregning med samme verdi: `sin(a)` blir
/// `sin(a°)`, `asin(b)` blir `asin(b)·180/π`, og `30°` er tallet 30.
pub fn radian_form(expr: &Expr) -> Expr {
    match expr {
        Expr::Unary { op: UnaryOp::Degree, expr } => radian_form(expr),
        Expr::Call { name, args } if takes_angle(name) && args.len() == 1 => {
            Expr::call(name.clone(), vec![Expr::unary(UnaryOp::Degree, radian_form(&args[0]))])
        }
        Expr::Call { .. } if angle_valued(expr) => Expr::binary(
            BinaryOp::Mul,
            expr.map_children(radian_form),
            Expr::binary(BinaryOp::Div, half_turn(), pi()),
        ),
        other => other.map_children(radian_form),
    }
}

/// Definisjonen til en figur skrevet i gradmodus, i motorens form, som [`radian_form`]. `Vinkel(…)`
/// står: den måles for seg, i grader ([`with_measured_angles`]).
pub fn figure_form(expr: &Expr) -> Expr {
    match expr {
        Expr::Call { .. } if is_angle_call(expr) => expr.map_children(figure_form),
        Expr::Unary { op: UnaryOp::Degree, expr } => figure_form(expr),
        Expr::Call { name, args } if takes_angle(name) && args.len() == 1 => {
            Expr::call(name.clone(), vec![Expr::unary(UnaryOp::Degree, figure_form(&args[0]))])
        }
        Expr::Call { .. } if angle_valued(expr) => Expr::binary(
            BinaryOp::Mul,
            expr.map_children(figure_form),
            Expr::binary(BinaryOp::Div, half_turn(), pi()),
        ),
        other => other.map_children(figure_form),
    }
}

/// Er dette `Vinkel(…)`, uansett hva argumentene er (navn, `$n`, linjer, plan)?
pub fn is_angle_call(expr: &Expr) -> bool {
    matches!(expr, Expr::Call { name, args } if vectors::is_angle_command(name, args.len()))
}

/// Omregningen av `Vinkel(…)` av navn og `$n` som motoren selv regner ut. [`radian_form`] ser
/// raden før verdiene er satt inn og kjenner bare vinkelen mellom skrevne vektorer; her er `$n` og
/// målingene i figuren på plass. `value_of` er verdien motoren slår opp for et navn. En vinkel som
/// alt er regnet om, og et kall motoren ikke regner, står.
pub fn with_measured_angles(expr: &Expr, value_of: &dyn Fn(&str) -> Option<Expr>) -> Expr {
    if let Some(inverse) = written_inverse(expr) {
        let inside = inverse.map_children(|c| with_measured_angles(c, value_of));
        return Expr::binary(BinaryOp::Mul, inside, Expr::binary(BinaryOp::Div, half_turn(), pi()));
    }
    let inside = expr.map_children(|c| with_measured_angles(c, value_of));
    match &inside {
        Expr::Call { name, args } if vectors::is_angle_command(name, args.len()) => {
            // Med verdiene i kallet regnes vinkelen av det samme som svaret viser og avgjøres av.
            let args: Vec<Expr> = args.iter().map(|a| with_vectors(a, value_of)).collect();
            match vectors::is_literal_angle(name, &args) {
                true => Expr::binary(
                    BinaryOp::Mul,
                    Expr::call(name.clone(), args),
                    Expr::binary(BinaryOp::Div, half_turn(), pi()),
                ),
                false => inside,
            }
        }
        _ => inside,
    }
}

/// Et mål fra motoren (`Vinkel((1, 0), (0, 1))`, eller vinkelen mellom to linjer som `acos(…)`), i
/// vinkelmålet raden regner i. Inni står alt som i [`figure_form`]; er hele målet en vinkel, er den i
/// radianer og regnes om her.
pub fn measure_in_degrees(exact: &Expr) -> Expr {
    let read = |e: &Expr| with_measured_angles(e, &|_| None);
    match angle_valued(exact) {
        true => Expr::binary(
            BinaryOp::Mul,
            exact.map_children(read),
            Expr::binary(BinaryOp::Div, half_turn(), pi()),
        ),
        false => read(exact),
    }
}

/// `inverse · 180/π`, slik [`radian_form`] skriver det.
fn written_inverse(expr: &Expr) -> Option<&Expr> {
    let Expr::Binary { op: BinaryOp::Mul, lhs, rhs } = expr else { return None };
    let factor = Expr::binary(BinaryOp::Div, half_turn(), pi());
    (angle_valued(lhs) && **rhs == factor).then_some(&**lhs)
}

/// Står det en trigonometrisk funksjon eller et gradtegn i uttrykket?
fn has_angle(expr: &Expr) -> bool {
    angle_valued(expr)
        || matches!(expr, Expr::Unary { op: UnaryOp::Degree, .. })
        || matches!(expr, Expr::Call { name, .. } if takes_angle(name))
        || expr.children().into_iter().any(has_angle)
}

/// Står det en funksjon som gir en vinkel i uttrykket?
pub fn has_inverse(expr: &Expr) -> bool {
    angle_valued(expr) || expr.children().into_iter().any(has_inverse)
}

fn arithmetic(expr: &Expr) -> bool {
    use BinaryOp::{Add, Div, Mul, Pow, Sub};
    matches!(expr, Expr::Unary { .. } | Expr::Binary { op: Add | Sub | Mul | Div | Pow, .. })
}

/// Regnestykket med hver trigonometrisk funksjon byttet med en plassholder, så radianmotoren kan
/// forenkle rundt dem uten å tolke dem. `held` får funksjonene slik de leses i gradmodus.
fn skeleton(expr: &Expr, held: &mut Vec<Expr>) -> Expr {
    if let Some(inverse) = written_inverse(expr) {
        let factor = Expr::binary(BinaryOp::Div, half_turn(), pi());
        return Expr::binary(BinaryOp::Mul, skeleton(inverse, held), factor);
    }
    let mut hold = |read: Expr| {
        let at = held.iter().position(|h| *h == read).unwrap_or_else(|| {
            held.push(read);
            held.len() - 1
        });
        Expr::symbol(format!("\u{3}v{at}"))
    };
    let radian = Expr::binary(BinaryOp::Div, pi(), half_turn());
    match expr {
        // En vinkelfunksjon gir grader; radianmotoren ser den som `v·π/180`.
        Expr::Call { name, args } if angle_valued(expr) => {
            let read = Expr::call(name.clone(), args.iter().map(degree_form).collect());
            Expr::binary(BinaryOp::Mul, hold(read), radian)
        }
        Expr::Call { .. } => hold(degree_form(expr)),
        Expr::Unary { op: UnaryOp::Degree, expr } => {
            Expr::binary(BinaryOp::Mul, skeleton(expr, held), radian)
        }
        other => other.map_children(|child| skeleton(child, held)),
    }
}

fn restored(expr: &Expr, held: &[Expr]) -> Expr {
    if let Expr::Symbol(name) = expr
        && let Some(read) =
            name.strip_prefix("\u{3}v").and_then(|n| held.get(n.parse::<usize>().ok()?))
    {
        // Et holdt kall kan selv inneholde holdte kall (`decimal_in_degrees`).
        return restored(read, held);
    }
    expr.map_children(|child| restored(child, held))
}

/// Et regnestykke lest i gradmodus og forenklet, så `180/π` og `π/180` strykes mot hverandre.
fn cancelled(expr: &Expr) -> Option<Expr> {
    let mut held = Vec::new();
    let bare = skeleton(expr, &mut held);
    let simple = setika_cas::simplify(&bare).ok()?;
    Some(restored(&simple, &held))
}

/// En vinkel motoren har regnet med desimaltall (`RegSin`), regnet om til grader tall for tall:
/// `1.571·(x - 2000)` er `90·(x - 2000)`, og avstanden blir stående. Ganget ut (`90x - 180000`) er
/// vinkelen forskjellen på to store tall, og visningen ville rundet den bort. `None` når vinkelen
/// har andre tall foran, også `π/180`.
fn decimals_in_degrees(expr: &Expr) -> Option<Expr> {
    fn exact(expr: &Expr) -> bool {
        matches!(expr, Expr::Constant(_)) || expr.children().into_iter().any(exact)
    }
    match expr {
        // Tallene i en modell har tolv siffer; det siste av dem er støy etter omregningen.
        Expr::Number(n @ Number::Decimal { .. }) => {
            let degrees = setika_expr::format::round_significant(n.to_f64().to_degrees(), 11);
            Some(match degrees.fract() == 0.0 && degrees.abs() < 1e15 {
                true => Expr::int(degrees as i64),
                false => Expr::Number(Number::decimal(degrees)?),
            })
        }
        Expr::Unary { op: UnaryOp::Neg, expr } => Some(Expr::negate(decimals_in_degrees(expr)?)),
        Expr::Binary { op: BinaryOp::Mul, lhs, rhs } if !has_angle(rhs) && !exact(rhs) => {
            Some(Expr::binary(BinaryOp::Mul, decimals_in_degrees(lhs)?, (**rhs).clone()))
        }
        Expr::Binary { op: op @ (BinaryOp::Add | BinaryOp::Sub), lhs, rhs } => {
            Some(Expr::binary(*op, decimals_in_degrees(lhs)?, decimals_in_degrees(rhs)?))
        }
        _ => None,
    }
}

/// Vinkelen i grader til et radianuttrykk.
fn in_degrees(expr: &Expr) -> Expr {
    if let Expr::Unary { op: UnaryOp::Degree, expr } = expr {
        return degree_form(expr);
    }
    if let Some(read) = decimals_in_degrees(expr) {
        return read;
    }
    let product =
        Expr::binary(BinaryOp::Mul, expr.clone(), Expr::binary(BinaryOp::Div, half_turn(), pi()));
    cancelled(&product).unwrap_or_else(|| {
        Expr::binary(
            BinaryOp::Mul,
            degree_form(expr),
            Expr::binary(BinaryOp::Div, half_turn(), pi()),
        )
    })
}

/// Et radianuttrykk fra den symbolske motoren, skrevet slik det leses i gradmodus.
pub fn degree_form(expr: &Expr) -> Expr {
    if let Some(inverse) = written_inverse(expr) {
        return inverse.map_children(degree_form);
    }
    // Motoren flytter gjerne på faktoren `180/π`; da må den strykes ved forenkling.
    if arithmetic(expr)
        && has_inverse(expr)
        && let Some(read) = cancelled(expr)
    {
        return read;
    }
    match expr {
        // `v°` er `v·π/180` i radianregning.
        Expr::Unary { op: UnaryOp::Degree, expr } => Expr::binary(
            BinaryOp::Mul,
            degree_form(expr),
            Expr::binary(BinaryOp::Div, pi(), half_turn()),
        ),
        Expr::Call { name, args } if takes_angle(name) && args.len() == 1 => {
            Expr::call(name.clone(), vec![in_degrees(&args[0])])
        }
        Expr::Call { .. } if angle_valued(expr) => Expr::binary(
            BinaryOp::Mul,
            expr.map_children(degree_form),
            Expr::binary(BinaryOp::Div, pi(), half_turn()),
        ),
        other => other.map_children(degree_form),
    }
}

/// Som [`degree_form`], men uten forenkling: en definisjon som vises slik den er skrevet
/// (D345 H1), får `atan(x)` og `sin(x)` tilbake uten at `x/x` blir 1.
pub fn written_degree_form(expr: &Expr) -> Expr {
    if let Some(inverse) = written_inverse(expr) {
        return inverse.map_children(written_degree_form);
    }
    match expr {
        Expr::Call { name, args } if takes_angle(name) && args.len() == 1 => {
            let angle = match &args[0] {
                Expr::Unary { op: UnaryOp::Degree, expr } => written_degree_form(expr),
                other => in_degrees(other),
            };
            Expr::call(name.clone(), vec![angle])
        }
        other => other.map_children(written_degree_form),
    }
}

/// En vinkelfunksjon med ukjente i argumentet (`sin(x)`, `asin(x/2)`).
fn free_angle_call(expr: &Expr) -> bool {
    matches!(expr, Expr::Call { name, args }
        if (takes_angle(name) && args.len() == 1 || angle_valued(expr))
            && args.iter().any(|a| !a.free_symbols().is_empty()))
}

/// Står det en vinkelfunksjon med ukjente i argumentet i uttrykket?
pub fn has_free_angle(expr: &Expr) -> bool {
    free_angle_call(expr) || expr.children().into_iter().any(has_free_angle)
}

/// Et eksakt radiansvar med tallene avrundet av `decimal`, for gradmodus. Vinkelfunksjonene med
/// ukjente leses i grader mens `π/180` ennå er eksakt, og bare argumentene deres avrundes. Ellers
/// ville `π/180` blitt et desimaltall først, og `180/π` kunne ikke strykes mot det
/// (`sin(12500000001*x/12500000000)`, L4-C-2). Svaret er på radianform som før, så
/// [`degree_form`] leser det.
pub fn decimal_in_degrees(
    exact: &Expr,
    decimal: &dyn Fn(&Expr) -> setika_cas::Result<Expr>,
) -> setika_cas::Result<Expr> {
    fn hold(
        expr: &Expr,
        held: &mut Vec<Expr>,
        decimal: &dyn Fn(&Expr) -> setika_cas::Result<Expr>,
    ) -> setika_cas::Result<Expr> {
        if let Expr::Call { name, args } = expr
            && free_angle_call(expr)
        {
            // Argumentet er i grader; vinkelfunksjoner med tall i det regnes som grader. De med
            // ukjente holdes også, så de står i gradform til siste omregning og ikke regnes om to
            // ganger (`sin(30 + asin(x))`).
            let args = args
                .iter()
                .map(|a| decimal(&radian_form(&hold(a, held, decimal)?)))
                .collect::<Result<_, _>>()?;
            held.push(Expr::call(name.clone(), args));
            return Ok(Expr::symbol(format!("\u{3}v{}", held.len() - 1)));
        }
        expr.try_map_children(|child| hold(child, held, decimal))
    }
    let mut held = Vec::new();
    let bare = hold(&degree_form(exact), &mut held, decimal)?;
    // Vinkelfunksjonene uten ukjente regnes ut med verdien de har i grader.
    let rounded = decimal(&radian_form(&bare))?;
    Ok(radian_form(&restored(&rounded, &held)))
}

/// Motorens svar slik det leses i dokumentets vinkelenhet. `question` er spørsmålet slik det ble
/// stilt; vinkelsvar på likninger får gradtegn.
pub fn read_back(degrees: bool, question: &Expr, answer: &Expr) -> Expr {
    if !degrees {
        return answer.clone();
    }
    setika_cas::degree_solutions(question, answer)
        .unwrap_or_else(|| setika_cas::with_periods_apart(&degree_form(answer)))
}

/// Desimalformen av et svar skrevet i dokumentets vinkelenhet.
pub fn decimal(degrees: bool, read: &Expr, digits: u8) -> setika_cas::Result<Expr> {
    if !degrees {
        return setika_cas::numeric(read, digits);
    }
    // I en familie (`asin(1/3) + k·360`) blir vinkelen et tall først. Ellers sto `π` fra
    // omregningen igjen i en felles brøk med `k`.
    let read = match read.free_symbols().is_empty() {
        true => read.clone(),
        false => constant_angles(read)?,
    };
    setika_cas::numeric(&radian_form(&read), digits)
}

/// `e` med hver vinkel uten ukjente (`asin(c)`) som et tall i grader.
fn constant_angles(e: &Expr) -> setika_cas::Result<Expr> {
    match e {
        Expr::Call { .. } if angle_valued(e) && e.free_symbols().is_empty() => {
            setika_cas::numeric(&radian_form(e), 15)
        }
        other => other.try_map_children(constant_angles),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use setika_expr::{EmptyEnv, Env, eval_f64, parse, to_text};

    struct Degrees;
    impl Env for Degrees {
        fn var(&self, _: &str) -> Option<f64> {
            None
        }
        fn degrees(&self) -> bool {
            true
        }
    }

    /// Begge omskrivingene bevarer verdien.
    #[test]
    fn values_are_kept() {
        for text in [
            "sin(30)",
            "sin(30°) + 2",
            "cos(sin(90) · 60)",
            "asin(0.5)",
            "sin(asin(0.5))",
            "atan2(1, 1) / 2",
            "45° + 1",
        ] {
            let written = parse(text).unwrap();
            let meant = eval_f64(&written, &Degrees).unwrap();
            let radians = radian_form(&written);
            let inside = eval_f64(&radians, &EmptyEnv).unwrap();
            assert!((inside - meant).abs() < 1e-9, "{text}: {} gir {inside}", to_text(&radians));
            let back = degree_form(&radians);
            let shown = eval_f64(&back, &Degrees).unwrap();
            assert!((shown - meant).abs() < 1e-9, "{text}: {} gir {shown}", to_text(&back));
        }
    }

    /// Motorens svar på `atan2(1, 1)·180/π` har faktoren flyttet rundt; den skal likevel strykes.
    #[test]
    fn the_conversion_factor_cancels_wherever_the_engine_put_it() {
        for (answer, read) in [
            ("180*atan2(1, 1)/π", "atan2(1, 1)"),
            ("360*atan2(1, 1)/π", "2*atan2(1, 1)"),
            ("(π + 180*atan2(1, 1))/π", "atan2(1, 1) + 1"),
            ("180*atan(x)/π", "atan(x)"),
        ] {
            let back = degree_form(&parse(answer).unwrap());
            let written = parse(read).unwrap();
            assert!(!to_text(&back).contains('π'), "{answer}: {}", to_text(&back));
            let (a, b) = (eval_x(&back), eval_x(&written));
            assert!((a - b).abs() < 1e-9, "{answer}: {} gir {a}, ikke {b}", to_text(&back));
        }
    }

    fn eval_x(expr: &Expr) -> f64 {
        let env = setika_expr::BindVar { name: "x", value: 0.5, parent: &Degrees };
        eval_f64(expr, &env).unwrap()
    }

    #[test]
    fn the_round_trip_restores_what_was_written() {
        for text in ["sin(30)", "asin(x)", "2*cos(x + 1)", "2*asin(x)"] {
            let written = parse(text).unwrap();
            assert_eq!(to_text(&degree_form(&radian_form(&written))), to_text(&written), "{text}");
        }
    }

    /// Vinkelfunksjonen inni `asin` er også i grader, alene og i en familie av løsninger.
    #[test]
    fn decimals_of_nested_angles_are_in_degrees() {
        let value = |text: &str| to_text(&decimal(true, &parse(text).unwrap(), 6).unwrap());
        assert_eq!(value("asin(3*sin(40)/5)"), "22.6855");
        assert_eq!(value("atan(2*sin(50))"), "56.8674");
        assert_eq!(value("x = asin(sin(20)/2) + k*360"), "x = 360*k + 9.84655");
        assert_eq!(value("a*sin(20)"), "a*0.34202");
    }

    /// Et mål fra motoren er i radianer bare når det selv er en vinkel.
    #[test]
    fn a_measured_angle_becomes_degrees_once() {
        let read = |text: &str| {
            let e = measure_in_degrees(&parse(text).unwrap());
            (eval_f64(&e, &EmptyEnv).unwrap() * 1e6).round() / 1e6
        };
        assert_eq!(read("acos(1/2)"), 60.0);
        assert_eq!(read("atan(1)*(180/pi)"), 45.0);
        assert_eq!(read("2*sin(pi/6)"), 1.0);
    }
}
