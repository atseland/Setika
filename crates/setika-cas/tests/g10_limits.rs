//! G10: ensidig grense `Grense(f; x, a, +)` / `Grense(f; x, a, -)` og eksakt sann/usann.

use setika_cas::{CasError, Mode, decide, eval_command};
use setika_expr::{Expr, parse, to_text};

fn shown(input: &str) -> String {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    match eval_command(&name, &args, Mode::Exact) {
        Ok(e) => to_text(&e),
        Err(CasError::NoLimit) => "noLimit".into(),
        Err(e) => e.message().code.to_string(),
    }
}

#[test]
fn one_sided_limits() {
    let table = [
        ("Grense(1/x; x, 0, +)", "∞"),
        ("Grense(1/x; x, 0, -)", "-∞"),
        ("Grense(1/x; x, 0, \"+\")", "∞"),
        ("Grense(1/x; x, 0)", "noLimit"),
        ("Grense(abs(x)/x; x, 0, +)", "1"),
        ("Grense(abs(x)/x; x, 0, -)", "-1"),
        ("Grense(sqrt(x); x, 0, +)", "0"),
        ("Grense(sqrt(x); x, 0, -)", "cas.limitNoDomain"),
        ("Grense(1/(x - 1); x, 1, -)", "-∞"),
        ("Grense(x^2; x, 2, +)", "4"),
        ("Grense(1/x; x, 0, 1)", "cas.limitSide"),
        ("Grense(1/x; x, 0, y)", "cas.limitSide"),
    ];
    for (input, expected) in table {
        assert_eq!(shown(input), expected, "{input}");
    }
}

#[test]
fn comparisons_are_decided_exactly() {
    let table = [
        ("2^40 > 3^25", Some(true)),
        ("2^40 < 3^25", Some(false)),
        ("1/3 = 2/6", Some(true)),
        ("1/3 != 1/4", Some(true)),
        ("0.1 + 0.2 = 0.3", Some(true)),
        ("sqrt(2) >= 1.41", Some(true)),
        ("sqrt(2)*10^30 > 1.4142135623730951*10^30", Some(false)),
        ("sin(1)^2 + cos(1)^2 = 1", Some(true)),
        ("2 > 1 and 3 > 4", Some(false)),
        ("x = 2", None),
        ("x > 2", None),
        ("3 + 4", None),
    ];
    for (input, expected) in table {
        let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
        assert_eq!(decide(&expr), expected, "{input}");
    }
}

/// E65 (1): mot ∞ med et ukjent tall i funksjonen avhenger svaret av fortegnet; det står i
/// tilfeller, eller med en melding som sier hva eleven kan gjøre.
#[test]
fn limits_at_infinity_with_an_unknown_number() {
    let table = [
        ("Grense(a x; ∞)", "{Når(∞, a > 0), Når(-∞, a < 0), Når(0, a = 0)}"),
        ("Grense(a x; x, -∞)", "{Når(-∞, a > 0), Når(∞, a < 0), Når(0, a = 0)}"),
        ("Grense(a x^2 + x; ∞)", "{Når(∞, a > 0), Når(-∞, a < 0), Når(∞, a = 0)}"),
        ("Grense((a - 1) x^2 + 3x; ∞)", "{Når(∞, a > 1), Når(-∞, a < 1), Når(∞, a = 1)}"),
        // Uendret: fortegnet spiller ingen rolle.
        ("Grense(a/x; ∞)", "0"),
        ("Grense((a x + 1)/(2x); ∞)", "a/2"),
        // Ingen tilfeller å skrive: meldingen, ikke «ukjent navn».
        ("Grense(e^(a x); ∞)", "cas.limitParameter"),
    ];
    for (input, expected) in table {
        assert_eq!(shown(input), expected, "{input}");
    }
}

