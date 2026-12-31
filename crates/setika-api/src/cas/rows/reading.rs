//! Er `a = 5` en definisjon, en likning eller en påstand? Reglene for hvordan en `=`-rad leses, og når den
//! nektes (Q13). Eier ikke teksten til uttrykk (`parse`) og ikke utregningen (`run`).

use super::locals::Locals;
use super::references::PLACEHOLDER;
use super::row::Row;
use super::run::Outcome;
use crate::cas::engine::{self};
use crate::{CasMode, CasReading, InterpretationDto};
use setika_doc::Interpretation;
use setika_expr::Message;
use setika_expr::TopEquality;
use setika_expr::commands;
use setika_expr::msg;
use setika_expr::{Expr, is_builtin_function};
use setika_geo::{Construction, ObjectKind};
use std::collections::BTreeSet;

/// Navn som oftest er ukjente i en likning, så `x = 3` ikke uten videre er en definisjon.
pub(super) const UNKNOWNS: [&str; 3] = ["x", "y", "z"];

/// En rad på formen `navn = høyreside` eller `f(x) = høyreside`, som kan leses som definisjon
/// eller likning. Reglene for hva den er, står bare her.
pub(super) struct Readable {
    /// Variabelen likningen løses i: navnet selv, eller den første parameteren til en funksjon.
    variable: String,
    /// Reglene uten valget: `Ask` når raden er uklar.
    reading: CasReading,
    /// Hva en uklar rad regnes som til eleven har valgt.
    fallback: Interpretation,
}

/// Er navnet definert over raden: i en tidligere rad, som objektet en tidligere rad viser, eller
/// som et objekt ingen rad eier? Et objekt raden selv eller en rad under eier, er ikke definert
/// over (R-b).
pub(super) fn known_name(name: &str, c: &Construction, locals: &Locals) -> bool {
    let shown = |name: &str| c.find(name).is_some() && !locals.is_below(name);
    // `f'` finnes når funksjonen `f` gjør det, også før den deriverte er tegnet (D335).
    let derived =
        || shown(name.trim_end_matches('\'')) && super::figure_notes::is_derivative(name, c);
    locals.defined_or_derived_at(name).is_some() || shown(name) || derived()
}

/// `Asymptote(g)` med `g` uten definisjon: kommandoen tar en funksjon, så et navn som ikke finnes,
/// er en skrivefeil eller en funksjon som mangler, ikke variabelen i et uttrykk (E34 (4), E38 (5)).
/// Bare første argument til en CAS-kommando som tar en funksjon først (`Nullpunkt`, `Asymptote`,
/// `Deriver`, `Integral`, `Grense`, …) og til `Maks` og `Min` med ett ledd, og bare et nakent navn uten oppgitt variabel: `Deriver(a)`
/// gir «Ukjent navn», `Deriver(a; a)` og `Integral(k; x)` regnes (D360 Q3). `x`, `y`, `z` og `t` er
/// variabler uten å være definert, og `$n` er en rad som finnes. Kallet kan stå under et navn og
/// inne i et uttrykk (`Maks(f) + 1`, #165).
pub(super) fn unknown_function(
    expr: &Expr,
    mode: CasMode,
    c: &Construction,
    locals: &Locals,
    known: &dyn Fn(&str) -> bool,
) -> Option<Message> {
    let unknown = |arg: &String| {
        let variable =
            (UNKNOWNS.contains(&arg.as_str()) || arg == "t") || arg.starts_with(PLACEHOLDER);
        (!variable && !known(arg) && !locals.context().is_variable(arg))
            .then(|| msg!("unknownName", name = arg.clone()))
    };
    // Knappene for derivasjon og integrasjon på raden `a` er `Deriver(a)` og `Integral(a)`.
    if let (CasMode::Derivative | CasMode::Integral, Expr::Symbol(arg)) = (mode, expr) {
        return unknown(arg);
    }
    // `l(x) := Linje(Q, B)` (E120): navnene i konstruksjonen må være definert, men ikke
    // funksjonens egen variabel.
    let (call, params) = match expr {
        Expr::Assign { params, .. } => (expr.assigned_value()?, params.as_deref().unwrap_or(&[])),
        other => (other, &[][..]),
    };
    // `Areal(Mangekant(A, B, C))`: objektene i en figur inne i raden, som når figuren står alene.
    let figure = |name: &str, args: &[Expr], bound: &[String]| {
        unknown_object(name, args, c)
            .iter()
            .filter(|(n, fixed)| !fixed && !bound.contains(n))
            .find_map(|(n, _)| unknown(n))
    };
    let nested = || nested_unknown(call, params, &unknown, &figure);
    let Expr::Call { name, args } = call else { return nested() };
    if !takes_function(name, args.len()) {
        // `SettVerdi(a, 3)` med `a := 1` i CAS: `a` blir en glider først når raden vises (E138 (b)).
        let action = commands::named(name).any(|r| r.owner() == commands::Owner::Action);
        let hidden = |n: &String| {
            (action && locals.defined_at(n).is_some() && c.find(n).is_none())
                .then(|| msg!("cas.notShown", name = n.clone()))
        };
        // På en fast tallplass er `x` og `t` ingen variabel (#48): bare et definert navn eller en
        // glider er lov.
        let not_a_number = |n: &String| {
            (!n.starts_with(PLACEHOLDER) && !known(n) && !locals.context().is_variable(n))
                .then(|| msg!("unknownName", name = n.clone()))
        };
        return unknown_object(name, args, c)
            .iter()
            .filter(|(n, _)| !params.contains(n))
            .find_map(|(n, fixed)| match fixed {
                true => not_a_number(n),
                false => unknown(n).or_else(|| hidden(n)),
            })
            .or_else(nested);
    }
    // Funksjonens egne variabler (`g(f) := Maks(f)`, `g(x) := Maks(x)`) er ikke ukjente.
    if matches!(args.first(), Some(Expr::Symbol(a)) if params.contains(a)) {
        return nested();
    }
    unknown_argument(args, &unknown).or_else(nested)
}

