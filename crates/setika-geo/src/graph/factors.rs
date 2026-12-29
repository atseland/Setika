//! Delene av en likning `F = 0` der `F` kan være null uten å skifte fortegn: `(y − x²)² = 0`,
//! `|y − x| = 0`, `(x² − y)·(x − 2)² = 0`. Kurvene og flatene finnes av fortegnsskiftet, så hver
//! faktor tegnes for seg, uten potensen og absoluttverdien. Eier ikke selve sporingen
//! (`setika-num`, `setika-space`).

use crate::conic::{self, Conic, ConicShape};
use crate::construction::{GeoObject, State};
use crate::expression::GeoEnv;
use crate::geom::Point2;
use crate::symbolic::{self, StateLookup};
use crate::{GeoValue, ObjectKind, SpaceValue};
use setika_expr::polynomial::mentions;
use setika_expr::{BinaryOp, Constant, Env, Expr, UnaryOp, eval_f64};
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Duration;

/// Variablene i planet og i rommet.
pub(crate) const PLANE: &[&str] = &["x", "y"];
pub(crate) const SPACE: &[&str] = &["x", "y", "z"];

/// Dypeste kjede av funksjoner som settes inn i likningen, og største uttrykk som deles.
const MAX_DEPTH: u32 = 8;
const MAX_NODES: usize = 500;
/// Tiden motoren får til å faktorisere. Svaret huskes, så den brukes høyst én gang per likning.
const FACTOR_TIME: Duration = Duration::from_millis(200);

/// En faktor som er null på en del av løsningen, og det resten av likningen krever der.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Part {
    pub expr: Expr,
    guards: Vec<Guard>,
}

#[derive(Debug, Clone, PartialEq)]
enum Guard {
    /// Uttrykket må ha en verdi (`sqrt(x)` i `sqrt(x)·(y − 1)² = 0`).
    Defined(Expr),
    /// Nevneren må ikke være null.
    Nonzero(Expr),
}

/// `F` i punktet, med koordinatene bundet over objektene i `env`; `NaN` der den ikke har en verdi.
fn value(e: &Expr, env: &GeoEnv<'_>, p: [f64; 3], vars: &[&str]) -> f64 {
    struct At<'a> {
        vars: &'a [&'a str],
        p: [f64; 3],
        parent: &'a GeoEnv<'a>,
    }
    impl Env for At<'_> {
        fn var(&self, name: &str) -> Option<f64> {
            match self.vars.iter().position(|v| *v == name) {
                Some(i) => Some(self.p[i]),
                None => self.parent.var(name),
            }
        }
        fn call(&self, name: &str, args: &[f64]) -> Option<f64> {
            self.parent.call(name, args)
        }
        fn call_expr(
            &self,
            name: &str,
            args: &[Expr],
        ) -> Option<Result<f64, setika_expr::EvalError>> {
            if args.iter().any(|a| mentions(a, self.vars)) {
                return None;
            }
            self.parent.call_expr(name, args)
        }
        fn degrees(&self) -> bool {
            self.parent.degrees()
        }
    }
    eval_f64(e, &At { vars, p, parent: env }).unwrap_or(f64::NAN)
}

fn size_of(p: [f64; 3]) -> f64 {
    p.iter().fold(1.0, |m: f64, v| m.max(v.abs()))
}

/// Punktene `d` unna `p` langs hver akse, til begge sider.
fn beside(p: [f64; 3], d: f64, vars: &[&str]) -> impl Iterator<Item = [f64; 3]> {
    (0..2 * vars.len()).map(move |i| {
        let mut q = p;
        q[i / 2] += if i % 2 == 0 { d } else { -d };
        q
    })
}

impl Part {
    /// Gjelder likningen i `p`, som ligger på kurven til denne delen?
    pub(crate) fn admits(&self, env: &GeoEnv<'_>, p: [f64; 3], vars: &[&str]) -> bool {
        self.guards.iter().all(|guard| guard.holds(env, p, vars))
    }

    pub(crate) fn is_bounded(&self) -> bool {
        !self.guards.is_empty()
    }
}

