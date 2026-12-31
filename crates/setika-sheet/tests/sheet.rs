use std::time::{Duration, Instant};

use setika_expr::{EmptyEnv, Env, EvalError, Expr, ParseContext};
use setika_sheet::{
    Align, CellError, CellRange, CellRef, CsvOptions, Sheet, SheetError, Value, WrittenNumber,
};

fn at(s: &str) -> CellRef {
    s.parse().unwrap()
}

fn range(s: &str) -> CellRange {
    s.parse().unwrap()
}

fn sheet(cells: &[(&str, &str)]) -> Sheet {
    let mut s = Sheet::new();
    s.set_many(cells.iter().map(|(c, v)| (at(c), *v)), &EmptyEnv);
    s
}

fn from_csv(text: &str) -> Result<Sheet, SheetError> {
    let mut sheet = Sheet::new();
    sheet.import_csv(text, at("A1"), &EmptyEnv)?;
    Ok(sheet)
}

fn num(s: &Sheet, c: &str) -> f64 {
    match s.value(at(c)) {
        Value::Number(v) => *v,
        other => panic!("{c} = {other:?} ({})", s.input(at(c))),
    }
}

fn code(s: &Sheet, c: &str) -> &'static str {
    match s.value(at(c)) {
        Value::Error(e) => e.code(),
        other => panic!("{c} = {other:?} ({})", s.input(at(c))),
    }
}

fn eval(formula: &str, data: &[(&str, &str)]) -> Value {
    let mut s = sheet(data);
    s.set(at("Z1"), formula, &EmptyEnv);
    s.value(at("Z1")).clone()
}

fn assert_number(formula: &str, data: &[(&str, &str)], expected: f64) {
    match eval(formula, data) {
        Value::Number(v) => assert!((v - expected).abs() < 1e-9, "{formula}: {v} != {expected}"),
        other => panic!("{formula}: {other:?}"),
    }
}

#[test]
fn inputs_are_classified() {
    let s = sheet(&[
        ("A1", "3.5"),
        ("A2", " -2e3 "),
        ("A3", "nan"),
        ("A4", "'12"),
        ("A5", "inf"),
        ("A6", "1,2,3"),
        ("A7", "3,5"),
    ]);
    assert_eq!(num(&s, "A1"), 3.5);
    assert_eq!(num(&s, "A2"), -2000.0);
    for (c, t) in [("A3", "nan"), ("A4", "12"), ("A5", "inf"), ("A6", "1,2,3"), ("A7", "3,5")] {
        assert_eq!(s.value(at(c)), &Value::Text(t.into()));
    }
    assert_eq!(s.input(at("A4")), "'12");
}

#[test]
fn formulas_and_incremental_updates() {
    let mut s = sheet(&[("A1", "3"), ("B1", "2"), ("C1", "=A1^2+B$1"), ("D1", "=C1*2")]);
    assert_eq!((num(&s, "C1"), num(&s, "D1")), (11.0, 22.0));
    let changed = s.set(at("A1"), "4", &EmptyEnv);
    assert_eq!(changed, vec![at("A1"), at("C1"), at("D1")]);
    assert_eq!(num(&s, "D1"), 36.0);
    s.set(at("C1"), "=B1", &EmptyEnv);
    assert_eq!(num(&s, "D1"), 4.0);
    // A1 har ikke lenger noen avhengige.
    assert_eq!(s.set(at("A1"), "9", &EmptyEnv), vec![at("A1")]);
    s.set(at("B1"), "", &EmptyEnv);
    assert_eq!(num(&s, "D1"), 0.0);
    assert_eq!(s.input(at("C1")), "=B1");
}

#[test]
fn formulas_defined_before_their_inputs() {
    let mut s = sheet(&[("B1", "=Sum(A1:A3)"), ("C1", "=AA10+1")]);
    assert_eq!((num(&s, "B1"), num(&s, "C1")), (0.0, 1.0));
    s.set(at("A2"), "5", &EmptyEnv);
    s.set(at("AA10"), "5", &EmptyEnv);
    assert_eq!((num(&s, "B1"), num(&s, "C1")), (5.0, 6.0));
}

#[test]
fn range_functions() {
    let data = [
        ("A1", "2"),
        ("A2", "4"),
        ("A3", "4"),
        ("A4", "4"),
        ("A5", "5"),
        ("A6", "5"),
        ("A7", "7"),
        ("A8", "9"),
        ("A9", "tekst"),
        ("B1", "10"),
    ];
    for (f, v) in [
        ("=Sum(A1:A10)", 40.0),
        ("=SUMMER(A1:A10; B1)", 50.0),
        ("=sum(A1, A2, 1)", 7.0),
        ("=Snitt(A1:A10)", 5.0),
        ("=Gjennomsnitt($A$1:A$8)", 5.0),
        ("=MEAN(A1 : A8)", 5.0),
        ("=Median(A1:A9)", 4.5),
        ("=Variasjonsbredde(A1:A9)", 7.0),
        ("=RANGE(A1:A9; B1)", 8.0),
        ("=variasjonsbreidd(A1)", 0.0),
        ("=Min(A1:B8)", 2.0),
        ("=max(A1:B8)", 10.0),
        ("=Maks(1, 12, A1)", 12.0),
        ("=Count(A1:A10)", 8.0),
        ("=Antall(A1:B10)", 9.0),
        ("=Stdav(A1:A8)", (32.0f64 / 7.0).sqrt()),
        ("=Standardavvik(A1:A8)", 2.0),
        ("=UtvalgStandardavvik(A1:A8)", (32.0f64 / 7.0).sqrt()),
        ("=sampleSD(A1:A8)", (32.0f64 / 7.0).sqrt()),
        ("=Variance(A1:A8)", 4.0),
        ("=VariansUtvalg(A1:A8)", 32.0 / 7.0),
        ("=SampleVariance(A1:A8)", 32.0 / 7.0),
        ("=Q1(A1:A8)", 4.0),
        ("=Q3(A1:A8)", 6.0),
        ("=kvartil3(A8:A1)", 6.0),
        ("=CountIf(A1:A9, \">4\")", 4.0),
        ("=AntallHvis(A1:A9; \">=4.5\")", 4.0),
        ("=AntallHvis(A1:A9, 4)", 3.0),
        ("=AntallHvis(A1:A9, A5)", 2.0),
        ("=AntallHvis(A1:A9, \"<>4\")", 6.0),
        ("=AntallHvis(A1:A9, \"Tekst\")", 1.0),
        ("=AntallHvis(A1:A9, x > 4)", 4.0),
        ("=AntallHvis(A1:A9, x = 4)", 3.0),
        ("=AntallHvis(A1:A9, x != 4)", 5.0),
        ("=If(A1=2, 3, 4)", 3.0),
        ("=A1=A2", 0.0),
        ("=A2=A3", 1.0),
        ("=A1<>A2", 1.0),
        ("=Hvis(A1>A2; 1; Sum(A1:A2))", 6.0),
        ("=IF(A9=\"TEKST\", 1, 0)", 1.0),
        ("=If(A10=\"\", 1, 0)", 1.0),
        ("=1+If(A1=1, 10, 20)", 21.0),
        ("=SQRT(A2)+sqrt(A8)", 5.0),
        ("=2A1 + A2(1+1)", 12.0),
        ("=A2²/A1", 8.0),
        ("=Sum(A1:A3)/Count(A1:A3)", 10.0 / 3.0),
        ("=Sum({1,2,3})", 6.0),
        ("=0.1+0.2", 0.3),
    ] {
        assert_number(f, &data, v);
    }
}

