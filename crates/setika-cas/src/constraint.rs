//! Definisjonsmengden: betingelsene for at et uttrykk er et reelt tall, og om de holder. Alt om
//! dette står her.
//!
//! [`as_written`] leser betingelsene ut av uttrykket slik brukeren skrev det (før forenklingen
//! kan fjerne dem), [`domain`] av kanonisk form. Begge bruker [`function_conditions`].

use num_integer::Integer;
use num_traits::{Signed, ToPrimitive};
use setika_expr::commands::CasOp;
use setika_expr::{BinaryOp, Expr, RelOp, UnaryOp, msg};

use crate::condition::Assumptions;
use crate::convert;
use crate::error::{CasError, Result, unsupported};
use crate::node::{self, Cn, Node};
use crate::numeric::{self, Fun};
use crate::sign;
use crate::simplify;
use crate::solve::Root;

/// Betingelser for at et uttrykk skal være definert.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Constraint {
    NonZero(Node),
    Positive(Node),
    NonNegative(Node),
}

impl Constraint {
    pub(crate) fn argument(&self) -> &Node {
        match self {
            Constraint::NonZero(n) | Constraint::Positive(n) | Constraint::NonNegative(n) => n,
        }
    }

    /// Kravet med verdiene satt inn samtidig, forenklet. `None` når det ikke lenger er et krav til en
    /// bokstav, eller argumentet ikke har en verdi der.
    fn replaced(&self, values: &[(String, Node)]) -> Option<Constraint> {
        let temporary = crate::placeholder::simultaneous;
        let mut g = self.argument().clone();
        for (i, (var, _)) in values.iter().enumerate() {
            g = g.subs(var, &node::sym(&temporary(i)));
        }
        for (i, (_, value)) in values.iter().enumerate() {
            g = g.subs(&temporary(i), value);
        }
        let g = simplify::simplify(&g).ok()?;
        let without_value = |n: &Node| matches!(n, Node::Undefined | Node::Const(Cn::I));
        (g.has_symbols() && !g.any(&without_value)).then_some(match self {
            Constraint::NonZero(_) => Constraint::NonZero(g),
            Constraint::Positive(_) => Constraint::Positive(g),
            Constraint::NonNegative(_) => Constraint::NonNegative(g),
        })
    }

    pub(crate) fn subs(&self, var: &str, value: &Node) -> Constraint {
        match self {
            Constraint::NonZero(n) => Constraint::NonZero(n.subs(var, value)),
            Constraint::Positive(n) => Constraint::Positive(n.subs(var, value)),
            Constraint::NonNegative(n) => Constraint::NonNegative(n.subs(var, value)),
        }
    }

    /// Er betingelsen bevist sann for alle verdier symbolene kan ha under antakelsene `a`?
    pub(crate) fn proven(&self, a: &Assumptions) -> bool {
        match self {
            Constraint::NonZero(g) => sign::nonzero(g, a),
            Constraint::Positive(g) => sign::positive(g, a),
            Constraint::NonNegative(g) => sign::nonneg(g, a),
        }
    }

    /// Tillater betingelsen at argumentet har flyttallsverdien `v`? Uten slingringsmonn.
    pub(crate) fn admits(&self, v: f64) -> bool {
        match self {
            Constraint::NonZero(_) => v != 0.0 && !v.is_nan(),
            Constraint::Positive(_) => v > 0.0,
            Constraint::NonNegative(_) => v >= 0.0,
        }
    }

    /// Holder betingelsen i en hel omegn av et punkt der argumentet har den eksakte verdien
    /// `value`? `≠ 0` krever kjent fortegn, de andre positivt.
    pub(crate) fn holds_around(&self, value: &Node) -> bool {
        let sign = simplify::sign(value);
        match self {
            Constraint::NonZero(_) => matches!(sign, Some(1 | -1)),
            Constraint::Positive(_) | Constraint::NonNegative(_) => sign == Some(1),
        }
    }

    /// Brytes betingelsen ikke når tilordningen settes inn? Det som ikke kan regnes ut, godtas.
    pub(crate) fn allows(&self, assignment: &[(String, Node)], exact: bool) -> bool {
        let value = assignment.iter().fold(self.argument().clone(), |acc, (v, x)| acc.subs(v, x));
        self.satisfied(&value, exact) != Some(false)
    }

    /// Holder betingelsen i roten `root`?
    pub(crate) fn holds(&self, var: &str, root: &Root) -> bool {
        self.satisfied(&self.argument().subs(var, &root.sample()), root.exact) == Some(true)
    }

    /// Holder betingelsen når argumentet har fått verdien `g`? `exact` sier om verdiene som er
    /// satt inn er eksakte. `None` når verdien ikke kan regnes ut.
    pub(crate) fn satisfied(&self, g: &Node, exact: bool) -> Option<bool> {
        if *g == Node::Undefined {
            return Some(false);
        }
        if g.has_symbols() {
            return Some(
                !(matches!(self, Constraint::NonZero(_) | Constraint::Positive(_))
                    && simplify::is_zero(g)),
            );
        }
        if g.any(&|x| *x == Node::Const(Cn::I)) {
            // Numeriske komplekse røtter kan ikke kontrolleres eksakt.
            return Some(
                !(matches!(self, Constraint::NonZero(_)) && exact && simplify::is_zero(g)),
            );
        }
        let v = numeric::value(g)?;
        // En liten eksakt verdi er bare null når det kan bevises.
        let proven = if v.abs() >= 1e-9 {
            None
        } else if exact {
            simplify::sign(g)
        } else {
            Some(0)
        };
        let v = proven.map_or(v, f64::from);
        Some(match self {
            Constraint::NonZero(_) => v != 0.0 || proven.is_none(),
            Constraint::Positive(_) => v > 0.0,
            Constraint::NonNegative(_) => v >= 0.0,
        })
    }
}

