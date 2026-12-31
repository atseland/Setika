//! Svaret på en rad som bygger på radglidere i radene over ([`Walk::answer_with_sliders`]): med
//! glidertallene, med navnene stående, eller en feil når tallene gjør raden udefinert eller to
//! glidere med samme navn ikke kan holdes atskilt.

use super::calculate::{Asked, parameters};
use super::carried::{self, Carried};
use super::compute::Walk;
use super::present::Work;
use super::references::{filled, placeholder, rewrite};
use super::run::{Outcome, define, with_free_names};
use super::slider_values::{
    is_number, number_or_point, outside_substitutes, shared_slider, valued_command, values_scope,
};
use super::surface::names_in;
use crate::CasMode;
use crate::cas::engine::{Definition, Definitions};
use setika_expr::msg;
use setika_expr::{Expr, Piece};
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// Definisjonene med glidertallene, og de skjulte gliderne tallene kommer fra.
type Values = (Definitions, BTreeSet<String>);

/// Hva slags rad det er, og hva glidertallene derfor betyr for den.
struct Kind {
    /// #124 (eierens valg 2026-12-24): en funksjonsdefinisjon som bygger på en funksjon med
    /// radglidere over (D14), viser glidertallene, som med en global glider (D15). Bare
    /// visningen: det raden gir videre, er symbolsk.
    function: bool,
    /// Det samme gjør et tall eller et punkt som bygger på den (#142, eierens valg 2026-12-24):
    /// `b := f(2)`, `f(2)`, `P := (1, f(1))`. En rad som ikke er en funksjonsdefinisjon, viser
    /// tallene bare når den er et tall eller et punkt av definerte navn, og svaret også er det:
    /// `Løs(f(x) = 0)`, `f(x)` og `f(2) + a` (a er et fritt navn, D14) står med navnene for alle
    /// verdier av gliderne, og regnes ikke en gang til.
    number: bool,
    /// #149 (eierens valg 2026-12-24): en kommando som gir et tall eller et punkt
    /// (`Integral(f(x); 0, 1)`, `Ekstremalpunkt(f)`), regnes bare med glidertallene. Det
    /// symbolske svaret gjelder bare for de fleste verdier (`x = -k/a`), og kommandoen regnes én
    /// gang per dragning. Raden viser og gir videre svaret med glidertallene, eller feilen fra
    /// det.
    command: bool,
    /// #154: navnene som er både glideren i en rad over og et fritt navn her (`f(1) - a`).
    mixed: BTreeSet<String>,
    /// Gliderne med de navnene kommer bare fra funksjoner med glidertall.
    separable: bool,
    /// Raden er et tall eller et punkt med `mixed` som navn: de holdes atskilt ved å regne med
    /// tallene (`2 - a`). Ellers gir raden en feil.
    mixed_number: bool,
}

/// Raden med hver glider skrevet som sin skjulte glider.
struct Distinct {
    expr: Expr,
    /// Navnene som holder et uttrykk med glideren (#195).
    held: Vec<(String, Definition)>,
    /// De skjulte gliderne som er skrevet inn.
    hidden: BTreeSet<String>,
    /// Navnene et `Bytt` av glideren fikk i uttrykket.
    substitutes: Vec<String>,
}

