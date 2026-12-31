//! Samme situasjon gir samme svar i alle geometrikommandoene: skrevet rett inn, med navn og med
//! `$n`, i planet og i rommet.

use serde_json::{Value, to_value};
use setika_api::{CasMode, CasResult, SurfaceKind};

/// Svaret på den siste av radene (skilt med `;;`): linjene som `tegn verdi`, feilkoden med `!`
/// foran, og merknaden i klammer.
fn answer(kind: SurfaceKind, rows: &str) -> String {
    let mut session = crate::common::ten_digits_on(kind);
    let mut settings = session.settings();
    settings.angle_unit = setika_doc::AngleUnit::Degrees;
    session.set_settings(settings);
    let mut last = Value::Null;
    for (i, text) in rows.split(";;").map(str::trim).enumerate() {
        last = match session.cas_eval(i + 1, text, CasMode::Exact) {
            CasResult::Ok { row } => to_value(row).unwrap(),
            CasResult::Error { error, .. } => return format!("!{}", error.code),
        };
    }
    if let Some(code) = last["error"]["code"].as_str() {
        return format!("!{code}");
    }
    let mut shown: Vec<String> = last["result"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            let sign = match l["sign"].as_str().unwrap() {
                "equals" => "=",
                "approx" => "≈",
                "gives" => "→",
                other => other,
            };
            format!("{sign} {}", l["value"]["text"].as_str().unwrap())
        })
        .collect();
    if let Some(code) = last["note"]["code"].as_str() {
        shown.push(format!("[{code}]"));
    }
    shown.join(" | ")
}

fn check(kind: SurfaceKind, cases: &[(&str, &str)]) {
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|(rows, expected)| {
            let got = answer(kind, rows);
            (got != *expected).then(|| format!("{rows}\n    ventet: {expected}\n    fikk:   {got}"))
        })
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

pub(crate) fn plane(cases: &[(&str, &str)]) {
    check(SurfaceKind::Plane, cases);
}

pub(crate) fn space(cases: &[(&str, &str)]) {
    check(SurfaceKind::Space, cases);
}

/// Vinkelen av linjer, punkter og vektorer er i grader også når de kommer fra `$n` eller navn, og
/// når vinkelen står inne i et uttrykk.
#[test]
fn angles_of_references_and_names_are_in_degrees() {
    plane(&[
        ("y = x ;; y = 0 ;; Vinkel($1, $2)", "= 45°"),
        ("y = x ;; y = 0 ;; 2*Vinkel($1, $2)", "= 90°"),
        ("y = x ;; y = 0 ;; sin(Vinkel($1, $2))", "= sqrt(2)/2"),
        ("y = x ;; y = 0 ;; g = Vinkel($1, $2) ;; g + 10°", "= 55°"),
        ("[1, 1] ;; [1, 0] ;; sin(Vinkel($1, $2))", "= sqrt(2)/2"),
        ("(5, 0) ;; (0, 0) ;; (0, 2) ;; 3*sin(Vinkel($1, $2, $3))", "= 3"),
        ("l: y = x ;; m: y = 0 ;; Vinkel(l, m)", "→ α = 45°"),
    ]);
    space(&[
        ("u = (1, 0, 0) ;; v = (1, 1, 0) ;; Vinkel(u, v)", "= 45°"),
        ("u = (1, 0, 0) ;; v = (1, 1, 0) ;; cos(Vinkel(u, v))", "= sqrt(2)/2"),
        ("(1, 0, 0) ;; (1, 1, 0) ;; Vinkel($1, $2)", "= 45°"),
        ("p: x + y = 1 ;; q: x = 0 ;; Vinkel(p, q)", "→ α = 45°"),
        ("x + y = 1 ;; x = 0 ;; Vinkel($1, $2)", "= 45°"),
    ]);
}

/// Et mål av objekter eller `$n` foran `=` er en likning, ikke en funksjon med parametrene `$1` og
/// `A`; plassholderen for `$n` vises aldri.
#[test]
fn a_measure_before_the_equals_sign_is_an_equation() {
    plane(&[
        ("y = x ;; y = 0 ;; Vinkel($1, $2) = 45°", "!cas.equalsIsNotACheck"),
        ("y = x ;; y = 0 ;; Vinkel($1, $2) == 45°", "→ true"),
        ("(1, 1) ;; (4, 5) ;; Avstand($1, $2) = x", "→ 5 = x"),
        ("A = (1, 1) ;; B = (4, 5) ;; Avstand(A, B) = x", "→ l: 5 = x"),
        ("(1, 1) ;; f($1) := 3", "!parse.walrusLeft"),
        ("Areal(r) = r^2", "→ Areal(r) = r^2"),
    ]);
}

