//! Definisjonsmengden hører til funksjonen: `f(x) := x^2, 0 <= x < 5`. Alle kommandoer regner
//! innenfor den, og bare en lukket ende kan være et topp- eller bunnpunkt.

use serde_json::to_value;
use setika_api::{CasMode, CasResult, Session};

/// Radene kjørt i rekkefølge i én økt; svaret på den siste som tekst, eller `ERR kode`.
fn run(rows: &[&str]) -> String {
    let mut session = Session::new();
    let mut last = String::new();
    for (i, text) in rows.iter().enumerate() {
        let row = match session.cas_eval(i + 1, text, CasMode::Exact) {
            CasResult::Ok { row } => row,
            CasResult::Error { error, .. } => {
                last = format!("ERR {}", to_value(error).unwrap()["code"].as_str().unwrap());
                continue;
            }
        };
        let row = to_value(row).unwrap();
        last = match row["error"]["code"].as_str() {
            Some(code) => format!("ERR {code}"),
            None => row["output"]["text"].as_str().unwrap_or("").to_owned(),
        };
    }
    last
}

#[test]
fn every_notation_defines_the_same_domain() {
    for definition in [
        "f(x) := x^2, 0 <= x < 5",
        "f(x) := x^2, x >= 0 and x < 5",
        "f(x) := x^2, x >= 0, x < 5",
        "f(x) = x^2, 0 <= x < 5",
        "f(x) = x^2, x >= 0, x < 5",
    ] {
        assert_eq!(run(&[definition, "f(4)"]), "16", "{definition}");
        assert_eq!(run(&[definition, "f(0)"]), "0", "{definition}");
        assert_eq!(run(&[definition, "f(5)"]), "ERR cas.undefinedAt", "{definition}");
        assert_eq!(run(&[definition, "f(-1)"]), "ERR cas.undefinedAt", "{definition}");
    }
}

#[test]
fn one_sided_and_exact_bounds_are_read() {
    assert_eq!(run(&["f(x) := ln(x), x > 0", "f(1)"]), "0");
    assert_eq!(run(&["f(x) := ln(x), x > 0", "f(0)"]), "ERR cas.undefinedAt");
    assert_eq!(run(&["f(x) := x, 0 < x"]), "f(x) = x, x > 0");
    assert_eq!(run(&["f(x) := x^2, x <= 2", "f(3)"]), "ERR cas.undefinedAt");
    assert_eq!(run(&["f(x) := x^2, x <= 2", "f(2)"]), "4");
    assert_eq!(run(&["f(x) := x, 0 < x < e", "f(2)"]), "2");
    assert_eq!(run(&["f(x) := x, 0 < x < e", "f(3)"]), "ERR cas.undefinedAt");
    assert_eq!(run(&["f(x) := x, 0 <= x <= sqrt(2)", "f(2)"]), "ERR cas.undefinedAt");
    assert_eq!(run(&["f(x) := x, 0 <= x <= pi/2", "f(sqrt(2))"]), "sqrt(2)");
}

#[test]
fn the_row_shows_the_domain_as_written() {
    assert_eq!(run(&["f(x) := x^2, 0 <= x <= 3"]), "f(x) = x^2, 0 <= x <= 3");
    assert_eq!(run(&["f(x) := x^2, x >= 0, x < 5"]), "f(x) = x^2, 0 <= x < 5");
}

#[test]
fn a_domain_name_that_does_not_match_the_function_is_refused() {
    assert_eq!(run(&["f(x) := x^2, D_g = [0, 5⟩"]), "ERR parse.inequality");
    assert_eq!(run(&["f(x) := x^2, y > 1"]), "ERR parse.domainVariable");
}

