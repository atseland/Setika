//! `Invers(f)`: den omvendte funksjonen til en funksjon av én variabel (#20). Matriseinversen er
//! den samme kommandoen med en matrise som argument og går sin vanlige vei.
//!
//! Den omvendte funksjonen er løsningen av `f(x) = y` for `x`, med `Løs` og definisjonsmengden
//! til `f`. Gir `Løs` én løsning, er `f` én-til-én, og betingelsen på løsningen er verdimengden
//! til `f`, som blir definisjonsmengden til den omvendte (eierens valg O2, #20). Gir `Løs` flere
//! løsninger eller ingen, er svaret en feil: `fn.notOneToOne` når to x-verdier er funnet med samme
//! y-verdi, ellers `fn.inverseUnknown`. Svaret er aldri en gjetning.
//!
//! På et intervall `a <= x <= b` (også med åpne ender, `0 < x <= 1`) kan `Løs` med mengden ofte
//! ikke avgjøre betingelsene i y (`x^2` på `[0, 1]`, #164). Da prøves løsningene `Løs` gir uten
//! mengden, én og én (se [`Evaluator::inverse_on_interval`]).

use super::*;
use setika_expr::RelOp;

fn unknown(name: &str) -> Message {
    msg!("fn.inverseUnknown", name = name)
}

fn not_one_to_one(name: &str) -> Message {
    msg!("fn.notOneToOne", name = name)
}

/// Løsningene `x = g(y)` fra `Løs`, med betingelsene samlet om de har noen.
fn solutions(answer: &Expr, var: &str) -> Option<Vec<(Expr, Option<Expr>)>> {
    let one = |e: &Expr| -> Option<(Expr, Option<Expr>)> {
        match e {
            Expr::Equation { lhs, rhs } if matches!(&**lhs, Expr::Symbol(s) if s == var) => {
                Some(((**rhs).clone(), None))
            }
            Expr::Call { name, args } if name == cas::WHEN => match args.as_slice() {
                [Expr::Equation { lhs, rhs }, conditions @ ..] if matches!(&**lhs, Expr::Symbol(s) if s == var) =>
                {
                    let conditions =
                        conditions.iter().filter(|c| !cas::is_integer_mark(c)).cloned().collect();
                    Some(((**rhs).clone(), evaluator::all_of(conditions)))
                }
                _ => None,
            },
            _ => None,
        }
    };
    match answer {
        Expr::List(items) => items.iter().map(one).collect(),
        other => one(other).map(|s| vec![s]),
    }
}

