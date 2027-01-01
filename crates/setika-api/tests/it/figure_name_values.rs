//! Et navn på en figur i regningen under (#176, D376 og D377): navnet gir det
//! raden som lager figuren, viste, eller en feil. Et linjestykke er lengden sin, en sirkel og en
//! linje er likningen, og en mangekant eller stråle kan ikke regnes med.

use crate::common::{answer, code, put, put_at, ten_digits, ten_digits_on};
use setika_api::{Session, SurfaceKind};

fn rows(texts: &[&str]) -> Session {
    let mut s = ten_digits();
    for text in texts {
        put(&mut s, text);
    }
    s
}

fn answer_of(s: &mut Session, text: &str) -> String {
    answer(&put(s, text))
}

#[test]
fn a_named_segment_is_its_length_in_arithmetic() {
    let mut s = rows(&["A = (0, 0)", "B = (3, 4)", "s = Linjestykke(A, B)"]);
    assert_eq!(answer_of(&mut s, "s"), "5");
    assert_eq!(answer_of(&mut s, "s + 1"), "6");
    assert_eq!(answer_of(&mut s, "2s"), "10");
    assert_eq!(answer_of(&mut s, "Lengde(s) + s"), "10");
    // I geometriske kommandoer er navnet fortsatt figuren.
    assert_eq!(answer_of(&mut s, "Midtpunkt(s)"), "C = (3/2, 2)");
    // Også med `:=`.
    let mut s = rows(&["A = (0, 0)", "B = (3, 4)", "s := Linjestykke(A, B)"]);
    assert_eq!(answer_of(&mut s, "s + 1"), "6");
}

#[test]
fn the_length_is_exact_where_the_row_shows_it_exact() {
    let mut s = rows(&["A = (0, 0)", "B = (1, 1)", "s = Linjestykke(A, B)"]);
    assert_eq!(answer_of(&mut s, "s + 1"), "1 + sqrt(2)");
    assert_eq!(answer_of(&mut s, "s^2"), "2");
    // Uten navn får linjestykket et navn fra figuren, som står for det samme.
    let mut s = rows(&["Linjestykke((0, 0), (1, 1))"]);
    assert_eq!(answer_of(&mut s, "a + 1"), "1 + sqrt(2)");
    // Desimaltall i endepunktet gir desimalsvar (D45).
    let mut s = rows(&["A = (0, 0)", "B = (1.5, 2)", "s = Linjestykke(A, B)"]);
    assert_eq!(answer_of(&mut s, "s + 1"), "3.5");
}

#[test]
fn the_length_follows_an_edited_end_point_and_goes_with_the_row() {
    let mut s = rows(&["A = (0, 0)", "B = (3, 4)", "s = Linjestykke(A, B)", "s + 1"]);
    put_at(&mut s, 2, "B = (6, 8)");
    assert_eq!(answer(&s.cas_rows()[3]), "11");
    assert!(s.cas_delete(3));
    // Raden som definerte `s`, er borte: `s` er en ukjent igjen.
    assert_eq!(answer(&s.cas_rows()[2]), "s + 1");
}

#[test]
fn a_circle_and_a_line_are_their_equations() {
    let mut s = rows(&["A = (0, 0)", "B = (3, 4)", "k = Sirkel(A, 2)", "l = Linje(A, B)"]);
    assert_eq!(answer_of(&mut s, "k"), "x^2 + y^2 = 4");
    assert_eq!(code(&put(&mut s, "k + 1")), Some("cas.notRelation"));
    assert_eq!(answer_of(&mut s, "l"), "y = 4*x/3");
    assert_eq!(code(&put(&mut s, "l + 1")), Some("cas.notRelation"));
    // Uten navn i raden har figuren gitt navnet, med samme svar.
    let mut s = rows(&["A = (0, 0)", "Sirkel(A, 2)"]);
    assert_eq!(answer_of(&mut s, "c"), "x^2 + y^2 = 4");
    assert_eq!(code(&put(&mut s, "c + 1")), Some("cas.notRelation"));
}

/// #276: ellipsen, hyperbelen og parabelen er likningen sin som sirkelen, på formen raden viser, og
/// eksakt bare når raden viser den eksakt.
#[test]
fn a_conic_is_its_equation_as_the_row_shows_it() {
    for figure in [
        "Ellipse((-3, 0), (3, 0), (0, 4))",
        "Ellipse((-3.5, 0), (3.5, 0), (0, 4))",
        "Ellipse((-1, 0), (1, 0), (1, 1))",
        "Ellipse((1/3, 0), (2, 1), (0, 4))",
        "Hyperbel((-5, 0), (5, 0), (3, 0))",
        "Parabel((0, 1), y = -1)",
        "Kjeglesnitt((0, 0), (4, 0), (0, 2), (4, 2), (2, 3))",
        "Sirkel((0.1, 0), 1.3)",
        "Sirkel(Roter((1, 2), (0, 0), 20°), 2)",
    ] {
        let mut s = rows(&[&format!("k := {figure}"), "k", "$1", "$3"]);
        let shown = |r: &setika_api::CasRowDto| (r.result[0].sign, r.result[0].value.text.clone());
        let (sign, equation) = shown(&s.cas_rows()[0]);
        for row in 1..4 {
            assert_eq!(shown(&s.cas_rows()[row]), (sign, equation.clone()), "{figure} {row}");
        }
        assert_eq!(code(&put(&mut s, "k + 1")), Some("cas.notRelation"), "{figure}");
    }
    let mut s = rows(&["k := Ellipse((-3, 0), (3, 0), (0, 4))"]);
    assert_eq!(answer_of(&mut s, "Bytt(k; x, 0)"), "y^2/16 = 1");
    assert_eq!(answer_of(&mut s, "Areal(k)"), "20*π");
    assert_eq!(answer_of(&mut s, "m := k"), "m: x^2/25 + y^2/16 = 1");
}

/// #276: målene regnes av det ellipsen er skrevet med, så de er eksakte også når likningen bare finnes
/// med desimaltall. Raden som regner med likningen, er tilnærmet.
#[test]
fn a_measure_of_a_conic_is_exact_when_the_equation_is_not() {
    use setika_api::ResultSign::Approx;
    for figure in ["k := Ellipse((0, 0), (3, 1), (4, 4))", "Ellipse((0, 0), (3, 1), (4, 4))"] {
        let mut s = rows(&[figure]);
        let name = s.construction().objects().last().unwrap().name.clone();
        assert_eq!(s.cas_rows()[0].result[0].sign, Approx);
        for text in ["Areal(#)", "Areal(#) > 10", "a := Areal(#)", "Areal(#)*x"] {
            for by in [&*name, "$1"] {
                let row = put(&mut s, &text.replace('#', by));
                assert_ne!(row.result[0].sign, Approx, "{text} {by} {figure}");
                s.undo();
            }
        }
        for text in ["#", "Bytt(#; x, 0)", "VenstreSide(#)", "Areal(#) + HøyreSide(#)"] {
            for by in [&*name, "$1"] {
                let row = put(&mut s, &text.replace('#', by));
                assert_eq!(row.result[0].sign, Approx, "{text} {by} {figure}");
                s.undo();
            }
        }
    }
    // Målet av en ellipse som blir eksakt, og tilbake.
    let mut s = rows(&["b := 4", "k := Ellipse((0, 0), (3, 1), (4, b))", "Areal(k)", "Areal($2)"]);
    let area = |s: &Session| s.cas_rows()[2..].iter().map(|r| r.result[0].sign).collect::<Vec<_>>();
    let exact = area(&s);
    assert!(!exact.contains(&Approx));
    put_at(&mut s, 2, "k := Ellipse((0, 0), (4, 0), (4, 3))");
    assert_eq!(seen(&s)[2..], ["8*sqrt(3)*π"; 2]);
    s.undo();
    assert_eq!(area(&s), exact);
}

