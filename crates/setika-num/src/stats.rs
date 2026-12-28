//! Beskrivende statistikk.
//!
//! Alle funksjonene gir `None` for et tomt datasett eller når et tall ikke er endelig.

use serde::{Deserialize, Serialize};
use setika_expr::commands::ListOp;

fn valid(data: &[f64]) -> bool {
    !data.is_empty() && data.iter().all(|x| x.is_finite())
}

fn sorted(data: &[f64]) -> Option<Vec<f64>> {
    valid(data).then(|| {
        let mut v = data.to_vec();
        v.sort_by(f64::total_cmp);
        v
    })
}

/// En sum som bygges ledd for ledd (Neumaier-kompensert). Den gir det samme svaret som [`sum`]
/// av de samme leddene i samme rekkefølge, så en sum kan utvides uten å begynne forfra.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RunningSum {
    total: f64,
    lost: f64,
}

impl RunningSum {
    pub fn add(&mut self, x: f64) {
        let next = self.total + x;
        self.lost += if self.total.abs() >= x.abs() {
            (self.total - next) + x
        } else {
            (x - next) + self.total
        };
        self.total = next;
    }

    /// Summen av leddene så langt.
    pub fn value(self) -> f64 {
        if self.total.is_finite() { self.total + self.lost } else { self.total }
    }
}

/// Like tall i lister og typetall, med toleranse for avrundingsstøy. To hele tall som `f64` har
/// eksakt (opp til 2^53), er like bare når de er det samme tallet: `1000000000000` og
/// `1000000000001` er to verdier (E62). Felles for `Typetall` og `Unik` i CAS og regnearket.
#[expect(clippy::float_cmp, reason = "nøyaktig likhet først, så toleranse")]
pub fn same_value(a: f64, b: f64) -> bool {
    const EXACT: f64 = 9_007_199_254_740_992.0;
    let whole = |v: f64| v.fract() == 0.0 && v.abs() <= EXACT;
    a == b || (!(whole(a) && whole(b)) && (a - b).abs() <= 1e-12 * a.abs().max(b.abs()))
}

/// Typetallene i `values`: for hver verdi som forekommer flest ganger, indeksen til første ledd med
/// verdien, i stigende rekkefølge etter verdi. Leddene grupperes i rekkefølgen de står, hvert mot
/// den første verdien i en gruppe ([`same_value`]). Har flere like mange forekomster, er alle
/// typetall. Forekommer alle de ulike verdiene like ofte (og det er mer enn én), er det ingen
/// typetall, og svaret er tomt; én verdi alene er sitt eget typetall. En tom liste har ingen.
/// `Typetall` i CAS og regnearket bruker begge denne (E62 (1)).
pub fn mode_groups(values: &[f64]) -> Vec<usize> {
    let mut groups: Vec<(f64, usize, usize)> = Vec::new();
    for (i, &v) in values.iter().enumerate() {
        match groups.iter_mut().find(|(w, ..)| same_value(*w, v)) {
            Some(group) => group.1 += 1,
            None => groups.push((v, 1, i)),
        }
    }
    let most = groups.iter().map(|g| g.1).max().unwrap_or(0);
    if groups.len() > 1 && groups.iter().all(|g| g.1 == most) {
        return Vec::new();
    }
    groups.retain(|g| g.1 == most);
    groups.sort_by(|a, b| a.0.total_cmp(&b.0));
    groups.into_iter().map(|g| g.2).collect()
}

/// Summen (Neumaier-kompensert). Tomt datasett gir 0.
pub fn sum(data: &[f64]) -> f64 {
    let mut running = RunningSum::default();
    data.iter().for_each(|&x| running.add(x));
    running.value()
}

/// Aritmetisk gjennomsnitt.
pub fn mean(data: &[f64]) -> Option<f64> {
    valid(data).then(|| sum(data) / data.len() as f64)
}

/// Plassene medianen av `count` (minst 1) tall fra plass `from` i en sortert rekke står på: den
/// midterste, og ved partall antall også den over. Alle medianer og kvartiler leser plassene her,
/// også de eksakte i `setika-cas` og regnearkets.
pub fn median_places(from: usize, count: usize) -> (usize, Option<usize>) {
    let half = from + count / 2;
    if count % 2 == 1 { (half, None) } else { (half - 1, Some(half)) }
}

/// Nedre og øvre halvdel kvartilene tas av, som `(fra, antall)` i en sortert rekke med `n` tall
/// (minst 2): ved odde antall holdes medianen utenfor begge. Med ett tall er alle like, og det
/// håndteres av den som kaller.
pub fn quartile_halves(n: usize) -> ((usize, usize), (usize, usize)) {
    ((0, n / 2), (n - n / 2, n / 2))
}

