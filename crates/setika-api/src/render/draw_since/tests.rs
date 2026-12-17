//! Differensialtest for tegnelisten som endringer: et grensesnitt som setter lista sammen av
//! svarene ([`apply`], som `ui/src/graphics/drawChanges.ts`), skal etter hvert steg ha nøyaktig den
//! fulle lista motoren tegner nå. Stegene dekker draing, nye og slettede objekter, åpning av fil,
//! nytt dokument, nytt utsnitt, svar som går tapt og en nyere tegning som tar en eldres plass.

use serde_json::{Value, json};

use super::{DrawPart, apply};
use crate::test_support::eval;
use crate::{DrawItem, GraphicsFrame, Host, Viewport};

const VIEW: Viewport =
    Viewport { xmin: -8.0, xmax: 8.0, ymin: -6.0, ymax: 6.0, width_px: 800.0, height_px: 600.0 };

/// Det grensesnittet viser: merket og lista.
#[derive(Default)]
struct Client {
    stamp: String,
    items: Vec<DrawItem>,
}

#[derive(Default, Debug)]
struct Tally {
    changes: usize,
    full: usize,
    /// Elementer sendt som endringer, mot elementene i de fulle listene på de samme stegene.
    sent: usize,
    whole: usize,
}

fn rpc(host: &mut Host, command: &str, args: Value) -> Value {
    crate::rpc::call(host, command, args).unwrap_or_else(|e| panic!("{command}: {e:?}"))
}

/// Tegnelisten slik motoren tegner den nå, uten endringer.
fn full(host: &Host, vp: &Viewport) -> Vec<DrawItem> {
    let mut list = host.session.draw_list("graphics", vp);
    crate::render::draw::slim(&mut list, vp);
    list.items
}

fn ask(host: &mut Host, known: &str, vp: &Viewport) -> GraphicsFrame {
    let args = json!({ "view": "graphics", "viewport": vp, "known": known });
    serde_json::from_value(rpc(host, "draw_list", args)).expect("GraphicsFrame")
}

/// Sett svaret sammen som grensesnittet og sjekk mot den fulle lista.
fn show(
    client: &mut Client,
    frame: GraphicsFrame,
    host: &Host,
    vp: &Viewport,
    tally: &mut Tally,
    step: &str,
) {
    let items = match (&frame.base, &frame.parts) {
        (Some(base), Some(parts)) => {
            assert_eq!(base, &client.stamp, "{step}: svaret gjelder en annen liste");
            tally.changes += 1;
            tally.sent += frame.list.items.len();
            apply(&client.items, &frame.list.items, parts)
                .unwrap_or_else(|| panic!("{step}: bitene passer ikke"))
        }
        (None, None) => {
            tally.full += 1;
            frame.list.items
        }
        _ => panic!("{step}: `base` og `parts` hører sammen"),
    };
    let now = full(host, vp);
    tally.whole += now.len();
    assert_eq!(items, now, "{step}: lista er ikke lik den fulle");
    client.items = items;
    client.stamp = frame.stamp;
}

fn fetch(host: &mut Host, client: &mut Client, vp: &Viewport, tally: &mut Tally, step: &str) {
    let frame = ask(host, &client.stamp.clone(), vp);
    show(client, frame, host, vp, tally, step);
}

fn id(host: &Host, name: &str) -> u64 {
    host.session.objects().iter().find(|o| o.name.as_deref() == Some(name)).expect(name).id
}

fn setup(host: &mut Host) {
    for i in 0..30 {
        eval(&mut host.session, &format!("A_{{{i}}} = ({}, {})", i % 6 - 3, i / 6 - 2));
    }
    for text in
        ["P = (1, 2)", "Q = (3, 1)", "s = Linjestykke(P, Q)", "c = Sirkel(P, Q)", "f(x) = x^2 - 3"]
    {
        eval(&mut host.session, text);
    }
}

fn drag(host: &mut Host, client: &mut Client, tally: &mut Tally, gesture: u64, steps: usize) {
    let p = id(host, "P");
    for i in 0..steps {
        let (x, y) = (1.0 + 0.1 * i as f64, 2.0 - 0.05 * i as f64);
        let args = json!({ "id": p, "x": x, "y": y, "unitsPerPx": 0.02, "gesture": gesture });
        rpc(host, "move_point", args);
        fetch(host, client, &VIEW, tally, &format!("dra P, steg {i}"));
    }
}

