//! A8: ett navn, én betydning. `Sum`, `Produkt`, `Min`, `Maks`, `Snitt`, `Median`, `Standardavvik`,
//! `Varians`, `Antall` og kvartilene gir samme svar i en CAS-rad, en navngitt rad og kalkulatoren,
//! enten leddene står som argumenter, i en liste eller i et navn, og uansett store og små
//! bokstaver.

use crate::common::eval;
use setika_api::{CalcResult, CasMode, CasResult, InputResult, Session};
use setika_expr::{EmptyEnv, eval_f64, parse};

/// Navnet, og svaret for leddene 4, 2, 9.
fn expected() -> Vec<(&'static str, f64)> {
    let var = 13.0;
    let var_p = 26.0 / 3.0;
    vec![
        ("Sum", 15.0),
        ("Produkt", 72.0),
        ("Min", 2.0),
        ("Maks", 9.0),
        ("Snitt", 5.0),
        ("Median", 4.0),
        ("Standardavvik", f64::sqrt(var_p)),
        ("UtvalgStandardavvik", f64::sqrt(var)),
        ("Varians", var_p),
        ("VariansUtvalg", var),
        ("Antall", 3.0),
        ("Kvartil1", 2.0),
        ("Kvartil3", 9.0),
        ("Variasjonsbredde", 7.0),
        ("Range", 7.0),
        ("Variasjonsbreidd", 7.0),
        // Engelske og små skrivemåter.
        ("sum", 15.0),
        ("product", 72.0),
        ("Product", 72.0),
        ("min", 2.0),
        ("max", 9.0),
        ("Max", 9.0),
        ("mean", 5.0),
        ("Mean", 5.0),
        ("median", 4.0),
        ("Stdev", f64::sqrt(var_p)),
        ("SampleSD", f64::sqrt(var)),
        ("Variance", var_p),
        ("SampleVariance", var),
        ("Count", 3.0),
        ("Quartile1", 2.0),
        ("Quartile3", 9.0),
    ]
}

fn number(text: &str) -> f64 {
    let expr = parse(text).unwrap_or_else(|e| panic!("«{text}»: {e:?}"));
    eval_f64(&expr, &EmptyEnv).unwrap_or_else(|e| panic!("«{text}»: {e:?}"))
}

fn cas(s: &mut Session, line: &str) -> String {
    cas_at(s, 1, line)
}

fn cas_at(s: &mut Session, row: usize, line: &str) -> String {
    match s.cas_eval(row, line, CasMode::Exact) {
        CasResult::Ok { row } => match (row.output, row.error) {
            (Some(o), _) => o.text,
            (None, e) => format!("FEIL {}", e.map(|e| e.code).unwrap_or_default()),
        },
        other => format!("FEIL {other:?}"),
    }
}

fn named_row(s: &mut Session, line: &str) -> String {
    match eval(s, &format!("r = {line}")) {
        InputResult::Ok { object } => match (object.exact_value, object.decimal_value) {
            (Some(v), _) | (None, Some(v)) => v.text,
            _ => format!("FEIL uten verdi: {}", object.text),
        },
        InputResult::Error { error, .. } => format!("FEIL {}", error.code),
    }
}

fn calculator(s: &Session, line: &str) -> String {
    match s.calculate(line, &[]) {
        CalcResult::Ok { answer } => answer.exact.text,
        CalcResult::Error { error, .. } => format!("FEIL {}", error.code),
    }
}

/// Svaret fra alle tre flatene som tall; panikk med forklaring hvis en av dem ikke svarer.
fn on_all_surfaces(line: &str) -> [f64; 3] {
    let mut s = crate::common::ten_digits();
    let answers = [cas(&mut s, line), named_row(&mut s, line), calculator(&s, line)];
    let mut out = [0.0; 3];
    for (i, text) in answers.iter().enumerate() {
        assert!(!text.starts_with("FEIL"), "{line}: flate {i} ga {text} (alle: {answers:?})");
        out[i] = number(text);
    }
    out
}

