//! Geometri.

use super::*;

const LINE_P: &[&str] = &["A = (0, 0)", "B = (4, 2)", "g = Linje(A, B)", "P = (1, 3)"];
const CIRCLE: &[&str] = &["M = (0, 0)", "c = Sirkel(M, 2)"];
const FOCI: &[&str] = &["F = (-3, 0)", "G = (3, 0)", "P = (0, 4)"];
const FOCI_RIGHT: &[&str] = &["F = (-3, 0)", "G = (3, 0)", "P = (3, 2.5)"];
const FOCUS_LINE: &[&str] = &["F = (0, 1)", "A = (0, -1)", "B = (2, -1)", "d = Linje(A, B)"];
const FIVE: &[&str] = &["A = (3, 0)", "B = (-3, 0)", "C = (0, 2)", "D = (0, -2)", "P = (1.8, 1.6)"];
const ELLIPSE: &[&str] = &["F = (-3, 0)", "G = (3, 0)", "k = Ellipse(F, G, 5)"];
const HYPERBOLA: &[&str] = &["F = (-3, 0)", "G = (3, 0)", "h = Hyperbel(F, G, 2)"];

pub(super) const ENTRIES: &[Entry] = &[
    command(
        Category::Geometry,
        &["Midtpunkt", "Midpoint"],
        &[f(KF, &["Punkt", "Punkt"]), f(KF, &["Objekt"])],
        [
            "Midtpunktet mellom to punkter eller på et linjestykke, eller sentrum i en sirkel.",
            "Midtpunktet mellom to punkt eller på eit linjestykke, eller sentrum i ein sirkel.",
            "The midpoint of two points or of a segment, or the centre of a circle.",
        ],
        &[
            with(AB, "Midtpunkt(A, B)").gives("→ C = (2, 1)"),
            with(CIRCLE, "Midtpunkt(c)").gives("→ A = (0, 0)"),
            with(&[], "Midtpunkt((1, 1), (3, 5))").gives("→ A = (2, 3)"),
        ],
    ),
    command(
        Category::Geometry,
        &["Sentrum", "Center"],
        &[f(KF, &["Sirkel"]), f(KF, &["Kjeglesnitt"])],
        [
            "Sentrum i en sirkel, ellipse eller hyperbel.",
            "Sentrum i ein sirkel, ellipse eller hyperbel.",
            "The centre of a circle, ellipse or hyperbola.",
        ],
        &[
            with(CIRCLE, "Sentrum(c)").gives("→ A = (0, 0)"),
            with(ELLIPSE, "Sentrum(k)").gives("→ A = (0, 0)"),
        ],
    ),
    command(
        Category::Geometry,
        &["Linje", "Line"],
        &[f(KF, &["Punkt", "Punkt"]), f(KF, &["Punkt", "Retning"])],
        [
            "Linjen gjennom to punkter. I rommet kan retningen være en vektor eller en linje.",
            "Linja gjennom to punkt. I rommet kan retninga vere ein vektor eller ei linje.",
            "The line through two points. In space the direction may be a vector or a line.",
        ],
        &[
            with(AB, "Linje(A, B)").gives("→ l: y = x/2"),
            with(&[], "Linje((0, 2), (1, 2))").gives("→ l: y = 2"),
        ],
    ),
    command(
        Category::Geometry,
        &["Linjestykke", "Segment"],
        &[f(KF, &["Punkt", "Punkt"])],
        [
            "Linjestykket mellom to punkter.",
            "Linjestykket mellom to punkt.",
            "The segment between two points.",
        ],
        &[with(AB, "Linjestykke(A, B)").gives("→ a = 2*sqrt(5)\n≈ a = 4.472")],
    ),
    command(
        Category::Geometry,
        &["Stråle", "Ray"],
        &[f(KF, &["Startpunkt", "Punkt"])],
        [
            "Strålen fra et startpunkt gjennom et annet punkt.",
            "Strålen frå eit startpunkt gjennom eit anna punkt.",
            "The ray from a start point through another point.",
        ],
        &[with(AB, "Stråle(A, B)").gives("→ l = Stråle(A, B)")],
    ),
    command(
        Category::Geometry,
        &["Vektor", "Vector"],
        &[f(KF, &["Startpunkt", "Endepunkt"]), f(KF, &["Punkt"]), f(KF, &["x", "y", "z"])],
        [
            "Vektoren fra ett punkt til et annet. I rommet gir ett punkt eller tre tall vektoren fra origo; (1, 2, 3) alene er et punkt.",
            "Vektoren frå eitt punkt til eit anna. I rommet gir eitt punkt eller tre tal vektoren frå origo; (1, 2, 3) åleine er eit punkt.",
            "The vector from one point to another. In space one point or three numbers give the vector from the origin; (1, 2, 3) alone is a point.",
        ],
        &[
            with(AB, "Vektor(A, B)").gives("→ u = [4, 2]"),
            ex(KF, "Vektor((1, 2, 3))"),
            ex(KF, "Vektor(1, 2, 3)"),
        ],
    ),
    command(
        Category::Geometry,
        &["Punkt", "Point"],
        &[f(KF, &["Vektor"]), f(KF, &["Funksjon"])],
        [
            "Punktet en posisjonsvektor peker på, regnet fra origo: Punkt(r(3)) er O + r(3). Punkt(r) gir et punkt som kan flyttes langs kurven, med en glider for parameteren.",
            "Punktet ein posisjonsvektor peikar på, rekna frå origo: Punkt(r(3)) er O + r(3). Punkt(r) gir eit punkt som kan flyttast langs kurva, med ein glidar for parameteren.",
            "The point a position vector points to, from the origin: Point(r(3)) is O + r(3). Point(r) gives a point that moves along the curve, with a slider for the parameter.",
        ],
        &[
            ex(KF, "Punkt([1, 2])").gives("→ A = (1, 2)"),
            with(&["r(t) := [t^2, 2t]"], "Punkt(r(3))").gives("→ A = (9, 6)"),
            with(&["r(t) := [t^2, 2t]"], "Punkt(r)").gives("→ A = (a^2, 2*a)"),
        ],
    ),
    command(
        Category::Geometry,
        &["Tangentvektor", "TangentVector"],
        &[f(KF, &["Funksjon", "Tall"]), f(KF, &["Funksjon", "Punkt"])],
        [
            "Den deriverte av en punkt- eller vektorfunksjon, tegnet som en pil fra kurvepunktet. Med et punkt A fra Punkt(r) følger pilen punktet når du drar det. Vektoren selv er fri, så Lengde og Punkt regner fra origo.",
            "Den deriverte av ein punkt- eller vektorfunksjon, teikna som ei pil frå kurvepunktet. Med eit punkt A frå Punkt(r) følgjer pila punktet når du dreg det. Vektoren sjølv er fri, så Lengde og Punkt reknar frå origo.",
            "The derivative of a point or vector function, drawn as an arrow from the point on the curve. With a point A from Point(r), the arrow follows the point as you drag it. The vector itself is free, so Length and Point count from the origin.",
        ],
        &[
            with(&["r(t) := [t^2, 2t]"], "Tangentvektor(r, 2)").gives("→ u = [4, 2]"),
            with(&["r(t) := [t^2, 2t]", "A := Punkt(r)"], "Tangentvektor(r, A)").gives("→ u = [2*a, 2]"),
        ],
    ),
    command(
        Category::Geometry,
        &["Parallell", "Parallel"],
        &[f(KF, &["Linje", "Punkt"])],
        [
            "Linjen gjennom et punkt som er parallell med en gitt linje.",
            "Linja gjennom eit punkt som er parallell med ei gitt linje.",
            "The line through a point parallel to a given line.",
        ],
        &[with(LINE_P, "Parallell(g, P)").gives("→ l: y = x/2 + 5/2")],
    ),
    command(
        Category::Geometry,
        &["Vinkelrett", "Perpendicular", "Normal"],
        &[f(KF, &["Linje", "Punkt"]), f(KF, &["Punkt", "Plan"])],
        [
            "Linjen gjennom et punkt som står vinkelrett på en linje eller et plan (normalen). Normal(g, P) betyr det samme; Normal med tall er normalfordelingen.",
            "Linja gjennom eit punkt som står vinkelrett på ei linje eller eit plan (normalen). Normal(g, P) tyder det same; Normal med tal er normalfordelinga.",
            "The line through a point perpendicular to a line or a plane. Normal(g, P) means the same; Normal with numbers is the normal distribution.",
        ],
        &[with(LINE_P, "Vinkelrett(g, P)").gives("→ l: y = 5 - 2*x")],
    ),
    command(
        Category::Geometry,
        &["Midtnormal", "PerpendicularBisector"],
        &[f(KF, &["Punkt", "Punkt"]), f(KF, &["Linjestykke"])],
        [
            "Linjen som står midt på og vinkelrett på avstanden mellom to punkter.",
            "Linja som står midt på og vinkelrett på avstanden mellom to punkt.",
            "The line that cuts the distance between two points in half at a right angle.",
        ],
        &[with(AB, "Midtnormal(A, B)").gives("→ l: y = 5 - 2*x")],
    ),
    command(
        Category::Geometry,
        &["Halveringslinje", "AngleBisector"],
        &[f(KF, &["Punkt", "Hjørne", "Punkt"]), f(KF, &["Linje", "Linje"])],
        [
            "Linjen som deler en vinkel i to like store deler.",
            "Linja som deler ein vinkel i to like store delar.",
            "The line that divides an angle into two equal parts.",
        ],
        &[with(ABC, "Halveringslinje(B, A, C)").gives("≈ l: y = 0.721x")],
    ),
    command(
        Category::Geometry,
        &["Sirkel", "Circle"],
        &[
            f(KF, &["Sentrum", "Radius"]),
            f(KF, &["Sentrum", "Punkt"]),
            f(KF, &["Punkt", "Punkt", "Punkt"]),
        ],
        [
            "En sirkel gitt ved sentrum og radius, sentrum og et punkt, eller tre punkter.",
            "Ein sirkel gitt ved sentrum og radius, sentrum og eit punkt, eller tre punkt.",
            "A circle given by centre and radius, centre and a point, or three points.",
        ],
        &[
            with(&["M = (0, 0)"], "Sirkel(M, 2)").gives("→ c: x^2 + y^2 = 4"),
            with(ABC, "Sirkel(A, B, C)").gives("→ c: (x - 2)^2 + (y - 1)^2 = 5"),
            with(&[], "Sirkel((0, 0), 3)").gives("→ c: x^2 + y^2 = 9"),
        ],
    ),
    command(
        Category::Geometry,
        &["Mangekant", "Polygon"],
        &[f(KF, &["Punkt", "Punkt", "Punkt", "…"])],
        [
            "Mangekanten med hjørner i de gitte punktene.",
            "Mangekanten med hjørne i dei gitte punkta.",
            "The polygon with vertices at the given points.",
        ],
        &[with(ABC, "Mangekant(A, B, C)")],
    ),
    command(
        Category::Geometry,
        &["RegulærMangekant", "RegularPolygon"],
        &[f(KF, &["Punkt", "Punkt", "Antall hjørner"])],
        [
            "En regulær mangekant med en gitt side.",
            "Ein regulær mangekant med ei gitt side.",
            "A regular polygon with a given side.",
        ],
        &[
            with(AB, "RegulærMangekant(A, B, 6)").gives("→ C = (6 - sqrt(3), 3 + 2*sqrt(3))\n≈ C = (4.267949192, 6.464101615)\n→ D = (4 - 2*sqrt(3), 2 + 4*sqrt(3))\n≈ D = (0.5358983849, 8.92820323)\n→ E = (-2*sqrt(3), 4*sqrt(3))\n≈ E = (-3.464101615, 6.92820323)\n→ F = (-2 - sqrt(3), 2*sqrt(3) - 1)\n≈ F = (-3.732050808, 2.464101615)"),
        ],
    ),
    command(
        Category::Geometry,
        &["Hjørne", "Vertex"],
        &[f(KF, &["Mangekant", "Nummer"])],
        [
            "Hjørne nummer n i en mangekant. For endepunktene på aksene til et kjeglesnitt, se Aksepunkt.",
            "Hjørne nummer n i ein mangekant. For endepunkta på aksane til eit kjeglesnitt, sjå Aksepunkt.",
            "Vertex number n of a polygon. For the endpoints of the axes of a conic, see AxisPoint.",
        ],
        &[with(TRIANGLE, "Hjørne(poly, 2)").gives("→ D = (4, 0)")],
    ),
    command(
        Category::Geometry,
        &["Ellipse"],
        &[
            f(KF, &["Brennpunkt", "Brennpunkt", "Stor halvakse"]),
            f(KF, &["Brennpunkt", "Brennpunkt", "Punkt"]),
        ],
        [
            "Ellipsen med to brennpunkter og en stor halvakse, eller gjennom et punkt.",
            "Ellipsen med to brennpunkt og ei stor halvakse, eller gjennom eit punkt.",
            "The ellipse with two foci and a semi-major axis, or through a point.",
        ],
        &[
            with(FOCI, "Ellipse(F, G, P)").gives("→ c: x^2/25 + y^2/16 = 1"),
            with(FOCI, "Ellipse(F, G, 5)").gives("→ c: x^2/25 + y^2/16 = 1"),
        ],
    ),
    command(
        Category::Geometry,
        &["Hyperbel", "Hyperbola"],
        &[
            f(KF, &["Brennpunkt", "Brennpunkt", "Halv hovedakse"]),
            f(KF, &["Brennpunkt", "Brennpunkt", "Punkt"]),
        ],
        [
            "Hyperbelen med to brennpunkter og en halv hovedakse, eller gjennom et punkt.",
            "Hyperbelen med to brennpunkt og ei halv hovudakse, eller gjennom eit punkt.",
            "The hyperbola with two foci and a semi-transverse axis, or through a point.",
        ],
        &[
            with(FOCI_RIGHT, "Hyperbel(F, G, P)").gives("→ c: x^2/4 - y^2/5 = 1"),
            with(FOCI, "Hyperbel(F, G, 2)").gives("→ c: x^2/4 - y^2/5 = 1"),
        ],
    ),
    command(
        Category::Geometry,
        &["Parabel", "Parabola"],
        &[f(KF, &["Brennpunkt", "Styrelinje"])],
        [
            "Parabelen med gitt brennpunkt og styrelinje.",
            "Parabelen med gitt brennpunkt og styrelinje.",
            "The parabola with a given focus and directrix.",
        ],
        &[
            with(FOCUS_LINE, "Parabel(F, d)").gives("→ c: x^2 = 4y"),
            with(&[], "Parabel((1, 4), y = 2)").gives("→ c: (x - 1)^2 = 4(y - 3)"),
        ],
    ),
    command(
        Category::Geometry,
        &["Kjeglesnitt", "Conic"],
        &[f(KF, &["Punkt", "Punkt", "Punkt", "Punkt", "Punkt"])],
        [
            "Kjeglesnittet gjennom fem punkter.",
            "Kjeglesnittet gjennom fem punkt.",
            "The conic through five points.",
        ],
        &[with(FIVE, "Kjeglesnitt(A, B, C, D, P)").gives("→ c: x^2/9 + y^2/4 = 1")],
    ),
    command(
        Category::Geometry,
        &["Brennpunkt", "Focus"],
        &[f(KF, &["Kjeglesnitt"]), f(KF, &["Kjeglesnitt", "Nummer"])],
        [
            "Brennpunktene til et kjeglesnitt.",
            "Brennpunkta til eit kjeglesnitt.",
            "The foci of a conic.",
        ],
        &[with(ELLIPSE, "Brennpunkt(k)").gives("→ A = (-3, 0)\n→ B = (3, 0)")],
    ),
    command(
        Category::Geometry,
        &["Aksepunkt", "AxisPoint"],
        &[f(KF, &["Kjeglesnitt"]), f(KF, &["Kjeglesnitt", "Nummer"])],
        [
            "Endepunktene på aksene til et kjeglesnitt (ellipse: storaksen først). Toppunkt er bare maksimum for funksjoner.",
            "Endepunkta på aksane til eit kjeglesnitt (ellipse: storaksen først). Toppunkt er berre maksimum for funksjonar.",
            "The endpoints of the axes of a conic (ellipse: the major axis first). Use LocalMaximum for the maximum of a function.",
        ],
        &[
            with(ELLIPSE, "Aksepunkt(k)").gives("→ A = (-5, 0)\n→ B = (5, 0)\n→ C = (0, -4)\n→ D = (0, 4)"),
        ],
    ),
    command(
        Category::Geometry,
        &["Asymptote"],
        &[
            f(KF, &["Hyperbel"]),
            f(KF, &["Hyperbel", "Nummer"]),
            f(SYM, signature::FUNCTION),
            f(C | K, &["Funksjon", "Variabel"]),
        ],
        [
            "Asymptotene til en hyperbel, eller de loddrette, vannrette og skrå asymptotene til en funksjon som likninger. Funksjonens definisjonsmengde respekteres. Tangens og lignende periodiske funksjoner trenger avgrenset definisjonsmengde.",
            "Asymptotane til ein hyperbel, eller dei loddrette, vassrette og skrå asymptotane til ein funksjon som likningar. Definisjonsmengda til funksjonen blir respektert. Tangens og liknande periodiske funksjonar treng avgrensa definisjonsmengd.",
            "The asymptotes of a hyperbola, or the vertical, horizontal and oblique asymptotes of a function as equations. The domain of the function is respected. Tangent and similar periodic functions need a bounded domain.",
        ],
        &[
            with(HYPERBOLA, "Asymptote(h)").gives("≈ l: y = -1.118x\n≈ m: y = 1.118x"),
            with(&["f(x) = (2x + 1)/(x - 3)"], "Asymptote(f)").gives("→ {x = 3, y = 2}"),
            ex(C | K, "Asymptote((x^2 + 1)/x)").gives("→ {x = 0, y = x}"),
        ],
    )
    .terms(&["vannrett", "loddrett", "skrå", "horisontal", "vertikal", "oblique", "vertical", "horizontal"]),
    command(
        Category::Geometry,
        &["Styrelinje", "Directrix"],
        &[f(KF, &["Kjeglesnitt"]), f(KF, &["Kjeglesnitt", "Nummer"])],
        [
            "Styrelinjene til en ellipse, hyperbel eller parabel.",
            "Styrelinjene til ein ellipse, hyperbel eller parabel.",
            "The directrices of an ellipse, hyperbola or parabola.",
        ],
        &[with(ELLIPSE, "Styrelinje(k)").gives("≈ l: x = -8.333\n≈ m: x = 8.333")],
    ),
    command(
        Category::Geometry,
        &["Akse", "Axes", "Axis"],
        &[f(KF, &["Kjeglesnitt"]), f(KF, &["Kjeglesnitt", "Nummer"])],
        [
            "Symmetriaksene til et kjeglesnitt, hovedaksen først.",
            "Symmetriaksane til eit kjeglesnitt, hovudaksen først.",
            "The axes of symmetry of a conic, the major axis first.",
        ],
        &[with(ELLIPSE, "Akse(k)").gives("→ l: y = 0\n→ m: x = 0")],
    ),
    command(
        Category::Geometry,
        &["Eksentrisitet", "Eccentricity"],
        &[f(KF, &["Kjeglesnitt"])],
        [
            "Eksentrisiteten til et kjeglesnitt.",
            "Eksentrisiteten til eit kjeglesnitt.",
            "The eccentricity of a conic.",
        ],
        &[with(ELLIPSE, "Eksentrisitet(k)").gives("≈ 0.6")],
    ),
    command(
        Category::Geometry,
        &["Polarlinje", "Polar"],
        &[f(KF, &["Punkt", "Kjeglesnitt"])],
        [
            "Polarlinjen til et punkt med hensyn på et kjeglesnitt.",
            "Polarlinja til eit punkt med omsyn på eit kjeglesnitt.",
            "The polar line of a point with respect to a conic.",
        ],
        &[with(POLE, "Polarlinje(P, k)").gives("→ l: y = -2.56x + 8")],
    ),
    command(
        Category::Geometry,
        &["PunktPå", "PointOn"],
        &[f(KF, &["Objekt", "Parameter"])],
        [
            "Et punkt som ligger på en linje, sirkel eller graf og kan dras langs den.",
            "Eit punkt som ligg på ei linje, sirkel eller graf og kan dragast langs henne.",
            "A point on a line, circle or graph that can be dragged along it.",
        ],
        &[with(CIRCLE, "PunktPå(c, 0.5)").gives("≈ A = (1.755165124, 0.9588510772)")],
    ),
    command(
        Category::Geometry,
        &["LinjestykkeMedLengde", "SegmentWithLength"],
        &[f(KF, &["Punkt", "Lengde"])],
        [
            "Et vannrett linjestykke mot høyre fra punktet.",
            "Eit vassrett linjestykke mot høgre frå punktet.",
            "A horizontal segment extending right from the point.",
        ],
        &[with(AB, "LinjestykkeMedLengde(A, 3)").gives("→ a = 3")],
    ),
    command(
        Category::Geometry,
        &["PunktIAvstand", "PointAtDistance"],
        &[f(KF, &["Punkt", "Avstand", "Retning"])],
        [
            "Et punkt i en gitt avstand og retning fra et annet punkt.",
            "Eit punkt i ein gitt avstand og retning frå eit anna punkt.",
            "A point at a given distance and direction from another point.",
        ],
        &[with(AB, "PunktIAvstand(A, 3, π/2)").gives("→ C = (0, 3)")],
    ),
    command(
        Category::Geometry,
        &["Skjæring", "Intersect"],
        &[f(KF, &["Objekt", "Objekt"]), f(KF, &["Objekt", "Objekt", "Nummer"])],
        [
            "Skjæringspunktene eller skjæringslinjen mellom to objekter, i planet eller rommet. Argumentene kan skrives rett inn, som likninger eller andre kommandoer.",
            "Skjeringspunkta eller skjeringslinja mellom to objekt, i planet eller rommet. Argumenta kan skrivast rett inn, som likningar eller andre kommandoar.",
            "The intersection points or line of two objects, in the plane or in space. The arguments may be written in place, as equations or other commands.",
        ],
        &[
            with(TWO_GRAPHS, "Skjæring(f, g)").gives("→ A = (-2, 0)\n→ B = (3, 5)"),
            with(&["k: x^2/16 + y^2/4 = 1"], "Skjæring(k, Linje((0, 1), (2, 2)))").gives("→ A = (-1 - sqrt(7), 1/2 - sqrt(7)/2)\n≈ A = (-3.645751311, -0.8228756555)\n→ B = (sqrt(7) - 1, 1/2 + sqrt(7)/2)\n≈ B = (1.645751311, 1.822875656)"),
            with(SPACE3, "Skjæring(Plan(B, C, D), Linje(A, (1, 1, 1)))"),
        ],
    )
    .hidden(&["Skjering"]),
    command(
        Category::Geometry,
        &["Speil", "Reflect"],
        &[f(KF, &["Objekt", "Speil"])],
        [
            "Speiler et objekt om en linje eller et punkt.",
            "Speglar eit objekt om ei linje eller eit punkt.",
            "Reflects an object in a line or a point.",
        ],
        &[with(LINE_P, "Speil(P, g)").gives("→ P' = (3, -1)")],
    ),
    command(
        Category::Geometry,
        &["Roter", "Rotate"],
        &[f(KF, &["Objekt", "Sentrum", "Vinkel"])],
        [
            "Dreier et objekt en vinkel om et punkt.",
            "Dreier eit objekt ein vinkel om eit punkt.",
            "Rotates an object by an angle about a point.",
        ],
        &[with(AB, "Roter(B, A, 90°)").gives("→ B' = (-2, 4)")],
    ),
    command(
        Category::Geometry,
        &["Forskyv", "Translate"],
        &[f(KF, &["Objekt", "Vektor"])],
        [
            "Parallellforskyver et objekt med en vektor.",
            "Parallellforskyver eit objekt med ein vektor.",
            "Translates an object by a vector.",
        ],
        &[
            with(&["A = (0, 0)", "B = (2, 1)", "u = Vektor(A, B)", "P = (1, 3)"], "Forskyv(P, u)").gives("→ P' = (3, 4)"),
        ],
    ),
    command(
        Category::Geometry,
        &["Skaler", "Dilate"],
        &[f(KF, &["Objekt", "Sentrum", "Faktor"])],
        [
            "Forstørrer eller forminsker et objekt ut fra et punkt.",
            "Forstørrar eller forminskar eit objekt ut frå eit punkt.",
            "Enlarges or shrinks an object from a point.",
        ],
        &[with(AB, "Skaler(B, A, 2)").gives("→ B' = (8, 4)")],
    ),
    command(
        Category::Geometry,
        &["Avstand", "Distance"],
        &[f(M, &["Objekt", "Objekt"])],
        [
            "Avstanden mellom to punkter, eller fra et punkt til en linje eller et plan.",
            "Avstanden mellom to punkt, eller frå eit punkt til ei linje eller eit plan.",
            "The distance between two points, or from a point to a line or plane.",
        ],
        &[measure(AB, "Avstand(A, B)").gives("= 2*sqrt(5)")],
    ),
    command(
        Category::Geometry,
        &["Vinkel", "Angle"],
        &[f(M, &["Punkt", "Hjørne", "Punkt"]), f(KF, &["Vektor", "Vektor"])],
        [
            "Vinkelen i hjørnet, det midterste punktet, fra 0° til 180°, eller vinkelen mellom to vektorer.",
            "Vinkelen i hjørnet, det midtarste punktet, frå 0° til 180°, eller vinkelen mellom to vektorar.",
            "The angle at the corner, the middle point, from 0° to 180°, or the angle between two vectors.",
        ],
        &[
            measure(ABC, "Vinkel(B, A, C)").gives("≈ α = 71.565°"),
            with(&["u = Vektor((1, 0))", "v = Vektor((1, 1))"], "Vinkel(u, v)").gives("→ α = 45°"),
        ],
    ),
    command(
        Category::Geometry,
        &["Areal", "Area"],
        &[f(M, &["Figur"])],
        [
            "Arealet til en mangekant eller sirkel.",
            "Arealet til ein mangekant eller sirkel.",
            "The area of a polygon or circle.",
        ],
        &[measure(TRIANGLE, "Areal(poly)").gives("= 6")],
    ),
    command(
        Category::Geometry,
        &["Omkrets", "Perimeter"],
        &[f(M, &["Figur"])],
        [
            "Omkretsen til en mangekant eller sirkel.",
            "Omkrinsen til ein mangekant eller sirkel.",
            "The perimeter of a polygon or circle.",
        ],
        &[measure(TRIANGLE, "Omkrets(poly)").gives("= 4 + sqrt(10) + 3*sqrt(2)")],
    ),
    command(
        Category::Geometry,
        &["Lengde", "Length"],
        &[f(M, &["Linjestykke"])],
        [
            "Lengden av et linjestykke eller en vektor. Antall ledd i en liste heter Antall.",
            "Lengda av eit linjestykke eller ein vektor. Talet på ledd i ei liste heiter Antall.",
            "The length of a segment or vector. The number of items in a list is Count.",
        ],
        &[
            measure(&["A = (0, 0)", "B = (3, 4)", "s = Linjestykke(A, B)"], "Lengde(s)").gives("= 5"),
        ],
    ),
    command(
        Category::Geometry,
        &["Radius"],
        &[f(M, &["Sirkel"])],
        ["Radien i en sirkel.", "Radien i ein sirkel.", "The radius of a circle."],
        &[measure(CIRCLE, "Radius(c)").gives("= 2")],
    ),
    command(
        Category::Geometry,
        &["Stigning", "Slope"],
        &[f(M, &["Linje"])],
        ["Stigningstallet til en linje.", "Stigningstalet til ei linje.", "The slope of a line."],
        &[measure(LINE_P, "Stigning(g)").gives("= 1/2")],
    )
    .hidden(&["Stiging"]),
    function(
        Category::Geometry,
        &["x"],
        &[f(M, &["Punkt"])],
        [
            "x-koordinaten til et punkt eller en vektor.",
            "x-koordinaten til eit punkt eller ein vektor.",
            "The x coordinate of a point or vector.",
        ],
        &[measure(AB, "x(B)").gives("= 4")],
    ),
    function(
        Category::Geometry,
        &["y"],
        &[f(M, &["Punkt"])],
        [
            "y-koordinaten til et punkt eller en vektor.",
            "y-koordinaten til eit punkt eller ein vektor.",
            "The y coordinate of a point or vector.",
        ],
        &[measure(AB, "y(B)").gives("= 2")],
    ),
    command(
        Category::Algebra,
        &["Polynomdivisjon", "PolynomialDivision"],
        &[f(C, &["Polynom", "Polynom"])],
        [
            "Gir en liste med kvotient og rest.",
            "Gir ei liste med kvotient og rest.",
            "Returns the quotient and remainder as a list.",
        ],
        &[ex(C, "Polynomdivisjon(x^3 + 1, x + 1)").gives("= {x^2 - x + 1, 0}")],
    ),
    command(
        Category::Algebra,
        &["Re"],
        &[f(C, signature::EXPRESSION)],
        ["Realdelen av tallet.", "Realdelen av talet.", "The real part of a number."],
        &[ex(C, "Re(3 + 2i)").gives("= 3")],
    ),
    command(
        Category::Algebra,
        &["Im"],
        &[f(C, signature::EXPRESSION)],
        ["Imaginærdelen av tallet.", "Imaginærdelen av talet.", "The imaginary part of a number."],
        &[ex(C, "Im(3 + 2i)").gives("= 2")],
    ),
    command(
        Category::Algebra,
        &["Konjugert", "Conjugate"],
        &[f(C, signature::EXPRESSION)],
        [
            "Det komplekskonjugerte tallet.",
            "Det komplekskonjugerte talet.",
            "The complex conjugate.",
        ],
        &[ex(C, "Konjugert(3 + 2i)").gives("= 3 - 2*i")],
    ),
    command(
        Category::Algebra,
        &["Arg"],
        &[f(C, signature::EXPRESSION)],
        [
            "Vinkelen fra positiv realakse.",
            "Vinkelen frå positiv realakse.",
            "Angle from the positive real axis.",
        ],
        &[ex(C, "Arg(1 + i)").gives("= π/4")],
    ),
];
