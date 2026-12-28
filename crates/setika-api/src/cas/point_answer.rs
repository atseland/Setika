//! Svaret til en kommando som finner punkter på en graf (`Nullpunkt(f)`, `Toppunkt(f)`), lest som
//! punkter, og regelen for når punktene i raden står i stedet for svarlinja (D383).
//!
//! Svarlinja (`x = -2 ∨ x = 2`) tas bort bare når hver løsning i svaret har sitt eget synlige punkt
//! i raden, og punktet sier det samme som svaret: har motoren løsningen eksakt, står punktet
//! eksakt. Ellers ville eleven mistet en løsning eller en eksakt verdi uten å få vite det. Svar som
//! ikke er en liste av tall eller punkter (en familie, `x = k·π`, eller en løsning med en
//! betingelse), leses ikke her, og da står linja. `Ekstremalpunkt` beholder linja: den sier hvilken
//! type hvert punkt er.

use std::collections::HashSet;

use setika_expr::commands::CasOp;
use setika_expr::{EmptyEnv, Expr, eval_f64};
use setika_geo::{GeoObject, ObjectId, angles};

use crate::cas::points::{self, Found};

/// Løsningene i svaret, regnet ut med raden (`rows/compute.rs`) og lest av navngivingen.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PointAnswer {
    /// Punktet for hver løsning, og hvor det ligger i figuren.
    solutions: Vec<(Expr, (f64, f64))>,
    /// Punktene slik motoren regner videre med dem ([`as_calculated`]), i samme rekkefølge.
    calculated: Vec<Expr>,
    /// Svaret sier hvilken type hvert punkt er (`Ekstremalpunkt`).
    typed: bool,
    /// Svaret er tilnærmet og står med ≈: punktene trenger ikke å være eksakte for å si det samme.
    approximate: bool,
    /// Motoren fant løsningene ved søk, så lista er ikke vist komplett (D380).
    searched: bool,
}