/// Rekkefølgen på argumentene har ingenting å si, heller ikke når linjen er loddrett.
#[test]
fn a_vertical_line_meets_a_graph_in_either_order() {
    plane(&[
        ("Skjæring(x = 2, x^2)", "→ A = (2, 4)"),
        ("Skjæring(x^2, x = 2)", "→ A = (2, 4)"),
        ("f(x) = 1/x ;; Skjæring(x = 2, f)", "→ A = (2, 1/2)"),
        ("x = 2 ;; x^2 ;; Skjæring($1, $2)", "→ A = (2, 4)"),
        ("Skjæring(Linje((2, 0), (2, 1)), x^2)", "→ A = (2, 4)"),
        ("Skjæring(x = -1, sqrt(x))", "!row.noCrossing"),
    ]);
}

/// En tangent og en sirkel som så vidt berører hverandre, har ett felles punkt, også når tallene
/// er avrundet; to nære punkter er fortsatt to.
#[test]
fn a_tangent_touches_once() {
    plane(&[
        ("Skjæring(x^2 + y^2 = 9, y = 3)", "→ A = (0, 3)"),
        ("Skjæring(Sirkel((1, 0), 3), y = 3)", "→ A = (1, 3)"),
        // Radien er et desimaltall, og svaret skrives med desimaler (D45).
        ("Skjæring(Sirkel((0, 0), 0.5), y = 0)", "→ A = (-0.5, 0) | → B = (0.5, 0)"),
        ("Skjæring(Sirkel((0.5, 0), 1), y = 0)", "→ A = (-0.5, 0) | → B = (1.5, 0)"),
        ("Skjæring(Sirkel((0, 0), 2), Sirkel((5, 0), 3), 1)", "→ A = (2, 0)"),
        ("c = Sirkel((1, 0), 3) ;; l: x = 4 ;; Skjæring(c, l)", "→ A = (4, 0)"),
        (
            "Skjæring(Sirkel((0, 0), 2), y = 1.99999)",
            "→ A ≈ (-0.006324547415, 1.99999) | → B ≈ (0.006324547415, 1.99999)",
        ),
    ]);
}

/// Objekter som faller sammen, har felles punkter overalt. Det sier raden enten objektene har navn,
/// er skrevet rett inn eller kommer fra `$n`; objekter som ikke møtes, skjærer ikke hverandre.
#[test]
fn coinciding_objects_are_told_apart_from_objects_that_never_meet() {
    plane(&[
        ("Skjæring(Sirkel((0, 0), 3), Sirkel((0, 0), 3))", "[row.coincide]"),
        ("Skjæring(Sirkel((0, 0), 3), x^2 + y^2 = 9)", "[row.coincide]"),
        ("A = (1, 0) ;; Skjæring(Sirkel(A, 3), Sirkel(A, 3))", "[row.coincide]"),
        ("A = (1, 0) ;; Skjæring(Sirkel(A, 3), Sirkel(A, 1))", "[row.noCrossing]"),
        ("A = (1, 0) ;; Skjæring(Linje(A, (2, 0)), y = 1)", "[row.noCrossing]"),
        ("x^2 + y^2 = 9 ;; x^2 + y^2 = 9 ;; Skjæring($1, $2)", "[row.coincide]"),
    ]);
    space(&[
        ("Skjæring(Linje((0, 0, 0), (1, 2, 1)), Linje((2, 4, 2), (3, 6, 3)))", "[row.coincide]"),
        ("Skjæring(Plan(z = 0), z = 0)", "[row.coincide]"),
        ("Skjæring(z = 0, Linje((0, 0, 0), (1, 2, 0)))", "[row.coincide]"),
        ("x + y = 1 ;; 2x + 2y = 2 ;; Skjæring($1, $2)", "[row.coincide]"),
        ("Skjæring(z = 0, z = 1)", "[row.noCrossing]"),
    ]);
}