#[test]
fn the_name_of_a_conic_follows_the_row_and_its_form() {
    let mut s =
        rows(&["a := 3", "k := Ellipse((-a, 0), (a, 0), (0, 4))", "k", "$2", "Løs(k; y)", "x + 1"]);
    let below = |s: &Session| seen(s)[2..4].to_vec();
    assert_eq!(below(&s), ["x^2/25 + y^2/16 = 1"; 2]);
    put_at(&mut s, 1, "a := 0");
    assert_eq!(below(&s), ["x^2 + y^2 = 16"; 2]);
    put_at(&mut s, 1, "a := 3");
    let id = s.cas_rows()[1].object.unwrap();
    assert!(s.conic_form(id, true));
    assert_eq!(seen(&s)[1], "16x^2 + 25y^2 - 400 = 0");
    assert_eq!(below(&s), ["16x^2 + 25y^2 - 400 = 0"; 2]);
    s.undo();
    assert_eq!(below(&s), ["x^2/25 + y^2/16 = 1"; 2]);
    // Punktet på linjestykket mellom brennpunktene gir ingen ellipse, og navnet ingen likning.
    put_at(&mut s, 2, "k := Ellipse((-a, 0), (a, 0), (0, 0))");
    assert_eq!(below(&s), ["ERR fn.unusable"; 2]);
    s.undo();
    assert_eq!(below(&s), ["x^2/25 + y^2/16 = 1"; 2]);
    assert!(s.cas_delete(2));
    assert_eq!(seen(&s)[1..3], ["k", "ERR cas.rowDeleted"]);
    s.undo();
    assert_eq!(below(&s), ["x^2/25 + y^2/16 = 1"; 2]);
    s.redo();
    assert_eq!(seen(&s)[1], "k");
}

/// D25: raden som lager en mangekant, viser arealet, med og uten navn, eksakt som `Areal(…)`.
#[test]
fn a_polygon_row_shows_the_area() {
    for (corners, area) in [
        ("(0, 0), (3, 0), (0, 4)", "6"),
        ("(0, 0), (1.5, 0), (0, 3)", "2.25"),
        ("(0, 0), (sqrt(2), 0), (0, 3)", "3*sqrt(2)/2"),
        ("(0, 0), (1, 1), (2, 2)", "0"),
    ] {
        let mut s = rows(&[]);
        assert_eq!(answer_of(&mut s, &format!("T := Mangekant({corners})")), format!("T = {area}"));
        let row = put(&mut s, &format!("Mangekant({corners})"));
        assert_eq!(answer(&row), format!("mangekant1 = {area}"));
        assert_eq!(answer_of(&mut s, &format!("Areal(Mangekant({corners}))")), area);
    }
    // Arealet følger hjørnene, og er borte når mangekanten er slettet.
    let mut s = rows(&["P := (3, 0)", "T := Mangekant((0, 0), P, (0, 4))"]);
    put_at(&mut s, 1, "P := (6, 0)");
    assert_eq!(seen(&s)[1], "T = 12");
    assert_eq!(answer_of(&mut s, "Speil(T, (0, 0))"), "T' = 12");
}

/// Krysser sidene hverandre, finnes det ikke noe areal, og raden sier hvorfor, som i rommet.
#[test]
fn a_polygon_with_crossing_sides_says_why_it_has_no_area() {
    for name in ["", "K := "] {
        let mut s = rows(&[]);
        let row = put(&mut s, &format!("{name}Mangekant((0, 0), (2, 2), (2, 0), (0, 2))"));
        assert!(row.result.is_empty() && row.shown, "{row:?}");
        assert_eq!(row.note.unwrap().code, "geo.polygonCrosses");
    }
}

/// En rad med flere krav har én svarlinje med navnet, som én ulikhet.
#[test]
fn a_region_with_several_requirements_has_one_line() {
    for text in ["x > 0 og y > 1", "x > 0 eller y > 1", "1 < x < 3"] {
        let mut s = rows(&[]);
        let row = put(&mut s, text);
        assert_eq!(row.result.len(), 1, "{row:?}");
        assert!(row.result[0].value.text.starts_with("ul1: "), "{row:?}");
    }
}

#[test]
fn a_figure_without_one_number_cannot_be_used_in_arithmetic() {
    let mut s = rows(&[
        "A = (0, 0)",
        "B = (3, 0)",
        "r = Stråle(A, B)",
        "k = Mangekant(A, (2, 2), (2, 0), (0, 2))",
    ]);
    for text in ["r", "2r", "f(x) := r*x", "$3 + 1"] {
        assert_eq!(code(&put(&mut s, text)), Some("fn.unusable"), "{text}");
    }
    // Sidene krysser hverandre, så det er ikke noe areal, og raden sier hvorfor.
    for text in ["k", "k + 1", "g(x) := k*x", "$4", "$4 + 1", "h(x) := $4*x"] {
        assert_eq!(code(&put(&mut s, text)), Some("geo.polygonCrosses"), "{text}");
    }
    // Også når figuren har satt navnet (`l: Stråle(A, B)`), i stedet for et ekko av navnet.
    let mut unnamed = rows(&["Stråle((0, 0), (3, 2))"]);
    let name = crate::common::names(&unnamed).pop().unwrap();
    assert_eq!(code(&put(&mut unnamed, &name)), Some("fn.unusable"));
}

/// D376 (eierens valg 2027-01-01): en figur er tallet raden viser, også arealet av en mangekant og en
/// sektor, i regning, i grafer og som mål i andre figurer.
#[test]
fn a_figure_is_the_number_its_row_shows() {
    for (figure, number, plus_one, graph, circle) in [
        ("T = Mangekant((0, 0), (3, 0), (0, 4))", "6", "7", "6*x", "36"),
        ("T = Sektor((0, 0), (4, 0), (0, 4))", "4*π", "1 + 4*π", "4*π*x", "16*π^2"),
        ("T = Sirkelbue((0, 0), (4, 0), (0, 4))", "2*π", "1 + 2*π", "2*π*x", "4*π^2"),
        ("T = Linjestykke((0, 0), (3, 4))", "5", "6", "5*x", "25"),
    ] {
        for name in ["T", "$1"] {
            let mut s = rows(&[figure]);
            assert_eq!(answer(&put(&mut s, name)), number, "{figure}");
            assert_eq!(answer_of(&mut s, &format!("{name} + 1")), plus_one, "{figure}");
            // Grafen tegnes, ikke bare svaret: figuren kjenner det samme tallet.
            let row = put(&mut s, &format!("f(x) := {name}*x"));
            assert_eq!(answer(&row), format!("f(x) = {graph}"), "{figure}");
            assert!(row.object.is_some() && row.shown, "{row:?}");
            let row = put(&mut s, &format!("c = Sirkel((0, 0), {name})"));
            assert_eq!(answer(&row), format!("x^2 + y^2 = {circle}"), "{figure}");
            assert!(row.object.is_some(), "{row:?}");
        }
    }
}

/// Kommandoene som trenger figuren, får figuren og ikke tallet, og svaret er like eksakt som raden
/// som lager den.
#[test]
fn a_command_that_takes_a_figure_gets_the_figure() {
    let mut s = rows(&["T = Mangekant((0, 0), (3, 0), (0, 4))", "s = Linjestykke((0, 0), (3, 4))"]);
    for (text, shown) in [
        ("Areal(T)", "6"),
        ("Areal($1)", "6"),
        ("Omkrets(T)", "12"),
        ("Omkrets($1)", "12"),
        ("Lengde(s)", "5"),
        ("Lengde($2)", "5"),
        ("w := $1", "w = 6"),
        ("v := $2", "v = 5"),
        ("Areal(w) + 1", "7"),
    ] {
        assert_eq!(answer_of(&mut s, text), shown, "{text}");
    }
    // `u` er tallet, ikke figuren: et uregnet kall er ikke et svar.
    for (text, fault) in [("Areal(u)", "cas.usageHelp"), ("2*Areal(u)", "cas.usageHelp")] {
        put(&mut s, "u := T");
        assert_eq!(code(&put(&mut s, text)), Some(fault), "{text}");
    }
    let mut roots = rows(&["U = Mangekant((0, 0), (sqrt(2), 0), (0, sqrt(3)))"]);
    for (text, shown) in [
        ("U", "sqrt(6)/2"),
        ("Areal(U)", "sqrt(6)/2"),
        ("2*Areal(U)", "sqrt(6)"),
        ("Areal($1)", "sqrt(6)/2"),
    ] {
        assert_eq!(answer_of(&mut roots, text), shown, "{text}");
    }
    let mut space = ten_digits_on(SurfaceKind::Space);
    put(&mut space, "T = Mangekant((0, 0, 0), (1, 0, 0), (0, 1, 0))");
    let prism = put(&mut space, "Prisme(T, 2)");
    assert!(prism.error.is_none() && prism.object.is_some(), "{prism:?}");
}