#[test]
fn the_list_put_together_from_changes_is_the_full_list() {
    let mut host = Host::new(None);
    setup(&mut host);
    let mut client = Client::default();
    let mut tally = Tally::default();
    fetch(&mut host, &mut client, &VIEW, &mut tally, "første");
    assert_eq!(tally.full, 1);

    drag(&mut host, &mut client, &mut tally, 1, 5);
    assert_eq!(tally.changes, 5, "draingen sendes som endringer: {tally:?}");
    assert!(tally.sent * 3 < tally.whole, "bare det som er endret, sendes: {tally:?}");

    // Nytt objekt, og et objekt som slettes.
    eval(&mut host.session, "R = (-2, 4)");
    fetch(&mut host, &mut client, &VIEW, &mut tally, "nytt objekt");
    let q = id(&host, "Q");
    let row =
        host.session.cas_rows().iter().find(|r| r.object == Some(q)).expect("raden til Q").row;
    rpc(&mut host, "cas_delete", json!({ "row": row }));
    fetch(&mut host, &mut client, &VIEW, &mut tally, "slett Q");
    eval(&mut host.session, "Q = (3, 1)");
    fetch(&mut host, &mut client, &VIEW, &mut tally, "Q igjen");

    // Et annet utsnitt.
    let moved = Viewport { xmin: -7.0, xmax: 9.0, ..VIEW };
    fetch(&mut host, &mut client, &moved, &mut tally, "nytt utsnitt");
    fetch(&mut host, &mut client, &VIEW, &mut tally, "tilbake");

    // Et svar som går tapt: grensesnittet spør igjen med merket det har.
    let p = id(&host, "P");
    rpc(
        &mut host,
        "move_point",
        json!({ "id": p, "x": 0.5, "y": 0.5, "unitsPerPx": 0.02, "gesture": 2 }),
    );
    let _ = ask(&mut host, &client.stamp.clone(), &VIEW);
    fetch(&mut host, &mut client, &VIEW, &mut tally, "etter tapt svar");

    // To tegninger på vei med samme merke; den nyere tar den eldres plass, og det eldre svaret
    // kommer først fram.
    let known = client.stamp.clone();
    rpc(
        &mut host,
        "move_point",
        json!({ "id": p, "x": 0.7, "y": 0.4, "unitsPerPx": 0.02, "gesture": 2 }),
    );
    let older = ask(&mut host, &known, &VIEW);
    rpc(
        &mut host,
        "move_point",
        json!({ "id": p, "x": 0.9, "y": 0.3, "unitsPerPx": 0.02, "gesture": 2 }),
    );
    let newer = ask(&mut host, &known, &VIEW);
    assert!(older.parts.is_some() && newer.parts.is_some(), "begge gjelder lista som vises");
    let _ = older;
    show(&mut client, newer, &host, &VIEW, &mut tally, "nyere tegning");

    // Lagre og åpne, og nytt dokument.
    let dir = std::env::temp_dir().join(format!("setika-draw-diff-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("mappe");
    let path = dir.join("tegning.setika");
    host.save_to(path.clone()).expect("lagring");
    host.open(path).expect("åpning");
    fetch(&mut host, &mut client, &VIEW, &mut tally, "åpnet fil");
    drag(&mut host, &mut client, &mut tally, 3, 2);
    rpc(&mut host, "new_document", json!({}));
    fetch(&mut host, &mut client, &VIEW, &mut tally, "nytt dokument");
    setup(&mut host);
    fetch(&mut host, &mut client, &VIEW, &mut tally, "nytt innhold");
    drag(&mut host, &mut client, &mut tally, 4, 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_unknown_stamp_gives_the_whole_list() {
    let mut host = Host::new(None);
    setup(&mut host);
    let frame = ask(&mut host, "ukjent", &VIEW);
    assert!(frame.base.is_none() && frame.parts.is_none());
    assert_eq!(frame.list.items, full(&host, &VIEW));
}

#[test]
fn parts_that_do_not_fit_are_refused() {
    let base = full(
        &{
            let mut host = Host::new(None);
            setup(&mut host);
            host
        },
        &VIEW,
    );
    assert!(apply(&base, &[], &[DrawPart::Keep { start: base.len(), len: 1 }]).is_none());
    assert!(apply(&base, &[], &[DrawPart::New { len: 1 }]).is_none());
}
