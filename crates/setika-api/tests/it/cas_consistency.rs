use setika_api::{CasMode, CasResult, CasRowDto, Session};
fn put(s: &mut Session, n: usize, text: &str) -> CasRowDto {
    match s.cas_eval(n, text, CasMode::Exact) {
        CasResult::Ok { row } => *row,
        other => panic!("{text}: {other:?}"),
    }
}
fn fill(s: &mut Session, lines: &[&str]) {
    for (i, line) in lines.iter().enumerate() {
        put(s, i + 1, line);
    }
}
fn answer(s: &Session, n: usize) -> String {
    s.cas_rows()[n - 1]
        .output
        .as_ref()
        .unwrap_or_else(|| panic!("{:?}", s.cas_rows()[n - 1]))
        .text
        .clone()
}

#[test]
fn repaired_function_appears_but_deliberately_hidden_one_stays_hidden() {
    let mut s = crate::common::ten_digits();
    assert!(!put(&mut s, 1, "f(x) := a*x").shown);
    assert!(put(&mut s, 1, "f(x) := 2*x").shown);
    s.cas_show(1, false);
    assert!(!put(&mut s, 1, "f(x) := 3*x").shown);
}
/// E131: et objekt eleven har skjult, står skjult når raden har feilet og er rettet; et objekt
/// motoren skjulte mens raden feilet, vises igjen, også etter lagring og åpning.
#[test]
fn a_row_that_failed_and_was_repaired_keeps_the_students_hidden_object_hidden() {
    let shown_f = |s: &Session| {
        s.objects().into_iter().find(|o| o.name.as_deref() == Some("f")).map(|o| o.visible)
    };
    // `g` bygger på `f`, så `f` står skjult (og raden beholder den) når eleven skjuler raden.
    let mut s = crate::common::ten_digits();
    fill(&mut s, &["f(x) := 2*x", "g(x) := f(x) + 1"]);
    s.cas_show(1, false);
    assert_eq!(shown_f(&s), Some(false));
    put(&mut s, 1, "f(x) := a*x");
    assert!(!put(&mut s, 1, "f(x) := 3*x").shown, "eleven skjulte f");
    assert_eq!(shown_f(&s), Some(false));

    // Skjult i Egenskaper mens raden eier objektet, så en rad som feiler (R2) og rettes.
    let shown_n = |s: &Session| {
        s.objects().into_iter().find(|o| o.name.as_deref() == Some("N")).map(|o| o.visible)
    };
    let mut s = crate::common::ten_digits();
    fill(&mut s, &["f(x) := x - 2", "N := Nullpunkt(f)"]);
    let n = s.objects().into_iter().find(|o| o.name.as_deref() == Some("N")).unwrap().id;
    let hide = setika_api::ObjectPatch { visible: Some(false), ..Default::default() };
    s.update_objects(&[n], &hide);
    assert_eq!(shown_n(&s), Some(false));
    let _ = s.cas_eval(2, "N := Nullpunkt(g)", CasMode::Exact);
    put(&mut s, 2, "N := Nullpunkt(f)");
    assert_eq!(shown_n(&s), Some(false), "eleven skjulte N");

    // Skjult av motoren: vises igjen når raden er rettet, også i en fil lagret mens raden feilet.
    let mut s = crate::common::ten_digits();
    fill(&mut s, &["f(x) := 2*x", "g(x) := f(x) + 1"]);
    put(&mut s, 1, "f(x) := a*x");
    assert_eq!(shown_f(&s), Some(false));
    let document = s.to_document().expect("lagres");
    let mut s = crate::common::ten_digits();
    s.load_document(&document).expect("lastes");
    assert_eq!(shown_f(&s), Some(false));
    assert!(put(&mut s, 1, "f(x) := 3*x").shown);
    assert_eq!(shown_f(&s), Some(true));
}

