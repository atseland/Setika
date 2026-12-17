//! Median, kvartiler og telling i det formlene har samlet: noen sorterte strekk og resten.

use crate::aggregate::{Collected, Ordered};

/// Likhet i regnearket, med litt slingringsmonn for avrunding.
#[expect(clippy::float_cmp, reason = "nøyaktig likhet først, så toleranse")]
pub(crate) fn approx(a: f64, b: f64) -> bool {
    // Uendelig er bare lik seg selv; ellers ville alle tall vært «like nok» med uendelig.
    if a == b {
        return true;
    }
    if !a.is_finite() || !b.is_finite() {
        return false;
    }
    // Toleransen holdes under 1 for alle tall: to ulike heltall er aldri like. Over 2^53 ligger
    // flyttallene minst 2 fra hverandre, så der er bare like tall like. En toleranse som hoppet
    // ved 2^53 gjorde 2^53 − 1 «likt» 2^53 + 2 (E24). Den samme grensen for alle tall holder
    // «like nok» sammenhengende i en sortert liste, som `count_sorted` forutsetter.
    let size = a.abs().max(b.abs());
    (a - b).abs() <= (1e-12 * size).min(0.49)
}

/// En sammenlikning med et tall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Comparison {
    Equal,
    Unequal,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
}

impl Comparison {
    pub(crate) fn holds(self, v: f64, wanted: f64) -> bool {
        match self {
            Comparison::Equal => approx(v, wanted),
            Comparison::Unequal => !approx(v, wanted),
            // Samme likhetsregel overalt: en verdi som er «lik», er verken mindre eller større.
            Comparison::Less => v < wanted && !approx(v, wanted),
            Comparison::LessOrEqual => v < wanted || approx(v, wanted),
            Comparison::Greater => v > wanted && !approx(v, wanted),
            Comparison::GreaterOrEqual => v > wanted || approx(v, wanted),
        }
    }

    /// `v ∘ w` skrevet `w ∘' v`.
    pub(crate) fn mirrored(self) -> Comparison {
        match self {
            Comparison::Less => Comparison::Greater,
            Comparison::LessOrEqual => Comparison::GreaterOrEqual,
            Comparison::Greater => Comparison::Less,
            Comparison::GreaterOrEqual => Comparison::LessOrEqual,
            same => same,
        }
    }

    /// Antall tall i den sorterte lista som oppfyller sammenlikningen med det endelige tallet
    /// `wanted`. Tallene som er like nok, står samlet.
    fn count_sorted(self, sorted: &[f64], wanted: f64) -> usize {
        let before = |test: &dyn Fn(f64) -> bool| sorted.partition_point(|&v| test(v));
        // Mindre enn, og mindre enn eller lik, med samme likhetsregel som `holds`.
        let less = |v: f64| v < wanted && !approx(v, wanted);
        let at_most = |v: f64| v < wanted || approx(v, wanted);
        match self {
            Comparison::Equal => before(&at_most) - before(&less),
            Comparison::Unequal => sorted.len() - (before(&at_most) - before(&less)),
            Comparison::Less => before(&less),
            Comparison::LessOrEqual => before(&at_most),
            Comparison::Greater => sorted.len() - before(&at_most),
            Comparison::GreaterOrEqual => sorted.len() - before(&less),
        }
    }
}

impl Collected<Ordered> {
    pub(crate) fn number_count(&self) -> usize {
        self.stretches.iter().map(|s| s.data.numbers.len()).sum::<usize>()
            + self.loose.numbers.len()
    }

    pub(crate) fn text_count(&self) -> usize {
        self.stretches.iter().map(|s| s.data.texts.len()).sum::<usize>() + self.loose.texts.len()
    }