/// E65 (2): `u^v` med `x` i både grunntall og eksponent har eksakt grense gjennom `v·ln(u)`.
#[test]
fn limits_of_the_form_one_to_infinity_are_exact() {
    let table = [
        ("Grense((1 + 1/x)^x; ∞)", "e"),
        ("Grense((1 + 1/x)^x; -∞)", "e"),
        ("Grense((1 - 1/x)^x; ∞)", "1/e"),
        ("Grense((1 + 1/x)^(2x); ∞)", "e^2"),
        ("Grense((1 + x)^(1/x); x, 0)", "e"),
        ("Grense((1 + 1/x)^x; x, -1, -)", "∞"),
        ("Asymptote((1 + 1/x)^x)", "{x = -1, y = e}"),
        ("Asymptote((1 + 2/x)^x)", "{x = -2, y = e^2}"),
    ];
    for (input, expected) in table {
        assert_eq!(shown(input), expected, "{input}");
    }
}

/// Når en ledende koeffisient med en parameter kan bli null, faller graden, og grensen er en
/// annen for den verdien: den står som eget tilfelle, eller med meldingen når flere parametre
/// måtte drøftes.
#[test]
fn a_leading_coefficient_that_can_vanish_is_discussed() {
    let table = [
        ("Grense((a b x^2 + 1)/(b x + 1); ∞)", "cas.limitParameter"),
        ("Grense((a x + 1)/(b x + 1); ∞)", "cas.limitParameter"),
        ("Grense(b x/(b x + 1); ∞)", "{Når(1, b != 0), Når(0, b = 0)}"),
        ("Grense((x + 1)/(b x^2 + 1); ∞)", "{Når(0, b != 0), Når(∞, b = 0)}"),
        ("Grense((a x^2 + 1)/(a x + 1); ∞)", "{Når(∞, a != 0), Når(1, a = 0)}"),
        ("Grense((x^2 + 1)/(b x + 1); ∞)", "{Når(∞, b > 0), Når(-∞, b < 0), Når(∞, b = 0)}"),
        // Uendret: en null i telleren med lavere grad gir samme svar.
        ("Grense((a x^2 + c x)/(x^2 + 1); ∞)", "a"),
    ];
    for (input, expected) in table {
        assert_eq!(shown(input), expected, "{input}");
    }
}

/// L2-C-9 (E33): grenser mot ∞ som før bare ble anslått, er eksakte, og `x²(1 − cos(1/x))` har
/// grensen 1/2 (ga «ingen grense» fordi stikkprøvene mistet sifrene).
#[test]
fn limits_at_infinity_through_the_reciprocal_and_the_conjugate() {
    for (input, expected) in [
        ("Grense(sqrt(x^2 + x) - x; x, ∞)", "1/2"),
        ("Grense(sqrt(x^2 + x) + x; x, -∞)", "-1/2"),
        ("Grense(n sin(π/n); n, ∞)", "π"),
        ("Grense(x^2 (1 - cos(1/x)); x, ∞)", "1/2"),
        ("Grense(sin(x); x, ∞)", "noLimit"),
        ("Grense(x - sqrt(x); x, ∞)", "∞"),
    ] {
        assert_eq!(shown(input), expected, "{input}");
    }
}

/// Svaret og om det er eksakt (ikke et numerisk anslag).
fn exactly(input: &str) -> (String, bool) {
    setika_cas::clear_approximation();
    let answer = shown(input);
    (answer, !setika_cas::was_approximated())
}