/// Er en av betingelsene brutt i en del av `(low, high)`? Prøves midt i hver del mellom
/// betingelsenes nullpunkter og i et jevnt rutenett. Enkeltpunkter (`≠ 0`) teller ikke.
pub(crate) fn broken_between(conditions: &[Constraint], var: &str, low: f64, high: f64) -> bool {
    let (low, high) = (low.max(-1e6), high.min(1e6));
    conditions.iter().any(|c| {
        if matches!(c, Constraint::NonZero(_)) {
            return false;
        }
        let Ok(fun) = Fun::new(c.argument(), var) else { return false };
        let mut cuts = vec![low, high];
        cuts.extend((1..200).map(|i| low + (high - low) * f64::from(i) / 200.0));
        cuts.extend(numeric::roots_in(&|t| fun.at(t), low, high));
        cuts.sort_by(f64::total_cmp);
        cuts.windows(2).filter(|w| w[1] - w[0] > 1e-9 * w[1].abs().max(1.0)).any(|w| {
            let v = fun.at(f64::midpoint(w[0], w[1]));
            v.is_nan() || v < -1e-9
        })
    })
}

// Slik uttrykket er skrevet.

thread_local! {
    /// Svarene fra kommandoer inni det som løses (`Integral(…)` i `Løs(Integral(…) = 12; m)`).
    static COMPUTED: std::cell::RefCell<Vec<Expr>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Svar fra kommandoer inni det som løses, med et uttrykk som stiller kravene de bærer
    /// ([`demands`]): `1/x` fra `Deriver(ln(x))` med `ln(x)`.
    static DERIVED: std::cell::RefCell<Vec<(Expr, Expr)>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// Funksjonene fra [`DERIVED`] som [`as_written`] leser nå.
    static READING: std::cell::RefCell<Vec<Expr>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Hvor mange kommandoer som er i gang, ytterste først.
    static RUNNING: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Er en utregning i gang som skal huske deriverte utenfor kommandoer også?
    static REMEMBERING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Kommandoen som sist ble ferdig, og hvor i [`DERIVED`] det den husket begynner.
    static FINISHED: std::cell::Cell<Option<(CasOp, usize)>> = const { std::cell::Cell::new(None) };
}

/// Kjør kommandoen `name`. Svaret huskes som utregnet (ikke skrevet av brukeren) så lenge kommandoen
/// utenfor er i gang, og [`as_written`] leser ikke betingelser ut av det, bare dem svaret bærer med seg
/// fra argumentene `args` ([`demands`]): `Løs(Deriver(x² ln x) = 0)` skal ikke gi `x = 0`, og
/// `Løs(Integral(sqrt(x)^2) = 1/2)` ikke `x = -1` (KR12, G3 og #281). `None` når kommandoen regnes ut
/// av en kommando inni, som har lest argumentene.
pub fn command_scope<E>(
    name: &str,
    args: Option<&[Expr]>,
    run: impl FnOnce() -> std::result::Result<Expr, E>,
) -> std::result::Result<Expr, E> {
    let op = crate::command_op(name);
    let carries = op.is_some_and(carries);
    let nested = RUNNING.with(|r| r.replace(r.get() + 1)) > 0;
    // Den ytterste kommandoen ser ikke deriverte som står ved siden av den.
    let beside = if nested { Vec::new() } else { DERIVED.with(std::cell::RefCell::take) };
    let marks = (COMPUTED.with(|c| c.borrow().len()), DERIVED.with(|c| c.borrow().len()));
    let result = run();
    RUNNING.with(|r| r.set(r.get() - 1));
    let remembers = carries && (nested || REMEMBERING.get());
    // Kravene leses mens svarene fra kommandoene inni huskes.
    let own = match (&result, op, args) {
        (Ok(answer), Some(op), Some(args)) if remembers => carried(answer, op, args),
        _ => Vec::new(),
    };
    COMPUTED.with(|c| c.borrow_mut().truncate(marks.0));
    // Det samme svaret regnet ut inni (geo sender `f(x)` videre til motoren som `ln(x)`) beholder
    // kravene sine, så betingelsene i den utfoldede funksjonen også følger med.
    let mut inner = DERIVED.with(|c| c.borrow_mut().split_off(marks.1));
    // Med verdiene satt inn gjelder kravene andre steder, også når svaret er det samme som før
    // (`x^2 - 2` med `-x` for `x`): bare det den samme kommandoen leste, står.
    if op == Some(CasOp::Substitute) {
        let same = FINISHED.get().filter(|(last, _)| args.is_none() && *last == CasOp::Substitute);
        let own_from = same.map_or(usize::MAX, |(_, from)| from.saturating_sub(marks.1));
        inner.drain(..own_from.min(inner.len()));
    }
    FINISHED.set(op.map(|op| (op, DERIVED.with(|c| c.borrow().len()))));
    if !nested {
        DERIVED.with(|c| c.replace(beside));
    }
    let Ok(answer) = &result else { return result };
    // Den deriverte er bare definert der den selv er det også: betingelsene i svaret leses.
    if nested && op != Some(CasOp::Derivative) {
        COMPUTED.with(|c| c.borrow_mut().push(answer.clone()));
    }
    if remembers {
        let values = values_in(answer);
        DERIVED.with(|c| {
            let mut c = c.borrow_mut();
            c.extend(inner.into_iter().filter(|(d, _)| values.contains(d)));
            c.extend(own);
        });
    }
    result
}

/// Verdien i svaret `answer` uten vilkårene, og koordinatene i en vektor: en likning mellom vektorer
/// løses koordinat for koordinat.
fn values_in(answer: &Expr) -> Vec<Expr> {
    let (value, _) = crate::split_conditions(answer);
    let coordinates: Vec<Expr> = value.coordinates().unwrap_or_default().to_vec();
    std::iter::once(value).chain(coordinates).collect()
}

/// `answer` er svaret på rekken eller produktet `name`, satt sammen ledd for ledd uten en kommando
/// inni som leser argumentene `args`: leddet, løpevariabelen og grensene.
pub fn remember_answer(answer: &Expr, name: &str, args: &[Expr]) {
    if !REMEMBERING.get() && RUNNING.get() == 0 {
        return;
    }
    if let Some(op) = crate::command_op(name).filter(|op| carries(*op)) {
        let own = carried(answer, op, args);
        DERIVED.with(|c| c.borrow_mut().extend(own));
    }
}

/// Svaret med uttrykkene som stiller kravene det bærer, slik [`DERIVED`] husker dem.
fn carried(answer: &Expr, op: CasOp, args: &[Expr]) -> Vec<(Expr, Expr)> {
    let mut from = Vec::new();
    // Den deriverte står med funksjonen selv: `x^x` har en verdi i -2, men ingen derivert.
    if op == CasOp::Derivative
        && let Some(f) = args.first()
    {
        from.push(f.assigned_value().unwrap_or(f).clone());
    }
    from.extend(demands(op, args).and_then(asking));
    let values = values_in(answer);
    from.iter().flat_map(|f| values.iter().map(|v| (v.clone(), f.clone()))).collect()
}

