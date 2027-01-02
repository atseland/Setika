//! Kommandoer som mister et krav, holdt utenfor når en delt forskrift deles i biter: bitene regnes
//! ut, men kravet i `Hvis(x >= 0, Forenkle(x^2/x), 1)` må kunne leses i biten etterpå (D345). Eier
//! ikke hvilke krav som er mistet ([`lost_by_command`]) eller delingen ([`super::divided`]).

use super::*;
use std::cell::RefCell;

/// Foran nummeret til en kommando som er holdt utenfor: `§§0(x)`.
const SEAL: &str = "§§";

/// Definisjonene i `lookup`, med kommandoene som mister et krav, byttet ut med stedfortredere.
pub(super) struct Sealed<'a> {
    lookup: &'a dyn Lookup,
    /// Kommandoene, med parameteren de er skrevet i.
    commands: RefCell<Vec<(String, Expr)>>,
}

impl<'a> Sealed<'a> {
    pub(super) fn new(lookup: &'a dyn Lookup) -> Self {
        Sealed { lookup, commands: RefCell::default() }
    }

    /// `expr` i `param` med stedfortredere for kommandoene som mister et krav. Argumentene til de
    /// andre kommandoene røres ikke: de har egne regler.
    pub(super) fn seal(&self, expr: &Expr, param: &str) -> Expr {
        let Expr::Call { name, args } = expr else {
            return expr.map_children(|e| self.seal(e, param));
        };
        let keeps = cas::rewrites(name)
            || family(name) == Some(Family::Derivative)
            || derived_parameter(name, self.lookup).is_some();
        if !keeps {
            return match is_command_call(name, args, self.lookup) {
                true => expr.clone(),
                false => expr.map_children(|e| self.seal(e, param)),
            };
        }
        // `Forenkle(Hvis(…))` er omskrivingen av hver bit: bitene leses slik de er skrevet.
        if splits(expr, self.lookup) {
            return match args.first() {
                Some(whole) if cas::rewrites(name) => self.seal(whole, param),
                _ => expr.clone(),
            };
        }
        if lost_by_command(expr, &[param.to_owned()], None, self.lookup).is_empty() {
            return expr.clone();
        }
        let mut commands = self.commands.borrow_mut();
        commands.push((param.to_owned(), written_out(expr, self.lookup)));
        Expr::call(format!("{SEAL}{}", commands.len() - 1), vec![Expr::symbol(param)])
    }

    /// `expr` med kommandoene tilbake, skrevet i argumentet stedfortrederen har fått.
    pub(super) fn open(&self, expr: &Expr) -> Expr {
        rewrite(expr, &|e| {
            let Expr::Call { name, args } = e else { return None };
            let commands = self.commands.borrow();
            let (param, command) = commands.get(name.strip_prefix(SEAL)?.parse::<usize>().ok()?)?;
            Some(substitute(command, &[(param.clone(), self.open(args.first()?))]))
        })
    }
}

impl Lookup for Sealed<'_> {
    fn binding(&self, name: &str) -> Option<Binding> {
        Some(match self.lookup.binding(name)? {
            Binding::Function { params, pieces } if params.len() == 1 => {
                let seal = |p: Piece| Piece::new(self.seal(&p.value, &params[0]), p.condition);
                let pieces = pieces.into_iter().map(seal).collect();
                Binding::Function { params, pieces }
            }
            other => other,
        })
    }

    fn hook(&self, name: &str, args: &[Expr]) -> Option<Expr> {
        self.lookup.hook(name, args)
    }

    fn defines(&self, name: &str) -> bool {
        self.lookup.defines(name)
    }

    fn is_list(&self, name: &str) -> bool {
        self.lookup.is_list(name)
    }

    fn is_solutions(&self, name: &str) -> bool {
        self.lookup.is_solutions(name)
    }

    fn is_matrix(&self, name: &str) -> bool {
        self.lookup.is_matrix(name)
    }

    fn definition(&self, name: &str) -> Option<Expr> {
        self.lookup.definition(name)
    }

    fn exact_point(&self, name: &str) -> Option<Expr> {
        self.lookup.exact_point(name)
    }
}