impl Guard {
    /// `p` er regnet med flyttall og kan ligge like utenfor en rand kurven følger (`x = 0` i
    /// `x·sqrt(x) = 0`). Derfor ses det på begge sider: uttrykket har en verdi i `p` når det
    /// nærmer seg en på minst én av dem (`sqrt(x)`, ikke `ln(x)`).
    fn holds(&self, env: &GeoEnv<'_>, p: [f64; 3], vars: &[&str]) -> bool {
        let scale = size_of(p);
        match self {
            Guard::Defined(e) => {
                let near = beside(p, 1e-9 * scale, vars).zip(beside(p, 1e-6 * scale, vars));
                near.map(|(a, b)| (value(e, env, a, vars), value(e, env, b, vars)))
                    .any(|(a, b)| (a - b).abs() <= 1e-2 * a.abs().max(1.0))
            }
            Guard::Nonzero(e) => {
                let around = beside(p, 1e-3 * scale, vars)
                    .map(|q| value(e, env, q, vars).abs())
                    .fold(0.0, f64::max);
                value(e, env, p, vars).abs() > 1e-6 * around
            }
        }
    }
}

/// Likningen til objektet som `venstre − høyre`.
pub(crate) fn difference_of(expr: &Expr) -> Option<Expr> {
    let Expr::Equation { lhs, rhs } = expr else { return None };
    Some(Expr::binary(BinaryOp::Sub, (**lhs).clone(), (**rhs).clone()))
}

/// Delene av `f = 0`, eller `None` når `f` tegnes som den står: ingen potens, rot eller
/// absoluttverdi skjuler en faktor.
pub(crate) fn parts(state: &State, f: &Expr, vars: &[&str]) -> Option<Vec<Part>> {
    split(state, f, vars).filter(|s| s.reduced).map(|s| s.out)
}

fn split<'a>(state: &'a State, f: &Expr, vars: &'a [&'a str]) -> Option<Split<'a>> {
    let f = inlined(state, f, 0);
    if size(&f) > MAX_NODES {
        return None;
    }
    let mut split = Split { state, env: GeoEnv::new(state), vars, reduced: false, out: Vec::new() };
    split.collect(&f, &[], false)?;
    Some(split)
}

fn size(e: &Expr) -> usize {
    1 + e.children().into_iter().map(size).sum::<usize>()
}

/// Uttrykket med de definerte funksjonene satt inn, unntatt dem med definisjonsmengde eller delt
/// forskrift: de står som kall, så grensene gjelder fortsatt.
fn inlined(state: &State, e: &Expr, depth: u32) -> Expr {
    symbolic::rewrite(e, &|node| {
        let Expr::Call { name, args } = node else { return None };
        if depth >= MAX_DEPTH {
            return None;
        }
        let object = state.by_name(name).ok().filter(|o| o.value.is_defined())?;
        let Expr::Assign { params: Some(params), pieces, .. } = object.effective_expr()? else {
            return None;
        };
        let [piece] = pieces.as_slice() else { return None };
        if object.kind != ObjectKind::Function
            || piece.condition.is_some()
            || params.len() != args.len()
        {
            return None;
        }
        let args = args.iter().map(|a| inlined(state, a, depth + 1));
        let values: Vec<_> = params.iter().cloned().zip(args).collect();
        // Kroppen først: argumentene skal ikke leses med funksjonens egne navn.
        let body = inlined(state, &piece.value, depth + 1);
        Some(symbolic::substitute(&body, &values))
    })
}

struct Split<'a> {
    state: &'a State,
    env: GeoEnv<'a>,
    vars: &'a [&'a str],
    /// Er en potens, rot eller absoluttverdi tatt bort?
    reduced: bool,
    out: Vec<Part>,
}

