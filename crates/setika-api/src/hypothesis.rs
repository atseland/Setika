//! Hypotesetestene i sannsynlighetspanelet: feltene tolkes her, utregningen ligger i
//! [`setika_num`]. Konklusjonsteksten settes sammen av grensesnittet ut fra `reject`.
//!
//! Grafikkfeltet viser fordelingen til testobservatoren under H₀ med området som gir p-verdien
//! fremhevet (D346): søylene eller halene som er minst like ekstreme som observasjonen, med en
//! klamme og sannsynligheten. Områdene følger samme regel som p-verdien, så de summerer til den.

use setika_expr::Param;
use setika_expr::msg;
use std::collections::BTreeMap;

use serde::de::value::StrDeserializer;
use serde::{Deserialize, Serialize};
use setika_expr::find_decimal_comma;
use setika_geo::Construction;
use setika_num::{
    Alternative, ChiTest, Test, binomial_test, chi_squared_fit, chi_squared_independence, mean,
    proportion_test, stddev_sample, sum, t_test, two_sided_binomial_tails, welch_test, z_test,
};

use crate::Session;
use crate::cas::rows::field_number;
use crate::probability::{
    Chart, FieldError, Region, box_text, chart, field_error, model, probability_exact,
    probability_text, significant, unread, value_text,
};

/// Flest tall i en dataliste.
const MAX_DATA: usize = 10_000;
/// Flest rader og kolonner i en krysstabell.
const MAX_SIDE: usize = 30;

/// Testene skjemaet har.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TestKind {
    ZMean,
    TMean,
    Proportion,
    /// Eksakt binomisk test for én andel (L4-C-7).
    Binomial,
    Welch,
    ChiFit,
    ChiIndependence,
}

/// Siden den alternative hypotesen går til.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TestSide {
    Two,
    Less,
    Greater,
}

/// Et forbehold om resultatet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TestWarning {
    SmallExpected,
    SmallProportion,
    ScaledExpected,
}

/// Verdien i et tekstfelt i skjemaet; skjemaet lagres i dokumentet, så ukjente tekster tåles.
fn chosen<'a, T: Deserialize<'a>>(text: &'a str) -> Option<T> {
    T::deserialize(StrDeserializer::<serde::de::value::Error>::new(text)).ok()
}

/// Valgene og feltene i testskjemaet. Lagres i dokumentet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TestSettings {
    /// En [`TestKind`].
    pub kind: String,
    pub fields: BTreeMap<String, String>,
    /// En [`TestSide`].
    pub alternative: String,
    /// Signifikansnivået.
    pub alpha: String,
}

