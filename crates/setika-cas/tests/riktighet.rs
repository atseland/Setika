//! Langkjøringen 2026-12-19, sporet `riktighet` (KR12): galne svar som så riktige ut i
//! eksamens- og NDLA-benken. Tallene og uttrykkene er egne, ikke oppgavenes.

use setika_cas::{Mode, eval_command};
use setika_expr::{Expr, parse, to_text};

fn answer(input: &str) -> String {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    match eval_command(&name, &args, Mode::Exact) {
        Ok(e) => to_text(&e),
        Err(e) => e.message().code.to_string(),
    }
}

fn table(cases: &[(&str, &str)]) {
    let failures: Vec<String> = cases
        .iter()
        .filter(|(input, expected)| answer(input) != *expected)
        .map(|(input, expected)| {
            format!("{input}\n    ventet: {expected}\n    fikk:   {}", answer(input))
        })
        .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// G2: en pol der nevneren har irrasjonale koeffisienter (`ln 10`) ble regnet ut med flyttall,
/// ga et stort endelig tall og kom med som endepunkt (`x ≤ −3`).
#[test]
fn pole_with_irrational_coefficients_is_never_an_endpoint() {
    // Nevneren kommer fra et kommandosvar, som `Løs` ikke leser betingelser ut av, så bare
    // fortegnsskjemaet kan se at nullpunktet er en pol.
    table(&[
        ("Løs(Forenkle(4/(x^2*ln(10)+2*x*ln(10)-3*ln(10)))>0;x)", "{x < -3, x > 1}"),
        ("Løs(Forenkle(4/(x^2*ln(10)+2*x*ln(10)-3*ln(10)))>=0;x)", "{x < -3, x > 1}"),
        ("Løs(Utvid(4/(x^2*ln(10)+2*x*ln(10)-3*ln(10)))>0;x)", "{x < -3, x > 1}"),
        ("Løs(Forenkle(4/(x^2*ln(10)+2*x*ln(10)-3*ln(10)))<0;x)", "{-3 < x and x < 1}"),
        ("Løs(Forenkle(5/(x^2*ln(3)+3*x*ln(3)-4*ln(3)))>0;x)", "{x < -4, x > 1}"),
        ("Løs(Forenkle(6/(x^2*ln(7)+4*x*ln(7)-5*ln(7)))>0;x)", "{x < -5, x > 1}"),
    ]);
}

/// G3: svaret fra `Deriver` inni `Løs` mistet definisjonsmengden, så `x = 0` kom med der `ln x`
/// ikke er definert.
#[test]
fn a_derivative_inside_solve_keeps_its_domain() {
    table(&[
        ("Løs(Deriver(x^3*ln(x);x)=0;x)", "{x = 1/cbrt(e)}"),
        ("Løs(Deriver(x^2*ln(x))=0;x)", "{x = 1/sqrt(e)}"),
        ("Løs(Deriver(x*ln(x)^2;x)=0;x)", "{x = 1/e^2, x = 1}"),
        ("Løs(3*x^2*ln(x)+x^2=0;x)", "{x = 1/cbrt(e)}"),
    ]);
}

/// G3: betingelsene leses også fra funksjonen før derivasjonen. `1/x` er definert i `x = -1`, men
/// `ln x` er ikke, og `lg` av en brøk er bare definert der brøken er positiv.
#[test]
fn a_derivative_inside_solve_keeps_the_domain_of_its_function() {
    table(&[
        ("Løs(Deriver(ln(x);x)=-1;x)", "{}"),
        ("Løs(Deriver(ln(t);t)=-1;t)", "{}"),
        ("Løs(Deriver(ln(x);x,2)=-1;x)", "{x = 1}"),
        ("Løs(Deriver(lg((1-x)/(x+3)))>0;x)", "{}"),
        ("Løs(Deriver(lg((1-x)/(x+3)))<0;x)", "{-3 < x and x < 1}"),
        ("Løs(Deriver(x^3-3x;x)=0;x)", "{x = -1, x = 1}"),
        // Den deriverte er lik funksjonen: betingelsene leses én gang, uten å gå i ring.
        ("Løs(Deriver(e^x;x)=2;x)", "{x = ln(2)}"),
        ("Løs(Deriver(Deriver(e^x;x);x)=2;x)", "{x = ln(2)}"),
    ]);
}

/// Hull: trigonometri på arcus- og gradverdier ble stående uforenklet (`sin(π/2 − asin(a))`,
/// `sin(110°)² + cos(70°)²`). Kvartomdreiningen, blandede arcus-funksjoner og Pytagoras for
/// vinkler som bare er like etter speiling, gir nå tallet.
#[test]
fn trigonometry_of_arcus_and_degree_values_is_simplified() {
    table(&[
        ("Forenkle(sin(90° - asin(2/7)))", "3*sqrt(5)/7"),
        ("Forenkle(cos(90° - asin(2/7)))", "2/7"),
        ("Forenkle(tan(90° - asin(2/7)))", "3*sqrt(5)/2"),
        ("Forenkle(cos(90° - acos(3/7)))", "2*sqrt(10)/7"),
        ("Forenkle(tan(90° - acos(3/7)))", "3*sqrt(10)/20"),
        ("Forenkle(sin(pi + atan(3)))", "-3*sqrt(10)/10"),
        ("Forenkle(cos(asin(5/13)))", "12/13"),
        ("Forenkle(tan(acos(-1/3)))", "-2*sqrt(2)"),
        ("Forenkle(cos(atan(-2)))", "sqrt(5)/5"),
        // Utenfor definisjonsmengden til arcus blir uttrykket stående.
        ("Forenkle(sin(acos(2)))", "sin(acos(2))"),
        ("Forenkle(sin(130°)^2 + cos(50°)^2)", "1"),
        ("Forenkle(sin(10°)^2 + sin(80°)^2)", "1"),
        ("Forenkle(cos(100°)^2 + cos(10°)^2)", "1"),
        ("Forenkle(3sin(40°)^2 + 3sin(50°)^2)", "3"),
        // Med bokstaver beholdes elevens skrivemåte.
        ("Forenkle(sin(x + pi/2))", "sin(x + π/2)"),
    ]);
}

/// Hull: en øvre grense med samme navn som løpevariabelen (`Sum(4k − 1; k, 1, k)`) ga en feilkode.
/// Grensen er den ytre variabelen, slik Giac og SymPy leser det.
#[test]
fn a_bound_named_like_the_index_is_the_outer_variable() {
    table(&[
        ("Sum(4k - 1; k, 1, k)", "k*(2*k + 1)"),
        ("Sum(2j + 3; j, 1, j)", "j*(j + 4)"),
        ("Sum(3^m; m, 0, m)", "3^(m + 1)/2 - 1/2"),
        // Med et annet navn som før.
        ("Sum(4k - 1; k, 1, n)", "n*(2*n + 1)"),
    ]);
}

/// Hull: en annuitetslikning med desimaler gir et polynom med store koeffisienter, og søket etter
/// rasjonale røtter og andregradsfaktorer prøvde hver kandidat med brøkregning. Det tok sekunder
/// og gikk ut på tid. Filtrene i ±1 og 2 må ikke miste en rot eller en faktor.
#[test]
fn large_coefficients_do_not_make_solve_slow() {
    let started = std::time::Instant::now();
    let answer =
        answer("Løs(80000 = (120000 - 64011.97)*((1 + r)^10 - 1)/(r*(1 + r)^10), r > 0; r)");
    let elapsed = started.elapsed();
    assert!(answer.starts_with("{r = 0.6963"), "{answer}");
    assert!(elapsed.as_millis() < 1500, "{elapsed:?}");
    table(&[
        ("Løs(Utvid((7x - 3)(5x + 2)(11x + 4)(x^4 + 3)) = 0; x)", "{x = -2/5, x = -4/11, x = 3/7}"),
        ("Løs(Utvid((x - 1)(x + 1)(13x - 2)(x^4 + 5)) = 0; x)", "{x = -1, x = 2/13, x = 1}"),
        (
            "Faktoriser(Utvid((x^2 + x + 5)(2x^2 - x + 7)(x^2 + 3)))",
            "(x^2 + x + 5)*(2*x^2 - x + 7)*(x^2 + 3)",
        ),
    ]);
}

/// R2.4: fordelingskommandoene var ukjente for den numeriske løseren, så `Løs` og `NLøs` med en
/// fordeling i likningen ga `cas.cannotSolve`.
#[test]
fn solve_with_a_distribution_command() {
    for (input, start) in [
        ("Løs(Normalfordeling(30, 5, x, 1) = 0.8; x)", "{x = 34.208"),
        ("NLøs(Normalfordeling(40, s, 47, 1) = 0.9; s)", "{s = 5.462"),
        ("Løs(Binomisk(12, p, 3, 1) = 0.4; p)", "{p = 0.3309"),
    ] {
        let got = answer(input);
        assert!(got.starts_with(start), "{input}: {got}");
    }
}

/// R2.5: `1 + tan(u)^2` er den deriverte av `tan(u)`, men integratoren kjente den bare som
/// `1/cos(u)^2`, så integraler med `tan(u)` som indre funksjon ga `cas.cannotIntegrate`.
#[test]
fn one_plus_tangent_squared_is_the_derivative_of_tangent() {
    table(&[
        ("Integral((1 + tan(2x)^2)/(tan(2x) + 5); x)", "ln(abs(tan(2*x) + 5))/2"),
        ("Integral((1 + tan(x)^2)*tan(x)^3; x)", "tan(x)^4/4"),
    ]);
}

/// R2.4: tredjegradsfaktorene i Kronecker ble prøvd med eksakt divisjon for hver kandidat. En
/// logistisk modell med desimaltall (`e^(−0.24 t)` er en sjettegradspotens av `e^(t/25)`) brukte
/// sekunder på det. Nå siles kandidatene med heltallsverdiene i 2 og −2 først.
#[test]
fn a_logistic_model_with_decimals_is_quick() {
    let started = std::time::Instant::now();
    let answer = answer("Løs(187.43/(1 + 14.37*e^(-0.24*t)) = 187.43/2; t)");
    let elapsed = started.elapsed();
    assert!(answer.contains("ln") || answer.starts_with("{t = 11.10"), "{answer}");
    assert!(elapsed.as_millis() < 500, "{elapsed:?}");
}

/// Kontrollen av R2.1: kvartomdreiningen og `cos(acos x) = x` fjernet arcus-kallet også for et
/// tall utenfor definisjonsmengden, så `sin(π/2 − acos(1.3))` ga det eksakte svaret 1.3.
#[test]
fn arcus_outside_its_domain_is_never_removed() {
    for input in [
        "Forenkle(sin(pi/2 - acos(13/10)))",
        "Forenkle(cos(pi/2 - asin(-7/5)))",
        "Forenkle(cos(acos(13/10)))",
        "Forenkle(sin(asin(-7/5)))",
        "Forenkle(tan(pi + acos(3/2)))",
    ] {
        let got = answer(input);
        assert!(got.contains("acos") || got.contains("asin"), "{input}: {got}");
    }
    // Innenfor definisjonsmengden forenkles det fortsatt.
    table(&[
        ("Forenkle(sin(pi/2 - acos(3/10)))", "3/10"),
        ("Forenkle(cos(acos(-1)))", "-1"),
        ("Forenkle(sin(pi/2 + atan(7)))", "sqrt(2)/10"),
    ]);
}
