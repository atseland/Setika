//! Matriser, rekker, prosent og trigonometri slik de tre inntastingsfeltene viser dem.

use crate::common::eval;
use setika_api::{CalcResult, CasMode, CasResult, InputResult, Session};
use setika_doc::AngleUnit;

fn session(degrees: bool) -> Session {
    let mut s = crate::common::ten_digits();
    let mut settings = s.settings();
    settings.angle_unit = if degrees { AngleUnit::Degrees } else { AngleUnit::Radians };
    s.set_settings(settings);
    s
}

/// Svaret i CAS-raden, kalkulatoren og objektet.
fn everywhere(degrees: bool, line: &str) -> [(String, String); 3] {
    let row = match session(degrees).cas_eval(1, line, CasMode::Exact) {
        CasResult::Ok { row } => row.output.unwrap_or_else(|| panic!("{line}: {:?}", row.error)),
        other => panic!("{line}: {other:?}"),
    };
    let calculated = match session(degrees).calculate(line, &[]) {
        CalcResult::Ok { answer } => answer,
        other => panic!("{line}: {other:?}"),
    };
    let object = match eval(&mut session(degrees), line) {
        InputResult::Ok { object } => object,
        other => panic!("{line}: {other:?}"),
    };
    let exact = object.exact_value.unwrap_or_else(|| panic!("{line}: ingen eksakt verdi"));
    let decimal = object.decimal_value.map_or_else(String::new, |v| v.text);
    [
        (row.text, row.latex),
        (calculated.exact.text.clone(), calculated.decimal.text.clone()),
        (exact.text, decimal),
    ]
}

#[test]
fn periodic_solutions_follow_the_angle_unit() {
    let [cas, calculator, algebra] = everywhere(true, "Løs(sin(x) = 1/2; x)");
    let degrees = "x = 30° + k·360° ∨ x = 150° + k·360° (k ∈ ℤ)";
    assert_eq!(cas.0, degrees);
    assert_eq!(
        cas.1,
        r"x = 30^{\circ} + k \cdot 360^{\circ} \lor x = 150^{\circ} + k \cdot 360^{\circ} \quad (k \in \mathbb{Z})"
    );
    assert_eq!(calculator.0, degrees);
    assert_eq!(algebra.0, degrees);
    let radians = "x = π/6 + k·2π ∨ x = 5*π/6 + k·2π (k ∈ ℤ)";
    for (text, _) in everywhere(false, "Løs(sin(x) = 1/2; x)") {
        assert_eq!(text, radians);
    }
}

/// `asin` leses som grader, også i desimaltallene.
#[test]
fn inverse_functions_are_read_in_degrees() {
    let [cas, calculator, algebra] = everywhere(true, "Løs(sin(x) = 1/3; x)");
    let exact = "x = asin(1/3) + k·360° ∨ x = -asin(1/3) + 180° + k·360° (k ∈ ℤ)";
    let decimal = "x = 19.47122063° + k·360° ∨ x = 160.5287794° + k·360° (k ∈ ℤ)";
    assert_eq!(cas.0, exact);
    assert_eq!((calculator.0.as_str(), calculator.1.as_str()), (exact, decimal));
    assert_eq!((algebra.0.as_str(), algebra.1.as_str()), (exact, decimal));
}

#[test]
fn intervals_are_given_in_the_angle_unit() {
    for (text, _) in everywhere(true, "Løs(sin(x)>1/2; x)") {
        assert!(
            text.contains("30°")
                && text.contains("150°")
                && text.contains("360°")
                && text.contains('ℤ'),
            "{text}"
        );
    }
    for line in ["Løs(sin(x) = 1/2, 0 <= x <= 360; x)", "Løs(sin(x) = 1/2, 0° <= x <= 360°; x)"]
    {
        for (text, _) in everywhere(true, line) {
            assert_eq!(text, "x = 30° ∨ x = 150°", "{line}");
        }
    }
    for (text, _) in everywhere(true, "Løs(sin(x) > 1/2, 0 <= x <= 360; x)") {
        assert_eq!(text, "30° < x < 150°");
    }
    for (text, _) in everywhere(false, "Løs(sin(x) = 1/2, 0 <= x <= 2π; x)") {
        assert_eq!(text, "x = π/6 ∨ x = 5*π/6");
    }
    // Uten trigonometri er svaret et vanlig tall.
    for (text, _) in everywhere(true, "Løs(x^2 = 4, 0 <= x <= 5; x)") {
        assert_eq!(text, "x = 2");
    }
}