/// Arealet følger hjørnene, og radene under får feilen når det ikke finnes lenger.
#[test]
fn the_area_in_arithmetic_follows_the_corners() {
    let mut s = rows(&["B := (3, 0)", "T = Mangekant((0, 0), B, (3, 4), (0, 4))"]);
    for text in ["T + 1", "f(x) := T*x", "$2/2"] {
        put(&mut s, text);
    }
    assert_eq!(seen(&s)[2..], ["13", "f(x) = 12*x", "6"]);
    put_at(&mut s, 1, "B := (6, 0)");
    assert_eq!(seen(&s)[2..], ["19", "f(x) = 18*x", "9"]);
    put_at(&mut s, 2, "T = Mangekant((0, 0), (2, 2), (2, 0), (0, 2))");
    assert_eq!(seen(&s)[2..], ["ERR geo.polygonCrosses"; 3]);
    s.undo();
    assert_eq!(seen(&s)[2..], ["19", "f(x) = 18*x", "9"]);
    // Slettes raden, er navnet fritt, grafen går med figuren og `$2` peker på en rad som er borte,
    // som for et linjestykke.
    put_at(&mut s, 2, "T = Linjestykke((0, 0), (3, 4))");
    for _ in 0..2 {
        assert!(s.cas_delete(2));
        assert_eq!(seen(&s)[1..], ["T + 1", "ERR cas.rowDeleted"]);
        s.undo();
        s.undo();
    }
}

#[test]
fn the_coordinate_of_a_name_for_all_solutions_is_an_error() {
    // V1 (#174): navnet står for løsningene, ikke for punktet utsnittet valgte.
    let mut s = rows(&["f(x) := sin(x)", "N := Nullpunkt(f)"]);
    for text in ["x(N)", "y(N)", "x(N) + 1"] {
        assert_eq!(code(&put(&mut s, text)), Some("cas.coordinateOfSolutions"), "{text}");
    }
    let mut s = rows(&["f(x) := sin(x)", "E = Ekstremalpunkt(f)"]);
    assert_eq!(code(&put(&mut s, "x(E)")), Some("cas.coordinateOfSolutions"));
    // D382: også en familie uten typenavn foran (`T: (π/2 + k·2π, 1) (k ∈ ℤ)`).
    let mut s = rows(&["f(x) := sin(x)", "T = Toppunkt(f)"]);
    assert_eq!(code(&put(&mut s, "x(T)")), Some("cas.coordinateOfSolutions"));
    // Med endelig mange løsninger er navnet det første punktet.
    let mut s = rows(&["f(x) := x^2 - 4", "N := Nullpunkt(f)"]);
    assert_eq!(answer_of(&mut s, "x(N)"), "-2");
}

#[test]
fn a_measure_of_a_name_for_all_solutions_is_an_error() {
    // #200: målet ville regnet med punktet utsnittet valgte (`Avstand(T, (0, 0))` ga 4.817).
    for command in ["Nullpunkt(f)", "Ekstremalpunkt(f)", "Toppunkt(f)", "Bunnpunkt(f)"] {
        let mut s = rows(&["f(x) := sin(x)", &format!("P = {command}")]);
        for text in [
            "Avstand(P, (0, 0))",
            "Avstand(P, (0, 0)) + 1",
            "Lengde(Vektor(P))",
            "Areal(Mangekant(P, (0, 0), (1, 0)))",
            "Vinkel(P, (0, 0), (1, 0))",
        ] {
            assert_eq!(
                code(&put(&mut s, text)),
                Some("cas.coordinateOfSolutions"),
                "{command}: {text}"
            );
        }
    }
    // Med endelig mange punkter er navnet punktet, og målet regnes eksakt.
    let mut s = rows(&["f(x) := sin(x), 0 <= x <= 7", "T = Toppunkt(f)"]);
    assert_eq!(answer_of(&mut s, "Avstand(T, (0, 0))"), "sqrt(1 + π^2/4)");
}

#[test]
fn the_length_follows_a_slider_and_a_segment_in_space_is_its_length() {
    let mut s = rows(&["a = 2", "A = (a, 0)", "B = (0, 1)", "s = Linjestykke(A, B)"]);
    assert_eq!(answer_of(&mut s, "s + 1"), "1 + sqrt(5)");
    put_at(&mut s, 1, "a = 3");
    assert_eq!(answer(&s.cas_rows()[4]), "1 + sqrt(10)");

    let mut s = Session::new();
    s.set_surface(SurfaceKind::Space);
    put(&mut s, "s = Linjestykke((0, 0, 0), (1, 2, 2))");
    assert_eq!(answer_of(&mut s, "s + 1"), "4");
}

/// Tegnene i linjene til raden; `true` der linjen står med `=`.
fn equals(row: &setika_api::CasRowDto) -> Vec<bool> {
    row.result.iter().map(|l| l.sign == setika_api::ResultSign::Equals).collect()
}

/// R1 (review av #176): en lengde uten eksakt form er bundet med alle sifrene, og hver rad som
/// bruker navnet, står med ≈. En eksakt lengde står fortsatt med =.
#[test]
fn an_approximate_length_makes_every_row_that_uses_it_approximate() {
    let cases: [&[&str]; 3] = [
        &["h = Sirkelbue((0, 0), (1, 0), (1, 3))"],
        &["A = (0.5, 0)", "B = (0, 1)", "s = Linjestykke(A, B)"],
        &["f(x) := 2^x", "g(x) := 3x - 2", "Skjæring(f, g)", "h = Linjestykke(A, B)"],
    ];
    for before in cases {
        let mut s = rows(before);
        let name = if before.len() == 3 { "s" } else { "h" };
        for text in ["{n}", "2{n}", "10^11*{n}", "{n} - π/2", "Løs({n}*x = 1)"] {
            let text = text.replace("{n}", name);
            let row = put(&mut s, &text);
            assert!(row.error.is_none(), "{before:?} {text}: {row:?}");
            assert!(!equals(&row).contains(&true), "{before:?} {text}: {row:?}");
        }
    }
    // Hele lengden er bundet, ikke de tolv sifrene: 10^11*h er ikke et heltall.
    let mut s = rows(&["h = Sirkelbue((0, 0), (1, 0), (1, 3))"]);
    assert_ne!(answer_of(&mut s, "10^11*h"), "124904577240");

    let mut s = Session::new();
    s.set_surface(SurfaceKind::Space);
    put(&mut s, "s = Linjestykke((0, 0, 0), (0.5, 1, 0))");
    let row = put(&mut s, "10^11*s");
    assert!(!equals(&row).contains(&true), "{row:?}");

    // Eksakte lengder står med =.
    let mut s = rows(&["h = Halvsirkel((0, 0), (5, 0))"]);
    let row = put(&mut s, "2h");
    assert_eq!(answer(&row), "5*π");
    assert!(equals(&row).contains(&true), "{row:?}");
    let mut s = rows(&["A = (0, 0)", "B = (1, 2)", "s = Linjestykke(A, B)"]);
    assert!(equals(&put(&mut s, "10^11*s")).contains(&true));
}

/// R2 (review av #176): et navn på en figur med en glider i et punkt eller i radien gir figuren
/// med gliderverdien satt inn, og følger glideren.
#[test]
fn a_line_and_a_circle_with_a_slider_follow_the_slider() {
    let mut s = rows(&[
        "a = 2",
        "A = (0, 0)",
        "B = (1, a)",
        "l = Linje(A, B)",
        "k = Sirkel(A, a)",
        "m = Sirkel(A, B)",
        "s = Linjestykke(A, B)",
        "l",
        "k",
        "m",
        "s",
    ]);
    let shown = |s: &Session| (7..11).map(|i| answer(&s.cas_rows()[i])).collect::<Vec<_>>();
    assert_eq!(shown(&s), ["y = 2*x", "x^2 + y^2 = 4", "x^2 + y^2 = 5", "sqrt(5)"]);
    put_at(&mut s, 1, "a = 3");
    assert_eq!(shown(&s), ["y = 3*x", "x^2 + y^2 = 9", "x^2 + y^2 = 10", "sqrt(10)"]);
}

