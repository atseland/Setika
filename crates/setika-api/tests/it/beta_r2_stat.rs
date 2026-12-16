//! Beta-review runde 2, gruppen R2-STAT (docs/review/2026-12-13/beta/runde2/funn.md): regresjon,
//! fordelinger og statistikk i CAS-radene.

use crate::common::eval;
use serde_json::{Value, to_value};
use setika_api::{CasMode, CasResult, InputResult};
use setika_doc::AngleUnit;

/// Radene kjørt i rekkefølge i én økt; den siste raden som `tegn verdi`, eller feilkoden.
fn last(rows: &[(&str, CasMode)], degrees: bool) -> String {
    let mut session = crate::common::ten_digits();
    let mut settings = session.settings();
    settings.angle_unit = if degrees { AngleUnit::Degrees } else { AngleUnit::Radians };
    session.set_settings(settings);
    let mut row = Value::Null;
    for (i, (text, mode)) in rows.iter().enumerate() {
        let CasResult::Ok { row: r } = session.cas_eval(i + 1, text, *mode) else {
            panic!("{text}: kunne ikke leses")
        };
        row = to_value(r).unwrap();
    }
    if let Some(code) = row["error"]["code"].as_str() {
        return format!("ERR {code}");
    }
    row["result"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            format!("{} {}", l["sign"].as_str().unwrap(), l["value"]["text"].as_str().unwrap())
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn exact(rows: &[&str]) -> String {
    last(&rows.iter().map(|r| (*r, CasMode::Exact)).collect::<Vec<_>>(), false)
}

/// Den siste raden regnet ut med ≈, de andre eksakt.
fn numeric(rows: &[&str], degrees: bool) -> String {
    let n = rows.len();
    let modes: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| (*r, if i + 1 == n { CasMode::Numeric } else { CasMode::Exact }))
        .collect();
    last(&modes, degrees)
}

/// Et heltall med minst ni sifre, eller `e` regnet ut: restene av en desimalbrøk som er skrevet
/// som brøk.
fn fraction_noise(text: &str) -> bool {
    text.contains("2.718281828")
        || text
            .split(|c: char| !c.is_ascii_digit() && c != '.')
            .any(|n| !n.contains('.') && n.len() >= 9)
}

fn check(failures: &[String]) {
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// L4-C-1 og L4-G-02: ≈ på en regresjon skriver koeffisientene som desimaltall og `e` som `e`,
/// også når dataene er heltall eller står i en navngitt liste.
#[test]
fn regression_in_numeric_mode_keeps_decimals() {
    let cases: [&[&str]; 6] = [
        &["RegLin({(1,2),(2,4),(3,7)})"],
        &["RegEkspE({(0,3),(1,5),(2,13),(3,22),(4,52)})"],
        &["RegPot({(1,2),(2,8),(3,18),(4,33)})"],
        &["RegLogistisk({(0,2),(1,5),(2,12),(3,25),(4,40),(5,48),(6,50)})"],
        &["h(x):=RegPoly({(2015,100),(2016,110),(2017,125),(2018,136),(2019,151)}; 3)"],
        &["L:={(0,3),(1,5.5),(2,13),(3,22),(4,52)}", "RegEkspE(L)"],
    ];
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|rows| {
            let got = numeric(rows, false);
            fraction_noise(&got).then(|| format!("{rows:?}\n    fikk: {got}"))
        })
        .collect();
    check(&failures);
    assert_eq!(
        numeric(&["RegLin({(1,2),(2,4),(3,7)})"], false),
        "approx f(x) = 2.5*x - 0.666666666667"
    );
    // Modellen står rundt et år i dataene, og verdien er den samme som før.
    let year = "h(x):=RegPoly({(2015,100),(2016,110),(2017,125),(2018,136),(2019,151)}; 3)";
    let shown = numeric(&[year], false);
    assert!(shown.contains("(x - 2017)"), "{shown}");
    let at = last(&[(year, CasMode::Numeric), ("h(2025)", CasMode::Numeric)], false);
    assert_eq!(at, "approx 212.9714286");
}

/// L4-C-3 og L4-G-04: en fordelingskommando regnes ut også når argumentene blir tall først etter
/// at motoren har satt inn en variabel, regnet ut `Sum` eller `Zip` eller satt inn en egen
/// funksjon. Ugyldige parametre gir en melding, ikke et uregnet svar.
#[test]
fn distributions_are_computed_inside_other_expressions() {
    let failures: Vec<String> = [
        (&["n:=10", "Binomisk(n,0.3,3,false)"][..], "0.266827932"),
        (&["Sum(Binomisk(10,0.3,k,false); k, 0, 3)"][..], "0.6496107184"),
        (
            &["Zip(Binomisk(10,0.3,k,false); k, {0,1,2})"][..],
            "{0.0282475249, 0.121060821, 0.2334744405}",
        ),
        (&["f(x):=Normal(0,1,x,false)", "f(1)"][..], "0.2419707245"),
        (&["n:=10", "1-Binomisk(n,0.3,3,true)"][..], "0.3503892816"),
        (&["p:=1.3", "Binomisk(10,p,3,false)"][..], "ERR prob.p"),
        (&["p:=1.3", "1-Binomisk(10,p,3)"][..], "ERR prob.p"),
        // Uendret: en funksjon av x står som funksjon.
        (&["f(x):=Normal(0,1,x,false)"][..], "f(x) = Normal(0, 1, x, false)"),
    ]
    .iter()
    .filter_map(|(rows, want)| {
        let got = exact(rows);
        let ok = if want.starts_with("ERR") { got == *want } else { got.ends_with(want) };
        (!ok).then(|| format!("{rows:?}\n    ventet: … {want}\n    fikk:   {got}"))
    })
    .collect();
    check(&failures);
}

/// L4-C-3: raden følger variabelen den regnet med.
#[test]
fn distribution_rows_follow_their_variables() {
    let mut session = crate::common::ten_digits();
    for (row, text) in [(1, "n:=10"), (2, "Binomisk(n,0.3,3,false)"), (1, "n:=12")] {
        assert!(matches!(session.cas_eval(row, text, CasMode::Exact), CasResult::Ok { .. }));
    }
    let rows = to_value(session.cas_rows()).unwrap();
    let shown = rows[1]["output"]["text"].as_str().unwrap().to_owned();
    // P(X = 3) for n = 12 og p = 0.3.
    assert_eq!(shown, "0.2397004256");
}

/// L4-C-2: i gradmodus står vinkelfunksjonene med desimaltall som de ble skrevet, uten et
/// restledd fra `π/180` regnet med ti siffer (`sin(12500000001*x/12500000000)`).
#[test]
fn degree_functions_with_decimals_keep_their_argument() {
    let cases: [(&str, CasMode, &str); 12] = [
        // En vinkelfunksjon inne i argumentet regnes bare om én gang.
        ("sin(30+asin(x))", CasMode::Numeric, "sin(asin(x) + 30)"),
        ("cos(acos(x)+60)", CasMode::Numeric, "cos(acos(x) + 60)"),
        ("0.5*sin(30+asin(x))", CasMode::Exact, "sin(asin(x) + 30)"),
        ("0.5*sin(x)", CasMode::Exact, "sin(x)"),
        ("1.5*cos(x)", CasMode::Exact, "cos(x)"),
        ("0.5*sin(2x)", CasMode::Exact, "sin(2*x)"),
        ("2.5*tan(x)+1", CasMode::Exact, "tan(x)"),
        ("0.3*sin(x)+cos(2x)", CasMode::Exact, "cos(2*x)"),
        ("0.5*asin(x)", CasMode::Exact, "asin(x)"),
        ("sin(x)", CasMode::Numeric, "sin(x)"),
        ("sin(x)/2", CasMode::Numeric, "sin(x)"),
        ("sin(x+30)", CasMode::Numeric, "sin(x + 30)"),
    ];
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|(row, mode, want)| {
            let got = last(&[(row, *mode)], true);
            let bad = fraction_noise(&got) || got.contains('π') || !got.contains(want);
            bad.then(|| format!("{row} ({mode:?})\n    ventet: … {want} …\n    fikk:   {got}"))
        })
        .collect();
    check(&failures);
    // Uendret: verdiene, vinkelfunksjoner med tall, likninger og radianer.
    let e = CasMode::Exact;
    let n = CasMode::Numeric;
    for (rows, degrees, want) in [
        (&[("f(x):=0.5*sin(x)", e), ("f(30)", e)][..], true, "equals 0.25"),
        (&[("0.5*sin(20)", e)][..], true, "approx 0.1710100717"),
        (&[("0.5*sin(x)*sin(40)", e)][..], true, "approx f(x) = 0.3213938049*sin(x)"),
        (&[("asin(0.5)", n)][..], true, "approx 30"),
        (&[("Løs(0.5*sin(x)=0.25, 0<=x<=360)", e)][..], true, "gives x = 30° ∨ x = 150°"),
        (&[("0.5*sin(x)", e)][..], false, "approx f(x) = sin(x)*0.5"),
        (&[("0.5*sin(20)", e)][..], false, "approx 0.4564726254"),
    ] {
        assert_eq!(last(rows, degrees), want, "{rows:?}");
    }
}