/// Tar kommandoen en funksjon som første argument? Også `Deriver(a)`, `Integral(a)` og `Grense(a)`:
/// et navn motoren ikke vet noe om, er ingen funksjon å derivere (D360 Q3, E144b). `Maks(f)` og
/// `Min(f)` med ett ledd er største og minste verdi av en funksjon (D52, #138).
fn takes_function(name: &str, len: usize) -> bool {
    let extreme = len == 1
        && commands::named(name).any(|r| {
            matches!(r.op, commands::Op::List(commands::ListOp::Min | commands::ListOp::Max))
        });
    extreme
        || commands::named(name).any(|r| {
            matches!(r.op, commands::Op::Cas(_)) && r.signature.first() == Some(&"Funksjon")
        })
}

/// Det første argumentet når det er et nakent navn uten oppgitt variabel. Med variabelen oppgitt
/// (`Deriver(a; a)`, `Nullpunkt(g; x)`) regnes raden.
fn unknown_argument(
    args: &[Expr],
    unknown: &impl Fn(&String) -> Option<Message>,
) -> Option<Message> {
    let Some(Expr::Symbol(arg)) = args.first() else { return None };
    if matches!(args.get(1), Some(Expr::Symbol(_))) {
        return None;
    }
    unknown(arg)
}

/// Den samme regelen for et kall inne i et uttrykk: `Maks(f) + 1`, `2 Maks(f)` og
/// `g(x) := Maks(f) + x` gir «Ukjent navn» som `Maks(f)` alene (#165), og figurene (`figure`) det
/// samme. Funksjonens egne variabler (`g(f) := Maks(f)`) er ikke ukjente (`bound`).
fn nested_unknown(
    expr: &Expr,
    bound: &[String],
    unknown: &impl Fn(&String) -> Option<Message>,
    figure: &impl Fn(&str, &[Expr], &[String]) -> Option<Message>,
) -> Option<Message> {
    let mut bound = bound.to_vec();
    bound.extend(own_variables(expr));
    expr.children().into_iter().find_map(|child| {
        if let Expr::Call { name, args } = child {
            let message = if !takes_function(name, args.len()) {
                figure(name, args, &bound)
            } else if !matches!(args.first(), Some(Expr::Symbol(a)) if bound.contains(a)) {
                unknown_argument(args, unknown)
            } else {
                None
            };
            if message.is_some() {
                return message;
            }
        }
        nested_unknown(child, &bound, unknown, figure)
    })
}

/// Navnene et kall gir verdi selv: `k` i `Følge(Avstand(A, Linje(B, k)), k, 1, 3)`, `r` i
/// `Løs(…; r)` og `B` i `Bytt(…; B = (1, 2))`. I en figur og et mål er et nakent navn et objekt.
pub(super) fn own_variables(expr: &Expr) -> Vec<String> {
    use commands::Owner;
    let Expr::Call { name, args } = expr else { return Vec::new() };
    let objects = commands::named(name).any(|r| {
        matches!(r.owner(), Owner::Construction | Owner::Space | Owner::Measure | Owner::Vector)
    });
    let variable = |arg: &Expr| match arg {
        Expr::Symbol(n) => Some(n.clone()),
        Expr::Equation { lhs, .. } => match lhs.as_ref() {
            Expr::Symbol(n) => Some(n.clone()),
            _ => None,
        },
        _ => None,
    };
    if objects { Vec::new() } else { args.iter().filter_map(variable).collect() }
}