impl Split<'_> {
    fn constant(&self, e: &Expr) -> Option<f64> {
        (!mentions(e, self.vars)).then(|| eval_f64(e, &self.env).unwrap_or(f64::NAN))
    }

    /// Kravene `e` stiller der en annen faktor er null.
    fn guarded(&self, guards: &[Guard], e: &Expr, nonzero: bool) -> Vec<Guard> {
        let mut out = guards.to_vec();
        let mut add = |g: Guard| {
            if !out.contains(&g) {
                out.push(g);
            }
        };
        if !mentions(e, self.vars) {
            return out;
        }
        if !self.is_total(e) {
            add(Guard::Defined(e.clone()));
            let mut found = Vec::new();
            denominators(e, &mut found);
            for d in found.into_iter().filter(|d| mentions(d, self.vars)) {
                add(Guard::Nonzero(d.clone()));
            }
        }
        if nonzero {
            add(Guard::Nonzero(e.clone()));
        }
        out
    }

    /// Legger til delene av `e = 0`. `None` når likningen ikke kan deles: en faktor er konstant
    /// null eller uten verdi. `whole`: motoren har alt faktorisert uttrykket.
    fn collect(&mut self, e: &Expr, guards: &[Guard], whole: bool) -> Option<()> {
        if let Some(v) = self.constant(e) {
            return (v.is_finite() && v != 0.0).then_some(());
        }
        if !whole && let Some(product) = self.factored(e) {
            return self.collect(&product, guards, true);
        }
        match e {
            Expr::Unary { op: UnaryOp::Neg, expr } => self.collect(expr, guards, whole),
            Expr::Binary { op: BinaryOp::Mul, lhs, rhs } => {
                let (left, right) =
                    (self.guarded(guards, rhs, false), self.guarded(guards, lhs, false));
                self.collect(lhs, &left, whole)?;
                self.collect(rhs, &right, whole)
            }
            // `(y − x²)²/a` med glideren `a` i null har ingen verdi noe sted.
            Expr::Binary { op: BinaryOp::Div, rhs, .. }
                if self.constant(rhs).is_some_and(|v| !v.is_finite() || v == 0.0) =>
            {
                None
            }
            Expr::Binary { op: BinaryOp::Div, lhs, rhs } => {
                let guards = self.guarded(guards, rhs, true);
                self.collect(lhs, &guards, whole)
            }
            Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub, lhs, rhs }
                if self.constant(rhs) == Some(0.0) =>
            {
                self.collect(lhs, guards, whole)
            }
            Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub, lhs, rhs }
                if self.constant(lhs) == Some(0.0) =>
            {
                self.collect(rhs, guards, whole)
            }
            Expr::Binary { op: BinaryOp::Pow, lhs, rhs } => {
                match (self.constant(lhs), self.constant(rhs)) {
                    // `e^x` og `1/u²` er aldri null.
                    (Some(base), _) if base > 0.0 => Some(()),
                    (_, Some(n)) if n < 0.0 => Some(()),
                    (None, Some(n)) if n > 0.0 => {
                        #[expect(clippy::float_cmp, reason = "u^1 er u")]
                        let changed = n != 1.0;
                        self.reduced |= changed;
                        self.collect(lhs, guards, whole)
                    }
                    _ => self.push(e, guards),
                }
            }
            Expr::Call { name, args } => match (name.as_str(), args.as_slice()) {
                ("abs" | "sqrt", [u]) => {
                    self.reduced = true;
                    self.collect(u, guards, whole)
                }
                ("exp", [_]) => Some(()),
                _ => self.push(e, guards),
            },
            _ => self.push(e, guards),
        }
    }

    #[expect(clippy::unnecessary_wraps, reason = "samme svar som `collect`")]
    fn push(&mut self, e: &Expr, guards: &[Guard]) -> Option<()> {
        let part = Part { expr: e.clone(), guards: guards.to_vec() };
        if !self.out.contains(&part) {
            self.out.push(part);
        }
        Some(())
    }

    /// Har uttrykket en verdi overalt? Bare da kan motoren skrive det om uten at hull forsvinner.
    /// I grader regner motoren vinkelfunksjonene i radianer, så de faktoriseres ikke der.
    fn is_total(&self, e: &Expr) -> bool {
        if !mentions(e, self.vars) {
            return eval_f64(e, &self.env).is_ok_and(f64::is_finite);
        }
        match e {
            Expr::Symbol(_) => true,
            Expr::Unary { op: UnaryOp::Neg, expr } => self.is_total(expr),
            Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul, lhs, rhs } => {
                self.is_total(lhs) && self.is_total(rhs)
            }
            Expr::Binary { op: BinaryOp::Div, lhs, rhs } => {
                self.is_total(lhs) && self.constant(rhs).is_some_and(|v| v.is_finite() && v != 0.0)
            }
            Expr::Binary { op: BinaryOp::Pow, lhs, rhs } => match &**rhs {
                _ if matches!(**lhs, Expr::Constant(Constant::E)) => self.is_total(rhs),
                n => {
                    self.is_total(lhs)
                        && self.constant(n).is_some_and(|n| n >= 1.0 && n.fract() == 0.0)
                }
            },
            Expr::Call { name, args } => match (name.as_str(), args.as_slice()) {
                ("abs" | "exp", [u]) => self.is_total(u),
                ("sin" | "cos", [u]) => !self.env.degrees() && self.is_total(u),
                _ => false,
            },
            _ => false,
        }
    }

    /// `e` faktorisert av motoren, med verdiene til gliderne og de andre navnene satt inn. `None`
    /// når den ikke finner en faktor som går opp mer enn én gang: da tegnes `e` som det står.
    fn factored(&self, e: &Expr) -> Option<Expr> {
        type Key = (String, Option<Duration>);
        thread_local! {
            /// Delt av alle dokumentene på tråden. Svaret avhenger bare av nøkkelen: uttrykket med
            /// verdiene satt inn, og tidsgrensen motoren har fått. Panorering og draing av noe
            /// annet faktoriserer derfor ikke på nytt.
            static FACTORED: RefCell<HashMap<Key, Option<Expr>>> = RefCell::new(HashMap::new());
        }
        let sum = |e: &Expr| matches!(e, Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub, .. });
        if !(sum(e) || matches!(e, Expr::Binary { op: BinaryOp::Mul, .. })) || !self.is_total(e) {
            return None;
        }
        let known = symbolic::expand(e, &StateLookup(self.state)).ok()?;
        if !known.free_symbols().iter().all(|s| self.vars.contains(&s.as_str()))
            || size(&known) > MAX_NODES
            || !self.is_total(&known)
        {
            return None;
        }
        let key = (setika_expr::to_text(&known), setika_cas::time_limit());
        if let Some(found) = FACTORED.with(|m| m.borrow().get(&key).cloned()) {
            return found;
        }
        let limit = key.1.map_or(FACTOR_TIME, |outer| outer.min(FACTOR_TIME));
        let found = setika_cas::with_time_limit(limit, || setika_cas::factor(&known))
            .ok()
            .filter(|p| repeats(p) && self.is_total(p));
        if setika_cas::calculation_cancelled() {
            return found;
        }
        FACTORED.with(|m| {
            let mut m = m.borrow_mut();
            // Et lite minne: gliderne gir nye uttrykk hele tiden.
            if m.len() > 256 {
                m.clear();
            }
            m.insert(key, found.clone());
        });
        found
    }
}