/// R3 (review av #176): en navngitt vinkel svarer med vinkelen, som raden uten navn, og navnet er
/// vinkelen i regning, i vinkelmålet appen står i, eksakt fra punktene (K1). En vinkel med siffer
/// som faller bort, står med ≈ og svarrundingen (#8 (d)); `90°` står med =. Vinkelen fra verktøyet er også vinkelen, ikke
/// lista med punkter.
#[test]
fn a_named_angle_is_its_value_in_the_angle_unit() {
    use setika_doc::AngleUnit;
    let session = |unit| {
        let mut s = Session::new();
        let mut settings = s.settings();
        settings.angle_unit = unit;
        s.set_settings(settings);
        for text in ["A = (0, 0)", "B = (3, 4)"] {
            put(&mut s, text);
        }
        s
    };
    let lines = |row: &setika_api::CasRowDto| {
        row.result.iter().map(|l| (l.sign, l.value.text.clone())).collect::<Vec<_>>()
    };
    use setika_api::ResultSign::{Approx, Equals, Gives};
    // Navnet er den eksakte vinkelen fra punktene, med tallet under (K1).
    for (unit, shown, value, plus_one, right) in [
        (AngleUnit::Degrees, "v ≈ 53.13°", "53.13°", ("atan(4/3) + 1", "54.13"), "90°"),
        (AngleUnit::Standard, "v ≈ 53.13°", "0.927", ("1 + atan(4/3)", "1.927"), "π/2"),
        (AngleUnit::Radians, "v ≈ 0.927 rad", "0.927", ("1 + atan(4/3)", "1.927"), "π/2"),
    ] {
        let mut s = session(unit);
        assert_eq!(lines(&put(&mut s, "v = Vinkel(B, A, (1, 0))")), [(Gives, shown.into())]);
        assert_eq!(
            lines(&put(&mut s, "v")),
            [(Equals, "atan(4/3)".into()), (Approx, value.into())],
            "{unit:?}"
        );
        assert_eq!(
            lines(&put(&mut s, "v + 1")),
            [(Equals, plus_one.0.into()), (Approx, plus_one.1.into())],
            "{unit:?}"
        );
        // `sin` leser vinkelen i samme vinkelmål.
        assert_eq!(lines(&put(&mut s, "sin(v)")), [(Equals, "4/5".into())], "{unit:?}");
        put(&mut s, "w = Vinkel((1, 0), A, (0, 1))");
        assert_eq!(lines(&put(&mut s, "w")), [(Equals, right.into())], "{unit:?}");
    }
    // Uten navn: samme svarlinje, og navnet fra verktøyet er vinkelen.
    let mut s = session(AngleUnit::Degrees);
    assert_eq!(lines(&put(&mut s, "Vinkel(B, A, (1, 0))")), [(Gives, "α ≈ 53.13°".into())]);
    assert_eq!(
        lines(&put(&mut s, "α + 1")),
        [(Equals, "atan(4/3) + 1".into()), (Approx, "54.13".into())]
    );
    assert_eq!(lines(&put(&mut s, "Vinkel((1, 0), A, (0, 1))")), [(Gives, "β = 90°".into())]);
    // Med punkter som alle har navn, regner motoren vinkelen selv; svaret står likt.
    put(&mut s, "C = (1, 0)");
    assert_eq!(lines(&put(&mut s, "u := Vinkel(B, A, C)")), [(Gives, "u ≈ 53.13°".into())]);
    assert_eq!(
        lines(&put(&mut s, "u + 1")),
        [(Equals, "atan(4/3) + 1".into()), (Approx, "54.13".into())]
    );
    // En vinkel skrevet med tall er tallet eleven skrev, eksakt som før.
    let mut s = session(AngleUnit::Degrees);
    put(&mut s, "a := 30°");
    assert_eq!(lines(&put(&mut s, "2a")), [(Equals, "60°".into())]);
    assert_eq!(lines(&put(&mut s, "sin(a)")), [(Equals, "1/2".into())]);
    // Vinkelen følger et flyttet punkt.
    let mut s = session(AngleUnit::Degrees);
    put(&mut s, "v = Vinkel(B, A, (1, 0))");
    put(&mut s, "v + 1");
    put_at(&mut s, 2, "B = (0, 4)");
    assert_eq!(answer(&s.cas_rows()[3]), "91");
}

/// K1 (review av S42): et helt antall grader i flyttall er ikke et bevis. Vinkelen mellom (1, 0)
/// og (1/10^18, 1) er litt under 90°, men `atan2` gir π/2. Vinkelen står med ≈, og `cos` av den
/// er ikke 0, med punktene skrevet inn, med navn og blandet. En rett vinkel mellom heltallspunkter
/// står med = som før.
#[test]
fn an_angle_just_below_a_right_angle_is_not_exact() {
    use setika_api::ResultSign::{Equals, Gives};
    use setika_doc::AngleUnit;
    let lines = |row: &setika_api::CasRowDto| {
        row.result.iter().map(|l| (l.sign, l.value.text.clone())).collect::<Vec<_>>()
    };
    for unit in [AngleUnit::Degrees, AngleUnit::Standard] {
        let mut s = Session::new();
        let mut settings = s.settings();
        settings.angle_unit = unit;
        s.set_settings(settings);
        for text in ["O = (0, 0)", "P = (1/10^18, 1)", "Q = (1, 0)", "R = (0, 1)"] {
            put(&mut s, text);
        }
        for (angle, name) in [
            ("v = Vinkel((1, 0), O, (1/10^18, 1))", "v"),
            ("t = Vinkel(Q, O, P)", "t"),
            ("r := Vinkel(Q, O, P)", "r"),
        ] {
            let row = put(&mut s, angle);
            assert_eq!(lines(&row), [(Gives, format!("{name} ≈ 90°"))], "{unit:?} {angle}");
            let cos = lines(&put(&mut s, &format!("cos({name})")));
            assert_eq!(cos, [(Equals, "cos(atan(1*10^18))".into())], "{unit:?} {angle}");
        }
        let unnamed = lines(&put(&mut s, "Vinkel(Q, O, P)"));
        assert!(unnamed[0].1.ends_with("≈ 90°"), "{unit:?} {unnamed:?}");
        put(&mut s, "w = Vinkel(Q, O, R)");
        assert_eq!(lines(&put(&mut s, "cos(w)")), [(Equals, "0".into())], "{unit:?}");
        let right = lines(&put(&mut s, "Vinkel(Q, O, R)"));
        assert_eq!(right[0].0, Gives, "{unit:?} {right:?}");
        assert!(right[0].1.ends_with("= 90°"), "{unit:?} {right:?}");
    }
}

/// S44 (D379, D382): et mål som avvises fordi navnet står for alle løsningene, lager ikke noe
/// objekt i figuren, med eller uten navn. Ellers ville radene under regnet videre med punktet
/// utsnittet valgte (`2v`). Får funksjonen endelig mange toppunkter, eier raden målet igjen.
#[test]
fn a_refused_measure_makes_no_object() {
    let mut s = crate::common::session_on(SurfaceKind::Plane);
    let f = put(&mut s, "f(x) := sin(x)").row;
    put(&mut s, "T = Toppunkt(f)");
    put(&mut s, "P := (0, 0)");
    put(&mut s, "Q := (1, 0)");
    let angles = |s: &Session| {
        s.construction().objects().filter(|o| o.kind == setika_geo::ObjectKind::Angle).count()
    };
    let named = put(&mut s, "v = Vinkel(T, P, Q)");
    assert_eq!(code(&named), Some("cas.coordinateOfSolutions"));
    let twice = put(&mut s, "2v").row;
    assert_eq!(code(&put(&mut s, "Vinkel(T, P, Q)")), Some("cas.coordinateOfSolutions"));
    assert_eq!(angles(&s), 0);
    assert_eq!(s.cas_rows()[twice - 1].result[0].value.text, "2*v");
    // Ett toppunkt, rett over P: vinkelen er rett, og begge radene har målet sitt.
    put_at(&mut s, f, "f(x) := 4 - x^2");
    assert_eq!(angles(&s), 2, "{:?}", s.cas_rows());
    assert_eq!(s.cas_rows()[twice - 1].result[0].value.text, "π");
    // Og tilbake til en familie.
    put_at(&mut s, f, "f(x) := sin(x)");
    assert_eq!(angles(&s), 0);
    assert_eq!(s.cas_rows()[twice - 1].result[0].value.text, "2*v");
}