impl PointAnswer {
    /// Løsningene i svaret `result` på raden `full` (`Nullpunkt(f)` eller `N = Nullpunkt(f)`).
    /// `None` når raden ikke er en slik kommando, eller en løsning ikke er et punkt.
    pub(crate) fn read(full: &Expr, result: Option<&Expr>, degrees: bool) -> Option<PointAnswer> {
        let Expr::Call { name, args } = full.assigned_value().unwrap_or(full) else { return None };
        let op = point_command(name).filter(|_| args.len() == 1)?;
        let result = result?;
        let Expr::List(listed) = result.assigned_value().unwrap_or(result) else { return None };
        let calculated = solution_points(op, &as_calculated(listed))?;
        let solutions = calculated
            .iter()
            .cloned()
            .map(|point| {
                let Expr::Tuple(parts) = &point else { return None };
                let number = |e: &Expr| eval_f64(e, &EmptyEnv).ok().filter(|v| v.is_finite());
                let at = (number(parts.first()?)?, number(parts.get(1)?)?);
                Some((if degrees { angles::degree_form(&point) } else { point }, at))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(PointAnswer {
            solutions,
            calculated,
            typed: op == CasOp::Extremum,
            approximate: false,
            searched: false,
        })
    }

    /// Svaret med det utregningen vet om hvordan løsningene er funnet.
    pub(crate) fn found(self, approximate: bool, searched: bool) -> PointAnswer {
        PointAnswer { approximate, searched, ..self }
    }

    /// De eksakte punktene radene under regner med for objektene raden eier (#205): samme krav som i
    /// raden selv, så `E` under er eksakt akkurat når raden viser det eksakte punktet (D380).
    pub(crate) fn exact_points(&self, owned: &[&GeoObject]) -> Vec<(ObjectId, Expr)> {
        if self.approximate || self.searched {
            return Vec::new();
        }
        let at: Vec<(f64, f64)> = self.solutions.iter().map(|(_, at)| *at).collect();
        points::link_at(&at, owned)
            .into_iter()
            .map(|(id, i)| (id, self.calculated[i].clone()))
            .filter(|(_, point)| !setika_cas::has_decimal(point))
            .collect()
    }

    /// Legg de eksakte verdiene i svaret på punktene i `shown` som mangler en i `found`
    /// (`sin(x)` med grenser: likningssettet i `points.rs` gir en familie, men svaret har `π/2`),
    /// og si om punktene sier alt svaret sier.
    pub(crate) fn told_by(&self, found: &mut Found, shown: &[&GeoObject]) -> Told {
        let at: Vec<(f64, f64)> = self.solutions.iter().map(|(_, at)| *at).collect();
        let linked = points::link_at(&at, shown);
        // Likningssettet i `points.rs` gir en familie (`sin(x) = 1 - 1/10^18`), men svaret med
        // grenser har løsningene hver for seg.
        found.crowded |= points::merged_at(&at, shown);
        // D380: aldri en eksakt verdi fra en liste som ikke er komplett.
        if !self.approximate && !self.searched {
            for o in shown {
                if let Some(&i) = linked.get(&o.id)
                    && found.at(o).is_none()
                    && !setika_cas::has_decimal(&self.solutions[i].0)
                {
                    let (value, at) = self.solutions[i].clone();
                    found.add(o.id, value, at);
                }
            }
        }
        // Hvert punkt hører til én løsning, og hver løsning har et punkt som sier det samme.
        let covered: HashSet<usize> = shown
            .iter()
            .filter(|o| self.approximate || found.at(o).is_some())
            .filter_map(|o| linked.get(&o.id).copied())
            .collect();
        let all = !self.solutions.is_empty()
            && covered.len() == self.solutions.len()
            && linked.len() == shown.len();
        Told {
            replaces_answer: all && !self.typed,
            complete: all && !self.approximate && !self.searched,
        }
    }
}

/// Det punktene i raden sier, målt mot svaret ([`PointAnswer::told_by`]).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Told {
    /// Punktene står i stedet for svarlinja (D383).
    pub replaces_answer: bool,
    /// Motoren har alle løsningene eksakt, og alle står i raden: ingen punkter kan mangle.
    pub complete: bool,
}

/// Kommandoen `name` når svaret er punktene på en graf.
pub(crate) fn point_command(name: &str) -> Option<CasOp> {
    setika_cas::command_op(name).filter(|op| {
        matches!(
            op,
            CasOp::Roots
                | CasOp::Extremum
                | CasOp::LocalMaximum
                | CasOp::LocalMinimum
                | CasOp::StationaryInflection
                | CasOp::Inflection
        )
    })
}

/// Løsningene slik motoren regner dem, i radianer. I gradmodus er en løsning av en likning lest
/// tilbake i grader og merket (`x = asin(3/5)`), mens et toppunkt står som motoren ga det.
pub(crate) fn as_calculated(solutions: &[Expr]) -> Vec<Expr> {
    solutions
        .iter()
        .map(|s| setika_cas::degree_marked(s).map_or_else(|| s.clone(), angles::radian_form))
        .collect()
}

/// Punktet for hver løsning: `x = -1` for et nullpunkt, `Toppunkt = (-1, 2)` for et ekstremalpunkt
/// og `(-1, 2)` for et toppunkt. `None` når en av dem er noe annet eller har et ukjent navn.
pub(crate) fn solution_points(op: CasOp, solutions: &[Expr]) -> Option<Vec<Expr>> {
    let roots = op == CasOp::Roots;
    solutions
        .iter()
        .map(|s| {
            let point = match s {
                Expr::Tuple(parts) if !roots && parts.len() == 2 => s.clone(),
                Expr::Equation { lhs, rhs } => match (&**lhs, &**rhs) {
                    // Variabelen er funksjonens egen (`f(t) := t^2 - 4` gir `t = -2`).
                    (Expr::Symbol(_), value) if roots => {
                        Expr::Tuple(vec![value.clone(), Expr::int(0)])
                    }
                    (Expr::Symbol(_), point @ Expr::Tuple(parts)) if !roots && parts.len() == 2 => {
                        point.clone()
                    }
                    _ => return None,
                },
                _ => return None,
            };
            point.free_symbols().is_empty().then_some(point)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use setika_geo::Construction;

    /// Punkter i figuren på `at`.
    fn figure(at: &[(f64, f64)]) -> Construction {
        let mut s = crate::Session::new();
        for (x, y) in at {
            crate::test_support::eval(&mut s, &format!("({x}, {y})"));
        }
        s.construction().clone()
    }

    fn answer(call: &str, solutions: &str) -> PointAnswer {
        let parse = |t: &str| setika_expr::parse(t).unwrap();
        PointAnswer::read(&parse(call), Some(&parse(solutions)), false).expect("punkter")
    }

    fn told(answer: &PointAnswer, at: &[(f64, f64)]) -> (Told, usize) {
        let c = figure(at);
        let shown: Vec<&GeoObject> = c.objects().collect();
        assert_eq!(shown.len(), at.len());
        let mut found = Found::default();
        let told = answer.told_by(&mut found, &shown);
        (told, shown.iter().filter(|o| found.at(o).is_some()).count())
    }

    #[test]
    fn every_solution_needs_its_own_point() {
        let a = answer("Nullpunkt(f)", "{x = -2, x = 2}");
        let (all, exact) = told(&a, &[(-2.0, 0.0), (2.0, 0.0)]);
        assert!(all.replaces_answer && all.complete);
        assert_eq!(exact, 2);
        // Ett punkt mangler, også når antallet stemmer (to punkter på samme løsning).
        assert!(!told(&a, &[(-2.0, 0.0)]).0.replaces_answer);
        assert!(!told(&a, &[(-2.0, 0.0), (-2.0, 0.0)]).0.replaces_answer);
        // Et punkt som ikke er noen av løsningene.
        assert!(!told(&a, &[(-2.0, 0.0), (2.0, 0.0), (5.0, 0.0)]).0.replaces_answer);
        assert!(!told(&a, &[(-2.0, 0.0), (2.001, 0.0)]).0.replaces_answer);
        assert!(!told(&a, &[]).0.replaces_answer);
    }

    /// To løsninger nær hverandre: et punkt mellom dem kan ikke kobles, og da står linja.
    #[test]
    fn a_point_between_two_close_solutions_is_not_linked() {
        let a = answer("Nullpunkt(f)", "{x = 1, x = 1 + 10^(-6)}");
        let (told, exact) = told(&a, &[(1.000_000_5, 0.0), (1.000_001, 0.0)]);
        assert!(!told.replaces_answer);
        assert!(exact < 2);
    }

    /// D380: en liste funnet ved søk gir aldri en eksakt verdi, og linja med de eksakte står.
    #[test]
    fn a_searched_or_rounded_list_gives_no_exact_value() {
        let at = [(3.0, 0.0)];
        let exact = answer("Nullpunkt(f)", "{x = 3}");
        let (searched, values) = told(&exact.clone().found(false, true), &at);
        assert!(!searched.replaces_answer && !searched.complete);
        assert_eq!(values, 0);
        // Et tilnærmet svar sier ikke mer enn ≈-punktet, så punktet står i stedet.
        let (rounded, values) = told(&exact.found(true, true), &at);
        assert!(rounded.replaces_answer && !rounded.complete);
        assert_eq!(values, 0);
    }

    #[test]
    fn the_typed_answer_is_never_replaced() {
        let a = answer("E = Ekstremalpunkt(f)", "{Toppunkt = (1, 2)}");
        let (told, exact) = told(&a, &[(1.0, 2.0)]);
        assert!(!told.replaces_answer && told.complete);
        assert_eq!(exact, 1);
    }

    #[test]
    fn a_family_a_condition_and_a_numbered_call_are_not_points() {
        let parse = |t: &str| setika_expr::parse(t).unwrap();
        for (call, solutions) in [
            ("Nullpunkt(f)", "{x = k*pi}"),
            ("Toppunkt(f)", "{(a, 1)}"),
            ("Nullpunkt(f, 1)", "{x = 1}"),
            ("Skjæring(f)", "{x = 1}"),
        ] {
            assert_eq!(PointAnswer::read(&parse(call), Some(&parse(solutions)), false), None);
        }
    }
}
