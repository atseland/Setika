//! LaTeX-inngangen: CAS-feltet (MathLive) gir LaTeX, og motoren gjør den om til dagens
//! tekstsyntaks før den leses med [`crate::parse`]. Filer og angre lagrer fortsatt teksten.
//!
//! * [`latex_to_input`]: LaTeX fra feltet til tekst. Oversetter bare; parseren avgjør resten.
//! * [`to_input_latex`]: et uttrykk som LaTeX feltet kan redigere (ikke visnings-LaTeX-en).
//! * [`input_latex`]: teksten til en rad som redigerbar LaTeX, bare når rundturen gir det samme
//!   uttrykket tilbake. Ellers `None`, så feltet aldri får noe som betyr noe annet.
//!
//! ```
//! use skolecas_expr::{ParseContext, input_latex, latex_to_input};
//! assert_eq!(latex_to_input(r"\frac13+\frac14").unwrap(), "1/3+1/4");
//! assert_eq!(latex_to_input(r"x^{n+1}").unwrap(), "x^(n+1)");
//! let latex = input_latex("a := 1/2", &ParseContext::default()).unwrap();
//! assert_eq!(latex, r"a:=\frac{1}{2}");
//! ```

mod read;
mod write;

pub use read::latex_to_input;
pub use write::to_input_latex;

use crate::{Expr, ParseContext, parse_with};

/// Teksten `src` som redigerbar LaTeX, lest med navnene i `ctx`. `None` når teksten ikke kan
/// leses, eller når LaTeX-en ikke gir det samme uttrykket tilbake.
pub fn input_latex(src: &str, ctx: &ParseContext) -> Option<String> {
    let expr = parse_with(src, ctx).ok()?;
    editable_latex(&expr, src, |latex| {
        let back = latex_to_input(&latex).ok()?;
        (parse_with(&back, ctx).ok()? == expr).then_some(latex)
    })
}

/// Den første redigerbare LaTeX-en for `expr` som `accept` godtar: først med navn inntil
/// hverandre, så med luft. `accept` leser LaTeX-en tilbake og sammenligner, og kan skrive den om
/// (`$n`) før den gis tilbake.
pub fn editable_latex(
    expr: &Expr,
    src: &str,
    accept: impl Fn(String) -> Option<String>,
) -> Option<String> {
    [true, false].into_iter().find_map(|tight| accept(to_input_latex(expr, src, tight)))
}