/// Navnene uttrykket trenger en verdi for: variabelen en kommando får oppgitt (`x` i
/// `Integral(x; x, 0, 2)`, `k` i `Sum(k; k, 1, 3)`), er kommandoens egen.
pub(super) fn free_names(expr: &Expr) -> BTreeSet<String> {
    let mut names: BTreeSet<String> = match expr {
        Expr::Symbol(name) => return BTreeSet::from([name.clone()]),
        _ if expr.children().is_empty() => return expr.free_symbols(),
        _ => expr.children().into_iter().flat_map(free_names).collect(),
    };
    if let Expr::Call { name, args } = expr {
        // `Sum(k; k, 1, 2)` har leddene etter semikolonet samlet.
        let places = args.iter().flat_map(|a| match a {
            Expr::Call { name, args } if name == ";" => args.as_slice(),
            other => std::slice::from_ref(other),
        });
        for (i, arg) in places.enumerate() {
            if let Expr::Symbol(variable) = arg
                && commands::named(name).any(|r| r.signature.get(i) == Some(&"Variabel"))
            {
                names.remove(variable);
            }
        }
    }
    names
}

/// `Linje(A, B)`, `SkjæringYAkse(ln)`: konstruksjonskommandoene tar objekter, så et nakent navn på
/// en plass der alle variantene av kommandoen tar et objekt, må være definert. Uten navnet sto
/// raden som et ekko med = (E138 (f), E141), eller med «Forventet et uttrykk, ikke et punkt» i
/// rommet ([`space_command`]). Det samme gjelder navnene i en plass der figuren bare
/// tar et fast tall (antallet i `RegulærMangekant(A, B, n + 1)`, nummeret i
/// `GrafSkjæring(f, g, k)`): en glider kan ikke styre den, så navnet gir «Ukjent navn», ikke et
/// ekko eller en tom figurrad (#48). En plass der en variant tar et uttrykk (radien i
/// `Sirkel(M, r)`), eller et tall som kan følge en glider (parameteren i `PunktPå(f, b)`, #185),
/// kan bli en glider (D364) og sjekkes ikke. Navnene som skal sjekkes, i rekkefølge, og om de
/// står på en tallplass: der er heller ikke `x`, `y`, `z` og `t` variabler (`PunktPå(f, t)`).
fn unknown_object(name: &str, args: &[Expr], c: &Construction) -> Vec<(String, bool)> {
    use commands::Param;
    // Bare variantene som tar så mange argumenter: `PunktPå(k, 0.5, b)` er punktet på en
    // implisitt kurve, ikke `PunktPå(f, b)` med en plass for lite.
    let variants: Vec<(&str, &[Param])> = commands::named(name)
        .filter(|r| r.arity.accepts(args.len()))
        .filter_map(|r| match r.op {
            commands::Op::Construction { tag, params } => Some((tag, params)),
            _ => None,
        })
        .collect();
    if variants.is_empty()
        && let Some(space) = space_command(name, args.len())
    {
        let numbers = number_places(space, args, c);
        let objects = args.iter().enumerate().filter(|(i, _)| !numbers.contains(i));
        return objects
            .filter_map(|(_, arg)| match arg {
                Expr::Symbol(name) => Some((name.clone(), false)),
                _ => None,
            })
            .collect();
    }
    let only_constructions = !variants.is_empty()
        && commands::named(name).all(|r| !matches!(r.op, commands::Op::Cas(_)));
    // En handling virker på objekter: `Vis(A, B)` og `Skjul(A)` på alle plassene, `Farge(A, …)`
    // og `SettVerdi(A, …)` på den første. Uten navnet sto raden som et ekko (E138 (b)).
    let action = commands::named(name).find_map(|r| match r.op {
        commands::Op::Action(op) => Some(op),
        _ => None,
    });
    let every = |i: usize, place: fn(Option<&Param>, Option<&Param>) -> bool| {
        only_constructions && variants.iter().all(|(_, p)| place(p.get(i), p.last()))
    };
    // Parameteren i `PunktPå(f, a)` kan følge en glider (#185), så den kan bli en.
    let follows = |i: usize| variants.iter().any(|(tag, _)| follows_here(tag, i, args, c));
    let object_at = |i: usize| {
        use commands::ActionOp as A;
        if let Some(op) = action {
            return i == 0 || matches!(op, A::Show | A::Hide);
        }
        !follows(i)
            && every(i, |at, last| {
                matches!(
                    (at, last),
                    (
                        Some(
                            Param::Object
                                | Param::Objects
                                | Param::Number
                                | Param::Count
                                | Param::Index
                        ),
                        _
                    ) | (None, Some(Param::Objects))
                )
            })
    };
    let fixed_at = |i: usize| {
        action.is_none()
            && !follows(i)
            && every(i, |at, _| matches!(at, Some(Param::Number | Param::Count | Param::Index)))
    };
    // `Skjæring(p, q, z = 0)`: det tredje planet står der planet har løsningsnummeret.
    let plane = |arg: &Expr| {
        c.dimension() == setika_geo::Dimension::Space
            && match arg {
                Expr::Equation { .. } => true,
                Expr::Call { name, args } => space_command(name, args.len()).is_some(),
                _ => false,
            }
    };
    let mut names = Vec::new();
    for (i, arg) in args.iter().enumerate() {
        match arg {
            _ if fixed_at(i) && !plane(arg) => {
                names.extend(free_names(arg).into_iter().map(|n| (n, true)));
            }
            // En plass som følger en glider (#185): andre navn kan bli glidere (D364), men `x`, `y`,
            // `z` og `t` er variabler og ingen tall.
            _ if action.is_none() && only_constructions && follows(i) => names.extend(
                free_names(arg)
                    .into_iter()
                    .filter(|n| UNKNOWNS.contains(&n.as_str()) || n == "t")
                    .map(|n| (n, true)),
            ),
            Expr::Symbol(name) if object_at(i) => names.push((name.clone(), false)),
            _ => {}
        }
    }
    names
}