/// Har produktet en faktor i en potens, eller en absoluttverdi?
fn repeats(e: &Expr) -> bool {
    match e {
        Expr::Unary { op: UnaryOp::Neg, expr } => repeats(expr),
        Expr::Binary { op: BinaryOp::Mul, lhs, rhs } => repeats(lhs) || repeats(rhs),
        Expr::Binary { op: BinaryOp::Div, lhs, .. } => repeats(lhs),
        Expr::Binary { op: BinaryOp::Pow, lhs, .. } => !lhs.free_symbols().is_empty(),
        Expr::Call { name, .. } => name == "abs",
        _ => false,
    }
}

fn denominators<'e>(e: &'e Expr, out: &mut Vec<&'e Expr>) {
    match e {
        Expr::Binary { op: BinaryOp::Div, rhs, .. } => out.push(rhs),
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs }
            if matches!(**rhs, Expr::Unary { op: UnaryOp::Neg, .. }) =>
        {
            out.push(lhs);
        }
        _ => {}
    }
    for child in e.children() {
        denominators(child, out);
    }
}

/// Punktet delen består av, når den er en andregradslikning med ett punkt (`x² + y² = 0`).
pub(crate) fn only_point(part: &Expr, env: &GeoEnv<'_>) -> Option<Point2> {
    let q = conic::coefficients(&Expr::equation(part.clone(), Expr::int(0)), env)?;
    match Conic::from_equation(q)?.shape {
        ConicShape::Point(p) => Some(p),
        _ => None,
    }
}

/// Kan likningen til objektet ha løsninger som ikke tegnes? Se [`touches`]. Grafer `y = f(x)` og
/// figurer med kjent form tegnes fra formen sin, ikke fra fortegnet.
pub(crate) fn leaves_solutions_undrawn(state: &State, object: &GeoObject) -> bool {
    let env = GeoEnv::new(state);
    match (&object.value, object.kind) {
        (GeoValue::Implicit, ObjectKind::Equation) => {
            super::source::body(object).is_none() && touches(state, object, PLANE)
        }
        (GeoValue::Space(SpaceValue::Surface), _) => {
            object
                .effective_expr()
                .filter(|e| matches!(e, Expr::Equation { .. }))
                .and_then(|e| crate::space::kind3(state, e, &env))
                .is_some_and(|k| matches!(k, setika_space::Kind3::ImplicitSurface(_)))
                && touches(state, object, SPACE)
        }
        _ => false,
    }
}

