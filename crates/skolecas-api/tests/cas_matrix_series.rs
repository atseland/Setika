use serde_json::to_value;
use skolecas_api::{CasMode, CasResult, Session};

/// Radene kjørt i rekkefølge i én økt; svaret på den siste som tekst, eller feilkoden.
fn run(rows: &[&str]) -> String {
    let mut session = Session::new();
    let mut last = String::new();
    for (i, text) in rows.iter().enumerate() {
        let CasResult::Ok { row } = session.cas_eval(i + 1, text, CasMode::Exact) else {
            panic!("{text}: kunne ikke leses")
        };
        let row = to_value(row).unwrap();
        last = match row["error"]["code"].as_str() {
            Some(code) => format!("ERR {code}"),
            None => row["output"]["text"].as_str().unwrap_or("").to_owned(),
        };
    }
    last
}

#[test]
fn matrix_figures_in_cas() {
    let mut s = Session::new();
    for (i, text) in [
        "M:=[[2,0],[0,1]]",
        "A:=(1,0)",
        "B:=(0,1)",
        "C:=(0,0)",
        "p:=Mangekant(A,B,C)",
        "d:=M*p",
        "k:=Sirkel(C,1)",
        "w:=M*k",
        "l:=Linje(A,B)",
        "h:=M*l",
        "s:=Linjestykke(A,B)",
        "j:=M*s",
    ]
    .iter()
    .enumerate()
    {
        let result = s.cas_eval(i + 1, text, CasMode::Exact);
        let r = to_value(result).unwrap();
        if text.contains("M*") {
            assert_eq!(r["row"]["shown"], true, "{text} {r}");
        }
    }
    let doc = s.to_document().unwrap();
    let mut restored = Session::new();
    restored.load_document(&doc).unwrap();
    for name in ["d", "w", "h", "j"] {
        let c = restored.construction();
        assert!(c.value(c.find(name).unwrap()).unwrap().is_defined(), "{name}");
    }
}

#[test]
fn periodic_inequalities() {
    for e in ["Løs(sin(x)>0)", "Løs(cos(2*x)>=1/2)", "Løs(tan(x)<1)"] {
        let s = run(&[e]);
        assert!(s.contains("ℤ"), "{e}: {s}");
    }
}

#[test]
fn free_ratio_retains_convergence_condition() {
    assert_eq!(run(&["Rekke(r^k; k,0,∞)"]), "-1/(r - 1) når |r| < 1");
}

#[test]
fn matrix_in_scalar_function_and_column_product() {
    let matrix = "A := [[1,2],[3,4]]";
    assert_eq!(run(&[matrix, "f(x):=Determinant(A)*x", "f(2)"]), "-4");
    assert_eq!(run(&[matrix, "A*[[1],[2]]"]), "[[5], [11]]");
}
#[test]
fn matrix_entries_are_one_based_and_reusable() {
    let a = "A:=[[1,2],[3,4]]";
    assert_eq!(run(&[a, "Element(A;1,2)"]), "2");
    assert_eq!(run(&[a, "f(x):=Element(A;2,1)*x", "f(2)"]), "6");
    assert_eq!(run(&[a, "Element(A*A;2,2)"]), "22");
    for input in [
        "Element(A;0,1)",
        "Element(A;2,3)",
        "Element(A;1/2,1)",
        "Element(A;1,1+1/10^10)",
        "Element(A;1-1/10^20,1)",
    ] {
        assert!(run(&[a, input]).starts_with("ERR"), "{input}");
    }
    assert_eq!(run(&[a, "Element(A;1,4/2)"]), "2");
    assert_eq!(run(&[a, "P:=(2,3)", "w:=A*Vektor(P)", "x(w)"]), "8");
    assert_eq!(run(&[a, "P:=(2,3)", "Q:=A^2*P"]), "Q = (44, 96)");
    for q in ["Q:=(A+A)*P", "Q:=2*A*P"] {
        assert_eq!(run(&[a, "P:=(2,3)", q]), "Q = (16, 36)");
    }
    assert_eq!(run(&["A:=[[1,0,0],[0,1,0],[0,0,1]]", "Q:=A^2*(1,2)"]), "ERR cas.matrixTransform");
    assert_eq!(run(&[a, "Q:=A*(2,3)"]), "Q = (8, 18)");
    assert_eq!(run(&["[[1,2,3],[3,4,5]]*(2,3)"]), "ERR cas.matrixTransform");
}

#[test]
fn visible_points_and_vectors_follow_the_matrix() {
    use skolecas_geo::{GeoValue, SpaceValue};
    for space in [false, true] {
        let mut session = Session::new();
        if space {
            session.set_surface(skolecas_api::SurfaceKind::Space);
        }
        let rotation = if space { "A:=[[0,-1,0],[1,0,0],[0,0,1]]" } else { "A:=[[0,-1],[1,0]]" };
        let identity = if space { "A:=[[1,0,0],[0,1,0],[0,0,1]]" } else { "A:=[[1,0],[0,1]]" };
        let point = if space { "P:=(2,3,4)" } else { "P:=(2,3)" };
        for (i, input) in
            [rotation, point, "Q:=A*P", "v:=Vektor(P)", "w:=A*v", "u:=A*Vektor(P)", "R:=A^2*P"]
                .iter()
                .enumerate()
        {
            session.cas_eval(i + 1, input, CasMode::Exact);
        }
        let bytes = skolecas_doc::to_bytes(&session.to_document().unwrap()).unwrap();
        let saved = skolecas_doc::from_bytes(&bytes).unwrap();
        let mut session = Session::new();
        session.load_document(&saved).unwrap();
        if space {
            session.set_surface(skolecas_api::SurfaceKind::Space);
        }
        for (matrix, x, y) in [(rotation, -3., 2.), (identity, 2., 3.)] {
            if matrix == identity {
                session.cas_eval(1, matrix, CasMode::Exact);
            }
            let c = session.construction();
            for name in ["Q", "w", "u", "R"] {
                let (x, y) = if name == "R" && matrix == rotation { (-2., -3.) } else { (x, y) };
                let id = c.find(name).expect(name);
                assert!(c.is_shown(id));
                let obj = c.get(id).unwrap();
                match (space, name, &obj.value) {
                    (false, "Q" | "R", GeoValue::Point(p))
                    | (false, "w" | "u", GeoValue::Vector { end: p, .. }) => {
                        assert_eq!((p.x, p.y), (x, y));
                    }
                    (true, "Q" | "R", GeoValue::Space(SpaceValue::Point(p)))
                    | (true, "w" | "u", GeoValue::Space(SpaceValue::Vector { end: p, .. })) => {
                        assert_eq!((p.x, p.y, p.z), (x, y, 4.));
                    }
                    _ => panic!("{name}: {:?}", obj.value),
                }
            }
        }
    }
}