/// Romkommandoen med navnet som tar så mange objekter og tall (`Plan`, `Kule`, `Pyramide`).
/// `Vektor` og `Punkt` tar uttrykk, og navnene i dem er vanlige ukjente.
fn space_command(name: &str, len: usize) -> Option<commands::Op> {
    use commands::{Op, SpaceOp as S};
    commands::named(name)
        .filter(|r| r.arity.accepts(len))
        .map(|r| r.op)
        .find(|op| matches!(op, Op::Space(space) if !matches!(space, S::Vector | S::Point)))
}

/// D364: et udefinert tall i en konstruksjon tilbyr «Lag glider», som en funksjon (D31). Navnene
/// som mangler i et argument på en plass der en variant av kommandoen tar et tall (radien i
/// `Sirkel(M, r)` og `Kule(M, r)`, vinkelen i `Roter(A, B, v)`): de kan bli glidere. Regelen følger
/// plassen, ikke bokstaven (D357), så `B` i `Sirkel(A, B)` er også en radius når `B` mangler. En
/// plass for et objekt gir fortsatt «Ukjent navn», men er objektet skrevet inn, er navnene i det tall:
/// `a` i `Skjæring(x^2, a*x)` og `Sirkel((a, 0), 2)`, `r` i `Skjæring(Sirkel(M, r), y = 1)`. `known`
/// sier om et navn er definert. Kallet kan stå under et navn (`c := Sirkel(M, r)`).
pub(crate) fn slider_places(
    expr: &Expr,
    known: &dyn Fn(&str) -> bool,
    c: &Construction,
) -> Vec<String> {
    let call = match expr {
        Expr::Assign { params: None, .. } => expr.assigned_value().unwrap_or(expr),
        other => other,
    };
    let Expr::Call { name, args } = call else { return Vec::new() };
    let places: Vec<usize> = commands::named(name)
        .filter(|r| r.arity.accepts(args.len()))
        .flat_map(|r| number_places(r.op, args, c))
        .collect();
    let builds = commands::named(name)
        .any(|r| matches!(r.op, commands::Op::Construction { .. } | commands::Op::Space(_)));
    let mut names = Vec::new();
    for (i, arg) in args.iter().enumerate() {
        let found = match places.contains(&i) {
            true => free_names(arg).into_iter().collect(),
            false if builds => written_numbers(arg, &known, c),
            false => continue,
        };
        for n in found {
            if !UNKNOWNS.contains(&n.as_str()) && !known(&n) && !names.contains(&n) {
                names.push(n);
            }
        }
    }
    names
}

/// Navnene som står for tall i et skrevet objekt (`a*x`, `(a, 0)`, `Sirkel(M, r)`). Et nakent navn er
/// objektet selv.
fn written_numbers(arg: &Expr, known: &dyn Fn(&str) -> bool, c: &Construction) -> Vec<String> {
    match arg {
        Expr::Symbol(_) => Vec::new(),
        Expr::Call { name, .. } if !is_builtin_function(name) => slider_places(arg, known, c),
        _ => arg
            .children()
            .into_iter()
            .flat_map(|e| match e {
                Expr::Symbol(n) => vec![n.clone()],
                _ => written_numbers(e, known, c),
            })
            .collect(),
    }
}