/// Medianen av de `count` tallene fra plass `from` i en rekke sortert slik `at` gir den.
pub fn median_by(from: usize, count: usize, at: &dyn Fn(usize) -> f64) -> f64 {
    match median_places(from, count) {
        (k, None) => at(k),
        (k, Some(l)) => 0.5 * at(k) + 0.5 * at(l),
    }
}

/// Første og tredje kvartil av `n` (minst 1) sorterte tall gitt ved `at`; skolemetoden til
/// [`quartiles`].
pub fn quartiles_by(n: usize, at: &dyn Fn(usize) -> f64) -> (f64, f64) {
    if n == 1 {
        let m = at(0);
        return (m, m);
    }
    let (lower, upper) = quartile_halves(n);
    (median_by(lower.0, lower.1, at), median_by(upper.0, upper.1, at))
}

fn median_of_sorted(v: &[f64]) -> f64 {
    median_by(0, v.len(), &|k| v[k])
}

/// Medianen.
pub fn median(data: &[f64]) -> Option<f64> {
    sorted(data).map(|v| median_of_sorted(&v))
}

/// Femtallssammendrag.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Quartiles {
    pub min: f64,
    pub q1: f64,
    pub median: f64,
    pub q3: f64,
    pub max: f64,
}

impl Quartiles {}

/// Kvartiler etter skolemetoden: `q1` og `q3` er medianene i nedre og øvre halvdel av de sorterte
/// dataene. Ved odde antall holdes medianen utenfor begge halvdelene. Med ett tall er alle like.
pub fn quartiles(data: &[f64]) -> Option<Quartiles> {
    let v = sorted(data)?;
    let n = v.len();
    let median = median_of_sorted(&v);
    let (q1, q3) = quartiles_by(n, &|k| v[k]);
    Some(Quartiles { min: v[0], q1, median, q3, max: v[n - 1] })
}

/// Produktet. Tomt datasett gir 1.
pub fn product(data: &[f64]) -> f64 {
    data.iter().product()
}

/// Det minste tallet.
pub fn minimum(data: &[f64]) -> Option<f64> {
    valid(data).then(|| data.iter().copied().fold(f64::INFINITY, f64::min))
}

/// Det største tallet.
pub fn maximum(data: &[f64]) -> Option<f64> {
    valid(data).then(|| data.iter().copied().fold(f64::NEG_INFINITY, f64::max))
}

/// Variasjonsbredden: det største tallet minus det minste. `None` også når differansen er for stor.
pub fn range(data: &[f64]) -> Option<f64> {
    Some(maximum(data)? - minimum(data)?).filter(|v| v.is_finite())
}

/// Oppsummeringen `op` av tallene, som flyttall: den ene regnemåten for `Sum`, `Maks`, `Snitt`,
/// `Median`, `Kvartil1`, `Standardavvik` og de andre i kommandoregisteret. `None` når den ikke har
/// noen verdi (for få tall, eller et tall som ikke er endelig). `Antall` og `Sum` er unntatt
/// kravet til endelige tall.
pub fn summarize(op: ListOp, data: &[f64]) -> Option<f64> {
    match op {
        ListOp::Count => Some(data.len() as f64),
        ListOp::Sum => Some(sum(data)),
        ListOp::Product => Some(product(data)),
        ListOp::Min => minimum(data),
        ListOp::Max => maximum(data),
        ListOp::Range => range(data),
        ListOp::Mean => mean(data),
        ListOp::Median => median(data),
        ListOp::Deviation => stddev_population(data),
        ListOp::DeviationSample => stddev_sample(data),
        ListOp::Variance => variance_population(data),
        ListOp::VarianceSample => variance_sample(data),
        ListOp::Quartile1 => quartiles(data).map(|q| q.q1),
        ListOp::Quartile3 => quartiles(data).map(|q| q.q3),
        _ => None,
    }
}

fn squared_deviations(data: &[f64]) -> Option<f64> {
    let m = mean(data)?;
    let squares: Vec<f64> = data.iter().map(|x| (x - m) * (x - m)).collect();
    // Korreksjonsleddet fjerner det meste av avrundingsfeilen i gjennomsnittet.
    let residual: Vec<f64> = data.iter().map(|x| x - m).collect();
    let r = sum(&residual);
    Some((sum(&squares) - r * r / data.len() as f64).max(0.0))
}