#[test]
fn school_commands_answer_in_every_field() {
    for (line, want) in [
        ("Sum(1/2^k; k, 1, ∞)", "1"),
        ("Rekke(1/3^k; k, 0, ∞)", "3/2"),
        ("Prosent(20, 500)", "100"),
        ("Vekstfaktor(-15)", "0.85"),
        ("Prosentendring(80, 100)", "25"),
        ("AritmetiskSum(2, 3, 10)", "155"),
        ("GeometriskSum(1, 1/2, ∞)", "2"),
        ("Taylor(e^x; x, 0, 3)", "1 + x + x^2/2 + x^3/6"),
    ] {
        for (text, _) in everywhere(false, line) {
            assert_eq!(text, want, "{line}");
        }
    }
    // En divergent rekke gir feilmelding, ikke et uregnet uttrykk.
    assert!(matches!(eval(&mut session(false), "Sum(2^k; k, 1, ∞)"), InputResult::Error { .. }));
}

#[test]
fn matrices_in_cas_rows_can_be_named() {
    let mut s = session(false);
    let mut run = |row, line: &str| match s.cas_eval(row, line, CasMode::Exact) {
        CasResult::Ok { row } => row.output.unwrap_or_else(|| panic!("{line}: {:?}", row.error)),
        other => panic!("{line}: {other:?}"),
    };
    run(1, "A := [[1, 2], [3, 4]]");
    run(2, "b := [[5], [11]]");
    assert_eq!(run(3, "Determinant(A)").text, "-2");
    assert_eq!(run(4, "A^2").text, "[[7, 10], [15, 22]]");
    assert_eq!(run(5, "Invers(A) b").text, "[[1], [2]]");
    assert_eq!(run(6, "Løs(A x = b; x)").text, "x = [[1], [2]]");
    let product = run(7, "A*A - 2A");
    assert_eq!(product.latex, r"\begin{bmatrix} 5 & 6 \\ 9 & 14 \end{bmatrix}");
}

/// Grensesnittet ber om opplesing av svarteksten slik den vises.
#[test]
fn approximate_answers_are_spoken() {
    use setika_api::Language;
    let s = session(false);
    for (lang, relation, alternative) in [
        (Language::Nb, "er omtrent lik", ", eller "),
        (Language::Nn, "er om lag lik", ", eller "),
        (Language::En, "is approximately equal to", ", or "),
    ] {
        let lines = s.a11y_speech(&["x ≈ -1.414 ∨ x ≈ 1.414".into(), "x ≈ 2".into()], lang);
        assert_eq!(lines[0].matches(relation).count(), 2, "{}", lines[0]);
        assert!(lines[0].contains(alternative));
        assert_eq!(lines[1], format!("x {relation} 2"));
    }
}

/// Raden slik grensesnittet leser den opp: svaret og hver ekstra `≈`-linje, med flagget som sier
/// at tallet er avrundet.
fn spoken_row(s: &mut Session, line: &str, mode: CasMode, lang: setika_api::Language) -> String {
    use setika_api::ResultSign::Approx;
    let n = s.cas_rows().len() + 1;
    let CasResult::Ok { row } = s.cas_eval(n, line, mode) else { panic!("{line}") };
    let output = row.output.clone().unwrap_or_else(|| panic!("{line}: {:?}", row.error));
    let mut texts = vec![output.text];
    let mut approx = vec![row.result.first().is_some_and(|l| l.sign == Approx)];
    for extra in row.result.iter().skip(1).filter(|l| l.sign == Approx) {
        texts.push(extra.value.text.clone());
        approx.push(true);
    }
    s.a11y_speech_as(&texts, &approx, lang).join(", ")
}