#[test]
fn an_inherited_slider_value_follows_the_slider() {
    let mut s = crate::common::ten_digits();
    // En glider eleven lager selv er felles for alle rader (G1). Definisjonene som bygger på den,
    // viser glidertallet og følger glideren (D15, eierens valg 2026-12-23).
    put(&mut s, 1, "a := 1");
    s.cas_show(1, true);
    put(&mut s, 2, "f(x) := a*x");
    put(&mut s, 3, "g(x) := f(x)+1");
    put(&mut s, 4, "h(x) := g(x)+1");
    put(&mut s, 5, "h(2)");
    assert_eq!(answer(&s, 5), "4");
    let a = s.objects().into_iter().find(|o| o.name.as_deref() == Some("a")).unwrap().id;
    assert!(s.set_slider(a, 3., None));
    assert_eq!(
        [answer(&s, 2), answer(&s, 3), answer(&s, 4)],
        ["f(x) = 3*x", "g(x) = 3*x + 1", "h(x) = 3*x + 2"]
    );
    assert_eq!(answer(&s, 5), "8");
}
#[test]
fn point_alias_is_a_definition_and_double_equals_never_defines() {
    let mut s = crate::common::ten_digits();
    fill(&mut s, &["A := (1,2)", "B = A", "((a == 3))", "a := 4", "(a == 3)"]);
    let r = s.cas_rows();
    assert_eq!(r[1].interpretation.as_ref().unwrap().reading, setika_api::CasReading::Definition);
    assert!(r[2].defines.is_none() && r[2].interpretation.is_none(), "{:?}", r[2]);
    assert_eq!(answer(&s, 5), "false");
}
#[test]
fn measurement_uses_the_parameter_in_the_figure() {
    let mut s = crate::common::ten_digits();
    for t in ["t = 1", "A = (t,0)", "B = (0,0)"] {
        crate::common::make(&mut s, t);
    }
    let n = s.cas_rows().len();
    put(&mut s, n + 1, "Avstand(A,B)");
    put(&mut s, n + 2, "t+1");
    assert_eq!(answer(&s, n + 1), "1");
    assert_eq!(answer(&s, n + 2), "2");
    let t = s.objects().into_iter().find(|o| o.name.as_deref() == Some("t")).unwrap().id;
    assert!(s.set_slider(t, 3.0, None));
    assert_eq!(answer(&s, n + 1), "3");
    assert_eq!(answer(&s, n + 2), "4");
}
#[test]
fn earlier_row_cannot_use_a_later_graph() {
    let mut s = crate::common::ten_digits();
    // Over definisjonen er `f` ingen funksjon, så `f(2)` krever `*` (G4).
    fill(&mut s, &["1", "f(x) := x^2", "f(2)"]);
    let refused = s.cas_eval(1, "f(2)", CasMode::Exact);
    assert!(
        matches!(refused, CasResult::Error { ref error, .. } if error.code == "parse.notAFunction")
    );
    assert_eq!(answer(&s, 3), "4");
    put(&mut s, 2, "f(x) := x^3");
    assert_eq!(answer(&s, 3), "8");
}
#[test]
fn hiding_and_restoring_a_dependency_keeps_its_identity() {
    let mut s = crate::common::ten_digits();
    fill(&mut s, &["f(x) := x^2", "g(x) := f(x)+1", "g(2)"]);
    let id = s.cas_rows()[0].owns.clone();
    for show in [false, true] {
        assert!(matches!(s.cas_show(1, show), CasResult::Ok { .. }));
        assert_eq!(s.cas_rows()[0].shown, show);
        assert_eq!(s.cas_rows()[0].owns, id);
        assert_eq!(answer(&s, 3), "5");
    }
}
#[test]
fn both_circle_references_use_the_equation() {
    let mut s = crate::common::ten_digits();
    fill(&mut s, &["A := (0,0)", "B := (2,0)", "c := Sirkel(A,B)", "#3", "Løs($3; y)"]);
    assert!(s.cas_rows()[3].input.contains("y^2 = 4"), "{}", s.cas_rows()[3].input);
    assert!(answer(&s, 5).contains('4'), "{}", answer(&s, 5));
    put(&mut s, 2, "B := (3,0)");
    assert!(answer(&s, 5).contains('9'), "{}", answer(&s, 5));
    assert!(s.cas_rows()[3].input.contains("y^2 = 4"));
}
#[test]
fn removing_either_intersection_keeps_both_other_points() {
    for deleted in [3, 4] {
        let mut s = crate::common::ten_digits();
        fill(&mut s, &["c: x^2+y^2=4", "l: y=x", "Skjæring(c,l)", "Skjæring(c,l)"]);
        let keep = s.cas_rows()[6 - deleted].clone();
        assert_eq!(keep.owns.len(), 2);
        assert!(s.cas_delete(deleted));
        assert_eq!(s.cas_rows()[2].owns, keep.owns);
        assert_eq!(s.cas_rows()[2].result, keep.result);
    }
}
#[test]
fn measured_center_does_not_give_exact_intersections() {
    let mut s = crate::common::ten_digits();
    fill(&mut s, &["M := (1,0)", "A := (x(M),1)", "c := Sirkel(A,2)", "l: y=x", "Skjæring(c,l)"]);
    let rows = s.cas_rows();
    let lines = &rows[4].result;
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines.iter().all(setika_api::ResultLine::shown_approximate), "{lines:?}");
}
#[test]
fn saved_and_exported_point_tracks_the_view() {
    for command in ["Skjæring(f,l)", "P := Skjæring(f,l,1)"] {
        let mut s = crate::common::ten_digits();
        fill(&mut s, &["f(x) := sin(x)", "l: y=0", command]);
        for xmin in [-4., 20.] {
            s.set_view_state(setika_api::ViewUpdate {
                generation: s.view_state().generation,
                graphics: Some(setika_doc::ViewportBounds {
                    xmin,
                    xmax: xmin + 8.,
                    ymin: -3.,
                    ymax: 3.,
                }),
                ..Default::default()
            });
            let now = answer(&s, 3);
            assert!(
                now.contains(if xmin < 0. { "-3.14159" } else { "21.9911" }),
                "{command}: {now}"
            );
            assert_eq!(s.to_task().unwrap().plane.cas_rows[2].output.as_ref().unwrap().text, now);
            assert!(s.export_markdown().unwrap().contains(&now));
        }
    }
}