/// Bærer svaret på kommandoen kravene uttrykket i den stiller ([`demands`])?
fn carries(op: CasOp) -> bool {
    demands_from(op).is_some()
}

/// Bærer svaret på kommandoen `name` kravene uttrykket i den stiller?
pub fn carries_conditions(name: &str) -> bool {
    crate::command_op(name).is_some_and(carries)
}

/// Hva svaret på en kommando arver kravene av.
enum From {
    /// Uttrykket i første argument, slik det er skrevet.
    Written,
    /// En av sidene i likningen i første argument, høyre når den er sann.
    Side(bool),
    /// Uttrykket med verdiene satt inn.
    Substituted,
    /// Uttrykket der variabelen er bundet mellom grenser.
    Integral,
    /// Uttrykket nær et punkt.
    Limit,
    /// Alle leddene i en rekke.
    Terms,
}

/// Den ene tabellen over kommandoer som bærer krav: svaret er uttrykket, eller regnet av det, og er
/// bare definert der uttrykket er det. `None` for de andre (`Løs`, `Nullpunkt`, `Taylor`).
fn demands_from(op: CasOp) -> Option<From> {
    Some(match op {
        CasOp::Derivative
        | CasOp::Simplify
        | CasOp::Expand
        | CasOp::Factor
        | CasOp::ComplexFactor
        | CasOp::PartialFractions
        | CasOp::Numeric => From::Written,
        CasOp::LeftSide => From::Side(false),
        CasOp::RightSide => From::Side(true),
        CasOp::Substitute => From::Substituted,
        CasOp::Integral | CasOp::IntegralBetween => From::Integral,
        CasOp::Limit => From::Limit,
        CasOp::Sum | CasOp::Product => From::Terms,
        _ => return None,
    })
}

/// Kravene svaret på kommandoen `op` med `args` bærer, for alle bokstavene som er igjen i det. Dette
/// er den eneste regelen: den brukes når kommandoen regnes ut ([`command_scope`]), og når kallet står
/// i et uttrykk som leses slik det er skrevet ([`as_written`]). `None` når kommandoen ikke bærer krav,
/// eller argumentene ikke kan leses.
fn demands(op: CasOp, args: &[Expr]) -> Option<Vec<Constraint>> {
    let first = args.first()?;
    Some(match demands_from(op)? {
        From::Written => all_written(first.assigned_value().unwrap_or(first)),
        From::Side(right) => {
            let [Expr::Equation { lhs, rhs }] = args else { return None };
            all_written(if right { rhs } else { lhs })
        }
        From::Substituted => {
            let pairs = crate::command::substitution_pairs(&args[1..])?;
            let f = first.assigned_value().unwrap_or(first);
            let used = f.free_symbols();
            let mut out: Vec<Constraint> = pairs
                .iter()
                .filter(|(var, _)| used.contains(var))
                .flat_map(|(_, value)| all_written(value))
                .collect();
            let values: Vec<(String, Node)> = pairs
                .iter()
                .map(|(var, value)| Some((var.clone(), convert::from_expr(value).ok()?)))
                .collect::<Option<_>>()?;
            out.extend(all_written(f).iter().filter_map(|c| c.replaced(&values)));
            out
        }
        From::Integral => {
            let between;
            let args = match op {
                CasOp::IntegralBetween => {
                    between = crate::command::integral_between(args)?;
                    between.as_slice()
                }
                _ => args,
            };
            let (f, var, bounds) = crate::command::over_variable(args, false)?;
            at_ends(&f, &var, bounds, true)
        }
        From::Limit => {
            let (f, var, bounds) = crate::command::over_variable(args, true)?;
            at_ends(&f, &var, bounds, false)
        }
        From::Terms => {
            let flat = setika_expr::commands::series_arguments(args);
            let [term, index, from, to] = flat.as_deref().unwrap_or(args) else { return None };
            let (var, body) = crate::series::index_of(term, index).ok()?;
            in_terms(&body, &var, from, to)
        }
    })
}

/// Alle kravene uttrykket stiller slik det er skrevet, uansett bokstav.
fn all_written(e: &Expr) -> Vec<Constraint> {
    let mut out = Vec::new();
    for var in e.free_symbols() {
        as_written(e, &var, &mut out);
    }
    out
}

/// Kravene til et integral eller en grense av `f` i variabelen `over`. Det som ikke har med variabelen
/// å gjøre, gjelder som det er, også i grensene `ends`. Et integral og en grense finnes bare der `f`
/// gjør det helt inntil endene, så et krav om fortegn gjelder der også; randen er med, og en nevner
/// gir ingen betingelse, som i [`computed_range`]. Et ubestemt integral (`open`, uten ender) finnes
/// bare der `f` gjør det.
fn at_ends(f: &Expr, over: &str, ends: &[Expr], open: bool) -> Vec<Constraint> {
    let mut kept: Vec<Constraint> = ends.iter().flat_map(all_written).collect();
    let at: Vec<Node> = ends.iter().filter_map(|b| convert::from_expr(b).ok()).collect();
    for c in all_written(f) {
        if !c.argument().depends_on(over) {
            kept.push(c);
            continue;
        }
        let (Constraint::Positive(g) | Constraint::NonNegative(g)) = c else { continue };
        if ends.is_empty() && open {
            kept.push(Constraint::NonNegative(g));
            continue;
        }
        let g = Constraint::NonNegative(g);
        kept.extend(at.iter().filter_map(|end| g.replaced(&[(over.to_owned(), end.clone())])));
    }
    kept
}

/// Så mange ledd i en rekke leses ett for ett.
const READ_TERMS: i64 = 100;