/// #197: en linje laget av desimaltall viser likningen, og navnet gir den samme i radene under.
#[test]
fn a_line_from_decimal_numbers_shows_its_equation_and_can_be_used() {
    let cases: [(&[&str], &str, &str); 8] = [
        (&["A = (1, 1)", "B = (3, 2.5)", "l = Linje(A, B)"], "y = 0.75*x + 0.25", "2.5"),
        (&["l = Linje((1, 1), (3, 2.5))"], "y = 0.75*x + 0.25", "2.5"),
        (&["l := Linje((1, 1), (3, 2.5))"], "y = 0.75*x + 0.25", "2.5"),
        (&["l = Midtnormal((0, 0), (2.5, 2.5))"], "y = 2.5 - x", "-0.5"),
        (&["m = Linje((0, 0), (2, 1.5))", "l = Normal(m, (1.5, 2))"], "y = 4 - 4*x/3", "0"),
        (
            &["m = Linje((0, 0), (2, 1.5))", "l = Parallell(m, (0, 0.5))"],
            "y = 0.75*x + 0.5",
            "2.75",
        ),
        // En linje på en linje som selv bygger på desimaltall.
        (
            &[
                "k = Linje((0, 0), (2, 1.5))",
                "m = Parallell(k, (0, 0.5))",
                "l = Parallell(m, (0, 1))",
            ],
            "y = 0.75*x + 1",
            "3.25",
        ),
        (&["a := 2.5", "l = Linje((1, 1), (3, a))"], "y = 0.75*x + 0.25", "2.5"),
    ];
    for (before, equation, at_three) in cases {
        let mut s = rows(before);
        let line = answer(s.cas_rows().last().unwrap());
        let below = put(&mut s, "l");
        assert_eq!(answer(&below), line, "{before:?}");
        if !equation.contains('/') {
            assert_eq!(line, equation, "{before:?}");
        }
        // Radene under regner eksakt med linjen.
        assert_eq!(answer_of(&mut s, "Løs(l, x = 3; x, y)"), format!("x = 3, y = {at_three}"));
        assert_eq!(code(&put(&mut s, "l + 1")), Some("cas.notRelation"), "{before:?}");
    }
    // Uten navn i raden setter figuren navnet, og linjen står som før.
    let mut s = ten_digits();
    let row = put(&mut s, "Linje((1, 1), (3, 2.5))");
    assert_eq!(answer(&row), "l: y = 0.75x + 0.25");
    assert_eq!(answer_of(&mut s, "l"), "y = 0.75*x + 0.25");
}

/// D374: `→` bare når ingen siffer er falt bort, og en linje uten eksakt form er tilnærmet i alle
/// radene som bruker den.
#[test]
fn a_line_with_rounded_numbers_is_marked_approximate() {
    let approximate = |r: &setika_api::CasRowDto| {
        r.result.iter().all(|l| l.sign == setika_api::ResultSign::Approx) && !r.result.is_empty()
    };
    let mut s = rows(&["l = Linje((0, 0), (3, 2.5))"]);
    assert!(approximate(&s.cas_rows()[0]));
    assert!(approximate(&put(&mut s, "l")));
    // Regningen under bruker 5/6, ikke det avrundede tallet.
    assert_eq!(answer_of(&mut s, "Løs(l, x = 3; x, y)"), "x = 3, y = 2.5");

    let mut s = rows(&["l = Halveringslinje((1, 0), (0, 0), (1, 2))"]);
    assert!(approximate(&s.cas_rows()[0]));
    assert!(approximate(&put(&mut s, "l")));
    assert!(approximate(&put(&mut s, "Løs(l, x = 3; x, y)")));
}

/// Linjen følger punktene når de endres, og er borte når raden er borte.
#[test]
fn a_decimal_line_follows_its_points_and_a_slider() {
    let mut s = rows(&["A = (1, 1)", "B = (3, 2.5)", "l = Linje(A, B)", "l"]);
    put_at(&mut s, 2, "B = (3, 1.5)");
    assert_eq!(answer(&s.cas_rows()[2]), "y = 0.25*x + 0.75");
    assert_eq!(answer(&s.cas_rows()[3]), "y = 0.25*x + 0.75");
    put_at(&mut s, 2, "B = (3, 2)");
    assert_eq!(answer(&s.cas_rows()[3]), "y = x/2 + 1/2");
    assert!(s.undo());
    assert_eq!(answer(&s.cas_rows()[3]), "y = 0.25*x + 0.75");
    // To like punkter gir ingen linje.
    put_at(&mut s, 2, "B = (1, 1)");
    assert_eq!(s.cas_rows()[2].note.as_ref().map(|n| n.code.as_str()), Some("cas.undefined"));
    assert_eq!(code(&s.cas_rows()[3]), Some("fn.unusable"));
    assert!(s.undo());
    assert!(s.cas_delete(1));
    // Linjen bygger på A og går med den (C5); da er `l` et ledig navn.
    assert_eq!(s.cas_rows().len(), 2);
    assert_eq!(answer(&s.cas_rows()[1]), "l");
    assert!(s.undo());
    assert_eq!(answer(&s.cas_rows()[3]), "y = 0.25*x + 0.75");
    // Lagret og åpnet igjen er svarene de samme.
    let mut opened = ten_digits();
    opened.load_document(&s.to_document().unwrap()).unwrap();
    assert_eq!(answer(&opened.cas_rows()[2]), "y = 0.25*x + 0.75");
    assert_eq!(answer(&opened.cas_rows()[3]), "y = 0.25*x + 0.75");

    let mut s = rows(&["a = 2.5", "A = (1, 1)", "B = (3, a)", "l = Linje(A, B)", "l"]);
    s.cas_show(1, true);
    assert_eq!(answer(&s.cas_rows()[3]), "y = 0.75*x + 0.25");
    assert_eq!(answer(&s.cas_rows()[4]), "y = 0.75*x + 0.25");
    let a = crate::common::id(&s, "a");
    assert!(s.set_slider(a, 1.5, None));
    assert_eq!(answer(&s.cas_rows()[4]), "y = 0.25*x + 0.75");
}

/// #198: raden under en sirkel med desimaltall viser likningen med de samme tallene.
#[test]
fn a_circle_with_decimals_keeps_them_in_the_rows_below() {
    let mut s = rows(&["s = Sirkel((0, 0), 2.3)"]);
    assert_eq!(answer(&s.cas_rows()[0]), "x^2 + y^2 = 5.29");
    assert_eq!(answer_of(&mut s, "s"), "x^2 + y^2 = 5.29");
    let mut s = rows(&["r := 2.3", "k = Sirkel((0.5, 0), r)"]);
    assert_eq!(answer_of(&mut s, "k"), "(x - 0.5)^2 + y^2 = 5.29");
    // Hele tall også, og regningen er fortsatt eksakt.
    let mut s = rows(&["k = Sirkel((2, 0), 3)"]);
    assert_eq!(answer_of(&mut s, "k"), "(x - 2)^2 + y^2 = 9");
    let mut s = rows(&["k = Sirkel((0, 0), 2.5)"]);
    assert_eq!(answer_of(&mut s, "Løs(k, y = 1.5; x, y)"), "(x = -2, y = 1.5) ∨ (x = 2, y = 1.5)");
}

/// #198: en vektor i en regning som ikke tar vektorer, får en melding om en vektor, ikke et punkt.
#[test]
fn arithmetic_with_a_vector_says_vector_and_with_a_point_says_point() {
    let mut s = rows(&["w := [1, 2]", "P = (1, 2)"]);
    for text in ["w + 1", "1 + w", "w - 1", "q = w + 1"] {
        assert_eq!(code(&put(&mut s, text)), Some("geo.scalarPlusVector"), "{text}");
    }
    for text in ["sin(w)", "1/w", "w^3"] {
        assert_eq!(code(&put(&mut s, text)), Some("cas.notVector"), "{text}");
    }
    assert_eq!(code(&put(&mut s, "P + 1")), Some("cas.notPoint"));
    // En rad med feilen eier ikke navnet: det kan defineres i en rad under (#48).
    assert_eq!(answer_of(&mut s, "q := 3"), "q = 3");
}