/// Et ja/nei-spørsmål om retninger svarer likt for linjer, vektorer og plan, enten de har navn, er
/// skrevet rett inn eller kommer fra `$n`.
#[test]
fn directions_are_compared_however_they_are_written() {
    plane(&[
        ("ErParallell(y = 3x + 1, y = 3x - 2)", "→ true"),
        ("ErParallell(Linje((0, 0), (1, 3)), y = 3x - 2)", "→ true"),
        ("ErParallell(Vektor((0, 0), (1, 3)), Vektor((1, 1), (2, 5)))", "→ false"),
        ("A = (0, 0) ;; B = (1, 3) ;; ErParallell(Vektor(A, B), [2, 6])", "→ true"),
        ("y = 3x ;; y = -x/3 + 1 ;; ErVinkelrett($1, $2)", "→ true"),
        ("p = ErVinkelrett(y = 3x, y = x)", "→ false"),
    ]);
    space(&[
        (
            "l = Linje((0, 0, 0), (1, 2, 1)) ;; m = Linje((0, 0, 1), (1, 2, 2)) ;; ErParallell(l, m)",
            "→ true",
        ),
        ("l = Linje((0, 0, 0), (1, 2, 1)) ;; ErParallell(l, x + 2y + z = 1)", "→ false"),
        ("l = Linje((0, 0, 0), (1, 2, 1)) ;; ErVinkelrett(l, x + 2y + z = 1)", "→ true"),
        ("ErParallell(Linje((0, 0, 0), (1, 1, 0)), z = 2)", "→ true"),
        ("ErParallell(z = 0, z = 2)", "→ true"),
        ("ErVinkelrett(z = 0, x = 2)", "→ true"),
        ("ErParallell(Vektor((0, 0, 0), (1, 2, 1)), [2, 4, 2])", "→ true"),
        ("P = (1, 2, 3) ;; ErParallell(P, z = 1)", "!cas.usage"),
    ]);
}

/// Vinkelen, lengden, arealet, omkretsen, volumet og overflaten av en figur er det samme svaret,
/// eksakt når det kan være det, enten figuren er skrevet rett inn, har navn eller står i et uttrykk.
#[test]
fn a_figure_written_in_a_measure_is_measured_like_a_named_one() {
    plane(&[
        ("Vinkel(Linje((0, 1), (1, 3)), y = x)", "= acos(3*sqrt(10)/10) | ≈ 18.43494882°"),
        (
            "l = Linje((0, 1), (1, 3)) ;; m: y = x ;; Vinkel(l, m)",
            "→ α = acos(3*sqrt(10)/10) | ≈ 18.43494882°",
        ),
        ("Vinkel(Vektor((0, 0), (1, 1)), [1, 0])", "= 45°"),
        ("Vinkel(Stråle((0, 0), (1, 1)), y = 0)", "= 45°"),
        ("cos(Vinkel(Linje((0, 0), (1, 1)), y = 0))", "= sqrt(2)/2"),
        // To stykker uten en hel linje kan ha en stump vinkel mellom seg.
        ("Vinkel(Linjestykke((0, 0), (1, 0)), Linjestykke((0, 0), (1, 1)))", "!geo.angleOfPieces"),
        ("Lengde(Linjestykke((0, 0), (2, 2)))", "= 2*sqrt(2)"),
        ("s = Linjestykke((0, 0), (2, 2)) ;; 3*Lengde(s)", "= 6*sqrt(2)"),
        ("A = (0, 0) ;; B = (6, 0) ;; C = (0, 8) ;; Omkrets(Mangekant(A, B, C))", "= 24"),
        ("Areal(Mangekant((0, 0), (1, 0), (2, 1) + [2, 2], (0, 3)))", "= 15/2"),
        ("Areal(x^2 + y^2 = 5)", "= 5*π"),
        ("Omkrets(x^2 + y^2 = 9)", "= 6*π"),
        ("k: x^2 + y^2 = 9 ;; Omkrets(k)", "= 6*π"),
        ("Areal(x^2/25 + y^2/4 = 1)", "= 10*π"),
        ("2*Areal(Sirkel((0, 0), 3))", "= 18*π"),
        ("a = 3 ;; Areal(Sirkel((0, 0), a))", "= 9*π"),
        ("a := 3 ;; Areal(Sirkel((0, 0), a))", "= 9*π"),
    ]);
    space(&[
        ("Volum(Prisme(Mangekant((0, 0, 0), (2, 0, 0), (0, 3, 0)), 4))", "= 12"),
        ("Lengde(Linjestykke((0, 0, 0), (1, 1, 1)))", "= sqrt(3)"),
        ("Vinkel(Vektor((0, 0, 0), (1, 1, 0)), [1, 0, 0])", "= 45°"),
        (
            "T = Mangekant((1, 0, 0), (1, 1, 1), (0, 3, 0)) ;; Omkrets(T)",
            "= sqrt(2) + sqrt(6) + sqrt(10)",
        ),
    ]);
}