    /// Antall tall som oppfyller `comparison` med `wanted`.
    pub(crate) fn count_numbers(&self, comparison: Comparison, wanted: f64) -> usize {
        let one_by_one =
            |numbers: &[f64]| numbers.iter().filter(|&&v| comparison.holds(v, wanted)).count();
        let stretches = self.stretches.iter().map(|s| {
            // Uendelig og udefinert ordner seg ikke som endelige tall.
            if wanted.is_finite() {
                comparison.count_sorted(&s.data.numbers, wanted)
            } else {
                one_by_one(&s.data.numbers)
            }
        });
        stretches.sum::<usize>() + one_by_one(&self.loose.numbers)
    }

    /// Antall tekster lik `wanted`, som har små bokstaver.
    pub(crate) fn count_text(&self, wanted: &str) -> usize {
        let stretches = self.stretches.iter().map(|s| {
            let texts = &s.data.texts;
            texts.partition_point(|t| &**t <= wanted) - texts.partition_point(|t| &**t < wanted)
        });
        stretches.sum::<usize>() + self.loose.texts.iter().filter(|t| &***t == wanted).count()
    }

    /// Tallene som sorterte lister, til [`Sorted`].
    pub(crate) fn sorted(&mut self) -> Sorted<'_> {
        self.loose.numbers.sort_by(f64::total_cmp);
        let mut parts: Vec<&[f64]> = self.stretches.iter().map(|s| &*s.data.numbers).collect();
        parts.push(&self.loose.numbers);
        parts.retain(|p| !p.is_empty());
        Sorted { count: parts.iter().map(|p| p.len()).sum(), parts }
    }
}

/// Tall fordelt på sorterte lister, lest som én sortert rekke.
pub(crate) struct Sorted<'a> {
    parts: Vec<&'a [f64]>,
    pub count: usize,
}