impl Walk<'_> {
    /// Svaret fra motoren på raden, med gliderne i radene over.
    pub(super) fn answer_with_sliders(&self, q: &Asked, work: &mut Work) -> Outcome {
        let kind = self.kind(q, work);
        // Gliderne i to eierrader kan ha samme navn (`f(x) := a x`, `g(x) := a x^2`): det
        // symbolske svaret slår dem sammen, så `f(1) - g(1)` blir 0 der tallene gir -1 (review S19
        // F1, F2). Et tall eller et punkt følger derfor regningen med glidertallene: feiler den,
        // viser raden feilen, og feiler bare den symbolske, viser raden tallet. Det raden gir
        // videre, er da tallet. En funksjonsdefinisjon som gir en feil med tallene (`1/f(x)` med
        // a = 0), viser feilen og gir definisjonen videre med glidertallene (D15, #181).
        let values = values_scope(q.full, q.saved, q.definitions, &self.valued)
            .filter(|_| q.unasked.is_none());
        let scoped = values.is_some();
        // Er raden alt regnet med glidertallene, står det svaret (review S21 F1). Ellers ser
        // kontrollen fra #189 etter om den er udefinert med dem.
        let (outcome, by_values) = match values {
            Some(values) if kind.command || kind.mixed_number => {
                (self.only_values(q, &kind, values, work), true)
            }
            Some(values) => match self.symbolic(q) {
                symbolic if kind.number || (kind.function && symbolic.error.is_none()) => {
                    (self.show_values(q, &kind, values, symbolic, work), true)
                }
                symbolic => (symbolic, false),
            },
            None => (self.symbolic(q), false),
        };
        let distinct =
            (outcome.error.is_none() && !by_values && q.unasked.is_none() && kind.mixed.is_empty())
                .then(|| self.distinct(q, work));
        let outcome = match &distinct {
            Some(distinct) => self.undefined_with_values(q, distinct, outcome, work),
            None => outcome,
        };
        // Bare en rad som faktisk er regnet med glidertallene, er sikker.
        let outcome = match kind.command || by_values || kind.function {
            true => outcome,
            false => self.name_twice(q, distinct.as_ref(), outcome),
        };
        let outcome = self.failed_above(q, outcome, work);
        name_free(q, &kind, scoped, outcome, work)
    }

    fn kind(&self, q: &Asked, work: &Work) -> Kind {
        let Asked { full, definitions, .. } = *q;
        let function = matches!(full, Expr::Assign { params: Some(_), .. });
        let called = |n: &str| definitions.contains_key(n.trim_end_matches('\''));
        let number = !function
            && number_or_point(full, &|n| definitions.contains_key(n), &|n| called(n), false);
        let mixed = carried::mixed(q.saved, &work.row_carried, definitions);
        let separable = mixed.is_disjoint(q.apart);
        let mixed_number = !mixed.is_empty()
            && separable
            && !function
            && number_or_point(
                full,
                &|n| definitions.contains_key(n) || mixed.contains(n),
                &|n| called(n),
                true,
            );
        let command = valued_command(full, definitions);
        Kind { function, number, command, mixed, separable, mixed_number }
    }

    /// Raden regnet bare med glidertallene: den gir videre det den viser.
    fn only_values(
        &self,
        q: &Asked,
        kind: &Kind,
        (mut over, hidden): Values,
        work: &mut Work,
    ) -> Outcome {
        work.shown_values = true;
        work.reads.extend(hidden.iter().cloned());
        // Ikke summen slik den er skrevet (`Sum(f(n); n, 1, m)`, review S20 F1).
        work.counted_form = None;
        // Den frie a-en er ikke glideren (#160).
        let display = with_free_names(&kind.mixed, || self.run_asked(q, q.full, q.typed, &over));
        match &work.passed {
            Some((name, ..)) if display.error.is_none() => {
                let display = define(name, display, &mut over);
                work.valued_after = over.get(name).cloned().map(|d| (d, hidden));
                display
            }
            _ => display,
        }
    }

    /// Et tall, et punkt eller en funksjonsdefinisjon vist med glidertallene, der `outcome` er det
    /// symbolske svaret.
    fn show_values(
        &self,
        q: &Asked,
        kind: &Kind,
        (mut over, hidden): Values,
        outcome: Outcome,
        work: &mut Work,
    ) -> Outcome {
        let full = q.full;
        // Raden regnes på nytt når en glider dras, også når visningen ikke kan bruke tallene nå.
        work.reads.extend(hidden.iter().cloned());
        let display = self.run_asked(q, full, q.typed, &over);
        // Bygger tallet på to eiere eller flere, kan det symbolske svaret ha slått sammen gliderne
        // (`f(1) - g(1)` blir 0): raden gir da videre det den viser, og `$n` og navnet under følger
        // tallet (review S19b F1). Med én eier står a bare for den, og svaret er symbolsk.
        let owners: BTreeSet<&str> = names_in(full)
            .iter()
            .map(|n| n.trim_end_matches('\''))
            .filter_map(|n| self.valued.get_key_value(n).map(|(k, _)| k.as_str()))
            .collect();
        let symbolic = outcome.error.is_none() && owners.len() < 2;
        let shows = display.error.is_none()
            && (kind.function
                || display
                    .result
                    .as_ref()
                    .is_some_and(|r| number_or_point(r, &|_| true, &|_| false, false)));
        work.shown_values = shows && !symbolic;
        work.values_shown = shows;
        if shows {
            let display = match &work.passed {
                Some((name, ..)) => {
                    let display = define(name, display, &mut over);
                    work.valued_after = over.get(name).cloned().map(|d| (d, hidden));
                    display
                }
                None => display,
            };
            return match symbolic {
                true => Outcome {
                    output: display.output,
                    lines: display.lines,
                    decimal: display.decimal,
                    long: display.long,
                    approximate: display.approximate,
                    exact_behind: display.exact_behind,
                    ..outcome
                },
                false => display,
            };
        }
        // #181, D15: gir glidertallene en feil (`f(1)/f(1) + t` ved a = 0), viser også en
        // funksjonsdefinisjon feilen. Radene under regner funksjonen med glidertallene, som med en
        // global glider, ikke med den symbolske, der `a/a` er blitt 1. En a eleven skriver selv,
        // gir feilen fra #154 ([`name_free`]).
        if work.passed.is_some()
            && kind.function
            && display.error.is_some()
            && kind.mixed.is_empty()
            && carried::captured(full, &kind.mixed, q.definitions).is_none()
        {
            pass_with_values(full, hidden, work);
            return display;
        }
        match kind.number && display.error.is_some() {
            true => display,
            false => outcome,
        }
    }

    /// Raden med hver glider skrevet som den skjulte glideren den kom fra ([`Carried::hidden`],
    /// #193); i `$n` den glideren rad `n` bar.
    fn distinct(&self, q: &Asked, work: &Work) -> Distinct {
        let Asked { definitions, .. } = *q;
        let all: BTreeSet<String> =
            self.valued.values().flat_map(|(_, h)| h.iter().cloned()).collect();
        let mut bases: BTreeSet<&str> =
            all.iter().map(|h| h.rsplit_once("_r").map_or(h.as_str(), |(b, _)| b)).collect();
        bases.extend(work.row_carried.hidden.keys().map(String::as_str));
        let hidden = RefCell::new(BTreeSet::new());
        let hide = |e: &Expr, from: &Carried| {
            let named = from.unique_hidden();
            rewrite(e, &|e| match e {
                Expr::Symbol(name) => named.get(name.as_str()).map(|h| {
                    hidden.borrow_mut().insert((*h).to_owned());
                    Expr::symbol((*h).to_owned())
                }),
                _ => None,
            })
        };
        // Parametrene til en definisjon skygger for navnene over (#188).
        let params = parameters(q.full);
        let scope = match params.iter().any(|p| definitions.contains_key(p)) {
            true => {
                let mut unshadowed = definitions.clone();
                unshadowed.retain(|n, _| !params.contains(n));
                Cow::Owned(unshadowed)
            }
            false => Cow::Borrowed(definitions),
        };
        // #192: et `Bytt` av glideren regnes med svaret sitt, med gliderne det fortsatt har skrevet
        // som de skjulte. Står det igjen et glidernavn uten én skjult glider, får byttet et eget
        // navn.
        let value = |e: &Expr| {
            let e = filled(e, q.values);
            let answer = self.cas.evaluate(CasMode::Exact, &e, &scope).ok()?;
            // Gliderne selve byttet bærer, ikke hele raden (review S37 F3).
            let (own, _) = self.carried_by(&e, q.saved, q.own_hidden, definitions);
            let answer = hide(&answer, &own);
            // Bare et uttrykk av tall og navn: en likning, liste eller kommando står ikke inne i
            // en regning.
            let plain = is_number(&answer, &|_| true, &|_| false, false);
            let free = answer.free_symbols();
            (plain && !free.iter().any(|n| bases.contains(n.as_str()))).then_some(answer)
        };
        // Bytt-ene regnes i raden slik den er skrevet, før `$n` er satt inn, så hver `$n` utenfor
        // får sin egen glider.
        let (written, substitutes) = outside_substitutes(q.written, &all, definitions, &value)
            .unwrap_or_else(|| (q.written.clone(), Vec::new()));
        // Review S36 F2: `$2/$2` under `f(x)` har svaret fra rad 2 satt inn (`a x`), med
        // glidernavnet. Det rad 2 bærer, sier hvilken glider a er, så den får det skjulte navnet og
        // glidertallet.
        let values: BTreeMap<String, Expr> = q
            .values
            .iter()
            .map(|(k, value)| {
                let from =
                    placeholder(k).and_then(|n| n.checked_sub(1)).and_then(|i| self.traces.get(i));
                (k.clone(), from.map_or_else(|| value.clone(), |t| hide(value, &t.carried)))
            })
            .collect();
        let expr = filled(&written, &values);
        // Et navn som holder et uttrykk med glideren (`k := f(x)`, så `k/k`), regnes også med
        // glideren det bærer.
        let held = names_in(&expr)
            .iter()
            .filter(|n| !self.valued.contains_key(*n))
            .filter_map(|n| {
                let d =
                    definitions.get(n).filter(|d| d.params.is_none() && d.sequence.is_none())?;
                let from = self.carried.get(n).filter(|from| !from.unique_hidden().is_empty())?;
                Some((n.clone(), rewritten(d, &|e| hide(e, from))))
            })
            .collect();
        Distinct { expr, held, hidden: hidden.into_inner(), substitutes }
    }

    /// Definisjonene raden ser, med glidertallene og navnene i `held`, hver skrevet om med `with`.
    fn with_values(
        &self,
        definitions: &Definitions,
        held: &[(String, Definition)],
        with: &dyn Fn(&Definition) -> Definition,
    ) -> Definitions {
        let mut over = definitions.clone();
        for (name, (d, _)) in &self.valued {
            if definitions.contains_key(name) {
                over.insert(name.clone(), with(d));
            }
        }
        over.extend(held.iter().map(|(name, d)| (name.clone(), with(d))));
        over
    }

    /// #189 (eierens valg 2026-12-25), #190: en rad som står med navnene (D14, D15), er udefinert
    /// når glidertallene gjør den udefinert: `f(x)/f(x)` ved a = 0 er 0/0, ikke 1. Et `Bytt` av
    /// glideren regnes med verdien eleven valgte, så bare det som står utenfor byttet, regnes med
    /// tallene. Bare «ikke definert» gjelder; `f(x)/x` ved a = 0 gir svaret som før, og en annen
    /// feil med tallene endrer ikke svaret.
    fn undefined_with_values(
        &self,
        q: &Asked,
        distinct: &Distinct,
        outcome: Outcome,
        work: &mut Work,
    ) -> Outcome {
        let Distinct { expr, held, hidden: written, substitutes } = distinct;
        let (over, hidden) = match values_scope(expr, q.saved, q.definitions, &self.valued) {
            Some((mut over, mut hidden)) => {
                over.extend(held.iter().cloned());
                hidden.extend(written.iter().cloned());
                (over, hidden)
            }
            None if !written.is_empty() && q.saved.sliders.is_empty() => {
                (self.with_values(q.definitions, held, &Definition::clone), written.clone())
            }
            None => return outcome,
        };
        work.reads.extend(hidden.iter().cloned());
        let Some(error) = self
            .run_asked(q, expr, false, &over)
            .error
            .filter(|e| matches!(e.code.as_str(), "cas.undefined" | "cas.undefinedAt"))
        else {
            return outcome;
        };
        // Som i #181: radene under som leser funksjonen, gir feilen.
        if work.passed.is_some() && pass_with_values(q.full, hidden, work) {
            work.symbolic_kept = Some(outcome);
        }
        // Navnet for byttet hører ikke hjemme i feilen.
        let params = format!("{:?}", error.params);
        match substitutes.iter().any(|n| params.contains(n)) {
            true => Outcome::failed(msg!("cas.undefined")),
            false => Outcome::failed(error.into()),
        }
    }

    /// Review S20 F2: to eierrader har en glider med samme navn, og raden kan ikke regnes med
    /// glidertallene (`Løs(f(1) - g(1) = x)`). Det symbolske svaret slår dem sammen; står navnet
    /// ikke igjen i svaret, er tallet ikke sikkert, og raden gir en feil. Et svar med navnet står
    /// som før. #193: også når gliderne kommer med `$n` (`$3/$5` under `f(x)` og `g(x)`) eller et
    /// navn som holder et uttrykk (`k/m` under `k := f(x)` og `m := g(x)`, review S37 F1).
    fn name_twice(&self, q: &Asked, distinct: Option<&Distinct>, outcome: Outcome) -> Outcome {
        if outcome.error.is_some() {
            return outcome;
        }
        let mut shared = shared_slider(q.written, &self.valued, &self.carried, &self.traces);
        shared.retain(|(name, ..)| {
            outcome.result.as_ref().is_some_and(|r| !r.free_symbols().contains(name))
        });
        let Some((name, ..)) = shared.first() else { return outcome };
        let inseparable = shared.iter().any(|(_, inseparable, _)| *inseparable);
        let hidden: BTreeSet<&String> = shared.iter().flat_map(|(_, _, h)| h).collect();
        match !inseparable && distinct.is_some_and(|d| self.kept_apart(q, d, &hidden)) {
            true => outcome,
            false => Outcome::failed(msg!("cas.sliderNameTwice", name = name)),
        }
    }

    /// #195: hver del bruker bare én av gliderne (`$3/$3 + $4/$4`). Regnet med de skjulte gliderne
    /// hver for seg står ingen av dem igjen, og svaret er det samme. Bærer én `$n` eller ett navn
    /// begge (`f(x) + g(x)`), kan de ikke skilles.
    ///
    /// Motoren slår opp glidertallene for de skjulte navnene, så de regnes med egne frie navn her,
    /// alle navnene som kolliderer på én gang (review S38 F1). Inne i et `Bytt` er gliderne alt
    /// regnet ut med navnene (review S38 F2), så der kan de ikke skilles.
    fn kept_apart(&self, q: &Asked, distinct: &Distinct, hidden: &BTreeSet<&String>) -> bool {
        let free = |n: &str| format!("{n}_skilt");
        let apart = |e: &Expr| {
            rewrite(e, &|e| match e {
                Expr::Symbol(n) if hidden.contains(n) => Some(Expr::symbol(free(n))),
                _ => None,
            })
        };
        let over = self.with_values(q.definitions, &distinct.held, &|d| rewritten(d, &apart));
        let separated: BTreeSet<String> = hidden.iter().map(|h| free(h)).collect();
        self.cas
            .evaluate(CasMode::Exact, &apart(&distinct.expr), &over)
            .is_ok_and(|r| r.free_symbols().is_disjoint(&separated))
    }

    /// #181: raden leser en funksjon som gir en feil med glidertallene (`u(t)`, `Løs(u(x) = 4)`
    /// under `u(t) := f(1)/f(1) + t` ved a = 0). Det symbolske svaret har forkortet bort det som er
    /// udefinert; raden gir feilen, som med en global glider. Et tall regnes med tallene.
    fn failed_above(&self, q: &Asked, outcome: Outcome, work: &Work) -> Outcome {
        if self.failed_values.is_empty() || outcome.error.is_some() {
            return outcome;
        }
        let failed = names_in(q.full)
            .iter()
            .filter(|n| work.passed.as_ref().is_none_or(|(p, ..)| p != *n))
            // `Bytt(u(3); a = 2)` regnes med verdien eleven valgte (review S33 F2), men en `u`
            // utenfor byttet gir feilen (#190).
            .filter(|n| {
                self.valued.get(n.trim_end_matches('\'')).is_none_or(|(_, hidden)| {
                    outside_substitutes(q.full, hidden, q.definitions, &|_| None)
                        .is_none_or(|(e, _)| names_in(&e).contains(*n))
                })
            })
            .find_map(|n| self.failed_values.get(n.trim_end_matches('\'')));
        match failed {
            Some(error) => Outcome::failed(error.clone().into()),
            None => outcome,
        }
    }
}