#[test]
fn false_solutions_are_removed_by_the_domain() {
    let f = "f(x) := x^2, 0 <= x <= 3";
    assert_eq!(run(&[f, "Løs(f(x) = 16)"]), "{}");
    assert_eq!(run(&[f, "Løs(f(x) = 4)"]), "x = 2");
    // Åpen ende: nullpunktet ved 0 er ikke med.
    assert_eq!(run(&["f(x) := x^2 - 4x, 0 < x < 5", "Løs(f(x) = 0)"]), "x = 4");
    assert_eq!(run(&["f(x) := (x-1)^2, 0 <= x < 1", "Nullpunkt(f)"]), "{}");
    assert_eq!(run(&[f, "Nullpunkt(f)"]), "A = (0, 0)");
}

#[test]
fn neither_closed_nor_open_ends_are_local_extrema() {
    // Begge ender lukket.
    assert_eq!(run(&["f(x) := x^2, 0 <= x <= 3", "Ekstremalpunkt(f)"]), "{}");
    assert_eq!(run(&["f(x) := 5 - (x-2)^2, 0 <= x <= 1", "Ekstremalpunkt(f)"]), "{}");
    // Åpen ende er aldri et punkt: bare det indre bunnpunktet er igjen.
    assert_eq!(run(&["f(x) := x^2 - 4x, 0 < x < 5", "Ekstremalpunkt(f)"]), "{Bunnpunkt = (2, -4)}");
    // Åpen høyre ende, lukket venstre.
    assert_eq!(run(&["f(x) := (x-1)^2, 0 <= x < 1", "Ekstremalpunkt(f)"]), "{}");
    // Uendelig ende er heller ikke et punkt.
    assert_eq!(run(&["f(x) := ln(x) - x, x > 0", "Ekstremalpunkt(f)"]), "{Toppunkt = (1, -1)}");
}

#[test]
fn a_function_with_a_domain_is_still_differentiable() {
    // Den deriverte er definert der f er (#150).
    assert_eq!(run(&["f(x) := 5 - (x-2)^2, 0 <= x <= 1", "Deriver(f)"]), "4 - 2*x, 0 <= x <= 1");
}

mod in_explore {
    use crate::common::eval;
    use setika_api::{InputResult, Session};

    fn make(s: &mut Session, text: &str) {
        match eval(s, text) {
            InputResult::Ok { .. } => {}
            other => panic!("{text}: {other:?}"),
        }
    }

    fn shown(s: &Session) -> String {
        let all: Vec<String> = s
            .objects()
            .into_iter()
            .filter(|o| o.name.as_deref() != Some("f"))
            .map(|o| {
                format!(
                    "{} = {}",
                    o.text,
                    o.result.iter().map(|r| format!("{r:?}")).collect::<String>()
                )
            })
            .collect();
        all.join(" | ")
    }

    #[test]
    fn open_ends_of_the_graph_are_no_points() {
        let mut s = Session::new();
        make(&mut s, "f(x) = (x-2)^2, 0 <= x < 5");
        make(&mut s, "Ekstremalpunkt(f)");
        let shown = shown(&s);
        assert!(shown.contains("(2, 0)"), "{shown}");
        assert!(!shown.contains("(0, 4)") && !shown.contains("(5, 9)"), "{shown}");
    }

    #[test]
    fn roots_are_taken_inside_the_domain_only() {
        let mut s = Session::new();
        make(&mut s, "f(x) = x^2 - 4, x > 0");
        make(&mut s, "Nullpunkt(f)");
        let shown = shown(&s);
        assert!(shown.contains("(2, 0)"), "{shown}");
        assert!(!shown.contains("-2"), "{shown}");
    }
}

#[test]
fn comma_conditions_in_each_piece() {
    let f = "f(x) := x^2, x >= 0, x < 3; x, x >= 3, x < 4";
    assert_eq!(run(&[f, "f(2)"]), "4");
    assert_eq!(run(&[f, "f(3)"]), "3");
    assert_eq!(run(&[f, "f(4)"]), "ERR cas.undefinedAt");
    assert_eq!(run(&["x ∈ [0, 5]"]), "ERR parse.inequalityExample");
    for text in ["⟨0, 5⟩", "f(x) := x, D_f = [0, 5]"] {
        assert_eq!(run(&[text]), "ERR parse.inequality");
    }
}