/// Et ukjent tall i en konstruksjon inne i raden (`r` i `Areal(Sirkel(M, r))`): motoren sier bare at
/// kallet ikke er et punkt eller en likning, så raden sier hvilket navn som mangler.
pub(super) fn unknown_number(
    expr: &Expr,
    known: &dyn Fn(&str) -> bool,
    c: &Construction,
) -> Option<Message> {
    let (value, params) = match expr {
        Expr::Assign { params, .. } => (expr.assigned_value()?, params.as_deref().unwrap_or(&[])),
        other => (other, &[][..]),
    };
    fn first(e: &Expr, known: &dyn Fn(&str) -> bool, c: &Construction) -> Option<String> {
        slider_places(e, known, c).into_iter().next().or_else(|| {
            // `Følge(Avstand((k, 0), A), k, 1, 3)`: kommandoen rundt gir `k` verdiene.
            let own = own_variables(e);
            let known = |n: &str| own.iter().any(|v| v == n) || known(n);
            e.children().into_iter().find_map(|e| first(e, &known, c))
        })
    }
    // `t` er parameteren i en kurve (`Tangent(r, 1)` der `r(t) := [t^2, 2t]`).
    let known = |n: &str| n == "t" || known(n) || params.iter().any(|p| p == n);
    first(value, &known, c).map(|name| msg!("unknownName", name = name))
}

/// Plassene (fra 0) der kommandoen `op` med `len` argumenter tar et tall. Konstruksjonene i planet
/// sier det i registeret; romkommandoene leser typene av argumentene selv
/// (`setika_geo::space`), så plassene står her.
fn number_places(op: commands::Op, args: &[Expr], c: &Construction) -> Vec<usize> {
    use commands::{Op, Param, SpaceOp as S};
    let len = args.len();
    match op {
        // Et løsningsnummer, et antall og grensene i et søk tar et fast tall (#185).
        Op::Construction { tag, params } => (0..len)
            .filter(|&i| match params.get(i) {
                Some(Param::Expr) => true,
                Some(Param::Number) => follows_here(tag, i, args, c),
                _ => false,
            })
            .collect(),
        // `Kule(M, r)`, `Kube(A, a)`: det andre argumentet er et punkt eller et tall.
        Op::Space(
            S::Sphere | S::Cube | S::Tetrahedron | S::Octahedron | S::Dodecahedron | S::Icosahedron,
        ) if len == 2 => vec![1],
        // `Prisme(A, B, C, h)`, `Sylinder(A, B, r)`, `Kjegle(c, h)`: det siste er høyden eller radien.
        Op::Space(S::Prism | S::Pyramid | S::Cylinder | S::Cone) if len >= 2 => vec![len - 1],
        // `Kurve((t, t^2), t, 0, s)`: de to siste er endene av intervallet.
        Op::Curve if len >= 4 => vec![len - 2, len - 1],
        _ => Vec::new(),
    }
}

/// Kan plass `i` i konstruksjonen `tag` følge en glider (#185)? Registeret sier hvilke plasser
/// (`commands::follows_number`); på en implisitt kurve tar `PunktPå(k, a)` et fast x, så der kan
/// den ikke (K2).
fn follows_here(tag: &str, i: usize, args: &[Expr], c: &Construction) -> bool {
    let implicit = |name: &str| c.find(name).is_some_and(|id| c.is_implicit_curve(id));
    commands::follows_number(tag, i)
        && !(tag == "PointOnObject" && matches!(args.first(), Some(Expr::Symbol(k)) if implicit(k)))
}

/// Likhetstegnet raden har på øverste nivå: `=` (definisjon eller likning) eller `==` (sjekken).
/// `None` for en rad med `:=` og for knappene som utfører en kommando; der er `=` det den alltid var.
fn top_equality(saved: &Row) -> Option<TopEquality> {
    equality_in(&saved.input, saved.mode)
}

fn equality_in(text: &str, mode: CasMode) -> Option<TopEquality> {
    if text.contains(":=") || engine::command_of(mode).is_some() {
        return None;
    }
    setika_expr::top_level_equality(text)
}

/// Raden er skrevet med `==`, den boolske sjekken (Q13, brukerens valg 2026-12-09). Den er aldri
/// en definisjon, og den spør ikke.
pub(super) fn is_check(saved: &Row) -> bool {
    matches!(top_equality(saved), Some(TopEquality::Double(_)))
}

/// Raden `a = 5` der navnet `a` er definert i en rad over (R-a, Q10).
pub(super) struct Statement {
    pub(super) name: String,
    /// Raden (fra 1) som definerer navnet.
    pub(super) row: usize,
    function: bool,
}