/// #107: Excel-navnene uten endelse deler på n − 1 som i Excel, `.S` er det samme, og `.P` deler
/// på n (eierens valg 2026-12-23). `VARIANS` er det norske Excel-navnet og deler også på n − 1
/// (#131). `Standardavvik` og `Variance` deler på n som i CAS.
#[test]
fn excel_spread_names_divide_like_excel() {
    // 1, 3, 3, 5: summen av kvadrerte avvik er 8, så n − 1 gir 8/3 og n gir 2.
    let data = [("A1", "1"), ("A2", "3"), ("A3", "3"), ("A4", "5")];
    let sample = 8.0 / 3.0;
    for (f, v) in [
        ("=STDAV(A1:A4)", f64::sqrt(sample)),
        ("=STDEV(A1:A4)", f64::sqrt(sample)),
        ("=stdav(A1:A4)", f64::sqrt(sample)),
        ("=STDAV.S(A1:A4)", f64::sqrt(sample)),
        ("=STDEV.S(A1:A4)", f64::sqrt(sample)),
        ("=STDAV.P(A1:A4)", f64::sqrt(2.0)),
        ("=STDEV.P(A1:A4)", f64::sqrt(2.0)),
        ("=VAR(A1:A4)", sample),
        ("=var(A1:A4)", sample),
        ("=VAR.S(A1:A4)", sample),
        ("=VAR.P(A1:A4)", 2.0),
        ("=VARIANS(A1:A4)", sample),
        ("=varians(A1:A4)", sample),
        ("=Varians(A1:A4)", sample),
        ("=VARIANS.S(A1:A4)", sample),
        ("=VARIANS.P(A1:A4)", 2.0),
        ("=Standardavvik(A1:A4)", f64::sqrt(2.0)),
        ("=Variance(A1:A4)", 2.0),
    ] {
        assert_number(f, &data, v);
    }

    // Ett tall har ikke noe utvalgsavvik; populasjonen har 0.
    let mut s = sheet(&[
        ("A1", "6"),
        ("B1", "=STDAV(A1:A3)"),
        ("B2", "=STDAV.P(A1:A3)"),
        ("B3", "=VAR(A1:A3)"),
        ("B4", "=VARIANS(A1:A3)"),
        ("B5", "=VARIANS.P(A1:A3)"),
    ]);
    assert!(matches!(s.value(at("B1")), Value::Error(_)), "{:?}", s.value(at("B1")));
    assert!(matches!(s.value(at("B3")), Value::Error(_)), "{:?}", s.value(at("B3")));
    assert!(matches!(s.value(at("B4")), Value::Error(_)), "{:?}", s.value(at("B4")));
    assert_eq!(num(&s, "B2"), 0.0);
    assert_eq!(num(&s, "B5"), 0.0);
    // Et tall til gir et utvalg; slettes det igjen, er det feil på nytt. Tomt område er feil.
    s.set(at("A2"), "8", &EmptyEnv);
    assert!((num(&s, "B1") - f64::sqrt(2.0)).abs() < 1e-12);
    assert!((num(&s, "B3") - 2.0).abs() < 1e-12);
    assert!((num(&s, "B4") - 2.0).abs() < 1e-12);
    s.clear(range("A2:A2"), &EmptyEnv);
    assert!(matches!(s.value(at("B1")), Value::Error(_)), "{:?}", s.value(at("B1")));
    s.clear(range("A1:A1"), &EmptyEnv);
    assert!(matches!(s.value(at("B2")), Value::Error(_)), "{:?}", s.value(at("B2")));
}

/// E62 (1): `Typetall`/`Mode` i regnearket følger regelen til `Typetall` i CAS. Én verdi som
/// forekommer oftest, vises; flere typetall eller ingen gir en feil som sier hva eleven kan gjøre.
#[test]
fn mode() {
    let data = [
        ("A1", "2"),
        ("A2", "4"),
        ("A3", "4"),
        ("A4", "4"),
        ("A5", "5"),
        ("A6", "tekst"),
        ("B1", "3"),
        ("B2", "1"),
        ("B3", "3"),
        ("B4", "1"),
        ("C1", "1"),
        ("C2", "2"),
        ("C3", "2"),
        ("C4", "7"),
        ("C5", "7"),
        ("C6", "0.1"),
        ("D1", "=0.1+0.2"),
        ("D2", "0.3"),
        ("D3", "1"),
        ("F1", "=1/0"),
    ];
    for (f, v) in [
        ("=Typetall(A1:A6)", 4.0),
        ("=MODE(A1:A5)", 4.0),
        ("=typetall(A1:A5; B1:B4)", 4.0),
        ("=Typetall(9)", 9.0),
        ("=Typetall(B1:B4; 3)", 3.0),
        // Avrundingsrester gjør ikke to like tall ulike.
        ("=Typetall(D1:D3)", 0.3),
    ] {
        assert_number(f, &data, v);
    }
    let error = |f: &str| match eval(f, &data) {
        Value::Error(e) => e,
        other => panic!("{f}: {other:?}"),
    };
    let several = error("=Typetall(C1:C6)");
    assert_eq!(several.code(), "#VERDI");
    assert_eq!(several.message().code, "cell.severalModes");
    assert_eq!(several.message().text_param("values"), Some("2, 7"));
    for f in ["=Typetall(B1:B4)", "=Typetall(1; 2; 3)"] {
        let none = error(f);
        assert_eq!(none.code(), "#VERDI", "{f}");
        assert_eq!(none.message().code, "cell.noMode", "{f}");
    }
    // Samme tallikhet og rekkefølge som `Typetall` i CAS (R1 etter review): to tall som er like
    // nok, er én verdi, så 10^12, 10^12 + 0.5, 2, 2 har ingen typetall.
    let near = [("A1", "1000000000000"), ("A2", "1000000000000.5"), ("A3", "2"), ("A4", "2")];
    match eval("=Typetall(A1:A4)", &near) {
        Value::Error(e) => assert_eq!(e.message().code, "cell.noMode"),
        other => panic!("10^12-tilfellet: {other:?}"),
    }
    // Tre tall der naboene er like nok, men ikke de ytterste: gruppene dannes i rekkefølgen
    // tallene står, mot gruppens første tall, som i en CAS-liste.
    let chain = [("A1", "1.0000000000018"), ("A2", "1.0000000000009"), ("A3", "1")];
    assert_eq!(eval("=Typetall(A1:A3)", &chain), Value::Number(1.000_000_000_001_8));
    assert_eq!(error("=Typetall(E1:E3)").message().code, "cell.noNumbers");
    assert_eq!(error("=Typetall(A1:A5; F1)").code(), "#DIV/0");
}

#[test]
fn text_results() {
    let data = [("A1", "5"), ("A2", "Ola")];
    for (f, t) in [
        ("=A2", "Ola"),
        ("=\"A1;B2\"", "A1;B2"),
        ("=Hvis(A1>=2; \"bestått\"; \"ikke bestått\")", "bestått"),
        ("=Hvis(A1<2, 1, A2)", "Ola"),
    ] {
        assert_eq!(eval(f, &data), Value::Text(t.into()), "{f}");
    }
}

/// Uten ellers-verdi er `Hvis` usann, altså 0, også inne i en regning.
#[test]
fn an_if_without_an_otherwise_value_is_zero() {
    let data = [("A1", "5")];
    assert_number("=Hvis(A1<2; 1)", &data, 0.0);
    assert_number("=Hvis(A1<2; \"ja\"; A1<3; 7)", &data, 0.0);
    assert_number("=Hvis(A1<2; 1)+1", &data, 1.0);
    assert_number("=Hvis(A1>2; Hvis(A1>7; 1))", &data, 0.0);
    assert_number("=Hvis(A1>2; 1)", &data, 1.0);
}

