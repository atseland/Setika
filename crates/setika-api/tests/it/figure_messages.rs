//! Figurkommandoer som ikke kan svare: raden sier hvorfor, i stedet for å stå tom eller gjenta
//! kommandoen (#248, #270).

use crate::common::{after, code, put, put_at, session_on, ten_digits};
use setika_api::{CalcResult, CasRowDto, Param, Session, SurfaceKind};

fn rows(texts: &[&str]) -> Session {
    let mut s = ten_digits();
    for text in texts {
        put(&mut s, text);
    }
    s
}

/// Linjene raden viser, skilt med ` | `.
fn shown(row: &CasRowDto) -> String {
    row.result.iter().map(|l| l.value.text.as_str()).collect::<Vec<_>>().join(" | ")
}

fn space(before: &[&str], text: &str) -> CasRowDto {
    let mut s = session_on(SurfaceKind::Space);
    for row in before {
        put(&mut s, row);
    }
    put(&mut s, text)
}

/// Koden feilen eller merknaden i raden viser til, med navnet når den har et.
fn missing(row: &CasRowDto) -> Option<(String, String)> {
    let error = row.error.as_ref()?;
    Some((
        error.code.clone(),
        match error.params.get("name")? {
            Param::Text(name) => name.clone(),
            _ => return None,
        },
    ))
}

fn unknown(name: &str) -> Option<(String, String)> {
    Some(("unknownName".to_owned(), name.to_owned()))
}

const FIGURE: [&str; 6] = [
    "O := (0, 0)",
    "P := (3, 1)",
    "c := Sirkel(O, 1)",
    "f(x) := x^2",
    "l: y = x",
    "s := Linjestykke(O, P)",
];

/// Et navn som ikke finnes, er det raden melder, i alle figurkommandoene, med og uten navn på
/// raden, og i Kalkulator.
#[test]
fn a_figure_command_names_the_unknown_object() {
    for call in [
        "Punkt(q)",
        "Linje(P, q)",
        "Linje(q, P)",
        "Stråle(P, q)",
        "Sirkel(q, 1)",
        "Sirkel(O, P, q)",
        "Mangekant(O, P, q)",
        "Midtpunkt(P, q)",
        "Midtnormal(P, q)",
        "Vinkelrett(l, q)",
        "Parallell(q, P)",
        "Halveringslinje(O, P, q)",
        "Tangent(q, c)",
        "Tangent(P, q)",
        "Tangent(1, q)",
        "Skjæring(q, l)",
        "Skjæring(f, q)",
        "SkjæringYAkse(q)",
        "Nullpunkt(q)",
        "PunktPå(q, 1)",
        "Avstand(P, q)",
        "Vinkel(O, P, q)",
        "Areal(q)",
        "Omkrets(q)",
        "Radius(q)",
        "Stigning(q)",
        "Sentrum(q)",
        "Brennpunkt(q)",
        "Speil(P, q)",
        "Projeksjon(P, q)",
    ] {
        assert_eq!(missing(&after(&FIGURE, call)), unknown("q"), "{call}");
        assert_eq!(missing(&after(&FIGURE, &format!("u := {call}"))), unknown("q"), "{call}");
        let CalcResult::Error { error, .. } = rows(&FIGURE).calculate(call, &[]) else {
            panic!("{call} har et svar i Kalkulator")
        };
        assert_eq!(error.code, "unknownName", "{call}");
    }
    for call in ["Tangent(A, f)", "Skjæring(f, z = 0)", "Avstand((0, 0, 0), f)", "Kule(f, 2)"] {
        assert_eq!(missing(&space(&[], call)), unknown("f"), "{call}");
    }
}

/// Et tall som mangler, kan fortsatt bli en glider, og en bokstav i et vanlig svar er ikke en feil
/// (D364, D403).
#[test]
fn a_missing_number_is_not_an_unknown_object() {
    for call in ["Sirkel(O, q)", "PunktPå(f, q)", "Sirkel((q, 0), 1)"] {
        let row = after(&FIGURE, call);
        assert_eq!((code(&row), row.undefined_names.as_slice()), (None, &["q".to_owned()][..]));
    }
    assert_eq!(shown(&after(&FIGURE, "Tangent(q, f)")), "y = 2*q*x - q^2");
    assert_eq!(shown(&after(&FIGURE, "Avstand((q, 0), O)")), "abs(q)");
    // Punktet har en ukjent, så begge tangentene står, også med navn.
    assert!(shown(&after(&FIGURE, "Tangent((q, 1), c)")).starts_with("y = 1 ∨ y = 2*q*x/"));
    let named = shown(&after(&FIGURE, "u := Tangent((q, 1), c)"));
    assert!(named.starts_with("u = {y = 1, y = 2*q*x/"), "{named}");
}