/// Raden `a = 5` der `a` er definert i en rad over. Radene som regner `a = 5` som en påstand, er
/// nektet (Q13, brukerens valg 2026-12-09, se [`refusal`]). `f(x) = 2` med f definert over er en
/// likning i x (H2) og leses fortsatt slik, med merknaden «f er definert i rad n».
pub(super) fn statement_of(saved: &Row, expr: &Expr, locals: &Locals) -> Option<Statement> {
    if saved.input.contains(":=") || engine::command_of(saved.mode).is_some() || is_check(saved) {
        return None;
    }
    let (name, rhs, function) = match expr {
        Expr::Equation { lhs, rhs } => match lhs.as_ref() {
            Expr::Symbol(name) => (name, rhs.as_ref(), false),
            Expr::Call { name, args } if args.iter().all(|a| matches!(a, Expr::Symbol(_))) => {
                (name, rhs.as_ref(), true)
            }
            _ => return None,
        },
        // `f(x) = 2` med f definert over: likning i x med den definerte f (H2).
        Expr::Assign { name, params, pieces } => match pieces.as_slice() {
            [setika_expr::Piece { value, condition: None }] => (name, value, params.is_some()),
            _ => return None,
        },
        _ => return None,
    };
    if name.starts_with(PLACEHOLDER) || rhs.free_symbols().contains(name) {
        return None;
    }
    // En funksjon regnes som definert over bare når en rad definerer den i tekst. Et objekt en
    // rad ga navnet `f` selv (`x^2 - 4` vist i grafen), er ikke noe eleven har definert (H2,
    // agentens valg). Grafen `f'` som en rad tegnet, er den deriverte av `f`, som eleven har
    // definert (D335).
    let row = locals.defined_or_derived_at(name)?;
    if function
        && !locals.contains_key(name)
        && locals.defined_at(name).is_some()
        && !locals.is_derived(name)
    {
        return None;
    }
    Some(Statement { name: name.clone(), row, function })
}

/// Hvorfor en `=`-rad ikke svarer sann eller usann (Q13, brukerens valg 2026-12-09): `=` definerer
/// eller løser, og `==` sjekker. Raden nektes når den ville ha blitt en påstand: navnet er definert
/// over (`a = 3` etter `a = 5`), eller svaret er sann eller usann (`2a = 10` med a definert,
/// `1/3 + 1/4 = 7/12`; det siste er orkestratorens tolkning). Likninger med frie symboler og `f(x) = 2`
/// med f definert (en likning i x) er som før.
pub(super) fn refusal(
    saved: &Row,
    expr: &Expr,
    statement: &Option<Statement>,
    outcome: &Outcome,
) -> Option<Message> {
    if !is_single_equation(saved, expr) && !labels(saved, statement) {
        return None;
    }
    // Navnet er tatt uansett svar, også når regningen feilet: `c = Sirkel(…)` der `c` er en side i
    // trekanten over, sa ellers «Forventet et uttrykk, ikke et punkt» (R3, 2026-12-19). Ellers
    // nektes raden bare når svaret er sann eller usann.
    if let Some(message) = name_taken(saved, expr, statement) {
        return Some(message);
    }
    if outcome.error.is_some() {
        return None;
    }
    match (statement, outcome.boolean.is_some()) {
        (Some(s), true) => Some(taken_message(s)),
        (None, true) => Some(msg!("cas.equalsIsNotACheck")),
        _ => None,
    }
}

/// `a = …` skrevet med én `=` på øverste nivå. En definisjon (`p = ErVinkelrett(u, v)`) er ingen
/// sjekk, selv om svaret er sann eller usann.
fn is_single_equation(saved: &Row, expr: &Expr) -> bool {
    single_equation(&saved.input, saved.mode, expr)
}

/// [`is_single_equation`] for teksten `text`, også utenfor radene.
pub(super) fn single_equation(text: &str, mode: CasMode, expr: &Expr) -> bool {
    matches!(expr, Expr::Equation { .. })
        && matches!(equality_in(text, mode), Some(TopEquality::Single(_)))
}

/// Er raden skrevet `a: …` med navnet foran? Det gir navnet, som `a = …`, så med `a` definert over er
/// den nektet på samme måte.
fn labels(saved: &Row, statement: &Option<Statement>) -> bool {
    statement.as_ref().is_some_and(|s| {
        let rest = saved.input.trim_start().strip_prefix(s.name.as_str());
        rest.is_some_and(|rest| rest.trim_start().starts_with(':'))
    })
}

fn taken_message(s: &Statement) -> Message {
    msg!("cas.nameTaken", name = s.name.clone(), row = s.row)
}

/// Nektelsen som ikke trenger svaret: `a = 3` der `a` er definert over, uansett hva høyresiden
/// gir. Svar ([`compute`]), grafikk ([`graphics_source`], [`sync`]) og knappen «Sjekk i stedet»
/// bruker denne avgjørelsen, så en nektet rad ikke tegnes og ikke gir radene under noe objekt.
pub(super) fn name_taken(
    saved: &Row,
    expr: &Expr,
    statement: &Option<Statement>,
) -> Option<Message> {
    let s = statement.as_ref().filter(|s| !s.function)?;
    (is_single_equation(saved, expr) || labels(saved, statement)).then(|| taken_message(s))
}