#[test]
fn names_and_implicit_products() {
    for input in ["ab", "abc"] {
        assert_eq!(run(&["a := 2", "b := 3", input]), "ERR parse.product");
    }
    // Med mellomrom sier feilen at mellomrom ikke er gange (Q14).
    assert_eq!(run(&["a := 2", "b := 3", "a b"]), "ERR parse.spacedProduct");
    assert_eq!(run(&["acosd(1)"]), "ERR cas.unknownCommand");
    assert_eq!(run(&["spart := 1500*1.04", "spart"]), "1560");
    assert_eq!(run(&["2πr"]), "2*π*r");
    assert_eq!(run(&["a := 2", "k := 3", "f(t) := a e^(kt)", "f(0)"]), "2");
    assert_eq!(run(&["O := (0,0)", "A := (3,4)", "OA"]), "5");
    assert_eq!(run(&["A1 := (0,0)", "B1 := (3,4)", "A1B1"]), "ERR parse.product");
}

/// Q16: en bokstav (med eller uten indeks) foran funksjonens egen variabel eller variabelen
/// `Løs` og `LøsODE` løser for, er et produkt.
#[test]
fn a_letter_times_the_solved_variable_is_a_product() {
    // Navn med indeks foran funksjonens variabel.
    assert_eq!(run(&["v_0 := 3", "g := 10", "s(t) := v_0 t - g t^2/2", "s(1)"]), "-2");
    assert_eq!(run(&["k_1 := 2", "h(x) := k_1 x", "h(4)"]), "8");
    // Variabelen `Løs` løser for.
    assert_eq!(run(&["a := 2", "Løs(a t^2 = 8; t)"]), "t = -2 ∨ t = 2");
    // Uten variabelen etter semikolonet er `a t` fortsatt to navn som må skilles.
    assert_eq!(run(&["a := 2", "Løs(a t^2 = 8)"]), "ERR parse.spacedProduct");
    // En indeksert bokstav alene foran en vilkårlig bokstav er heller ikke et produkt (Q2).
    assert_eq!(run(&["v_0 := 3", "t := 2", "v_0 t"]), "ERR parse.spacedProduct");
    // Den ukjente funksjonen i en differensiallikning.
    assert_eq!(
        run(&["k := 2", "LøsODE(N' = k N*(500 - N))"]),
        "N = 500/(C_1*e^(-1000*x) + 1) ∨ N = 0"
    );
    // Bare den ukjente: `k m` er fortsatt to navn.
    assert_eq!(run(&["k := 2", "m := 3", "LøsODE(N' = k m N)"]), "ERR parse.spacedProduct");
}

#[test]
fn looking_up_a_value_keeps_the_existing_object() {
    for (definition, query, value) in [
        ("P := (4, -1)", "P", "(4, -1)"),
        ("u := [3, 4]", "u", "[3, 4]"),
        ("f(x) := x^2, x >= 3, x < 7", "f(x)", "f(x) = x^2, 3 <= x < 7"),
    ] {
        let mut session = Session::new();
        session.cas_eval(1, definition, CasMode::Exact);
        let CasResult::Ok { row } = session.cas_eval(2, query, CasMode::Exact) else {
            panic!("{query}")
        };
        assert!(row.object.is_none(), "{query}");
        assert_eq!(row.output.unwrap().text, value);
    }
}

#[test]
fn builtins_are_factors_with_or_without_spaces() {
    for (input, expected) in [
        ("sin x", "sin(x)"),
        ("ln x", "ln(x)"),
        ("sinx", "sin(x)"),
        ("2 sin x cos x", "2*cos(x)*sin(x)"),
        ("xsin(x)", "x*sin(x)"),
        ("xcos(x)", "x*cos(x)"),
        ("f(x) := x ln x", "f(x) = x*ln(x)"),
    ] {
        // Uttrykk uten navn er uttrykk, ikke funksjoner (D344 K1).
        let expected =
            expected.strip_prefix("f(x) = ").map_or(expected.to_owned(), |e| format!("f(x) = {e}"));
        assert_eq!(run(&[input]), expected, "{input}");
    }
}

