//! `Invers(f)`: den omvendte funksjonen til en funksjon av én variabel (#20). Matriseinversen er
//! den samme kommandoen med en matrise som argument og går sin vanlige vei.
//!
//! Den omvendte funksjonen er løsningen av `f(x) = y` for `x`, med `Løs` og definisjonsmengden
//! til `f`. Gir `Løs` én løsning, er `f` én-til-én, og betingelsen på løsningen er verdimengden
//! til `f`, som blir definisjonsmengden til den omvendte (eierens valg O2, #20). Gir `Løs` flere
//! løsninger eller ingen, er svaret en feil: `fn.notOneToOne` når to x-verdier er funnet med samme
//! y-verdi, ellers `fn.inverseUnknown`. Svaret er aldri en gjetning.

use super::*;
use setika_expr::RelOp;

fn unknown(name: &str) -> Message {
    msg!("fn.inverseUnknown", name = name)
}

fn not_one_to_one(name: &str) -> Message {
    msg!("fn.notOneToOne", name = name)
}

/// Én løsning `x = g(y)` fra `Løs`, med betingelsen om den har en.
fn solutions(answer: &Expr, var: &str) -> Option<Vec<(Expr, Option<Expr>)>> {
    let one = |e: &Expr| -> Option<(Expr, Option<Expr>)> {
        match e {
            Expr::Equation { lhs, rhs } if matches!(&**lhs, Expr::Symbol(s) if s == var) => {
                Some(((**rhs).clone(), None))
            }
            Expr::Call { name, args } if name == cas::WHEN => match args.as_slice() {
                [Expr::Equation { lhs, rhs }, condition] if matches!(&**lhs, Expr::Symbol(s) if s == var) => {
                    Some(((**rhs).clone(), Some(condition.clone())))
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
        // Bokstaven for funksjonsverdien i likningen: en som ikke står i funksjonen slik den er
        // regnet ut, eller i mengden (`f(x) := x - y` har y i kroppen, ikke i kallet `f(x)`).
        let before = self.restrictions.len();
        let expanded = self.walk(&call, bound, keep, depth);
        self.restrictions.truncate(before);
        let mut mentioned = call.free_symbols();
        mentioned.extend(expanded?.free_symbols());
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
        // Hver løsning må være en formel i y; et tall avgjør ikke. En ny bokstav (heltallet `k` i
        // `π*k + atan(y)`) betyr mange løsninger, og da avgjøres ingenting.
        let known = |e: &Expr| e.free_symbols().iter().all(|s| s == value || mentioned.contains(s));
        if parts.iter().any(|(g, c)| {
            !g.free_symbols().contains(value) || !known(g) || c.as_ref().is_some_and(|c| !known(c))
        }) {
            return Err(unknown(name));
        }
        let (inverse, condition) = match parts.as_slice() {
            [(g, condition)] => (g.clone(), condition.clone()),
            [] => return Err(unknown(name)),
            _ if domain.is_none() => {
                if self.two_with_one_value(&parts, value) {
                    return Err(not_one_to_one(name));
                }
                return Err(unknown(name));
            }
            _ => return Err(unknown(name)),
        };
        let to_var = [(value.to_owned(), Expr::symbol(&var))];
        let inverse = substitute(&inverse, &to_var);
        let condition = condition.map(|c| substitute(&c, &to_var));
        // Svaret er en verdi, med definisjonsmengden i samme form som en avgrenset funksjon uten
        // navn (som `Deriver(f)`), så `g(x) := Invers(f)` definerer g på verdimengden til f.
        // Inni en annen kommando (`Løs(Invers(f) = 2)`) følger mengden med som for `f(x)`.
        if let Some(c) = &condition {
            self.restrictions.push(c.clone());
        }
        // Også uten mengde er svaret en funksjon av variabelen, så `g(x) := Invers(f)` med
        // `f(t) := 2t + 3` bytter t til x.
        Ok(Some(Expr::Assign {
            name: String::new(),
            params: Some(vec![var]),
            pieces: vec![Piece::new(inverse, condition)],
        }))
    }

    /// Finnes en y-verdi der to av løsningene gjelder og gir ulike x? Da er funksjonen ikke
    /// én-til-én. Prøver noen få tall; svaret er bare `true` når det er vist eksakt.
    fn two_with_one_value(&self, parts: &[(Expr, Option<Expr>)], value: &str) -> bool {
        let holds = |c: &Option<Expr>, at: &[(String, Expr)]| {
            c.as_ref().is_none_or(|c| cas::decide(&substitute(c, at)) == Some(true))
        };
        for y in [1, 2, 3, 5, 10, -1, -2] {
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
