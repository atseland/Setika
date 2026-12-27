//! Et navn på en figur i regningen under (#176, D376 og D377): navnet gir det
//! raden som lager figuren, viste, eller en feil. Et linjestykke er lengden sin, en sirkel og en
//! linje er likningen, og en mangekant eller stråle kan ikke regnes med.

use crate::common::{answer, code, put, put_at, ten_digits};
use setika_api::Session;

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

#[test]
fn a_figure_without_one_number_cannot_be_used_in_arithmetic() {
    let mut s =
        rows(&["A = (0, 0)", "B = (3, 0)", "m = Mangekant(A, B, (0, 4))", "r = Stråle(A, B)"]);
    for text in ["m", "m + 1", "r", "2r"] {
        assert_eq!(code(&put(&mut s, text)), Some("fn.unusable"), "{text}");
    }
    // Målene velger eleven selv (D368).
    assert_eq!(answer_of(&mut s, "Areal(m)"), "6");
    assert_eq!(answer_of(&mut s, "Omkrets(m)"), "12");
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
    s.set_surface(setika_api::SurfaceKind::Space);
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
        &["h = Sirkelbue((0, 0), (1, 0), (0, 1))"],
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
    let mut s = rows(&["h = Sirkelbue((0, 0), (1, 0), (0, 1))"]);
    assert_ne!(answer_of(&mut s, "10^11*h"), "157079632679");

    let mut s = Session::new();
    s.set_surface(setika_api::SurfaceKind::Space);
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
        (AngleUnit::Degrees, "v ≈ 53.13°", "53.13", ("atan(4/3) + 1", "54.13"), "90"),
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
    let mut s = crate::common::session_on(setika_api::SurfaceKind::Plane);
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
