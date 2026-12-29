//! Svaret CAS-raden gir for en figur i rommet: målene, og objektene med navn.

use crate::common::{code, put, session_on};
use setika_api::{CasRowDto, ResultSign, Session, SurfaceKind};

fn space(rows: &[&str]) -> Session {
    let mut s = session_on(SurfaceKind::Space);
    for text in rows {
        put(&mut s, text);
    }
    s
}

/// Det siste raden svarer: feilen, eller linjene med tegnet foran.
fn told(row: &CasRowDto) -> String {
    if let Some(code) = code(row) {
        return code.to_owned();
    }
    let sign = |s: &ResultSign| match s {
        ResultSign::Approx => "≈",
        ResultSign::Equals => "=",
        _ => "→",
    };
    let lines: Vec<String> =
        row.result.iter().map(|l| format!("{} {}", sign(&l.sign), l.value.text)).collect();
    lines.join(" | ")
}

fn last(rows: &[&str]) -> String {
    let (text, above) = rows.split_last().expect("en rad");
    told(&put(&mut space(above), text))
}

fn note(rows: &[&str]) -> Option<String> {
    let (text, above) = rows.split_last().expect("en rad");
    put(&mut space(above), text).note.map(|n| n.code)
}

/// R3: en mangekant i rommet med sider som krysser, har ikke noe areal, som i planet, og et legeme
/// over den har ikke noe volum. Omkretsen er summen av sidene.
#[test]
fn crossing_sides_in_space_have_no_area_or_volume() {
    let crossing = "(0,0,0),(3,3,0),(2,0,0),(0,2,0)";
    for text in [
        format!("Areal(Mangekant({crossing}))"),
        "Areal(Mangekant((0,0,0),(2,2,0),(2,0,0),(0,2,0)))".to_owned(),
        // Kryssingen ses i planet hjørnene ligger i, ikke ovenfra.
        "Areal(Mangekant((0,0,0),(0,3,3),(0,2,0),(0,0,2)))".to_owned(),
        format!("Volum(Pyramide({crossing},(0,0,3)))"),
        format!("Volum(Prisme({crossing},(0,0,3)))"),
        format!("Overflate(Pyramide(Mangekant({crossing}),4))"),
        format!("2*Volum(Pyramide({crossing},(0,0,3)))"),
    ] {
        assert_eq!(last(&[&text]), "geo.polygonCrosses", "{text}");
    }
    for (row, measure) in [
        (format!("m := Mangekant({crossing})"), "Areal(m)"),
        (format!("m := Pyramide({crossing},(0,0,3))"), "Volum(m)"),
        (format!("m := Prisme({crossing},(0,0,3))"), "Overflate(m)"),
    ] {
        assert_eq!(note(&[&row]).as_deref(), Some("geo.polygonCrosses"), "{row}");
        assert_eq!(last(&[&row, measure]), "geo.polygonCrosses", "{row}");
    }
    let named = ["A := (0,0,0)", "B := (2,0,0)", "C := (2,2,0)", "D := (0,2,0)"];
    let with = |text| last(&[named[0], named[1], named[2], named[3], text]);
    assert_eq!(with("Areal(Mangekant(A,C,B,D))"), "geo.polygonCrosses");
    assert_eq!(with("Omkrets(Mangekant(A,C,B,D))"), "= 4 + 4*sqrt(2)");
    assert_eq!(with("Areal(Mangekant(A,B,C,D))"), "= 4");
}

/// R3: hjørner uten felles plan avgrenser ingen flate, og raden sier det.
#[test]
fn corners_without_a_common_plane_are_refused() {
    let corners = "(0,0,0),(2,0,0),(2,2,1),(0,2,0)";
    for text in [
        format!("Areal(Mangekant({corners}))"),
        format!("Omkrets(Mangekant({corners}))"),
        format!("Volum(Pyramide({corners},(0,0,3)))"),
        format!("Volum(Prisme({corners},(0,0,3)))"),
    ] {
        assert_eq!(last(&[&text]), "space.polygonPlane", "{text}");
    }
    let m = format!("m := Mangekant({corners})");
    assert_eq!(note(&[&m]).as_deref(), Some("space.polygonPlane"));
    assert_eq!(last(&[&m, "Areal(m)"]), "space.polygonPlane");
}

/// Avrundede hjørner i et felles plan har både areal og figur, og et hjørne med en ukjent gir
/// svaret med den ukjente.
#[test]
fn rounded_and_unknown_corners_still_have_an_area() {
    let rounded = "(0,0,0),(1,0,0.333),(1,1,0.667),(0,1,0.333)";
    assert_eq!(last(&[&format!("Areal(Mangekant({rounded}))")]), "≈ 1.106");
    let m = format!("m := Mangekant({rounded})");
    assert_eq!(note(&[&m]), None);
    assert_eq!(last(&[&format!("Volum(Pyramide({rounded},(0,0,4)))")]), "≈ 1.334");
    assert_eq!(last(&["Areal(Mangekant((0,0,0),(1,0,1/3),(1,1,2/3),(0,1,1/3)))"]), "= sqrt(11)/3");
    assert_eq!(last(&["Areal(Mangekant((0,0,0),(1,0,0),(1,1,k),(0,1,k)))"]), "= sqrt(4*k^2 + 4)/2");
}
