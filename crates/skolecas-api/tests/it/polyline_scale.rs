//! Store punktlister: en liste med 1 000 punkter (taket i en CAS-rad) og `Polylinje` av den skal kunne lages, regnes om,
//! lagres og åpnes igjen innenfor grensene i dokumentlaget.

use crate::common::eval;
use std::time::Instant;

use skolecas_api::{Host, InputResult};
use skolecas_geo::{Construction, GeoValue};

const POINTS: usize = 1_000;

fn list_text(n: usize) -> String {
    let points: Vec<String> = (0..n)
        .map(|i| {
            let x = i as f64 * 0.01;
            format!("({x:.2}, {:.4})", (x * 0.7).sin() * 3.0)
        })
        .collect();
    format!("l = {{{}}}", points.join(", "))
}

#[test]
fn a_thousand_points_make_save_and_open() {
    let dir = std::env::temp_dir().join(format!("skolecas-polyline-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("stor.skcas");

    let mut host = Host::new(None);
    let timed = |label: &str, started: Instant| eprintln!("{label}: {:?}", started.elapsed());
    let t = Instant::now();
    assert!(matches!(eval(&mut host.session, "A = (0, 0)"), InputResult::Ok { .. }));
    assert!(matches!(eval(&mut host.session, &list_text(POINTS)), InputResult::Ok { .. }));
    timed("liste med 1000 punkter", t);
    let t = Instant::now();
    let made = eval(&mut host.session, "s = Polylinje(l)");
    assert!(matches!(made, InputResult::Ok { .. }), "{made:?}");
    timed("Polylinje(l)", t);
    let t = Instant::now();
    assert!(matches!(eval(&mut host.session, "Q = PunktPå(s, 0.5)"), InputResult::Ok { .. }));
    timed("PunktPå(s, 0.5)", t);
    let t = Instant::now();
    assert!(matches!(eval(&mut host.session, "B = (3, 3)"), InputResult::Ok { .. }));
    timed("endre et punkt listen ikke avhenger av", t);

    let t = Instant::now();
    host.save_to(path.clone()).unwrap();
    timed("lagre (check_saveable + skriving)", t);
    eprintln!("filstørrelse: {} byte", std::fs::metadata(&path).unwrap().len());
    let t = Instant::now();
    let mut other = Host::new(None);
    other.open(path).unwrap();
    timed("åpne", t);
    let c = other.session.construction();
    let Some(GeoValue::Locus(lines)) = c.value(c.find("s").unwrap()) else {
        panic!("mangler polylinje")
    };
    assert_eq!(lines[0].len(), POINTS);
    let middle = lines[0][POINTS / 2];
    assert!((middle.x - 5.).abs() < 1e-9 && (middle.y - (5_f64 * 0.7).sin() * 3.).abs() < 0.0001);
    let again = eval(&mut other.session, "Verdi(s, 5)");
    assert!(matches!(again, InputResult::Ok { .. }), "{again:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_long_polyline_is_built_and_dragging_points_keeps_it_intact() {
    let mut c = Construction::new();
    let parse = |c: &mut Construction, text: &str| c.parse(text).unwrap();
    let e = parse(&mut c, "A = (0, 0)");
    let a = c.input(e).unwrap()[0];
    let e = parse(&mut c, &list_text(POINTS));
    c.input(e).unwrap();
    let t = Instant::now();
    let e = parse(&mut c, "s = Polylinje(l)");
    let s = c.input(e).unwrap()[0];
    eprintln!("Polylinje(l): {:?}", t.elapsed());
    let t = Instant::now();
    for i in 0..20 {
        c.drag_point(a, f64::from(i), 1.0).unwrap();
    }
    eprintln!("20 drag av et uavhengig punkt: {:?}", t.elapsed());
    assert!(matches!(c.value(s), Some(GeoValue::Locus(l)) if l[0].len() == POINTS));
    // Dras et punkt i listen, bygges kurven på nytt. Tidene skrives bare ut; det er ingen tidsgrense.
    let e = parse(&mut c, "B = (1, 1)");
    let b = c.input(e).unwrap()[0];
    let e = parse(&mut c, "m = Polylinje(Kombiner(l, {B}))");
    c.input(e).unwrap();
    let t = Instant::now();
    for i in 0..5 {
        c.drag_point(b, f64::from(i), 1.0).unwrap();
    }
    eprintln!("5 drag av et punkt i listen (5001 punkter): {:?}", t.elapsed());
}