/// L4-C-4 og L4-G-03: `R2` med en navngitt punktliste og uten modell gir samme melding som med
/// listen skrevet rett inn. En regresjon gir fortsatt forklaringsgraden.
#[test]
fn r_squared_of_a_named_list_without_a_model_is_an_error() {
    let pk = "pk:={(1,2),(2,3.9),(3,6.1),(4,8)}";
    assert_eq!(exact(&[pk, "R2(pk)"]), "ERR fit.input");
    assert_eq!(exact(&[pk, "R2(RegLin(pk))"]), "equals 0.999118511263");
    assert_eq!(exact(&[pk, "f(x):=RegLin(pk)", "R2(pk; f)"]), "equals 0.999118511263");
}

/// L4-C-5: `Histogram` i CAS gir meldingen om formene, og grenser som ikke stiger eller negative
/// frekvenser gir en melding i stedet for et tomt objekt.
#[test]
fn histogram_rows_explain_what_is_wrong() {
    let failures: Vec<String> = [
        (&["Histogram({0,10,20,50};{5,8})"][..], "ERR geo.histogramOutside"),
        (&["g:={0,10,20,50}", "fr:={5,8}", "Histogram(g;fr)"][..], "ERR geo.histogramOutside"),
        (&["Histogram({0,20,10,50};{5,8,3})"][..], "ERR histogram.groupedValues"),
        (&["Histogram({0,10,20,50};{5,-8,3})"][..], "ERR histogram.groupedValues"),
    ]
    .iter()
    .filter_map(|(rows, want)| {
        let got = exact(rows);
        (got != *want).then(|| format!("{rows:?}\n    ventet: {want}\n    fikk:   {got}"))
    })
    .collect();
    check(&failures);
    // Uendret: et riktig histogram lager en figur.
    let ok = exact(&["Histogram({0,10,20,50};{5,8,3})"]);
    assert!(!ok.starts_with("ERR"), "{ok}");
    // E24: rådata med klassegrenser i en CAS-rad, også med navn og med ordet; tvetydig gir koden.
    for rows in [
        &["Histogram({1,2,2,3,7};{0,4,8})"][..],
        &["d:={1,2,2,3,7}", "gr:={0,4,8}", "Histogram(d;gr)"][..],
        &["Histogram({1,2,3,4};{0,2,5},rådata)"][..],
    ] {
        let got = exact(rows);
        assert!(got.starts_with("gives histogram1"), "{rows:?}: {got}");
    }
    assert_eq!(exact(&["Histogram({1,2,3,4};{0,2,5})"]), "ERR geo.histogramAmbiguous");
}