#[test]
fn numeric_display_carries_an_exact_value() {
    let mut s = crate::common::ten_digits();
    assert!(matches!(s.cas_eval(1, "sqrt(2)", CasMode::Numeric), CasResult::Ok { .. }));
    let squared = put(&mut s, 2, "$1^2");
    assert_eq!(answer(&s, 2), "2");
    assert_eq!(squared.result[0].sign, setika_api::ResultSign::Equals);
}

#[test]
fn numeric_search_marks_references_and_definitions() {
    let mut s = crate::common::ten_digits();
    let root = put(&mut s, 1, "Løs(cos(x)=x; x)");
    assert_eq!(root.note.unwrap().code, "cas.searchedSolutions");
    assert!(root.result[0].shown_approximate(), "{:?}", root.result);
    let copy = put(&mut s, 2, "$1");
    assert!(copy.result[0].shown_approximate(), "{:?}", copy.result);
    put(&mut s, 3, "L := Løs(cos(x)=x; x)");
    let named = put(&mut s, 4, "L");
    assert!(named.result[0].shown_approximate(), "{:?}", named.result);
}

#[test]
fn factor_domains_and_joined_primitives() {
    for (q, want) in [
        ("Faktoriser(x^2-3)", "(x - sqrt(3))*(x + sqrt(3))"),
        ("Faktoriser(x^2+1)", "x^2 + 1"),
        ("Faktoriser(x^4-4)", "(x - sqrt(2))*(x + sqrt(2))*(x^2 + 2)"),
        ("CFaktoriser(x^2+1)", "(x - i)*(x + i)"),
    ] {
        let mut s = crate::common::ten_digits();
        put(&mut s, 1, q);
        assert_eq!(answer(&s, 1), want);
    }
    let mut s = crate::common::ten_digits();
    fill(&mut s, &["f(x) := x, x < 1; 2*x-1, x >= 1", "Integral(f)"]);
    assert!(answer(&s, 2).contains("x^2/2 + C, x < 1; x^2 - x + 1/2 + C"));
    let mut s = crate::common::ten_digits();
    fill(&mut s, &["f(x) := x, x < 0; x+1, x > 1", "Integral(f)"]);
    assert!(answer(&s, 2).contains("C1") && answer(&s, 2).contains("C2"));
    let mut s = crate::common::ten_digits();
    put(&mut s, 1, "f(x) := x, x < 0; x+1, x >= 0");
    assert_eq!(put(&mut s, 2, "Integral(f)").error.unwrap().code, "fn.piecewiseIndefinite");
}

