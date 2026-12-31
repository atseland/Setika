//! `GeoEnv`: konstruksjonen sett fra evaluatoren, med oppslag av funksjonskall, hukommelse og grenser.

use super::directed::{self, Related};
use super::hooks::hook;
use super::hooks::{Hook, Measurement};
use crate::construction::State;
use crate::distributions;
use crate::engines::engines;
use crate::{GeoValue, ObjectId, ObjectKind};
use setika_expr::{BindVar, Env, EvalError, Expr, eval_f64};
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

/// Dypeste kjede av brukerfunksjoner under evaluering.
const MAX_DEPTH: u32 = 64;
/// Flest funksjonskall i én utregning; en kjede av funksjoner kan ellers vokse eksponentielt.
const MAX_CALLS: u32 = 20_000;
/// Flest kallverdier ett miljø husker før hukommelsen tømmes.
const MAX_KNOWN: usize = 1 << 16;
/// Flest argumenter i et kall som huskes.
const MAX_KEY_ARGS: usize = 4;

#[cfg(test)]
thread_local! {
    /// Funksjonskroppene som er regnet ut på denne tråden. Tester måler arbeid med den i stedet
    /// for med klokka, som last på maskinen kan gjøre treg (#180).
    static EVALUATED: Cell<u64> = const { Cell::new(0) };
}

/// Funksjonen, antall argumenter og argumentene som bitmønstre (så `-0` og `0` er ulike).
type Key = (ObjectId, usize, [u64; MAX_KEY_ARGS]);

/// Konstruksjonen sett fra evaluatoren: tall, vinkler og linjestykkelengder som variabler,
/// brukerfunksjoner som kall og målefunksjoner (`x(A)`, `Area(poly1)`) på objekter.
///
/// Miljøet husker verdien av funksjonskall så lenge det lever, så `a_n(x) = a_{n-1}(x) +
/// a_{n-1}(x)` koster n kall og ikke 2^n. Det holder fordi tilstanden er lånt uforanderlig og
/// verdien av et kall bare avhenger av den og argumentene: kroppen regnes ut med parametrene
/// bundet rett over miljøet, og ingen innebygd funksjon er tilfeldig. Et skrevet objekt som
/// argument til en målefunksjon (`Avstand((0, 0), A)`) regnes ut i en kladd der symbolske svar og
/// geometriske steder har tidsgrenser, men det er ikke lov inne i funksjoner (se `walk`), og
/// 3D-argumentene (`Volum(Kube(A, B))`) regnes ut uten tidsgrense.
pub(crate) struct GeoEnv<'a> {
    state: &'a State,
    depth: Cell<u32>,
    calls: Cell<u32>,
    /// Nådde en utregning med dette miljøet taket for dybde eller kall? Nullstilles aldri.
    limited: Cell<bool>,
    /// Hvor mange ganger taket er nådd. Øker det under et kall, er verdien ukjent og huskes ikke.
    limit_hits: Cell<u64>,
    /// Verdiene av kall regnet ut uten å nå taket, med hvor mange nivåer av funksjonskall
    /// utregningen gikk ned. Treff teller ikke mot `MAX_CALLS`, siden de ikke koster en
    /// utregning; taket gjelder arbeidet som faktisk gjøres.
    pub(super) known: RefCell<HashMap<Key, (f64, u32)>>,
    /// Dypeste nivå utregningen som pågår har nådd, også gjennom treff i `known`.
    reach: Cell<u32>,
    /// Svar `NaN` på hvert funksjonskall etter at taket er nådd, i stedet for å regne på nytt.
    stop_at_limit: bool,
    /// Regn slik en celle eller en verditabell viser tallene, se [`Env::strict`].
    strict: bool,
}

/// En utregning nådde taket for dybde eller antall funksjonskall, så verdien er ukjent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitReached;

impl<'a> GeoEnv<'a> {
    pub(crate) fn new(state: &'a State) -> Self {
        GeoEnv {
            state,
            depth: Cell::new(0),
            calls: Cell::new(0),
            limited: Cell::new(false),
            limit_hits: Cell::new(0),
            known: RefCell::new(HashMap::new()),
            reach: Cell::new(0),
            stop_at_limit: false,
            strict: false,
        }
    }

    /// Som [`GeoEnv::new`], men når én utregning har nådd taket, svarer alle senere funksjonskall
    /// `NaN` med en gang. For sampling av ett objekt i mange punkter, der taket ellers ville
    /// blitt regnet ut på nytt i hvert punkt.
    pub(crate) fn stopping(state: &'a State) -> Self {
        GeoEnv { stop_at_limit: true, ..GeoEnv::new(state) }
    }

    /// Som [`GeoEnv::new`], for tall som vises i en celle eller en verditabell ([`Env::strict`]).
    pub(crate) fn strict(state: &'a State) -> Self {
        GeoEnv { strict: true, ..GeoEnv::new(state) }
    }