#[test]
fn a_name_means_the_same_in_a_plain_row_a_named_row_and_the_calculator() {
    for (name, want) in expected() {
        for call in [
            format!("{name}(4, 2, 9)"),
            format!("{name}({{4, 2, 9}})"),
            format!("{}(4, 2, 9)", name.to_lowercase()),
            format!("{}({{4, 2, 9}})", name.to_lowercase()),
        ]
        .into_iter()
        // Navn med siffer (`Kvartil1`) kjennes bare slik de er registrert: `kvartil1` er et eget
        // navn, som `r2`.
        .filter(|call| call.starts_with(name) || !name.ends_with(char::is_numeric))
        {
            for (surface, got) in on_all_surfaces(&call).into_iter().enumerate() {
                assert!(
                    (got - want).abs() < 1e-9,
                    "{call}: flate {surface} ga {got}, ventet {want}"
                );
            }
        }
    }
}

#[test]
fn a_name_given_a_named_list_agrees_with_the_listed_terms() {
    for (name, want) in expected() {
        let mut s = crate::common::ten_digits();
        assert!(matches!(eval(&mut s, "l = {4, 2, 9}"), InputResult::Ok { .. }));
        let call = format!("{name}(l)");
        // Kalkulatoren kjenner ikke listene i dokumentet.
        for text in [cas_at(&mut s, 2, &call), named_row(&mut s, &call)] {
            assert!(!text.starts_with("FEIL"), "{call}: {text}");
            assert!((number(&text) - want).abs() < 1e-9, "{call}: {text}");
        }
    }
}

#[test]
fn series_keep_their_form_and_sums_of_terms_are_exact() {
    let mut s = crate::common::ten_digits();
    assert_eq!(cas(&mut s, "Sum(k^2; k, 1, 10)"), "385");
    assert_eq!(calculator(&s, "Sum(k^2; k, 1, 10)"), "385");
    assert_eq!(named_row(&mut s, "Sum(k^2; k, 1, 10)"), "385");
    let closed = cas(&mut s, "Sum(k; k, 1, n)");
    assert_eq!(closed, "n*(n + 1)/2");
    assert_eq!(calculator(&s, "Sum(k; k, 1, n)"), closed);
    assert_eq!(cas(&mut s, "Produkt(k; k, 1, 5)"), "120");
    // Eksakte svar der leddene er eksakte.
    assert_eq!(cas(&mut s, "Snitt(1, 2, 4)"), "7/3");
    assert_eq!(calculator(&s, "Snitt(1, 2, 4)"), "7/3");
    assert_eq!(cas(&mut s, "Standardavvik(1, 2, 3, 4)"), "sqrt(5)/2");
    // Små bokstaver og symboler: funksjonen `max` står uregnet når leddene ikke er tall.
    assert_eq!(cas(&mut s, "max(x, 1)"), "max(x, 1)");
    // Raden skrives om til noe grafikken ikke tegner: `f` fra raden før står igjen og hører ikke
    // til denne raden, så svaret får ikke navnet.
    assert_eq!(cas(&mut s, "Sum(a, b, c)"), "a + b + c");
}

#[test]
fn the_wrong_form_is_an_error_with_the_right_spelling() {
    for name in ["Maks", "Min", "Snitt", "Median", "Kvartil1", "Variasjonsbredde", "Standardavvik"]
    {
        let line = format!("{name}(x^2, x, 0, 2)");
        let mut s = crate::common::ten_digits();
        let texts = [cas(&mut s, &line), named_row(&mut s, &line), calculator(&s, &line)];
        match name {
            // `Maks` og `Min` med flere ledd er funksjonen max og min i CAS, kalkulatoren og
            // grafikkfeltet (D52, #136, #153).
            "Maks" | "Min" => {
                let function =
                    format!("{}(x^2, x, 0, 2)", if name == "Maks" { "max" } else { "min" });
                assert_eq!(texts, [&function; 3].map(String::clone), "{line}");
            }
            _ => assert_eq!(texts, ["FEIL list.summaryForm"; 3].map(str::to_owned), "{line}"),
        }
        let line = format!("{name}()");
        let mut s = crate::common::ten_digits();
        for text in [cas(&mut s, &line), named_row(&mut s, &line), calculator(&s, &line)] {
            assert_eq!(text, "FEIL list.summaryEmpty", "{line}");
        }
    }
}