/// Et mål som ikke finnes, sier det; raden står ikke tom.
#[test]
fn a_measure_that_does_not_exist_says_so() {
    plane(&[
        ("Areal(Sirkel((0, 0), -3))", "!cas.undefined"),
        ("Omkrets(Sirkel((0, 0), -3))", "!cas.undefined"),
        ("Radius(x^2/25 + y^2/4 = 1)", "!cas.usage"),
        ("k: x^2/25 + y^2/4 = 1 ;; Radius(k)", "!cas.usage"),
        ("Areal(x^2 + y^2 = -2)", "!cas.undefined"),
        // En ellipse har en omkrets, men Setika regner den ikke ut.
        ("Omkrets(x^2/25 + y^2/4 = 1)", "!cas.usage"),
    ]);
}

/// Likningen til en kule er en kule i alle kommandoene, med og uten navn; en annen flate er det ikke.
#[test]
fn the_equation_of_a_sphere_is_a_sphere() {
    space(&[
        ("Volum(x^2 + y^2 + z^2 = 4)", "= 32*π/3"),
        ("k: (x - 1)^2 + y^2 + z^2 = 4 ;; Overflate(k)", "= 16*π"),
        ("x^2 + y^2 + z^2 = 4 ;; Volum($1)", "= 32*π/3"),
        ("Skjæring(x^2 + y^2 + z^2 = 4, z = 1)", "→ c = M = (0, 0, 1), r = sqrt(3)"),
        (
            "k: x^2 + y^2 + z^2 = 4 ;; Skjæring(k, Linje((0, 0, 0), (0, 1, 0)))",
            "→ A = (0, -2, 0) | → B = (0, 2, 0)",
        ),
        // Radien taper ikke siffer når sentrum ligger langt fra origo.
        ("Volum((x - 100000000)^2 + y^2 + z^2 = 9)", "= 36*π"),
        ("Overflate(x^2 + y^2 + z^2 - 2x = 8)", "= 36*π"),
        ("Volum(x^2 + 2y^2 + z^2 = 4)", "!cas.usage"),
        ("Skjæring(z = x^2 + y^2, z = 1)", "!geo.invalidDefinition"),
    ]);
}

/// Skjæringslinjen mellom to plan har kryssproduktet av de skrevne normalene som retning.
#[test]
fn the_line_between_two_planes_keeps_whole_numbers() {
    space(&[
        ("Skjæring(x + y + z = 1, z = 0)", "→ l = (1/2, 1/2, 0) + t·[1, -1, 0]"),
        ("p: 2x + y = 0 ;; q: x + z = 0 ;; Skjæring(p, q)", "→ l = (0, 0, 0) + t·[1, -2, -1]"),
    ]);
}

/// `x` og et tall er grafene `y = x` og `y = 4` i en skjæring, som uttrykket `x^2` er `y = x^2`.
#[test]
fn x_and_numbers_are_graphs_in_an_intersection() {
    plane(&[
        ("Skjæring(x^2, x)", "→ A = (0, 0) | → B = (1, 1)"),
        ("f(x) = x^2 ;; Skjæring(x, f)", "→ A = (0, 0) | → B = (1, 1)"),
        ("x ;; x^2 ;; Skjæring($1, $2)", "→ A = (0, 0) | → B = (1, 1)"),
        ("GrafSkjæring(x^2, x, 2, -5, 5)", "→ A = (1, 1)"),
        ("f(x) = x^2 ;; Skjæring(f, 4)", "→ A = (-2, 4) | → B = (2, 4)"),
        ("a := 4 ;; Skjæring(x^2, a)", "→ A = (-2, 4) | → B = (2, 4)"),
        ("4 ;; x^2 ;; Skjæring($1, $2)", "→ A = (-2, 4) | → B = (2, 4)"),
        ("Skjæring(x^2, 0)", "→ A = (0, 0)"),
        ("P := Skjæring(x^2, 4, 2) ;; P", "= (2, 4)"),
        ("SkjæringYAkse(4)", "→ A = (0, 4)"),
        ("SkjæringYAkse(x)", "→ A = (0, 0)"),
        ("Skjæring(x, x)", "[row.coincide]"),
        ("Avstand((0, 2), x)", "!cas.usageHelp"),
    ]);
    space(&[("Skjæring(z, Kule((0, 0, 0), 2))", "!cas.usageHelp")]);
}