    /// Har en utregning med dette miljøet nådd taket for dybde eller kall?
    pub(crate) fn limit_reached(&self) -> bool {
        self.limited.get()
    }

    pub(crate) fn state(&self) -> &'a State {
        self.state
    }

    /// Verdien av et funksjonsobjekt. `None` hvis det ikke er en funksjon av så mange variabler.
    pub(crate) fn function(&self, id: ObjectId, args: &[f64]) -> Option<f64> {
        let object = self.state.objects.get(&id)?;
        let Some(Expr::Assign { params: Some(params), pieces, .. }) = object.effective_expr()
        else {
            return None;
        };
        if params.len() != args.len() {
            return None;
        }
        if !object.value.is_defined() {
            return Some(f64::NAN);
        }
        if self.depth.get() == 0 {
            self.calls.set(0);
        }
        if self.stop_at_limit && self.limited.get() {
            return Some(self.hit_limit());
        }
        let depth = self.depth.get();
        let key = self.key(id, pieces, args);
        if let Some(key) = &key
            && let Some((value, frames)) = self.known.borrow().get(key).copied()
            // Når kjeden under kallet ville nådd dybdetaket herfra, regnes kallet ut på nytt, så
            // taket slår til i samme underkall som uten hukommelse. For kalltaket kan hukommelsen
            // avgjøre om taket nås, siden treff ikke teller.
            && depth + frames <= MAX_DEPTH
        {
            self.reach.set(self.reach.get().max(depth + frames));
            return Some(value);
        }
        let hits = self.limit_hits.get();
        let outer = self.reach.replace(depth + 1);
        let result = self.evaluate(params, pieces, args);
        let reach = self.reach.get();
        self.reach.set(outer.max(reach));
        if let Some(key) = key
            && self.limit_hits.get() == hits
        {
            let mut known = self.known.borrow_mut();
            if known.len() >= MAX_KNOWN {
                known.clear();
            }
            known.insert(key, (result, reach - depth));
        }
        Some(result)
    }

    /// Taket for dybde eller kall er nådd: verdien er ukjent.
    fn hit_limit(&self) -> f64 {
        self.limited.set(true);
        self.limit_hits.set(self.limit_hits.get() + 1);
        f64::NAN
    }

    /// Nøkkelen et kall huskes under, eller `None` når det ikke huskes: kall rett fra et uttrykk
    /// (dybde 0) gjentas sjelden med samme argumenter, og funksjoner av mange variabler er sjeldne.
    /// Delte forskrifter med grenser huskes heller ikke: typesjekken går ikke gjennom grensene, så
    /// de kan måle et skrevet objekt som regnes ut med tidsgrense (`expression::check`).
    fn key(&self, id: ObjectId, pieces: &[setika_expr::Piece], args: &[f64]) -> Option<Key> {
        if self.depth.get() == 0
            || args.len() > MAX_KEY_ARGS
            || pieces.iter().any(|p| p.condition.is_some())
        {
            return None;
        }
        let mut bits = [0; MAX_KEY_ARGS];
        for (b, a) in bits.iter_mut().zip(args) {
            *b = a.to_bits();
        }
        Some((id, args.len(), bits))
    }

    /// Verdien av forskriften med argumentene bundet. Én delt forskrift regnes med biten der
    /// argumentet ligger; ligger det utenfor alle bitene, er funksjonen udefinert.
    fn evaluate(&self, params: &[String], pieces: &[setika_expr::Piece], args: &[f64]) -> f64 {
        let chosen = match (params, args) {
            ([param, ..], [x, ..]) => {
                setika_expr::pieces::index_at(pieces, param, *x, self).map(|i| &pieces[i])
            }
            _ => pieces.first(),
        };
        let Some(setika_expr::Piece { value, .. }) = chosen else {
            return f64::NAN;
        };
        // Taket sjekkes etter valget av bit, så kall i grensene teller før kroppen kjøres.
        if self.depth.get() >= MAX_DEPTH || self.calls.get() >= MAX_CALLS {
            return self.hit_limit();
        }
        self.depth.set(self.depth.get() + 1);
        self.calls.set(self.calls.get() + 1);
        #[cfg(test)]
        EVALUATED.with(|n| n.set(n.get() + 1));
        let result = eval_bound(value, params, args, self);
        self.depth.set(self.depth.get() - 1);
        result
    }
}