/// #197: en vinkel med to like punkter har ingen verdi, og raden sier det i stedet for et ekko.
#[test]
fn an_angle_with_two_equal_points_is_undefined() {
    let mut s = rows(&["A = (3, 0)"]);
    for text in ["Vinkel((1, 0), A, A)", "v = Vinkel((1, 0), A, A)", "Vinkel(A, A, (1, 0))"] {
        let row = put(&mut s, text);
        assert_eq!(row.note.as_ref().map(|n| n.code.as_str()), Some("cas.undefined"), "{text}");
    }
    assert_eq!(code(&put(&mut s, "v + 1")), Some("fn.unusable"));
    // Flyttes punktet, er vinkelen der, og merknaden borte.
    let mut s = rows(&["A = (3, 0)", "B = (3, 0)", "v = Vinkel((4, 0), A, B)", "v"]);
    assert!(s.cas_rows()[2].note.is_some());
    put_at(&mut s, 2, "B = (3, 1)");
    assert_eq!(s.cas_rows()[2].note, None);
    assert_eq!(answer(&s.cas_rows()[3]), "π/2");
}

/// #183, D374: `→` bare når punktet er det som vises, ikke når flyttallet tilfeldigvis er det.
#[test]
fn a_point_that_only_looks_exact_as_a_float_is_approximate() {
    let mut s = rows(&["A = (2.0, 0)"]);
    let row = put(&mut s, "Midtpunkt(A, (0.0000000000000001, 0))");
    assert_eq!(answer(&row), "B ≈ (1, 0)");
    // Vanlige desimaltall er eksakte.
    for (text, expected) in [
        ("Midtpunkt((0.1, 0), (0.2, 0))", "C = (0.15, 0)"),
        ("Midtpunkt(A, (0.5, 3))", "D = (1.25, 1.5)"),
    ] {
        let row = put(&mut s, text);
        assert_eq!(answer(&row), expected);
        assert_eq!(row.result[0].sign, setika_api::ResultSign::Gives, "{text}");
    }
}

/// En linje uten eksakt form regnes videre med tallene i figuren, også de som er så små at figuren
/// viser null: `Løs` langt ute gir y ≈ 5, ikke 0.
#[test]
fn a_measured_line_keeps_its_small_coefficients() {
    let table = [
        (
            "Halveringslinje((1, -1), (0, 0), (1, 1.000000000002))",
            "Løs(l, x = 10000000000000; x, y)",
            "x = 10000000000000, y = 4.99",
        ),
        // Nesten loddrett.
        (
            "Halveringslinje((-1, 1), (0, 0), (1.000000000002, 1))",
            "Løs(l, y = 10000000000000; x, y)",
            "x = 5.00",
        ),
        // Konstantleddet.
        ("Linje((0, 0.0000000000001), (1, pi))", "Løs(l, x = 0; x, y)", "x = 0, y = 1"),
    ];
    for (line, solve, expected) in table {
        let mut s = rows(&[&format!("l = {line}")]);
        let row = put(&mut s, solve);
        assert!(answer(&row).starts_with(expected), "{line}: {}", answer(&row));
        assert_eq!(row.result[0].sign, setika_api::ResultSign::Approx, "{line}");
    }
}

/// Flyttallsstøyen i en vanlig linje vises ikke, og blir ikke med i radene under.
#[test]
fn a_measured_line_has_no_float_noise() {
    let table = [
        ("Halveringslinje((1, 0), (0, 0), (0, 1))", "y = x"),
        ("Halveringslinje((3, 1), (0, 0), (1, 3))", "y = x"),
        ("Halveringslinje((0.3, 0.1), (0.1, 0.1), (0.1, 0.7))", "y = x"),
        ("Halveringslinje((1, 0), (0, 0), (0, -1))", "y = -x"),
        ("Halveringslinje((0.7, 0.4), (0.1, 0.3), (0.7, 0.2))", "y ≈ 0.3"),
        ("Halveringslinje((0.4, 0.7), (0.3, 0.1), (0.2, 0.7))", "x ≈ 0.3"),
        ("Halveringslinje((102.3, 57.4), (101.1, 57.1), (102.3, 56.8))", "y ≈ 57.1"),
        ("Halveringslinje((sqrt(3), 1), (0, 0), (-sqrt(3), 1))", "x ≈ 0"),
        ("Linje((pi, 2pi), (sqrt(2), 2sqrt(2)))", "y = 2*x"),
    ];
    for (line, expected) in table {
        let mut s = rows(&[&format!("l = {line}")]);
        assert_eq!(answer(&s.cas_rows()[0]), expected, "{line}");
        assert_eq!(answer_of(&mut s, "l"), expected, "{line}");
    }
    // Punkter funnet ved søk er ikke nøyaktigere enn det figuren viser.
    let mut s = rows(&["f(x) := x^4 - x - 3", "g(x) := 0x", "Skjæring(f, g)", "l = Linje(A, B)"]);
    assert_eq!(answer_of(&mut s, "l"), "y ≈ 0");
}

/// Svaret til raden `text`, med tegnet foran hver linje, eller feilkoden.
fn told(s: &mut Session, text: &str) -> String {
    let row = put(s, text);
    if let Some(code) = code(&row) {
        return code.to_owned();
    }
    let sign = |l: &setika_api::ResultLine| match l.sign {
        setika_api::ResultSign::Approx => "≈",
        setika_api::ResultSign::Equals => "=",
        _ => "→",
    };
    row.result
        .iter()
        .map(|l| format!("{} {}", sign(l), l.value.text))
        .collect::<Vec<_>>()
        .join(" | ")
}

/// G10: et punkt uten eksakt form er punktet raden viser, med ≈, i radene under.
#[test]
fn a_point_without_an_exact_form_can_be_used_below() {
    let point = ["c = Sirkel((1, 1), 3)", "A := PunktPå(c, 60°)"];
    for (text, answer) in [
        ("A", "≈ (2.5, 3.598076211)"),
        ("A + [1, 0]", "→ B ≈ (3.5, 3.598076211)"),
        ("A + (1, 0)", "cas.pointSum"),
        ("2A", "cas.pointProduct"),
        ("abs(A)", "≈ 4.381341395"),
        ("x(A) + 1", "≈ 3.5"),
        ("Avstand(A, (0, 0))", "≈ 4.381341395"),
    ] {
        assert_eq!(told(&mut rows(&point), text), answer, "{text}");
        // Uten navn i raden er svaret det samme.
        let mut s = rows(&["c = Sirkel((1, 1), 3)", "PunktPå(c, 60°)"]);
        assert_eq!(told(&mut s, text), answer, "{text} uten navn");
    }
    let mut s =
        rows(&["c = Sirkel((1, 1), 3)", "A := PunktPå(c, 60°)", "M := Midtpunkt(A, (0, 0))"]);
    assert_eq!(told(&mut s, "M"), "≈ (1.25, 1.799038106)");
    // Tallene i figuren uten avrunding er punktet, og en eksakt form er eksakt.
    let mut s =
        rows(&["L := PunktPå(Sirkel((0, 0), 2), 90°)", "T := Tyngdepunkt((0, 0), (1, 0), (0, 1))"]);
    assert_eq!(told(&mut s, "L"), "= (0, 2)");
    assert_eq!(told(&mut s, "T"), "= (1/3, 1/3)");
    // Desimaltall i det punktet er laget av, gir desimalsvar videre (D45).
    let mut s = rows(&["K := Speil((0, 0), (0.5, 1.5))"]);
    assert_eq!(told(&mut s, "x(K)/2"), "= 0.5");
    assert_eq!(told(&mut s, "abs(K)"), "≈ 3.16227766");
}