/// Er `value` et tall eller et uttrykk i tall? Bare da gir `a = value` mening som likning. Punkter,
/// vektorer, lister, tekst, kommandoer og funksjoner er alltid definisjoner (orkestratorens valg
/// 2026-12-09). Et navn en rad definerer i tekst, regnes som tall når det ikke er en funksjon;
/// at det kan være en liste, ser ikke raden (agentens avgrensning).
fn is_scalar(value: &Expr, c: &Construction, locals: &Locals) -> bool {
    match value {
        Expr::Number(_) | Expr::Constant(_) => true,
        Expr::Symbol(name) => match locals.get(name) {
            Some(function) => {
                !function
                    && !c
                        .find(name)
                        .and_then(|id| c.get(id))
                        .is_some_and(|o| matches!(o.kind, ObjectKind::Point | ObjectKind::Point3))
            }
            None => c
                .find(name)
                .and_then(|id| c.get(id))
                .is_none_or(|o| matches!(o.kind, ObjectKind::Number | ObjectKind::Angle)),
        },
        Expr::Unary { expr, .. } => is_scalar(expr, c, locals),
        Expr::Binary { lhs, rhs, .. } => is_scalar(lhs, c, locals) && is_scalar(rhs, c, locals),
        Expr::Call { name, args } => {
            (is_builtin_function(name) || locals.get(name).copied().unwrap_or(false))
                && args.iter().all(|a| is_scalar(a, c, locals))
        }
        _ => false,
    }
}

/// Hvordan raden `expr` leses etter reglene. `None` når den verken er `navn = …` eller
/// `f(x) = …`, når den har `:=` (alltid en definisjon) eller hører til en knapp for en kommando.
///
/// - Definisjon: navnet er nytt, høyresiden bruker det ikke, og verdien er ikke et tall
///   (`A = (1, 2)`, `L = {1, 2}`, `f(x) = 2x + 1`).
/// - Likning: høyresiden bruker navnet (`x = 2x - 3`).
/// - Likning også: navnet er x, y eller z (D367), eller den deriverte av en funksjon som ikke
///   finnes (`y' = 2y`, `dN/dt = 0.2 N`): en differensiallikning.
/// - Uklart: navnet finnes fra før (`a = 5` etter `a = 3`), og reserven er likning; eller navnet er
///   nytt og verdien er et tall (`a = 5`), og reserven er definisjon.
pub(super) fn readable(
    saved: &Row,
    expr: &Expr,
    c: &Construction,
    locals: &Locals,
) -> Option<Readable> {
    if saved.input.contains(":=") || engine::command_of(saved.mode).is_some() || is_check(saved) {
        return None;
    }
    let (name, params, value) = match expr {
        Expr::Equation { lhs, rhs } => match lhs.as_ref() {
            Expr::Symbol(name) => (name, None, rhs.as_ref()),
            _ => return None,
        },
        Expr::Assign { name, params, pieces } => {
            let [setika_expr::Piece { value, condition: None }] = pieces.as_slice() else {
                return None;
            };
            (name, params.as_ref(), value)
        }
        _ => return None,
    };
    let equation = |variable: &str| Readable {
        variable: variable.to_owned(),
        reading: CasReading::Equation,
        fallback: Interpretation::Equation,
    };
    // `y'(x) = 2x` med x på høyre side kan være en definisjon av grafen `y'`; med `y` der er det
    // en differensiallikning.
    let base = name.trim_end_matches('\'');
    if base != name
        && !known_name(base, c, locals)
        && (params.is_none()
            || value.free_symbols().contains(base)
            || setika_expr::sequence::calls(value, base))
    {
        return Some(equation(params.and_then(|p| p.first()).unwrap_or(name)));
    }
    let Some(params) = params else {
        if name.starts_with(PLACEHOLDER) {
            return None;
        }
        let (reading, fallback) =
            if value.free_symbols().contains(name) || statement_of(saved, expr, locals).is_some() {
                (CasReading::Equation, Interpretation::Equation)
            } else if UNKNOWNS.contains(&name.as_str()) {
                // `x = 5`, `y = 2x` og `z = x^2 + y^2` er likninger: koordinatene er ikke navn å
                // definere (D367), så det er ingenting å spørre om.
                (CasReading::Equation, Interpretation::Equation)
            } else if known_name(name, c, locals) {
                (CasReading::Ask, Interpretation::Equation)
            } else if is_scalar(value, c, locals) {
                // Q11 (brukerens valg 2026-12-09): `a = 5` med nytt a kan også være en likning.
                // Til eleven har valgt, regnes raden som definisjon (Q12), så radene under og
                // filer lagret uten valget har samme verdier som før (orkestratorens valg).
                (CasReading::Ask, Interpretation::Definition)
            } else {
                (CasReading::Definition, Interpretation::Definition)
            };
        return Some(Readable { variable: name.clone(), reading, fallback });
    };
    let variable = params.first()?.clone();
    // Er navnet definert i en rad over, tilbys ikke «Definer» (H2, orkestratorens valg).
    if statement_of(saved, expr, locals).is_some() {
        return Some(equation(&variable));
    }
    let constant = params.iter().all(|p| !value.free_symbols().contains(p));
    // Før valget gjelder det motoren alltid har gjort: en funksjon som finnes fra før og får en
    // konstant høyreside, er en likning.
    let (reading, fallback) = if !known_function(name, c, locals) {
        (CasReading::Definition, Interpretation::Definition)
    } else if constant {
        (CasReading::Ask, Interpretation::Equation)
    } else {
        (CasReading::Ask, Interpretation::Definition)
    };
    Some(Readable { variable, reading, fallback })
}

