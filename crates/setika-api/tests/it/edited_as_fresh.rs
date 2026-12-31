//! En rad som skrives om, gir nøyaktig det samme som de samme radene skrevet i et nytt dokument
//! (D366): raden selv, radene under og objektene i figuren. Tabellen prøver hver sak på alle veiene
//! eleven kan gå videre: nye rader, «Lag glider», lagre og åpne, angre og gjør om, og å skrive
//! den første teksten tilbake.

use serde_json::{Value, to_value};
use setika_api::{CasMode, CasResult, ObjectPatch, Session, Sliders, SurfaceKind};

use crate::common::ten_digits_on;
use SurfaceKind::{Plane, Space};

struct Case {
    surface: SurfaceKind,
    rows: &'static [&'static str],
    /// Rader (fra 1) som skrives om, i rekkefølge.
    edits: &'static [(usize, &'static str)],
    /// Rader eleven skriver etterpå.
    after: &'static [&'static str],
}

const fn case(
    surface: SurfaceKind,
    rows: &'static [&'static str],
    edits: &'static [(usize, &'static str)],
    after: &'static [&'static str],
) -> Case {
    Case { surface, rows, edits, after }
}

/// Raden mister objektet sitt fordi et navn mangler: punkter, linjer og sirkler.
const FIGURES: &[Case] = &[
    // Verdien fra figuren videre i radene under (G4, G9, G10, G11).
    case(
        Plane,
        &[
            "c := Sirkel((1, 1), 3)",
            "A := PunktPå(c, 60°)",
            "A + [1, 0]",
            "M := Midtpunkt(A, (0, 0))",
            "abs(M)",
        ],
        &[
            (1, "c := Sirkel((0, 0), 2)"),
            (2, "A := PunktPå(c, 90°)"),
            (2, "A := (1/3, 2)"),
            (1, "c := Sirkel((k, 0), 2)"),
        ],
        &["M", "x(M) + 1", "Avstand(A, M)"],
    ),
    case(
        Plane,
        &["u := [2, 1]", "Z := Roter(u, (0, 0), 90°)", "Z + u", "abs(Z)"],
        &[(1, "u := [1, t]"), (1, "u := [0, 0]"), (2, "Z := [1/3, 2]")],
        &["Z", "2Z"],
    ),
    case(
        Plane,
        &["b := Halvsirkel((0, 0), (4, 0))", "S := Sentrum(b)", "P := PunktPå(b, 0.5)", "abs(P)"],
        &[(1, "b := Linjestykke((0, 0), (4, 0))"), (1, "b := Sirkelbue((0, 0), (1, 0), (0, 1))")],
        &["S", "P", "2*Avstand(P, S)"],
    ),
    case(
        Plane,
        &["s := Linjestykke((0, 0), (3, 4))", "2*Avstand(s, (5, 0))"],
        &[(1, "s := Stråle((0, 0), (1, 1))"), (1, "s := 3")],
        &["Avstand(s, (9, 0)) + 1"],
    ),
    case(
        Plane,
        &["A := (1, 2)", "B := (3, 1)", "l := Linje(A, B)", "Avstand((0, 0), l)"],
        &[(2, "B := (3, k)")],
        &["Sirkel(A, B)", "Midtpunkt(A, B)", "Stigning(l)", "B = A", "Avstand(A, B)"],
    ),
    case(
        Plane,
        &["A := (1, 2)", "s := Linjestykke(A, (4, 6))", "Lengde(s)"],
        &[(1, "A := (h, 2)")],
        &["Lengde(s)", "Midtpunkt(s)"],
    ),
    case(
        Plane,
        &["l: y = 2x + 1", "Skjæring(l, y = 3)", "Stigning(l)"],
        &[(1, "l: y = a*x + 1")],
        &["P := Skjæring(l, y = 0)", "Avstand((0, 0), l)"],
    ),
    case(
        Plane,
        &["c: x^2 + y^2 = 4", "Areal(c)", "Skjæring(c, y = x)", "Radius(c)"],
        &[(1, "c: x^2 + y^2 = r")],
        &["Omkrets(c)", "Senter(c)"],
    ),
    case(
        Plane,
        &["c := Sirkel((0, 0), 2)", "Areal(c)"],
        &[(1, "c := Sirkel((0, 0), r)")],
        &["Omkrets(c)", "Radius(c)"],
    ),
    // En linje skrevet som parameterframstilling (D402), også når parameteren blir definert.
    case(
        Plane,
        &[
            "a := 1",
            "l: {x = a + t, y = 2 + 3t}",
            "Skjæring(l, y = 0)",
            "Bytt(l; t = 2)",
            "Stigning(l)",
        ],
        &[
            (2, "l: X = (1, 2) + s*[1, a]"),
            (1, "t := 1/3"),
            (1, "s := 2"),
            (2, "l: (x, y) = (t^2, t)"),
            (1, "b := 1"),
            (2, "l: (x, y) = (1, 2) + t*[k, 1]"),
        ],
        &["l", "Avstand((0, 0), l)", "Løs(l; y)"],
    ),
    case(
        Plane,
        &["A := (1, 2)", "v := [1, 3]", "l: X = A + t*v", "Avstand((0, 0), l)"],
        &[(2, "w := [1, 3]"), (1, "B := (1, 2)"), (2, "t := 2"), (1, "X := (1, 2)")],
        &["Skjæring(l, y = 0)"],
    ),
    // Navnet er tatt av raden over, og blir ledig når den skrives om.
    case(Plane, &["A := (1, 1)", "A: (2, 2)"], &[(1, "2 + 3")], &["A", "Avstand(A, (0, 0))"]),
    case(
        Plane,
        &["c := (1, 1)", "c = Sirkel((0, 0), 2)"],
        &[(1, "2 + 3")],
        &["Areal(c)", "Skjæring(c, y = x)"],
    ),
    case(Plane, &["f(x) := x^2", "f = x + 1"], &[(1, "2 + 3")], &["f(2)"]),
    case(
        Plane,
        &["l := (1, 1)", "l: {x = 1 + t, y = 2 + 3t}"],
        &[(1, "2 + 3"), (1, "l := (0, 0)"), (1, "B := (1, 1)")],
        &["Skjæring(l, y = 0)"],
    ),
    // En målt vinkel går eksakt inn i dreiningen også etter at punktene er skrevet om.
    case(
        Plane,
        &["P := (0, 0)", "Q := (3, 0)", "S := (0, 4)", "α := Vinkel(P, Q, S)", "Roter(P, Q, α)"],
        &[(3, "S := (0, k)")],
        &["Roter(P, Q, 2*α)", "Skaler(Q, P, Avstand(P, S))"],
    ),
];