/// E66: en rad som viser et avrundet svar leses med «omtrent», og tallet er det som vises (tre
/// desimaler som standard), ikke det lange tallet.
#[test]
fn rounded_answers_are_read_as_approximately_equal() {
    use setika_api::Language::{En, Nb, Nn};
    for (lang, approx) in
        [(Nb, "er omtrent lik"), (Nn, "er om lag lik"), (En, "is approximately equal to")]
    {
        let mut s = Session::new();
        let said = spoken_row(&mut s, "Løs(x^3 + x = 1)", CasMode::Exact, lang);
        assert_eq!(said, format!("x {approx} 0.682"), "{lang:?}");
        // Flere løsninger: hver får «omtrent».
        let said = spoken_row(&mut s, "Løs(x^2 = 2)", CasMode::Numeric, lang);
        assert_eq!(said.matches(approx).count(), 2, "{said}");
        assert!(said.contains("1.414") && !said.contains("1.4142"), "{said}");
        // Eksakt visning leses som før, med desimalformen som ekstra linje.
        let said = spoken_row(&mut s, "sin(1)", CasMode::Exact, lang);
        assert!(said.ends_with(&format!(", {approx} 0.841")), "{lang:?}: {said}");
        assert!(!said.starts_with(approx), "{said}");
        // Et tall uten likhet får «omtrent» foran.
        let said = spoken_row(&mut s, "1/3", CasMode::Numeric, lang);
        assert_eq!(said, format!("{approx} 0.333"), "{lang:?}");
        // Eksakte svar har ikke «omtrent».
        for line in ["Løs(x^2 = 4)", "1/3"] {
            let said = spoken_row(&mut s, line, CasMode::Exact, lang);
            assert!(!said.contains("omtrent") && !said.contains("om lag"), "{said}");
            assert!(!said.contains("approximately"), "{said}");
        }
    }
}

/// Raden slik den leses når eleven går til den med piltastene (B29): inntastingen og svaret, med
/// svaret hentet fra raden slik grensesnittet gjør det.
pub(crate) fn read_row(s: &mut Session, line: &str, lang: setika_api::Language) -> String {
    use setika_api::ResultSign::Gives;
    let n = s.cas_rows().len() + 1;
    let CasResult::Ok { row } = s.cas_eval(n, line, CasMode::Exact) else { panic!("{line}") };
    let mut texts = Vec::new();
    let mut signs = Vec::new();
    if let Some(output) = &row.output {
        texts.push(output.text.clone());
        signs.push(row.result.first().map_or(Gives, |l| l.sign));
        // Desimallinjene under svaret, med `≈` foran eller i svaret (D374, `rowSpeech.ts`).
        for extra in row.result.iter().skip(1).filter(|l| l.shown_approximate()) {
            texts.push(extra.value.text.clone());
            signs.push(extra.sign);
        }
    }
    s.a11y_row(n, &row.input, &texts, &signs, lang)
}