/// Et tall som mangler inne i et skrevet objekt, sies fra om med navnet, ikke med et ekko.
#[test]
fn an_unknown_number_in_a_written_figure_is_named() {
    plane(&[
        ("Areal(Sirkel((0, 0), r))", "!unknownName"),
        ("Løs(Areal(Sirkel((0, 0), r)) = 4)", "!unknownName"),
        ("c := Sirkel((0, 0), r) ;; Areal(c)", "!unknownName"),
        ("f(x) = k*x ;; Skjæring(f, x^2)", "!unknownName"),
        ("Areal(Sirkel((0, 0), 2))", "= 4*π"),
        ("r := 2 ;; Areal(Sirkel((0, 0), r))", "= 4*π"),
    ]);
    space(&[("Volum(Kule((0, 0, 0), r))", "!unknownName")]);
}

/// Mangler tallet i en konstruksjon, tilbyr raden glideren (D364).
#[test]
fn a_construction_with_an_unknown_number_offers_a_slider() {
    for (call, name) in [
        ("Skjæring(x^2, a*x)", "a"),
        ("SkjæringYAkse(x + a)", "a"),
        ("Sirkel((0, 0), r)", "r"),
        ("Mangekant((0, 0), (a, 0), (0, 2))", "a"),
    ] {
        let mut session = crate::common::ten_digits_on(SurfaceKind::Plane);
        let CasResult::Ok { row } = session.cas_eval(1, call, CasMode::Exact) else {
            panic!("{call}")
        };
        let row = to_value(row).unwrap();
        assert_eq!(row["undefinedNames"], serde_json::json!([name]), "{call}: {row}");
        assert_eq!(row["result"], serde_json::json!([]), "{call}: {row}");
    }
}

/// En skrevet hyperbel har de samme asymptotene som en med navn. En ellipse har ingen.
#[test]
fn a_written_hyperbola_has_asymptotes() {
    let lines = "→ l: y = -sqrt(5)*x/2 | → m: y = sqrt(5)*x/2 | ≈ m: y = 1.118033989x";
    plane(&[
        ("Asymptote(Hyperbel((-3, 0), (3, 0), 2))", lines),
        ("Asymptote(x^2/4 - y^2/5 = 1)", lines),
        ("x^2/4 - y^2/5 = 1 ;; Asymptote($1)", lines),
        ("h: x^2/4 - y^2/5 = 1 ;; Asymptote(h)", lines),
        ("Asymptote(x^2 + y^2 = 4)", "!row.noPoints"),
        ("k = Ellipse((-3, 0), (3, 0), 5) ;; Asymptote(k)", "!row.noPoints"),
        ("Asymptote(1/x)", "→ {x = 0, y = 0}"),
    ]);
}

/// Begge punktene er eksakte: brennpunktene til et skrevet kjeglesnitt og møtepunktene til to
/// sirkler.
#[test]
fn both_points_of_a_conic_are_exact() {
    plane(&[
        ("Brennpunkt(x^2/25 + y^2/16 = 1)", "→ A = (-3, 0) | → B = (3, 0)"),
        ("Brennpunkt(x^2/9 + y^2/16 = 1)", "→ A = (0, -sqrt(7)) | → B = (0, sqrt(7))"),
        ("Brennpunkt(x^2/25 + y^2/16 = 1, 2)", "→ A = (3, 0)"),
        ("Skjæring(Sirkel((0, 0), 5), Sirkel((6, 0), 5))", "→ A = (3, 4) | → B = (3, -4)"),
        (
            "Skjæring(Sirkel((0, 0), 2), Sirkel((1, 0), 2))",
            "→ A = (1/2, sqrt(15)/2) | → B = (1/2, -sqrt(15)/2)",
        ),
    ]);
}

