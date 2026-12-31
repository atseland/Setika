//! Det en ny rad nederst (eller den nederste raden skrevet om) ser av radene over, husket fra forrige
//! gjennomgang, så den som spør, ikke tolker alle radene en gang til. Eier ikke utregningen (`compute`)
//! eller når den huskes (`memo`).

use super::locals::{Locals, locals_before};
use super::row::Row;
use super::source::WalkState;
use setika_geo::Construction;
use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::OnceLock;

/// Navnene radene gir, før den siste raden og etter alle, slik [`locals_before`] ville gitt dem.
pub(crate) struct Above {
    /// Nummeret på innholdet i konstruksjonen da de ble bygget.
    revision: u64,
    degrees: bool,
    rows: Vec<Row>,
    before_last: Locals,
    end: Locals,
    /// Den første raden der gjetningen om en `holding`-definisjon ble rettet med svaret. Fra den
    /// raden er navnene her rettet, mens [`locals_before`] gjetter fra teksten: `w(2)` er et
    /// produkt her og et kall der når `w := Sum(…)`. Ellers ser de det samme.
    corrected_from: Option<usize>,
    /// Navnene (uten `{}`) som ikke er funksjoner, når en rettet gjetning kan gjøre at de leses
    /// ulikt foran `(`. Tom uten rettet gjetning.
    variables: Variables,
    /// Skriver en rad fra og med `corrected_from` et av `variables` rett foran `(`? Da kan det
    /// radene gir, avhenge av gjetningen, og bare [`locals_before`] gir det samme som før.
    diverges: bool,
    /// Gjennomgangen av radene ([`WalkState`]) før den siste og etter alle, bygget når en rad
    /// trenger den, eller ført videre fra forrige gang ([`Above::carry`]).
    walk_before_last: OnceLock<WalkState>,
    walk_end: OnceLock<WalkState>,
}

impl Above {
    pub(super) fn new(
        rows: &[Row],
        c: &Construction,
        before_last: Locals,
        end: Locals,
        corrected_from: Option<usize>,
    ) -> Above {
        let variables = match corrected_from {
            Some(_) => Variables::new(end.variables().map(|n| n.replace(['{', '}'], ""))),
            None => Variables::default(),
        };
        let diverges = corrected_from.is_some_and(|from| {
            rows.iter().skip(from - 1).any(|r| reads_before_paren(&r.input, &variables))
        });
        Above {
            revision: c.revision(),
            degrees: c.degrees(),
            rows: rows.to_vec(),
            before_last,
            end,
            corrected_from,
            variables,
            diverges,
            walk_before_last: OnceLock::new(),
            walk_end: OnceLock::new(),
        }
    }

    /// Fører gjennomgangen etter alle radene sist videre som gjennomgangen før den siste nå:
    /// én rad er lagt til nederst, og radene over gir det samme som sist (`Memo::get`, E10).
    /// Trengte ingen rad den sist, tas det ene steget fra gjennomgangen før den siste, så en rad
    /// uten objekt (`w := Sum(…)`) ikke bryter kjeden for raden etter. Steget tas med `c` slik
    /// den er nå: ingen gamle objekter er endret, bare den nye raden er lagt til under.
    pub(super) fn carry(&self, last: &Above, c: &Construction) {
        let one_more = self.rows.len() == last.rows.len() + 1
            && self.rows.get(..last.rows.len()) == Some(last.rows.as_slice());
        if !one_more {
            return;
        }
        let end = match (last.walk_end.get(), last.walk_before_last.get()) {
            (Some(end), _) => end.clone(),
            (None, Some(before)) => before.next(last.before_last.clone(), &last.rows, c),
            (None, None) => return,
        };
        let _ = self.walk_before_last.set(end);
    }

    /// Gjennomgangen av radene over rad `row` ([`Above::locals`]): husket, eller bygget nå når
    /// navnene gjelder. Den som har hentet navnene før `c` ble endret ([`super::source::Known`]),
    /// får den som alt er bygget.
    pub(super) fn walk(&self, rows: &[Row], row: usize, c: &Construction) -> Option<&WalkState> {
        let n = self.rows.len();
        let slot = match row {
            _ if row == n + 1 => &self.walk_end,
            _ if row == n => &self.walk_before_last,
            _ => return None,
        };
        if let Some(state) = slot.get() {
            return Some(state);
        }
        self.locals(rows, row, c)?;
        Some(slot.get_or_init(|| match (row == n + 1, self.walk_before_last.get()) {
            (true, Some(before)) => before.next(self.before_last.clone(), &self.rows, c),
            _ => WalkState::through(rows, row - 1, c),
        }))
    }