/// Funksjoner, løsninger av ett kall, objekter med navn fra appen, og en rad som venter lenge.
const FUNCTIONS_AND_NAMES: &[Case] = &[
    case(
        Plane,
        &["f(x) := x^2 - 4", "Nullpunkt(f)", "Tangent(1, f)", "f(2)", "g(x) := f(x) + 1"],
        &[(1, "f(x) := x^2 - a")],
        &["Bunnpunkt(f)", "f'(3)", "Integral(f, 0, 1)", "Skjæring(f, y = 2)"],
    ),
    // Uten navn i raden: objektet hadde et navn appen valgte. Nye objekter uten navn ville fått
    // det mens raden venter, så radene etterpå har navn.
    case(
        Plane,
        &["(1, 2)", "Avstand((0, 0), A)", "y = 2x", "Stigning(l)"],
        &[(1, "(1, k)"), (3, "y = m*x")],
        &["B := (3, 3)", "Avstand((0, 0), A)", "Stigning(l)"],
    ),
    // Mangekanten tar med seg sidene.
    case(
        Plane,
        &["A := (0, 0)", "T := Mangekant(A, (4, 0), (0, 3))", "Areal(T)"],
        &[(2, "T := Mangekant(A, (q, 0), (0, 3))")],
        &["Omkrets(T)", "a"],
    ),
    // Et kall med flere løsninger tar med seg alle.
    case(
        Plane,
        &["c: x^2 + y^2 = 25", "Skjæring(c, y = x + 1)", "Avstand(A, B)"],
        &[(2, "Skjæring(c, y = x + n)")],
        &["C := (7, 7)", "Avstand(A, B)"],
    ),
    // Et ukjent objekt, ikke et tall.
    case(
        Plane,
        &["A := (1, 2)", "B := (3, 1)", "l := Linje(A, B)", "Stigning(l)"],
        &[(3, "l := Linje(A, C)")],
        &["Vinkel(l, y = 0)", "Avstand((0, 0), l)"],
    ),
    // Navnet blir kjent i en rad over.
    case(
        Plane,
        &["w := 1", "B := (3, 1)", "Avstand((0, 0), B)"],
        &[(2, "B := (3, k)"), (1, "k := 2")],
        &["Avstand((1, 1), B)"],
    ),
    // Raden er skrevet om flere ganger mens den venter.
    case(
        Plane,
        &["A := (1, 2)", "Avstand((0, 0), A)"],
        &[(1, "A := (k, 2)"), (1, "A := (k, m)"), (1, "A := (k, 5)")],
        &["Linje(A, (0, 0))"],
    ),
    case(
        Plane,
        &["A := (1, 2)", "Avstand((0, 0), A)"],
        &[(1, "A := (k, 2)"), (1, "A := (3, 4)")],
        &["Linje(A, (0, 0))"],
    ),
    // Navnet blir et tall, en funksjon eller et annet navn.
    case(
        Plane,
        &["A := (1, 2)", "Avstand((0, 0), A)", "A + 1"],
        &[(1, "A := 5")],
        &["2A", "Linje(A, (0, 0))"],
    ),
    case(
        Plane,
        &["A := (1, 2)", "l := Linje(A, (0, 0))"],
        &[(1, "B := (k, 2)")],
        &["Avstand((0, 0), A)", "A := 3", "A + 1"],
    ),
    // Raden manglet noe da den ble skrevet, og får det nå.
    case(
        Plane,
        &["A := (1, 2)", "B := (3, k)", "l := Linje(A, B)", "Sirkel(A, B)", "Avstand(A, B)"],
        &[(2, "B := (3, 1)")],
        &["Midtpunkt(A, B)"],
    ),
    case(
        Plane,
        &["f(x) := x^2 - a", "Nullpunkt(f)", "g(x) := x + 1", "Skjæring(f, g)"],
        &[(1, "f(x) := x^2 - 4")],
        &["f(1)"],
    ),
    case(Plane, &["A := (1, 2)", "B := 2A", "l := Linje(A, (0, 0))"], &[(1, "A := 5")], &["B + 1"]),
];