/// Kravene til leddene `body` når `index` går fra `from` til `to`: summen finnes bare når hvert ledd
/// gjør det. Løpevariabelen finnes ikke i svaret. Med mange ledd, eller en ukjent grense, leses
/// endene; et krav bare om bokstaven i grensen (`k/k` for k = n) er ikke med, for da er rekken tom
/// eller leddene telles fra den kjente enden.
fn in_terms(body: &Expr, index: &str, from: &Expr, to: &Expr) -> Vec<Constraint> {
    let ends = [from, to].map(|e| convert::from_expr(e).and_then(|n| simplify::simplify(&n)).ok());
    let whole =
        |e: &Option<Node>| e.as_ref()?.as_num().filter(|r| r.is_integer())?.numer().to_i64();
    let at: Vec<Node> = match (whole(&ends[0]), whole(&ends[1])) {
        (Some(a), Some(b)) if b < a => return Vec::new(),
        (Some(a), Some(b)) if b - a < READ_TERMS => (a..=b).map(node::n).collect(),
        _ => ends.into_iter().flatten().collect(),
    };
    let counted: Vec<String> = [from, to].iter().flat_map(|e| e.free_symbols()).collect();
    let mut kept = Vec::new();
    for c in all_written(body) {
        if !c.argument().depends_on(index) {
            kept.push(c);
            continue;
        }
        kept.extend(
            at.iter()
                .filter_map(|k| c.replaced(&[(index.to_owned(), k.clone())]))
                .filter(|c| c.argument().symbols().iter().any(|s| !counted.contains(s))),
        );
    }
    kept.extend([from, to].into_iter().flat_map(all_written));
    kept
}

/// Kravene samlet i ett uttrykk som stiller dem. Et krav som alltid holder, er ikke med.
fn asking(list: Vec<Constraint>) -> Option<Expr> {
    let none = Assumptions::new();
    let kept = crate::condition::tidy(list).into_iter().filter(|c| !c.proven(&none));
    let asks = |c: Constraint| {
        let g = convert::to_expr(c.argument()).ok()?;
        Some(match c {
            Constraint::NonZero(_) => Expr::binary(BinaryOp::Div, Expr::int(1), g),
            Constraint::Positive(_) => Expr::call("ln", vec![g]),
            Constraint::NonNegative(_) => Expr::call("sqrt", vec![g]),
        })
    };
    kept.filter_map(asks).reduce(|a, b| Expr::binary(BinaryOp::Add, a, b))
}

/// Kjør en utregning som husker de deriverte den regner ut ([`derived_since`]), også de som ikke
/// står i en kommando (`f'(-1)`). De glemmes når utregningen er ferdig.
pub fn remembering_derivatives<T>(run: impl FnOnce() -> T) -> T {
    let outer = REMEMBERING.replace(true);
    let mark = derived_mark();
    let result = run();
    DERIVED.with(|c| c.borrow_mut().truncate(mark));
    REMEMBERING.set(outer);
    result
}

/// `derivative` er den deriverte av `function`, regnet ut uten [`command_scope`] (`f'(x)`).
/// Kommandoen den står i, leser betingelsene i begge. Koordinatene i en vektor huskes hver for seg:
/// en likning mellom vektorer løses koordinat for koordinat.
pub fn remember_derivative(derivative: &Expr, function: &Expr) {
    if !REMEMBERING.get() && RUNNING.get() == 0 {
        return;
    }
    let coordinates = derivative.coordinates().unwrap_or_default();
    DERIVED.with(|c| {
        c.borrow_mut().extend(
            std::iter::once(derivative).chain(coordinates).map(|d| (d.clone(), function.clone())),
        );
    });
}

/// Hvor mange deriverte som huskes nå, til [`derived_since`].
pub fn derived_mark() -> usize {
    DERIVED.with(|c| c.borrow().len())
}

/// De deriverte som er husket etter `mark`, med funksjonen de er derivert av.
pub fn derived_since(mark: usize) -> Vec<(Expr, Expr)> {
    DERIVED.with(|c| c.borrow().get(mark..).unwrap_or_default().to_vec())
}

/// De deriverte som er husket etter `mark`, byttes med `pairs`: argumentet er satt inn.
pub fn replace_derived(mark: usize, pairs: Vec<(Expr, Expr)>) {
    DERIVED.with(|c| {
        let mut c = c.borrow_mut();
        c.truncate(mark);
        c.extend(pairs);
    });
}

/// Verdiene i `values` som gjør uttrykket udefinert, fordi et krav i det slik det er skrevet, er
/// brutt der (`ln(x)` i -1, `(x² - 1)/(x - 1)` i 1): den ene når den er nok, ellers alle tallene
/// sammen (`ln(x + y)` i -1 og 0). Tom når det ikke kan avgjøres. Er `derived` sant, er det den
/// deriverte av `function` som får verdiene: `x^x` har en verdi i -2, men ingen derivert.
pub fn undefined_where(
    function: &Expr,
    values: &[(String, Expr)],
    derived: bool,
) -> Vec<(String, Expr)> {
    crate::budget::run(&[function], || {
        let mut required = Vec::new();
        for (var, _) in values {
            collect(function, var, (!derived).then_some(values), &mut required);
        }
        let at = values
            .iter()
            .map(|(_, value)| convert::from_expr(value))
            .collect::<Result<Vec<Node>>>()?;
        let broken = |set: &[usize]| {
            let chosen: Vec<_> = set.iter().map(|&i| values[i].clone()).collect();
            required.iter().any(|c| {
                let g = set
                    .iter()
                    .fold(c.argument().clone(), |g, &i| g.subs(values[i].0.as_str(), &at[i]));
                c.satisfied(&g, true) == Some(false)
            }) || crate::solve::uncountable(function, &chosen)
        };
        if let Some(one) = (0..values.len()).find(|&i| broken(&[i])) {
            return Ok(vec![values[one].clone()]);
        }
        let numbers: Vec<usize> = (0..values.len()).filter(|&i| !at[i].has_symbols()).collect();
        if numbers.len() > 1 && broken(&numbers) {
            return Ok(numbers.into_iter().map(|i| values[i].clone()).collect());
        }
        Ok(Vec::new())
    })
    .unwrap_or_default()
}

