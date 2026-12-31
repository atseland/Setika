//! LaTeX-inngangen mot korpuset fra MathLive-spiken og mot parserens testinndata.
//!
//! Korpuset (`data/mathlive-corpus.json`) er en uendret kopi av `ui/src/cas/mathlive-corpus.json`
//! fra grenen `t3/mathlive-cas-spike`: dagens tekst og LaTeX-en MathLive 0.111.4 ga for den.

use setika_expr::{Expr, ParseContext, ParseError, input_latex, latex_to_input, parse};

fn corpus() -> Vec<serde_json::Value> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/mathlive-corpus.json");
    let text = std::fs::read_to_string(path).unwrap();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    json["entries"].as_array().unwrap().clone()
}

/// Lest som CAS-raden leser: det samme uttrykket, eller den samme feilkoden.
fn reading(text: &str) -> Result<Expr, String> {
    parse(text).map_err(|ParseError { message, .. }| message.code.to_string())
}

fn from_latex(latex: &str) -> Result<Expr, String> {
    let text = latex_to_input(latex).map_err(|e| e.message.code.to_string())?;
    reading(&text)
}

#[test]
fn the_corpus_reads_as_the_text_it_was_typed_from() {
    for entry in corpus() {
        let text = entry["text"].as_str().unwrap();
        let latex = entry["latex"].as_str().unwrap();
        let faithful = entry["faithful"].as_bool() != Some(false);
        // Spikens fasit med piltaster der vanlig tasting ga annen struktur.
        let nav = entry["navLatex"].as_str();
        match text {
            // MathLive satte resten i nevneren: 1/(3+1/4).
            "1/3+1/4" => assert_eq!(from_latex(latex), reading("1/(3+1/4)"), "{text}"),
            // Eksponenten tok med `+1`.
            "x^n+1" => assert_eq!(from_latex(latex), reading("x^(n+1)"), "{text}"),
            // `)` havnet i eksponenten, og mellomrom hoppet ut midt i parentesen: ubalansert.
            "Integral(x^x)" | "2^(n + 1)" => {
                assert_eq!(from_latex(latex), Err("latex.unbalanced".into()), "{text}");
                if let Some(nav) = nav {
                    assert_eq!(from_latex(nav), reading("2^(n+1)"), "{text}");
                }
            }
            // Testartefakt i spiken (`|` tastet som Shift+Backslash); `navLatex` er riktig.
            "|x - 2| < 3" => assert_eq!(from_latex(nav.unwrap()), reading(text), "{text}"),
            _ => {
                assert!(faithful, "{text}: ukjent rad som ikke er trofast");
                assert_eq!(from_latex(latex), reading(text), "{text}: {latex}");
                if let Some(nav) = nav {
                    assert_eq!(from_latex(nav), reading(text), "{text}: {nav}");
                }
            }
        }
    }
}

#[test]
fn the_corpus_keeps_what_the_student_wrote() {
    for (latex, want) in [
        (r"Ærlig:=3", "Ærlig:=3"),
        (r"0,5+1,25", "0,5+1,25"),
        (r"0{,}5+1{,}25", "0,5+1,25"),
        (r"Løs(x^2=4)", "Løs(x^2=4)"),
        (r"Faktoriser(x^2-4)", "Faktoriser(x^2-4)"),
        (r"f^{\prime}(x)", "f'(x)"),
        (r"\frac13+\frac14", "1/3+1/4"),
        (r"x^{(n+1)}", "x^((n+1))"),
        (r"lengde\cdot bredde", "lengde·bredde"),
        (r"\$1+1", "$1+1"),
        (r"l=\lbrace4,4,9\rbrace", "l={4,4,9}"),
        (r"a==3", "a==3"),
        (r"x>=1", "x>=1"),
        (r"P(X\le3)", "P(X≤3)"),
    ] {
        assert_eq!(latex_to_input(latex).unwrap(), want, "{latex}");
    }
}