/// Bokstaven kan også komme fra en definisjon over. Får den en verdi, har raden svaret.
#[test]
fn an_unknown_letter_in_a_definition_is_named() {
    for (f, call, letter) in [
        ("f(x) = a*x^2", "Skjæring(f, 2)", "a"),
        ("f(x) = a*x^2", "Skjæring(f, x)", "a"),
        ("f = t^2 - 1", "Skjæring(f, 1)", "t"),
        ("f = t^2 - 1", "SkjæringYAkse(f)", "t"),
    ] {
        assert_eq!(missing(&after(&[f], call)), unknown(letter), "{f}; {call}");
    }
    let mut s = rows(&["a := 1", "f(x) = a*x^2", "Skjæring(f, 4)"]);
    assert_eq!(shown(&s.cas_rows()[2]), "A = (-2, 4) | B = (2, 4)");
    put_at(&mut s, 1, "b := 1");
    assert_eq!(missing(&s.cas_rows()[2]), unknown("a"));
    put_at(&mut s, 1, "a := 4");
    assert_eq!(shown(&s.cas_rows()[2]), "A = (-1, 4) | B = (1, 4)");
}

/// Løpevariabelen i en sum eller en følge er kjent inne i leddet.
#[test]
fn the_index_of_a_series_is_known() {
    let a = "A := (0, 0)";
    assert_eq!(shown(&after(&[a], "Sum(Avstand((k, 0), A); k, 1, 3)")), "6");
    assert_eq!(shown(&after(&[a], "Sum(Avstand((k, 0), (0, 0)); k, 1, 3)")), "6");
    assert_eq!(shown(&after(&[a], "Følge(Avstand((k, 0), A), k, 1, 3)")), "{1, 2, 3}");
    let letter = shown(&after(&[a], "Følge(Avstand((k, q), A), k, 1, 3)"));
    assert_eq!(letter, "{sqrt(q^2 + 1), sqrt(q^2 + 4), sqrt(q^2 + 9)}");
    assert_eq!(missing(&after(&[a], "Følge(Avstand((k, 0), B), k, 1, 3)")), unknown("B"));
}

fn note(row: &CasRowDto) -> Option<&str> {
    row.note.as_ref().map(|n| n.code.as_str())
}

#[test]
fn a_graph_that_misses_the_y_axis_says_so() {
    for call in ["SkjæringYAkse(ln(x))", "SkjæringYAkse(1/x)", "SkjæringYAkse(x = 2)"] {
        assert_eq!(note(&after(&[], call)), Some("row.noCrossing"), "{call}");
    }
    let mut s = rows(&["f(x) := ln(x)", "SkjæringYAkse(f)"]);
    assert_eq!(note(&s.cas_rows()[1]), Some("row.noCrossing"));
    put_at(&mut s, 1, "f(x) := ln(x + 1)");
    assert_eq!((note(&s.cas_rows()[1]), shown(&s.cas_rows()[1])), (None, "A = (0, 0)".to_owned()));
}

/// Kommandoen er ikke et svar, heller ikke når raden gir punktet navnet.
#[test]
fn a_point_command_answers_with_the_point() {
    let series = "Sum(x^k; k, 0, ∞)";
    for (call, point) in [
        (format!("SkjæringYAkse({series})"), "A = (0, 1)"),
        (format!("P := SkjæringYAkse({series})"), "P = (0, 1)"),
        (format!("PunktPå({series}, 0.5)"), "A ≈ (0.5, 2)"),
        ("Q := SkjæringYAkse(sqrt(x + 2))".to_owned(), "Q = (0, sqrt(2))"),
        ("R := PunktPå(x^2, 1)".to_owned(), "(1, 1)"),
    ] {
        assert_eq!(shown(&after(&[], &call)), point, "{call}");
    }
    assert_eq!(note(&after(&[], &format!("PunktPå({series}, 2)"))), Some("cas.undefined"));
    let mut s = rows(&["Q := SkjæringYAkse(sqrt(x + 2))", "Q", "2*y(Q)"]);
    assert_eq!(shown(&s.cas_rows()[1]), "(0, sqrt(2))");
    assert_eq!(shown(&s.cas_rows()[2]), "2*sqrt(2)");
    put_at(&mut s, 1, "Q := SkjæringYAkse(x + 3)");
    assert_eq!(shown(&s.cas_rows()[2]), "6");
}