const IN_SPACE: &[Case] = &[
    // Figurer med navn (D399): linjen, skjæringspunktet, skjæringslinjen, sirkelen og legemet.
    case(
        Space,
        &[
            "A := (1, 0, 0)",
            "l := Linje(A, (0, 2, 0))",
            "P := Skjæring(l, x = 0)",
            "abs(P)",
            "T := Pyramide((0, 0, 0), A, (0, 1, 0), (0, 0, 1))",
            "m := Mangekant((0, 0, 0), A, (0, 1, 0))",
        ],
        &[
            (1, "A := (3, 0, 1)"),
            (1, "A := (0, 0, 0)"),
            (1, "A := (1, k, 0)"),
            (1, "A := (1/3, 0, 0)"),
        ],
        &["P", "Vektor(P, (0, 0, 0))", "Volum(T)", "Areal(m)"],
    ),
    case(
        Space,
        &[
            "a := 1",
            "k := Kule((0, 0, 0), 2)",
            "c := Skjæring(k, z = a)",
            "m := Skjæring(x + y + z = a, x - y = 0)",
            "S := Sylinder((0, 0, 0), (0, 0, a), 1)",
        ],
        &[(1, "a := 5"), (1, "a := sqrt(2)"), (3, "c := Skjæring(k, x = 0)"), (1, "a := 0")],
        &["Radius(c)", "Avstand((0, 0, 0), m)", "Volum(S)"],
    ),
    // Linjen er eksakt eller avrundet etter punktene den går gjennom.
    case(
        Space,
        &["A := (1/3, 0, 0)", "l := Linje(A, (0, 1/7, 1))", "Linje(A, l)", "Skjæring(l, z = 1)"],
        &[
            (1, "A := (0.1, 0, 0)"),
            (1, "A := (sqrt(2), 0, 0)"),
            (1, "A := (0, 1/7, 1)"),
            (1, "A := (k, 0, 0)"),
            (2, "l := Skjæring(x + y + z = 1, x - y = 0)"),
        ],
        &["Avstand((0, 0, 0), l)", "Linje(A, (1, 1, 1))"],
    ),
    case(
        Space,
        &["m := (1, 1, 1)", "m: (x, y, z) = (1, 2, 3) + t*[1, 3, 1]"],
        &[(1, "2 + 3")],
        &["Skjæring(m, z = 5)"],
    ),
    // Parameterframstillinger (D402): navnene i dem, og en parameter som blir definert.
    case(
        Space,
        &[
            "A := (1, 2, 3)",
            "l: X = A + t*[1, 3, 1]",
            "m: {x = 1 + s, y = 2 - s, z = 3}",
            "Skjæring(l, m)",
            "Bytt(l; t = 2)",
            "Avstand((0, 0, 0), l)",
        ],
        &[
            (1, "A := (1/3, 2, 3)"),
            (1, "t := 2"),
            (1, "A := (0, 0, 0)"),
            (1, "A := (k, 0, 0)"),
            (2, "l: (x, y, z) = (1, 2, 3) + s*[1, 1, 0] + t*[0, 0, 1]"),
            (2, "l: {x = 1 + r, y = r, z = 0.5}"),
        ],
        &["l", "Linje((0, 0, 0), l)", "Vinkel(l, z = 0)"],
    ),
    case(
        Space,
        &["u := [1, t, 2]", "u", "abs(u)"],
        &[(1, "u := [1, 2, 2]"), (1, "u := Vektor((0, 0, 0), (1, 1, 1))")],
        &["2u"],
    ),
    // Grunnflaten krysser seg selv, og får så et areal igjen.
    case(
        Space,
        &[
            "C := (2, 2, 0)",
            "T := Pyramide((0, 0, 0), (2, 0, 0), C, (0, 2, 0), (0, 0, 3))",
            "Volum(T)",
        ],
        &[(1, "C := (-1, 1, 0)"), (1, "C := (2, 2, 1)"), (1, "C := (3, 3, 0)")],
        &["Overflate(T)", "Areal(Mangekant((0, 0, 0), C, (2, 0, 0), (0, 2, 0)))"],
    ),
    case(
        Space,
        &["B := (2, 0, 0)", "K := Kule(B, 1)", "Avstand((0, 0, 0), B)", "Volum(K)"],
        &[(1, "B := (t, 0, 0)")],
        &["Kule(B, 3)", "Avstand((0, 0, 0), K)", "Linje(B, (0, 1, 0))"],
    ),
    case(
        Space,
        &["K := Kule((0, 0, 0), 2)", "Volum(K)"],
        &[(1, "K := Kule((0, 0, 0), r)")],
        &["Overflate(K)", "Radius(K)", "Skjæring(K, z = 1)"],
    ),
    case(
        Space,
        &["p: x + y + z = 1", "Avstand((0, 0, 0), p)", "Skjæring(p, z = 0)"],
        &[(1, "p: x + y + a*z = 1")],
        &["Normalvektor(p)", "Vinkel(p, z = 0)"],
    ),
    case(
        Space,
        &["A := (1, 0, 0)", "l := Linje(A, (0, 1, 1))", "Avstand((0, 0, 0), l)"],
        &[(1, "A := (1, k, 0)")],
        &["Skjæring(l, z = 0)", "Plan(A, (0, 1, 0), (0, 0, 1))"],
    ),
    case(
        Space,
        &["f(x, y) := x^2 + y^2", "f(1, 2)"],
        &[(1, "f(x, y) := a*x^2 + y^2")],
        &["f(2, 2)"],
    ),
];

/// Raden får et annet antall løsninger, som hver er et objekt.
const SOLUTIONS: &[Case] = &[
    case(
        Plane,
        &["Tangent((0, -1), x^2)", "Stigning(m)"],
        &[(1, "Tangent((0, -4), x^2)")],
        &["Avstand((0, 0), l)", "y = 3"],
    ),
    // Fra én løsning, eller et annet slags objekt, til to, og tilbake til én.
    case(
        Plane,
        &["Tangent((1, 1), x^2)", "Stigning(l)"],
        &[(1, "Tangent((0, -4), x^2)")],
        &["Stigning(m)"],
    ),
    case(
        Plane,
        &["Tangent((0, -1), x^2)", "Stigning(m)"],
        &[(1, "Tangent((1, 1), x^2)")],
        &["Stigning(l)"],
    ),
    case(
        Plane,
        &["t := Tangent((0, -1), x^2)", "Stigning(t)"],
        &[(1, "t := y = 3x"), (1, "t := Tangent((0, -4), x^2)")],
        &["Avstand((0, 0), t)"],
    ),
    case(Plane, &["y = 3x"], &[(1, "Tangent((0, -4), x^2)")], &["Stigning(l)"]),
    case(Plane, &["Tangent((0, -4), x^2)"], &[(1, "y = 3x")], &["Stigning(l)"]),
    case(
        Plane,
        &["c: x^2 + y^2 = 4", "Skjæring(c, y = 2)", "Avstand(A, (0, 0))"],
        &[(2, "Skjæring(c, y = x)")],
        &["Avstand(A, B)"],
    ),
    case(
        Plane,
        &["c: x^2 + y^2 = 4", "Skjæring(c, y = x)", "Avstand(A, B)"],
        &[(2, "Skjæring(c, y = 2)")],
        &["Avstand(A, (0, 0))"],
    ),
    case(
        Plane,
        &["Nullpunkt(x^2 - 4)", "Avstand(A, B)"],
        &[(1, "Nullpunkt(x^3 - 4x)")],
        &["Avstand(A, C)"],
    ),
    case(
        Plane,
        &["Mangekant((0, 0), (4, 0), (0, 3))", "Lengde(b)", "Midtpunkt(b)"],
        &[(1, "Mangekant((0, 0), (4, 0), (4, 3), (0, 3))")],
        &["y = 1", "Lengde(c)"],
    ),
    case(
        Plane,
        &["Mangekant((0, 0), (4, 0), (4, 3), (0, 3))", "Lengde(c)", "Midtpunkt(c)"],
        &[(1, "Mangekant((0, 0), (4, 0), (1, 3))")],
        &["y = 1", "Lengde(b)"],
    ),
    case(
        Space,
        &["(1, 2, 3)", "Avstand((0, 0, 0), A)"],
        &[(1, "Skjæring(Kule((0, 0, 0), 3), Linje((0, 0, 0), (1, 2, 2)))")],
        &["Avstand(A, B)", "x + y + z = 1"],
    ),
    case(
        Space,
        &["Skjæring(Kule((0, 0, 0), 3), Linje((0, 0, 0), (1, 2, 2)))", "Avstand(A, B)"],
        &[(1, "Skjæring(Kule((0, 0, 0), 6), Linje((0, 0, 0), (1, 2, 2)))")],
        &["Linje(A, (0, 0, 1))"],
    ),
    case(
        Space,
        &["Skjæring(Kule((0, 0, 0), 3), Linje((0, 0, 0), (1, 2, 2)))", "Avstand(A, B)"],
        &[(1, "Skjæring(z = 1, Linje((0, 0, 0), (1, 2, 2)))")],
        &["Avstand(A, (0, 0, 0))"],
    ),
    case(
        Space,
        &[
            "S := Skjæring(Kule((0, 0, 0), 3), Linje((0, 0, 0), (1, 2, 2)))",
            "Avstand(S, (0, 0, 0))",
        ],
        &[
            (1, "S := (1, 1, 1)"),
            (1, "S := Skjæring(Kule((0, 0, 0), 6), Linje((0, 0, 0), (1, 2, 2)))"),
        ],
        &["Linje(S, (0, 0, 1))"],
    ),
];

