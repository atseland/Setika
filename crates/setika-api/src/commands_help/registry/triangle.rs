//! Trekanten, buer og passer.

use super::*;

pub(super) const ENTRIES: &[Entry] = &[
    command(
        Category::Geometry,
        &["Tyngdepunkt", "Centroid"],
        &[f(KF, &["Punkt", "Punkt", "Punkt"]), f(KF, &["Mangekant"])],
        [
            "Tyngdepunktet i en trekant eller mangekant.",
            "Tyngdepunktet i ein trekant eller mangekant.",
            "The centroid of a triangle or polygon.",
        ],
        &[
            with(ABC, "Tyngdepunkt(A, B, C)").gives("→ D = (5/3, 1)"),
            with(TRIANGLE, "Tyngdepunkt(poly)").gives("→ D = (5/3, 1)"),
        ],
    ),
    command(
        Category::Geometry,
        &["Medianlinje", "TriangleMedian"],
        &[f(KF, &["Hjørne", "Punkt", "Punkt"])],
        [
            "Medianen i en trekant: linjestykket fra det første hjørnet til midten av motstående side.",
            "Medianen i ein trekant: linjestykket frå det første hjørnet til midten av motståande side.",
            "The median of a triangle: the segment from the first corner to the middle of the opposite side.",
        ],
        &[with(ABC, "Medianlinje(A, B, C)").gives("→ a = sqrt(34)/2\n→ a ≈ 2.915")],
    ),
    command(
        Category::Geometry,
        &["Omsenter", "Circumcenter"],
        &[f(KF, &["Punkt", "Punkt", "Punkt"])],
        [
            "Sentrum i den omskrevne sirkelen til trekanten.",
            "Sentrum i den omskrivne sirkelen til trekanten.",
            "The centre of the circumscribed circle of the triangle.",
        ],
        &[with(ABC, "Omsenter(A, B, C)").gives("→ D = (2, 1)")],
    ),
    command(
        Category::Geometry,
        &["Innsenter", "Incenter"],
        &[f(KF, &["Punkt", "Punkt", "Punkt"])],
        [
            "Sentrum i den innskrevne sirkelen til trekanten.",
            "Sentrum i den innskrivne sirkelen til trekanten.",
            "The centre of the inscribed circle of the triangle.",
        ],
        &[with(ABC, "Innsenter(A, B, C)")
            .gives("→ D = (2 - 3*sqrt(2)/2 + sqrt(10)/2, 1 - sqrt(5) + sqrt(2)/2 + sqrt(10)/2)")],
    ),
    command(
        Category::Geometry,
        &["InnskrevetSirkel", "Incircle"],
        &[f(KF, &["Punkt", "Punkt", "Punkt"])],
        [
            "Den innskrevne sirkelen i trekanten.",
            "Den innskrivne sirkelen i trekanten.",
            "The inscribed circle of the triangle.",
        ],
        &[with(ABC, "InnskrevetSirkel(A, B, C)")
            .gives("≈ c: (x - 1.459818487)^2 + (y - 1.052177634)^2 = 1.107077773")],
    )
    .hidden(&["InnskrivenSirkel"]),
    command(
        Category::Geometry,
        &["OmskrevetSirkel", "Circumcircle"],
        &[f(KF, &["Punkt", "Punkt", "Punkt"])],
        [
            "Den omskrevne sirkelen gjennom hjørnene i trekanten.",
            "Den omskrivne sirkelen gjennom hjørna i trekanten.",
            "The circle through the corners of the triangle.",
        ],
        &[with(ABC, "OmskrevetSirkel(A, B, C)").gives("→ c: (x - 2)^2 + (y - 1)^2 = 5")],
    )
    .hidden(&["OmskrivenSirkel"]),
    command(
        Category::Geometry,
        &["Sirkelbue", "CircularArc"],
        &[f(KF, &["Sentrum", "Startpunkt", "Retning"])],
        [
            "Buen med sentrum i det første punktet, fra det andre mot klokka til retningen mot det tredje.",
            "Bogen med sentrum i det første punktet, frå det andre mot klokka til retninga mot det tredje.",
            "The arc centred at the first point, from the second counterclockwise to the direction of the third.",
        ],
        &[with(ABC, "Sirkelbue(A, B, C)").gives("→ c ≈ 4.996")],
    ),
    command(
        Category::Geometry,
        &["Sektor", "CircularSector"],
        &[f(KF, &["Sentrum", "Startpunkt", "Retning"])],
        [
            "Sirkelsektoren med sentrum i det første punktet, fra det andre mot klokka til retningen mot det tredje.",
            "Sirkelsektoren med sentrum i det første punktet, frå det andre mot klokka til retninga mot det tredje.",
            "The circular sector centred at the first point, from the second counterclockwise to the direction of the third.",
        ],
        &[with(ABC, "Sektor(A, B, C)").gives("→ sektor1 ≈ 9.992")],
    ),
    command(
        Category::Geometry,
        &["BueGjennom", "CircumcircularArc"],
        &[f(KF, &["Punkt", "Punkt", "Punkt"])],
        [
            "Sirkelbuen fra det første punktet gjennom det andre til det tredje.",
            "Sirkelbogen frå det første punktet gjennom det andre til det tredje.",
            "The circular arc from the first point through the second to the third.",
        ],
        &[with(ABC, "BueGjennom(A, B, C)").gives("→ c = 3*sqrt(5)*π/2\n→ c ≈ 10.537")],
    ),
    command(
        Category::Geometry,
        &["SektorGjennom", "CircumcircularSector"],
        &[f(KF, &["Punkt", "Punkt", "Punkt"])],
        [
            "Sektoren med buen fra det første punktet gjennom det andre til det tredje.",
            "Sektoren med bogen frå det første punktet gjennom det andre til det tredje.",
            "The sector whose arc runs from the first point through the second to the third.",
        ],
        &[with(ABC, "SektorGjennom(A, B, C)").gives("→ sektor1 = 15*π/4\n→ sektor1 ≈ 11.781")],
    ),
    command(
        Category::Geometry,
        &["Halvsirkel", "Semicircle"],
        &[f(KF, &["Punkt", "Punkt"])],
        [
            "Halvsirkelen over linjestykket mellom to punkter.",
            "Halvsirkelen over linjestykket mellom to punkt.",
            "The semicircle on the segment between two points.",
        ],
        &[with(AB, "Halvsirkel(A, B)").gives("→ c = sqrt(5)*π\n→ c ≈ 7.025")],
    ),
    command(
        Category::Geometry,
        &["Passer", "Compass"],
        &[f(KF, &["Linjestykke", "Sentrum"]), f(KF, &["Punkt", "Punkt", "Sentrum"])],
        [
            "Sirkelen om et sentrum med lengden til et linjestykke, eller avstanden mellom to punkter, som radius.",
            "Sirkelen om eit sentrum med lengda til eit linjestykke, eller avstanden mellom to punkt, som radius.",
            "The circle about a centre whose radius is the length of a segment, or the distance between two points.",
        ],
        &[
            with(ABC, "Passer(A, B, C)").gives("→ c: (x - 1)^2 + (y - 3)^2 = 16"),
            with(
                &["A = (0, 0)", "B = (3, 0)", "s = Linjestykke(A, B)", "M = (1, 2)"],
                "Passer(s, M)",
            )
            .gives("→ c: (x - 1)^2 + (y - 2)^2 = 9"),
        ],
    ),
];