/// Bryter tallet `expr` et krav regnearten ytterst i det stiller: en nevner som er 0, et grunntall
/// eller et argument utenfor definisjonsmengden? Delene inni leses ikke. Fakultet er ikke med:
/// `(-0.5)!` regnes ut. En forskjell fra grensen som er så liten at fortegnet ikke kan bevises, er
/// ikke et brudd.
pub(crate) fn breaks_own_condition(expr: &Expr) -> bool {
    let broken = |c: &Constraint| {
        let g = c.argument();
        c.satisfied(g, true) == Some(false)
            && (simplify::sign(g).is_some() || numeric::value(g).is_none_or(|v| v.abs() >= 1e-9))
    };
    crate::budget::run(&[expr], || {
        Ok(match expr {
            Expr::Binary { op: BinaryOp::Div, rhs, .. } => {
                broken(&Constraint::NonZero(convert::from_expr(rhs)?))
            }
            Expr::Binary { op: BinaryOp::Pow, lhs, rhs } => {
                let make = exponent_needs(&convert::from_expr(rhs)?).and_then(Needs::constraint);
                match make {
                    Some(make) => broken(&make(convert::from_expr(lhs)?)),
                    None => false,
                }
            }
            Expr::Call { name, args } if name != "factorial" => {
                let args = args.iter().map(convert::from_expr).collect::<Result<Vec<Node>>>()?;
                match function_conditions(name, &args) {
                    Some(conditions) => conditions.iter().any(broken),
                    None => outside_numbers(name, &args),
                }
            }
            _ => false,
        })
    })
    .unwrap_or(false)
}

/// Feilen «Ikke definert for x = -1» for verdiene [`undefined_where`] fant.
pub fn undefined_message(at: &[(String, Expr)]) -> Option<setika_expr::Message> {
    let ((variable, first), rest) = at.split_first()?;
    let mut value = setika_expr::display_text(first);
    for (name, other) in rest {
        value.push_str(&format!(", {name} = {}", setika_expr::display_text(other)));
    }
    Some(msg!("cas.undefinedAt", variable = variable, value = value))
}

/// Finn definisjonsbetingelsene slik uttrykket er skrevet, for dem som avhenger av `var`. Svar
/// fra kommandoer inni oppgaven hoppes over: nevneren i antideriverten `(12m − cos 6m + 1)/m` er
/// ikke et unntak fra definisjonsmengden til `∫₀⁶ (sin(m x) + 2) dx = 12`.
pub(crate) fn as_written(expr: &Expr, var: &str, out: &mut Vec<Constraint>) {
    collect(expr, var, None, out);
}

/// Som [`as_written`]. Med `values` leses kravene i ett punkt: en variabel eksponent får verdien sin
/// først, så `x^x` i -2 er `x^(-2)`.
fn collect(expr: &Expr, var: &str, values: Option<&[(String, Expr)]>, out: &mut Vec<Constraint>) {
    // Funksjonene som er derivert til `expr`. En som allerede leses lenger ute hoppes over: den
    // deriverte av `e^x` er `e^x`, og den ville ellers lest seg selv uten ende.
    let functions: Vec<Expr> = DERIVED.with(|c| {
        let c = c.borrow();
        c.iter().filter(|(d, _)| d == expr).map(|(_, f)| f.clone()).collect()
    });
    // De huskes til den ytterste er lest: med `e^x + 1`, `e^x + 2`, … står `e^x` i dem alle.
    let outermost = READING.with(|r| r.borrow().is_empty());
    for function in functions {
        if READING.with(|r| r.borrow().contains(&function)) {
            continue;
        }
        READING.with(|r| r.borrow_mut().push(function.clone()));
        collect(&function, var, None, out);
    }
    if outermost {
        READING.with(|r| r.borrow_mut().clear());
    }
    if COMPUTED.with(|c| c.borrow().contains(expr)) {
        return;
    }
    let add = |out: &mut Vec<Constraint>, e: &Expr, make: fn(Node) -> Constraint| {
        if e.free_symbols().contains(var)
            && let Ok(n) = convert::from_expr(e)
        {
            out.push(make(n));
        }
    };
    match expr {
        Expr::Binary { op: BinaryOp::Div, rhs, .. } => add(out, rhs, Constraint::NonZero),
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs } => {
            let exponent = convert::from_expr(rhs).ok().map(|k| {
                values.unwrap_or_default().iter().fold(k, |k, (name, value)| {
                    match convert::from_expr(value) {
                        Ok(value) if !value.has_symbols() => k.subs(name.as_str(), &value),
                        _ => k,
                    }
                })
            });
            match exponent.as_ref().and_then(exponent_needs) {
                Some(needs) => {
                    if let Some(make) = needs.constraint() {
                        add(out, lhs, make);
                    }
                }
                // u^v med variabel i begge er bare definert (sammenhengende) for u > 0. En
                // ukjent parameter som eksponent kan være et helt tall og gir ingen betingelse
                // her.
                // `0^x` er bare definert for x > 0 (E34 (6)).
                None if rhs.free_symbols().contains(var)
                    && !lhs.free_symbols().contains(var)
                    && convert::from_expr(lhs).is_ok_and(|b| b.is_zero()) =>
                {
                    add(out, rhs, Constraint::Positive);
                }
                None if rhs.free_symbols().contains(var) => add(out, lhs, Constraint::Positive),
                None => {}
            }
        }
        Expr::Call { name, args }
            if !setika_expr::is_builtin_function(name)
                && let Some(op) = crate::command_op(name)
                && let Some(found) = demands(op, args) =>
        {
            out.extend(found.into_iter().filter(|c| c.argument().depends_on(var)));
            return;
        }
        Expr::Call { name, args } if args.iter().any(|a| a.free_symbols().contains(var)) => {
            let nodes: Result<Vec<Node>> = args.iter().map(convert::from_expr).collect();
            if let Some(found) = nodes.ok().and_then(|n| function_conditions(name, &n)) {
                out.extend(found.into_iter().filter(|c| c.argument().depends_on(var)));
            }
        }
        // `n!` skrives med eget tegn, men er samme funksjon som `factorial(n)`.
        Expr::Unary { op: UnaryOp::Factorial, expr: u } => add(out, u, Constraint::NonNegative),
        _ => {}
    }
    for c in expr.children() {
        collect(c, var, values, out);
    }
}

/// Kravene `expr` stiller til `var` slik det er skrevet, som ulikheter: `1/x > 0` krever `x ≠ 0`,
/// og `(x² - 1)/(x - 1)` krever `x ≠ 1`. Et krav som alltid holder, er ikke med. `None` når et krav
/// ikke lar seg skrive.
pub fn written_domain(expr: &Expr, var: &str) -> Option<Vec<Expr>> {
    let mut found = Vec::new();
    as_written(expr, var, &mut found);
    let none = Assumptions::new();
    let open = crate::condition::tidy(found).into_iter().filter(|c| !c.proven(&none));
    open.map(|c| crate::condition::relation(&c).ok()).collect()
}