fn parse_error(input: &str) -> serde_json::Value {
    let CasResult::Error { error, .. } = Session::new().cas_eval(1, input, CasMode::Exact) else {
        panic!("{input}")
    };
    to_value(error).unwrap()
}

#[test]
fn suggestions_cover_the_whole_unknown_word() {
    for name in ["del", "fem", "meter", "lengde", "vekt", "pris", "spart"] {
        let err = parse_error(name);
        assert_eq!(err["params"]["name"], name);
        let err = parse_error(&format!("{name} = 4"));
        assert_eq!(err["params"]["suggestion"], format!("{name} := 4"));
    }
}

#[test]
fn solve_suggestions_can_be_used_directly() {
    for tail in ["x > 0", "0; 5"] {
        let err = parse_error(&format!("Løs(x^2 = 4; x; {tail})"));
        let input = err["params"]["example"].as_str().unwrap();
        assert_eq!(run(&[input]), "x = 2", "{input}");
    }
}

#[test]
fn pair_hint_survives_a_point_error() {
    for input in ["3*(1 + 0,5x)", "g(x) := 2(1 + 0,5x)", "(1200 + 0,45x)/x"] {
        let CasResult::Ok { row } = Session::new().cas_eval(1, input, CasMode::Exact) else {
            panic!("{input}")
        };
        assert!(row.error.is_some());
        assert_eq!(row.decimal_suggestion, Some(input.replace(',', ".")));
    }
}

#[test]
fn normal_keeps_mean_and_standard_deviation_separate() {
    let CasResult::Ok { row } = Session::new().cas_eval(1, "Normal(0,1,1,96)", CasMode::Exact)
    else {
        panic!()
    };
    assert_eq!(row.decimal_suggestion.as_deref(), Some("Normal(0,1,1.96)"));
}

/// Q10: desimalkomma i sannsynlighetskommandoene gir hintet også når de andre argumentene
/// står skilt med komma og mellomrom, og i `Løs` uten andre argumenter.
#[test]
fn a_spaced_call_with_a_decimal_comma_gets_the_hint() {
    for (input, fixed) in [
        ("Binomisk(10, 0,3, 2)", "Binomisk(10, 0.3, 2)"),
        ("Normal(0, 1, 1,96)", "Normal(0, 1, 1.96)"),
    ] {
        let CasResult::Ok { row } = Session::new().cas_eval(1, input, CasMode::Exact) else {
            panic!("{input}")
        };
        assert_eq!(row.decimal_suggestion.as_deref(), Some(fixed), "{input}");
    }
    for input in [
        "Binomisk(10, 3, 2)",
        "Binomisk(10, 0.3, 0,1)",
        "Poisson(3, 0,1)",
        "Normal(0, 1, 2,1)",
        "(1, 2)",
        "Løs(x^2 = 4)",
    ] {
        let CasResult::Ok { row } = Session::new().cas_eval(1, input, CasMode::Exact) else {
            panic!("{input}")
        };
        assert_eq!(row.decimal_suggestion, None, "{input}");
    }
    // E46: i `Løs` deler kommaet likningen i et ledd uten `=`; det er feilen med punktum.
    assert_eq!(parse_error("Løs(x^2 = 2,25)")["code"], "decimalComma");
    // Semikolon: forslaget peker på punktum, ikke på et kall med fem argumenter.
    assert_eq!(parse_error("Normal(0; 1; 1,96)")["code"], "decimalComma");
    // `Løs` beholder parserens forslag med søkeområdet.
    let solve = parse_error("Løs(x^2 = 4; x; 0,10)");
    assert_eq!(solve["code"], "parse.semicolonTwice");
    assert_eq!(solve["params"]["example"], "Løs(x^2 = 4, 0 <= x <= 10; x)");
}