/// Raden gir et annet slag objekt enn før, eller sitt første, og radene under bygger på det.
const ANOTHER_KIND: &[Case] = &[
    // Den nye teksten tegner ikke seg selv, så figuren raden hadde, går.
    case(Plane, &["f(x) := x^2", "A := (1, 2)"], &[(2, "Deriver(f)")], &["f(3)"]),
    case(Plane, &["B := (3, 1)", "f(x) := 1/x"], &[(2, "$1")], &["Avstand(B, (0, 0))"]),
    case(Plane, &["l: y = 2x", "f(x) := x^2"], &[(2, "Stigning(l)")], &["5"]),
    case(Plane, &["a := -4", "f(x) := x^2"], &[(2, "b := sqrt(a)")], &["b^2"]),
    // Raden ventet på et navn før den ble et tall.
    case(Plane, &["f(x) := x^2"], &[(1, "b := sqrt(a)"), (1, "b := 2")], &["b + 1"]),
    case(Plane, &["5", "l: y = 2x"], &[(2, "b := a + 1"), (1, "a := 1/3")], &["b + 1"]),
    // En linje heter ikke `f`.
    case(Plane, &["f(x) := x^2 - 1"], &[(1, "y = 2x")], &["Stigning(l)"]),
    // Radene under tegnes etter raden, så de ikke tar navnet dens.
    case(
        Plane,
        &["7", "Skjæring(A, y = 1)", "Areal(A)"],
        &[(1, "A := Sirkel((0, 0), 2)")],
        &["Avstand((0, 0), B)"],
    ),
    case(
        Plane,
        &["A := [1, 2]", "l := Linje(A, (9, 9))"],
        &[(1, "A := Skjæring(x^2, y = 3)")],
        &["Avstand((0, 0), A)"],
    ),
    case(
        Plane,
        &["A: x^2 + y^2 = 4", "Skjæring(A, y = 1)", "Stigning(A)"],
        &[(1, "A := Avstand((0, 0), (3, 4))")],
        &["A + 1"],
    ),
    // Den andre løsningen får navnet til en ny linje, ikke til et punkt.
    case(
        Plane,
        &["A := Skjæring(x^2, y = 3)", "Stigning(A)"],
        &[(1, "A := Tangent((0, -4), x^2)")],
        &["Stigning(l)"],
    ),
    case(
        Space,
        &["A := Kule((0, 0, 0), 2)", "Skjæring(A, z = 0)", "Volum(A)"],
        &[(1, "A := 3")],
        &["A + 1"],
    ),
    case(
        Space,
        &["A := Kule((0, 0, 0), 2)", "Avstand((0, 0, 0), A)"],
        &[(1, "A: x = 3")],
        &["Vinkel(A, z = 0)"],
    ),
    // Den deriverte av en funksjon under er like ukjent som funksjonen.
    case(
        Plane,
        &["Q := (4, 0)", "f(x) := x^2", "Avstand(Q, (0, 0))"],
        &[(1, "Q := (1, f'(1))")],
        &["Midtpunkt(Q, (0, 0))"],
    ),
    // `P'` er et eget punkt når en rad over har definert det, også med `P` under (et speilbilde).
    case(
        Plane,
        &["P' := (1, 2)", "M := (0, 0)", "P := (5, 6)"],
        &[(2, "M := Midtpunkt(P', (0, 0))")],
        &["Avstand(P', P)", "Linje(P', M)"],
    ),
    // En funksjon av x tegnes ikke i rommet.
    case(Space, &["(1, 2, 3)", "5"], &[(1, "g(x) := x^2")], &["7"]),
    case(
        Space,
        &["Skjæring(Kule((0, 0, 0), 3), Linje((0, 0, 0), (1, 2, 2)))"],
        &[(1, "Plan((0, 0, 0), (1, 0, 0), (0, 1, 0))")],
        &["Radius(Kule((0, 0, 0), 3))"],
    ),
];

/// Radene slik eleven ser dem, uten id-ene, som følger når objektet ble laget.
fn seen(s: &Session) -> (Vec<Value>, Vec<Value>) {
    let objects = s.objects();
    let name = |id: u64| objects.iter().find(|o| o.id == id).map(|o| o.name.clone());
    let rows = s
        .cas_rows()
        .iter()
        .map(|row| {
            let mut seen = to_value(row).expect("JSON");
            seen["object"] = to_value(row.object.map(name)).expect("JSON");
            let fields = seen.as_object_mut().expect("en rad");
            fields.remove("owns");
            // Gliderne figuren følger, som id-er.
            fields.remove("sliders");
            for slider in
                fields.get_mut("rowSliders").and_then(Value::as_array_mut).into_iter().flatten()
            {
                slider.as_object_mut().expect("en glider").remove("id");
            }
            seen
        })
        .collect();
    let mut objects: Vec<Value> = objects
        .iter()
        .map(|o| to_value((&o.name, &o.kind, &o.text, o.visible, &o.decimal_value)).expect("JSON"))
        .collect();
    objects.sort_by_key(Value::to_string);
    (rows, objects)
}