fn known_function(name: &str, c: &Construction, locals: &Locals) -> bool {
    locals.get(name).copied().unwrap_or_else(|| {
        !locals.is_below(name)
            && c.find(name).and_then(|id| c.get(id)).is_some_and(|o| o.kind == ObjectKind::Function)
    })
}

/// Raden skrevet som likning eller som definisjon, uten at det eleven tastet endres.
fn as_reading(expr: Expr, to: Interpretation) -> Expr {
    match (expr, to) {
        (Expr::Assign { name, params, pieces }, Interpretation::Equation) => {
            let value = pieces.into_iter().next().map_or_else(|| Expr::int(0), |p| p.value);
            let head = match params {
                Some(params) => Expr::call(name, params.into_iter().map(Expr::symbol).collect()),
                None => Expr::symbol(name),
            };
            Expr::equation(head, value)
        }
        (Expr::Equation { lhs, rhs }, Interpretation::Definition) => match *lhs {
            Expr::Symbol(name) => Expr::assign(name, None, *rhs),
            lhs => Expr::equation(lhs, *rhs),
        },
        (other, _) => other,
    }
}

/// `f(x) = 0` er en likning, ikke en ny definisjon, når raden løses. `:=` definerer alltid.
fn as_equation(saved: &Row, expr: Expr) -> Expr {
    let Expr::Assign { name, params: Some(params), pieces } = &expr else {
        return expr;
    };
    let [setika_expr::Piece { value, condition: None }] = pieces.as_slice() else {
        return expr;
    };
    if saved.input.contains(":=") || saved.mode != CasMode::Solve {
        return expr;
    }
    let head = Expr::call(name.clone(), params.iter().map(|p| Expr::symbol(p.clone())).collect());
    Expr::equation(head, value.clone())
}

/// Raden etter at definisjon eller likning er avgjort, og hva eleven kan velge.
pub(super) fn interpret(
    saved: &Row,
    expr: Expr,
    c: &Construction,
    locals: &Locals,
) -> (Expr, Option<InterpretationDto>) {
    let Some(found) = readable(saved, &expr, c, locals) else {
        // `$2 = 6` er en likning om svaret i rad 2, aldri en definisjon av «$2».
        let of_row = matches!(&expr, Expr::Assign { name, params: None, .. } if name.starts_with(PLACEHOLDER));
        if of_row && !saved.input.contains(":=") {
            return (as_reading(expr, Interpretation::Equation), None);
        }
        return (as_equation(saved, expr), None);
    };
    // En definisjon som bruker navnet selv, er sirkulær; den kan bare være en likning.
    let chosen = saved.interpretation;
    let reading = match chosen {
        Some(Interpretation::Definition) => CasReading::Definition,
        Some(Interpretation::Equation) => CasReading::Equation,
        None => found.reading,
    };
    let resolved = match reading {
        CasReading::Definition => Interpretation::Definition,
        CasReading::Equation => Interpretation::Equation,
        CasReading::Ask => found.fallback,
    };
    let circular = found.reading == CasReading::Equation;
    let resolved = if circular { Interpretation::Equation } else { resolved };
    let reading = if circular { CasReading::Equation } else { reading };
    let switch = (!circular).then_some(InterpretationDto { reading, variable: found.variable });
    (as_reading(expr, resolved), switch)
}

/// Navnet en uklar rad (`a = 5` etter `a = 3`) bruker som hode, så raden kan stå uløst.
pub(super) fn unasked_name<'a>(
    choice: &Option<InterpretationDto>,
    expr: &'a Expr,
) -> Option<&'a str> {
    if choice.as_ref()?.reading != CasReading::Ask {
        return None;
    }
    // En funksjon som finnes fra før, regnes ut som før: `f(x) = 2` gir likningen med f utskrevet.
    match expr {
        Expr::Equation { lhs, .. } => match lhs.as_ref() {
            Expr::Symbol(name) => Some(name),
            _ => None,
        },
        _ => None,
    }
}
