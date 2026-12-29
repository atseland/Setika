//! Tall slik de skrives i en celle, og slik andre programmer skriver dem.
//!
//! Arket leser desimalpunktum og mellomrom mellom tusener (`1 234.5`). Andre skrivemåter av et tall
//! (`1 234,50`, `1.234,50`, `5 000 kr`) blir tekst, og den som setter dem inn, sier fra: de ville
//! ellers stille mangle i en sum.

/// Mellomrommene som brukes mellom tusener: vanlig, hardt, smalt hardt og tynt.
const SPACES: [char; 4] = [' ', '\u{a0}', '\u{202f}', '\u{2009}'];

/// Et tall i en celletekst.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WrittenNumber {
    /// Et tall arket leser, uten mellomrom mellom tusenene.
    Plain(String),
    /// Et tall med komma som desimaltegn, her skrevet med punktum.
    DecimalComma(String),
    /// Et tall med punktum eller komma mellom tusenene, eller med `kr`, her uten.
    Decorated(String),
}

impl WrittenNumber {
    /// Les `text` som ett tall. Et prosenttegn til slutt er med (E44 (4)).
    pub fn read(text: &str) -> Option<Self> {
        let trimmed = text.trim();
        let (amount, currency) = without_currency(trimmed);
        let (number, percent) = match amount.strip_suffix('%') {
            Some(number) if !currency => (number.trim_end(), "%"),
            _ => (amount, ""),
        };
        let compact = without_spaces(number)?;
        let done = |number: &str| {
            parse_number(number).map(|_| format!("{}{percent}", number.replace(['−', '–'], "-")))
        };
        let commas = compact.matches(',').count();
        let points = compact.matches('.').count();
        let point = match (compact.rfind(','), compact.rfind('.')) {
            // `1.234,50`, og `1234,50` uten tusenskille.
            (Some(comma), point) if commas == 1 && point.is_none_or(|p| p < comma) => {
                let whole = ungrouped(&compact[..comma], '.')?;
                let number = format!("{whole}.{}", &compact[comma + 1..]);
                return done(&number).map(Self::DecimalComma);
            }
            // `1,234.50`.
            (Some(comma), Some(point)) if points == 1 && comma < point => {
                format!("{}{}", ungrouped(&compact[..point], ',')?, &compact[point..])
            }
            // `1.234.567` og `1,234,567`.
            (Some(_), None) => ungrouped(&compact, ',')?,
            (None, Some(_)) if points > 1 => ungrouped(&compact, '.')?,
            (Some(_), Some(_)) => return None,
            _ if currency => compact,
            _ => return done(&compact).map(Self::Plain),
        };
        done(&point).map(Self::Decorated)
    }

    /// Tallet slik arket leser det, når teksten er et tall arket ikke leser.
    pub fn corrected(self) -> Option<String> {
        match self {
            Self::Plain(_) => None,
            Self::DecimalComma(number) | Self::Decorated(number) => Some(number),
        }
    }
}

/// Antall av `fields` som er tall arket ikke leser, og derfor blir tekst.
pub fn numbers_as_text<'a>(fields: impl IntoIterator<Item = &'a str>) -> usize {
    let unread = |f: &&str| WrittenNumber::read(f).and_then(WrittenNumber::corrected).is_some();
    fields.into_iter().filter(unread).count()
}

/// Feltet fra et annet program som celletekst. Et tall arket ikke leser, blir stående som tekst,
/// merket med `'`, så det heller ikke senere leses som et tall.
pub fn pasted(field: &str) -> String {
    match WrittenNumber::read(field).and_then(WrittenNumber::corrected) {
        Some(_) => format!("'{}", field.trim()),
        None => field.to_owned(),
    }
}

/// Beløpet uten `kr` (før eller etter) eller `,-`, og om det hadde det.
fn without_currency(text: &str) -> (&str, bool) {
    const BEFORE: [&str; 4] = ["kr.", "Kr.", "kr", "Kr"];
    const AFTER: [&str; 4] = ["kr.", "kr", ",-", ",–"];
    if let Some(amount) = AFTER.iter().find_map(|unit| text.strip_suffix(unit)) {
        return (amount.trim_end(), true);
    }
    match BEFORE.iter().find_map(|unit| text.strip_prefix(unit)) {
        Some(amount) => (amount.trim_start(), true),
        None => (text, false),
    }
}

/// Tallet uten mellomrom mellom tusenene. `None` når det har andre mellomrom.
fn without_spaces(number: &str) -> Option<String> {
    let end = number.find(['.', ',']).unwrap_or(number.len());
    let (whole, rest) = number.split_at(end);
    let space = SPACES.into_iter().find(|space| whole.contains(*space));
    let compact = space.map_or_else(|| Some(whole.to_owned()), |space| ungrouped(whole, space))?;
    (!rest.contains(SPACES)).then(|| compact + rest)
}

/// Heltallet `whole` (med eventuelt fortegn) uten skilletegnet `separator` mellom tusenene. `None`
/// når gruppene ikke har tre sifre.
fn ungrouped(whole: &str, separator: char) -> Option<String> {
    let mut groups = whole.trim_start_matches(['-', '+', '−', '–']).split(separator);
    let digits = |g: &str| g.bytes().all(|b| b.is_ascii_digit());
    let first = groups.next()?;
    let mut grouped = groups.peekable();
    let fits = digits(first)
        && (grouped.peek().is_none() || (1..=3).contains(&first.len()))
        && grouped.all(|g| g.len() == 3 && digits(g));
    fits.then(|| whole.replace(separator, ""))
}

/// Les et tall skrevet med desimalpunktum. `nan` og `inf` er ikke tall. Tankestrek og minustegn er
/// samme fortegn.
pub fn parse_number(s: &str) -> Option<f64> {
    let s = s.trim().replace(['−', '–'], "-");
    let allowed = |c: char| c.is_ascii_digit() || matches!(c, '.' | '+' | '-' | 'e' | 'E');
    if !s.chars().all(allowed) || !s.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Et tall som kan ha prosenttegn til slutt: `50%` er 0.5.
pub fn parse_percent(s: &str) -> Option<f64> {
    match s.trim_end().strip_suffix('%') {
        Some(number) => parse_number(number).map(|v| v / 100.),
        None => parse_number(s),
    }
}