#[test]
fn a_row_is_read_with_what_was_typed_and_the_answer() {
    use setika_api::Language::{En, Nb, Nn};
    let mut s = Session::new();
    // Brøker og potenser leses som matematikk, med «er lik» foran et `=`-svar.
    assert_eq!(
        read_row(&mut s, "1/3 + 1/4", Nb),
        "brøk: teller 1, nevner 3, slutt brøk, pluss brøk: teller 1, nevner 4, er lik brøk: \
         teller 7, nevner 12"
    );
    assert_eq!(read_row(&mut s, "2^3", Nn), "2 i tredje, er lik 8");
    assert_eq!(read_row(&mut s, "2^3", En), "2 cubed, equals 8");
    // En definisjon og en likning som står, gjentar inntastingen i svaret og leses én gang.
    assert_eq!(read_row(&mut s, "f(x) := x^2 - 2", Nb), "f av x er lik x i andre minus 2");
    assert_eq!(read_row(&mut s, "x^2 = 4", Nb), "x i andre er lik 4");
    // #115: roten sier hvor den slutter, også sist i raden, så svaret ikke høres som `sqrt(x) + 1`.
    assert_eq!(
        read_row(&mut s, "h(x) = sqrt(x + 1)", Nb),
        "h av x er lik kvadratroten av x pluss 1, slutt rot"
    );
    assert_eq!(
        read_row(&mut s, "k(x) = sqrt(x) + 1", Nb),
        "k av x er lik kvadratroten av x pluss 1"
    );
    // Et omtrentlig svar sier det selv, og et svar etter en pil kommer etter et kolon.
    assert_eq!(
        read_row(&mut s, "Løs(x^3 + x = 1)", Nb),
        "Løs av parentes x i tredje pluss x er lik 1 parentes slutt: x er omtrent lik 0.682"
    );
    assert_eq!(
        read_row(&mut s, "sin(1)", Nb),
        "sinus av 1, er omtrent lik 0.841",
        "svaret gjentar inntastingen, så bare tilnærmingen kommer til"
    );
    assert_eq!(
        read_row(&mut s, "Løs(x^2 = 4; x)", Nb),
        "Løs av parentes x i andre er lik 4 parentes slutt; x: x er lik minus 2 eller x er lik 2"
    );
}

#[test]
fn a_row_without_an_answer_is_read_as_typed() {
    use setika_api::Language::{En, Nb};
    let s = Session::new();
    let read = |input: &str, lang| s.a11y_row(1, input, &[], &[], lang);
    assert_eq!(read("1/0", Nb), "brøk: teller 1, nevner 0");
    // Det som ikke kan tolkes, leses som det står.
    assert_eq!(read("2,5 + 1", Nb), "2,5 + 1");
    // `$n` er svaret på rad n, ikke et dollartegn; rad 1 og rad 12 blandes ikke.
    assert_eq!(read("$1 + $12", Nb), "svaret i rad 1 pluss svaret i rad 12");
    assert_eq!(read("$2^2", En), "the answer in row 2 squared");
    // `$n` er en verdi, ikke et funksjonsnavn: `$1(2 + 4)` krever `*` (G4) og leses som skrevet.
    assert_eq!(read("$1*(2 + 4)", Nb), "svaret i rad 1 ganger parentes 2 pluss 4 parentes slutt");
    assert_eq!(read("$1(2 + 4)", Nb), "$1(2 + 4)");
    // Hele kallet opphøyd høres annerledes enn argumentet opphøyd.
    assert_eq!(read("sin(x^2)", Nb), "sinus av x i andre");
    assert_eq!(read("sin(x)^2", Nb), "parentes sinus av x parentes slutt i andre");
    assert_eq!(read("sqrt(x)^2", Nb), "kvadratroten av x, slutt rot, i andre");
}

#[test]
fn a_row_is_read_with_the_names_it_was_calculated_with() {
    use setika_api::Language::Nb;
    let read = |lines: [&str; 2], row: usize| {
        let mut s = Session::new();
        for (i, line) in lines.iter().enumerate() {
            assert!(matches!(s.cas_eval(i + 1, line, CasMode::Exact), CasResult::Ok { .. }));
        }
        s.a11y_row(row, lines[row - 1], &[], &[], Nb)
    };
    // `a` er ukjent på rad 1 (svaret er `6a`) og en funksjon først fra rad 2.
    assert_eq!(read(["a*(2+4)", "a(x) := x^2"], 1), "a ganger parentes 2 pluss 4 parentes slutt");
    assert_eq!(
        read(["3", "$1*(2 + 4)"], 2),
        "svaret i rad 1 ganger parentes 2 pluss 4 parentes slutt"
    );
}