/// Området der svarene fra kommandoer inni `expr` har en reell verdi, som [`as_written`] hopper
/// over: `Integral(1/x; 1, a)` er `ln(a)`, som bare finnes for `a > 0`. Randen er med
/// (`a·ln(a) - a` har verdien 0 i `a = 0`), og en nevner gir ingen betingelse.
pub(crate) fn computed_range(expr: &Expr, var: &str, out: &mut Vec<Constraint>) {
    if !COMPUTED.with(|c| c.borrow().contains(expr)) {
        return expr.children().into_iter().for_each(|c| computed_range(c, var, out));
    }
    let mut found = Vec::new();
    if convert::from_expr(expr).and_then(|n| domain(&n, &mut found)).is_ok() {
        out.extend(found.into_iter().filter(|c| c.argument().depends_on(var)).filter_map(
            |c| match c {
                Constraint::Positive(g) | Constraint::NonNegative(g) => {
                    Some(Constraint::NonNegative(g))
                }
                Constraint::NonZero(_) => None,
            },
        ));
    }
}

// Krav som forsvinner i svaret.

/// Kravene uttrykket `written` stiller slik det er skrevet, som svaret `answer` ikke lenger viser
/// (E85 (1)): `sqrt(x)^2 → x` mister `x ≥ 0`, `x/x → 1` mister `x ≠ 0`, `(x^2 - 1)/(x - 1) → x + 1`
/// mister `x ≠ 1`. `domain` er en oppgitt definisjonsmengde (`f(x) := …, x > 0`), som gjelder for
/// svaret også. Et krav som alltid holder (`x^2 + 1 ≥ 0`), eller som følger av kravene svaret
/// fortsatt har, er ikke tapt; det prøves i nullpunktene til kravet (og like ved dem) når de kan
/// finnes eksakt, ellers med stikkprøver (kvarte tall fra -4 til 4). Gir
/// ulikhetene (`x ≥ 0`, `x ≠ 1`) som betingelser.
pub fn lost_conditions(written: &Expr, answer: &Expr, domain: Option<&Expr>) -> Vec<Expr> {
    let vars: Vec<String> = written.free_symbols().into_iter().collect();
    if vars.is_empty() {
        return Vec::new();
    }
    let (mut before, mut after) = (Vec::new(), Vec::new());
    for var in &vars {
        as_written(written, var, &mut before);
        as_written(answer, var, &mut after);
    }
    if let Some(domain) = domain
        && given(domain, &mut after).is_err()
    {
        return Vec::new();
    }
    let before = crate::condition::tidy(before);
    let after = crate::condition::tidy(after);
    let assumptions = Assumptions::new();
    let grid: Vec<Node> =
        (-16..=16).map(|k| node::num(num_rational::BigRational::new(k.into(), 4.into()))).collect();
    let broken_at = |c: &Constraint, point: &[Node]| {
        let at = |c: &Constraint| {
            let g = vars.iter().zip(point).fold(c.argument().clone(), |acc, (v, x)| acc.subs(v, x));
            c.satisfied(&g, true)
        };
        at(c) == Some(false) && after.iter().all(|k| at(k) == Some(true))
    };
    let lost = |c: &Constraint| {
        // Nullpunktene til kravet først (`x ≠ 5` brytes bare i 5), stikkprøvene som reserve.
        let mut lists = vec![Vec::new(); vars.len()];
        if let [one] = c.argument().symbols().into_iter().collect::<Vec<_>>().as_slice()
            && let Some(i) = vars.iter().position(|v| v == one)
        {
            lists[i] = zeros_around(c.argument(), one);
        }
        if lists.iter().any(|l| !l.is_empty()) {
            for list in &mut lists {
                if list.is_empty() {
                    list.clone_from(&grid);
                }
            }
            if samples(&lists).iter().any(|point| broken_at(c, point)) {
                return true;
            }
        }
        samples(&vec![grid.clone(); vars.len()]).iter().any(|point| broken_at(c, point))
    };
    before
        .into_iter()
        .filter(|c| !after.contains(c) && !c.proven(&assumptions))
        .filter(|c| lost(c))
        .filter_map(|c| crate::condition::relation(&c).ok())
        .collect()
}

/// De reelle nullpunktene til `argument` i `var`, med et kvart tall på hver side (der et krav
/// `≥ 0` kan brytes). Tom når likningen ikke kan løses eksakt.
/// Hullene i grafen til `expr` i `var` (D345): stedene der en nevner slik uttrykket er skrevet er
/// null, men grensen finnes og er endelig. `(x + 1)/(x^2 - 1)` har hullet `(-1, -1/2)`; polen i
/// `x = 1` er ikke et hull. Et krav om positivt argument gir hull der argumentet er null og
/// positivt på begge sider (`e^(ln(x^2))` i 0, E119), ikke i et endepunkt (`ln(x)` i 0). Bare
/// eksakte nullpunkter og uttrykk uten andre navn enn `var`; gir `(x, y)` som tall.
pub fn holes(expr: &Expr, var: &str) -> Vec<(f64, f64)> {
    if expr.free_symbols().iter().any(|s| s != var) {
        return Vec::new();
    }
    let mut required = Vec::new();
    as_written(expr, var, &mut required);
    let finite =
        |e: &Expr| setika_expr::eval_f64(e, &setika_expr::EmptyEnv).ok().filter(|v| v.is_finite());
    let mut out: Vec<(f64, f64)> = Vec::new();
    // Argumentet til et `Positive`-krav er positivt rett på begge sider av `x`.
    let both_sides = |argument: &Node, x: f64| {
        let step = 1e-6 * x.abs().max(1.0);
        [x - step, x + step].into_iter().all(|t| {
            num_rational::BigRational::from_float(t)
                .map(|t| argument.subs(var, &node::num(t)))
                .and_then(|n| convert::to_expr(&n).ok())
                .and_then(|e| finite(&e))
                .is_some_and(|v| v > 0.0)
        })
    };
    for c in
        required.iter().filter(|c| matches!(c, Constraint::NonZero(_) | Constraint::Positive(_)))
    {
        let Ok(argument) = convert::to_expr(c.argument()) else { continue };
        let roots = crate::budget::unmarked(|| {
            crate::solve::equation(&argument, var, crate::solve::Domain::Real)
        });
        let Ok(roots) = roots else { continue };
        for root in roots.list.iter().filter(|r| r.exact) {
            let Ok(at) = convert::to_expr(&root.sample()) else { continue };
            let Some(x) = finite(&at) else { continue };
            if matches!(c, Constraint::Positive(_)) && !both_sides(c.argument(), x) {
                continue;
            }
            let Some(y) = crate::limit(expr, var, &at).ok().as_ref().and_then(finite) else {
                continue;
            };
            if !out.iter().any(|&(a, _)| (a - x).abs() <= 1e-12 * x.abs().max(1.0)) {
                out.push((x, y));
            }
        }
    }
    out
}