    /// Kan `text` leses annerledes med navnene her enn med [`locals_before`]? Bare når en rettet
    /// gjetning står over, og radene eller teksten skriver et navn som ikke er en funksjon rett
    /// foran `(`.
    fn reads_differently(&self, text: &str) -> bool {
        self.corrected_from.is_some()
            && (self.diverges || reads_before_paren(text, &self.variables))
    }

    /// Det rad `row` (fra 1) i `rows` ser av radene over seg, når de er de samme som sist: raden
    /// kommer rett etter de huskede, eller er den siste av dem. Radene fra og med `row` kan være
    /// skrevet om, men ikke ha fått andre objekter: det en rad eier, er under den.
    pub(super) fn locals(&self, rows: &[Row], row: usize, c: &Construction) -> Option<&Locals> {
        let n = self.rows.len();
        let at = row.checked_sub(1)?;
        let (locals, same_below) = match row {
            _ if row == n + 1 => (&self.end, rows.iter().skip(at).all(|r| r.graphics.is_none())),
            // Eide raden flere objekter (de andre nullpunktene, sidene), avhenger de av teksten:
            // en omskrevet rad kan eie færre (S44 R3).
            _ if row == n && rows.len() == n => (
                &self.before_last,
                rows[at].shown_id() == self.rows[at].shown_id()
                    && (rows[at].input == self.rows[at].input
                        || self.before_last.owned.get(at).is_none_or(|o| o.len() <= 1)),
            ),
            _ => return None,
        };
        // Når en rad over skriver navnet med den rettede gjetningen foran `(`, avhenger navnene den
        // gir av gjetningen: `g(x) := A(x) + 1` definerer `g` bare når `A(` leses som et kall (#276).
        let corrected = self.corrected_from.is_some_and(|from| from < row);
        if !same_below
            || corrected && self.diverges
            || c.revision() != self.revision
            || c.degrees() != self.degrees
            || rows.get(..at) != self.rows.get(..at)
        {
            return None;
        }
        // Med en rettet gjetning over er bare lesingen av `navn(` ulik (`locals_for`).
        debug_assert!(
            match corrected {
                false => locals.sees_the_same(&locals_before(rows, row, c)),
                true => locals.defines_the_same(&locals_before(rows, row, c)),
            },
            "rad {row}: de huskede navnene er ikke de samme som en ny gjennomgang gir"
        );
        Some(locals)
    }
}

/// Står et ord som inneholder et av `names` rett foran `(` i `text` (mellomrom kan stå mellom)?
/// Ordet kan være flere navn skrevet sammen (`ab(` er `a·b(`), så hver del av ordet sjekkes, men
/// ikke delene av en kommando (`Sum(`). En `$n`, `#n` eller `\` kan gi tekst som ikke står i
/// raden, og teller som ja.
/// Navnene [`reads_before_paren`] leter etter, med lengdene (i tegn) de har, så et langt ord bare
/// prøves med de lengdene og ikke med alle delstrenger (Astra Y2).
#[derive(Default)]
struct Variables {
    names: HashSet<String>,
    lengths: Vec<usize>,
}

impl Variables {
    fn new(names: impl IntoIterator<Item = String>) -> Variables {
        let names: HashSet<String> = names.into_iter().collect();
        let mut lengths: Vec<usize> = names.iter().map(|n| n.chars().count()).collect();
        lengths.sort_unstable();
        lengths.dedup();
        Variables { names, lengths }
    }

    fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    fn contains(&self, name: &str) -> bool {
        self.names.contains(name)
    }
}