#[test]
fn latex_commands_become_todays_syntax() {
    for (latex, want) in [
        (r"\frac{a}{b}", "a/b"),
        (r"\frac{x+1}{x-1}", "(x+1)/(x-1)"),
        (r"x^2", "x^2"),
        (r"x^{-1}", "x^(-1)"),
        (r"a_1+a_{12}+a_{ij}", "a_1+a_12+a_{ij}"),
        (r"f'(x)", "f'(x)"),
        (r"f^{\prime\prime}(x)", "f''(x)"),
        // MathLive legger potensen i samme eksponent (#255).
        (r"f^{\prime2}(3)", "f'^2(3)"),
        (r"f^{\prime\prime n}", "f''^n"),
        (r"\sqrt8", "sqrt(8)"),
        (r"\sqrt{x+1}", "sqrt(x+1)"),
        (r"\sqrt[3]{x}", "nroot(x, 3)"),
        (r"\surd8", "√8"),
        (r"\{1,2\}", "{1,2}"),
        (r"\left(x+1\right)^2", "(x+1)^2"),
        (r"\left|x-2\right|", "|x-2|"),
        (r"2\cdot3\times4", "2·3×4"),
        (r"x\le1\ge2\ne3", "x≤1≥2≠3"),
        (r"x\approx1", "x≈1"),
        (r"2\pi r", "2πr"),
        (r"\mathrm{e}^x", "e^x"),
        (r"\sin(x)+\ln x", "sin(x)+ln x"),
        (r"a\sin(x)", "a sin(x)"),
        (r"\operatorname{Løs}(x=1)", "Løs(x=1)"),
        (r"\mathrm{høyde}\cdot2", "høyde·2"),
        (r"\text{lengde}", "lengde"),
        (r"\text{Løs(x\textasciicircum{}2 = }", "Løs(x^2 ="),
        (r"\text{a\_b\{c\}\textbackslash{}\textasciitilde{}}", r"a_b{c}\~"),
        (r"a\,b\;c~d\ e", "a b c d e"),
        (r"a:=3", "a:=3"),
        (r"\alpha+\varphi", "α+φ"),
        (r"\infty", "∞"),
    ] {
        assert_eq!(latex_to_input(latex).unwrap(), want, "{latex}");
    }
}

#[test]
fn a_fraction_next_to_something_keeps_its_own_parentheses() {
    let same = |latex: &str, text: &str| {
        assert_eq!(from_latex(latex), reading(text), "{latex}");
    };
    // `\frac123` er (1/2)*3.
    same(r"\frac123", "(1/2)*3");
    same(r"\sqrt81", "sqrt(8)*1");
    // Brøken etter et navn er ikke et kall, og etter `\cdot` hører den ikke til venstre.
    same(r"f\frac12", "f*(1/2)");
    same(r"2\cdot\frac13", "2*(1/3)");
    same(r"-\frac12", "-(1/2)");
    same(r"\frac12x", "(1/2)*x");
    same(r"a-\frac{b}{c}", "a-b/c");
    same(r"\frac{1}{2}^2", "(1/2)^2");
}

#[test]
fn broken_or_unknown_latex_is_an_error() {
    let code = |latex: &str| latex_to_input(latex).map_err(|e| e.message.code.to_string());
    for latex in [r"x^{x)}", r"2^{(n}+1)", r"\frac{(}{2}", r"x}", r"{x"] {
        assert_eq!(code(latex), Err("latex.unbalanced".into()), "{latex}");
    }
    for latex in [r"\int x", r"\overrightarrow{AB}", r"\pm1"] {
        assert_eq!(code(latex), Err("latex.unknownCommand".into()), "{latex}");
    }
    for latex in [r"\frac{1}{}", r"x^", r"\placeholder{}"] {
        assert_eq!(code(latex), Err("latex.incomplete".into()), "{latex}");
    }
    // Feltet tar et siffer rett etter hoppet ut av eksponenten inn igjen (D101), så `3^14` her er
    // et siffer skrevet etter at eleven gikk ut med pil eller klikk, eller innlimt LaTeX. Hva eleven
    // mente, gjettes ikke (#60).
    for latex in [r"3^14", r"2^0.5", r"x^23", r"7^12+1", r"3^1{4}", r"f(x):=2^0.5x"] {
        assert_eq!(code(latex), Err("latex.exponentDigit".into()), "{latex}");
    }
    // Med klammer, en bokstav, et regnetegn eller luft etter er eksponenten det som står.
    for (latex, want) in [
        (r"3^{14}", "3^14"),
        (r"2^{0.5}", "2^0.5"),
        (r"x^2+1", "x^2+1"),
        (r"x^{14}", "x^14"),
        (r"e^{x}", "e^x"),
        (r"x^2y", "x^(2)y"),
        (r"3^1\,4", "3^1 4"),
        (r"x^n2", "x^(n)·2"),
    ] {
        assert_eq!(code(latex), Ok(want.into()), "{latex}");
    }
    // Det mattefeltet lager når eleven taster `3^14`, `2^1.5`, `x^2+1`, `5^(11)+2`, `(x+1)^(2)` og
    // `e^(x+1)-1` ett tegn om gangen (#60, D101 og D92; `ui/e2e/mattefelt.test.mjs`). Den doble
    // parentesen er samme uttrykk.
    for (latex, want) in [
        (r"3^{14}", "3^14"),
        (r"2^{1.5}", "2^1.5"),
        (r"x^2+1", "x^2+1"),
        (r"5^{(11)}+2", "5^((11))+2"),
        (r"(x+1)^{(2)}", "(x+1)^((2))"),
        (r"e^{(x+1)}-1", "e^((x+1))-1"),
    ] {
        assert_eq!(code(latex), Ok(want.into()), "{latex}");
    }
    // Ubalanse på øverste nivå er parserens sak.
    assert_eq!(code("(x+1"), Ok("(x+1".into()));
}