/// Et kommandonavn som ligger nær et kjent, får «Mente du …?»; andre får bare «Ukjent».
#[test]
fn an_unknown_command_near_a_known_one_is_suggested() {
    assert_eq!(run(&["Løøs(x^2=4)"]), "ERR cas.unknownCommandNear");
    assert_eq!(run(&["Derivr(x^2)"]), "ERR cas.unknownCommandNear");
    assert_eq!(run(&["Tull(x, 2)"]), "ERR cas.unknownCommand");
}

/// Produktgruppen (E55 K1/K4, E59 F4, L2-C-11): e etter en definert bokstav er et produkt (Q11);
/// unntaket for variabelen `Løs` løser for gjelder bare inni kallet; bokstaver foran en innebygd
/// funksjon og tall etter mellomrom får forslag om gangetegn.
#[test]
fn products_without_a_sign_get_the_rule_and_a_suggestion() {
    assert_eq!(run(&["k := 2", "ke"]), "2*e");
    assert_eq!(run(&["be = 5"]), "ERR parse.product");
    assert_eq!(run(&["{Løs(a t = 8; t), b t}"]), "ERR parse.spacedProduct");
    assert_eq!(run(&["axsin(x)"]), "ERR parse.product");
    assert_eq!(run(&["Løs(x 2^x = 1)"]), "ERR parse.spacedProduct");
    assert_eq!(run(&["Sum(k 0.5^k; k, 1, ∞)"]), "ERR parse.spacedProduct");
}

/// E55 K2 og O11: et ord av kjente navn får produktet eller kommandoen som forslag, ikke `:=`.
#[test]
fn words_of_known_names_suggest_what_they_are() {
    let suggestion = |rows: &[&str]| {
        let mut session = Session::new();
        let (last, before) = rows.split_last().unwrap();
        for (i, row) in before.iter().enumerate() {
            session.cas_eval(i + 1, row, CasMode::Exact);
        }
        let CasResult::Error { error, .. } = session.cas_eval(99, last, CasMode::Exact) else {
            panic!("{last}")
        };
        to_value(error).unwrap()["params"]["suggestion"].clone()
    };
    assert_eq!(suggestion(&["a := 2", "b := 3", "ab = 6"]), "a*b");
    assert_eq!(suggestion(&["a := 2", "b := 3", "ab ="]), "a*b");
    let polygon = ["A := (0, 0)", "B := (1, 0)", "C := (0, 1)", "ABC"];
    assert_eq!(suggestion(&polygon), "Mangekant(A, B, C)");
    assert_eq!(suggestion(&["pris = 4"]), "pris := 4");
}

/// D345: tallet i «Ikke definert for x = −1.» står med ekte minus, ikke bindestrek, slik svar
/// vises.
#[test]
fn undefined_at_shows_a_true_minus() {
    let mut session = Session::new();
    session.cas_eval(1, "f(x) := x^2, 0 <= x < 5", CasMode::Exact);
    let row = match session.cas_eval(2, "f(-1)", CasMode::Exact) {
        CasResult::Ok { row } => to_value(row).unwrap(),
        CasResult::Error { error, .. } => panic!("{:?}", to_value(error)),
    };
    let error = &row["error"];
    assert_eq!(error["code"], "cas.undefinedAt", "{row}");
    assert_eq!(error["params"]["value"], "\u{2212}1", "{row}");
    assert_eq!(error["params"]["variable"], "x", "{row}");
}

