//! Hvilke medlemmer av en periodisk familie `x(k)` som finnes og oppfyller vilkårene.
//!
//! Et utvalg av `k` viser mønsteret (alle, `k ≥ 0`, `k ≠ 3`), men sier ikke at det gjelder videre
//! utover: `x − 7π ≠ 0` brytes først ved `k = 70` i `k·π/10`. Mønsteret brukes derfor bare når
//! vilkårene er prøvd utenfor utvalget også ([`unchanged_beyond`]). Ellers er svaret `None`, og
//! kalleren gir en feil eller regner ut medlemmene i et intervall ett for ett.

use super::*;
use crate::analysis::periodic::{angular_speeds, linear_in};

/// Hvor langt til hver side parameteren prøves for å finne mønsteret.
pub(super) const SAMPLED: i64 = 60;

/// Hvilke heltall `k` en periodisk familie gjelder for: `k ≥ low`, `k ≤ high` og unntatt `except`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct KLimits {
    pub low: Option<i64>,
    pub high: Option<i64>,
    pub except: Vec<i64>,
}

impl KLimits {
    /// Grensene som betingelser på parameteren `k`.
    pub(crate) fn constraints(&self, k: &Node) -> Vec<Constraint> {
        let mut out = Vec::new();
        if let Some(l) = self.low {
            out.push(Constraint::NonNegative(node::sub(k.clone(), node::n(l))));
        }
        if let Some(h) = self.high {
            out.push(Constraint::NonNegative(node::sub(node::n(h), k.clone())));
        }
        for e in &self.except {
            out.push(Constraint::NonZero(node::sub(k.clone(), node::n(*e))));
        }
        out
    }
}

/// Så mange enkeltmedlemmer kan mangle i en familie og skrives som `k ≠ …`.
const MAX_EXCEPTIONS: usize = 3;

/// Mønsteret i `verdicts` (sammenhengende `k`, prøvd rundt `center`): alle, en halvlinje eller et
/// intervall, med noen få unntak. En kant må ligge et stykke fra enden av det prøvde.
fn limits_of(verdicts: &[(i64, bool)], center: i64) -> Option<KLimits> {
    let (from, to) = (verdicts.first()?.0, verdicts.last()?.0);
    let first = verdicts.iter().find(|(_, ok)| *ok)?.0;
    let last = verdicts.iter().rfind(|(_, ok)| *ok)?.0;
    let limits = KLimits {
        low: (first > from).then_some(first),
        high: (last < to).then_some(last),
        except: verdicts
            .iter()
            .filter(|(k, ok)| !ok && (first..=last).contains(k))
            .map(|(k, _)| *k)
            .collect(),
    };
    let near = |k: &i64| (k - center).abs() <= SAMPLED - 10;
    let found = limits.low.iter().chain(&limits.high).chain(&limits.except).all(near);
    (found && limits.except.len() <= MAX_EXCEPTIONS).then_some(limits)
}

/// Grensene på heltallsparameteren til `root` slik at medlemmene finnes ([`Root::exists`]) og
/// oppfyller `test`: en nedre eller øvre grense (`x ≥ 0` gir `k ≥ 0`), og noen få unntak
/// (`m ≠ 0` gir `k ≠ 0`). Vilkårene `root` har fra før, er med i svaret, så det erstatter dem.
/// Medlemmene prøves rundt `center`; `x(k)` er lineær i `k`, så en grense gir en halvlinje.
/// `None` når mønsteret er noe annet (periodiske betingelser, ingen medlemmer, grensen langt unna),
/// eller ikke er vist å gjelde utenfor utvalget ([`unchanged_beyond`]).
pub(crate) fn family_limits(root: &Root, test: &Test<'_>, center: i64) -> Option<KLimits> {
    let own: Vec<(i64, bool)> = (-SAMPLED..=SAMPLED).map(|k| (k, root.exists(k))).collect();
    let own = limits_of(&own, 0)?;
    // Der familien ikke har medlemmer rundt `center`, avgjør de nærmeste som finnes.
    let center = own.low.map_or(center, |k| center.max(k));
    let center = own.high.map_or(center, |k| center.min(k));
    let (lo, hi) = (center - SAMPLED, center + SAMPLED);
    let from = own.low.map_or(lo, |k| k.max(lo));
    let to = own.high.map_or(hi, |k| k.min(hi));
    let verdicts: Vec<(i64, bool)> = (from..=to)
        .filter(|k| !own.except.contains(k))
        .map(|k| (k, root.member(k)))
        .filter(|(_, member)| within_range(&member.value))
        .map(|(k, member)| Some((k, test.verdict(&member)?)))
        .collect::<Option<_>>()?;
    let outer = limits_of(&verdicts, center)?;
    let open = (own.low.is_none().then_some(from), own.high.is_none().then_some(to));
    if !unchanged_beyond(root, test, open) {
        return None;
    }
    let (low, high) = (outer.low.or(own.low), outer.high.or(own.high));
    let mut except = outer.except;
    except.extend(
        own.except.iter().filter(|k| low.is_none_or(|l| **k > l) && high.is_none_or(|h| **k < h)),
    );
    except.sort_unstable();
    Some(KLimits { low, high, except })
}