/// G11: en dreid vektor er vektoren raden viser: eksakt når `cos` og `sin` av vinkelen er det
/// (#251), ellers med svarrundingen.
#[test]
fn a_turned_vector_can_be_used_below() {
    let turned = ["u = [2, 1]", "Z := Roter(u, (0, 0), 90°)"];
    for (text, answer) in
        [("Z", "= [-1, 2]"), ("Z + u", "→ v = [1, 3]"), ("abs(Z)", "= sqrt(5)"), ("Z*u", "= 0")]
    {
        assert_eq!(told(&mut rows(&turned), text), answer, "{text}");
    }
    // Også vektoren uten navn i raden.
    let mut s = rows(&["Roter([2, 1], (0, 0), 90°)"]);
    assert_eq!(told(&mut s, "u"), "= [-1, 2]");
    assert_eq!(told(&mut s, "abs(u)"), "= sqrt(5)");
    let mut s = crate::common::session_on(SurfaceKind::Plane);
    assert_eq!(told(&mut s, "Y := Roter([2, 1], (0, 0), 30°)"), "→ [sqrt(3) - 1/2, 1 + sqrt(3)/2]");
    assert_eq!(told(&mut s, "Y"), "= [sqrt(3) - 1/2, 1 + sqrt(3)/2]");
    assert_eq!(told(&mut s, "Roter([2, 1], (0, 0), 30°)"), "→ u = [sqrt(3) - 1/2, 1 + sqrt(3)/2]");
    // En vinkel uten eksakt cos og sin gir svarrundingen når dokumentet har grader.
    let mut settings = s.settings();
    settings.angle_unit = setika_doc::AngleUnit::Degrees;
    s.set_settings(settings);
    assert_eq!(told(&mut s, "Z := Roter([2, 1], (0, 0), 40°)"), "≈ [0.889, 2.052]");
    assert_eq!(told(&mut s, "Z"), "≈ [0.889, 2.052]");
}

/// Vektoren fra en rad uten navn er regnet fra eksakte navn, så radene under får ikke ≈.
#[test]
fn a_vector_from_an_unnamed_row_is_exact_below() {
    for (command, length) in [("Enhetsvektor(w)", "= 1"), ("Projeksjon(w, [0, 1])", "= 4")] {
        let mut s = rows(&["w = [3, 4]", command]);
        assert_eq!(told(&mut s, "abs(u)"), length, "{command}");
    }
    // Raden under viser det raden over viste, også uten endelig desimalform.
    for (above, name, answer) in [
        ("w/7", "u", "= [3/7, 4/7]"),
        ("Vektor((1/7, 0), (1, 1))", "u", "= [6/7, 1]"),
        ("Vektor(P, (1, 1))", "u", "= [2/3, 0]"),
        ("P + w", "A", "= (10/3, 5)"),
    ] {
        let mut s = rows(&["w = [3, 4]", "P = (1/3, 1)", above]);
        assert!(told(&mut s, name).starts_with(answer), "{above}");
    }
    // Fra desimaltall er den desimaltall (D45).
    let mut s = rows(&["w = [0.3, 1]", "w/7"]);
    assert_eq!(told(&mut s, "u"), "≈ [0.04285714286, 0.1428571429]");
    let mut s = rows(&["w = [0.5, 1]", "w/2"]);
    assert_eq!(told(&mut s, "u"), "= [0.25, 0.5]");
    // Den dreide vektoren er eksakt, og det er også det som er regnet fra den.
    let mut s = rows(&["w = [3, 4]", "Z = Roter(w, (0, 0), 90°)", "2Z"]);
    assert_eq!(told(&mut s, "abs(u)"), "= 10");
}

/// G4: et punkt på en bue er punktet, ikke kallet med buelengden satt inn for buen.
#[test]
fn a_point_on_an_arc_is_a_point() {
    for (command, answer) in
        [("PunktPå(b, 0.5)", "(2, 2)"), ("Midtpunkt(b)", "(2, 2)"), ("Sentrum(b)", "(2, 0)")]
    {
        let mut s = rows(&["b = Halvsirkel((0, 0), (4, 0))"]);
        assert_eq!(told(&mut s, command), format!("→ A = {answer}"), "{command}");
        assert_eq!(told(&mut s, &format!("P := {command}")), format!("→ {answer}"), "{command}");
        assert_eq!(told(&mut s, "P"), format!("= {answer}"), "{command}");
        assert!(told(&mut s, "P + [1, 0]").starts_with("→ B = ("), "{command}");
    }
}

/// G9: avstanden fra et linjestykke eller en stråle til et punkt skrevet som tallpar kan stå i et
/// regnestykke, også når det nærmeste punktet er et endepunkt.
#[test]
fn the_distance_to_a_segment_can_be_used_in_arithmetic() {
    let mut s = rows(&["s = Linjestykke((0, 0), (3, 4))", "r = Stråle((0, 0), (1, 1))"]);
    assert_eq!(told(&mut s, "2*Avstand(s, (5, 0))"), "= 8");
    assert_eq!(told(&mut s, "Avstand(s, (5, 0)) + 1"), "= 5");
    assert_eq!(told(&mut s, "2*Avstand(s, (-3, -4))"), "= 10");
    assert_eq!(told(&mut s, "2*Avstand(s, (9, 0))"), "= 4*sqrt(13)");
    assert_eq!(told(&mut s, "2*Avstand(r, (1, 0))"), "= sqrt(2)");
}

/// En koordinat regnet fra hele tall er eksakt, også når den andre koordinaten er et desimaltall, med
/// og uten navn på punktet i raden.
#[test]
fn a_coordinate_is_decimal_only_when_made_of_decimals() {
    for (row, name) in [("M := Midtpunkt(A, B)", "M"), ("Midtpunkt(A, B)", "C")] {
        let mut s = rows(&["A = (2, 2)", "B = (-1, 0.5)", row]);
        assert_eq!(told(&mut s, name), "= (0.5, 1.25)", "{row}");
        assert_eq!(told(&mut s, &format!("x({name}) + 1")), "= 3/2", "{row}");
        assert_eq!(told(&mut s, &format!("y({name}) + 1")), "= 2.25", "{row}");
    }
}

/// Målet av noe skrevet med desimaltall er et desimaltall (D45), med og uten navn, også når
/// koordinaten er et helt tall (`x(u)`) eller målet er regnet av det navnet bygger på.
#[test]
fn a_measure_of_decimals_is_decimal() {
    let mut s = rows(&[
        "A = (0, 1.5)",
        "l := Linje((0, 0), (2, 1))",
        "c := Sirkel((0, 0), 1.5)",
        "u := [2, 0.5]",
        "M := Midtpunkt(A, (1, 0))",
    ]);
    for (row, answer) in [
        ("Avstand(A, l)", "≈ 1.341640786"),
        ("Avstand((0, 1.5), l)", "≈ 1.341640786"),
        ("2*Avstand(A, l)", "≈ 2.683281573"),
        ("Areal(c)", "≈ 7.068583471"),
        ("Radius(c)", "= 1.5"),
        ("Avstand((4, 0), c)", "= 2.5"),
        ("x(u)/3", "≈ 0.6666666667"),
        ("Avstand(M, Linje((0, 0), (1, 1)))", "≈ 0.1767766953"),
        ("Avstand((0, 2), l)", "= 4*sqrt(5)/5"),
    ] {
        assert_eq!(told(&mut s, row), answer, "{row}");
    }
    put_at(&mut s, 0, "A = (0, 2)");
    assert_eq!(told(&mut s, "Avstand(A, l)"), "= 4*sqrt(5)/5");
}

/// Vinkelen mellom punkter radene under kan regne eksakt med, er eksakt der også; mellom punkter som
/// bare finnes i figuren, står den med ≈.
#[test]
fn an_angle_from_a_point_on_a_graph_is_exact_below() {
    let mut s = rows(&[
        "f(x) := x^2",
        "A := PunktPå(f, 2)",
        "B := (0, 0)",
        "u := Vinkel(A, B, (1, 0))",
        "c := Sirkel((1, 1), 3)",
        "w := Vinkel(PunktPå(c, 60°), (1, 1), (4, 1))",
    ]);
    assert_eq!(told(&mut s, "u"), "= atan(2) | ≈ 1.107148718");
    assert_eq!(told(&mut s, "u + 1"), "= 1 + atan(2) | ≈ 2.107148718");
    assert_eq!(told(&mut s, "w"), "≈ 1.047197551");
}