fn write(s: &mut Session, rows: &[&str]) {
    for text in rows {
        let next = s.cas_rows().len() + 1;
        let _ = s.cas_eval(next, text, CasMode::Exact);
    }
}

pub(crate) fn fresh(surface: SurfaceKind, rows: &[&str]) -> Session {
    let mut s = ten_digits_on(surface);
    write(&mut s, rows);
    s
}

pub(crate) fn reopened(s: &Session, surface: SurfaceKind) -> Session {
    let mut opened = ten_digits_on(surface);
    opened.load_document(&s.to_document().expect("lagres")).expect("åpnes");
    opened.set_surface(surface);
    opened
}

/// Trykk «Lag glider» på raden, når den tilbyr det.
fn make_sliders(s: &mut Session, row: usize) -> bool {
    !s.cas_rows()[row - 1].undefined_names.is_empty()
        && matches!(s.cas_show_with(row, true, Sliders::Create), CasResult::Ok { .. })
}

/// Hva som er ulikt i de to øktene, tomt når eleven ser det samme.
pub(crate) fn differences(what: &str, edited: &Session, fresh: &Session) -> Vec<String> {
    let ((rows, objects), (want_rows, want_objects)) = (seen(edited), seen(fresh));
    let mut found = Vec::new();
    if rows.len() != want_rows.len() {
        found.push(format!("{what}: {} rader, ikke {}", rows.len(), want_rows.len()));
    }
    for (row, want) in rows.iter().zip(&want_rows) {
        let (Some(fields), Some(want)) = (row.as_object(), want.as_object()) else { continue };
        for (field, value) in fields.iter().filter(|(k, v)| want.get(*k) != Some(v)) {
            found.push(format!(
                "{what}: rad {} {}: {field} er {value}, ikke {}",
                row["row"],
                row["input"],
                want.get(field).unwrap_or(&Value::Null)
            ));
        }
    }
    for object in objects.iter().filter(|o| !want_objects.contains(o)) {
        found.push(format!("{what}: objektet {object} finnes ikke i det nye dokumentet"));
    }
    for object in want_objects.iter().filter(|o| !objects.contains(o)) {
        found.push(format!("{what}: objektet {object} mangler"));
    }
    found
}

fn check(case: &Case) -> Vec<String> {
    let &Case { surface, rows, edits, after } = case;
    let mut texts = rows.to_vec();
    let mut edited = fresh(surface, rows);
    for &(row, text) in edits {
        texts[row - 1] = text;
        let _ = edited.cas_eval(row, text, CasMode::Exact);
    }
    let new = fresh(surface, &texts);
    let mut found = differences("skrevet om", &edited, &new);

    let mut opened = reopened(&edited, surface);
    found.extend(differences("åpnet", &opened, &new));

    // Angre går tilbake til den første teksten, og gjør om fram igjen.
    for _ in edits {
        edited.undo();
    }
    found.extend(differences("angret", &edited, &fresh(surface, rows)));
    for _ in edits {
        edited.redo();
    }
    found.extend(differences("gjort om", &edited, &new));

    // Radene eleven skriver etterpå, i økten og i den åpnede fila.
    texts.extend(after);
    let longer = fresh(surface, &texts);
    write(&mut edited, after);
    found.extend(differences("nye rader", &edited, &longer));
    write(&mut opened, after);
    found.extend(differences("nye rader, åpnet", &opened, &longer));

    // «Lag glider» på den omskrevne raden, og angret igjen. Radene under tegnes med glideren, som
    // når eleven lager den før de skrives.
    let (row, _) = edits[0];
    let mut with_sliders = fresh(surface, &texts[..row]);
    make_sliders(&mut with_sliders, row);
    write(&mut with_sliders, &texts[row..]);
    make_sliders(&mut opened, row);
    found.extend(differences("glider, åpnet", &opened, &with_sliders));
    let made = make_sliders(&mut edited, row);
    found.extend(differences("glider", &edited, &with_sliders));
    if made {
        edited.undo();
    }

    // Den første teksten skrevet tilbake.
    for &(row, _) in edits {
        texts[row - 1] = rows[row - 1];
        let _ = edited.cas_eval(row, rows[row - 1], CasMode::Exact);
    }
    found.extend(differences("rettet", &edited, &fresh(surface, &texts)));
    found.iter().map(|f| format!("{edits:?} {f}")).collect()
}

fn check_all(cases: &[Case]) {
    let found: Vec<String> = cases.iter().flat_map(check).collect();
    assert!(found.is_empty(), "{} forskjeller:\n{}", found.len(), found.join("\n"));
}

/// Et objekt eleven har skjult, står skjult når raden er rettet, og stilen er den samme, også når
/// noe bygger på det og når fila er lagret mens raden ventet (E131). Et som var vist, vises.
#[test]
fn a_repaired_row_gets_its_object_back_as_the_student_left_it() {
    for (surface, first, missing, fixed, below) in [
        (Plane, "A := (1, 2)", "A := (k, 2)", "A := (3, 4)", "Linje(A, (0, 0))"),
        (Plane, "c: x^2 + y^2 = 4", "c: x^2 + y^2 = r", "c: x^2 + y^2 = 9", "Areal(c)"),
        (Plane, "f(x) := x^2", "f(x) := a*x", "f(x) := 3x", "g(x) := f(x) + 1"),
        (
            Space,
            "K := Kule((0, 0, 0), 2)",
            "K := Kule((0, 0, 0), r)",
            "K := Kule((1, 0, 0), 3)",
            "",
        ),
        (Space, "p: x + y + z = 1", "p: x + y + a*z = 1", "p: x + y = 1", "Skjæring(p, z = 0)"),
    ] {
        for visible in [true, false] {
            let mut s = fresh(surface, &[first, below]);
            let id = s.cas_rows()[0].object.expect(first);
            let style = ObjectPatch {
                line_width: Some(6.0),
                visible: Some(visible),
                ..ObjectPatch::default()
            };
            s.update_objects(&[id], &style);
            let _ = s.cas_eval(1, missing, CasMode::Exact);
            assert!(s.objects().iter().all(|o| o.id != id), "{missing}: står i figuren");
            let mut opened = reopened(&s, surface);
            for (s, how) in [(&mut s, "økten"), (&mut opened, "åpnet")] {
                let _ = s.cas_eval(1, fixed, CasMode::Exact);
                let row = &s.cas_rows()[0];
                assert_eq!(row.shown, visible, "{fixed} i {how}");
                let object = s.objects().into_iter().find(|o| Some(o.id) == row.object);
                let object = object.unwrap_or_else(|| panic!("{fixed} i {how}: ikke noe objekt"));
                assert_eq!((object.line_width, object.visible), (6.0, visible), "{fixed} i {how}");
            }
            assert_eq!(s.cas_rows()[0].object, Some(id), "{fixed}: samme objekt");
        }
    }
}