impl Sorted<'_> {
    /// Tallet på plass `k` (fra 0, og mindre enn `count`) i den sorterte rekken.
    #[expect(clippy::expect_used, reason = "k < count gir minst én ikke-tom liste")]
    fn at(&self, mut k: usize) -> f64 {
        if let [only] = self.parts[..] {
            return only[k];
        }
        // I hver liste: strekket tallet fortsatt kan stå i.
        let mut windows: Vec<&[f64]> = self.parts.clone();
        loop {
            let widest = windows.iter().copied().max_by_key(|w| w.len()).expect("minst én liste");
            let pivot = widest[widest.len() / 2];
            let bounds: Vec<(usize, usize)> = windows
                .iter()
                .map(|w| {
                    let below = w.partition_point(|v| v.total_cmp(&pivot).is_lt());
                    let through =
                        below + w[below..].partition_point(|v| v.total_cmp(&pivot).is_le());
                    (below, through)
                })
                .collect();
            let below: usize = bounds.iter().map(|b| b.0).sum();
            let through: usize = bounds.iter().map(|b| b.1).sum();
            if k < below {
                windows.iter_mut().zip(&bounds).for_each(|(w, b)| *w = &w[..b.0]);
            } else if k >= through {
                k -= through;
                windows.iter_mut().zip(&bounds).for_each(|(w, b)| *w = &w[b.1..]);
            } else {
                return pivot;
            }
        }
    }

    /// Medianen; rekken må ha minst ett tall.
    pub(crate) fn median(&self) -> f64 {
        setika_num::median_by(0, self.count, &|k| self.at(k))
    }

    /// Verdiene som forekommer flest ganger, i stigende rekkefølge. Tom når alle de ulike verdiene
    /// forekommer like ofte (og det er mer enn én), som `Typetall` i CAS. «Like nok» etter
    /// [`approx`] er samme verdi; gruppen får den første verdien.
    pub(crate) fn modes(&self) -> Vec<f64> {
        let mut all: Vec<f64> = self.parts.concat();
        all.sort_by(f64::total_cmp);
        let mut groups: Vec<(f64, usize)> = Vec::new();
        for v in all {
            match groups.last_mut() {
                Some((first, count)) if approx(*first, v) => *count += 1,
                _ => groups.push((v, 1)),
            }
        }
        let most = groups.iter().map(|g| g.1).max().unwrap_or(0);
        if groups.len() > 1 && groups.iter().all(|g| g.1 == most) {
            return Vec::new();
        }
        groups.into_iter().filter(|g| g.1 == most).map(|g| g.0).collect()
    }

    /// Første og tredje kvartil, som [`setika_num::quartiles`]: medianene i nedre og øvre
    /// halvdel. Rekken må ha minst ett tall.
    pub(crate) fn quartiles(&self) -> (f64, f64) {
        setika_num::quartiles_by(self.count, &|k| self.at(k))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tallene som er «like nok» som et tall, må stå samlet for at de skal kunne telles i en
    /// sortert liste.
    #[test]
    fn counting_in_a_sorted_list_agrees_with_one_by_one() {
        use Comparison::*;
        for wanted in [0.0, -0.0, 1.0, -3.0, 0.3, 1e-310, 5e-324, 1e15, 1e300, f64::MAX] {
            let mut sorted = vec![wanted, -wanted, 0.0, -0.0, wanted / 2.0, 1.0, -1.0];
            for scale in [1.0 - 1e-12, 1.0, 1.0 + 1e-12, 1.0 - 2e-12, 1.0 + 2e-12] {
                let mut v = wanted * scale;
                for _ in 0..40 {
                    v = v.next_down();
                }
                for _ in 0..80 {
                    sorted.push(v);
                    v = v.next_up();
                }
            }
            sorted.retain(|v| v.is_finite());
            sorted.sort_by(f64::total_cmp);
            for comparison in [Equal, Unequal, Less, LessOrEqual, Greater, GreaterOrEqual] {
                let slow = sorted.iter().filter(|&&v| comparison.holds(v, wanted)).count();
                assert_eq!(
                    comparison.count_sorted(&sorted, wanted),
                    slow,
                    "{comparison:?} {wanted}"
                );
            }
        }
    }

    /// E24: rundt 2⁵³ hoppet toleransen fra under 1 til rundt 9, så et heltall under 2⁵³ var «likt»
    /// et annet heltall over, og sortert telling kunne avvike fra telling én for én.
    #[test]
    fn counting_around_two_to_the_53_agrees_and_keeps_integers_apart() {
        use Comparison::*;
        const P: f64 = 9_007_199_254_740_992.0;
        assert!(!approx(P - 1.0, P + 2.0));
        assert!(!approx(P - 4.0, P));
        let mut sorted: Vec<f64> = (-40..=40).map(|k| P + 2.0 * f64::from(k)).collect();
        sorted.extend((1..=40).map(|k| P - f64::from(k)));
        sorted.sort_by(f64::total_cmp);
        sorted.dedup();
        for wanted in sorted.clone() {
            for comparison in [Equal, Unequal, Less, LessOrEqual, Greater, GreaterOrEqual] {
                let slow = sorted.iter().filter(|&&v| comparison.holds(v, wanted)).count();
                assert_eq!(
                    comparison.count_sorted(&sorted, wanted),
                    slow,
                    "{comparison:?} {wanted}"
                );
            }
        }
    }

    #[test]
    fn selection_across_lists_agrees_with_one_sorted_list() {
        for lists in 1..9 {
            let parts: Vec<Vec<f64>> = (0..lists)
                .map(|i| {
                    let mut part: Vec<f64> = (0..(i * 7 + 1) % 23)
                        .map(|k| f64::from((k * 13 + i * 5) % 11) - 4.0)
                        .collect();
                    part.sort_by(f64::total_cmp);
                    part
                })
                .collect();
            let mut all: Vec<f64> = parts.concat();
            all.sort_by(f64::total_cmp);
            let sorted = Sorted {
                count: all.len(),
                parts: parts.iter().map(Vec::as_slice).filter(|p| !p.is_empty()).collect(),
            };
            for (k, wanted) in all.iter().enumerate() {
                assert_eq!(sorted.at(k), *wanted, "{lists} lister, plass {k}");
            }
            assert_eq!(Some(sorted.median()), setika_num::median(&all));
            let q = setika_num::quartiles(&all).unwrap();
            assert_eq!(sorted.quartiles(), (q.q1, q.q3));
        }
    }
}