#[test]
fn length_is_geometric_and_the_count_of_a_list_is_count() {
    let mut s = crate::common::ten_digits();
    for (written, count) in [("Antall({4, 2, 9})", "3"), ("Count({4, 2, 9})", "3")] {
        assert_eq!(cas(&mut s, written), count);
    }
    assert!(matches!(eval(&mut s, "A = (0, 0)"), InputResult::Ok { .. }));
    assert!(matches!(eval(&mut s, "B = (3, 4)"), InputResult::Ok { .. }));
    assert_eq!(named_row(&mut s, "Lengde(Vektor(A, B))"), "5");
    assert!(named_row(&mut s, "Lengde({4, 2, 9})").starts_with("FEIL"));
}

#[test]
fn the_median_of_a_triangle_is_not_the_median_of_numbers() {
    let mut s = crate::common::ten_digits();
    for p in ["A = (0, 0)", "B = (4, 0)", "C = (1, 3)"] {
        assert!(matches!(eval(&mut s, p), InputResult::Ok { .. }));
    }
    assert!(matches!(eval(&mut s, "m = Medianlinje(A, B, C)"), InputResult::Ok { .. }));
    assert!(matches!(eval(&mut s, "n = Median(A, B, C)"), InputResult::Error { .. }));
}

/// Navn som er funksjon, kommando og regnearkfunksjon på én gang, med tallargumenter. Hver rad gir
/// samme verdi i CAS-raden, den navngitte raden, kalkulatoren og regnearket (regnearket viser
/// avrundet, så det sammenlignes med toleranse). Symbolske argumenter til `Sum` er E43 og
/// prøves ikke her.
const SHARED: &[&str] = &[
    "Median(4, 2, 9)",
    "median(4, 2, 9, 7)",
    "Median({1, 5, 6, 10})",
    "Variance(4, 2, 9)",
    "VariansUtvalg(4, 2, 9)",
    "Standardavvik(4, 2, 9)",
    "standardavvik(1, 2, 3, 4)",
    "UtvalgStandardavvik(4, 2, 9)",
    "Kvartil1(4, 2, 9, 7, 1)",
    "Kvartil3(4, 2, 9, 7, 1)",
    "Kvartil1({3, 7, 8, 5, 12, 14, 21, 13, 18})",
    "Kvartil3({3, 7, 8, 5, 12, 14, 21, 13, 18})",
    "Min(4, 2, 9)",
    "min(-1.5, 3, 0)",
    "Maks(4, 2, 9)",
    "max(-1.5, 3, 0)",
    "Sum(4, 2, 9)",
    "sum(1.5, 2.5, -1)",
    "Sum({1, 2, 3, 4})",
    "Produkt(4, 2, 9)",
    "Snitt(1, 2, 4)",
    "Antall(4, 2, 9)",
    "Abs(-3)",
    "abs(-7/2)",
    "abs(2.5)",
    "Sqrt(16)",
    "sqrt(2)",
    "sqrt(1/4)",
];

fn sheet(s: &mut Session, line: &str) -> String {
    match s.sheet_set("A1", &format!("={line}")) {
        Ok(()) => s.sheet_cell("A1").map_or_else(|e| format!("FEIL {}", e.code), |c| c.text),
        Err(e) => format!("FEIL {}", e.code),
    }
}

#[test]
fn a_shared_name_gives_one_value_in_every_entry_point() {
    let mut differ = Vec::new();
    for line in SHARED {
        let mut s = crate::common::ten_digits();
        let answers = [
            ("CAS-rad", cas(&mut s, line)),
            ("navngitt rad", named_row(&mut s, line)),
            ("kalkulator", calculator(&s, line)),
            ("regneark", sheet(&mut s, line)),
        ];
        let values: Vec<_> = answers
            .iter()
            .map(|(surface, text)| {
                assert!(!text.starts_with("FEIL"), "{line}: {surface} ga {text}");
                (*surface, number(text))
            })
            .collect();
        let first = values[0].1;
        if values.iter().any(|(_, v)| (v - first).abs() > 1e-8 * first.abs().max(1.0)) {
            differ.push(format!("{line}: {answers:?}"));
        }
    }
    assert!(differ.is_empty(), "ulike svar:\n{}", differ.join("\n"));
}