/// Skjæringen bruker den samme sirkelen og linjen som raden viser: også når sirkelen går gjennom tre
/// punkter, er laget med passer eller har et konstruert sentrum, og når linjen er en midtnormal
/// eller en normal.
#[test]
fn a_crossing_is_as_exact_as_the_rows_above() {
    let points = "A = (0, 0) ;; B = (2, 0) ;; C = (3, 1) ;; ";
    let ends = |rows: &str, answer: &str| {
        plane(&[(&format!("{points}{rows}"), answer)]);
    };
    let around_one = "→ D = (1 - sqrt(3), 1) | → E = (1 + sqrt(3), 1)";
    ends("M = Midtpunkt(A, B) ;; c = Sirkel(M, 2) ;; Skjæring(c, y = 1)", around_one);
    ends("M = Midtpunkt(A, B) ;; Skjæring(Sirkel(M, 2), y = 1)", around_one);
    let around_three = "→ D = (3 - sqrt(3), 0) | → E = (3 + sqrt(3), 0)";
    ends("c = Passer(A, B, C) ;; Skjæring(c, y = 0)", around_three);
    ends("c = Sirkel(C, Avstand(A, B)) ;; Skjæring(c, y = 0)", around_three);
    ends(
        "l = Midtnormal(A, B) ;; Skjæring(l, Sirkel(A, 2))",
        "→ D = (1, -sqrt(3)) | → E = (1, sqrt(3))",
    );
    ends(
        "l = Linje(A, (1, 3)) ;; m = Vinkelrett(l, B) ;; Skjæring(m, y = x^2)",
        "→ D = (-1, 1) | → E = (2/3, 4/9)",
    );
    plane(&[
        (
            "c = Sirkel((0, 0), (2, 0), (0, 2)) ;; Skjæring(c, y = 1)",
            "→ A = (1 - sqrt(2), 1) | → B = (1 + sqrt(2), 1)",
        ),
        (
            "Skjæring(Sirkel((0, 0), (2, 0), (0, 2)), y = 1)",
            "→ A = (1 - sqrt(2), 1) | → B = (1 + sqrt(2), 1)",
        ),
        ("Skjæring(Sirkel((1, 1), (0, 0)), Sirkel((2, 0), 2))", "→ A = (2, 2) | → B = (0, 0)"),
    ]);
}

/// En vektor og en mangekant skrevet med røtter måles eksakt, og en kommando for en annen figur gir
/// skrivemåten.
#[test]
fn written_measures_stay_exact() {
    plane(&[
        ("Lengde(Vektor((0, 0), (4, 2)))", "= 2*sqrt(5)"),
        ("A = (0, 0) ;; B = (4, 2) ;; Lengde(Vektor(A, B))", "= 2*sqrt(5)"),
        ("Omkrets(Mangekant((0, 0), (1, 0), (0, sqrt(2))))", "= 1 + sqrt(2) + sqrt(3)"),
        ("Lengde(Sirkel((0, 0), 2))", "!cas.usage"),
        ("Omkrets(Linjestykke((0, 0), (1, 1)))", "!cas.usage"),
        ("r(t) := [t^2, 2t] ;; Tangent(r, 1)", "!cas.notVector"),
    ]);
    space(&[(
        "Skjæring(Plan((3, 0, 0), (0, 3, 0), (0, 0, 3)), z = 0)",
        "→ l = (3/2, 3/2, 0) + t·[1, -1, 0]",
    )]);
}

/// En linje i rommet er eksakt når punktene er det, og står ellers med avrundede tall og ≈ (D374).
#[test]
fn a_line_in_space_is_exact_or_approximate() {
    space(&[
        ("Linje((0, 0, 0), (1, 1/3, 1))", "→ l = (0, 0, 0) + t·[1, 1/3, 1]"),
        ("Linje((0, 0, 0), (1, 1, 1))", "→ l = (0, 0, 0) + t·[1, 1, 1]"),
        ("Linje((0.1, 0, 0), (1/3, 1, 0))", "≈ l = (0.1, 0, 0) + t·[0.2333333333, 1, 0]"),
        ("l := (1/3, 0, 0) + k*[1, 0, 0]", "→ l = (1/3, 0, 0) + k·[1, 0, 0]"),
        ("l := (1, 0, 0) + k*[1, 2, 0]", "→ l = (1, 0, 0) + k·[1, 2, 0]"),
    ]);
}