/// #9: absoluttverdier skrevet om etter fortegnet nær punktet, og skviseregelen (begrenset ganger
/// noe som går mot 0), gir eksakte grenser i stedet for numeriske anslag.
#[test]
fn limits_with_abs_and_bounded_factors_are_exact() {
    let table = [
        ("Grense(abs(x)/x; x, 0, +)", "1"),
        ("Grense(abs(x)/x; x, 0, -)", "-1"),
        ("Grense(abs(x - 2)/(x - 2); x, 2, +)", "1"),
        ("Grense(abs(x^2 - 1)/(x - 1); x, 1, +)", "2"),
        ("Grense((x^2 - 4)/abs(x - 2); x, 2, -)", "-4"),
        ("Grense(abs(abs(x) - 1)/(x - 1); x, 1, +)", "1"),
        ("Grense(abs(x - 3)/(2x); x, -inf)", "-1/2"),
        ("Grense(sin(x)/x; x, inf)", "0"),
        ("Grense(sin(x)/x; x, -inf)", "0"),
        ("Grense(cos(x)/x^2; x, -inf)", "0"),
        ("Grense(sin(x)^2/x; x, inf)", "0"),
        ("Grense(sin(x)/sqrt(x); x, inf)", "0"),
        ("Grense(e^(-x)*sin(x); x, inf)", "0"),
        ("Grense(sin(x)/ln(x); x, inf)", "0"),
        ("Grense(1 + cos(3x)/x; x, inf)", "1"),
        ("Grense((x + sin(x))/x; x, inf)", "1"),
        ("Grense(x*sin(1/x); x, 0)", "0"),
        ("Grense(x^2*sin(1/x); x, 0)", "0"),
        ("Grense((x - 1)*cos(1/(x - 1)); x, 1)", "0"),
        ("Grense(sqrt(x)*sin(1/x); x, 0, +)", "0"),
    ];
    for (input, expected) in table {
        assert_eq!(exactly(input), (expected.to_owned(), true), "{input}");
    }
}

/// #9: regelen gjelder ikke der den ikke er bevist. Ingen grense, eller ikke noe eksakt svar.
#[test]
fn limits_the_rules_do_not_cover_stay_as_before() {
    let table = [
        ("Grense(abs(x)/x; x, 0)", "noLimit"),
        ("Grense(abs(x^2 - 4)/(x - 2); x, 2)", "noLimit"),
        ("Grense(sin(x); x, inf)", "noLimit"),
        ("Grense(x*sin(x); x, inf)", "noLimit"),
        ("Grense(sin(1/x); x, 0, +)", "noLimit"),
        ("Grense(abs(x*sin(1/x))/x; x, 0, +)", "noLimit"),
    ];
    for (input, expected) in table {
        assert_eq!(shown(input), expected, "{input}");
    }
    // Fortegnet til `sin(x)` nær 0 bevises ikke: svaret er ikke eksakt. (`tan(x)/x` mot ∞ har ingen
    // grense; se `poles_piling_up_give_no_limit`.)
    let input = "Grense(abs(sin(x))/x; x, 0, +)";
    assert!(!exactly(input).1, "{input}");
}

/// Skviseregelen gjelder bare når funksjonen er definert langt ute: `sin(1/floor(1/x))/x` er ikke
/// definert for `x > 1` (nevneren inne i sinus er 0). `floor(x)` går mot `∞`, så
/// `sin(1/floor(x))/x` er definert der og går mot 0.
#[test]
fn the_squeeze_rule_needs_the_function_defined_towards_the_point() {
    for input in [
        "Grense(sin(1/floor(1/x))/x; x, inf)",
        "Grense(sin(1/floor(1/x))/x; x, -inf)",
        "Grense(sin(1/(x - floor(x)))/x; x, inf)",
    ] {
        assert_eq!(shown(input), "noLimit", "{input}");
    }
    assert_eq!(exactly("Grense(sin(1/floor(x))/x; x, inf)"), ("0".to_owned(), true));
}

/// #50: poler som hoper seg opp mot grensepunktet gir ingen grense, selv om stikkprøvene mellom
/// polene ser ut til å gå mot et tall. Funksjoner uten slike poler har fortsatt grensen sin.
#[test]
fn poles_piling_up_give_no_limit() {
    for input in [
        "Grense(tan(x)/x; x, inf)",
        "Grense(tan(x)/x; x, -inf)",
        "Grense(x*tan(1/x); x, 0)",
        "Grense(x^2/sin(1/x); x, 0)",
        "Grense(1/(x*tan(x)); x, inf)",
        "Grense(1/(x*cos(x)); x, inf)",
        "Grense(1/(x*sin(x)); x, inf)",
        "Grense(tan(x)/x^2; x, inf)",
        "Grense(x*tan(1/x); x, 0, +)",
        "Grense(x^2/sin(1/x); x, 0, -)",
    ] {
        assert_eq!(shown(input), "noLimit", "{input}");
    }
    for (input, expected) in [
        ("Grense(1/(x + sin(x)); x, inf)", "0"),
        ("Grense(sin(x)/x; x, inf)", "0"),
        ("Grense(tan(x); x, pi/2, +)", "-∞"),
        ("Grense(x*sin(1/x); x, 0)", "0"),
    ] {
        assert_eq!(shown(input), expected, "{input}");
    }
}