/// Et punkt laget med en glider er den eksakte verdien for glideren, og følger endringer over.
#[test]
fn a_point_made_with_a_slider_is_exact_below() {
    let mut s = ten_digits();
    for text in ["t = 1", "A = (0, 0)", "C = (t, 3)", "M = Midtpunkt(A, C)"] {
        crate::common::make(&mut s, text);
    }
    assert_eq!(told(&mut s, "Avstand(A, M)"), "= sqrt(10)/2");
    assert_eq!(told(&mut s, "M"), "= (1/2, 3/2)");
    assert_eq!(told(&mut s, "abs(M)"), "= sqrt(10)/2");
    assert_eq!(told(&mut s, "abs(M)^2"), "= 5/2");
    let row = put_at(&mut s, 3, "C = (4, 3)");
    assert_eq!(code(&row), None);
    assert_eq!(told(&mut s, "abs(M)"), "= 5/2");
    put_at(&mut s, 4, "M = 5");
    assert_eq!(told(&mut s, "M + 1"), "= 6");
}

/// Et punkt satt på en sirkel eller et kjeglesnitt er avrundet, men ligger på kurven: raden gir den
/// ene tangenten i punktet, med samme svar begge veier. Uten toleransen i motoren ble det to nesten
/// like linjer, eller en påstand om at tangenten ikke finnes.
#[test]
fn a_tangent_in_a_point_placed_on_a_conic_is_one_line() {
    for (curve, at) in [
        ("c := Sirkel((0, 0), 5)", "53.1°"),
        ("c := Sirkel((0, 0), 5)", "60°"),
        ("c := Sirkel((0, 0), 5)", "180°"),
        ("c := Sirkel((1, -2), 3)", "200°"),
        ("c: x^2/9 + y^2/4 = 1", "0.7"),
        ("c: y^2 = 4x", "1.3"),
    ] {
        let mut s = rows(&[curve, &format!("A := PunktPå(c, {at})")]);
        for call in ["Tangent(A, c)", "Tangent(c, A)"] {
            let row = put(&mut s, call);
            assert_eq!(code(&row), None, "{curve}, {at}: {call}");
            assert_eq!(row.result.len(), 1, "{curve}, {at}: {call} ga {}", answer(&row));
            assert!(!answer(&row).contains('∨'), "{curve}, {at}: {call} ga {}", answer(&row));
        }
    }
}

/// Stigningstallet i tangenten er ett tall, også når den deriverte har flere ledd.
#[test]
fn the_slope_of_a_tangent_in_decimals_is_one_number() {
    let mut s = Session::default();
    put(&mut s, "f(x) := x + e^x");
    assert_eq!(answer(&put(&mut s, "Tangent(0.7, f)")), "l: y = 3.014*x + 0.604");
}

/// Svaret på hver rad, eller koden på feilen.
fn seen(s: &Session) -> Vec<String> {
    let rows = s.cas_rows();
    let answer = |r: &setika_api::CasRowDto| match (code(r), &r.output) {
        (Some(error), _) => format!("ERR {error}"),
        (None, output) => output.as_ref().map(|o| o.text.clone()).unwrap_or_default(),
    };
    rows.iter().map(answer).collect()
}

/// #275: `$n` til en figur er det samme som navnet på figuren, eller en feil som sier det. Før sto
/// raden tom, og `$4 + 1` snakket om et punkt.
#[test]
fn a_reference_to_a_figure_is_what_its_name_is() {
    let points = &["A := (0, 0)", "B := (3, 4)", "C := (0, 4)"][..];
    let named = [
        "Linjestykke(A, B)",
        "Sirkelbue(A, C, (4, 0))",
        "Linje(A, B)",
        "Sirkel(A, 2)",
        "Vinkel(A, B, C)",
        "Polylinje(A, B, C)",
        "Linjestykke((0, 0), (sqrt(2), sin(1)))",
        "Ellipse((-3, 0), (3, 0), 5)",
        "Ellipse(A, B, 6)",
        "Parabel(B, y = 1)",
        "Mangekant(A, B, C)",
        "Sektor(A, C, (4, 0))",
    ];
    for figure in named {
        let mut s = rows(points);
        put(&mut s, figure);
        let id = s.cas_rows()[3].object.unwrap();
        let name = s.object(id).unwrap().name.unwrap();
        for (by_row, by_name) in [
            ("$4".to_owned(), name.clone()),
            ("$4 + 1".to_owned(), format!("{name} + 1")),
            ("f(x) := $4*x".to_owned(), format!("f(x) := {name}*x")),
        ] {
            let shown = |text: &str| {
                let mut s = rows(points);
                put(&mut s, figure);
                let row = put(&mut s, text);
                let signs: Vec<_> = row.result.iter().map(|l| l.sign).collect();
                (seen(&s).pop(), signs, row.shown)
            };
            assert_eq!(shown(&by_row), shown(&by_name), "{by_row} for {figure}");
        }
    }
    let mut s = rows(points);
    for text in ["Stråle(A, B)", "$4", "$4 + 1", "$4 == 3", "m := $4", "$8"] {
        put(&mut s, text);
    }
    for row in [5, 6, 7, 9] {
        assert_eq!(seen(&s)[row - 1], "ERR fn.unusable", "rad {row}");
    }
    assert!(s.cas_rows()[7].object.is_some(), "m := $4");
    // To punkter: `$1` er ikke det ene av dem.
    let s = rows(&["Skjæring(x = 0, x^2 + y^2 = 4)", "$1"]);
    assert_eq!(seen(&s)[1], "ERR fn.unusable");
}

/// #275: også når figuren endres, skjules, byttes ut, slettes og kommer tilbake.
#[test]
fn a_reference_to_a_figure_follows_the_row() {
    let mut s = rows(&["A := (0, 0)", "B := (3, 4)", "Linjestykke(A, B)"]);
    for text in ["$3", "$3 + 1", "f(x) := $3*x", "Sirkel(A, $3)", "f(2)"] {
        put(&mut s, text);
    }
    let below = |s: &Session| seen(s)[3..].to_vec();
    let five = ["5", "6", "f(x) = 5*x", "c: x^2 + y^2 = 25", "10"];
    let ten = ["10", "11", "f(x) = 10*x", "c: x^2 + y^2 = 100", "20"];
    assert_eq!(below(&s), five);
    put_at(&mut s, 2, "B := (6, 8)");
    assert_eq!(below(&s), ten);
    s.cas_show(3, false);
    assert_eq!(below(&s), ten);
    s.cas_show(3, true);
    put_at(&mut s, 3, "Stråle(A, B)");
    assert_eq!(below(&s)[..2], ["ERR fn.unusable", "ERR fn.unusable"]);
    put_at(&mut s, 3, "0");
    assert_eq!(below(&s)[..3], ["0", "1", "f(x) = 0*x"]);
    s.undo();
    s.undo();
    assert_eq!(below(&s), ten);
    s.redo();
    assert_eq!(below(&s)[0], "ERR fn.unusable");
    s.undo();
    assert!(s.cas_delete(3));
    assert_eq!(seen(&s)[2..4], ["ERR cas.rowDeleted", "ERR cas.rowDeleted"]);
    s.undo();
    assert_eq!(below(&s), ten);
}

#[test]
fn a_reference_to_a_figure_in_space_is_what_its_name_is() {
    let mut s = ten_digits_on(SurfaceKind::Space);
    let sphere = "x^2 + y^2 + z^2 = 4";
    for (figure, alone, plus_one) in [
        ("Kule((0, 0, 0), 2)", sphere, "ERR cas.notRelation"),
        ("Plan((0, 0, 0), (1, 0, 0), (0, 1, 0))", "z = 0", "ERR cas.notRelation"),
        ("Linjestykke((0, 0, 0), (1, 2, 2))", "3", "4"),
        ("Sylinder((0, 0, 0), (0, 0, 2), 1)", "2*π", "1 + 2*π"),
        ("Kjegle((0, 0, 0), (0, 0, 2), 1)", "2*π/3", "1 + 2*π/3"),
        ("Mangekant((0, 0, 0), (1, 0, 0), (0, 1, 0))", "1/2", "3/2"),
    ] {
        put_at(&mut s, 1, figure);
        put_at(&mut s, 2, "$1");
        put_at(&mut s, 3, "$1 + 1");
        assert_eq!(seen(&s)[1..], [alone, plus_one], "{figure}");
    }
    // Navnet figuren har gitt legemet, er det samme tallet.
    put_at(&mut s, 1, "Sylinder((0, 0, 0), (0, 0, 2), 1)");
    put_at(&mut s, 2, "figur1");
    assert_eq!(seen(&s)[1], "2*π");
}