/// `Asymptote(k, 2)` når kjeglesnittet ikke har dem, eller når nummeret er for høyt.
#[test]
fn a_conic_without_the_numbered_part_says_so() {
    let (ellipse, hyperbola) = ("x^2/4 + y^2 = 1", "x^2/4 - y^2 = 1");
    for call in ["Asymptote(k, 1)", "Asymptote(k, 2)", "w := Asymptote(k, 2)"] {
        assert_eq!(note(&after(&[&format!("k: {ellipse}")], call)), Some("row.noPoints"), "{call}");
        let written = call.replace('k', ellipse);
        assert_eq!(note(&after(&[], &written)), Some("row.noPoints"), "{written}");
    }
    assert_eq!(note(&after(&[], "Brennpunkt(y = x^2, 2)")), Some("geo.noSuchSolution"));
    for number in ["0", "3", "1.5"] {
        for conic in [ellipse, hyperbola] {
            let call = format!("Asymptote({conic}, {number})");
            assert_eq!(code(&after(&[], &call)), Some("geo.invalidDefinition"), "{call}");
        }
    }
    let mut s = rows(&[&format!("k: {ellipse}"), "Asymptote(k, 2)"]);
    put_at(&mut s, 1, &format!("k: {hyperbola}"));
    assert_eq!(shown(&s.cas_rows()[1]), "l: y = x/2");
    put_at(&mut s, 1, &format!("k: {ellipse}"));
    assert_eq!(note(&s.cas_rows()[1]), Some("row.noPoints"));
}

#[test]
fn a_matrix_command_asks_for_a_matrix() {
    for call in
        ["Determinant([1, 2, 3])", "Determinant([1, 2])", "Invers([1, 2, 3])", "Transponer((1, 2))"]
    {
        assert_eq!(code(&after(&[], call)), Some("cas.expectedMatrix"), "{call}");
        assert_eq!(code(&space(&[], call)), Some("cas.expectedMatrix"), "{call}");
    }
    assert_eq!(code(&after(&["v := [1, 2]"], "Determinant(v)")), Some("cas.expectedMatrix"));
    assert_eq!(shown(&after(&[], "Determinant([[1, 2], [3, 4]])")), "-2");
}

#[test]
fn two_spheres() {
    let unit = "Kule((0, 0, 0), 1)";
    for (other, expected) in [
        ("Kule((0, 0, 0), 1)", "row.coincide"),
        ("2x^2 + 2y^2 + 2z^2 = 2", "row.coincide"),
        ("Kule((5, 0, 0), 1)", "row.noCrossing"),
        ("Kule((0, 0, 0), 2)", "row.noCrossing"),
        ("Kule((1, 0, 0), 1)", "space.twoSpheres"),
        ("Kule((2, 0, 0), 1)", "space.twoSpheres"),
    ] {
        let written = space(&[], &format!("Skjæring({unit}, {other})"));
        assert_eq!(code(&written), Some(expected), "{other}");
        let named = [&*format!("k := {unit}"), &*format!("j := {other}")];
        let named =
            if other.contains('=') { [named[0], "j: 2x^2 + 2y^2 + 2z^2 = 2"] } else { named };
        assert_eq!(code(&space(&named, "Skjæring(k, j)")), Some(expected), "{other}");
    }
}

/// `S(r) := Areal(Sirkel((0, 0), r))` er en funksjon av radien, som er positiv.
#[test]
fn the_size_of_a_circle_is_a_function_of_its_letters() {
    for (row, answer) in [
        ("S(r) := Areal(Sirkel((0, 0), r))", "S(r) = π*r^2, r > 0"),
        ("S(r) := Omkrets(Sirkel((0, 0), r))", "S(r) = 2*π*r, r > 0"),
        ("S(a) := Areal(Sirkel((a, 0), 1))", "S(a) = π"),
        ("S(x) := Areal(Sirkel((0, 0), sqrt(x)))", "S(x) = π*x, x > 0"),
        ("S(x) := Areal(Sirkel((0, 0), (x, 1)))", "S(x) = π*(x^2 + 1)"),
    ] {
        assert_eq!(shown(&after(&[], row)), answer, "{row}");
    }
    assert_eq!(shown(&space(&[], "V(r) := Volum(Kule((0, 0, 0), r))")), "V(r) = 4*π*r^3/3, r > 0");
    assert_eq!(shown(&space(&[], "V(r) := Areal(Kule((0, 0, 0), r))")), "V(r) = 4*π*r^2, r > 0");
    let mut s = rows(&["S(r) := Areal(Sirkel((0, 0), r))", "S(2)", "S(0)", "S(-2)"]);
    let answers = |s: &Session| s.cas_rows()[1..].iter().map(shown).collect::<Vec<_>>();
    assert_eq!(answers(&s), ["4*π", "", ""]);
    assert_eq!(code(&s.cas_rows()[2]), Some("cas.undefinedAt"));
    assert_eq!(code(&s.cas_rows()[3]), Some("cas.undefinedAt"));
    put_at(&mut s, 1, "S(r) := Areal(Sirkel((0, 0), r + 3))");
    assert_eq!(answers(&s), ["25*π", "9*π", "π"]);
    // Uten parameter er radien en ukjent, og sentrum må finnes.
    assert_eq!(missing(&after(&[], "S(r) := Areal(Sirkel(M, r))")), unknown("M"));
    assert_eq!(missing(&after(&[], "Areal(Sirkel((0, 0), r))")), unknown("r"));
}