/// Kan likningen ha løsninger som ikke tegnes: er en del av den null et sted uten å skifte fortegn
/// der (`cos(x − y) = 1`, `x⁴ + y⁴ = 0`)? Hver faktor ses for seg, også når likningen tegnes samlet:
/// linjen i `(cos(x − y) − 1)·(x + y) = 0` skifter fortegn, resten ikke. Søket avhenger ikke av
/// utsnittet, så en vanlig kurve utenfor det regnes ikke med.
fn touches(state: &State, object: &GeoObject, vars: &[&str]) -> bool {
    let Some(f) = object.effective_expr().and_then(difference_of) else { return false };
    let env = GeoEnv::stopping(state);
    let plane = vars.len() == 2;
    let (mut all, drawn_apart) =
        split(state, &f, vars).map_or((Vec::new(), false), |s| (s.out, s.reduced));
    if !drawn_apart {
        // To faktorer kan skifte fortegn samme sted, så produktet ikke gjør det.
        all.push(Part { expr: f, guards: Vec::new() });
    }
    all.iter().any(|part| {
        !(plane && drawn_apart && only_point(&part.expr, &env).is_some())
            && touch(&|p| value(&part.expr, &env, p, vars), vars)
                .is_some_and(|p| p.is_none_or(|p| part.admits(&env, p, vars)))
    })
}

/// Et sted `f` er null uten å skifte fortegn; `Some(None)` når den er null på et helt område.
/// `None` når `f` skifter fortegn, eller når den ikke ser ut til å bli null.
fn touch(f: &dyn Fn([f64; 3]) -> f64, vars: &[&str]) -> Option<Option<[f64; 3]>> {
    const REACH: f64 = 10.0;
    const STARTS: usize = 6;
    const STEPS: usize = 90;
    let n: usize = if vars.len() == 2 { 25 } else { 11 };
    // Skjøvet, så rutenettet ikke treffer en kurve gjennom hele tall.
    let at = |i: usize| REACH * (2.0 * (i as f64 + 0.4137) / n as f64 - 1.0);
    let mut seen: Vec<([f64; 3], f64)> = (0..n.pow(vars.len() as u32))
        .map(|i| {
            let mut p = [0.0; 3];
            for (k, c) in p.iter_mut().enumerate().take(vars.len()) {
                *c = at(i / n.pow(k as u32) % n);
            }
            (p, f(p))
        })
        .filter(|(_, v)| v.is_finite())
        .collect();
    if seen.iter().any(|(_, v)| *v > 0.0) && seen.iter().any(|(_, v)| *v < 0.0) {
        return None;
    }
    seen.sort_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));
    let zeros = seen.iter().filter(|(_, v)| *v == 0.0).count();
    if zeros * 20 > seen.len() {
        // Null på et område, om det ikke bare er et uttrykk som blir for lite for flyttallene
        // (`e^(-x^4) = 0`).
        let tiny = seen.iter().any(|(_, v)| *v != 0.0 && v.abs() < 1e-100);
        return (!tiny).then_some(None);
    }
    seen.iter().take(STARTS).find_map(|(start, _)| {
        let mut p = *start;
        for _ in 0..STEPS {
            let v = f(p);
            if v == 0.0 {
                break;
            }
            let h = 1e-6 * size_of(p);
            let mut g = [0.0; 3];
            for k in 0..vars.len() {
                let (mut a, mut b) = (p, p);
                a[k] -= h;
                b[k] += h;
                g[k] = (f(b) - f(a)) / (2.0 * h);
            }
            let squared: f64 = g.iter().map(|c| c * c).sum();
            if !v.is_finite() || !squared.is_finite() || squared == 0.0 {
                break;
            }
            for k in 0..3 {
                p[k] -= v * g[k] / squared;
            }
        }
        let v = f(p);
        // Hvor langt `f` når over og under null i avstanden `d`.
        let around = |d: f64| {
            beside(p, d * size_of(p), vars)
                .map(f)
                .filter(|v| v.is_finite())
                .fold((0.0, 0.0), |(up, down): (f64, f64), v| (up.max(v), down.max(-v)))
        };
        let (up, down) = around(0.05);
        let largest = up.max(down);
        // En liten kurve langt fra origo ligger helt innenfor den største avstanden, så det ses
        // også nærmere. Der teller bare et skifte som er større enn avrundingen.
        let crosses = (up > 0.0 && down > 0.0)
            || [1e-3, 1e-5].into_iter().any(|d| {
                let (up, down) = around(d);
                up.min(down) > 1e-2 * up.max(down)
            });
        (v.abs() <= 1e-9 * largest && largest > 0.0 && !crosses).then_some(Some(p))
    })
}