/// Inndata som ikke kan leses, og som derfor ikke får redigerbar LaTeX, med grunn.
const NOT_READABLE: &[&str] = &[];

fn round_trip(text: &str, ctx: &ParseContext) -> Result<(), String> {
    let Ok(expr) = setika_expr::parse_with(text, ctx) else { return Ok(()) };
    let latex = input_latex(text, ctx).ok_or_else(|| {
        let latex = setika_expr::to_input_latex(&expr, text, false);
        format!("{text}: ingen redigerbar LaTeX ({latex} → {:?})", latex_to_input(&latex))
    })?;
    let back = latex_to_input(&latex).map_err(|e| format!("{text}: {e}"))?;
    if setika_expr::parse_with(&back, ctx).ok() != Some(expr) {
        return Err(format!("{text}: {latex} → {back}"));
    }
    // `:=` forblir `:=`.
    if text.contains(":=") != back.contains(":=") {
        return Err(format!("{text}: `:=` ble ikke beholdt ({back})"));
    }
    Ok(())
}

#[test]
fn text_survives_the_trip_through_editable_latex() {
    let inputs = include_str!("data/parser-inputs.txt");
    let corpus = corpus();
    let texts = corpus
        .iter()
        .map(|e| e["text"].as_str().unwrap())
        .chain(inputs.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()));
    let ctx = ParseContext::default();
    let failures: Vec<String> = texts
        .filter(|t| !NOT_READABLE.contains(t))
        .filter_map(|t| round_trip(t, &ctx).err())
        .collect();
    assert!(failures.is_empty(), "{} feil:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn editable_latex_looks_like_what_mathlive_writes() {
    let ctx = ParseContext::default();
    for (text, want) in [
        ("a := 5", "a:=5"),
        ("a = 5", "a=5"),
        ("a == 3", "a==3"),
        ("k: x^2 + y^2 = 4", "k:x^{2}+y^{2}=4"),
        ("1/3 + 1/4", r"\frac{1}{3}+\frac{1}{4}"),
        ("x^(n+1)", "x^{n+1}"),
        ("2x + 1 = 7", "2x+1=7"),
        ("sqrt(8)", r"\sqrt{8}"),
        ("|x - 2| < 3", r"\left|x-2\right|<3"),
        ("Løs(x^2 = 4)", "Løs(x^{2}=4)"),
        ("f'(x)", r"f^{\prime}(x)"),
        ("pi r^2", r"\pi\,r^{2}"),
        ("Løs(E = 1/2 m*v^2; v)", r"Løs\left(E=\frac{1}{2}m\cdot v^{2};v\right)"),
        ("l = {4, 4, 9}", r"l=\lbrace 4,4,9\rbrace"),
        ("sin(x)^2", r"\sin(x)^{2}"),
        ("e^x", r"\mathrm{e}^{x}"),
        // `Følge` blir stående, og standarden `n >= 1` vises ikke når den ikke er skrevet (D398).
        ("a(n) := Følge(2n + 1)", "a(n):=Følge(2n+1)"),
        ("a(n) := Følge(2n + 1; n >= 0)", r"a(n):=Følge(2n+1;n\ge 0)"),
    ] {
        assert_eq!(input_latex(text, &ctx).as_deref(), Some(want), "{text}");
    }
    // En tekst som ikke kan leses, har ingen redigerbar LaTeX.
    assert_eq!(input_latex("0,5 + 1,25", &ctx), None);
}
#[test]
fn defined_names_decide_how_products_are_written() {
    let mut ctx = ParseContext::new();
    let before = input_latex("a b", &ctx).unwrap();
    assert_eq!(before, r"a\,b");
    assert_eq!(latex_to_input(&before).unwrap(), "a b");
    for name in ["ab", "lengde", "bredde", "høyde"] {
        ctx.define_variable(name);
    }
    for (text, want) in [
        // `ab` er et navn, så a·b må stå med luft.
        ("a b", r"a\,b"),
        ("ab", "ab"),
        ("lengde · bredde", r"lengde\cdot bredde"),
        ("2høyde", "2høyde"),
    ] {
        assert_eq!(input_latex(text, &ctx).as_deref(), Some(want), "{text}");
        round_trip(text, &ctx).unwrap();
    }
}