#[test]
fn angles_and_branch_values_in_cas() {
    let mut s = crate::common::ten_digits();
    fill(
        &mut s,
        &["a := 1", "atan2(a,a)", "Vinkel((a,0),(0,a))", "c := If(0.1+0.2>0.3,1,2)", "(c,0)"],
    );
    assert_eq!(answer(&s, 2), "π/4");
    assert_eq!(answer(&s, 3), "π/2");
    assert!(answer(&s, 5).contains("(2, 0)"));
    s.set_surface(setika_api::SurfaceKind::Space);
    put(&mut s, 1, "Vinkel((1,0,0),(0,1,0))");
    assert_eq!(answer(&s, 1), "π/2");
}

#[test]
fn primitive_is_differentiable_across_a_smooth_join() {
    let mut s = crate::common::ten_digits();
    fill(&mut s, &["f(x) := x, x < 1; 2*x-1, x >= 1", "F(x) := Integral(f)", "F(2)", "F'(1)"]);
    assert_eq!(answer(&s, 3), "C + 5/2");
    assert_eq!(answer(&s, 4), "1");
}

#[test]
fn integral_constant_avoids_existing_names() {
    let mut s = crate::common::ten_digits();
    fill(&mut s, &["C := 42", "f(x) := x, x < 1; 2*x-1, x >= 1", "F(x) := Integral(f)", "F(2)"]);
    assert_eq!(answer(&s, 4), "C1 + 5/2");
}

/// Det eleven ser av radene: inndata, svar eller feilkode, og om raden er vist med objektet sitt
/// (navn og verdi).
fn seen(s: &Session) -> Vec<(String, String, Option<String>)> {
    s.cas_rows()
        .into_iter()
        .map(|r| {
            let out = match (&r.output, &r.error) {
                (Some(o), _) => o.text.clone(),
                (None, Some(e)) => e.code.clone(),
                (None, None) => String::new(),
            };
            let object = r.object.filter(|_| r.shown).and_then(|id| {
                s.construction()
                    .objects()
                    .find(|o| o.id.0 == id)
                    .map(|o| format!("{} = {:?}", o.name, o.value))
            });
            (r.input, out, object)
        })
        .collect()
}

fn fresh(lines: &[&str]) -> Vec<(String, String, Option<String>)> {
    let mut s = crate::common::ten_digits();
    fill(&mut s, lines);
    seen(&s)
}