// Delstrengene [`reads_before_paren`] har prøvd, så en test kan se at et langt ord ikke gir
// alle delstrengene.
#[cfg(test)]
thread_local!(static TRIED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

fn reads_before_paren(text: &str, names: &Variables) -> bool {
    if names.is_empty() {
        return false;
    }
    if text.contains(['$', '#', '\\']) {
        return true;
    }
    let chars: Vec<char> = text.chars().collect();
    chars.iter().enumerate().filter(|(_, ch)| **ch == '(').any(|(at, _)| {
        let mut end = at;
        while end > 0 && chars[end - 1].is_whitespace() {
            end -= 1;
        }
        let mut start = end;
        while start > 0
            && (chars[start - 1].is_alphanumeric()
                || matches!(chars[start - 1], '_' | '{' | '}' | '\''))
        {
            start -= 1;
        }
        let word: Vec<char> = chars[start..end]
            .iter()
            .copied()
            .filter(|ch| !matches!(ch, '{' | '}' | '\''))
            .collect();
        let whole: String = word.iter().collect();
        if names.contains(&whole) {
            return true;
        }
        // En kommando eller innebygd funksjon (`Sum(`) leses som den er, uansett navnene.
        if setika_expr::commands::named(&whole).next().is_some()
            || setika_cas::is_command(&whole)
            || setika_expr::is_builtin_function(&whole)
        {
            return false;
        }
        (0..word.len()).any(|i| {
            names.lengths.iter().take_while(|&&len| i + len <= word.len()).any(|&len| {
                #[cfg(test)]
                TRIED.set(TRIED.get() + 1);
                names.contains(&word[i..i + len].iter().collect::<String>())
            })
        })
    })
}

/// [`locals_before`] for å lese `text` på rad `row`, uten å tolke radene over når `above` husker
/// dem og leser teksten likt.
pub(crate) fn locals_for<'a>(
    above: Option<&'a Above>,
    rows: &[Row],
    row: usize,
    c: &Construction,
    text: &str,
) -> Cow<'a, Locals> {
    let known = above.filter(|above| !above.reads_differently(text));
    match known.and_then(|above| above.locals(rows, row, c)) {
        Some(locals) => {
            debug_assert_eq!(
                super::parse::parse_input(text, locals.context()),
                super::parse::parse_input(text, locals_before(rows, row, c).context()),
                "rad {row}: `{text}` leses ulikt med de huskede navnene"
            );
            Cow::Borrowed(locals)
        }
        None => {
            #[cfg(test)]
            FULL_READS.set(FULL_READS.get() + 1);
            Cow::Owned(locals_before(rows, row, c))
        }
    }
}

// Gangene [`locals_for`] tolket alle radene over, så en test kan se at det huskede ble brukt.
#[cfg(test)]
thread_local!(pub(crate) static FULL_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

/// Kilden i grafikken til rad `row`, med det raden ser av radene over (`locals`) fra
/// gjennomgangen som regnet den ut: som [`super::graphics_source_over`], men for en rad midt i
/// (E10: under draing regnes bare noen få rader midt i dokumentet ut på nytt).
pub(crate) fn graphics_source_seen(
    above: &Above,
    locals: &Locals,
    rows: &[Row],
    row: usize,
    c: &Construction,
) -> Result<setika_expr::Expr, setika_geo::GeoError> {
    let known = super::source::Known { locals, above };
    super::source::graphics_source_with(Some(known), rows, row, c)
}

#[cfg(test)]
mod tests {
    use super::{TRIED, Variables, reads_before_paren};

    #[test]
    fn a_name_before_a_parenthesis_is_found_in_every_spelling() {
        let names = Variables::new(["w", "P_1", "α"].map(str::to_owned));
        for text in
            ["w(2)", "w (2)", "3 aw(2)", "P_{1}(3)", "P_1 (3)", "α(1)", "w'(1)", "$1 + 2", "\\w"]
        {
            assert!(reads_before_paren(text, &names), "{text}");
        }
        for text in ["w + 1", "w*(2)", "f(w)", "P_2(3)", "(w)", "Sum(j; j, 1, 10)"] {
            assert!(!reads_before_paren(text, &names), "{text}");
        }
        let letters = Variables::new(["u", "m", "s"].map(str::to_owned));
        assert!(!reads_before_paren("Sum(j; j, 1, 3) + Løs(x = 1) + sin(1)", &letters));
        assert!(reads_before_paren("um(2)", &letters));
        assert!(!reads_before_paren("w(2)", &Variables::default()));
    }

    /// Et langt ord foran `(` prøves bare med lengdene navnene har, ikke med alle delstrenger
    /// (5000 tegn ga 12,5 millioner strenger).
    #[test]
    fn a_long_word_is_tried_only_with_the_lengths_of_the_names() {
        let names = Variables::new(["b", "cd"].map(str::to_owned));
        let text = format!("{}(2)", "a".repeat(5000));
        TRIED.set(0);
        assert!(!reads_before_paren(&text, &names));
        assert!(TRIED.get() <= 2 * 5000, "{}", TRIED.get());
        assert!(reads_before_paren(&format!("{}cd(2)", "a".repeat(5000)), &names));
    }
}