/// Slettes en rad som venter, er objektet borte for godt, og navnet er ledig.
#[test]
fn a_deleted_row_does_not_keep_its_waiting_object() {
    let mut s = fresh(Plane, &["A := (1, 2)"]);
    let _ = s.cas_eval(1, "A := (k, 2)", CasMode::Exact);
    assert!(s.cas_delete(1));
    write(&mut s, &["(3, 4)", "Avstand((0, 0), A)"]);
    assert!(
        differences("slettet", &s, &fresh(Plane, &["(3, 4)", "Avstand((0, 0), A)"])).is_empty()
    );
    // Tømt i stedet for slettet.
    let mut s = fresh(Plane, &["A := (1, 2)"]);
    let _ = s.cas_eval(1, "A := (k, 2)", CasMode::Exact);
    let _ = s.cas_eval(1, "3", CasMode::Exact);
    write(&mut s, &["(3, 4)"]);
    assert!(differences("skrevet om", &s, &fresh(Plane, &["3", "(3, 4)"])).is_empty());
}

#[test]
fn a_figure_row_rewritten_with_an_unknown_name_is_as_in_a_new_document() {
    check_all(FIGURES);
}

#[test]
fn a_function_row_rewritten_with_an_unknown_name_is_as_in_a_new_document() {
    check_all(FUNCTIONS_AND_NAMES);
}

#[test]
fn a_space_row_rewritten_with_an_unknown_name_is_as_in_a_new_document() {
    check_all(IN_SPACE);
}

#[test]
fn a_row_rewritten_to_another_number_of_solutions_is_as_in_a_new_document() {
    check_all(SOLUTIONS);
}

/// Har eleven skjult figuren til raden, står også de nye løsningene skjult; var bare den ene
/// skjult, står den skjult (E131).
#[test]
fn a_hidden_figure_stays_hidden_when_the_row_gets_more_solutions() {
    for (surface, first, second) in [
        (Plane, "Tangent((1, 1), x^2)", "Tangent((0, -4), x^2)"),
        (Plane, "Skjæring(x^2, y = 0)", "Skjæring(x^2 - 4, y = 0)"),
        (Plane, "y = 3x", "Tangent((0, -4), x^2)"),
        (Space, "(1, 2, 3)", "Skjæring(Kule((0, 0, 0), 3), Linje((0, 0, 0), (1, 2, 2)))"),
    ] {
        let mut s = fresh(surface, &[first]);
        let id = s.cas_rows()[0].object.expect(first);
        s.update_objects(&[id], &ObjectPatch { visible: Some(false), ..ObjectPatch::default() });
        let _ = s.cas_eval(1, second, CasMode::Exact);
        let visible: Vec<bool> = s.objects().iter().map(|o| o.visible).collect();
        assert_eq!(visible, [false, false], "{first} -> {second}");
        // Øyet viser begge.
        assert!(matches!(s.cas_show(1, true), CasResult::Ok { .. }), "{second}");
        assert!(s.objects().iter().all(|o| o.visible), "{second}: øyet");
        // Skjult med øyet er objektene borte, og raden står skjult når den skrives om.
        let mut s = fresh(surface, &[first]);
        let _ = s.cas_show(1, false);
        let _ = s.cas_eval(1, second, CasMode::Exact);
        assert!(s.objects().iter().all(|o| !o.visible), "{first} -> {second}: skjult med øyet");
    }
}

#[test]
fn a_row_rewritten_to_another_kind_is_as_in_a_new_document() {
    check_all(ANOTHER_KIND);
}

/// #255: tall bare CAS-en kan regne ut, i figurene.
const NUMBERS_FROM_THE_CAS: &[Case] = &[
    case(
        Plane,
        &["A := (1, 1)", "s := Integral(x; x, 0, 2)", "c := Sirkel(A, s)", "Areal(c)", "(s, 1)"],
        &[
            (2, "s := Integral(x; x, 0, 4)"),
            (2, "s := Sum(k; k, 1, 3)"),
            (2, "s := Integral(x; x, 0, -2)"),
            (2, "s := 2"),
            (2, "s := Integral(x; x, 0, 0)"),
        ],
        &["k := (1, 2)", "Sirkel(A, s)", "Areal(Sirkel(A, s))"],
    ),
    case(
        Plane,
        &["f(x) := x^2", "c := Sirkel((0, 0), f'(2))", "Radius(c)"],
        &[(1, "f(x) := x^3"), (1, "f(x) := 3"), (1, "f(x) := 2x")],
        &["Areal(c)"],
    ),
    case(
        Plane,
        &[
            "A := (0, 0)",
            "B := (1, 0)",
            "m := Snitt(4, 6)",
            "T := RegulærMangekant(A, B, m)",
            "Omkrets(T)",
        ],
        &[(3, "m := Snitt(6, 8)"), (3, "m := Snitt(3, 3)"), (3, "m := 4")],
        &["Areal(T)"],
    ),
    case(
        Space,
        &["A := (0, 0, 0)", "b := Binomisk(3, 0.5, 1)", "K := Kule(A, b)", "Volum(K)"],
        &[(2, "b := Snitt(2, 4)"), (2, "b := Integral(x; x, 0, 2)")],
        &["Overflate(K)"],
    ),
];