/// `Varians` i CAS deler på n, `VARIANS` i regnearket på n − 1 som i norsk Excel, og `VARIANS.P`
/// i regnearket er CAS-ens `Varians` (eierens valg 2026-12-24, #131). Det samme for `Stdav` og
/// `STDAV` (#107).
#[test]
fn variance_and_stdav_divide_by_n_in_cas_and_by_n_minus_1_in_the_sheet() {
    let mut s = crate::common::ten_digits();
    // 1, 2, 3, 4: summen av kvadrerte avvik er 5.
    for line in ["Varians(1, 2, 3, 4)", "varians(1, 2, 3, 4)"] {
        assert_eq!(cas(&mut s, line), "5/4", "{line}");
        assert_eq!(calculator(&s, line), "5/4", "{line}");
    }
    // Regnearket viser avrundet.
    for (line, want) in [
        ("VARIANS(1, 2, 3, 4)", 5.0 / 3.0),
        ("Varians(1, 2, 3, 4)", 5.0 / 3.0),
        ("VARIANS.P(1, 2, 3, 4)", 1.25),
        ("STDAV(1, 2, 3, 4)", (5.0f64 / 3.0).sqrt()),
    ] {
        let found = number(&sheet(&mut s, line));
        assert!((found - want).abs() < 1e-8, "{line}: {found}");
    }
}

/// Hjelpeeksemplene til de delte navnene (uten oppsett) gir samme verdi i CAS-raden og kalkulatoren.
#[test]
fn the_help_examples_of_shared_names_agree_between_the_cas_row_and_the_calculator() {
    use setika_api::Language;
    use setika_api::commands_help::command_help;
    let mut tried = 0;
    let mut differ = Vec::new();
    for name in [
        "Median",
        "Varians",
        "Standardavvik",
        "Kvartil1",
        "Kvartil3",
        "Variasjonsbredde",
        "Min",
        "Maks",
        "Sum",
        "Produkt",
        "Snitt",
        "Antall",
        "Abs",
        "Sqrt",
    ] {
        for help in command_help(name, Language::Nb) {
            // Eksempler bare for regnearket (`VARIANS.P(…)`) står ikke i CAS-raden.
            let in_cas = |e: &&setika_api::commands_help::ExampleDto| {
                e.fields.contains(&setika_api::commands_help::Field::Cas)
            };
            for example in help.examples.iter().filter(|e| e.setup.is_empty()).filter(in_cas) {
                let mut s = crate::common::ten_digits();
                let (row, calc) = (cas(&mut s, &example.line), calculator(&s, &example.line));
                tried += 1;
                if row.starts_with("FEIL") || calc.starts_with("FEIL") || row != calc {
                    differ.push(format!("{}: CAS {row}, kalkulator {calc}", example.line));
                }
            }
        }
    }
    assert!(tried > 5, "fant for få eksempler ({tried})");
    assert!(differ.is_empty(), "ulike svar:\n{}", differ.join("\n"));
}

/// `IntegralMellom` gir samme tall på en vanlig rad, en navngitt rad og i kalkulatoren (#20).
#[test]
fn integral_between_is_the_same_on_all_surfaces() {
    for answer in on_all_surfaces("IntegralMellom(x + 2, x^2; -1, 2)") {
        assert!((answer - 4.5).abs() < 1e-9, "{answer}");
    }
}

/// `erf` gir tallet i kalkulatoren og på en navngitt rad, og en funksjon med graf (#20).
#[test]
fn the_error_function_on_all_surfaces() {
    let mut s = crate::common::ten_digits();
    let near = |text: &str| (number(text) - 0.842_700_792_9).abs() < 1e-9;
    let answer = calculator(&s, "erf(1)");
    assert!(near(&answer), "kalkulatoren: {answer}");
    let answer = named_row(&mut s, "erf(1)");
    assert!(near(&answer), "navngitt rad: {answer}");
    let InputResult::Ok { object } = eval(&mut s, "f(x) = erf(x)") else { panic!("f(x) = erf(x)") };
    assert_eq!(object.kind, setika_api::ObjectKind::Function, "{object:?}");
}