/// Kan verdien prøves med flyttall? `e^(720)` og `e^(-800)` er for store og for små.
fn within_range(value: &Node) -> bool {
    numeric::raw_value(value)
        .is_none_or(|v| v.is_finite() && (v != 0.0 || simplify::is_zero(value)))
}

/// Hvert heltall så langt utenfor utvalget prøves med flyttall. Lenger ute prøves spredte verdier.
const SCANNED: i64 = 2_000;

/// Spredte faktorer utover fra et sted, for det som ikke gjentar seg.
const FAR_OUT: [f64; 5] = [1.0, 10.0, 1e3, 1e6, 1e9];

/// Gir vilkårene i `test` det samme svaret for alle `k` utenfor `(low, high)` som i enden av
/// utvalget? En ende som er `None`, er det ikke noe utenfor.
pub(super) fn unchanged_beyond(
    root: &Root,
    test: &Test<'_>,
    ends: (Option<i64>, Option<i64>),
) -> bool {
    let Some(param) = root.param.as_deref() else { return true };
    let mut conditions: Vec<Constraint> =
        test.conditions.iter().map(|c| c.subs(test.var, &root.value)).collect();
    // `1/(π·(k − 100))` finnes ikke for `k = 100`.
    if constraint::domain(&root.value, &mut conditions).is_err() {
        return false;
    }
    conditions.iter().all(|c| steady(c, param, ends))
        && (!root.check || check_repeats(root, test, param, ends))
}

/// Prøven i likningen (`root.check`) må gi det samme utenfor utvalget. Gjentar den seg, er det nok å
/// prøve resten av perioden; ellers prøves noen spredte medlemmer.
fn check_repeats(
    root: &Root,
    test: &Test<'_>,
    param: &str,
    (low, high): (Option<i64>, Option<i64>),
) -> bool {
    const MOST: i64 = 500;
    let further: Vec<i64> = match repeats_after(&test.f.subs(test.var, &root.value), param) {
        Some(period) if period <= SAMPLED => return true,
        Some(period) if period <= MOST => (1..=period).collect(),
        Some(_) => return false,
        None => vec![1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 377],
    };
    let same = |from: i64, out: i64| {
        let edge = test.verdict(&root.member(from));
        edge.is_some() && further.iter().all(|j| test.verdict(&root.member(from + out * j)) == edge)
    };
    low.is_none_or(|k| same(k, -1)) && high.is_none_or(|k| same(k, 1))
}

/// Hvor mange `k` det går før `g(k)` gjentar seg: `cos(k·π/122)` etter 244. `None` når `param` også
/// står utenfor en vinkel, eller vinkelen ikke er en rasjonal del av en omdreining.
fn repeats_after(g: &Node, param: &str) -> Option<i64> {
    let mut speeds = Vec::new();
    if !angular_speeds(g, param, &mut speeds) {
        return None;
    }
    let turn = node::mul(vec![node::n(2), Node::Const(Cn::Pi)]);
    speeds.iter().try_fold(1i64, |period, speed| {
        let Node::Num(turns) = simplify(&node::div(speed.clone(), turn.clone())).ok()? else {
            return None;
        };
        Some(period.lcm(&turns.denom().to_i64()?)).filter(|p| *p <= i64::from(u32::MAX))
    })
}