/// #154: a kan ikke holdes atskilt fra glideren a. En funksjonsdefinisjon (`g(x) := f(x) + a`) står
/// når den viser glidertallene; gir tallene en feil (`a x/f(1)` ved a = 0), ville det symbolske
/// svaret slått a-ene sammen. Radene under som ikke kan regnes med tallene, gir feilen.
fn name_free(q: &Asked, kind: &Kind, scoped: bool, outcome: Outcome, work: &mut Work) -> Outcome {
    let Kind { function, ref mixed, separable, mixed_number, .. } = *kind;
    // #158, #159: en parameter eller en definisjon med glidernavnet er alt satt inn for glideren i
    // den symbolske definisjonen, så funksjonen kan ikke stå.
    let captured = carried::captured(q.full, mixed, q.definitions);
    work.row_carried.merged.extend(captured.cloned());
    let kept_apart = scoped
        && (mixed_number || (function && separable && work.values_shown && captured.is_none()));
    work.merged = function && kept_apart && !mixed.is_empty();
    match captured.or(mixed.first()) {
        Some(name) if !kept_apart && outcome.error.is_none() => {
            Outcome::failed(msg!("cas.sliderNameFree", name = name))
        }
        _ => outcome,
    }
}

/// Funksjonsdefinisjonen feilet med glidertallene, men gis videre med dem. `false` når raden ikke
/// er en funksjonsdefinisjon.
fn pass_with_values(full: &Expr, hidden: BTreeSet<String>, work: &mut Work) -> bool {
    let Expr::Assign { params: Some(params), pieces, .. } = full else { return false };
    work.valued_after = Some((Definition::pieces(Some(params.clone()), pieces.clone()), hidden));
    work.valued_failed = true;
    true
}

/// Definisjonen med hvert uttrykk skrevet om.
fn rewritten(d: &Definition, with: &dyn Fn(&Expr) -> Expr) -> Definition {
    let pieces =
        d.pieces.iter().map(|p| Piece::new(with(&p.value), p.condition.as_ref().map(with)));
    Definition::pieces(d.params.clone(), pieces.collect()).of_solutions(d.solutions)
}