impl Evaluator<'_> {
    /// `Invers(f)` når argumentet er en funksjon og ikke en matrise. `None` når argumentet ikke
    /// er en funksjon, så matriseinversen tar det.
    pub(super) fn inverse_function(
        &mut self,
        name: &str,
        args: &[Expr],
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Result<Option<Expr>, Message> {
        let [arg] = args else { return Ok(None) };
        if crate::matrices::is_matrix_valued(arg, self.lookup) {
            return Ok(None);
        }
        // `f = 2x + 1` uten variabel er uttrykket `2x + 1`.
        let written = match arg {
            Expr::Symbol(s) if !bound.contains(s) && !keep.contains(s) => {
                match self.binding(s, depth)? {
                    Some(Binding::Value(value)) if !value.free_symbols().is_empty() => Some(value),
                    _ => None,
                }
            }
            _ => None,
        };
        let arg = written.as_ref().unwrap_or(arg);
        let free = |s: &String| {
            !bound.contains(s) && !keep.contains(s) && self.lookup.binding(s).is_none()
        };
        // Funksjonen som et kall i variabelen: `f(x)` for `f`, eller uttrykket selv (`2x + 3`).
        let named = matches!(arg, Expr::Symbol(_));
        let (call, var, domain) = match arg {
            Expr::Symbol(s) if !bound.contains(s) && !keep.contains(s) => {
                match self.binding(s, depth)? {
                    Some(Binding::Function { params, pieces }) => {
                        let [param] = params.as_slice() else {
                            return Err(msg!("fn.notOneVariable", name = s));
                        };
                        if pieces.len() > 1 {
                            return Err(unknown(name));
                        }
                        let domain = pieces.first().and_then(|p| p.condition.clone());
                        let call = Expr::call(s.clone(), vec![Expr::symbol(param)]);
                        (call, param.clone(), domain)
                    }
                    Some(Binding::Sequence(_)) => return Err(whole::needs_function(name)),
                    _ => return Ok(None),
                }
            }
            other => {
                // Et uttrykk regnes ut først, så `Invers(Invers(f))` ser den indre omvendte. Mengden
                // uttrykket legger igjen (`f(x)` med f avgrenset), er definisjonsmengden her og hører
                // ikke til kommandoen rundt.
                let before = self.restrictions.len();
                let walked = self.walk(other, bound, keep, depth);
                let found = self.restrictions.split_off(before);
                match walked? {
                    Expr::Assign { name: own, params: Some(mut params), mut pieces }
                        if own.is_empty() && params.len() == 1 && pieces.len() == 1 =>
                    {
                        let piece = pieces.remove(0);
                        (piece.value, params.remove(0), piece.condition)
                    }
                    walked => {
                        // Variabelen til en definisjon eller kommando rundt (`g(x) := Invers(2x + 3)`,
                        // `Løs(Invers(f(x)) = 2)`) er variabelen her; navn med verdi (glidere,
                        // konstanter) er det ikke.
                        let letters: Vec<String> = walked
                            .free_symbols()
                            .into_iter()
                            .filter(|s| self.lookup.binding(s).is_none())
                            .collect();
                        match letters.as_slice() {
                            [] => return Ok(None),
                            [one] => {
                                let var = one.clone();
                                (walked, var, evaluator::all_of(found))
                            }
                            _ => return Err(msg!("fn.notOneVariable", name = name)),
                        }
                    }
                }
            }
        };
        // Verdiene til en følge er løsrevne punkter; den omvendte er bare definert i dem.
        if whole::indexed(&domain, Some(&var)) {
            return Err(whole::needs_function(name));
        }
        // Bokstaven for funksjonsverdien i likningen: en som ikke står i funksjonen slik den er
        // regnet ut, eller i mengden (`f(x) := x - y` har y i kroppen, ikke i kallet `f(x)`).
        let before = self.restrictions.len();
        let expanded = self.walk(&call, bound, keep, depth);
        self.restrictions.truncate(before);
        let mut mentioned = call.free_symbols();
        let expanded_body = expanded?;
        mentioned.extend(expanded_body.free_symbols());
        if let Some(d) = &domain {
            mentioned.extend(d.free_symbols());
        }
        let Some(value) = ["y", "u", "v", "w", "t", "s"]
            .into_iter()
            .find(|v| *v != var && !mentioned.contains(*v) && free(&(*v).to_owned()))
        else {
            return Err(unknown(name));
        };
        let solve = commands::norwegian(Op::Cas(CasOp::Solve));
        let equation = Expr::equation(call, Expr::symbol(value));
        // En funksjon gitt ved navn har mengden i kallet `f(x)`; et utregnet uttrykk med mengde
        // (den indre i `Invers(Invers(f))`) får den som betingelse i `Løs`.
        let mut solve_args = vec![equation];
        if !named && let Some(d) = &domain {
            solve_args.push(d.clone());
        }
        solve_args.push(Expr::options(vec![Expr::symbol(&var)]));
        let written = Expr::call(solve, solve_args);
        let found = self.walk(&written, bound, keep, depth);
        let found = found.ok();
        let parts = found.as_ref().and_then(|a| solutions(a, &var)).unwrap_or_default();
        let on_interval = |this: &mut Self| match &domain {
            Some(d) => this.inverse_on_interval(&expanded_body, &var, value, d, bound, keep, depth),
            None => None,
        };
        // Hver løsning må være en formel i y; et tall avgjør ikke. En ny bokstav (heltallet `k` i
        // `π*k + atan(y)`) betyr mange løsninger, og da avgjøres ingenting.
        let known = |e: &Expr| e.free_symbols().iter().all(|s| s == value || mentioned.contains(s));
        if parts.iter().any(|(g, c)| {
            !g.free_symbols().contains(value) || !known(g) || c.as_ref().is_some_and(|c| !known(c))
        }) {
            if let Some((g, c)) = on_interval(self) {
                return Ok(Some(self.inverse_answer(&g, c, value, var.clone())));
            }
            // `asin(y) + k·2π`: to verdier av heltallet gir to x med samme funksjonsverdi.
            let turned = |turn: i64, g: &Expr| {
                let letters = g.free_symbols().into_iter();
                let at: Vec<(String, Expr)> = letters
                    .filter(|s| s != value && !mentioned.contains(s))
                    .map(|s| (s, Expr::int(turn)))
                    .collect();
                substitute(g, &at)
            };
            let turns: Vec<(Expr, Option<Expr>)> = parts
                .iter()
                .flat_map(|(g, c)| [0, 1].map(|turn| (turned(turn, g), c.clone())))
                .collect();
            return match domain.is_none() && self.two_with_one_value(&turns, value) {
                true => Err(not_one_to_one(name)),
                false => Err(unknown(name)),
            };
        }
        let (inverse, condition) = match parts.as_slice() {
            [(g, condition)] => (g.clone(), condition.clone()),
            _ if let Some(found) = on_interval(self) => found,
            [] => return Err(unknown(name)),
            _ if domain.is_none() => {
                if self.two_with_one_value(&parts, value) {
                    return Err(not_one_to_one(name));
                }
                return Err(unknown(name));
            }
            _ => return Err(unknown(name)),
        };
        Ok(Some(self.inverse_answer(&inverse, condition, value, var)))
    }

    /// Svaret `x = g(y)` skrevet i variabelen.
    fn inverse_answer(
        &mut self,
        inverse: &Expr,
        condition: Option<Expr>,
        value: &str,
        var: String,
    ) -> Expr {
        let to_var = [(value.to_owned(), Expr::symbol(&var))];
        let inverse = substitute(inverse, &to_var);
        let condition = condition.map(|c| substitute(&c, &to_var));
        // Svaret er en verdi, med definisjonsmengden i samme form som en avgrenset funksjon uten
        // navn (som `Deriver(f)`), så `g(x) := Invers(f)` definerer g på verdimengden til f.
        // Inni en annen kommando (`Løs(Invers(f) = 2)`) følger mengden med som for `f(x)`.
        if let Some(c) = &condition {
            self.restrictions.push(c.clone());
        }
        // Også uten mengde er svaret en funksjon av variabelen, så `g(x) := Invers(f)` med
        // `f(t) := 2t + 3` bytter t til x.
        Expr::Assign {
            name: String::new(),
            params: Some(vec![var]),
            pieces: vec![Piece::new(inverse, condition)],
        }
    }

    /// Den omvendte funksjonen til `body` på et intervall `domain` (`a <= x <= b`, #164),
    /// bevist uten å gjette. Verdimengden `R = [m, M]` er minste og største verdi av `body` på
    /// intervallet. En løsning `x = g(y)` av `body = y` (fra `Løs` uten mengden) godtas når `g` er
    /// definert på hele `R`, betingelsen fra `Løs` holder på hele `R`, og minste og største verdi
    /// av `g` på `R` er nøyaktig `a` og `b`. Da er `body(g(y)) = y` på `R`, og hver `x` i `[a, b]`
    /// er `g(y)` for en `y` i `R` (`g` er kontinuerlig), så `body` er én-til-én på intervallet og
    /// `g` er den omvendte. Svaret er `g` og `m <= y <= M`; `None` når noe ikke kan avgjøres.
    /// En åpen ende der `body` er definert, regnes som lukket, og verdien der står utenfor.
    #[expect(clippy::too_many_arguments, reason = "samme oppslag som kalleren")]
    fn inverse_on_interval(
        &mut self,
        body: &Expr,
        var: &str,
        value: &str,
        domain: &Expr,
        bound: &Names,
        keep: &Names,
        depth: u32,
    ) -> Option<(Expr, Option<Expr>)> {
        use setika_expr::domain::{self as dom, Bounds};
        let b = dom::bounds(domain, var).ok()?;
        let (low, high) = (b.lower?, b.upper?);
        // En åpen ende (`0 < x <= 1`): beviset gjøres på det lukkede intervallet, og verdien i
        // den utelatte enden tas ut av verdimengden etterpå. Det krever at funksjonen er definert
        // i enden; ellers kan ikke avgjøres (`1/x` på `0 < x <= 1`).
        let open = [!low.closed, !high.closed];
        if [&low, &high]
            .iter()
            .any(|end| !end.closed && cas::in_domain(body, var, &end.value) != Ok(true))
        {
            return None;
        }
        let domain = &Bounds::closed(low.value.clone(), high.value.clone()).to_expr(var)?;
        let name = commands::norwegian(Op::Cas(CasOp::Solve));
        let extreme = |f: &Expr, v: &str, within: &Expr, maximum: bool| {
            piecewise::global_value(
                &[Piece::new(f.clone(), Some(within.clone()))],
                v,
                maximum,
                name,
            )
            .ok()
        };
        let range_low = extreme(body, var, domain, false)?;
        let range_high = extreme(body, var, domain, true)?;
        let range = Bounds::closed(range_low.clone(), range_high.clone()).to_expr(value)?;
        // Funksjonen er én-til-én og kontinuerlig på `[a, b]`, så verdien i en ende er minste
        // eller største verdi (D372: en avtakende funksjon bytter side). Den utelatte endens verdi
        // blir en åpen ende av verdimengden.
        let at = |end: &Expr| substitute(body, &[(var.to_owned(), end.clone())]);
        let ends = [at(&low.value), at(&high.value)];
        let equal =
            |a: &Expr, b: &Expr| piecewise::exact_order(a, b) == Some(std::cmp::Ordering::Equal);
        let mut shown = Bounds::closed(range_low.clone(), range_high.clone());
        for (end, excluded) in ends.iter().zip(open) {
            if !excluded {
                continue;
            }
            match (&mut shown.lower, &mut shown.upper) {
                (Some(l), _) if equal(end, &range_low) => l.closed = false,
                (_, Some(h)) if equal(end, &range_high) => h.closed = false,
                _ => return None,
            }
        }
        let shown = shown.to_expr(value)?;
        let solve = Expr::call(
            name,
            vec![
                Expr::equation(body.clone(), Expr::symbol(value)),
                Expr::options(vec![Expr::symbol(var)]),
            ],
        );
        let answer = self.walk(&solve, bound, keep, depth).ok()?;
        let parts = solutions(&answer, var)?;
        let middle = Expr::binary(
            BinaryOp::Div,
            Expr::binary(BinaryOp::Add, range_low.clone(), range_high.clone()),
            Expr::int(2),
        );
        let points = [range_low.clone(), middle, range_high.clone()];
        let defined_on_range = |g: &Expr| {
            let numbers = (piecewise_number(&range_low)?, piecewise_number(&range_high)?);
            let breaks = cas::domain_breaks(g, value, Some(numbers)).ok()?;
            let inside = breaks
                .iter()
                .any(|p| piecewise_number(p).is_none_or(|v| v > numbers.0 && v < numbers.1));
            Some(!inside && points.iter().all(|p| cas::in_domain(g, value, p) == Ok(true)))
        };
        // Betingelsen fra `Løs` (`y >= 0`) må holde på hele `R`: hver ulikhet `u op v` leses
        // av minste eller største verdi av `u - v` der.
        let holds_on_range = |c: &Expr| -> Option<bool> {
            let mut leaves = Vec::new();
            and_leaves(c, &mut leaves);
            for leaf in leaves {
                let Expr::Relation { op, lhs, rhs } = leaf else { return Some(false) };
                let d = Expr::binary(BinaryOp::Sub, (**lhs).clone(), (**rhs).clone());
                let zero = Expr::int(0);
                let ok = match op {
                    RelOp::Ge | RelOp::Gt => {
                        let m = extreme(&d, value, &range, false)?;
                        let order = piecewise::exact_order(&m, &zero)?;
                        if *op == RelOp::Ge { order.is_ge() } else { order.is_gt() }
                    }
                    RelOp::Le | RelOp::Lt => {
                        let m = extreme(&d, value, &range, true)?;
                        let order = piecewise::exact_order(&m, &zero)?;
                        if *op == RelOp::Le { order.is_le() } else { order.is_lt() }
                    }
                    RelOp::Ne => return Some(false),
                };
                if !ok {
                    return Some(false);
                }
            }
            Some(true)
        };
        for (g, condition) in parts {
            let free = g.free_symbols();
            if !free.contains(value) || free.iter().any(|s| s != value) {
                continue;
            }
            if defined_on_range(&g) != Some(true) {
                continue;
            }
            if condition.as_ref().is_some_and(|c| holds_on_range(c) != Some(true)) {
                continue;
            }
            let (Some(g_low), Some(g_high)) =
                (extreme(&g, value, &range, false), extreme(&g, value, &range, true))
            else {
                continue;
            };
            if equal(&g_low, &low.value) && equal(&g_high, &high.value) {
                return Some((g, Some(shown)));
            }
        }
        None
    }

    /// Finnes en y-verdi der to av løsningene gjelder og gir ulike x? Da er funksjonen ikke
    /// én-til-én. Prøver noen få tall; svaret er bare `true` når det er vist eksakt.
    fn two_with_one_value(&self, parts: &[(Expr, Option<Expr>)], value: &str) -> bool {
        let holds = |c: &Option<Expr>, at: &[(String, Expr)]| {
            c.as_ref().is_none_or(|c| cas::decide(&substitute(c, at)) == Some(true))
        };
        for y in [0, 1, 2, 3, 5, 10, -1, -2] {
            let at = [(value.to_owned(), Expr::int(y))];
            let valid: Vec<Expr> = parts
                .iter()
                .filter(|(_, c)| holds(c, &at))
                .map(|(g, _)| substitute(g, &at))
                .collect();
            for (i, a) in valid.iter().enumerate() {
                for b in &valid[i + 1..] {
                    let differ = Expr::relation(RelOp::Ne, a.clone(), b.clone());
                    if cas::decide(&differ) == Some(true) {
                        return true;
                    }
                }
            }
        }
        false
    }
}

fn piecewise_number(e: &Expr) -> Option<f64> {
    eval_f64(e, &EmptyEnv).ok().filter(|v| v.is_finite())
}

fn and_leaves<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Binary { op: BinaryOp::And, lhs, rhs } => {
            and_leaves(lhs, out);
            and_leaves(rhs, out);
        }
        other => out.push(other),
    }
}
