//! Definisjonsmengden: betingelsene for at et uttrykk er et reelt tall, og om de holder. Alt om
//! dette står her.
//!
//! [`as_written`] leser betingelsene ut av uttrykket slik brukeren skrev det (før forenklingen
//! kan fjerne dem), [`domain`] av kanonisk form. Begge bruker [`function_conditions`].

use num_integer::Integer;
use num_traits::Signed;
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
    /// Deriverte inni det som løses, med funksjonen de er derivert av (`(1/x, ln(x))`), og integraler
    /// og grenser med betingelsene de har arvet ([`inherited`]).
    static DERIVED: std::cell::RefCell<Vec<(Expr, Expr)>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// Funksjonene fra [`DERIVED`] som [`as_written`] leser nå.
    static READING: std::cell::RefCell<Vec<Expr>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Hvor mange kommandoer som er i gang, ytterste først.
    static RUNNING: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Er en utregning i gang som skal huske deriverte utenfor kommandoer også?
    static REMEMBERING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Kjør en kommando. Svaret huskes som utregnet (ikke skrevet av brukeren) så lenge kommandoen
/// utenfor er i gang; [`as_written`] leser ikke betingelser ut av det.
pub fn computed_scope<E>(
    run: impl FnOnce() -> std::result::Result<Expr, E>,
) -> std::result::Result<Expr, E> {
    scope(Source::Computed, run)
}

/// Hva svaret på en kommando arver av uttrykket den fikk.
enum Source<'a> {
    /// Ingenting: betingelsene i svaret er ikke skrevet av brukeren.
    Computed,
    /// Den deriverte av funksjonen: betingelsene i begge.
    Derivative(&'a Expr),
    /// Bare betingelsene som er samlet i uttrykket ([`inherited`]), ikke dem i svaret.
    Inherited(Option<&'a Expr>),
}

/// Kjør `Integral(…)` eller `Grense(…)`. Svaret er bare definert der betingelsene i `conditions`
/// ([`inherited`]) holder: `Integral(sqrt(x)^2)` er `x^2/2` bare for `x ≥ 0` (#281). `None` når de
/// leses av kommandoen som kjøres inni.
pub fn inherited_scope<E>(
    conditions: Option<&Expr>,
    run: impl FnOnce() -> std::result::Result<Expr, E>,
) -> std::result::Result<Expr, E> {
    scope(Source::Inherited(conditions), run)
}

/// Betingelsene svaret på et integral eller en grense av `f` i variabelen `over` arver, samlet i et
/// uttrykk som stiller dem. Det som ikke har med variabelen å gjøre, gjelder som det er, også i
/// grensene `bounds`. Et integral (`within`) finnes bare der `f` gjør det; randen er med, og en nevner
/// gir ingen betingelse, som i [`computed_range`]. Hvor nær en grense kommer det `f` ikke er
/// definert for, sier ikke `f` alene, så der gir variabelen ingen betingelse.
pub(crate) fn inherited(f: &Expr, over: &str, bounds: &[Expr], within: bool) -> Option<Expr> {
    let mut found = Vec::new();
    for e in std::iter::once(f).chain(bounds) {
        for var in e.free_symbols() {
            as_written(e, &var, &mut found);
        }
    }
    let ends: Vec<Node> = bounds.iter().filter_map(|b| convert::from_expr(b).ok()).collect();
    let mut kept = Vec::new();
    for c in found {
        if !c.argument().depends_on(over) {
            kept.push(c);
            continue;
        }
        let (true, Constraint::Positive(g) | Constraint::NonNegative(g)) = (within, &c) else {
            continue;
        };
        match ends.as_slice() {
            [] => kept.push(Constraint::NonNegative(g.clone())),
            ends => kept.extend(
                ends.iter()
                    .filter_map(|end| simplify::simplify(&g.subs(over, end)).ok())
                    .filter(|g| *g != Node::Undefined && g.has_symbols())
                    .map(Constraint::NonNegative),
            ),
        }
    }
    let none = Assumptions::new();
    let kept = crate::condition::tidy(kept).into_iter().filter(|c| !c.proven(&none));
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

/// Kjør en derivasjon av `function`. Den deriverte er bare definert der funksjonen er, så
/// [`as_written`] leser betingelsene både i svaret og i `function`: `Løs(Deriver(x² ln x) = 0)`
/// skal ikke gi `x = 0`, og `Løs(Deriver(ln x) = -1)` ikke `x = -1` selv om `1/x` er definert der
/// (KR12, G3).
pub fn derivative_scope<E>(
    function: &Expr,
    run: impl FnOnce() -> std::result::Result<Expr, E>,
) -> std::result::Result<Expr, E> {
    scope(Source::Derivative(function), run)
}

fn scope<E>(
    source: Source<'_>,
    run: impl FnOnce() -> std::result::Result<Expr, E>,
) -> std::result::Result<Expr, E> {
    let nested = RUNNING.with(|r| r.replace(r.get() + 1)) > 0;
    // Den ytterste kommandoen ser ikke deriverte som står ved siden av den.
    let beside = if nested { Vec::new() } else { DERIVED.with(std::cell::RefCell::take) };
    let marks = (COMPUTED.with(|c| c.borrow().len()), DERIVED.with(|c| c.borrow().len()));
    let result = run();
    RUNNING.with(|r| r.set(r.get() - 1));
    COMPUTED.with(|c| c.borrow_mut().truncate(marks.0));
    // Den samme deriverte regnet ut inni (geo sender `f(x)` videre til motoren som `ln(x)`) beholder
    // funksjonen sin, så betingelsene i den utfoldede funksjonen også følger med.
    let inner = DERIVED.with(|c| c.borrow_mut().split_off(marks.1));
    if !nested {
        DERIVED.with(|c| c.replace(beside));
    }
    if let Ok(answer) = &result {
        let read = nested || REMEMBERING.get();
        if nested && !matches!(source, Source::Derivative(_)) {
            COMPUTED.with(|c| c.borrow_mut().push(answer.clone()));
        }
        let function = match source {
            Source::Computed => return result,
            Source::Derivative(f) => Some(f.assigned_value().unwrap_or(f)),
            Source::Inherited(conditions) => conditions,
        };
        if read {
            DERIVED.with(|c| {
                let mut c = c.borrow_mut();
                c.extend(inner.into_iter().filter(|(d, _)| d == answer));
                c.extend(function.map(|f| (answer.clone(), f.clone())));
            });
        }
    }
    result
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

/// `derivative` er den deriverte av `function`, regnet ut uten [`derivative_scope`] (`f'(x)`).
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