#[test]
fn answers_are_spoken_as_they_are_shown() {
    let spoken = |degrees: bool, line: &str| {
        let shown = match session(degrees).cas_eval(1, line, CasMode::Exact) {
            CasResult::Ok { row } => {
                row.output.unwrap_or_else(|| panic!("{line}: {:?}", row.error))
            }
            other => panic!("{line}: {other:?}"),
        };
        session(degrees).a11y_speech(&[shown.text], setika_api::Language::Nb).remove(0)
    };
    assert_eq!(
        spoken(true, "Løs(sin(x) = 1/2; x)"),
        "x er lik 30 grader pluss k ganger 360 grader, eller x er lik 150 grader pluss k ganger \
         360 grader, der k er et helt tall"
    );
    assert_eq!(
        spoken(true, "Løs(sin(x) = 1/2, 0 <= x <= 360; x)"),
        "x er lik 30 grader eller x er lik 150 grader"
    );
    // Løsninger skrevet med ∨ leses alltid med «eller».
    let said = spoken(false, "Løs(x^2 = 4; x)");
    assert!(said.contains("eller") && !said.contains('∨'), "{said}");
    let said = spoken(false, "Løs({x + y = 0, x^2 = 1}; x, y)");
    assert!(said.contains("eller") && !said.contains('∨'), "{said}");
    assert_eq!(
        spoken(true, "Løs(sin(x) > 1/2, 0 <= x <= 360; x)"),
        "30 grader er mindre enn x og x er mindre enn 150 grader"
    );
    for (degrees, line) in [
        (true, "Løs(sin(x) = 1/3; x)"),
        (false, "Løs(sin(x) = 1/2; x)"),
        (false, "Løs(sin(x) = 1/2, 0 <= x <= 2π; x)"),
        (false, "Løs(sin(x) > 1/2, 0 <= x <= 2π; x)"),
        (false, "Rekke(r^k; k, 0, ∞)"),
        (false, "Løs(sqrt(x) = a; x)"),
        (false, "Løs(K = K0*(1 + r/100)^n; r)"),
        (false, "Invers([[1, 2], [3, 4]])"),
    ] {
        let said = spoken(degrees, line);
        for raw in ["∨", "∈", "ℤ", "^", "*", "[["] {
            assert!(!said.contains(raw), "{line}: {said}");
        }
    }
}

fn cas_row(s: &mut Session, nr: usize, line: &str) -> setika_api::CasRowDto {
    let CasResult::Ok { row } = s.cas_eval(nr, line, CasMode::Exact) else { panic!("{line}") };
    assert!(row.error.is_none(), "{line}: {:?}", row.error);
    *row
}

#[test]
fn degree_measure_uses_the_same_coordinates_as_the_point() {
    let mut s = session(true);
    cas_row(&mut s, 1, "A = (cos(60), 0)");
    cas_row(&mut s, 2, "B = (0, 0)");
    assert_eq!(cas_row(&mut s, 3, "Avstand(A, B)").output.unwrap().text, "1/2");
}

#[test]
fn exported_system_solution_can_be_pasted_back() {
    let mut s = session(false);
    cas_row(&mut s, 1, "Løs({x + y = 3, x - y = -1}; x, y)");
    let md = s.export_markdown().unwrap();
    let answer = md.lines().last().unwrap().rsplit('|').nth(1).unwrap().trim();
    assert_eq!(answer, "{x = 1, y = 2}");
    assert_eq!(cas_row(&mut s, 2, answer).output.unwrap().text, answer);
}

#[test]
fn constant_derivative_can_be_shown_but_plain_numbers_have_no_eye() {
    let mut s = session(false);
    assert!(cas_row(&mut s, 1, "2").no_graph);
    assert!(!cas_row(&mut s, 2, "Deriver(2x + 3)").no_graph);
    let CasResult::Ok { row } = s.cas_show(2, true) else { panic!() };
    assert!(row.shown);
    assert_eq!(row.output.unwrap().text, "f(x) = 2");
}

#[test]
fn euler_is_upright() {
    assert_eq!(cas_row(&mut session(false), 1, "e").output.unwrap().latex, r"\mathrm{e}");
    assert_eq!(setika_expr::to_latex(&setika_expr::Expr::Symbol("e".into())), "e");
}