/// En mangekant med flere eller færre hjørner får hjørnene en ny rad får, også bildet av den.
const CORNERS: &[Case] = &[
    case(
        Plane,
        &["A := (0, 0)", "B := (1, 0)", "RegulærMangekant(A, B, 4)", "Avstand(A, C)"],
        &[(3, "RegulærMangekant(A, B, 6)"), (3, "RegulærMangekant(A, B, 3)")],
        &["Avstand(B, C)"],
    ),
    case(
        Plane,
        &[
            "A := (0, 0)",
            "B := (1, 0)",
            "n := 6",
            "T := RegulærMangekant(A, B, n)",
            "U := Forskyv(T, [3, 0])",
        ],
        &[(3, "n := 3"), (3, "n := 5"), (3, "n := (1, 2)"), (3, "n := 4")],
        &["Areal(U)"],
    ),
];

#[test]
fn a_figure_with_a_number_from_the_cas_is_as_in_a_new_document() {
    check_all(NUMBERS_FROM_THE_CAS);
}

#[test]
fn a_polygon_with_another_number_of_corners_is_as_in_a_new_document() {
    check_all(CORNERS);
}

/// En figur skrevet om til et tall: tallet tegnes ikke, og radene under bruker verdien.
const FIGURES_TO_NUMBERS: &[Case] = &[
    case(
        Plane,
        &["k := Linjestykke((0, 0), (3, 4))", "c := Sirkel((0, 0), k)", "y = k*x"],
        &[(1, "k := 2"), (1, "k := 0"), (1, "k := Linjestykke((0, 0), (0, 2))"), (1, "k := 3")],
        &["Areal(c)", "k + 1"],
    ),
    case(
        Plane,
        &["k := Linjestykke((0, 0), (3, 4))", "q := k + 1", "y = q*x", "Skjæring($3, x = 1)"],
        &[(1, "k := 2"), (2, "q := 1")],
        &["2q"],
    ),
    case(
        Space,
        &["k := Linjestykke((0, 0, 0), (3, 4, 0))", "K := Kule((0, 0, 0), k)", "Volum(K)"],
        &[(1, "k := 2")],
        &["Overflate(K)"],
    ),
    // `$n` alene tegnes aldri, heller ikke når raden den viser til, feiler.
    case(Plane, &["y = 2x", "Sirkel((0, 0), 2)"], &[(2, "$1")], &["y = 3x"]),
    case(Space, &["Kule((0, 0, 0), 1)", "z = 1"], &[(2, "$1"), (1, "Kule((0, 0, 0), t)")], &[]),
];

#[test]
fn a_figure_rewritten_to_a_number_is_as_in_a_new_document() {
    check_all(FIGURES_TO_NUMBERS);
}

/// En skjult rad tegner ikke noe. Et punkt i den er fortsatt et punkt for radene under.
#[test]
fn a_hidden_point_still_has_coordinates() {
    for (surface, row, uses, answer) in [
        (Plane, "A := (1, 2)", "x(A)", "1"),
        (Plane, "v := [1, 2]", "y(v)", "2"),
        (Space, "A := (1, 2, 3)", "z(A)", "3"),
    ] {
        let mut s = ten_digits_on(surface);
        write(&mut s, &[row]);
        assert!(matches!(s.cas_show(1, false), CasResult::Ok { .. }));
        assert!(
            matches!(s.cas_eval(2, uses, CasMode::Exact), CasResult::Ok { .. }),
            "{row}, så {uses}"
        );
        assert_eq!(s.cas_rows()[1].output.as_ref().map(|o| o.text.as_str()), Some(answer));
    }
}

/// #275: også når raden får punktet eller vektoren fra `$n`, et navn eller regning. Skjules raden
/// etter at `x(A)` er skrevet, og byttes `$1` til et tall og tilbake, leser `x(A)` det raden er nå.
#[test]
fn a_hidden_row_with_a_point_from_a_row_has_coordinates() {
    for (surface, rows, uses, answer) in [
        (Plane, &["(1, 2)", "A := $1"][..], "x(A)", "1"),
        (Plane, &["[1, 2]", "v := $1"], "y(v)", "2"),
        (Plane, &["[1, 2]", "v := -$1/2 + [1, 1]"], "y(v)", "0"),
        (Plane, &["B := (1, 2)", "C := B"], "y(C)", "2"),
        (Plane, &["f(x) := x^2", "Skjæring(f, y = 2x)", "P := $2"], "x(P)", "0"),
        (Space, &["(1, 2, 3)", "A := $1"], "z(A)", "3"),
        (Space, &["u := [1, 0, 0]", "v := [0, 1, 0]", "w := u × v"], "z(w)", "1"),
        (Space, &["u := [0, 0, 2]", "w := Enhetsvektor(u)"], "z(w)", "1"),
        (Space, &["P := (1, 2, 3)", "v := [0, 1, 0]", "Q := P + v"], "y(Q)", "3"),
    ] {
        let below = rows.len() + 1;
        let shown = |s: &Session| {
            let row = &s.cas_rows()[below - 1];
            row.output.as_ref().map(|o| o.text.clone())
        };
        for hidden_first in [true, false] {
            let mut s = ten_digits_on(surface);
            write(&mut s, rows);
            if hidden_first {
                s.cas_show(rows.len(), false);
            }
            let result = s.cas_eval(below, uses, CasMode::Exact);
            assert!(matches!(result, CasResult::Ok { .. }), "{rows:?}, så {uses}");
            s.cas_show(rows.len(), false);
            assert_eq!(shown(&s).as_deref(), Some(answer), "{rows:?}");
            assert_eq!(shown(&reopened(&s, surface)).as_deref(), Some(answer), "{rows:?}");
        }
    }
    let mut s = ten_digits_on(Plane);
    write(&mut s, &["(1, 2)", "A := $1", "x(A)"]);
    s.cas_show(2, false);
    let answer = |s: &Session| s.cas_rows()[2].output.as_ref().map(|o| o.text.clone());
    for (text, wanted) in [("(3, 4)", Some("3")), ("5", None), ("[6, 7]", Some("6"))] {
        let _ = s.cas_eval(1, text, CasMode::Exact);
        assert_eq!(answer(&s).as_deref(), wanted, "{text}");
    }
    s.undo();
    assert_eq!(answer(&s), None);
    s.redo();
    assert_eq!(answer(&s).as_deref(), Some("6"));
    s.cas_delete(1);
    assert!(s.cas_rows().iter().all(|r| r.error.is_some()));
}