/// #11: en rad over som en stund definerer samme navn, tar objektet fra raden under. Når raden over
/// ikke definerer navnet lenger (skrevet om eller slettet), får raden under objektet sitt igjen,
/// som om radene var skrevet på nytt, og raden over gir fra seg navnet.
#[test]
fn a_row_gets_its_object_back_when_the_row_above_lets_go_of_the_name() {
    for (above, own) in [("A := (3, 3)", "A := (1, 2)"), ("f(x) := x^2", "f(x) := x^3")] {
        let mut s = crate::common::ten_digits();
        fill(&mut s, &["1", own]);
        put(&mut s, 1, above);
        assert_eq!(
            s.cas_rows()[1].error.as_ref().map(|e| e.code.as_str()),
            Some("cas.alreadyDefined")
        );
        put(&mut s, 1, "1");
        assert_eq!(seen(&s), fresh(&["1", own]), "{own}");
        // Angre gir mellomtilstanden, gjør om gir raden tilbake.
        assert!(s.undo());
        assert_eq!(seen(&s), fresh(&[above, own]), "{own}: angre");
        assert!(s.redo());
        assert_eq!(seen(&s), fresh(&["1", own]), "{own}: gjør om");
        // Sletting av raden over.
        let mut s = crate::common::ten_digits();
        fill(&mut s, &["1", own]);
        put(&mut s, 1, above);
        assert!(s.cas_delete(1));
        assert_eq!(seen(&s), fresh(&[own]), "{own}: slettet");
        // Lagret og åpnet i mellomtilstanden.
        let mut s = crate::common::ten_digits();
        fill(&mut s, &["1", own]);
        put(&mut s, 1, above);
        let document = s.to_document().unwrap();
        let mut s = crate::common::ten_digits();
        s.load_document(&document).unwrap();
        put(&mut s, 1, "1");
        assert_eq!(seen(&s), fresh(&["1", own]), "{own}: åpnet");
    }
}

/// #11: en rad eleven har skjult, står skjult når raden over slipper navnet.
#[test]
fn a_row_the_pupil_hid_stays_hidden_when_the_row_above_lets_go_of_the_name() {
    let mut s = crate::common::ten_digits();
    fill(&mut s, &["1", "A := (1, 2)"]);
    s.cas_show(2, false);
    put(&mut s, 1, "A := (3, 3)");
    put(&mut s, 1, "1");
    assert!(!s.cas_rows()[1].shown, "{:?}", s.cas_rows()[1]);
    assert_eq!(answer(&s, 2), "A = (1, 2)");
}

/// #11, D363: en rad som er skrevet om og ikke nevner navnet lenger, gir det fra seg: navnet er
/// motorens og viker for en rad som definerer det.
#[test]
fn a_rewritten_row_without_the_name_lets_go_of_it() {
    let mut s = crate::common::ten_digits();
    fill(&mut s, &["A := (3, 3)", "x(A)"]);
    put(&mut s, 1, "(3, 3)");
    assert_eq!(answer(&s, 1), "A = (3, 3)");
    let r = put(&mut s, 3, "A := (5, 5)");
    assert!(r.error.is_none(), "{r:?}");
    assert_eq!(answer(&s, 1), "B = (3, 3)");
    assert_eq!(s.cas_rows()[1].input, "x(B)");
}

/// #11: en rad som skrives om til noe som ikke tegnes (et tall), har ikke noe objekt, som en ny rad.
/// Radene under regner ikke med navnet objektet hadde: ingen rad definerer det.
#[test]
fn a_row_rewritten_to_a_number_leaves_no_name_behind() {
    let mut s = crate::common::ten_digits();
    put(&mut s, 1, "(1, 2)");
    put(&mut s, 1, "5");
    assert_eq!(answer(&s, 1), "5");
    assert_eq!(crate::common::answer(&put(&mut s, 2, "A + 1")), "A + 1");
    assert_eq!(seen(&s), fresh(&["5", "A + 1"]));
    // Glideren fra «a = 2» utenfor CAS går med raden når raden ikke definerer den lenger.
    let mut s = crate::common::ten_digits();
    crate::common::make(&mut s, "a = 2");
    put(&mut s, 1, "5");
    assert_eq!(crate::common::answer(&put(&mut s, 2, "a + 1")), "a + 1");
    assert!(s.construction().objects().next().is_none());
    // Angre gir glideren tilbake.
    assert!(s.undo() && s.undo());
    assert_eq!(s.construction().objects().map(|o| o.name.clone()).collect::<Vec<_>>(), ["a"]);
}

/// Alle objektene i figuren, også de skjulte, med navn, verdi og om de vises.
fn figure(s: &Session) -> Vec<(String, String, bool)> {
    let mut all: Vec<_> = s
        .construction()
        .objects()
        .map(|o| (o.name.clone(), format!("{:?}", o.value), o.style.visible))
        .collect();
    all.sort();
    all
}