#[test]
fn comma_suggestion_keeps_the_original_result_until_accepted() {
    let mut s = session(false);
    let row = cas_row(&mut s, 1, "Sum(2,5, 4)");
    assert_eq!(row.output.unwrap().text, "11");
    let corrected = row.decimal_suggestion.unwrap();
    assert_eq!(corrected, "Sum(2.5, 4)");
    let fixed = cas_row(&mut s, 1, &corrected);
    assert!(fixed.decimal_suggestion.is_none());
    assert_eq!(fixed.output.unwrap().text, "6.5");
    let CalcResult::Ok { answer } = s.calculate("Maks(2,5)", &[]) else { panic!() };
    assert_eq!(answer.exact.text, "5");
    assert_eq!(answer.decimal_suggestion.as_deref(), Some("Maks(2.5)"));
}

/// E46 (N4): et komma mellom sifre i `Løs` som gjør likningen til et sett med et uttrykk uten `=`
/// (`{2, 5x = 10}`), gir feilen med punktum i CAS-raden, kalkulatoren og Utforsk, ikke `{}`. Et
/// likningssett med bare likninger (`x + y = 2, 5x - y = 1`) og en betingelse etter likningen
/// (`x^2=4,0<x`) regnes som før.
#[test]
fn a_decimal_comma_in_solve_is_an_error_with_the_fix() {
    for (input, fixed) in [
        ("Løs(2,5x=10;x)", "Løs(2.5x=10;x)"),
        ("Løs(2,5x=10)", "Løs(2.5x=10)"),
        ("NLøs(2,5x=10;x)", "NLøs(2.5x=10;x)"),
        ("Løs(x + 0,5x = 30; x)", "Løs(x + 0.5x = 30; x)"),
        ("Løs(3x = 1,5)", "Løs(3x = 1.5)"),
        ("LøsODE(y' = 0,5y, y(0) = 3)", "LøsODE(y' = 0.5y, y(0) = 3)"),
    ] {
        let mut s = session(false);
        let CasResult::Error { error, .. } = s.cas_eval(1, input, CasMode::Exact) else {
            panic!("{input}")
        };
        assert_eq!(error.code, "decimalComma", "{input}");
        let CalcResult::Error { error, .. } = s.calculate(input, &[]) else { panic!("{input}") };
        assert_eq!(error.code, "decimalComma", "{input}");
        let InputResult::Error { error, .. } = eval(&mut session(false), input) else {
            panic!("{input}")
        };
        assert_eq!(error.code, "decimalComma", "{input}");
        let again = cas_row(&mut s, 1, fixed);
        assert!(again.output.is_some(), "{fixed}");
    }
    let mut s = session(false);
    assert_eq!(cas_row(&mut s, 1, "Løs(x+y=2,5x-y=1)").output.unwrap().text, "x = 1/2, y = 3/2");
    assert_eq!(cas_row(&mut s, 1, "Løs(x^2=4,0<x)").output.unwrap().text, "x = 2");
}

/// E92: et ord i definisjonen til et objekt med automatisk navn står som ett navn i LaTeX
/// (`rådata`, `frekvenser`), ikke som bokstaver ganget sammen.
#[test]
fn words_in_object_definitions_stay_whole_in_latex() {
    let mut s = session(false);
    let raw = cas_row(&mut s, 1, "Histogram({1,2,3,4};{0,2,5},rådata)");
    assert!(raw.output.unwrap().latex.ends_with(r"\text{rådata})"));
    let grouped = cas_row(&mut s, 2, "Histogram({0,2,5,6};{1,2,3},frekvenser)");
    assert!(grouped.output.unwrap().latex.ends_with(r"\mathrm{frekvenser})"));
}