/// En rad eleven har skjult, forblir skjult når den skrives om, og figuren bak byttes med raden.
#[test]
fn a_hidden_row_rewritten_to_something_else_leaves_no_object() {
    for text in ["(1, 2)", "k := 2", "$1"] {
        let mut s = ten_digits_on(Plane);
        write(&mut s, &["x + 1", "y = 2x"]);
        assert!(matches!(s.cas_show(2, false), CasResult::Ok { .. }));
        assert!(matches!(s.cas_eval(2, text, CasMode::Exact), CasResult::Ok { .. }));
        assert_eq!(s.construction().objects().count(), 0, "{text}");
        assert!(!s.cas_rows()[1].shown, "{text}");
        s.undo();
        assert_eq!(s.construction().objects().count(), 1, "{text}");
        assert!(matches!(s.cas_show(2, true), CasResult::Ok { .. }));
    }
}

/// En rad under har en glider for `k`, og så definerer raden over `k`: verdien derfra gjelder, og
/// glideren går, som i et nytt dokument.
#[test]
fn a_slider_goes_when_a_row_above_defines_the_name() {
    let mut found = Vec::new();
    for (surface, first, below) in [
        (Plane, "y = 2x", ["c := Sirkel((0, 0), k)", "Areal(c)"]),
        (Plane, "y = 2x", ["y = k*x + 1", "f(x) := k*x"]),
        (Space, "z = 1", ["z = k*x", "Kule((0, 0, 0), k)"]),
    ] {
        for text in ["k := 2", "k := 0", "k := Avstand((0, 0), (3, 4))", "k := Snitt(2, 4)"] {
            let mut s = fresh(surface, &[first, below[0], below[1]]);
            assert!(make_sliders(&mut s, 2), "{below:?}");
            make_sliders(&mut s, 3);
            let before = seen(&s);
            let _ = s.cas_eval(1, text, CasMode::Exact);
            let new = fresh(surface, &[text, below[0], below[1]]);
            found.extend(differences(text, &s, &new));
            s.undo();
            assert_eq!(seen(&s), before, "{text}, angret");
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// En rad skrevet om til noe som hører til den andre flaten, er en feil, og figuren den tegnet, er
/// ikke lenger der.
#[test]
fn a_row_rewritten_to_the_other_surface_leaves_nothing_in_the_figure() {
    const CASES: &[Case] = &[
        case(Space, &["z = 1"], &[(1, "k := Avstand((0, 0), (3, 4))")], &["z = 2"]),
        case(
            Space,
            &["A := (1, 2, 3)", "d := Sirkel(A, 2, [0, 0, 1])"],
            &[(2, "d := Sirkel((0, 0), 2)")],
            &["d := z = 1"],
        ),
        case(
            Space,
            &["A := (1, 2, 3)", "K := Kule(A, 2)"],
            &[(1, "A := Kule((0, 0), 2)")],
            &["(0, 0, 1)"],
        ),
        case(Plane, &["y = 1"], &[(1, "k := Avstand((0, 0, 0), (3, 4, 0))")], &["y = 2"]),
        case(Plane, &["A := (1, 2)", "Sirkel(A, 2)"], &[(1, "A := (1, 2, 3)")], &["(0, 1)"]),
    ];
    check_all(CASES);
}

/// Et navn en rad over definerer, tar raden ut av figuren. Blir navnet ledig, er objektet det samme
/// med fargen, også når raden samtidig venter på et navn og når fila er lagret imens (#257).
#[test]
fn a_row_gets_its_object_back_with_the_colour_when_the_name_is_free_again() {
    let steps: [&[(usize, &str)]; 4] = [
        &[(1, "A := 5"), (1, "x + 1")],
        &[(3, "q"), (1, "A := 5"), (1, "x + 1"), (3, "")],
        &[(1, "A := 5"), (3, "q"), (1, "x + 1"), (3, "")],
        &[(1, "A := (3, 4)"), (1, "A := x^2"), (1, "x + 1")],
    ];
    for (surface, row) in [
        (Plane, "A := (k, 2)"),
        (Plane, "A = (k, 2)"),
        (Plane, "A: x^2 + y^2 = k"),
        (Plane, "A := Sirkel((0, 0), k)"),
        (Space, "A := Kule((0, 0, 0), k)"),
    ] {
        for (steps, visible) in steps.iter().flat_map(|s| [(s, true), (s, false)]) {
            let mut s = fresh(surface, &["x + 1", "k := 2", row]);
            let id = s.cas_rows()[2].object.expect(row);
            let patch = ObjectPatch {
                color: Some("#123456".into()),
                visible: Some(visible),
                ..ObjectPatch::default()
            };
            s.update_objects(&[id], &patch);
            for (i, (at, text)) in steps.iter().enumerate() {
                if i == 1 {
                    s = reopened(&s, surface);
                }
                // `q` er raden uten verdi for tallet, og tom tekst er raden slik den var.
                let missing = row.replace('k', "q");
                let text = match *text {
                    "q" => missing.as_str(),
                    "" => row,
                    text => text,
                };
                let _ = s.cas_eval(*at, text, CasMode::Exact);
                if *at == 1 && text.starts_with("A :=") {
                    assert_eq!(s.cas_rows()[2].object, None, "{row}, {text}");
                }
            }
            let object = s.objects().into_iter().find(|o| o.name.as_deref() == Some("A"));
            let object = object.map(|o| (o.color, o.visible));
            assert_eq!(object, Some(("#123456".into(), visible)), "{row} etter {steps:?}");
            assert_eq!(s.cas_rows()[2].shown, visible, "{row} etter {steps:?}");
        }
    }
    // Samme id når dokumentet ikke er åpnet på nytt, og angre går samme vei.
    let mut s = fresh(Plane, &["x + 1", "A := (1, 2)"]);
    let id = s.cas_rows()[1].object;
    let _ = s.cas_eval(1, "A := 5", CasMode::Exact);
    s.undo();
    assert_eq!(s.cas_rows()[1].object, id);
    s.redo();
    let _ = s.cas_eval(1, "3", CasMode::Exact);
    assert_eq!(s.cas_rows()[1].object, id);
}