fn fresh_figure(lines: &[&str]) -> Vec<(String, String, bool)> {
    let mut s = crate::common::ten_digits();
    fill(&mut s, lines);
    figure(&s)
}

/// #11: bygger en annen rad på objektet, får raden det likevel tilbake når raden over slipper
/// navnet, og det som bygger på det, følger raden som definerer navnet. Ingen skjult definisjon står
/// igjen i figuren.
#[test]
fn a_row_with_dependents_gets_its_object_back_when_the_row_above_lets_go_of_the_name() {
    for (above, own, other, on, moved) in [
        (
            "A := (5, 5)",
            "A := (1, 2)",
            "B := (3, 4)",
            "Linje(A, B)",
            ("A := (6, 5)", "A := (0, 1)"),
        ),
        ("f(x) := x^2", "f(x) := x^3", "c := 2", "g(x) := f(x) + c", ("f(x) := x", "f(x) := x^4")),
    ] {
        let mut s = crate::common::ten_digits();
        fill(&mut s, &["1", own, other, on]);
        put(&mut s, 1, above);
        let middle = [above, own, other, on];
        assert_eq!(seen(&s), fresh(&middle), "{own}: mellomtilstanden");
        assert_eq!(figure(&s), fresh_figure(&middle), "{own}: figuren i mellomtilstanden");
        put(&mut s, 1, "1");
        let back = ["1", own, other, on];
        assert_eq!(seen(&s), fresh(&back), "{own}");
        assert_eq!(figure(&s), fresh_figure(&back), "{own}: figuren");
        // Angre og gjør om.
        assert!(s.undo());
        assert_eq!(seen(&s), fresh(&middle), "{own}: angre");
        assert!(s.redo());
        assert_eq!(seen(&s), fresh(&back), "{own}: gjør om");
        assert_eq!(figure(&s), fresh_figure(&back), "{own}: figuren etter gjør om");
        // Det som bygger på objektet, følger raden som definerer navnet.
        put(&mut s, 2, moved.1);
        let after = ["1", moved.1, other, on];
        assert_eq!(seen(&s), fresh(&after), "{own}: endret etterpå");
        assert_eq!(figure(&s), fresh_figure(&after), "{own}: figuren endret etterpå");
        assert!(s.undo() && s.undo());
        put(&mut s, 1, moved.0);
        let after = [moved.0, own, other, on];
        assert_eq!(seen(&s), fresh(&after), "{own}: endret i mellomtilstanden");
        assert_eq!(figure(&s), fresh_figure(&after), "{own}: figuren i mellomtilstanden, endret");
        // Sletting av raden over i mellomtilstanden: det som bygger på objektet raden over viser,
        // går med (C5), og raden under får objektet sitt igjen.
        let mut s = crate::common::ten_digits();
        fill(&mut s, &["1", own, other, on]);
        put(&mut s, 1, above);
        assert!(s.cas_delete(1));
        assert_eq!(seen(&s), fresh(&[own, other]), "{own}: slettet");
        assert_eq!(figure(&s), fresh_figure(&[own, other]), "{own}: figuren etter sletting");
    }
}

/// #11, D363: navnet en omskrevet rad gir fra seg, går bare til en rad som definerer det slik raden
/// tolkes (`A = (5, 5)` under en definert `A` er en påstand), og radene som bruker det, står.
#[test]
fn a_name_let_go_of_stays_when_only_a_claim_uses_it() {
    let mut s = crate::common::ten_digits();
    fill(&mut s, &["A := (3, 3)", "x(A)", "A = (5, 5)"]);
    put(&mut s, 1, "(3, 3)");
    let lines = ["(3, 3)", "x(A)", "A = (5, 5)"];
    assert_eq!(seen(&s), fresh(&lines));
    assert_eq!(figure(&s), fresh_figure(&lines));
}

/// Teksten i radene, slik eleven skrev den.
fn inputs(s: &Session) -> Vec<String> {
    s.cas_rows().into_iter().map(|r| r.input).collect()
}