/// Populasjonsvarians (deler på `n`).
pub fn variance_population(data: &[f64]) -> Option<f64> {
    squared_deviations(data).map(|s| s / data.len() as f64)
}

/// Utvalgsvarians (deler på `n − 1`). Krever minst to tall.
pub fn variance_sample(data: &[f64]) -> Option<f64> {
    if data.len() < 2 {
        return None;
    }
    squared_deviations(data).map(|s| s / (data.len() - 1) as f64)
}

/// Populasjonsstandardavvik.
pub fn stddev_population(data: &[f64]) -> Option<f64> {
    variance_population(data).map(f64::sqrt)
}

/// Utvalgsstandardavvik.
pub fn stddev_sample(data: &[f64]) -> Option<f64> {
    variance_sample(data).map(f64::sqrt)
}

/// En klasse i et histogram: `[start, end⟩`, og den siste klassen `[start, end]`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Bin {
    pub start: f64,
    pub end: f64,
    pub count: usize,
    /// Frekvens delt på klassebredde (søylehøyden når klassene har ulik bredde).
    pub density: f64,
}

/// Histogram med gitte klassegrenser (stigende, minst to). Klassene er halvåpne, [a, b⟩, og den
/// siste er lukket. En verdi innenfor flyttallsstøy av en grense regnes som på grensen
/// (`0.1 + 0.2` er på 0.3). Tall utenfor grensene telles ikke.
pub fn histogram(data: &[f64], edges: &[f64]) -> Option<Vec<Bin>> {
    let v = sorted(data)?;
    if edges.len() < 2 || !valid(edges) || edges.windows(2).any(|w| w[0] >= w[1]) {
        return None;
    }
    // Støyen ligger i de siste sifrene til tallene selv, ikke i en fast del av spennvidden: ved
    // `0, 999999999, 3·10⁹` ville en milliarddel av spennet slått sammen to ulike tall, og ved
    // `1000000.06 … 1000000.09` vært mindre enn avrundingen i grensene (L4-G-01).
    // Toleransen er høyst en firedel av den smaleste klassen: ved grenser rundt 10¹⁴ er 64 enheter
    // i siste siffer mer enn klassebredden 1, og da havnet alle tallene i siste klasse (E37 (1)).
    let biggest = edges.iter().fold(0.0_f64, |m, e| m.max(e.abs()));
    let tol = (64.0 * f64::EPSILON * biggest).min(narrowest(edges) / 4.0);
    // Antall verdier under grensen; en verdi på grensen regnes ikke som under.
    let below = |e: f64| v.partition_point(|&x| x < e - tol);
    // Antall verdier høyst lik grensen; en verdi på grensen regnes med.
    let upto = |e: f64| v.partition_point(|&x| x <= e + tol);
    let last = edges.len() - 2;
    Some(
        edges
            .windows(2)
            .enumerate()
            .map(|(i, w)| {
                let (start, end) = (w[0], w[1]);
                let to = if i == last { upto(end) } else { below(end) };
                let count = to - below(start);
                Bin { start, end, count, density: count as f64 / (end - start) }
            })
            .collect(),
    )
}

/// Den minste avstanden mellom to grenser som følger etter hverandre.
fn narrowest(edges: &[f64]) -> f64 {
    edges.windows(2).map(|w| w[1] - w[0]).fold(f64::INFINITY, f64::min)
}

/// Søylehøyder for grupperte data: `edges` er klassegrensene (stigende) og `frequencies` har én
/// frekvens per klasse. Er alle klassene like brede, er høyden frekvensen; ellers er den
/// frekvenstettheten, frekvens delt på klassebredde, slik at arealet viser frekvensen.
/// `None` ved feil antall, grenser som ikke stiger, eller en negativ eller udefinert frekvens.
pub fn grouped_heights(edges: &[f64], frequencies: &[f64]) -> Option<Vec<f64>> {
    if edges.len() != frequencies.len() + 1
        || frequencies.is_empty()
        || !valid(edges)
        || edges.windows(2).any(|w| w[0] >= w[1])
        || frequencies.iter().any(|f| !f.is_finite() || *f < 0.0)
    {
        return None;
    }
    let widths: Vec<f64> = edges.windows(2).map(|w| w[1] - w[0]).collect();
    let first = widths[0];
    // Hver bredde er en differanse av to grenser, så den kan ha en avrundingsfeil på flere
    // enheter i siste siffer av den største grensen.
    let biggest = edges.iter().fold(0.0_f64, |m, e| m.max(e.abs()));
    // Høyst en firedel av den smaleste klassen: klassebredder 1 og 2 ved grenser rundt 10¹⁵ er
    // eksakt ulike, selv om åtte enheter i siste siffer er mer enn 1 (E24).
    let slack = 1e-9 * first + (8.0 * f64::EPSILON * biggest).min(narrowest(edges) / 4.0);
    // Heltallsgrenser under 2⁵³ gir eksakte bredder, så de sammenlignes eksakt: 4 og 5 ved
    // grenser rundt 10¹⁵ er ulike (rettingsrunde R2).
    let exact = edges.iter().all(|e| e.fract() == 0.0 && e.abs() < 2f64.powi(53));
    #[expect(clippy::float_cmp, reason = "differansene av heltallene er eksakte")]
    let equal = if exact {
        widths.iter().all(|w| *w == first)
    } else {
        widths.iter().all(|w| (w - first).abs() <= slack)
    };
    Some(frequencies.iter().zip(&widths).map(|(f, w)| if equal { *f } else { f / w }).collect())
}