/// En funksjon med definisjonsmengde i grafikken: integralet utenfor mengden og Maks med flere
/// ledd gir feil på en navngitt rad, som i CAS, og funksjoner med ulike parametre integreres i én
/// variabel (review S17 F1–F3). Kalkulatoren ser ikke dokumentets funksjoner.
#[test]
fn the_domain_and_the_variable_of_integrals_in_a_named_row() {
    let row = |line: &str| {
        let mut s = crate::common::ten_digits();
        for definition in ["f(x) = 2x, 0 <= x <= 1", "g(t) = t", "h(x) = x"] {
            let InputResult::Ok { .. } = eval(&mut s, definition) else { panic!("{definition}") };
        }
        named_row(&mut s, line)
    };
    for line in ["Integral(f; 0, 2)", "IntegralMellom(f, 0; 0, 2)", "Bytt(Maks(f(x), x); x, 3)"] {
        let answer = row(line);
        assert!(answer.starts_with("FEIL"), "{line}: {answer}");
    }
    for (line, want) in [("Integral(f; 0, 1)", 1.0), ("IntegralMellom(h, g; 0, 1)", 0.0)] {
        let answer = row(line);
        assert!((number(&answer) - want).abs() < 1e-9, "{line}: {answer}");
    }
}

/// `Invers` med et uttrykk gir det samme i CAS og i kalkulatoren, som hjelpen lover (#20).
#[test]
fn the_inverse_of_an_expression_is_the_same_in_the_calculator() {
    let mut s = crate::common::ten_digits();
    assert_eq!(cas(&mut s, "Invers(2x + 3)"), "x/2 - 3/2");
    assert_eq!(calculator(&s, "Invers(2x + 3)"), "x/2 - 3/2");
    assert_eq!(calculator(&s, "Invers(x^2)"), "FEIL fn.notOneToOne");
}

/// #138, #153: i grafikkfeltet gir `Maks` og `Min` det samme som i CAS (D52): største og minste
/// verdi av en funksjon ved navn eller kalt med variabelen, og funksjonen max og min med flere
/// ledd. Verdien følger funksjonen når den endres, og en liste er fortsatt oppsummeringen.
#[test]
fn max_and_min_of_a_function_in_the_graphics_field_are_those_of_cas() {
    let mut s = crate::common::ten_digits();
    let InputResult::Ok { .. } = eval(&mut s, "h(x) = 1 - x^2") else { panic!("h") };
    assert_eq!(named_row(&mut s, "Maks(h)"), "1");
    assert_eq!(cas_at(&mut s, 3, "Maks(h)"), "1");
    for (line, want) in [
        ("Maks(h(x))", "1"),
        ("Maks(h(t))", "1"),
        ("Min(h)", "FEIL fn.minUnbounded"),
        ("Maks(x, 1)", "max(x, 1)"),
        ("Min(x, 1)", "min(x, 1)"),
        ("Maks(h(x), 2)", "max(1 - x^2, 2)"),
        ("Maks({1, 5, 2})", "5"),
        ("Maks(2, 3)", "3"),
        ("Min(h, 0, 1)", "FEIL list.summaryInterval"),
    ] {
        let mut s = crate::common::ten_digits();
        let InputResult::Ok { .. } = eval(&mut s, "h(x) = 1 - x^2") else { panic!("h") };
        assert_eq!(named_row(&mut s, line), want, "{line}");
    }
    // Etterpå: m følger h, og en liste med samme navn er oppsummeringen igjen.
    let mut s = crate::common::ten_digits();
    let InputResult::Ok { .. } = eval(&mut s, "h(x) = 1 - x^2") else { panic!("h") };
    let InputResult::Ok { .. } = eval(&mut s, "m = Maks(h)") else { panic!("m") };
    let value = |s: &Session| {
        let o = s.objects().into_iter().find(|o| o.name.as_deref() == Some("m")).expect("m");
        o.exact_value.or(o.decimal_value).map(|v| v.text).unwrap_or_default()
    };
    assert_eq!(value(&s), "1");
    assert!(matches!(s.cas_eval(1, "h(x) := 4 - x^2", CasMode::Exact), CasResult::Ok { .. }));
    assert_eq!(value(&s), "4");
    assert!(matches!(s.cas_eval(1, "h := {2, 7, 3}", CasMode::Exact), CasResult::Ok { .. }));
    assert_eq!(value(&s), "7");
}