/// #44: motoren skriver aldri om teksten eleven skrev i en annen rad, heller ikke når objektet
/// raden viser, bygger på et objekt en rad over har skrevet om. Radene står som i et nytt dokument
/// med samme tekst, også etter angre, gjør om og lagre og åpne.
#[test]
fn a_rewritten_row_never_rewrites_the_text_of_another_row() {
    let cases: &[(&[&str], &[&str])] = &[
        (&["1", "A := (1, 2)", "Linje(A, (0, 0))"], &["A := 3", "1"]),
        (&["A := (1, 2)", "Linje(A, (0, 0))"], &["B := (1, 2)"]),
        (&["A := (1, 2)", "Linje(A, (0, 0))", "A := (7, 7)"], &["5"]),
    ];
    for (lines, edits) in cases {
        let mut s = crate::common::ten_digits();
        fill(&mut s, lines);
        let mut states = vec![lines.to_vec()];
        for edit in *edits {
            let _ = s.cas_eval(1, edit, CasMode::Exact);
            let mut now = lines.to_vec();
            now[0] = edit;
            assert_eq!(inputs(&s), now, "{lines:?}: {edit}");
            let mut open = crate::common::ten_digits();
            open.load_document(&s.to_document().unwrap()).unwrap();
            assert_eq!(inputs(&open), now, "{lines:?}: {edit}, åpnet");
            states.push(now);
        }
        for state in states.iter().rev().skip(1) {
            assert!(s.undo());
            assert_eq!(&inputs(&s), state, "{lines:?}: angre");
        }
        for state in states.iter().skip(1) {
            assert!(s.redo());
            assert_eq!(&inputs(&s), state, "{lines:?}: gjør om");
        }
    }
}

/// #44: definerer raden over en stund navnet som noe annet enn objektet kan være (et tall, en
/// funksjon), står objektet skjult uten rad fordi noe bygger på det. Når raden over slipper navnet,
/// tar raden under objektet tilbake, og radene og figuren er som i et nytt dokument, også etter
/// angre, gjør om og lagre og åpne.
#[test]
fn a_row_takes_back_its_object_held_while_the_row_above_defined_the_name_as_something_else() {
    let back = ["1", "A := (1, 2)", "Linje(A, (0, 0))"];
    for above in ["A := 3", "A := x^2", "A := b", "A(x) := x"] {
        let mut s = crate::common::ten_digits();
        fill(&mut s, &back);
        put(&mut s, 1, above);
        put(&mut s, 1, "1");
        assert_eq!(seen(&s), fresh(&back), "{above}");
        assert_eq!(figure(&s), fresh_figure(&back), "{above}: figuren");
        assert!(s.undo() && s.redo());
        assert_eq!(seen(&s), fresh(&back), "{above}: gjør om");
        assert_eq!(figure(&s), fresh_figure(&back), "{above}: figuren etter gjør om");
        let mut open = crate::common::ten_digits();
        open.load_document(&s.to_document().unwrap()).unwrap();
        assert_eq!(seen(&open), fresh(&back), "{above}: åpnet");
        assert_eq!(figure(&open), fresh_figure(&back), "{above}: figuren åpnet");
        // Raden tar objektet også når filen er lagret mens raden over hadde navnet.
        assert!(s.undo());
        let mut open = crate::common::ten_digits();
        open.load_document(&s.to_document().unwrap()).unwrap();
        put(&mut open, 1, "1");
        assert_eq!(seen(&open), fresh(&back), "{above}: lagret i mellomtilstanden");
        assert_eq!(
            figure(&open),
            fresh_figure(&back),
            "{above}: figuren lagret i mellomtilstanden"
        );
    }
}