/// Histogram med `bins` like brede klasser fra minste til største verdi (høyst 10 000 klasser).
#[expect(clippy::float_cmp, reason = "alle dataene er det samme tallet")]
pub fn histogram_equal_width(data: &[f64], bins: usize) -> Option<Vec<Bin>> {
    let q = quartiles(data)?;
    if bins == 0 || bins > 10_000 {
        return None;
    }
    let (lo, hi) = if q.min == q.max { (q.min - 0.5, q.max + 0.5) } else { (q.min, q.max) };
    // Yttergrensene er nøyaktig minste og største verdi; de indre regnes fra dem.
    let edges: Vec<f64> = (0..=bins)
        .map(|i| match i {
            0 => lo,
            i if i == bins => hi,
            i => lo + (hi - lo) * i as f64 / bins as f64,
        })
        .collect();
    histogram(data, &edges)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: [f64; 8] = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];

    #[test]
    fn centre_and_spread() {
        assert_eq!(sum(&DATA), 40.0);
        assert_eq!(mean(&DATA), Some(5.0));
        assert_eq!(median(&DATA), Some(4.5));
        assert_eq!(variance_population(&DATA), Some(4.0));
        assert_eq!(stddev_population(&DATA), Some(2.0));
        assert!((variance_sample(&DATA).unwrap() - 32.0 / 7.0).abs() < 1e-15);
        assert!((stddev_sample(&DATA).unwrap() - (32.0f64 / 7.0).sqrt()).abs() < 1e-15);
        assert_eq!(sum(&[1e16, 1.0, -1e16]), 1.0);
        assert_eq!(variance_population(&[1e9 + 1.0, 1e9 + 2.0, 1e9 + 3.0]), Some(2.0 / 3.0));
    }

    #[test]
    fn quartiles_even_and_odd() {
        let q = quartiles(&[7.0, 1.0, 3.0, 5.0, 2.0, 8.0, 4.0, 6.0]).unwrap();
        assert_eq!((q.q1, q.median, q.q3), (2.5, 4.5, 6.5));
        let q = quartiles(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]).unwrap();
        assert_eq!((q.min, q.q1, q.median, q.q3, q.max), (1.0, 2.0, 4.0, 6.0, 7.0));
        let q = quartiles(&[3.0]).unwrap();
        assert_eq!((q.q1, q.q3), (3.0, 3.0));
    }

    #[test]
    fn invalid_input() {
        assert_eq!(mean(&[]), None);
        assert_eq!(median(&[1.0, f64::NAN]), None);
        assert_eq!(variance_sample(&[1.0]), None);
        assert_eq!(histogram(&DATA, &[1.0, 1.0]), None);
        assert_eq!(histogram_equal_width(&DATA, 0), None);
    }

    #[test]
    fn histograms() {
        let h = histogram(&DATA, &[0.0, 4.0, 5.0, 9.0]).unwrap();
        assert_eq!(h.iter().map(|b| b.count).collect::<Vec<_>>(), vec![1, 3, 4]);
        assert_eq!(h[2].density, 1.0);
        let h = histogram_equal_width(&DATA, 7).unwrap();
        assert_eq!(h.iter().map(|b| b.count).sum::<usize>(), 8);
        assert_eq!(h[6].count, 1);
        assert_eq!(histogram_equal_width(&[2.0, 2.0], 1).unwrap()[0].count, 2);
    }

    fn counts(h: Option<Vec<Bin>>) -> Vec<usize> {
        h.unwrap().iter().map(|b| b.count).collect()
    }

    /// L4-G-01: største observasjon ligger i siste klasse.
    #[test]
    fn histogram_keeps_the_maximum() {
        assert_eq!(counts(histogram_equal_width(&[0.2, 0.9], 2)), vec![1, 1]);
    }

    /// L4-G-03: en verdi på en indre grense hører til klassen som starter der.
    #[test]
    fn histogram_inner_edge_goes_right() {
        assert_eq!(counts(histogram_equal_width(&[0.1, 0.2, 0.3, 0.4], 3)), vec![1, 1, 2]);
        assert_eq!(counts(histogram_equal_width(&[0.0, 0.1, 0.2, 0.3, 0.4], 4)), vec![1, 1, 1, 2]);
        // Verdier tydelig på hver side av en grense.
        assert_eq!(counts(histogram(&[0.99, 1.0, 1.01, 2.0], &[0.0, 1.0, 2.0])), vec![1, 3]);
        assert_eq!(counts(histogram(&[0.1 + 0.2, 0.6], &[0.0, 0.3, 0.6])), vec![0, 2]);
    }

    /// L4-G-01 (runde 2): toleransen følger tallenes egne siste sifre, ikke spennvidden.
    #[test]
    fn histogram_tolerance_follows_the_numbers() {
        // Et spenn på 3·10⁹ slår ikke sammen 999999999 og grensen 10⁹.
        assert_eq!(counts(histogram_equal_width(&[0.0, 999_999_999.0, 3e9], 3)), vec![2, 0, 1]);
        // Grensene regnet nær 10⁶ har større avrundingsfeil enn en milliarddel av spennet.
        let data = [1_000_000.06, 1_000_000.07, 1_000_000.09];
        assert_eq!(counts(histogram_equal_width(&data, 3)), vec![1, 1, 1]);
    }

    /// E37 (1) og E24: ved tall rundt 10¹⁴ og 10¹⁵ er toleransen mindre enn klassebredden.
    #[test]
    fn tolerance_stays_below_the_class_width_for_large_numbers() {
        let data = [100_000_000_000_000.0, 100_000_000_000_001.0, 100_000_000_000_002.0];
        assert_eq!(counts(histogram_equal_width(&data, 2)), vec![1, 2]);
        let edges = [1e15, 1e15 + 1.0, 1e15 + 3.0];
        assert_eq!(grouped_heights(&edges, &[4.0, 4.0]), Some(vec![4.0, 2.0]));
        // R2: bredder 4 og 5 er ulike også når forskjellen er en firedel av klassen.
        let edges = [1e15, 1e15 + 4.0, 1e15 + 9.0];
        assert_eq!(grouped_heights(&edges, &[20.0, 20.0]), Some(vec![5.0, 4.0]));
        let edges = [1e15, 1e15 + 4.0, 1e15 + 8.0];
        assert_eq!(grouped_heights(&edges, &[20.0, 20.0]), Some(vec![20.0, 20.0]));
    }

    /// L4-C-3: ulik klassebredde gir frekvenstetthet; lik bredde gir frekvensen selv.
    #[test]
    fn grouped_heights_use_density_for_unequal_widths() {
        assert_eq!(
            grouped_heights(&[0.0, 10.0, 20.0, 50.0], &[5.0, 8.0, 3.0]),
            Some(vec![0.5, 0.8, 0.1])
        );
        assert_eq!(grouped_heights(&[0.0, 5.0, 10.0], &[4.0, 6.0]), Some(vec![4.0, 6.0]));
        // Grenser som er like brede i teorien, men ikke i flyttall.
        assert_eq!(
            grouped_heights(&[100_000_000.0, 100_000_000.1, 100_000_000.2], &[5.0, 8.0]),
            Some(vec![5.0, 8.0])
        );
        assert_eq!(grouped_heights(&[0.0, 10.0, 20.0], &[5.0]), None);
        assert_eq!(grouped_heights(&[0.0, 10.0, 10.0], &[5.0, 1.0]), None);
        assert_eq!(grouped_heights(&[0.0, 1.0, 2.0], &[5.0, -1.0]), None);
    }

    /// Summen av frekvensene er alltid n, for mange n og klasseantall.
    #[test]
    fn histogram_counts_sum_to_n() {
        for n in 2..40usize {
            let data: Vec<f64> = (0..n).map(|i| i as f64 * 0.1 + 0.05).collect();
            for bins in 1..15 {
                let total: usize = counts(histogram_equal_width(&data, bins)).iter().sum();
                assert_eq!(total, n, "n={n} bins={bins}");
            }
        }
    }
}