/// T10: et skrevet gangetegn står som `\cdot` (·) i feltet, også med luft rundt, og `\cdot` fra
/// feltet (tasten `*`) leses som gange. Teksten som lagres og kopieres, er den samme.
#[test]
fn a_written_times_sign_is_a_dot_in_the_field_and_back() {
    let ctx = ParseContext::new();
    for (text, want) in [("A * B", r"A\cdot B"), ("A*B", r"A\cdot B"), ("u * v", r"u\cdot v")] {
        assert_eq!(input_latex(text, &ctx).as_deref(), Some(want), "{text}");
        round_trip(text, &ctx).unwrap();
    }
    // Tall ganger navn og navn inntil hverandre står fortsatt uten tegn.
    assert_eq!(input_latex("2 * x", &ctx).as_deref(), Some("2x"));
    assert_eq!(input_latex("a b", &ctx).as_deref(), Some(r"a\,b"));
    // Prikken fra feltet er gange; teksten raden lagrer, har prikken (`A·B`).
    assert_eq!(latex_to_input(r"A\cdot B").unwrap(), "A·B");
    assert_eq!(input_latex("A·B", &ctx).as_deref(), Some(r"A\cdot B"));
    assert_eq!(parse(&latex_to_input(r"A\cdot B").unwrap()).unwrap(), parse("A * B").unwrap());
}

/// LaTeX programmet selv lager (lagret rad, klikk på svar, `$n`, innlimt tekst) treffer aldri
/// `latex.exponentDigit`, heller ikke når MathLive skriver `^{2}` om til `^2` (#60).
#[test]
fn editable_latex_never_has_a_digit_after_a_one_digit_exponent() {
    let inputs = include_str!("data/parser-inputs.txt");
    let corpus = corpus();
    let texts = corpus
        .iter()
        .map(|e| e["text"].as_str().unwrap())
        .chain(inputs.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()))
        .chain(["3^14", "2^0.5", "5^(11)+2", "x^2*3", "2^3*10^2", "1.5*10^5"]);
    let ctx = ParseContext::default();
    let mut failures = Vec::new();
    for text in texts {
        let Some(latex) = input_latex(text, &ctx) else { continue };
        // MathLive tar bort klammene rundt én bit: `^{2}` blir `^2`.
        let mut bare = String::new();
        let mut rest = latex.as_str();
        while let Some(at) = rest.find("^{") {
            bare.push_str(&rest[..at]);
            let after = &rest[at + 2..];
            let mut chars = after.chars();
            match (chars.next(), chars.next()) {
                (Some(d), Some('}')) if d.is_ascii_digit() => {
                    bare.push('^');
                    bare.push(d);
                    rest = &after[2..];
                }
                _ => {
                    bare.push_str("^{");
                    rest = after;
                }
            }
        }
        bare.push_str(rest);
        for l in [&latex, &bare] {
            if let Err(e) = latex_to_input(l)
                && e.message.code == "latex.exponentDigit"
            {
                failures.push(format!("{text}: {l}"));
            }
        }
    }
    assert!(failures.is_empty(), "{} feil:\n{}", failures.len(), failures.join("\n"));
}