/// E146 (D360 Q2): en vinkel i Grader overalt står med gradtegn i CAS-raden og kalkulatoren, også
/// når eleven skrev `30°`. Et tall som ikke er en vinkel, får ikke gradtegn.
#[test]
fn an_angle_in_degrees_has_the_degree_sign() {
    for (line, exact, decimal) in [
        ("asin(1/2)", "30°", "30°"),
        ("30°", "30°", "30°"),
        // En sum av vinkel og tall står uten gradtegn, som før.
        ("asin(1/2) + 1", "31", "31"),
        ("asin(sin(asin(1/2)))", "30°", "30°"),
        ("(sqrt(900))°", "30°", "30°"),
        ("2*acos(0)", "180°", "180°"),
        ("Vinkel([1, 2], [3, 1])", "45°", "45°"),
        ("asin(1/3)", "asin(1/3)", "19.47122063°"),
        ("sin(30°)", "1/2", "0.5"),
        ("asin(1/2)/30°", "1", "1"),
    ] {
        let CasResult::Ok { row } = session(true).cas_eval(1, line, CasMode::Exact) else {
            panic!("{line}")
        };
        assert_eq!(row.output.map(|o| o.text).as_deref(), Some(exact), "{line} i CAS");
        let CalcResult::Ok { answer } = session(true).calculate(line, &[]) else {
            panic!("{line}")
        };
        assert_eq!((answer.exact.text.as_str(), answer.decimal.text.as_str()), (exact, decimal));
    }
    // Uten Grader overalt er svaret radianer som før.
    assert_eq!(everywhere(false, "asin(1/2)")[0].0, "π/6");
    // Svaret regnes videre med som tall: `$1` og et navn er vinkler, og raden under får gradtegn.
    let mut s = session(true);
    for (line, shown) in
        [("asin(1/2)", "30°"), ("$1 + 10°", "40°"), ("v := asin(1/2)", "v = 30°"), ("2v", "60°")]
    {
        let n = s.cas_rows().len() + 1;
        let CasResult::Ok { row } = s.cas_eval(n, line, CasMode::Exact) else { panic!("{line}") };
        assert_eq!(row.output.map(|o| o.text).as_deref(), Some(shown), "{line}");
    }
    let said = read_row(&mut s, "asin(1/2)", setika_api::Language::Nb);
    assert!(said.ends_with("30 grader"), "{said}");
    // En likning med desimaltall løses i grader, ikke med `180/π` som desimaltall i svaret.
    let CasResult::Ok { row } = session(true).cas_eval(1, "Løs(cos(x) = 0.3; x)", CasMode::Exact)
    else {
        panic!()
    };
    assert_eq!(
        row.output.map(|o| o.text).as_deref(),
        Some("x = -72.54239688° + k·360° ∨ x = 72.54239688° + k·360° (k ∈ ℤ)")
    );
}

/// E146: et objekt fra algebrafeltet viser vinkelen med gradtegn i Grader overalt, som CAS-raden.
#[test]
fn an_angle_object_has_the_degree_sign() {
    for (line, exact, decimal) in [
        ("a = asin(1/2)", "30°", "30°"),
        ("b = 2*acos(0)", "180°", "180°"),
        ("d = sin(30°)", "1/2", "0.5"),
    ] {
        let [cas, _, algebra] = everywhere(true, line);
        assert_eq!(algebra, (exact.to_owned(), decimal.to_owned()), "{line}");
        assert!(cas.0.ends_with(exact), "{line}: {cas:?}");
    }
    assert_eq!(everywhere(false, "a = asin(1/2)")[2].0, "π/6");
    // Et navn for en vinkel er en vinkel, som i CAS-raden; desimaltallet, svarlinjen og LaTeX følger.
    let mut s = session(true);
    for line in ["v = asin(1/2)", "w = 2*v", "u = asin(1/3)", "q = v/v"] {
        crate::common::make(&mut s, line);
    }
    let object =
        |name: &str| s.objects().into_iter().find(|o| o.name.as_deref() == Some(name)).expect(name);
    let w = object("w");
    assert_eq!(w.exact_value.as_ref().map(|v| v.text.as_str()), Some("60°"));
    assert_eq!(w.decimal_value.as_ref().map(|v| v.latex.as_str()), Some(r"60^{\circ}"));
    assert!(w.result.iter().all(|l| l.value.text.contains('°')), "{:?}", w.result);
    let u = object("u");
    assert_eq!(u.decimal_value.as_ref().map(|v| v.text.as_str()), Some("19.47122063°"));
    assert_eq!(object("q").decimal_value.map(|v| v.text), Some("1".to_owned()));
}