/// To anførselstegn etter hverandre er ett i teksten, som i Excel.
#[test]
fn quotes_in_a_text_are_doubled() {
    let data = [("A1", "x")];
    for (f, t) in [
        (r#"="a""b""#, r#"a"b"#),
        (r#"="""a""""#, r#""a""#),
        (r#"="""""#, r#"""#),
        (r#"="""#, ""),
        (r#"="A1;B2""<>""#, r#"A1;B2"<>"#),
        (r#"="a\"b""#, r#"a"b"#),
        (r#"=Hvis(A1="x"; "ja"""; "nei")"#, r#"ja""#),
    ] {
        assert_eq!(eval(f, &data), Value::Text(t.into()), "{f}");
    }
    // Referanser utenfor teksten følger med når formelen kopieres, og teksten står.
    let mut sheet = Sheet::new();
    sheet.set(at("B1"), r#"=Hvis(A1="a""A1";1;2)"#, &EmptyEnv);
    assert_eq!(sheet.copied_input(at("B1"), at("B2")), r#"=Hvis(A2="a""A1";1;2)"#);
}

/// «Ulik» er alle cellene som ikke er like: også tomme celler, tekst og feilceller, som i Excel.
#[test]
fn count_if_counts_empty_cells() {
    let data = [("A1", "3"), ("A2", "4"), ("A4", "ja"), ("A5", "=1/0"), ("A6", "=\"\"")];
    for (criterion, expected) in [
        ("\"<>3\"", 6.0),
        ("\"<>ja\"", 6.0),
        ("\"<>5\"", 7.0),
        ("\"\"", 3.0),
        ("\"=\"", 2.0),
        ("\"<>\"", 5.0),
        ("\"=3\"", 1.0),
        ("x≠3", 1.0),
    ] {
        assert_number(&format!("=AntallHvis(A1:A7; {criterion})"), &data, expected);
    }
    assert_number("=AntallHvis(C1:C3; \"<>3\")", &data, 3.0);
    assert_number("=AntallHvis(C1; \"\")", &data, 1.0);
}

#[test]
fn errors() {
    let data = [("A1", "0"), ("A2", "tekst"), ("A3", "=1/A1"), ("A4", "=A3+1")];
    for (f, expected) in [
        ("=1/A1", "#DIV/0"),
        ("=2+0^-1", "#DIV/0"),
        ("=Snitt(B1:B3)", "#DIV/0"),
        ("=UtvalgStandardavvik(A1)", "#DIV/0"),
        ("=A3*2", "#DIV/0"),
        ("=A4", "#DIV/0"),
        ("=Sum(A1:A4)", "#DIV/0"),
        ("=sqrt(-1)", "#TALL"),
        ("=ukjent + 1", "#NAVN?"),
        ("=Foo(1)", "#NAVN?"),
        ("=A2+1", "#VERDI"),
        ("=A1:A3", "#VERDI"),
        ("=Median(B1:B3)", "#VERDI"),
        ("=Variasjonsbredde(B1:B3)", "#VERDI"),
        ("=Variasjonsbredde(A1:A4)", "#DIV/0"),
        ("=sin(1, 2)", "#SYNTAKS"),
        ("=", "#SYNTAKS"),
        ("=A1+", "#SYNTAKS"),
        ("=A1B1", "#SYNTAKS"),
        ("=a:=2", "#SYNTAKS"),
        ("=A1+$", "#SYNTAKS"),
        ("=#REF+1", "#REF"),
    ] {
        match eval(f, &data) {
            Value::Error(e) => {
                assert_eq!(e.code(), expected, "{f}: {e}");
                assert!(!e.message().to_string().is_empty());
            }
            other => panic!("{f}: {other:?}"),
        }
    }
    // Grenen som ikke velges, regnes ikke ut.
    assert_number("=Hvis(A1=0, 7, 1/A1)", &data, 7.0);
    assert_number("=Hvis(A1=0, 7, A3)", &data, 7.0);
    assert_number("=Antall(A1:A4)", &data, 1.0);
}

/// A4: en mellomregning uten svar gir feil, også når uendelig ville gitt et endelig svar til slutt.
#[test]
fn an_intermediate_step_without_an_answer_is_an_error() {
    let data = [("A1", "0"), ("A2", "4")];
    for (f, expected) in [
        ("=2/(1/A1)", "#DIV/0"),
        ("=Hvis(1/A1>5; 1; 0)", "#DIV/0"),
        ("=2+Hvis(1/A1>5; 1; 0)", "#DIV/0"),
        ("=atan(1/A1)", "#DIV/0"),
        ("=e^(-1/A1)", "#DIV/0"),
        ("=(1/A1)^0", "#DIV/0"),
        ("=1^(1/A1)", "#DIV/0"),
        ("=Sum(A2; 1/A1)", "#DIV/0"),
        ("=1/(0.3-0.1-0.2)", "#DIV/0"),
        ("=1/ln(A1)", "#TALL"),
        ("=1/e^1000", "#TALL"),
        ("=1/200!", "#TALL"),
        ("=1/tan(pi/2)", "#TALL"),
    ] {
        match eval(f, &data) {
            Value::Error(e) => assert_eq!(e.code(), expected, "{f}"),
            other => panic!("{f}: {other:?}"),
        }
    }
    // Det som ikke regnes ut eller ikke avgjør, gir ingen feil.
    assert_number("=Hvis(A1=0; 0; 1/A1)", &data, 0.0);
    assert_number("=Hvis(A1=0 eller 1/A1>5; 1; 0)", &data, 1.0);
    // `OG` og `ELLER` regner ut alle vilkårene, som i Excel.
    for f in ["=Eller(A1=0; 1/A1>5)", "=Eller(1/A1>5; A1=0)", "=Og(0; 1/0>50%)", "=Og(1/A1; 0)"] {
        assert_eq!(error_of(f, &data).code(), "#DIV/0", "{f}");
    }
    assert_number("=Og(A2; A2>9; 1)", &data, 0.0);
    assert_number("=Eller(A1; A2>9; A2)", &data, 1.0);
    assert_number("=Antall(A1:A2; 1/A1)", &data, 2.0);
}

/// A11: det som bare er rest etter avrundingen av desimaltall, er 0. Ekte små tall står.
/// Resten avgjøres i summen: et lite gjennomsnitt av store tall er et svar.
#[test]
fn a_small_mean_of_large_numbers_is_kept() {
    let large = [("A1", "1000000000000000"), ("A2", "-1000000000000000"), ("A3", "1"), ("A4", "0")];
    assert_number("=Snitt(A1:A4)", &large, 0.25);
    assert_number("=Sum(A1:A4)", &large, 1.0);
    assert_number("=Snitt(A1:A3)", &[("A1", "0.7"), ("A2", "-0.6"), ("A3", "-0.1")], 0.0);
}

#[test]
fn a_rounding_remainder_is_zero() {
    let data = [("A1", "0.7"), ("B1", "0.6"), ("C1", "0.1"), ("D1", "0")];
    let exactly = |f: &str| match eval(f, &data) {
        Value::Number(v) => v,
        other => panic!("{f}: {other:?}"),
    };
    for f in [
        "=0.5-0.4-0.1",
        "=0.1+0.2-0.3",
        "=100*1.1-110",
        "=5.3-5.1-0.2",
        "=10.1-10-0.1",
        "=1000.1-(1000+0.1)",
        "=A1-B1-C1",
        "=3*(A1-B1-C1)",
        "=Sum(A1; -B1; -C1)",
        "=Snitt(A1; -B1; -C1)",
        "=sqrt(0.3-0.1-0.2)",
        "=sqrt(2)^2-2",
        "=sin(pi)",
        "=cos(pi/2)",
        "=tan(2*pi)",
        "=Hvis(A1-B1-C1=0; 0; 1)",
        "=Hvis(A1-B1-C1<0; 1; 0)",
    ] {
        assert_eq!(exactly(f), 0.0, "{f}");
    }
    for (f, want) in [
        ("=1-0.9999999999", 1e-10),
        ("=1-0.99999999999999", 1e-14),
        ("=10^-20-0", 1e-20),
        ("=10^-20-2*10^-20", -1e-20),
        ("=D1-10^-20", -1e-20),
        ("=1000000-1000000+10^-10", 1e-10),
        ("=sin(10^-20)", 1e-20),
        ("=Sum(10^-20; D1)", 1e-20),
        ("=9007199254740991-9007199254740990", 1.0),
        ("=Sum(10^16; 1; -10^16)", 1.0),
    ] {
        let got = exactly(f);
        assert!((got - want).abs() <= 0.01 * want.abs(), "{f}: {got}");
    }
}

#[test]
fn cycles() {
    let mut s = sheet(&[("A1", "=B1+1"), ("B1", "=C1"), ("C1", "=A1"), ("D1", "=C1*2")]);
    for c in ["A1", "B1", "C1", "D1"] {
        assert_eq!(code(&s, c), "#SIRKEL");
    }
    s.set(at("B1"), "5", &EmptyEnv);
    assert_eq!((num(&s, "A1"), num(&s, "C1"), num(&s, "D1")), (6.0, 6.0, 12.0));

    let s = sheet(&[("A1", "=A1")]);
    assert_eq!(code(&s, "A1"), "#SIRKEL");

    let mut s = sheet(&[("A1", "1"), ("A3", "=Sum(A1:A3)")]);
    assert_eq!(code(&s, "A3"), "#SIRKEL");
    s.set(at("A3"), "=Sum(A1:A2)", &EmptyEnv);
    assert_eq!(num(&s, "A3"), 1.0);
    // Sirkel som oppstår ved en senere endring.
    s.set(at("A2"), "=A3", &EmptyEnv);
    assert_eq!((code(&s, "A2"), code(&s, "A3")), ("#SIRKEL", "#SIRKEL"));
    s.set(at("A2"), "2", &EmptyEnv);
    assert_eq!(num(&s, "A3"), 3.0);
}

#[test]
fn fill_relative_and_absolute() {
    let mut s = sheet(&[("A1", "1"), ("A2", "2"), ("B1", "=A1*$A$1 + A$2 + $A1")]);
    s.fill_down(range("B1"), 3, &EmptyEnv).unwrap();
    assert_eq!(s.input(at("B2")), "=A2*$A$1 + A$2 + $A2");
    assert_eq!(s.input(at("B4")), "=A4*$A$1 + A$2 + $A4");
    assert_eq!(num(&s, "B2"), 6.0);

    s.fill_right(range("B1"), 2, &EmptyEnv).unwrap();
    assert_eq!(s.input(at("D1")), "=C1*$A$1 + C$2 + $A1");

    let mut s = sheet(&[("A1", "=SUM( B1 : $C3 ;D$1)")]);
    s.copy_paste(range("A1"), at("B3"), &EmptyEnv).unwrap();
    assert_eq!(s.input(at("B3")), "=SUM( C3:$C5 ;E$1)");
}

#[test]
fn fill_continues_number_series() {
    let mut s = sheet(&[("A1", "0"), ("A2", "0.1"), ("B1", "=A1^2"), ("C1", "7"), ("D1", "x")]);
    s.fill_down(range("A1:A2"), 4, &EmptyEnv).unwrap();
    assert_eq!(s.input(at("A4")), "0.3");
    assert_eq!(s.input(at("A6")), "0.5");
    s.fill_down(range("B1:D1"), 5, &EmptyEnv).unwrap();
    assert!((num(&s, "B6") - 0.25).abs() < 1e-12);
    assert_eq!(num(&s, "C6"), 7.0);
    assert_eq!(s.value(at("D6")), &Value::Text("x".into()));
    // Uregelmessige tall gjentas.
    let mut s = sheet(&[("A1", "1"), ("A2", "2"), ("A3", "4")]);
    s.fill_down(range("A1:A3"), 4, &EmptyEnv).unwrap();
    assert_eq!(s.column_values(range("A4:A7")), vec![1.0, 2.0, 4.0, 1.0]);
}

#[test]
fn copy_paste_tiles_formats_and_bounds() {
    let mut s = sheet(&[("A1", "1"), ("B2", "=A1")]);
    s.update_format(range("A1"), |f| f.bold = true);
    s.copy_paste(range("A1:B2"), range("D1:G4"), &EmptyEnv).unwrap();
    assert_eq!(s.input(at("G4")), "=F3");
    assert!(s.format(at("F3")).bold);
    assert_eq!(num(&s, "G4"), 1.0);
    // Tomme celler i kilden tømmer målet.
    s.copy_paste(range("C1"), at("D1"), &EmptyEnv).unwrap();
    assert_eq!(s.input(at("D1")), "");
    assert!(!s.format(at("D1")).bold);
    // Overlappende kilde og mål.
    let mut s = sheet(&[("A1", "1"), ("A2", "2")]);
    s.copy_paste(range("A1:A2"), at("A2"), &EmptyEnv).unwrap();
    assert_eq!(s.column_values(range("A1:A3")), vec![1.0, 1.0, 2.0]);
    // Relative referanser utenfor arket.
    let mut s = sheet(&[("B2", "=A1+Sum(A1:B1)")]);
    s.copy_paste(range("B2"), at("A1"), &EmptyEnv).unwrap();
    assert_eq!(s.input(at("A1")), "=#REF+Sum(#REF)");
    assert_eq!(code(&s, "A1"), "#REF");
    let mut gone = sheet(&[("A1", "=#REF!+Sum(A1:#REF)")]);
    assert_eq!(code(&gone, "A1"), "#REF");
    gone.insert_rows(0, 1, &EmptyEnv).unwrap();
    assert_eq!(gone.input(at("A2")), "=#REF!+Sum(A1:#REF)");
    assert_eq!(s.copy_paste(range("A1:B2"), at("ZZ1"), &EmptyEnv), Err(SheetError::OutOfBounds));
    assert_eq!(s.fill_down(range("A9999"), 1, &EmptyEnv), Err(SheetError::OutOfBounds));
}

#[test]
fn insert_rows_and_columns_shift_references() {
    let mut s = sheet(&[
        ("A1", "1"),
        ("A2", "2"),
        ("A3", "3"),
        ("B1", "=Sum(A1:A3)"),
        ("B3", "=$A$3*10 + A1"),
    ]);
    s.insert_rows(1, 2, &EmptyEnv).unwrap();
    assert_eq!(s.input(at("A4")), "2");
    assert_eq!(s.input(at("B1")), "=Sum(A1:A5)");
    assert_eq!(s.input(at("B5")), "=$A$5*10 + A1");
    s.set(at("A2"), "100", &EmptyEnv);
    assert_eq!((num(&s, "B1"), num(&s, "B5")), (106.0, 31.0));

    s.insert_cols(0, 1, &EmptyEnv).unwrap();
    assert_eq!(s.input(at("C1")), "=Sum(B1:B5)");
    assert_eq!(num(&s, "C1"), 106.0);
    // Nederste rad i et område: innsetting under utvider ikke.
    s.insert_rows(5, 1, &EmptyEnv).unwrap();
    assert_eq!(s.input(at("C1")), "=Sum(B1:B5)");
}

#[test]
fn delete_rows_and_columns() {
    let data = [
        ("A1", "1"),
        ("A2", "2"),
        ("A3", "3"),
        ("A4", "4"),
        ("C1", "=Sum(A1:A4)"),
        ("C5", "=A2"),
        ("C6", "=A4+Sum(A2:A3)"),
        ("D1", "=Sum(A$4:A2)"),
    ];
    let mut s = sheet(&data);
    s.delete_rows(1, 2, &EmptyEnv).unwrap();
    assert_eq!(s.input(at("C1")), "=Sum(A1:A2)");
    assert_eq!(num(&s, "C1"), 5.0);
    assert_eq!(s.input(at("C3")), "=#REF");
    assert_eq!(code(&s, "C3"), "#REF");
    assert_eq!(s.input(at("C4")), "=A2+Sum(#REF)");
    assert_eq!(s.input(at("D1")), "=Sum(A$2:A2)");

    let mut s = sheet(&data);
    s.delete_rows(3, 1, &EmptyEnv).unwrap();
    assert_eq!(s.input(at("C1")), "=Sum(A1:A3)");
    assert_eq!(s.input(at("D1")), "=Sum(A$3:A2)");
    assert_eq!(num(&s, "D1"), 5.0);

    let mut s = sheet(&[("B1", "2"), ("C1", "=B1+D1"), ("D1", "3"), ("E1", "=Sum(A1:D1)")]);
    s.delete_cols(1, 1, &EmptyEnv).unwrap();
    assert_eq!(s.input(at("B1")), "=#REF+C1");
    assert_eq!(s.input(at("D1")), "=Sum(A1:C1)");
    assert_eq!(code(&s, "D1"), "#REF");

    let mut s = sheet(&[("A9999", "1")]);
    assert_eq!(s.insert_rows(0, 1, &EmptyEnv), Err(SheetError::OutOfBounds));
    assert_eq!(s.input(at("A9999")), "1");
    s.delete_rows(0, u16::MAX, &EmptyEnv).unwrap();
    assert!(s.used_range().is_none());
}

/// Klipp ut `source` og lim inn i `to`, som grensesnittet gjør: cellene tømmes ved klippingen.
fn cut_and_paste(s: &mut Sheet, source: &str, to: &str) {
    let clip = s.clip(range(source));
    s.clear(range(source), &EmptyEnv);
    let moved = clip.moved_to(at(to)).unwrap();
    s.paste_moved(&clip, moved, true, &EmptyEnv).unwrap();
}

/// A1: referanser til celler i blokken følger med, i blokken og i resten av arket, også med `$`.
/// Referanser ut av blokken står.
#[test]
fn moved_cells_keep_their_references() {
    let mut s = sheet(&[
        ("A1", "5"),
        ("B1", "3"),
        ("C1", "=A1*B1"),
        ("C2", "=Sum(A1:B1)+$A$1+G$9"),
        ("E1", "=C1+$C$1"),
        ("E2", "=Sum(C1:C2)"),
        ("G9", "100"),
    ]);
    cut_and_paste(&mut s, "A1:C2", "B4");
    assert_eq!(s.input(at("D4")), "=B4*C4");
    assert_eq!(s.input(at("D5")), "=Sum(B4:C4)+$B$4+G$9");
    assert_eq!(s.input(at("E1")), "=D4+$D$4");
    assert_eq!(s.input(at("E2")), "=Sum(D4:D5)");
    assert_eq!(
        (num(&s, "D4"), num(&s, "D5"), num(&s, "E1"), num(&s, "E2")),
        (15., 113., 30., 128.)
    );

    // Ny plass som overlapper den gamle.
    let mut s = sheet(&[("A1", "1"), ("A2", "=A1+1"), ("A3", "=A2+1"), ("C1", "=A3")]);
    cut_and_paste(&mut s, "A1:A3", "A2");
    assert_eq!(
        (s.input(at("A3")), s.input(at("A4")), s.input(at("C1"))),
        ("=A2+1", "=A3+1", "=A4")
    );
    assert_eq!(num(&s, "C1"), 3.0);

    // En celle noen viser til, blir borte når noe limes oppå den.
    let mut s = sheet(&[("A1", "1"), ("B1", "5"), ("C1", "=B1*2"), ("C2", "=A1")]);
    cut_and_paste(&mut s, "A1", "B1");
    assert_eq!((s.input(at("C1")), s.input(at("C2"))), ("=#REF*2", "=B1"));
}

/// A1: et område der bare noe av det flyttes. Enden følger med langs området, som i Excel.
#[test]
fn a_range_follows_when_one_end_is_moved() {
    for (source, to, want) in [
        ("A5", "A9", "=Sum(A2:A9)"),
        ("A5", "A4", "=Sum(A2:A4)"),
        ("A2", "A1", "=Sum(A1:A5)"),
        ("A2", "A3", "=Sum(A3:A5)"),
        ("A2:A3", "A4", "=Sum(A4:A5)"),
        // Forbi hele området, til siden, fra midten og for smalt på tvers: området står.
        ("A2", "A9", "=Sum(A2:A5)"),
        ("A5", "B5", "=Sum(A2:A5)"),
        ("A3", "A9", "=Sum(A2:A5)"),
        // Oppå en ende eller hele området.
        ("D1:D2", "A5", "=Sum(A2:A4)"),
        ("D1:D2", "A1", "=Sum(A3:A5)"),
        ("D1:D4", "A2", "=Sum(#REF)"),
    ] {
        let mut s =
            sheet(&[("A2", "1"), ("A3", "2"), ("A4", "3"), ("A5", "4"), ("F1", "=Sum(A2:A5)")]);
        cut_and_paste(&mut s, source, to);
        assert_eq!(s.input(at("F1")), want, "{source} til {to}");
    }
    let mut s = sheet(&[("A1", "1"), ("B1", "2"), ("C1", "3"), ("F1", "=Sum(A1:C1)")]);
    cut_and_paste(&mut s, "C1", "D1");
    assert_eq!(s.input(at("F1")), "=Sum(A1:D1)");
    // En hel kolonne følger kolonnen, men mister ikke de åpne endene.
    let mut s = sheet(&[("A1", "1"), ("F1", "=Sum(A:A)"), ("F2", "=Sum(A2:A)")]);
    cut_and_paste(&mut s, "A1:A2", "A4");
    assert_eq!((s.input(at("F1")), s.input(at("F2"))), ("=Sum(A:A)", "=Sum(A5:A)"));
}

struct App {
    a: f64,
}

impl Env for App {
    fn var(&self, name: &str) -> Option<f64> {
        (name == "a").then_some(self.a)
    }
    fn call(&self, name: &str, args: &[f64]) -> Option<f64> {
        (name == "f").then(|| args[0] * 100.0)
    }
    fn call_expr(&self, name: &str, args: &[Expr]) -> Option<Result<f64, EvalError>> {
        match (name, args) {
            ("x", [Expr::Symbol(p)]) if p == "P" => Some(Ok(8.0)),
            _ => None,
        }
    }
}

#[test]
fn external_names() {
    let mut s = Sheet::new();
    let mut ctx = ParseContext::new();
    ctx.define_point("P");
    s.set_parse_context(ctx, &App { a: 1.0 });
    s.set_many(
        [(at("A1"), "=a*2"), (at("A2"), "=A1+1"), (at("A3"), "=f(A2)+x(P)"), (at("A4"), "5")],
        &App { a: 1.0 },
    );
    assert_eq!((num(&s, "A2"), num(&s, "A3")), (3.0, 308.0));
    assert_eq!(s.external_names().into_iter().collect::<Vec<_>>(), ["P", "a", "f", "x"]);
    let changed = s.recalculate_external(["a"], &App { a: 5.0 });
    assert_eq!(changed, vec![at("A1"), at("A2"), at("A3")]);
    assert_eq!(num(&s, "A3"), 1108.0);
    s.recalculate(&EmptyEnv);
    assert_eq!(code(&s, "A3"), "#NAVN?");
}

#[test]
fn data_helpers() {
    let s = sheet(&[
        ("A1", "x"),
        ("B1", "y"),
        ("A2", "1"),
        ("B2", "2"),
        ("A3", "2"),
        ("A4", "3"),
        ("B3", "-"),
        ("B4", "=A4*2"),
    ]);
    assert_eq!(s.column_values(range("A1:A100")), vec![1.0, 2.0, 3.0]);
}

#[test]
fn formats_and_display() {
    let mut s = sheet(&[("A1", "=1/3"), ("A2", "=1/0")]);
    assert_eq!(s.display_text(at("A1")), "0.3333333333");
    s.update_format(range("A1:B1"), |f| {
        f.decimals = Some(2);
        f.align = Align::Center;
    });
    assert_eq!(s.display_text(at("A1")), "0.33");
    assert_eq!(s.display_text(at("A2")), "#DIV/0");
    assert_eq!(s.format(at("B1")).align, Align::Center);
    // Formatering overlever at innholdet tømmes.
    s.clear(range("A1:A2"), &EmptyEnv);
    assert_eq!(s.format(at("A1")).decimals, Some(2));
    assert_eq!(s.cells().collect::<Vec<_>>(), vec![at("A1"), at("B1")]);
    s.update_format(range("A1:C3"), |f| *f = Default::default());
    assert_eq!(s.cells().count(), 0);
}

#[test]
fn serde_round_trip() {
    let mut s = sheet(&[("A1", "2.5"), ("B2", "=A1*2"), ("C3", "'=ikke formel")]);
    s.update_format(range("A1"), |f| f.bold = true);
    s.update_format(range("D4"), |f| f.decimals = Some(3));
    let json = serde_json::to_string(&s).unwrap();
    assert!(!json.contains("\"value\""));
    let back: Sheet = serde_json::from_str(&json).unwrap();
    assert_eq!(num(&back, "B2"), 5.0);
    assert!(back.format(at("A1")).bold);
    assert_eq!(back.format(at("D4")).decimals, Some(3));
    assert_eq!(back.value(at("C3")), &Value::Text("=ikke formel".into()));
    assert_eq!(serde_json::to_string(&back).unwrap(), json);
    assert!(serde_json::from_str::<Sheet>(r#"{"cells":[{"cell":"A0"}]}"#).is_err());
    // Ranges er også tekst.
    assert_eq!(serde_json::to_string(&range("B2:A1")).unwrap(), "\"A1:B2\"");
}

#[test]
fn csv_keeps_a_decimal_comma_as_text() {
    let text = "\u{feff}x;y;merknad\r\n1.5;2;\"a;b\"\r\n1 234.5;-3.25;\"sa \"\"hei\"\"\"\r\n;=A2+B2;\"to\nlinjer\"\r\n2,5;1 234,5;\r\n";
    let s = from_csv(text).unwrap();
    assert_eq!(num(&s, "A2"), 1.5);
    assert_eq!(num(&s, "A3"), 1234.5);
    assert_eq!(s.input(at("A3")), "1234.5");
    assert_eq!(num(&s, "B3"), -3.25);
    assert_eq!(num(&s, "B4"), 3.5);
    assert_eq!(s.value(at("C2")), &Value::Text("a;b".into()));
    assert_eq!(s.value(at("C3")), &Value::Text("sa \"hei\"".into()));
    assert_eq!(s.value(at("C4")), &Value::Text("to\nlinjer".into()));
    assert_eq!(s.value(at("A4")), &Value::Empty);
    // Et komma gjør ikke feltet til et tall, verken nå eller når dokumentet åpnes igjen.
    assert_eq!(s.input(at("A5")), "'2,5");
    assert_eq!(s.value(at("A5")), &Value::Text("2,5".into()));
    assert_eq!(s.input(at("B5")), "'1 234,5");

    let semicolon = CsvOptions { delimiter: ';', ..CsvOptions::default() };
    let out = s.export_csv(semicolon);
    assert!(out.starts_with("x;y;merknad\r\n1.5;2;\"a;b\"\r\n1234.5;-3.25;"), "{out}");
    let again = from_csv(&out).unwrap();
    assert_eq!(again.export_csv(semicolon), out);
    let formulas = s.export_csv(CsvOptions { formulas: true, ..semicolon });
    assert!(formulas.contains(";=A2+B2;"), "{formulas}");
}

#[test]
fn csv_with_comma_delimiter() {
    let mut s = Sheet::new();
    s.import_csv("a,b\n1.5,\"2.5\"\n3", at("B2"), &EmptyEnv).unwrap();
    assert_eq!((num(&s, "B3"), num(&s, "C3"), num(&s, "B4")), (1.5, 2.5, 3.0));
    assert_eq!(s.export_csv(CsvOptions::default()), ",,\r\n,a,b\r\n,1.5,2.5\r\n,3,\r\n");
    assert_eq!(from_csv("1\t2.5").map(|s| num(&s, "B1")), Ok(2.5));
    assert_eq!(s.import_csv("\"åpen", at("A1"), &EmptyEnv), Err(SheetError::UnterminatedQuote));
    assert_eq!(s.import_csv("1,2", at("ZZ1"), &EmptyEnv), Err(SheetError::OutOfBounds));
}

/// A13: `;` og tabulator i en celle får anførselstegn, så filen leses med de samme kolonnene.
#[test]
fn a_delimiter_inside_a_field_does_not_split_it() {
    let mut s = Sheet::new();
    s.set_many([(at("A1"), "[0; 5>"), (at("B1"), "3"), (at("A2"), "a\tb")], &EmptyEnv);
    let out = s.export_csv(CsvOptions::default());
    assert_eq!(out, "\"[0; 5>\",3\r\n\"a\tb\",\r\n");
    assert_eq!(from_csv(&out).unwrap().export_csv(CsvOptions::default()), out);
    let mut column = Sheet::new();
    column.set_many([(at("A1"), "a,b"), (at("A2"), "c")], &EmptyEnv);
    let out = column.export_csv(CsvOptions { delimiter: ';', ..CsvOptions::default() });
    assert_eq!(from_csv(&out).unwrap().input(at("A1")), "a,b");
}

/// 10 000 formler: en lang kjede, enkeltreferanser og noen områder.
fn big_sheet() -> Sheet {
    let mut inputs = vec![(at("A1"), "1".to_owned())];
    for row in 2..=5000 {
        inputs.push((at(&format!("A{row}")), format!("=A{}+1", row - 1)));
    }
    for row in 1..=4900 {
        inputs.push((at(&format!("B{row}")), format!("=A{row}*$A$1+sqrt(A{row})")));
    }
    for row in 1..=100 {
        inputs.push((at(&format!("C{row}")), "=Sum(A$1:A$5000)+Snitt(B1:B100)".to_owned()));
    }
    let mut s = Sheet::new();
    s.set_many(inputs, &EmptyEnv);
    s
}

#[test]
fn recalculates_ten_thousand_cells() {
    let mut s = big_sheet();
    assert_eq!(num(&s, "A5000"), 5000.0);
    let start = Instant::now();
    let changed = s.set(at("A1"), "2", &EmptyEnv);
    let incremental = start.elapsed();
    assert_eq!(changed.len(), 10_000);
    assert_eq!(num(&s, "A5000"), 5001.0);
    assert!(num(&s, "C100") > 0.0);
    let start = Instant::now();
    s.recalculate(&EmptyEnv);
    let full = start.elapsed();
    println!("inkrementell: {incremental:?}, full: {full:?}");
    if !cfg!(debug_assertions) {
        assert!(incremental < Duration::from_millis(100), "{incremental:?}");
        assert!(full < Duration::from_millis(100), "{full:?}");
    }
}

#[test]
fn long_cycle_does_not_overflow() {
    let mut s = big_sheet();
    s.set(at("A1"), "=A5000", &EmptyEnv);
    assert_eq!(s.value(at("A2500")), &Value::Error(CellError::Cycle));
    s.set(at("A1"), "1", &EmptyEnv);
    assert_eq!(num(&s, "A2500"), 2500.0);
}

#[test]
fn exam_formulas_and_intervals() {
    let mut s = Sheet::new();
    for (raw, want) in [
        ("25%", "25%"),
        ("=round(1.237, 2)", "1.24"),
        ("=round(1.005, 2)", "1.01"),
        ("0–10", "0–10"),
        ("0-10", "0-10"),
        ("=Hvis(OG(1<2;2<3);Hvis(ELLER(1>2;3>2);round(1.237;2);0);0)", "1.24"),
        ("[0,5, 1>", "#SYNTAKS"),
        ("⟨-2; 4]", "⟨-2; 4]"),
    ] {
        s.set_format(at("A1"), Default::default());
        s.set(at("A1"), raw, &EmptyEnv);
        assert_eq!(s.display_text(at("A1")), want, "{raw}: {:?}", s.value(at("A1")));
    }
    assert!(matches!(s.value(at("A1")), Value::Interval(_, -2., 4.)));
}

/// E44 (2): et intervall med desimalkomma blir ikke stille tekst, men en melding om punktum.
#[test]
fn intervals_with_a_decimal_comma_are_errors() {
    for raw in ["[0,5, 1>", "[1, 2,5>", "[0,5; 1>", "[0,5;1,5]", "<1,5, 2]"] {
        let s = sheet(&[("A1", raw)]);
        assert_eq!(code(&s, "A1"), "#SYNTAKS", "{raw}");
    }
    // Uten desimalkomma: tekst eller intervall som før.
    let s = sheet(&[("A1", "[1, 2, 3]"), ("A2", "[0.5; 1>"), ("A3", "[1, 2>")]);
    assert!(matches!(s.value(at("A1")), Value::Text(_)));
    assert!(matches!(s.value(at("A2")), Value::Interval(_, 0.5, 1.)));
    assert!(matches!(s.value(at("A3")), Value::Interval(_, 1., 2.)));
}

/// E44 (1) og (4): prosent i en betingelse, og desimalkomma med prosenttegn.
#[test]
fn percent_in_criteria_and_comma_numbers() {
    let data = [("A1", "40%"), ("A2", "60%"), ("A3", "0.7")];
    assert_eq!(eval("=AntallHvis(A1:A3; \">50%\")", &data), Value::Number(2.0));
    assert_eq!(eval("=AntallHvis(A1:A3; \"40%\")", &data), Value::Number(1.0));
    assert_eq!(eval("=AntallHvis(A1:A3; \"<=0.4\")", &data), Value::Number(1.0));
}

/// A2: et tall med mellomrom mellom tusenene er et tall, også med tankestrek som minus. Andre
/// skrivemåter av et tall blir tekst som kan rettes, og resten er tekst.
#[test]
fn numbers_as_other_programs_write_them() {
    use WrittenNumber::{DecimalComma, Decorated, Plain};
    let read = |text: &str| WrittenNumber::read(text);
    for space in [' ', '\u{a0}', '\u{202f}', '\u{2009}'] {
        for (text, want) in [("1_234", "1234"), ("12_345_678.5", "12345678.5"), ("–1_234", "-1234")]
        {
            let text = text.replace('_', &space.to_string());
            assert_eq!(read(&text), Some(Plain(want.into())), "{text:?}");
            assert_eq!(
                num(&sheet(&[("A1", &text)]), "A1"),
                want.parse::<f64>().unwrap(),
                "{text:?}"
            );
        }
        assert_eq!(read(&format!("1{space}234,50")), Some(DecimalComma("1234.50".into())));
        assert_eq!(read(&format!("5{space}000{space}kr")), Some(Decorated("5000".into())));
    }
    for text in ["–5", "−5", "-5"] {
        assert_eq!(num(&sheet(&[("A1", text)]), "A1"), -5.0, "{text}");
    }
    assert_eq!(num(&sheet(&[("A1", "1 250 %")]), "A1"), 12.5);
    for (text, want) in [
        (" 2,5 ", "2.5"),
        ("25,5%", "25.5%"),
        ("1.234,50", "1234.50"),
        ("1.234.567,5", "1234567.5"),
        ("–1 234,50 kr", "-1234.50"),
    ] {
        assert_eq!(read(text), Some(DecimalComma(want.into())), "{text}");
    }
    for (text, want) in [
        ("1,234.50", "1234.50"),
        ("1.234.567", "1234567"),
        ("kr 5 000", "5000"),
        ("500 kr.", "500"),
        ("250,-", "250"),
    ] {
        assert_eq!(read(text), Some(Decorated(want.into())), "{text}");
    }
    for text in [
        "",
        "–",
        "kr",
        "1 23",
        "12 34",
        "1234 567",
        "1 2345",
        "0–10",
        "1.23,5",
        "1,2,3",
        "24.12.2026",
        "12 stk",
        "2020 2021",
        "12:30",
        "=1 234",
        "[1, 2>",
    ] {
        assert_eq!(read(text), None, "{text}");
        let s = sheet(&[("A1", text)]);
        assert_eq!(s.value(at("A1")).number(), None, "{text}");
    }
}

#[test]
fn review_percent_reentry() {
    let mut s = Sheet::new();
    s.set(at("A1"), "25%", &EmptyEnv);
    s.set(at("A1"), "30", &EmptyEnv);
    assert_eq!(s.display_text(at("A1")), "30%");
    assert_eq!(num(&s, "A1"), 0.3);
    s.set(at("A1"), "=2/5", &EmptyEnv);
    assert_eq!(s.display_text(at("A1")), "40%");
}

#[test]
fn e44_percent_entry_and_formatting() {
    let mut s = Sheet::new();
    let a = at("A1");
    s.set(a, "0.25", &EmptyEnv);
    s.update_format(a.into(), |f| f.percent = true);
    assert_eq!(num(&s, "A1"), 0.25);
    assert_eq!(s.display_text(a), "25%");
    for (input, expected) in [
        ("0.1", 0.1),
        ("10", 0.1),
        ("1", 0.01),
        ("0", 0.),
        ("-10", -0.1),
        ("-0.1", -0.1),
        ("-1", -0.01),
        ("=10", 10.),
        ("0.1%", 0.001),
    ] {
        s.set(a, input, &EmptyEnv);
        assert_eq!(num(&s, "A1"), expected, "{input}");
    }
}

/// A5: en kopiert prosentcelle gir tallet med de sifrene prosenten viser.
#[test]
fn a_copied_percent_cell_keeps_the_digits_it_shows() {
    let copied = |input: &str, decimals: Option<u8>| {
        let mut s = sheet(&[("A1", input)]);
        s.update_format(at("A1").into(), |f| (f.percent, f.decimals) = (true, decimals));
        s.exchange_text(at("A1"))
    };
    assert_eq!(copied("0.256", Some(0)), "0.26");
    assert_eq!(copied("0.256", Some(1)), "0.256");
    assert_eq!(copied("-0.4", Some(0)), "-0.40");
    assert_eq!(copied("0.5", None), "0.5");
}

/// A6: celler skrevet med små bokstaver er de samme cellene, og formelen står med store etterpå.
#[test]
fn cells_in_lower_case_are_the_same_cells() {
    let data = [("A1", "5"), ("A2", "7"), ("A3", "9"), ("B1", "2")];
    for (typed, stored, want) in [
        ("=a1*2", "=A1*2", 10.0),
        ("=2a1+b1", "=2A1+B1", 12.0),
        ("=$a$1+a$2", "=$A$1+A$2", 12.0),
        ("=sum(a1:a3)", "=sum(A1:A3)", 21.0),
        ("=Sum(A1 : a3; b1)", "=Sum(A1 : A3; B1)", 23.0),
        ("=snitt(a1;a2)", "=snitt(A1;A2)", 6.0),
        ("=q1(a1:a3)", "=q1(A1:A3)", 5.0),
        ("=AntallHvis(a1:a3; x>a1)", "=AntallHvis(A1:A3; x>A1)", 2.0),
        ("=Hvis(\"a1\"=\"A1\"; a1; 0)", "=Hvis(\"a1\"=\"A1\"; A1; 0)", 5.0),
        ("=a1²", "=A1²", 25.0),
        // Funksjoner uten parentes er ikke celler.
        ("=ln2", "=ln2", 2.0f64.ln()),
    ] {
        let mut s = sheet(&data);
        s.set(at("D1"), typed, &EmptyEnv);
        assert_eq!(s.input(at("D1")).replace(' ', ""), stored.replace(' ', ""), "{typed}");
        assert!((num(&s, "D1") - want).abs() < 1e-12, "{typed}: {}", num(&s, "D1"));
    }
    // Indeksen i et navn er ikke en celle.
    for f in ["=a_{b1}+1", "=a_{}", "=a_{"] {
        let mut s = sheet(&data);
        s.set(at("D1"), f, &EmptyEnv);
        assert_eq!(s.input(at("D1")), f);
    }
    // Formelen følger med når den kopieres og cellene flyttes.
    let mut s = sheet(&[("A1", "5"), ("A2", "7"), ("B1", "=a1*2")]);
    s.fill_down(range("B1:B1"), 1, &EmptyEnv).unwrap();
    assert_eq!((s.input(at("B2")), num(&s, "B2")), ("=A2*2", 14.0));
    // Tall og feil med E er som før, og `a1(2)` er et kall.
    for (f, expected) in [("=2e3", "#SYNTAKS"), ("=a1b1", "#NAVN?"), ("=a1(2)", "#NAVN?")] {
        let mut s = sheet(&data);
        s.set(at("D1"), f, &EmptyEnv);
        assert_eq!((code(&s, "D1"), s.input(at("D1"))), (expected, f));
    }
}

/// A6: et navn i appen går foran cellen, og en lagret formel med navnet endrer ikke mening når
/// navnet er borte.
#[test]
fn names_in_the_app_come_before_cells_in_lower_case() {
    let mut context = ParseContext::default();
    context.define_variable("a1");
    context.define_function("f1");
    let mut s = sheet(&[("A1", "5"), ("F1", "3")]);
    s.set_parse_context(context, &EmptyEnv);
    for f in ["=a1*2", "=f1(2)", "=f1(a1)"] {
        s.set(at("D1"), f, &EmptyEnv);
        assert_eq!((code(&s, "D1"), s.input(at("D1"))), ("#NAVN?", f));
    }
    s.set(at("D1"), "=a1*2", &EmptyEnv);
    s.set_parse_context(ParseContext::default(), &EmptyEnv);
    assert_eq!((code(&s, "D1"), s.input(at("D1"))), ("#NAVN?", "=a1*2"));
    let text = serde_json::to_string(&s).unwrap();
    let opened: Sheet = serde_json::from_str(&text).unwrap();
    assert_eq!((code(&opened, "D1"), opened.input(at("D1"))), ("#NAVN?", "=a1*2"));
}

#[test]
fn e44_zero_decimals() {
    let mut s = Sheet::new();
    for (input, expected) in [("0.25", "25%"), ("0.255", "26%")] {
        s.set(at("A1"), input, &EmptyEnv);
        s.update_format(at("A1").into(), |f| {
            f.percent = true;
            f.decimals = Some(0);
        });
        assert_eq!(s.display_text(at("A1")), expected);
    }
}

#[test]
fn e44_interval_text() {
    let mut s = Sheet::new();
    for text in ["[3, 1]", "[1, x]", "[1, 1]", "[[1,2]]", "[1;2;3]", "[1,2,3]"] {
        s.set(at("A1"), text, &EmptyEnv);
        assert_eq!(s.value(at("A1")), &Value::Text(text.into()));
    }
    s.set(at("A1"), "[0,5, 1>", &EmptyEnv);
    assert!(matches!(s.value(at("A1")), Value::Error(CellError::Syntax(_))));
}

fn error_of(formula: &str, data: &[(&str, &str)]) -> CellError {
    match eval(formula, data) {
        Value::Error(e) => e,
        other => panic!("{formula}: {other:?}"),
    }
}

#[test]
fn sum_product_of_a_frequency_table() {
    let table = [
        ("A1", "1"),
        ("A2", "2"),
        ("A3", "3"),
        ("A4", "4"),
        ("B1", "3"),
        ("B2", "5"),
        ("B3", "2"),
        ("B4", "1"),
    ];
    // 1·3 + 2·5 + 3·2 + 4·1 = 23, med 11 observasjoner.
    for f in [
        "=SummerProdukt(A1:A4; B1:B4)",
        "=SUMMERPRODUKT(A1:A4, B1:B4)",
        "=SumProduct(A1:A4; B1:B4)",
        "=sumproduct(A1:A4; B1:B4)",
    ] {
        assert_number(f, &table, 23.0);
    }
    assert_number("=SummerProdukt(A1:A4; B1:B4) / Summer(B1:B4)", &table, 23.0 / 11.0);
    // Tre områder, og én celle som område.
    assert_number("=SummerProdukt(A1:A4; B1:B4; B1:B4)", &table, 3.0 + 50.0 + 18.0 + 4.0);
    assert_number("=SummerProdukt(A1; B1)", &table, 3.0);
    // Områdene kan ligge ved siden av hverandre i flere kolonner.
    assert_number("=SummerProdukt(A1:B2; A3:B4)", &table, 22.0);
}

#[test]
fn sum_product_keeps_positions_when_cells_are_empty_or_text() {
    // Den tomme cellen A2 er 0 og flytter ikke vektene: 1·2 + 0·5 + 3·4 = 14, ikke 1·2 + 3·5.
    let data = [("A1", "1"), ("A3", "3"), ("B1", "2"), ("B2", "5"), ("B3", "4")];
    assert_number("=SummerProdukt(A1:A3; B1:B3)", &data, 14.0);
    // Vekten mangler for den siste verdien.
    let data = [("A1", "1"), ("A2", "2"), ("A3", "3"), ("B1", "2"), ("B2", "5")];
    assert_number("=SummerProdukt(A1:A3; B1:B3)", &data, 12.0);
    // Overskrifter er tekst og teller som 0, slik `Summer` hopper over dem.
    let data =
        [("A1", "Verdi"), ("A2", "2"), ("A3", "3"), ("B1", "Frekvens"), ("B2", "5"), ("B3", "4")];
    assert_number("=SummerProdukt(A1:A3; B1:B3)", &data, 22.0);
    // Tekst i bare det ene området.
    let data = [("A1", "2"), ("A2", "tekst"), ("B1", "5"), ("B2", "7")];
    assert_number("=SummerProdukt(A1:A2; B1:B2)", &data, 10.0);
    // Helt tomme områder og nuller gir 0.
    assert_number("=SummerProdukt(A1:A3; B1:B3)", &[], 0.0);
    assert_number(
        "=SummerProdukt(A1:A2; B1:B2)",
        &[("A1", "0"), ("A2", "0"), ("B1", "4"), ("B2", "9")],
        0.0,
    );
    // Negative tall og desimaltall.
    assert_number(
        "=SummerProdukt(A1:A2; B1:B2)",
        &[("A1", "-2"), ("A2", "0.5"), ("B1", "3"), ("B2", "4")],
        -4.0,
    );
}

/// E56 F1: produktene regnes nøyaktig, også når de er over 2^53.
#[test]
fn sum_product_keeps_large_products_exact() {
    let data =
        [("A1", "100000001"), ("A2", "100000000"), ("B1", "100000001"), ("B2", "-100000002")];
    assert_number("=SummerProdukt(A1:A2; B1:B2)", &data, 1.0);
    let data = [("A1", "1e200"), ("B1", "1e200")];
    assert_eq!(error_of("=SummerProdukt(A1; B1)", &data).code(), "#TALL");
}

/// E56 F3: en ukjent funksjon i en gren som ikke regnes, tar ikke over feilen fra en annen del.
#[test]
fn an_unknown_function_explains_only_its_own_error() {
    let data = [("A1", "1"), ("A2", "2"), ("A3", "3")];
    let e = error_of("=Hvis(1; A1:A3; Foo(2))", &data);
    assert_eq!(e.message().code, "cell.rangeOutsideFunction");
    // Også når den ukjente funksjonen har et område som ikke regnes (Astra F4).
    let e = error_of("=Hvis(1; A1:A3; Foo(B1:B3))", &data);
    assert_eq!(e.message().code, "cell.rangeOutsideFunction");
    let e = error_of("=Hvis(0; A1:A3; Foo(B1:B3))", &data);
    assert_eq!(e.message().code, "cell.unknownFunction");
    // Kallet selv forklares fortsatt.
    assert_eq!(error_of("=Foo(A1:A3)", &data).message().code, "cell.unknownFunction");
    assert_eq!(error_of("=Foo(2)", &data).message().code, "cell.unknownFunction");
    assert_eq!(error_of("=Hvis(0; 1; Foo(2))", &data).message().code, "cell.unknownFunction");
}

/// E56 F4: feil antall argumenter nevner kommandoen slik den ble skrevet.
#[test]
fn sum_product_arity_names_the_written_function() {
    for (f, name) in [
        ("=SUMPRODUCT(A1:A3)", "SUMPRODUCT"),
        ("=SummerProdukt(A1:A3)", "SummerProdukt"),
        ("=countif(A1:A3)", "countif"),
    ] {
        let e = error_of(f, &[]);
        assert_eq!(
            e.message().params.get("name").map(|p| format!("{p:?}")),
            Some(format!("Text({name:?})")),
            "{f}"
        );
    }
}

#[test]
fn sum_product_errors() {
    let data = [("A1", "1"), ("A2", "2"), ("A3", "3"), ("B1", "4"), ("B2", "5"), ("B3", "6")];
    // Ulik størrelse: meldingen sier hvilke områder det gjelder.
    for f in [
        "=SummerProdukt(A1:A3; B1:B2)",
        "=SummerProdukt(A1:A2; B1:B3)",
        "=SummerProdukt(A1:B2; A1:A4)",
    ] {
        let e = error_of(f, &data);
        assert_eq!(e.code(), "#VERDI", "{f}");
        assert_eq!(e.message().code, "cell.sumProductShape", "{f}");
        assert!(e.message().params.contains_key("first"), "{f}");
        assert!(e.message().params.contains_key("second"), "{f}");
    }
    // Samme antall celler, men ulik form.
    assert_eq!(
        error_of("=SummerProdukt(A1:A4; A1:B2)", &data).message().code,
        "cell.sumProductShape"
    );
    // Bare ett område, og noe som ikke er et område.
    assert_eq!(error_of("=SummerProdukt(A1:A3)", &data).code(), "#VERDI");
    assert_eq!(error_of("=SummerProdukt(A1:A3; 2)", &data).message().code, "cell.sumProductArea");
    assert_eq!(
        error_of("=SummerProdukt(A1:A3; A1+1)", &data).message().code,
        "cell.sumProductArea"
    );
    // En feilcelle gir feil, også der den andre cellen er tom.
    let with_error = [("A1", "1"), ("B1", "2"), ("B2", "=1/0"), ("A3", "3"), ("B3", "4")];
    assert_eq!(code_of("=SummerProdukt(A1:A3; B1:B3)", &with_error), "#DIV/0");
    assert_eq!(code_of("=SummerProdukt(B1:B3; A1:A3)", &with_error), "#DIV/0");
    // For stort til et tall.
    let big = [("A1", "1e200"), ("B1", "1e200")];
    assert_eq!(code_of("=SummerProdukt(A1; B1)", &big), "#TALL");
}

fn code_of(formula: &str, data: &[(&str, &str)]) -> &'static str {
    error_of(formula, data).code()
}

#[test]
fn sum_product_follows_edits() {
    let mut s = sheet(&[
        ("A1", "1"),
        ("A2", "2"),
        ("B1", "3"),
        ("B2", "4"),
        ("C1", "=SummerProdukt(A1:A2; B1:B2)"),
    ]);
    assert_eq!(num(&s, "C1"), 11.0);
    s.set(at("B2"), "10", &EmptyEnv);
    assert_eq!(num(&s, "C1"), 23.0);
    s.set(at("A2"), "", &EmptyEnv);
    assert_eq!(num(&s, "C1"), 3.0);
    s.set(at("A2"), "tekst", &EmptyEnv);
    assert_eq!(num(&s, "C1"), 3.0);
    s.set(at("B1"), "=1/0", &EmptyEnv);
    assert_eq!(code(&s, "C1"), "#DIV/0");
}

#[test]
fn unknown_function_suggests_a_helper_column() {
    for f in [
        "=Foo(1)",
        "=SUMIF(A1:A3; 1)",
        "=SummerHvis(A1:A3; 1)",
        "=VLOOKUP(1; A1:B3; 2)",
        "=1 + Produkt(A1:A3)",
    ] {
        let e = error_of(f, &[]);
        assert_eq!(e.code(), "#NAVN?", "{f}");
        assert_eq!(e.message().code, "cell.unknownFunction", "{f}");
        assert!(e.message().params.contains_key("name"), "{f}");
    }
    // Et ukjent navn som ikke er et kall har den vanlige meldingen.
    assert_eq!(error_of("=ukjent + 1", &[]).code(), "#NAVN?");
    assert_ne!(error_of("=ukjent + 1", &[]).message().code, "cell.unknownFunction");
}

/// #74: med appens navneregler (gangetegn kreves, D357) er `SUMIF(…)` en lesefeil, ikke et
/// ukjent navn i utregningen. Forslaget om en hjelpekolonne (D13) skal komme likevel, også for
/// Excel-navn med punktum, og de kjente Excel-navnene med punktum regnes ut.
#[test]
fn excel_names_with_a_period_and_capitals_with_product_signs_required() {
    let mut ctx = ParseContext::new();
    ctx.require_product_signs();
    let mut s = sheet(&[("A1", "1"), ("A2", "2"), ("A3", "1")]);
    s.set_parse_context(ctx, &EmptyEnv);
    for (f, want) in [("=ANTALL.HVIS(A1:A3;1)", 2.0), ("=Antall.Hvis(A1:A3; 1) + 1", 3.0)] {
        s.set(at("Z1"), f, &EmptyEnv);
        assert_eq!(s.value(at("Z1")), &Value::Number(want), "{f}");
    }
    for (f, name) in [
        ("=SUMIF(A1:A3;1)", "SUMIF"),
        ("=VLOOKUP(1;A1:A3;1)", "VLOOKUP"),
        ("=ANTALL.TOM(A1:A3)", "ANTALL.TOM"),
        ("=ANTALL.TOM (A1:A3)", "ANTALL.TOM"),
        ("=SUMIF (A1:A3;1)", "SUMIF"),
        ("=2 + foo(2)", "foo"),
    ] {
        s.set(at("Z1"), f, &EmptyEnv);
        let Value::Error(e) = s.value(at("Z1")) else { panic!("{f}: {:?}", s.value(at("Z1"))) };
        assert_eq!(e.code(), "#NAVN?", "{f}");
        assert_eq!(e.message().code, "cell.unknownFunction", "{f}");
        assert_eq!(e.message().params["name"], name.into(), "{f}");
    }
    // Tall og referanser med punktum er som før.
    s.set(at("Z1"), "=A1.5", &EmptyEnv);
    assert!(matches!(s.value(at("Z1")), Value::Error(_)));
    s.set(at("Z1"), "=2.5*A2", &EmptyEnv);
    assert_eq!(s.value(at("Z1")), &Value::Number(5.0));
}

/// `erf` er en innebygd funksjon også i regnearket (#20), uansett store og små bokstaver (D49, #153).
#[test]
fn the_error_function_in_a_cell() {
    for formula in ["=erf(1)", "=ERF(1)", "=ERF(A1)", "=Erf(1)", "=eRf(A1)"] {
        assert_number(formula, &[("A1", "1")], 0.842_700_792_949_714_9);
    }
    assert_number("=erf(0)", &[], 0.0);
    // Store endelige argumenter, der x² flyter over (før: 0).
    assert_number("=Erf(A1)", &[("A1", "1e200")], 1.0);
    assert_number("=Erf(A1)", &[("A1", "-1e200")], -1.0);
    assert_number("=Sqrt(A1)+Ln(1)", &[("A1", "4")], 2.0);
}