/// D358 Q1 (E142, E141): et tall utenfor definisjonsmengden til en funksjon gir en feilmelding,
/// ikke et komplekst eller uregnet svar. Rader som selv regner med komplekse tall, står som før.
#[test]
fn a_number_outside_the_domain_of_a_function_is_an_error() {
    assert_eq!(run(&["f(x) := sqrt(x)", "f(-4)"]), "ERR cas.undefinedAt");
    assert_eq!(run(&["g(x) := ln(x)", "2*g(-1)"]), "ERR cas.undefinedAt");
    assert_eq!(run(&["h(x) := asin(x)", "h(2)"]), "ERR cas.undefinedAt");
    for outside in [
        "sqrt(-4)",
        "(-4)^(1/2)",
        "ln(-1)",
        "log(-2)",
        "asin(2)",
        "acos(2)",
        "atan2(0, 0)",
        "gcd(2.5, 5)",
        "a := sqrt(-4)",
    ] {
        assert_eq!(run(&[outside]), "ERR cas.outsideDomain", "{outside}");
    }
    for (row, answer) in [
        ("(-8)^(1/3)", "-2"),
        ("f(x) := sqrt(x)", "f(x) = sqrt(x)"),
        ("sqrt(-4)*i", "-2"),
        ("(2 + i)^2", "3 + 4*i"),
        ("e^(i*pi)", "-1"),
        ("Re(3 + 2i)", "3"),
        ("Arg(1 + i)", "π/4"),
        ("CFaktoriser(x^2 + 4)", "(x - 2*i)*(x + 2*i)"),
        ("KLøs(x^2 + 1 = 0)", "x = -i ∨ x = i"),
        ("Løs(x^3 - 3x + 1 = 0)", "x = 2*cos(10*π/9) ∨ x = 2*cos(4*π/9) ∨ x = 2*cos(2*π/9)"),
    ] {
        assert_eq!(run(&[row]), answer, "{row}");
    }
}

/// Rettingsrunden for E142: en rad som bruker en kompleks definisjon, også gjennom en annen
/// definisjon eller `$n`, regnes som før (F1). I `Hvis` sjekkes bare grenen som velges (F2). En
/// avrundingsrest ved grensen er ikke et brudd, men et tall utenfor er det fortsatt (F3).
#[test]
fn only_the_value_that_is_computed_is_checked_against_the_domain() {
    assert_eq!(run(&["c := 2 + i", "c + 1"]), "3 + i");
    assert_eq!(run(&["c := 2 + i", "w := c^2", "w + 1"]), "4 + 4*i");
    assert_eq!(run(&["c := 2 + i", "c*2", "$2 + 1"]), "5 + 2*i");
    assert_eq!(run(&["c := 2 + i", "f(x) := x + c", "f(1)"]), "3 + i");
    assert_eq!(run(&["Hvis(1 > 0, 2, sqrt(-1))"]), "2");
    assert_eq!(run(&["Hvis(sin(pi) > 0, sqrt(-1), 2)"]), "2");
    assert_eq!(run(&["g(x) := Hvis(x > 0, 1, sqrt(-1))", "g(1)"]), "1");
    assert_eq!(run(&["Hvis(1 < 0, 2, sqrt(-1))"]), "ERR cas.outsideDomain");
    assert_eq!(run(&["f(x) := sqrt(x)", "Hvis(1 > 0, 2, f(-4))"]), "2");
    assert_eq!(run(&["f(x) := sqrt(x)", "Hvis(1 < 0, 2, f(-4))"]), "ERR cas.undefinedAt");
    // Parameteren er ikke tallet med samme navn.
    assert_eq!(run(&["a := 2 + i", "f(a) := sqrt(a)", "f(-4)"]), "ERR cas.undefinedAt");
    assert_eq!(run(&["p(x) := sqrt(-x), x < 0; sqrt(x), x >= 0", "p(-4)"]), "2");
    for (row, answer) in [
        ("sqrt(-sin(pi))", "0"),
        ("(-sin(pi))^(1/2)", "0"),
        ("sqrt(0.3 - 0.1 - 0.2)", "0"),
        ("asin(sqrt(2)/2*sqrt(2))", "π/2"),
        ("acos(-sqrt(2)*sqrt(2)/2)", "π"),
        ("asin(sin(pi/2))", "π/2"),
        ("acos(cos(0))", "0"),
    ] {
        assert_eq!(run(&[row]), answer, "{row}");
    }
    for outside in ["sqrt(-0.0000000000001)", "asin(1.0000000000001)", "ln(-0.0000000000001)"] {
        assert_eq!(run(&[outside]), "ERR cas.outsideDomain", "{outside}");
    }
}