/// D366: når en rad ikke lenger gir objektet sitt, går objektene som bygger på det, slik det ville
/// vært i et nytt dokument. De står aldri igjen med gammel verdi, og angre gir dem tilbake.
#[test]
fn objects_built_on_an_object_the_row_lets_go_of_are_deleted() {
    // Et nytt dokument der en rad kan ha en feil (`g(x) := f(x) + 1` uten `f`).
    let new = |lines: &[&str]| {
        let mut s = crate::common::ten_digits();
        for (i, line) in lines.iter().enumerate() {
            let _ = s.cas_eval(i + 1, line, CasMode::Exact);
        }
        s
    };
    // En rad med parse-feil lagres ikke i et nytt dokument; i dokumentet står den uten objekt.
    let same = |s: &Session, lines: &[&str], case: &str| {
        let fresh = seen(&new(lines));
        let now = seen(s);
        assert_eq!(now[..fresh.len()], fresh[..], "{case}");
        assert!(
            now[fresh.len()..].iter().all(|(_, _, object)| object.is_none()),
            "{case}: {now:?}"
        );
    };
    // De synlige objektene. Venter raden på et navn (`A := b`), står objektet dens skjult med stilen
    // sin til raden er rettet (E40 (7)); det som bygger på det, er borte.
    let visible = |s: &Session| -> Vec<_> { figure(s).into_iter().filter(|o| o.2).collect() };
    let fresh_figure = |lines: &[&str]| visible(&new(lines));
    // Det siste feltet: om saken også prøves tilbake. `c := (1, 2)` tilbake til `c := 2` gjør punktet
    // `c` til et vist tall, som før D366, mens et nytt dokument ikke viser `c := 2`.
    let cases: [(&[&str], usize, &str, bool); 9] = [
        (&["A := (1, 2)", "Linje(A, (0, 0))"], 1, "A := 3", true),
        (&["A := (1, 2)", "Linje(A, (0, 0))"], 1, "A := x^2", true),
        (&["A := (1, 2)", "Linje(A, (0, 0))"], 1, "A := b", true),
        (&["A := (1, 2)", "Linje(A, (0, 0))", "Parallell(l, (5, 5))"], 1, "A := 3", true),
        (&["A := (1, 2)", "Linje(A, (0, 0))", "Parallell(l, (5, 5))"], 1, "5", true),
        (&["f(x) := x^2", "g(x) := f(x) + 1"], 1, "5", true),
        (&["c := 2", "f(x) := c*x"], 1, "c := (1, 2)", false),
        (&["c := 2", "f(x) := c*x"], 1, "5", true),
        (&["(1, 2)", "Linje(A, (0, 0))", "A + 1"], 1, "5", true),
    ];
    for (start, row, text, back) in cases {
        let mut s = crate::common::ten_digits();
        for (i, input) in start.iter().enumerate() {
            put(&mut s, i + 1, input);
        }
        let original = (seen(&s), figure(&s));
        let _ = s.cas_eval(row, text, CasMode::Exact);
        let mut now: Vec<&str> = start.to_vec();
        now[row - 1] = text;
        let case = format!("{start:?}, rad {row} til {text}");
        same(&s, &now, &case);
        assert_eq!(visible(&s), fresh_figure(&now), "{case}");
        assert_eq!(inputs(&s), now, "{case}: teksten står");
        let mut reopened = crate::common::ten_digits();
        reopened.load_document(&s.to_document().unwrap()).unwrap();
        assert_eq!(visible(&reopened), fresh_figure(&now), "{case}: åpnet");
        if !back {
            assert!(s.undo());
            assert_eq!((seen(&s), figure(&s)), original, "{case}: angret");
            continue;
        }
        // Tilbake: objektene kommer igjen, som i et nytt dokument.
        put(&mut s, row, start[row - 1]);
        same(&s, start, &format!("{case}: tilbake"));
        assert_eq!(visible(&s), fresh_figure(start), "{case}: tilbake");
        assert!(s.undo());
        assert_eq!(visible(&s), fresh_figure(&now), "{case}: angret tilbake");
        assert!(s.undo());
        assert_eq!((seen(&s), figure(&s)), original, "{case}: angret");
        assert!(s.redo());
        assert_eq!(visible(&s), fresh_figure(&now), "{case}: gjort om");
    }
}