impl Default for TestSettings {
    fn default() -> Self {
        TestSettings {
            kind: "tMean".to_owned(),
            fields: BTreeMap::new(),
            alternative: "two".to_owned(),
            alpha: "0.05".to_owned(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hypotheses {
    pub null: String,
    pub alternative: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Quantity {
    pub symbol: String,
    pub text: String,
}

/// Fordelingen testobservatoren har under H₀, slik tittelen over grafen viser den.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NullDistribution {
    /// En fordeling i panelet: `binomial`, `normal`, `studentT` eller `chiSquared`.
    pub distribution: &'static str,
    /// Parametrene: `n = 25`, `p = 0.3`.
    pub params: Vec<Quantity>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestOutcome {
    /// `z`, `t` eller `χ²`.
    pub symbol: &'static str,
    pub statistic: f64,
    pub statistic_text: String,
    pub df: Option<String>,
    pub p_value: f64,
    pub p_value_text: String,
    pub alpha: f64,
    pub alpha_text: String,
    /// Forkastes H₀ på dette nivået (p < α)?
    pub reject: bool,
    /// Hypotesene for testene av en parameter; kjikvadrattestene beskrives av grensesnittet.
    pub hypotheses: Option<Hypotheses>,
    /// Størrelser regnet ut fra utvalget.
    pub sample: Vec<Quantity>,
    /// Fordelingen under H₀ og grafen over den med p-verdiområdet fremhevet.
    pub null: NullDistribution,
    pub chart: Chart,
    /// Kommandoen som gir p-verdien i en CAS-rad.
    pub command: String,
    /// Forventede frekvenser i kjikvadrattestene.
    pub expected: Option<Vec<Vec<String>>>,
    pub warnings: Vec<TestWarning>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TestReply {
    pub error: Option<FieldError>,
    pub result: Option<TestOutcome>,
}

/// Leddene i `word`, delt ved kommaene utenfor parenteser.
fn items(word: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0i32;
    word.split(move |c: char| {
        depth += match c {
            '(' | '[' | '{' => 1,
            ')' | ']' | '}' => -1,
            _ => 0,
        };
        c == ',' && depth == 0
    })
    .filter(|t| !t.is_empty())
}

/// Leser feltene i skjemaet.
struct Form<'a> {
    c: &'a Construction,
    settings: &'a TestSettings,
}

type Read<T> = Result<T, FieldError>;

impl Form<'_> {
    fn text(&self, key: &str) -> &str {
        self.settings.fields.get(key).map_or("", |t| t.trim())
    }

    fn number(&self, key: &str, label: impl Into<Param>) -> Read<f64> {
        let label = label.into();
        field_number(self.c, self.text(key)).filter(|v| v.is_finite()).ok_or_else(|| {
            unread(self.c, key, self.text(key), msg!("prob.numberFor", label = label.clone()))
        })
    }

    fn positive(&self, key: &str, label: impl Into<Param>) -> Read<f64> {
        let label = label.into();
        let v = self.number(key, label.clone())?;
        if v > 0.0 { Ok(v) } else { Err(field_error(key, msg!("prob.positive", label = label))) }
    }

    fn count(&self, key: &str, label: impl Into<Param>, min: u64) -> Read<u64> {
        let label = label.into();
        let v = self.number(key, label.clone())?;
        if v.fract() == 0.0 && v >= min as f64 && v <= 1e9 {
            Ok(v as u64)
        } else {
            Err(field_error(key, msg!("prob.count", label = label, min = min)))
        }
    }

    /// Tall skilt med mellomrom, linjeskift, semikolon eller komma. Desimaltegnet er punktum.
    fn list(&self, key: &str, text: &str) -> Read<Vec<f64>> {
        let mut out = Vec::new();
        for word in text.split(|c: char| c.is_whitespace() || c == ';') {
            // Ett komma mellom to sifre, som i «2,5», er ment som et desimaltegn.
            if word.matches(',').count() == 1 && find_decimal_comma(word).is_some() {
                return Err(unread(self.c, key, word, msg!("prob.dotDecimal")));
            }
            for token in items(word) {
                let value =
                    field_number(self.c, token).filter(|v| v.is_finite()).ok_or_else(|| {
                        let message = msg!("prob.notNumber", token = token);
                        field_error(key, message)
                    })?;
                out.push(value);
                if out.len() > MAX_DATA {
                    return Err(field_error(key, msg!("prob.listTooLong")));
                }
            }
        }
        Ok(out)
    }

    /// Gjennomsnitt, standardavvik og antall: fra datalisten når den er utfylt, ellers fra
    /// feltene med endelsen `suffix`.
    fn sample(&self, suffix: &str) -> Read<(f64, f64, u64)> {
        let key = format!("data{suffix}");
        let data = self.text(&key);
        if !data.is_empty() {
            let values = self.list(&key, data)?;
            let too_few = || field_error(&key, msg!("prob.atLeastTwo"));
            let m = mean(&values).ok_or_else(too_few)?;
            let s = stddev_sample(&values).ok_or_else(too_few)?;
            return Ok((m, s, values.len() as u64));
        }
        let m = self.number(&format!("mean{suffix}"), msg!("prob.label.mean"))?;
        let s = self.positive(&format!("s{suffix}"), msg!("prob.label.deviation"))?;
        let n = self.count(&format!("n{suffix}"), "n", 2)?;
        Ok((m, s, n))
    }
}

fn sample_quantities((m, s, n): (f64, f64, u64), index: &str) -> [Quantity; 3] {
    let quantity = |symbol: String, text: String| Quantity { symbol, text };
    [
        quantity(format!("x̄{index}"), box_text(m)),
        quantity(format!("s{index}"), box_text(s)),
        quantity(format!("n{index}"), n.to_string()),
    ]
}

fn hypotheses(parameter: &str, value: &str, alternative: Alternative) -> Hypotheses {
    let sign = match alternative {
        Alternative::TwoSided => "≠",
        Alternative::Less => "<",
        Alternative::Greater => ">",
    };
    Hypotheses {
        null: format!("{parameter} = {value}"),
        alternative: format!("{parameter} {sign} {value}"),
    }
}

struct Level {
    alpha: f64,
}

/// Nivået `setika_num` regner et konfidensintervall med. Panelet viser ikke intervallet (D346).
const INTERVAL_LEVEL: f64 = 0.95;

/// p-verdien med dokumentets avrunding, eller med flere gjeldende siffer når avrundingen ville
/// motsagt konklusjonen: 0.0499 med tre desimaler blir 0.05, og «0.05 er mindre enn α = 0.05»
/// stemmer ikke (Astra F1, api).
fn p_value_text(p: f64, alpha: f64) -> String {
    let agrees = |text: &str| {
        let shown: f64 = text.replace("·10^", "e").parse().unwrap_or(f64::NAN);
        (shown < alpha) == (p < alpha) && (shown > alpha) == (p > alpha)
    };
    let text = probability_text(p);
    if agrees(&text) {
        return text;
    }
    (2..=15).map(|digits| significant(p, digits)).find(|t| agrees(t)).unwrap_or(text)
}

/// Testobservatorens fordeling under H₀.
#[derive(Clone, Copy)]
enum Null {
    Binomial { n: u64, p0: f64 },
    Normal,
    StudentT(f64),
    ChiSquared(f64),
}

/// Et tall i en kommando: den korteste desimalteksten som gir nøyaktig samme tall tilbake, så
/// kommandoen regner med det testen regnet med (K2). Visningen avrunder for seg.
fn exact(value: f64) -> String {
    format!("{value}")
}

impl Null {
    fn describe(&self) -> NullDistribution {
        let q = |symbol: &str, text: String| Quantity { symbol: symbol.to_owned(), text };
        let (distribution, params) = match *self {
            Null::Binomial { n, p0 } => {
                ("binomial", vec![q("n", n.to_string()), q("p", significant(p0, 6))])
            }
            Null::Normal => ("normal", vec![q("μ", "0".to_owned()), q("σ", "1".to_owned())]),
            Null::StudentT(df) => ("studentT", vec![q("df", value_text(df))]),
            Null::ChiSquared(df) => ("chiSquared", vec![q("df", value_text(df))]),
        };
        NullDistribution { distribution, params }
    }

    fn values(&self) -> Vec<f64> {
        match *self {
            Null::Binomial { n, p0 } => vec![n as f64, p0],
            Null::Normal => vec![0.0, 1.0],
            Null::StudentT(df) | Null::ChiSquared(df) => vec![df],
        }
    }

    /// `Normal(0, 1, 1.96, sann)`: P(T ≤ x) som CAS-kommando.
    fn cdf(&self, x: f64) -> String {
        let d = self.describe().distribution;
        let family = setika_num::DistributionFamily::ALL
            .into_iter()
            .find(|f| f.id() == d)
            .map_or("", |f| f.command());
        let mut args: Vec<String> = match *self {
            Null::Binomial { n, p0 } => vec![n.to_string(), exact(p0)],
            Null::Normal => vec!["0".to_owned(), "1".to_owned()],
            Null::StudentT(df) | Null::ChiSquared(df) => vec![exact(df)],
        };
        args.push(exact(x));
        format!("{family}({}, sann)", args.join(", "))
    }

    /// Områdene som gir p-verdien og kommandoen som gir den i CAS; `statistic` er verdien
    /// testobservatoren fikk.
    fn tails(&self, statistic: f64, side: Alternative) -> (Vec<(f64, f64)>, String) {
        let below = |x: f64| self.cdf(x);
        let above = |x: f64| {
            // P(X ≥ k) = 1 − P(X ≤ k − 1) for heltall.
            let edge = if matches!(self, Null::Binomial { .. }) { x - 1.0 } else { x };
            format!("1 - {}", self.cdf(edge))
        };
        let (low, high) = (f64::NEG_INFINITY, f64::INFINITY);
        match (self, side) {
            (Null::ChiSquared(_), _) | (_, Alternative::Greater) => {
                (vec![(statistic, high)], above(statistic))
            }
            (_, Alternative::Less) => (vec![(low, statistic)], below(statistic)),
            (Null::Binomial { n, p0 }, Alternative::TwoSided) => {
                match two_sided_binomial_tails(*n, *p0, statistic as i64) {
                    None => (vec![(low, high)], "1".to_owned()),
                    Some((l, u)) => {
                        // En tom hale (X ≤ -1 eller X ≥ n + 1) tas ikke med, verken som område
                        // eller i kommandoen; halen med `k` er aldri tom.
                        let mut areas = Vec::new();
                        let mut terms = Vec::new();
                        if l >= 0 {
                            areas.push((low, l as f64));
                            terms.push(below(l as f64));
                        }
                        if u <= *n as i64 {
                            areas.push((u as f64, high));
                            terms.push(above(u as f64));
                        }
                        (areas, terms.join(" + "))
                    }
                }
            }
            (_, Alternative::TwoSided) => {
                let z = statistic.abs();
                (vec![(low, -z), (z, high)], format!("2*({})", above(z)))
            }
        }
    }
}

/// Kommandoen med observatoren og frihetsgradene skrevet med færrest siffer som gir samme p-verdi
/// med motorens ti siffer (E126): `2.645751311` i stedet for `2.6457513110645907`. `None` når
/// ingen kortere tekst gir det samme; da står alle sifrene (K2).
fn short_command(
    null: Null,
    statistic: f64,
    side: Alternative,
    areas: &[(f64, f64)],
) -> Option<String> {
    if matches!(null, Null::Binomial { .. }) {
        return None;
    }
    let p = |null: &Null, areas: &[(f64, f64)]| -> Option<f64> {
        let m = model(null.describe().distribution, &null.values()).ok()?;
        Some(
            areas
                .iter()
                .map(|&(low, high)| crate::probability::region_probability(&m, low, high))
                .sum(),
        )
    };
    let ten = |p: f64| setika_expr::format::round_significant(p, 10);
    let want = ten(p(&null, areas)?);
    (4..=15).find_map(|digits| {
        let round = |v: f64| setika_expr::format::round_significant(v, digits);
        let shorter = match null {
            Null::StudentT(df) => Null::StudentT(round(df)),
            Null::ChiSquared(df) => Null::ChiSquared(round(df)),
            other => other,
        };
        let (areas, command) = shorter.tails(round(statistic), side);
        p(&shorter, &areas).is_some_and(|q| ten(q).to_bits() == want.to_bits()).then_some(command)
    })
}

/// Områdene med klammeteksten: `P(X ≥ 12) ≈ 0.044`, regnet i fordelingen under H₀.
fn regions(null: &Null, symbol: &str, areas: &[(f64, f64)]) -> Vec<Region> {
    let Ok(m) = model(null.describe().distribution, &null.values()) else { return Vec::new() };
    areas
        .iter()
        .map(|&(low, high)| {
            let p = crate::probability::region_probability(&m, low, high);
            let sign = if probability_exact(p) { "=" } else { "≈" };
            let event = match (low.is_finite(), high.is_finite()) {
                (false, true) => format!("P({symbol} ≤ {})", value_text(high)),
                (true, false) => format!("P({symbol} ≥ {})", value_text(low)),
                _ => "P".to_owned(),
            };
            Region { low, high, label: format!("{event} {sign} {}", probability_text(p)) }
        })
        .collect()
}

impl Level {
    /// Resultatet med grafen under H₀: `symbol` er testobservatoren slik klammen skriver den.
    fn outcome(
        &self,
        symbol: &'static str,
        statistic: f64,
        p_value: f64,
        null: Null,
        side: Alternative,
    ) -> TestOutcome {
        let letter = match symbol {
            "z" => "Z",
            "t" => "T",
            other => other,
        };
        let (areas, command) = null.tails(statistic, side);
        let command = short_command(null, statistic, side, &areas).unwrap_or(command);
        let regions = regions(&null, letter, &areas);
        let drawn = model(null.describe().distribution, &null.values())
            .map(|m| chart(&m, &regions, false))
            .unwrap_or_default();
        TestOutcome {
            symbol,
            statistic,
            statistic_text: box_text(statistic),
            df: None,
            p_value,
            p_value_text: p_value_text(p_value, self.alpha),
            alpha: self.alpha,
            alpha_text: significant(self.alpha, 4),
            reject: p_value < self.alpha,
            hypotheses: None,
            sample: Vec::new(),
            null: null.describe(),
            chart: drawn,
            command,
            expected: None,
            warnings: Vec::new(),
        }
    }

    fn parameter(
        &self,
        symbol: &'static str,
        test: Test,
        null: Null,
        side: Alternative,
    ) -> TestOutcome {
        TestOutcome {
            df: test.df.map(box_text),
            ..self.outcome(symbol, test.statistic, test.p_value, null, side)
        }
    }

    fn chi(&self, test: ChiTest) -> TestOutcome {
        let small = test.expected.iter().flatten().any(|e| *e < 5.0);
        TestOutcome {
            df: Some(box_text(test.df)),
            expected: Some(
                test.expected
                    .iter()
                    .map(|row| row.iter().map(|e| value_text(*e)).collect())
                    .collect(),
            ),
            warnings: if small { vec![TestWarning::SmallExpected] } else { Vec::new() },
            ..self.outcome(
                "χ²",
                test.statistic,
                test.p_value,
                Null::ChiSquared(test.df),
                Alternative::Greater,
            )
        }
    }
}

fn run(c: &Construction, settings: &TestSettings) -> Read<TestOutcome> {
    let form = Form { c, settings };
    let alpha = field_number(c, &settings.alpha)
        .filter(|a| *a > 0.0 && *a < 1.0)
        .ok_or_else(|| unread(c, "alpha", &settings.alpha, msg!("prob.alpha")))?;
    let level = Level { alpha };
    let alternative = match chosen(&settings.alternative) {
        Some(TestSide::Less) => Alternative::Less,
        Some(TestSide::Greater) => Alternative::Greater,
        Some(TestSide::Two) | None => Alternative::TwoSided,
    };
    let impossible = || field_error("data", msg!("prob.testImpossible"));
    let kind: TestKind =
        chosen(&settings.kind).ok_or_else(|| field_error("kind", msg!("prob.unknownTest")))?;
    match kind {
        TestKind::ZMean => {
            let mu0 = form.number("mu0", "μ₀")?;
            let sigma = form.positive("sigma", "σ")?;
            let data = form.text("data");
            let (m, n) = if data.is_empty() {
                (form.number("mean", msg!("prob.label.mean"))?, form.count("n", "n", 1)?)
            } else {
                let values = form.list("data", data)?;
                let m =
                    mean(&values).ok_or_else(|| field_error("data", msg!("prob.atLeastOne")))?;
                (m, values.len() as u64)
            };
            let test =
                z_test(m, sigma, n, mu0, alternative, INTERVAL_LEVEL).ok_or_else(impossible)?;
            Ok(TestOutcome {
                hypotheses: Some(hypotheses("μ", &significant(mu0, 6), alternative)),
                sample: vec![
                    Quantity { symbol: "x̄".to_owned(), text: box_text(m) },
                    Quantity { symbol: "n".to_owned(), text: n.to_string() },
                ],
                ..level.parameter("z", test, Null::Normal, alternative)
            })
        }
        TestKind::TMean => {
            let mu0 = form.number("mu0", "μ₀")?;
            let sample = form.sample("")?;
            let test = t_test(sample.0, sample.1, sample.2, mu0, alternative, INTERVAL_LEVEL)
                .ok_or_else(impossible)?;
            Ok(TestOutcome {
                hypotheses: Some(hypotheses("μ", &significant(mu0, 6), alternative)),
                sample: sample_quantities(sample, "").into(),
                ..level.parameter(
                    "t",
                    test,
                    Null::StudentT(test.df.unwrap_or(f64::NAN)),
                    alternative,
                )
            })
        }
        TestKind::Proportion | TestKind::Binomial => {
            let n = form.count("n", "n", 1)?;
            let successes = form.count("successes", msg!("prob.label.successes"), 0)?;
            if successes > n {
                return Err(field_error("successes", msg!("prob.successesAboveN")));
            }
            let p0 = form.number("p0", "p₀")?;
            if !(p0 > 0.0 && p0 < 1.0) {
                return Err(field_error("p0", msg!("prob.p0")));
            }
            if kind == TestKind::Binomial {
                let test = binomial_test(successes, n, p0, alternative, INTERVAL_LEVEL)
                    .ok_or_else(impossible)?;
                return Ok(TestOutcome {
                    hypotheses: Some(hypotheses("p", &significant(p0, 6), alternative)),
                    sample: vec![Quantity {
                        symbol: "p̂".to_owned(),
                        text: box_text(test.estimate),
                    }],
                    ..level.parameter("X", test, Null::Binomial { n, p0 }, alternative)
                });
            }
            let test = proportion_test(successes, n, p0, alternative, INTERVAL_LEVEL)
                .ok_or_else(impossible)?;
            let expected = n as f64 * p0.min(1.0 - p0);
            Ok(TestOutcome {
                hypotheses: Some(hypotheses("p", &significant(p0, 6), alternative)),
                sample: vec![Quantity { symbol: "p̂".to_owned(), text: box_text(test.estimate) }],
                warnings: if expected < 5.0 {
                    vec![TestWarning::SmallProportion]
                } else {
                    Vec::new()
                },
                ..level.parameter("z", test, Null::Normal, alternative)
            })
        }
        TestKind::Welch => {
            let (first, second) = (form.sample("1")?, form.sample("2")?);
            let test =
                welch_test(first, second, alternative, INTERVAL_LEVEL).ok_or_else(impossible)?;
            let mut sample: Vec<Quantity> = sample_quantities(first, "₁").into();
            sample.extend(sample_quantities(second, "₂"));
            Ok(TestOutcome {
                hypotheses: Some(hypotheses("μ₁ − μ₂", "0", alternative)),
                sample,
                ..level.parameter(
                    "t",
                    test,
                    Null::StudentT(test.df.unwrap_or(f64::NAN)),
                    alternative,
                )
            })
        }
        TestKind::ChiFit => {
            let observed = form.list("observed", form.text("observed"))?;
            if observed.len() < 2 || observed.iter().any(|v| *v < 0.0) {
                return Err(field_error("observed", msg!("prob.frequencies")));
            }
            let weights = match form.text("expected") {
                "" => vec![1.0; observed.len()],
                text => form.list("expected", text)?,
            };
            if weights.len() != observed.len() || weights.iter().any(|w| *w <= 0.0) {
                return Err(field_error("expected", msg!("prob.expected")));
            }
            let (total, weight) = (sum(&observed), sum(&weights));
            let test = chi_squared_fit(&observed, &weights)
                .ok_or_else(|| field_error("observed", msg!("prob.observedSum")))?;
            let mut outcome = level.chi(test);
            // Andeler (sum 1) og antall (samme sum) er ventet; alt annet leses som forholdstall.
            let given = !form.text("expected").is_empty();
            if given && (weight - 1.0).abs() > 1e-6 && (weight - total).abs() > 1e-6 * total {
                outcome.warnings.push(TestWarning::ScaledExpected);
            }
            Ok(outcome)
        }
        TestKind::ChiIndependence => {
            let mut table = Vec::new();
            for line in form.text("table").lines().filter(|l| !l.trim().is_empty()) {
                table.push(form.list("table", line)?);
                if table.len() > MAX_SIDE {
                    return Err(field_error("table", msg!("prob.tableRows")));
                }
            }
            let columns = table.first().map_or(0, Vec::len);
            let shaped = table.len() >= 2
                && (2..=MAX_SIDE).contains(&columns)
                && table.iter().all(|r| r.len() == columns && r.iter().all(|v| *v >= 0.0));
            if !shaped {
                return Err(field_error("table", msg!("prob.tableShape")));
            }
            let test = chi_squared_independence(&table)
                .ok_or_else(|| field_error("table", msg!("prob.tableZero")))?;
            Ok(level.chi(test))
        }
    }
}

impl Session {
    /// Utfør testen i skjemaet. Endrer ingenting.
    pub fn hypothesis_test(&self, settings: &TestSettings) -> TestReply {
        // Tallene følger dokumentets avrunding, som resten av panelet (D331).
        let _format = self.format_scope();
        match run(self.construction(), settings) {
            Ok(result) => TestReply { error: None, result: Some(result) },
            Err(error) => TestReply { error: Some(error), result: None },
        }
    }
}
