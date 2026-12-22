//! 3D.

use super::*;

const BASE3: &[&str] =
    &["A = (0, 0, 0)", "B = (3, 0, 0)", "C = (0, 3, 0)", "grunnflate := Mangekant(A, B, C)"];
const SOLID: &[&str] = &["M = (0, 0, 0)", "terning := Kube(M, 2)"];
const LOCUS_CIRCLE: &[&str] =
    &["O = (0, 0)", "c = Sirkel(O, 2)", "A = PunktPå(c, 1)", "B = (4, 0)", "M = Midtpunkt(A, B)"];

pub(super) const ENTRIES: &[Entry] = &[
    command(
        Category::Space,
        &["Kryssprodukt", "CrossProduct"],
        &[f(C, &["Vektor", "Vektor"])],
        [
            "Kryssproduktet u × v av to romvektorer.",
            "Kryssproduktet u × v av to romvektorar.",
            "The cross product u × v of two vectors in space.",
        ],
        &[ex(C, "Kryssprodukt((1, 0, 0), (0, 1, 0))")],
    ),
    function(
        Category::Space,
        &["z"],
        &[f(M, &["Punkt"])],
        [
            "z-koordinaten til et punkt eller en vektor i rommet.",
            "z-koordinaten til eit punkt eller ein vektor i rommet.",
            "The z coordinate of a point or vector in space.",
        ],
        &[measure(&["P = (1, 2, 3)"], "z(P)")],
    ),
    command(
        Category::Space,
        &["Plan", "Plane"],
        &[
            f(KF, &["Punkt", "Punkt", "Punkt"]),
            f(KF, &["Punkt", "Normal eller retning"]),
            f(KF, &["Likning"]),
        ],
        [
            "Planet gjennom tre punkter, gjennom et punkt med en gitt normalvektor, linje eller parallelt plan, eller planet en likning står for.",
            "Planet gjennom tre punkt, gjennom eit punkt med ein gitt normalvektor, linje eller parallelt plan, eller planet ei likning står for.",
            "The plane through three points, through a point with a given normal vector, line or parallel plane, or the plane an equation stands for.",
        ],
        &[with(SPACE3, "Plan(B, C, D)"), with(&[], "Plan(3x - 2y + 6z = 5)")],
    ),
    command(
        Category::Space,
        &["Kule", "Sphere"],
        &[f(KF, &["Sentrum", "Radius"]), f(KF, &["Sentrum", "Punkt"])],
        [
            "Kuleflaten med gitt sentrum og radius eller punkt.",
            "Kuleflata med gitt sentrum og radius eller punkt.",
            "The sphere with a given centre and radius or point.",
        ],
        &[with(&["M = (0, 0, 1)"], "Kule(M, 2)")],
    ),
    command(
        Category::Space,
        &["Prisme", "Prism"],
        &[f(KF, &["Grunnflate", "Høyde"]), f(KF, &["Grunnflate", "Toppunkt"])],
        [
            "Et prisme med en mangekant som grunnflate.",
            "Eit prisme med ein mangekant som grunnflate.",
            "A prism with a polygon as its base.",
        ],
        &[with(BASE3, "Prisme(grunnflate, 4)")],
    ),
    command(
        Category::Space,
        &["Pyramide", "Pyramid"],
        &[f(KF, &["Grunnflate", "Høyde"]), f(KF, &["Grunnflate", "Toppunkt"])],
        [
            "En pyramide med en mangekant som grunnflate.",
            "Ein pyramide med ein mangekant som grunnflate.",
            "A pyramid with a polygon as its base.",
        ],
        &[with(BASE3, "Pyramide(grunnflate, 4)")],
    ),
    command(
        Category::Space,
        &["Kube", "Cube"],
        &[f(KF, &["Sentrum", "Sidekant"]), f(KF, &["Punkt", "Punkt"])],
        [
            "En terning gitt ved sentrum og sidekant, eller ved en sidekant.",
            "Ein terning gitt ved sentrum og sidekant, eller ved ein sidekant.",
            "A cube given by its centre and edge length, or by one edge.",
        ],
        &[with(&["M = (0, 0, 0)"], "Kube(M, 2)")],
    ),
    command(
        Category::Space,
        &["Tetraeder", "Tetrahedron"],
        &[f(KF, &["Sentrum", "Sidekant"]), f(KF, &["Punkt", "Punkt"])],
        [
            "Et regulært tetraeder med fire trekantede sideflater.",
            "Eit regulært tetraeder med fire trekanta sideflater.",
            "A regular tetrahedron with four triangular faces.",
        ],
        &[with(&["M = (0, 0, 0)"], "Tetraeder(M, 2)")],
    ),
    command(
        Category::Space,
        &["Oktaeder", "Octahedron"],
        &[f(KF, &["Sentrum", "Sidekant"]), f(KF, &["Punkt", "Punkt"])],
        [
            "Et regulært oktaeder med åtte trekantede sideflater.",
            "Eit regulært oktaeder med åtte trekanta sideflater.",
            "A regular octahedron with eight triangular faces.",
        ],
        &[with(&["M = (0, 0, 0)"], "Oktaeder(M, 2)")],
    ),
    command(
        Category::Space,
        &["Dodekaeder", "Dodecahedron"],
        &[f(KF, &["Sentrum", "Sidekant"]), f(KF, &["Punkt", "Punkt"])],
        [
            "Et regulært dodekaeder med tolv femkantede sideflater.",
            "Eit regulært dodekaeder med tolv femkanta sideflater.",
            "A regular dodecahedron with twelve pentagonal faces.",
        ],
        &[with(&["M = (0, 0, 0)"], "Dodekaeder(M, 2)")],
    ),
    command(
        Category::Space,
        &["Ikosaeder", "Icosahedron"],
        &[f(KF, &["Sentrum", "Sidekant"]), f(KF, &["Punkt", "Punkt"])],
        [
            "Et regulært ikosaeder med tjue trekantede sideflater.",
            "Eit regulært ikosaeder med tjue trekanta sideflater.",
            "A regular icosahedron with twenty triangular faces.",
        ],
        &[with(&["M = (0, 0, 0)"], "Ikosaeder(M, 2)")],
    ),
    command(
        Category::Space,
        &["Sylinder", "Cylinder"],
        &[f(KF, &["Punkt", "Punkt", "Radius"]), f(KF, &["Sirkel", "Høyde"])],
        [
            "En sylinder mellom to punkter, eller reist opp fra en sirkel.",
            "Ein sylinder mellom to punkt, eller reist opp frå ein sirkel.",
            "A cylinder between two points, or raised from a circle.",
        ],
        &[with(&["A = (0, 0, 0)", "B = (0, 0, 3)"], "Sylinder(A, B, 1)")],
    ),
    command(
        Category::Space,
        &["Kjegle", "Cone"],
        &[f(KF, &["Punkt", "Toppunkt", "Radius"]), f(KF, &["Sirkel", "Høyde"])],
        [
            "En kjegle med grunnflate og toppunkt, eller reist opp fra en sirkel.",
            "Ei kjegle med grunnflate og toppunkt, eller reist opp frå ein sirkel.",
            "A cone with a base and an apex, or raised from a circle.",
        ],
        &[with(&["A = (0, 0, 0)", "B = (0, 0, 3)"], "Kjegle(A, B, 1)")],
    ),
    command(
        Category::Space,
        &["Flate", "Surface"],
        &[f(KF, &["x(u,v)", "y(u,v)", "z(u,v)", "u", "Fra", "Til", "v", "Fra", "Til"])],
        [
            "En parameterflate i rommet med to parametre.",
            "Ei parameterflate i rommet med to parametrar.",
            "A parametric surface in space with two parameters.",
        ],
        &[ex(KF, "Flate(u*cos(v), u*sin(v), u, u, 0, 2, v, 0, 2pi)")],
    ),
    command(
        Category::Space,
        &["Volum", "Volume"],
        &[f(M, &["Legeme"])],
        [
            "Volumet til et romlegeme eller en kule.",
            "Volumet til ein romlekam eller ei kule.",
            "The volume of a solid or sphere.",
        ],
        &[measure(SOLID, "Volum(terning)")],
    ),
    command(
        Category::Space,
        &["Overflate", "SurfaceArea"],
        &[f(M, &["Legeme"])],
        [
            "Arealet av overflaten til et romlegeme eller en kule.",
            "Arealet av overflata til ein romlekam eller ei kule.",
            "The surface area of a solid or sphere.",
        ],
        &[measure(SOLID, "Overflate(terning)")],
    ),
    command(
        Category::Geometry,
        &["GeometriskSted", "Locus"],
        &[f(KF, &["Avhengig punkt", "Punkt på objekt eller glider"])],
        [
            "Banen til et avhengig punkt mens et punkt på et objekt går langs objektet, eller en glider går mellom grensene.",
            "Bana til eit avhengig punkt medan eit punkt på eit objekt går langs objektet, eller ein glidar går mellom grensene.",
            "The path of a dependent point while a point on an object moves along it, or a slider moves between its bounds.",
        ],
        &[
            with(LOCUS_CIRCLE, "GeometriskSted(M, A)").gives("→ sted1 = GeometriskSted(M, A)"),
        ],
    )
    .hidden(&["GeometriskStad"]),
    command(
        Category::Geometry,
        &["Farge", "SetColor"],
        &[
            f(KF, &["Objekt", "\"Farge\""]),
            f(KF, &["Objekt", "Fargetone"]),
            f(KF, &["Objekt", "Rødt", "Grønt", "Blått"]),
        ],
        [
            "Farger et objekt med et fargenavn eller #rrggbb. Tall fra 0 til 1 gir en dynamisk farge som følger objektene de bygger på.",
            "Fargar eit objekt med eit fargenamn eller #rrggbb. Tal frå 0 til 1 gjev ein dynamisk farge som følgjer objekta dei byggjer på.",
            "Colours an object with a colour name or #rrggbb. Numbers from 0 to 1 give a dynamic colour that follows the objects they use.",
        ],
        &[with(AB, "Farge(A, \"rød\")"), with(&["a = 0.5", "A = (0, 0)"], "Farge(A, a, 0, 1 - a)")],
    ),
    command(
        Category::Geometry,
        &["Vis", "Show"],
        &[f(KF, &["Objekt"]), f(KF, &["Objekt", "Objekt", MORE])],
        ["Viser skjulte objekter.", "Viser skjulte objekt.", "Shows hidden objects."],
        &[with(AB, "Vis(A, B)")],
    ),
    command(
        Category::Geometry,
        &["Skjul", "Hide"],
        &[f(KF, &["Objekt"]), f(KF, &["Objekt", "Objekt", MORE])],
        [
            "Skjuler objekter uten å slette dem.",
            "Skjuler objekt utan å slette dei.",
            "Hides objects without deleting them.",
        ],
        &[with(AB, "Skjul(A)")],
    ),
    command(
        Category::Geometry,
        &["SettVerdi", "SetValue"],
        &[f(KF, &["Fritt punkt", "Punkt"]), f(KF, &["Glider", "Tall"])],
        [
            "Flytter et fritt punkt til et nytt sted, eller gir en glider en ny verdi. Et tall som bare står i CAS, blir en glider når raden vises i Grafikk.",
            "Flyttar eit fritt punkt til ein ny stad, eller gir ein glidar ein ny verdi. Eit tal som berre står i CAS, blir ein glidar når rada blir vist i Grafikk.",
            "Moves a free point to a new place, or gives a slider a new value. A number that is only in CAS becomes a slider when its row is shown in Graphics.",
        ],
        &[with(AB, "SettVerdi(A, (1, 1))")],
    ),
];