/// L4-C-6: meldingen sier hvilken parameter som er feil, og en liste som argument gir meldingen
/// om lister.
#[test]
fn distribution_errors_name_the_parameter() {
    let failures: Vec<String> = [
        ("Binomisk(10,0.3,{0,1,2,3},false)", "ERR cas.notList"),
        ("Normal(0,-1,1)", "ERR prob.sigmaPositive"),
        ("Binomisk(10,1.3,3,false)", "ERR prob.p"),
        ("Binomisk(10.5,0.3,3,false)", "ERR prob.n"),
        ("Poisson(-1,2)", "ERR prob.positiveLimit"),
    ]
    .iter()
    .filter_map(|(row, want)| {
        let got = exact(&[row]);
        (got != *want).then(|| format!("{row}\n    ventet: {want}\n    fikk:   {got}"))
    })
    .collect();
    check(&failures);
}

/// L4-C-5: en CAS-rad avviser et histogram med faste tall som ikke kan tegnes, men en fil
/// med et slikt objekt åpnes likevel.
#[test]
fn an_invalid_histogram_is_refused_but_files_with_one_still_open() {
    let code = |r: InputResult| match r {
        InputResult::Error { error, .. } => error.code,
        InputResult::Ok { .. } => "ok".to_owned(),
    };
    let mut s = crate::common::ten_digits();
    assert_eq!(code(eval(&mut s, "Histogram({0,20,10,50};{5,8,3})")), "histogram.groupedValues");
    assert_eq!(code(eval(&mut s, "Histogram({5};{})")), "histogram.forms");
    assert_eq!(code(eval(&mut s, "h=Histogram({0,10,20,50};{5,8,3})")), "ok");
    let text = serde_json::to_string(&s.to_document().unwrap()).unwrap();
    let saved = text.replace("{0, 10, 20, 50}", "{0, 20, 10, 50}");
    assert_ne!(saved, text);
    let document: setika_doc::Document = serde_json::from_str(&saved).unwrap();
    let mut loaded = crate::common::ten_digits();
    loaded.load_document(&document).unwrap();
    assert_eq!(loaded.objects().len(), 1);
}