fn zeros_around(argument: &Node, var: &str) -> Vec<Node> {
    let Ok(expr) = convert::to_expr(argument) else { return Vec::new() };
    // Bare eksakte røtter brukes; et søk her er ikke en del av svaret.
    let roots =
        crate::budget::unmarked(|| crate::solve::equation(&expr, var, crate::solve::Domain::Real));
    let Ok(roots) = roots else {
        return Vec::new();
    };
    let quarter = node::num(num_rational::BigRational::new(1.into(), 4.into()));
    let mut out = Vec::new();
    for root in roots.list.iter().filter(|r| r.exact) {
        let value = root.sample();
        for side in [node::neg(quarter.clone()), quarter.clone()] {
            if let Ok(near) = simplify::simplify(&node::add(vec![value.clone(), side])) {
                out.push(near);
            }
        }
        out.push(value);
    }
    out
}

/// Stikkprøvene, med verdiene `lists[j]` for den j-te ukjente: alle kombinasjoner for én eller
/// to, ellers et fast utvalg.
fn samples(lists: &[Vec<Node>]) -> Vec<Vec<Node>> {
    match lists {
        [one] => one.iter().map(|v| vec![v.clone()]).collect(),
        [a, b] => a.iter().flat_map(|x| b.iter().map(|y| vec![x.clone(), y.clone()])).collect(),
        _ => {
            let longest = lists.iter().map(Vec::len).max().unwrap_or(0);
            (0..600.max(longest))
                .map(|i| {
                    lists
                        .iter()
                        .enumerate()
                        .map(|(j, l)| l[(i * (2 * j + 3) + j * 5) % l.len()].clone())
                        .collect()
                })
                .collect()
        }
    }
}

// Oppgitt definisjonsmengde.

/// Betingelsene i en definisjonsmengde funksjonen har fått av brukeren (`f(x) := …, 0 <= x < 5`):
/// ulikheter, hver som en betingelse på forskjellen. En lukket grense er `NonNegative` og en åpen
/// `Positive`, så endepunktene avgjøres av samme regler som de implisitte betingelsene.
pub(crate) fn given(domain: &Expr, out: &mut Vec<Constraint>) -> Result<()> {
    match domain {
        Expr::Binary { op: BinaryOp::And, lhs, rhs } => {
            given(lhs, out)?;
            given(rhs, out)
        }
        Expr::Relation { op, lhs, rhs } => {
            let (l, r) = (convert::from_expr(lhs)?, convert::from_expr(rhs)?);
            let (up, down) = (node::sub(l.clone(), r.clone()), node::sub(r, l));
            out.push(match op {
                RelOp::Gt => Constraint::Positive(up),
                RelOp::Ge => Constraint::NonNegative(up),
                RelOp::Lt => Constraint::Positive(down),
                RelOp::Le => Constraint::NonNegative(down),
                RelOp::Ne => Constraint::NonZero(up),
            });
            Ok(())
        }
        _ => unsupported(msg!("cas.domainNotExpressible")),
    }
}

// Potenser og funksjoner.

/// Hva en potens krever av grunntallet.
#[derive(Debug, Clone, Copy)]
struct Needs {
    /// `grunntall ≥ 0`: partallsrot eller irrasjonal eksponent.
    nonnegative: bool,
    /// `grunntall ≠ 0`: negativ eksponent.
    nonzero: bool,
}

impl Needs {
    fn constraint(self) -> Option<fn(Node) -> Constraint> {
        match (self.nonnegative, self.nonzero) {
            (true, true) => Some(Constraint::Positive),
            (true, false) => Some(Constraint::NonNegative),
            (false, true) => Some(Constraint::NonZero),
            (false, false) => None,
        }
    }
}

/// Den ene regelen for eksponenter, brukt både på skrevne og forenklede uttrykk. `None` når
/// eksponenten har bokstaver, så det ikke kan avgjøres.
fn exponent_needs(x: &Node) -> Option<Needs> {
    if let Some(r) = x.as_num() {
        return Some(Needs { nonnegative: Integer::is_even(r.denom()), nonzero: r.is_negative() });
    }
    // Irrasjonal eksponent: `u^π` krever `u ≥ 0`, og `u^(-π)` krever `u > 0`.
    (!x.has_symbols())
        .then(|| Needs { nonnegative: true, nonzero: !sign::positive(x, &Assumptions::default()) })
}

/// Betingelsene for at `b^x` i kanonisk form er et reelt tall. Til forskjell fra
/// [`as_written`] forutsettes `b > 0` når eksponenten har bokstaver.
fn power_conditions(b: &Node, x: &Node, out: &mut Vec<Constraint>) {
    let make = match exponent_needs(x) {
        Some(needs) => needs.constraint(),
        None => Some(Constraint::Positive as fn(Node) -> Constraint),
    };
    // Et tall som eksponent gir betingelsen slik den er; ellers droppes den når den er bevist.
    if let Some(make) = make
        && (x.as_num().is_some() || !sign::positive(b, &Assumptions::default()))
    {
        out.push(make(b.clone()));
    }
}