/// Er vilkåret `c` i `param` det samme for alle heltall utenfor `ends` som i enden?
fn steady(c: &Constraint, param: &str, (low, high): (Option<i64>, Option<i64>)) -> bool {
    let g = c.argument();
    if !g.depends_on(param) || c.proven(&Assumptions::default()) {
        return true;
    }
    if let Constraint::NonZero(g) = c {
        let nonzero = |f: &Node| steady(&Constraint::NonZero(f.clone()), param, (low, high));
        match g {
            Node::Mul(factors) => return factors.iter().all(nonzero),
            Node::Pow(base, e) if !e.depends_on(param) => return nonzero(base),
            _ => {}
        }
    }
    let period = repeats_after(g, param);
    if period.is_some_and(|p| p <= SAMPLED) {
        return true;
    }
    if period.is_some_and(|p| p > SCANNED) {
        return false;
    }
    // Andre bokstaver i vilkåret: svaret gjelder uansett verdiene deres (bortsett fra enkeltverdier).
    if g.symbols().iter().any(|s| s != param) {
        return true;
    }
    let Ok(fun) = Fun::new(g, param) else { return false };
    let holds = |v: f64, zero: bool| match c {
        Constraint::NonZero(_) => !v.is_nan() && !zero,
        Constraint::Positive(_) => v > 0.0 && !zero,
        Constraint::NonNegative(_) => v > 0.0 || zero,
    };
    let swings = numeric::has_trig(g, param);
    let side = |from: i64, out: i64| {
        let at: Vec<f64> = (-1..=SCANNED + 1).map(|j| fun.at((from + out * j) as f64)).collect();
        let mut near = at.windows(3).map(|w| {
            // Null målt mot naboene: `k·π − 70·π` er ikke nøyaktig null i flyttall.
            let beside = w[0].abs().max(w[2].abs());
            holds(w[1], beside.is_finite() && w[1].abs() <= 1e-9 * beside)
        });
        let Some(edge) = near.next() else { return false };
        let far = |scale: f64| {
            let v = fun.at((from + out * SCANNED) as f64 * scale);
            // Et fortegnsskifte lenger ute kan være en løsning på vilkåret, også for `≠ 0`.
            let crossed = matches!(c, Constraint::NonZero(_)) && v * at[at.len() - 1] < 0.0;
            holds(v, false) == edge && !crossed
        };
        near.all(|ok| ok == edge)
            && (period.is_some()
                || (swings && matches!(c, Constraint::NonZero(_)))
                || FAR_OUT.into_iter().all(far))
    };
    low.is_none_or(|k| side(k, -1)) && high.is_none_or(|k| side(k, 1))
}

/// Blir alle medlemmene lenger ute enn `from` på den samme siden av `edge` som medlem `from`? Eller
/// finnes det ingen der, fordi vilkårene på `k` stopper familien?
pub(crate) fn stays_beside(root: &Root, from: i64, edge: f64) -> bool {
    let Some(param) = root.param.as_deref() else { return true };
    let stopped = root.conditions.iter().any(|c| {
        let ends = !matches!(c, Constraint::NonZero(_)) && c.argument().depends_on(param);
        ends && [1, 1_000_000].iter().all(|m| !c.holds(param, &Root::exact(node::n(from * m))))
    });
    if stopped {
        return true;
    }
    let Ok(x) = Fun::new(&root.value, param) else { return false };
    let at = FAR_OUT.map(|scale| x.at(from as f64 * scale));
    // `ln(πk)` har ingen verdier for `k ≤ 0`.
    if at.iter().all(|v| v.is_nan()) {
        return true;
    }
    if !monotone_beyond(&root.value, param, from) {
        return false;
    }
    // `e^(πk)` går mot 0 uten å nå den: verdiene blir for små for flyttall, ikke lik kanten.
    let vanished = |v: f64| edge == 0.0 && v == 0.0;
    let above = at.iter().find(|v| !vanished(**v)).is_none_or(|v| *v > edge);
    let beside = at.iter().all(|v| vanished(*v) || if above { *v > edge } else { *v < edge });
    // Verdier som nærmer seg `edge` uten en grenseverdi (`ln(πk)`), når den kanskje lenger ute.
    let away = if above { at[4] >= at[0] } else { at[4] <= at[0] };
    beside && (away || (at[4] - at[3]).abs() <= 1e-6 * (1.0 + at[4].abs()))
}

/// Er `n` monoton i `param` for alle verdier lenger ute enn `from`? Bygd opp av funksjoner som er
/// monotone så lenge argumentet ikke skifter fortegn (`1/u`, `u²`, `ln(u)`), så en pol eller et
/// vendepunkt lenger ute blir funnet.
fn monotone_beyond(n: &Node, param: &str, from: i64) -> bool {
    let keeps_sign = |u: &Node| {
        let Ok(u) = Fun::new(u, param) else { return false };
        let at = FAR_OUT.map(|scale| u.at(from as f64 * scale));
        at.iter().all(|v| *v > 0.0) || at.iter().all(|v| *v < 0.0)
    };
    match n {
        _ if !n.depends_on(param) => true,
        Node::Sym(_) => true,
        Node::Add(parts) | Node::Mul(parts) => {
            let mut dependent = parts.iter().filter(|p| p.depends_on(param));
            match (dependent.next(), dependent.next()) {
                (Some(only), None) => monotone_beyond(only, param, from),
                // `π²k² − 2πk + 1`: monoton der den deriverte ikke skifter fortegn.
                _ => calculus::differentiate(n, param)
                    .and_then(|d| simplify(&d))
                    .is_ok_and(|d| linear_in(&d, param).is_some() && keeps_sign(&d)),
            }
        }
        Node::Pow(base, e) if !e.depends_on(param) => {
            monotone_beyond(base, param, from) && keeps_sign(base)
        }
        Node::Pow(base, e) => !base.depends_on(param) && monotone_beyond(e, param, from),
        Node::Func(name, args) if name == "ln" && args.len() == 1 => {
            monotone_beyond(&args[0], param, from) && keeps_sign(&args[0])
        }
        _ => false,
    }
}