impl GeoEnv<'_> {
    /// Figurene i argumentene til en måling, når den kan brukes på dem.
    fn measured(&self, hook: Hook, args: &[Expr]) -> Option<Vec<(ObjectKind, Cow<'_, GeoValue>)>> {
        let objects = args
            .iter()
            .map(|a| match a {
                Expr::Symbol(s) => {
                    self.state.by_name(s).ok().map(|o| (o.kind, Cow::Borrowed(&o.value)))
                }
                // Samme fordeling som i typesjekken.
                other => match other {
                    Expr::Call { name, args } if crate::space::claims(self.state, name, args) => {
                        crate::space::nested_value(self.state, other)
                    }
                    _ => crate::inline::argument_value(self.state, other),
                }
                .map(|(kind, value)| (kind, Cow::Owned(value))),
            })
            .collect::<Option<Vec<_>>>()?;
        let kinds: Vec<ObjectKind> =
            objects.iter().map(|(k, v)| crate::space::kind_of(*k, v)).collect();
        hook.accepts(&kinds).then_some(objects)
    }

    /// `ErParallell(…)` og `ErVinkelrett(…)` av figurene i argumentene.
    pub(super) fn related(&self, hook: Hook, args: &[Expr]) -> Option<Related> {
        let objects = self.measured(hook, args)?;
        let values: Vec<&GeoValue> = objects.iter().map(|(_, v)| &**v).collect();
        directed::decide(self.state, hook, args, &values)
    }
}

impl Env for GeoEnv<'_> {
    fn var(&self, name: &str) -> Option<f64> {
        let Ok(object) = self.state.by_name(name) else {
            let flag = distributions::flag_value(name);
            return flag.or_else(|| crate::sheet::cell_value(self.state, name));
        };
        let value = object.kind.is_numeric().then(|| object.value.as_number().unwrap_or(f64::NAN));
        // Vinkelobjekter lagres i radianer; i gradmodus er tallverdien i grader.
        match object.kind {
            ObjectKind::Angle if self.state.degrees => value.map(f64::to_degrees),
            _ => value,
        }
    }

    fn call(&self, name: &str, args: &[f64]) -> Option<f64> {
        let Ok(object) = self.state.by_name(name) else { return distributions::call(name, args) };
        self.function(object.id, args)
    }

    fn call_expr(&self, name: &str, args: &[Expr]) -> Option<Result<f64, EvalError>> {
        if let Some(value) = engines().find_map(|engine| engine.call_value(self, name, args)) {
            return Some(value);
        }
        let hook = hook(name)?;
        let objects = self.measured(hook, args)?;
        let values: Vec<&GeoValue> = objects.iter().map(|(_, v)| &**v).collect();
        let value = match hook {
            Hook::IsParallel | Hook::IsPerpendicular => {
                match directed::decide(self.state, hook, args, &values) {
                    Some(Related::Yes) => 1.0,
                    Some(Related::No) => 0.0,
                    Some(Related::Unknown) | None => f64::NAN,
                }
            }
            _ => hook.apply(&values).unwrap_or(f64::NAN),
        };
        let value =
            if hook == Hook::Angle && self.state.degrees { value.to_degrees() } else { value };
        Some(Ok(value))
    }

    fn degrees(&self) -> bool {
        self.state.degrees
    }

    fn strict(&self) -> bool {
        self.strict
    }

    fn precise(&self, expr: &Expr) -> Option<f64> {
        let written = match self.state.degrees {
            true => crate::angles::radian_form(expr),
            false => expr.clone(),
        };
        let lookup = crate::symbolic::StateLookup(self.state);
        setika_cas::precise_value(&crate::symbolic::expand(&written, &lookup).ok()?)
    }
}

fn eval_bound(body: &Expr, params: &[String], args: &[f64], env: &dyn Env) -> f64 {
    match (params.split_first(), args.split_first()) {
        (Some((name, params)), Some((value, args))) => {
            eval_bound(body, params, args, &BindVar { name, value: *value, parent: env })
        }
        _ => eval_f64(body, env).unwrap_or(f64::NAN),
    }
}

#[cfg(test)]
mod tests {
    use super::{EVALUATED, MAX_CALLS};
    use crate::Construction;
    use setika_num::Viewport;

    /// Når én prøve av grafen når kalltaket, stopper samplingen: resten av prøvene regnes ikke ut
    /// på nytt til taket. Testen teller kall, så last på maskinen kan ikke få den til å feile (#180).
    #[test]
    fn drawing_over_the_call_limit_stops_at_the_first_sample() {
        let mut c = Construction::new();
        // Hvert kall har egne argumenter, så `a_16` trenger 2^17 - 1 kall per verdi.
        let mut top = None;
        for i in 0..=16 {
            let text = match i {
                0 => "a_0(x) = x".to_owned(),
                _ => format!("a_{i}(x) = a_{p}(x) + a_{p}(x + {})", 0.5f64.powi(i), p = i - 1),
            };
            top = c.input(c.parse(&text).unwrap()).unwrap().first().copied();
        }
        let view = Viewport {
            xmin: -10.0,
            xmax: 10.0,
            ymin: -10.0,
            ymax: 10.0,
            px_width: 800.0,
            px_height: 600.0,
        };
        let before = EVALUATED.with(std::cell::Cell::get);
        assert!(c.curves(top.unwrap(), &view).is_empty());
        let work = EVALUATED.with(std::cell::Cell::get) - before;
        assert!(work <= u64::from(2 * MAX_CALLS), "{work} kall");
    }
}