/// Betingelsene funksjonen `name` stiller til argumentene. Dette er den eneste tabellen: den
/// brukes både på uttrykk slik de er skrevet ([`as_written`]) og på kanonisk form
/// ([`domain`]). `None` når definisjonsmengden ikke kan skrives som ulikheter.
pub(crate) fn function_conditions(name: &str, args: &[Node]) -> Option<Vec<Constraint>> {
    let one_minus_square = |u: &Node| node::sub(node::n(1), node::pow(u.clone(), node::n(2)));
    let mut out = Vec::new();
    match (name, args) {
        (
            "sin" | "cos" | "sinh" | "cosh" | "tanh" | "asinh" | "atan" | "acot" | "abs" | "floor"
            | "ceil" | "round" | "sign" | "min" | "max" | "exp" | "cbrt" | "erf",
            _,
        ) => {}
        ("ln" | "lg" | "log" | "log10" | "log2", [u]) => out.push(Constraint::Positive(u.clone())),
        ("log", [b, u]) => {
            out.push(Constraint::Positive(b.clone()));
            out.push(Constraint::Positive(u.clone()));
            out.push(Constraint::NonZero(node::sub(b.clone(), node::n(1))));
        }
        // Fakultet av en ukjent er definert for `u ≥ 0`. Gammafunksjonen, som gir verdiene mellom de
        // hele tallene, har en gren mellom hvert par av negative hele tall, og `n! = 120` fikk et
        // svar på hver av dem. Et tall satt rett inn (`(-0.5)!`) regnes fortsatt ut.
        ("sqrt" | "factorial", [u]) => out.push(Constraint::NonNegative(u.clone())),
        ("nroot", [u, k]) => {
            // `nroot(u, k)` er `u^(1/k)`; den nullte roten finnes ikke.
            if k.as_num().is_none() || k.is_zero() {
                out.push(Constraint::NonZero(k.clone()));
            }
            if !k.is_zero() {
                power_conditions(u, &node::pow(k.clone(), node::n(-1)), &mut out);
            }
        }
        ("asin" | "acos", [u]) => out.push(Constraint::NonNegative(one_minus_square(u))),
        ("atanh", [u]) => out.push(Constraint::Positive(one_minus_square(u))),
        ("acosh", [u]) => out.push(Constraint::NonNegative(node::sub(u.clone(), node::n(1)))),
        ("tan" | "sec", [u]) => out.push(Constraint::NonZero(node::func1("cos", u.clone()))),
        ("cot" | "csc", [u]) => out.push(Constraint::NonZero(node::func1("sin", u.clone()))),
        ("mod", [_, m]) => out.push(Constraint::NonZero(m.clone())),
        _ => return None,
    }
    Some(out)
}

/// Ligger tallene utenfor definisjonsmengden til en funksjon som ikke har den som ulikheter i
/// [`function_conditions`]: `gcd` og `nCr` tar hele tall, og `atan2(0, 0)` har ingen retning? Et
/// argument motoren ikke kan avgjøre (en avrundingsrest fra et helt tall), er ikke et brudd.
fn outside_numbers(name: &str, args: &[Node]) -> bool {
    let whole = |u: &Node| match u.as_num() {
        Some(r) => r.is_integer(),
        None => numeric::value(u).is_none_or(|v| (v - v.round()).abs() < 1e-9),
    };
    // Et negativt tall kan også stå som et uttrykk (`-cos(1)^2 - sin(1)^2`).
    let negative = |u: &Node| match u.as_num() {
        Some(r) => r.is_negative(),
        None => numeric::value(u).is_some_and(|v| v < -1e-9),
    };
    match (name, args) {
        ("atan2", [y, x]) => simplify::is_zero(y) && simplify::is_zero(x),
        ("nCr" | "binom" | "nPr", [n, _]) if negative(n) => true,
        _ => setika_expr::combinatorics::is_whole(name) && !args.iter().all(whole),
    }
}

/// Betingelsene for at uttrykket i kanonisk form er et reelt tall. Feil når de ikke kan skrives
/// som ulikheter.
pub(crate) fn domain(n: &Node, out: &mut Vec<Constraint>) -> Result<()> {
    match n {
        Node::Undefined | Node::Const(Cn::I | Cn::Inf) => return Err(CasError::CannotSolve),
        Node::Num(_) | Node::Sym(_) | Node::Const(_) => {}
        Node::Add(_) | Node::Mul(_) => {}
        Node::Pow(b, x) => power_conditions(b, x, out),
        Node::Func(name, args) => match function_conditions(name, args) {
            Some(found) => out.extend(found),
            None => return unsupported(msg!("cas.domainNotExpressible")),
        },
    }
    for c in n.children() {
        domain(c, out)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(text: &str) -> Vec<Constraint> {
        let mut out = Vec::new();
        as_written(&setika_expr::parse(text).unwrap(), "x", &mut out);
        out
    }

    fn canonical(text: &str) -> Vec<Constraint> {
        let mut out = Vec::new();
        domain(&convert::from_expr(&setika_expr::parse(text).unwrap()).unwrap(), &mut out).unwrap();
        // Tall i eksponenten (`sqrt(2)`) har sine egne betingelser.
        out.retain(|c| c.argument().depends_on("x"));
        out
    }

    #[test]
    fn written_and_canonical_powers_agree() {
        let x = || node::sym("x");
        for (text, want) in [
            ("x^pi", Constraint::NonNegative(x())),
            ("x^sqrt(2)", Constraint::NonNegative(x())),
            ("x^(-pi)", Constraint::Positive(x())),
            ("x^(1/2)", Constraint::NonNegative(x())),
            ("x^(-1/2)", Constraint::Positive(x())),
            ("x^x", Constraint::Positive(x())),
        ] {
            assert_eq!(canonical(text), std::slice::from_ref(&want), "{text}");
            assert_eq!(written(text), [want], "{text}");
        }
        // Bare den forenklede formen forutsetter positivt grunntall for en parameter.
        assert!(written("x^a").is_empty());
        assert_eq!(canonical("x^a"), [Constraint::Positive(x())]);
    }
}

#[cfg(test)]
mod hole_tests {
    use super::holes;

    fn at(text: &str) -> Vec<(f64, f64)> {
        holes(&setika_expr::parse(text).unwrap(), "x")
    }

    #[test]
    fn a_removable_point_is_a_hole_and_a_pole_is_not() {
        assert_eq!(at("(x+1)/(x^2-1)"), vec![(-1.0, -0.5)]);
        assert_eq!(at("x/x"), vec![(0.0, 1.0)]);
        assert_eq!(at("sin(x)/x"), vec![(0.0, 1.0)]);
        assert!(at("1/(x-1)").is_empty());
        assert!(at("x^2").is_empty());
        assert!(at("a*x/x").is_empty());
    }

    /// E119: et krav om positivt argument gir hull bare der argumentet er positivt på begge sider.
    #[test]
    fn a_positive_argument_gives_a_hole_only_inside_the_domain() {
        assert_eq!(at("e^(ln(x^2))"), vec![(0.0, 0.0)]);
        assert_eq!(at("e^(ln((x-1)^2))"), vec![(1.0, 0.0)]);
        assert!(at("e^(ln(x))").is_empty());
        assert!(at("ln(x)").is_empty());
        assert!(at("sqrt(x)").is_empty());
    }
}