/// Codex-funnet på S73 (F1): kravene radien stiller selv, følger med når formelen ikke viser dem.
#[test]
fn the_size_of_a_circle_keeps_the_requirements_of_the_radius() {
    for (row, answer) in [
        ("S(r) := Areal(Sirkel((1/r, 0), 1))", "S(r) = π når r ≠ 0"),
        ("S(r) := Areal(Sirkel((sqrt(r), 0), 1))", "S(r) = π, r >= 0"),
        ("S(r) := Omkrets(Sirkel((ln(r), 0), 1))", "S(r) = 2*π, r > 0"),
        // Formelen viser kravet selv, eller et annet krav tar det med seg.
        ("S(r) := Areal(Sirkel((0, 0), 1/r))", "S(r) = π/r^2 når 1/r > 0"),
        ("S(r) := Areal(Sirkel((1/r, 0), r))", "S(r) = π*r^2, r > 0"),
        ("S(r) := Areal(Sirkel((r, 0), 1))", "S(r) = π"),
    ] {
        assert_eq!(shown(&after(&[], row)), answer, "{row}");
    }
    let row = space(&[], "V(r) := Volum(Kule((1/r, 0, 0), 1))");
    assert_eq!(shown(&row), "V(r) = 4*π/3 når r ≠ 0");

    let mut s = rows(&["S(r) := Areal(Sirkel((1/r, 0), 1))", "S(0)", "S(3)"]);
    let answers = |s: &Session| s.cas_rows()[1..].iter().map(shown).collect::<Vec<_>>();
    assert_eq!(answers(&s), ["", "π"]);
    assert!(code(&s.cas_rows()[1]).is_some());
    put_at(&mut s, 1, "S(r) := Areal(Sirkel((r, 0), 1))");
    assert_eq!(answers(&s), ["π", "π"]);
    assert!(s.undo());
    assert_eq!(answers(&s), ["", "π"]);
}

/// Codex-funnet på S73 (F3): `x` alene er grafen `y = x`, ikke et navn som mangler.
#[test]
fn x_alone_is_a_graph_in_tangent() {
    for (row, answer) in [("Tangent(x, a)", "y = x"), ("Tangent(a, x)", "y = x")] {
        assert_eq!(shown(&after(&[], row)), answer, "{row}");
    }
    assert_eq!(missing(&after(&[], "Tangent(2, q)")), unknown("q"));
    let mut s = rows(&["Tangent(x, a)"]);
    put_at(&mut s, 1, "Tangent(2, q)");
    assert!(s.cas_rows()[0].error.is_some());
    assert!(s.undo());
    assert_eq!(shown(&s.cas_rows()[0]), "y = x");
}

/// `Filtrer` måler avstanden fra hvert punkt i lista.
#[test]
fn a_list_of_points_is_filtered_by_distance() {
    let l = "l := {(1, 1), (5, 0), (3, 4)}";
    for (condition, kept) in [
        ("Avstand(Z, (0, 0)) > 3", "{(5, 0), (3, 4)}"),
        ("Avstand((0, 0), Z) = 5", "{(5, 0), (3, 4)}"),
        ("Avstand(Z, A) < 5", "{(1, 1)}"),
        ("Avstand(Z, A) > 9", "{}"),
        ("Avstand(Z, Linje((0, 0), (1, 1))) > 1", "{(5, 0)}"),
    ] {
        let row = after(&["A := (0, 0)", l], &format!("Filtrer(l; {condition}, Z)"));
        assert_eq!(code(&row), None, "{condition}");
        assert_eq!(shown(&row).trim_start_matches("liste1 = "), kept, "{condition}");
    }
    let row = after(&[l], "Filtrer(l; Avstand(Z, B) > 1, Z)");
    assert_eq!(missing(&row), unknown("B"));
    assert_eq!(shown(&after(&[], "Filtrer({1, 2, 3}; Z > 1, Z)")), "{2, 3}");
    let row = space(&["l := {(1, 1, 0), (5, 0, 0)}"], "Filtrer(l; Avstand(Z, (0, 0, 0)) > 3, Z)");
    assert_eq!(shown(&row).trim_start_matches("liste1 = "), "{(5, 0, 0)}");
}