/// #98: en nevner med nullpunkter vilkårlig langt ute (eller vilkårlig nær punktet) gir ingen
/// grense, også når nevneren bare berører null uten å skifte fortegn, og når polene ligger spredt.
/// En nevner som holder seg borte fra null (`2 + sin(x)`), har fortsatt grensen sin.
#[test]
fn denominators_touching_zero_give_no_limit() {
    for input in [
        "Grense(1/(x*(1 + sin(x))); x, inf)",
        "Grense(1/(x*abs(sin(x))); x, inf)",
        "Grense(1/(x*(1 + sin(x))^2); x, inf)",
        "Grense(1/(x*(1 - cos(x))); x, -inf)",
        "Grense(tan(ln(x)/2)/x^4; x, inf)",
        "Grense(x^2/abs(sin(1/x)); x, 0)",
        "Grense(x/(1 + sin(1/x)); x, 0, +)",
    ] {
        assert_eq!(shown(input), "noLimit", "{input}");
    }
    for (input, expected) in [
        ("Grense(1/(x*(2 + sin(x))); x, inf)", "0"),
        ("Grense(1/(x^2*(3 + cos(x))); x, -inf)", "0"),
        ("Grense(1/(x - sin(x)); x, inf)", "0"),
        ("Grense((x + 1)/(x^2 + sin(x)^2); x, inf)", "0"),
        ("Grense(sin(x)/(x*(1 + sin(x)^2)); x, inf)", "0"),
        ("Grense(x/(x + 1); x, inf)", "1"),
        ("Grense(1/x; x, -inf)", "0"),
    ] {
        assert_eq!(shown(input), expected, "{input}");
    }
}

/// #228: når telleren har et nullpunkt av høy orden, slukker leddene hverandre ut i flyttall, og
/// restene ble lest som at grensen er 0. L'Hôpital går så langt det trengs, og en grense lik 0 som
/// bare er avrundingsrester, er en feil.
#[test]
fn limits_where_the_terms_cancel_are_exact_or_an_error() {
    for (input, expected) in [
        ("Grense((sin(x) - x + x^3/6)/x^5; x, 0)", ("1/120", true)),
        ("Grense((e^x - 1 - x - x^2/2 - x^3/6 - x^4/24)/x^5; x, 0)", ("1/120", true)),
        ("Grense((sin(x) - x + x^3/6 - x^5/120)/x^7; x, 0)", ("-1/5040", true)),
        ("Grense((sin(x) - x)/x^5; x, 0)", ("-∞", true)),
        ("Grense((cos(x) - 1)/x^3; x, 0, +)", ("-∞", true)),
        ("Grense((cos(x) - 1)/x^3; x, 0, -)", ("∞", true)),
        ("Grense((sin(x) - x)/x^3; x, 0, +)", ("-1/6", true)),
        ("Grense((abs(x) - sin(abs(x)))/x^3; x, 0, -)", ("-1/6", true)),
        ("Grense(x^x; x, 0)", ("1", true)),
        ("Grense(x*(sqrt(x^2 + 1) - x); x, ∞)", ("1/2", true)),
    ] {
        assert_eq!(exactly(input), (expected.0.to_owned(), expected.1), "{input}");
    }
    let lost = shown("Grense((sin(tan(x)) - tan(sin(x)))/x^7; x, 0)");
    assert!(lost.starts_with("cas."), "riktig er -1/30: {lost}");
}
