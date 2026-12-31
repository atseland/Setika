//! Koblingen til `setika-cas`: motoren bak CAS-radene og de eksakte verdiene objektene viser.

use setika_expr::Message;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Mutex, PoisonError};

use setika_expr::commands::{self, CasOp, Op, Owner};
use setika_expr::{BinaryOp, Expr, Number, Piece, UnaryOp, msg};
use setika_geo::angles;
use setika_geo::symbolic::{self, Binding, Lookup, Sequence};
use setika_geo::{Construction, Definition as Source, GeoObject, ObjectId, ObjectKind};

use crate::cas::rows;
use crate::{CasMode, ValueDto, format};

/// En brukerdefinisjon: parametre (for funksjoner) og høyreside.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Definition {
    pub params: Option<Vec<String>>,
    /// Høyresiden. En delt forskrift har flere biter, hver med sin betingelse
    /// (`f(x) := …, 0 <= x < 5`). Betingelsene er med i sammenligningen, så et husket svar ikke
    /// overlever at bare mengden endres.
    pub pieces: Vec<Piece>,
    /// Er navnet en rekursiv følge, er det dette som gjelder, og `params` og `pieces` er bare
    /// fyll (`None` og `0`).
    pub sequence: Option<Sequence>,
    /// Verdien er løsningene fra en `Løs`: alternativer, ikke et likningssett eleven har skrevet.
    pub solutions: bool,
}

impl Definition {
    pub(crate) fn plain(params: Option<Vec<String>>, value: Expr) -> Self {
        Definition { params, pieces: vec![Piece::plain(value)], sequence: None, solutions: false }
    }

    /// En definisjon med bitene slik brukeren skrev dem.
    pub(crate) fn pieces(params: Option<Vec<String>>, pieces: Vec<Piece>) -> Self {
        Definition { params, pieces, sequence: None, solutions: false }
    }

    pub(crate) fn sequence(sequence: Sequence) -> Self {
        Definition {
            params: None,
            pieces: vec![Piece::plain(Expr::int(0))],
            sequence: Some(sequence),
            solutions: false,
        }
    }

    /// Definisjonen merket som løsningene fra en `Løs`.
    pub(crate) fn of_solutions(self, solutions: bool) -> Self {
        Definition { solutions, ..self }
    }
}

/// Definisjonene i dokumentet, etter navn.
pub(crate) type Definitions = BTreeMap<String, Definition>;

/// Gjeldende siffer i numeriske svar.
pub(crate) const DIGITS: u8 = 10;
/// Svar hukommelsen alltid har plass til.
const CACHE: usize = 1024;
/// Svar hver CAS-rad får plass til: en rad kan stille flere spørsmål til motoren.
const PER_ROW: usize = 4;
/// Svar på samme spørsmål med ulike definisjoner; rader kan se hver sin definisjon av et navn.
const VARIANTS: usize = 4;

type Answer = Result<Expr, Message>;

/// Den symbolske motoren. Radene regnes ut på nytt ved hver endring i dokumentet, så svarene
/// huskes til spørsmålet eller en definisjon svaret bygger på, endrer seg.
#[derive(Default)]
pub(crate) struct SymbolicCas {
    memory: Mutex<Memory>,
}

/// Et husket svar.
struct Remembered {
    /// Navnene motoren slo opp mens den regnet, og det den fikk (`None`: ikke definert).
    looked_up: BTreeMap<String, Option<Definition>>,
    answer: Answer,
    /// Svaret er avrundet eller delvis regnet numerisk, se [`setika_cas::approximation`].
    approximated: setika_cas::Approximation,
    /// Forbeholdene ved svaret (søk, faktorisering), se [`setika_cas::caveat`].
    caveat: setika_cas::Caveat,
    /// Et tall i utregningen lå utenfor en definisjonsmengde, se [`symbolic::watched`].
    outside: Option<Message>,
    /// Når svaret sist ble brukt.
    used: u64,
}

/// Svaret på en utregning, og det raden trenger å vite om veien dit.
pub(crate) struct Tracked {
    pub(crate) answer: Answer,
    /// Navnene motoren fant definert.
    pub(crate) names: Vec<String>,
    /// Feilen for det første tallet utenfor en definisjonsmengde.
    pub(crate) outside: Option<Message>,
}

impl Remembered {
    /// Ville motoren fått det samme av `definitions`? Da blir svaret det samme.
    fn holds(&self, definitions: &Definitions) -> bool {
        self.looked_up.iter().all(|(name, found)| definitions.get(name) == found.as_ref())
    }
}

#[derive(Default)]
struct Memory {
    /// Etter operasjon og uttrykk.
    questions: HashMap<String, Vec<Remembered>>,
    answers: usize,
    /// Svar det skal være plass til utover [`CACHE`].
    wanted: usize,
    clock: u64,
    /// Utregninger motoren har gjort.
    #[cfg(test)]
    computed: usize,
}

impl Memory {
    fn remember(&mut self, question: String, new: Remembered) {
        let variants = self.questions.entry(question).or_default();
        if variants.len() >= VARIANTS
            && let Some(oldest) = (0..variants.len()).min_by_key(|&i| variants[i].used)
        {
            variants.swap_remove(oldest);
            self.answers -= 1;
        }
        variants.push(new);
        self.answers += 1;
        let capacity = CACHE.max(self.wanted);
        if self.answers > capacity {
            self.forget_oldest(self.answers - capacity / 4 * 3);
        }
    }

    /// Glem de `count` svarene det er lengst siden ble brukt.
    fn forget_oldest(&mut self, count: usize) {
        let mut used: Vec<u64> = self.questions.values().flatten().map(|r| r.used).collect();
        used.sort_unstable();
        let Some(&last) = used.get(count.saturating_sub(1)) else { return };
        self.questions.retain(|_, variants| {
            variants.retain(|r| r.used > last);
            !variants.is_empty()
        });
        self.answers = self.questions.values().map(Vec::len).sum();
    }
}

/// Definisjonene i en CAS-rad sett fra motoren, med det den har slått opp.
struct Scope<'a> {
    definitions: &'a Definitions,
    looked_up: RefCell<BTreeMap<String, Option<Definition>>>,
}

impl<'a> Scope<'a> {
    fn new(definitions: &'a Definitions) -> Self {
        Scope { definitions, looked_up: RefCell::default() }
    }
}

/// Alt motoren får vite om dokumentet går gjennom `binding`; de andre metodene i [`Lookup`] har
/// standardutgaven, som bygger på den. Det er derfor oppslagene her er hele grunnlaget for svaret.
impl Lookup for Scope<'_> {
    fn binding(&self, name: &str) -> Option<Binding> {
        let found = self.definitions.get(name);
        self.looked_up.borrow_mut().entry(name.to_owned()).or_insert_with(|| found.cloned());
        found.map(|d| match (&d.sequence, &d.params) {
            (Some(sequence), _) => Binding::Sequence(sequence.clone()),
            (None, Some(params)) => Binding::Function {
                params: params.clone(),
                pieces: symbolic::if_pieces(params, &d.pieces),
            },
            (None, None) => Binding::Value(d.pieces[0].value.clone()),
        })
    }

    fn is_solutions(&self, name: &str) -> bool {
        self.binding(name).is_some() && self.definitions.get(name).is_some_and(|d| d.solutions)
    }
}

/// Kommandoen en knapp utfører; `None` for knappene som bare regner ut.
pub(crate) fn command_of(mode: CasMode) -> Option<CasOp> {
    Some(match mode {
        CasMode::Solve => CasOp::Solve,
        CasMode::Simplify => CasOp::Simplify,
        CasMode::Factor => CasOp::Factor,
        CasMode::Expand => CasOp::Expand,
        CasMode::Derivative => CasOp::Derivative,
        CasMode::Integral => CasOp::Integral,
        CasMode::Exact | CasMode::Numeric | CasMode::Keep => return None,
    })
}

/// Er uttrykket alt et kall av kommandoen `op`, uansett hvilken av skrivemåtene det er?
pub(crate) fn calls(expr: &Expr, op: CasOp) -> bool {
    matches!(expr, Expr::Call { name, .. }
        if commands::find_any_case(Owner::Cas, name).is_some_and(|c| c.op == Op::Cas(op)))
}

/// Det `Numerisk(…)` står om, ellers uttrykket selv.
pub(crate) fn numeric_of(expr: &Expr) -> &Expr {
    match expr {
        Expr::Call { args, .. } if args.len() == 1 && calls(expr, CasOp::Numeric) => &args[0],
        _ => expr,
    }
}

/// Er uttrykket et utsagn, som er sant eller usant når det ikke har ukjente?
pub(crate) fn is_statement(expr: &Expr) -> bool {
    matches!(
        expr,
        Expr::Relation { .. }
            | Expr::Equation { .. }
            | Expr::Unary { op: UnaryOp::Not, .. }
            | Expr::Binary { op: BinaryOp::And | BinaryOp::Or, .. }
    )
}

/// `a = verdi` skrevet på en rad er en likning når raden skal løses.
fn equation(expr: &Expr) -> Expr {
    match expr {
        Expr::Assign { name, params: None, pieces } => {
            Expr::equation(Expr::symbol(name.clone()), pieces[0].value.clone())
        }
        Expr::List(items) => Expr::List(items.iter().map(equation).collect()),
        other => other.clone(),
    }
}

/// Spørsmålet med definerte funksjoner satt inn, så vinkelsvar kjennes igjen også da.
pub(crate) fn with_functions(question: &Expr, definitions: &Definitions) -> Expr {
    // Svar fra tidligere rader er forenklet til `sin(π·x/180)`; skrevet i grader er det `sin(x)`.
    angles::degree_form(&inserted(question, definitions))
}

/// Spørsmålet med definerte funksjoner satt inn, i motorens form (radianer), uten forenkling.
pub(crate) fn inserted(question: &Expr, definitions: &Definitions) -> Expr {
    let scope = Scope::new(definitions);
    let with = symbolic::with_functions(question, &scope);
    saw(scope.looked_up.borrow().keys());
    with
}

/// Bitene i en delt definisjon uten forenkling, se [`symbolic::divided`].
pub(crate) fn divided(definition: &Expr, definitions: &Definitions) -> Option<Vec<Piece>> {
    let scope = Scope::new(definitions);
    let pieces = symbolic::divided(definition, &scope);
    saw(scope.looked_up.borrow().keys());
    pieces
}

/// Mister en derivert i definisjonen `written` av `params` et krav funksjonen den er derivert av,
/// stiller? `computed` er de utregnede bitene, med definisjonsmengden de har fått. Uten parametere
/// (`g := Deriver(f)`) er variabelen den som står i svaret, eller i definisjonen når svaret er et tall.
pub(crate) fn derivative_loses_domain(
    params: Option<&[String]>,
    written: &[Piece],
    computed: &[Piece],
    definitions: &Definitions,
) -> bool {
    let params = match (params, written, computed) {
        (Some(params), ..) => params.to_vec(),
        (None, [from], [only]) => {
            let mut free = only.value.free_symbols();
            if free.is_empty() {
                free = from.value.free_symbols();
            }
            match setika_cas::default_variable(&free) {
                Ok(var) if free.contains(&var) => vec![var],
                _ => return false,
            }
        }
        _ => return false,
    };
    let scope = Scope::new(definitions);
    written.iter().zip(computed).any(|(w, c)| {
        !symbolic::lost_by_derivative(&w.value, &params, c.condition.as_ref(), &scope).is_empty()
    })
}

/// Står det en derivert i `definition` som har mistet et krav ([`derivative_loses_domain`])?
pub(crate) fn loses_by_derivative(definition: &Definition, definitions: &Definitions) -> bool {
    derivative_loses_domain(
        definition.params.as_deref(),
        &definition.pieces,
        &definition.pieces,
        definitions,
    )
}

/// Desimalformen av et svar skrevet i dokumentets vinkelenhet.
pub(crate) fn decimal_of(degrees: bool, read: &Expr) -> setika_cas::Result<Expr> {
    angles::decimal(degrees, read, DIGITS)
}

/// Raden slik knappen gjør den om til en kommando. En definisjon beholder navnet utenpå.
pub(crate) fn with_command(mode: CasMode, expr: &Expr) -> Expr {
    let Some(op) = command_of(mode) else { return expr.clone() };
    // En rad som allerede er kommandoen, pakkes ikke inn to ganger.
    let asked = match expr {
        Expr::Assign { params: None, pieces, .. } => &pieces[0].value,
        other => other,
    };
    if calls(asked, op) {
        return asked.clone();
    }
    let command = commands::norwegian(Op::Cas(op));
    match expr {
        Expr::Assign { params: Some(_), .. } => Expr::call(command, vec![expr.clone()]),
        other if op == CasOp::Solve => Expr::call(command, vec![equation(other)]),
        Expr::Assign { pieces, .. } => Expr::call(command, vec![pieces[0].value.clone()]),
        other => Expr::call(command, vec![other.clone()]),
    }
}

/// Tegnekommandoene for differensiallikninger gir en kurve eller et felt, ikke et svar.
fn drawn_only(name: &str) -> bool {
    commands::find_any_case(Owner::NumericOde, name).is_some()
}

fn compute(mode: CasMode, expr: &Expr, scope: &dyn Lookup) -> Answer {
    // Kurver og retningsfelt er tegninger, ikke svar: raden står som skrevet, og figuren tegner den
    // (E40 (1)), med eller uten navn.
    if let Expr::Call { name, .. } = expr
        && drawn_only(name)
    {
        return Ok(expr.clone());
    }
    let result = symbolic::evaluate(&with_command(mode, expr), scope)?;
    let result = setika_cas::with_periods_apart(&result);
    // `Numerisk(1/3; 15)` i numerisk modus: sifrene eleven ba om, står (rettingsrunde 1).
    // `Standardform(0.000023)` svarer med `2.3*10^-5`, som ikke skal skrives ut som desimaltall.
    if mode != CasMode::Numeric || calls(expr, CasOp::Numeric) || calls(expr, CasOp::StandardForm) {
        return Ok(result);
    }
    // En rad med desimaltall får desimaltall i svaret (`2.02*x`, ikke `101*x/50`), og `e` og `π`
    // står som de er mellom ukjente. Rader uten desimaltall regnes ut som før (L4-C-2). Det samme
    // gjelder et svar motoren regnet med desimaltall, som en regresjon på heltallsdata eller på
    // en navngitt liste (L4-C-1, L4-G-02). Et tall alene rundes som før.
    let number = |e: &Expr| matches!(e, Expr::Number(_));
    let alone = number(&result)
        || matches!(&result, Expr::Unary { op: UnaryOp::Neg, expr } if number(expr));
    let decimal_formula = setika_cas::has_decimal(&result) && !alone;
    if setika_cas::has_decimal(expr) || decimal_formula {
        return setika_cas::decimalize(&result, DIGITS).map_err(|e| e.message());
    }
    // Avrundingen her er selve den numeriske modusen: raden gir det eksakte svaret videre
    // (`carried`), så den merkes ikke som tilnærmet av `Numerisk`.
    let approximated = setika_cas::approximation();
    let decimal = setika_cas::eval_command(
        commands::norwegian(Op::Cas(CasOp::Numeric)),
        &[result],
        setika_cas::Mode::Numeric { digits: DIGITS },
    );
    setika_cas::set_approximation(approximated);
    decimal.map_err(|e| e.message())
}

thread_local! {
    /// Alle navnene motoren har slått opp på denne tråden siden [`Seen::start`], også dem uten
    /// definisjon. `None`: ingen ser etter.
    static SEEN: RefCell<Option<BTreeSet<String>>> = const { RefCell::new(None) };
}

/// Ser etter navnene motoren slår opp, med eller uten definisjon, i alle utregningene til den
/// er ferdig ([`Seen::finish`]). Et navn som manglet definisjon, kan få en senere; svaret
/// avhenger av det likevel (Codex F4). Gjenbruken av CAS-rader leser dette.
pub(crate) struct Seen {
    /// Det en ytre [`Seen`] hadde sett; det den indre ser, legges til der også.
    outer: Option<Option<BTreeSet<String>>>,
}

impl Seen {
    pub(crate) fn start() -> Seen {
        Seen { outer: Some(SEEN.with(|s| s.replace(Some(BTreeSet::new())))) }
    }

    /// Navnene som er slått opp siden starten.
    pub(crate) fn finish(mut self) -> BTreeSet<String> {
        self.restore()
    }

    fn restore(&mut self) -> BTreeSet<String> {
        let Some(outer) = self.outer.take() else { return BTreeSet::new() };
        SEEN.with(|s| {
            let mine = s.borrow_mut().take().unwrap_or_default();
            let outer = outer.map(|mut o| {
                o.extend(mine.iter().cloned());
                o
            });
            *s.borrow_mut() = outer;
            mine
        })
    }
}

impl Drop for Seen {
    fn drop(&mut self) {
        self.restore();
    }
}

/// Har motoren slått opp `name` siden den innerste [`Seen::start`]?
pub(crate) fn looked_up(name: &str) -> bool {
    SEEN.with_borrow(|s| s.as_ref().is_some_and(|seen| seen.contains(name)))
}

fn saw<'a>(names: impl Iterator<Item = &'a String>) {
    SEEN.with(|s| {
        if let Some(seen) = s.borrow_mut().as_mut() {
            seen.extend(names.cloned());
        }
    });
}

/// Navnene motoren fikk en definisjon på. Den ukjente i en likning som løses, er slått opp, men
/// ikke brukt.
fn found(
    looked_up: &BTreeMap<String, Option<Definition>>,
    mode: CasMode,
    expr: &Expr,
    definitions: &Definitions,
) -> Vec<String> {
    let unknowns = symbolic::command_unknowns(&with_command(mode, expr), &Scope::new(definitions));
    looked_up
        .iter()
        .filter(|(name, d)| d.is_some() && !unknowns.contains(*name))
        .map(|(name, _)| name.clone())
        .collect()
}

impl SymbolicCas {
    /// Eksakt forenklet form, eller `None` når motoren ikke kan forenkle uttrykket.
    pub(crate) fn simplify(&self, expr: &Expr) -> Option<Expr> {
        setika_cas::simplify(expr).ok()
    }

    /// Det skal være plass til svarene til `rows` CAS-rader, så en gjennomregning av alle radene
    /// ikke glemmer dem den nettopp ga.
    pub(crate) fn make_room(&self, rows: usize) {
        self.memory().wanted = rows * PER_ROW;
    }

    fn memory(&self) -> std::sync::MutexGuard<'_, Memory> {
        self.memory.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Utregninger motoren har gjort så langt.
    #[cfg(test)]
    pub(crate) fn computed(&self) -> usize {
        self.memory().computed
    }

    /// Utfør operasjonen til en CAS-rad; `Err` er en feilmelding til brukeren.
    pub(crate) fn evaluate(&self, mode: CasMode, expr: &Expr, definitions: &Definitions) -> Answer {
        self.evaluate_tracked(mode, expr, definitions).answer
    }

    /// Som [`Self::evaluate`], og dessuten navnene motoren fant definert i `definitions` mens den
    /// regnet, og feilen for et tall utenfor en definisjonsmengde, også når svaret kommer fra
    /// hukommelsen.
    pub(crate) fn evaluate_tracked(
        &self,
        mode: CasMode,
        expr: &Expr,
        definitions: &Definitions,
    ) -> Tracked {
        setika_cas::clear_approximation();
        if mode == CasMode::Keep {
            return Tracked { answer: Ok(expr.clone()), names: Vec::new(), outside: None };
        }
        let question = format!("{mode:?}|{expr:?}");
        let mut memory = self.memory();
        memory.clock += 1;
        let now = memory.clock;
        let known = memory
            .questions
            .get_mut(&question)
            .and_then(|variants| variants.iter_mut().find(|r| r.holds(definitions)));
        if let Some(known) = known {
            known.used = now;
            setika_cas::set_approximation(known.approximated);
            setika_cas::set_caveat(known.caveat);
            saw(known.looked_up.keys());
            return Tracked {
                answer: known.answer.clone(),
                names: found(&known.looked_up, mode, expr, definitions),
                outside: known.outside.clone(),
            };
        }
        let scope = Scope::new(definitions);
        let (answer, outside) = symbolic::watched(|| {
            setika_cas::with_display_order(expr, || compute(mode, expr, &scope))
        });
        let approximated = setika_cas::approximation();
        let caveat = setika_cas::caveat();
        #[cfg(test)]
        {
            memory.computed += 1;
        }
        let looked_up = scope.looked_up.into_inner();
        saw(looked_up.keys());
        let names = found(&looked_up, mode, expr, definitions);
        memory.remember(
            question,
            Remembered {
                looked_up,
                answer: answer.clone(),
                approximated,
                caveat,
                outside: outside.clone(),
                used: now,
            },
        );
        Tracked { answer, names, outside }
    }
}

/// Definisjonene i dokumentet, slik CAS-radene og kalkulatoren ser dem.
pub(crate) fn definitions(c: &Construction) -> Definitions {
    definitions_of(c, c.objects())
}

/// Definisjonene til objektene `objects` i `c`, som [`definitions`].
pub(crate) fn definitions_of<'c>(
    c: &'c Construction,
    objects: impl Iterator<Item = &'c GeoObject>,
) -> Definitions {
    let lookup = symbolic::lookup(c);
    // Målefunksjoner inne i definisjonene regnes ut her; motoren kjenner ikke objektene.
    let measured = |e: &Expr| rows::measured(e, c, &Definitions::new());
    objects
        .filter_map(|o| {
            let definition = match lookup.binding(&o.name)? {
                Binding::Function { params, pieces } => Definition::pieces(
                    Some(params),
                    pieces
                        .iter()
                        .map(|p| Piece::new(measured(&p.value), p.condition.clone()))
                        .collect(),
                ),
                // Et linjestykke og en bue er lengden sin, eksakt der den kan være det, en vinkel
                // er vinkelen, og en sirkel eller linje laget med en kommando er likningen (#176).
                ref b
                    if (matches!(b, Binding::Unusable)
                        || matches!(
                            o.kind,
                            ObjectKind::Segment
                                | ObjectKind::Segment3
                                | ObjectKind::Arc
                                | ObjectKind::Angle
                        ))
                        && let Some((value, _)) = rows::name_value(c, o) =>
                {
                    Definition::plain(None, value)
                }
                // Et punkt eller en vektor er den eksakte verdien raden viser (`w/7`), ellers
                // tilnærmede desimaltall, også når tallene i figuren er hele (`Roter(u, A, 90°)`).
                Binding::Value(_)
                    if rows::is_point_or_vector(o.kind)
                        && let Some((value, _)) = rows::name_value(c, o) =>
                {
                    Definition::plain(None, value)
                }
                Binding::Value(value) => Definition::plain(None, measured(&value)),
                Binding::Unusable | Binding::Sequence(_) => return None,
            };
            let definition = match rows::reads_cells(o) {
                true => with_cells(definition, c)?,
                false => definition,
            };
            Some((o.name.clone(), definition))
        })
        .collect()
}

/// Definisjonen til et objekt som leser celler i regnearket, med tallene i cellene satt inn.
/// Motoren kjenner ikke cellene og ville regnet med navnene som ukjente (`B2/2 + B3/2`). `None` når
/// en av cellene ikke har et tall ([`cells_without_numbers`]).
pub(crate) fn with_cells(definition: Definition, c: &Construction) -> Option<Definition> {
    let missing = RefCell::new(None);
    let params = definition.params.clone().unwrap_or_default();
    let filled = |e: &Expr| fill_cells(e, &params, c, &missing);
    let pieces = definition
        .pieces
        .iter()
        .map(|p| Piece::new(filled(&p.value), p.condition.as_ref().map(filled)))
        .collect();
    missing.into_inner().is_none().then_some(Definition { pieces, ..definition })
}

/// `e` med tallet i hver celle satt inn for navnet. `missing` blir den første cellen uten et tall.
fn fill_cells(
    e: &Expr,
    params: &[String],
    c: &Construction,
    missing: &RefCell<Option<String>>,
) -> Expr {
    let lookup = symbolic::lookup(c);
    rows::rewrite(e, &|e| {
        let Expr::Symbol(name) = e else { return None };
        if !rows::cell_like(name) || params.contains(name) || c.find(name).is_some() {
            return None;
        }
        match lookup.binding(name)? {
            Binding::Value(value) => Some(value),
            _ => {
                missing.borrow_mut().get_or_insert_with(|| name.clone());
                None
            }
        }
    })
}

/// Feilen for hvert objekt som leser en celle uten et tall (tom, tekst eller en feil). Radene som
/// bruker navnet, gir den, så eleven ser hvilken celle det er.
pub(crate) fn cells_without_numbers(c: &Construction) -> BTreeMap<String, Message> {
    c.objects()
        .filter(|o| rows::reads_cells(o))
        .filter_map(|o| {
            let read = o.definition.expr()?;
            let params = match read {
                Expr::Assign { params: Some(params), .. } => params.as_slice(),
                _ => &[],
            };
            let missing = RefCell::new(None);
            fill_cells(read, params, c, &missing);
            let cell = missing.into_inner()?;
            Some((o.name.clone(), msg!("cas.cellNotNumber", name = o.name.clone(), cell = cell)))
        })
        .collect()
}

pub(crate) fn shown(expr: &Expr) -> ValueDto {
    // Betingede løsninger skrives «x = a^2 når a ≥ 0».
    let latex = point_function_latex(expr).unwrap_or_else(|| setika_cas::display_latex(expr));
    ValueDto { text: setika_cas::display_text(expr), latex }
}

/// Punktfunksjonen `P(t) := (x(t), y(t))` vises som parameterframstilling med klamme;
/// vektorfunksjonen `r(t) := [x(t), y(t)]` står på én linje (B27, brukerens valg).
fn point_function_latex(expr: &Expr) -> Option<String> {
    let Expr::Assign { name, .. } = expr else { return None };
    let function = expr.curve_function().filter(|f| !f.vector)?;
    setika_expr::parametric_latex(name, function.param, function.coordinates, function.domain)
}

// Teller til testen av lange kjeder: ingen tid, bare antall besøk.
#[cfg(test)]
thread_local!(static ANCESTORS_VISITED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

/// Verdien og alt den bygger på er skrevet inn, så den kan regnes eksakt.
pub(crate) fn written_all_the_way(c: &Construction, object: &GeoObject) -> bool {
    let mut stack: Vec<ObjectId> = object.parents().to_vec();
    let mut seen = BTreeSet::new();
    while let Some(id) = stack.pop() {
        if !seen.insert(id) {
            continue;
        }
        #[cfg(test)]
        ANCESTORS_VISITED.set(ANCESTORS_VISITED.get() + 1);
        let Some(parent) = c.get(id) else { return false };
        // Målinger i rommet regnes numerisk.
        if !matches!(parent.definition, Source::Expression(_)) || parent.kind.is_space() {
            return false;
        }
        stack.extend(parent.parents());
    }
    true
}

fn literal(expr: &Expr) -> bool {
    match expr {
        Expr::Number(_) => true,
        Expr::Unary { op: UnaryOp::Neg | UnaryOp::Degree, expr } => literal(expr),
        Expr::Tuple(v) | Expr::List(v) => v.iter().all(literal),
        _ => false,
    }
}

/// Det symbolske svaret på et objekt definert med kommandoer: eksakt og som desimaltall.
pub(crate) fn answer(
    object: &GeoObject,
    degrees: bool,
) -> Option<Result<(Expr, ValueDto), Message>> {
    let result = match object.symbolic_result()? {
        Ok(result) => result,
        Err(message) => return Some(Err(message.to_owned())),
    };
    // Funksjoner vises uten hodet; det står i definisjonen.
    let result = match result {
        Expr::Assign { pieces, .. } if pieces.len() == 1 => &pieces[0].value,
        other => other,
    };
    // Koeffisientene i en regresjon er flyttall og avrundes i all visning; den full presisjonen
    // beholdes i objektet.
    let rounded = object.is_regression().then(|| format::short_expr(result));
    let result = rounded.as_ref().unwrap_or(result);
    let exact = shown(result);
    let decimal = match object.kind {
        // Funksjoner og linjer vises i den eksakte formen også i desimalvisningen.
        // Matriser får elementene som desimaltall.
        ObjectKind::List | ObjectKind::Matrix => {
            // Svaret står slik det leses i gradmodus;
            // motoren regner i radianer.
            decimal_of(degrees, result)
                .map_or_else(|_| exact.clone(), |e| shown(&format::rounded_expr(&e)))
        }
        _ => exact,
    };
    Some(Ok((result.clone(), decimal)))
}

fn has_decimal(expr: &Expr) -> bool {
    matches!(expr, Expr::Number(Number::Decimal { .. }))
        || expr.children().into_iter().any(has_decimal)
}

/// Den eksakte, forenklede formen av et inntastet objekt, når den skiller seg fra definisjonen.
pub(crate) fn exact_value(c: &Construction, object: &GeoObject, cas: &SymbolicCas) -> Option<Expr> {
    // Objekter i rommet har bare tallverdien.
    if object.kind.is_space() {
        return None;
    }
    let Source::Expression(e) = &object.definition else { return None };
    let value = match e {
        Expr::Assign { .. } => e.assigned_value()?,
        other => other,
    };
    if literal(value) || matches!(object.kind, ObjectKind::Angle | ObjectKind::Text) {
        return None;
    }
    // Vektorer og regnede punkter har tallparet som verdi.
    if object.kind == ObjectKind::Vector
        || object.kind == ObjectKind::Point && !matches!(value, Expr::Tuple(_))
    {
        return None;
    }
    let value = &*c.scalar_form(value);
    let asked = if c.degrees() { angles::radian_form(value) } else { value.clone() };
    let source = if object.kind == ObjectKind::Number {
        if !object.value.is_defined() {
            return None;
        }
        // `expand` først: den stopper på en fast dybde, mens `written_all_the_way` går hele
        // kjeden av forfedre, som for hvert objekt i en lang kjede blir kvadratisk.
        let expanded = symbolic::expand(&asked, &symbolic::lookup(c)).ok()?;
        if !written_all_the_way(c, object) {
            return None;
        }
        expanded
    } else {
        asked
    };
    // Desimaltall i et uttrykk med ukjente (en regresjonsmodell, `y = 1.99x`) står slik de er;
    // omskrevet til brøker sier de ingenting mer.
    if has_decimal(&source) && !source.free_symbols().is_empty() {
        return None;
    }
    let simple = cas.simplify(&source)?;
    let simple = if c.degrees() { angles::degree_form(&simple) } else { simple };
    (simple != *value).then_some(simple)
}

#[cfg(test)]
mod tests {
    use super::*;
    use setika_expr::{parse, to_text};

    fn definition(value: &str) -> Definition {
        Definition::plain(None, parse(value).unwrap())
    }

    /// En kjede (`a_1 = a_0 + 1` …) gir ikke en vandring gjennom hele forhistorien for hvert
    /// objekt.
    #[test]
    fn a_long_chain_does_not_walk_all_ancestors_for_each_number() {
        const LENGTH: usize = 100;
        let mut s = crate::session::Session::new();
        crate::test_support::eval(&mut s, "a_0 = 1");
        for k in 1..LENGTH {
            crate::test_support::eval(&mut s, &format!("a_{k} = a_{} + 1", k - 1));
        }
        let c = s.construction();
        assert_eq!(c.len(), LENGTH);
        let cas = SymbolicCas::default();
        ANCESTORS_VISITED.set(0);
        for object in c.objects() {
            crate::object::dto(c, object, &cas);
        }
        // Kvadratisk ville vært rundt 5000, `expand` stopper etter rundt 500.
        let visited = ANCESTORS_VISITED.get();
        assert!(visited < 10 * LENGTH, "{visited} besøk");
    }

    /// Bare definisjonene svaret bygger på, avgjør om det huskes; også gjennom andre.
    #[test]
    fn only_definitions_the_answer_reads_are_part_of_the_question() {
        let cas = SymbolicCas::default();
        let expr = parse("a + 1").unwrap();
        let mut d = Definitions::new();
        d.insert("a".into(), definition("2 b"));
        d.insert("b".into(), definition("3"));
        let run = |d: &Definitions| to_text(&cas.evaluate(CasMode::Exact, &expr, d).unwrap());
        assert_eq!((run(&d), cas.computed()), ("7".into(), 1));
        d.insert("c".into(), definition("100"));
        assert_eq!((run(&d), cas.computed()), ("7".into(), 1));
        d.insert("b".into(), definition("4"));
        assert_eq!((run(&d), cas.computed()), ("9".into(), 2));
        // Begge utgavene huskes.
        d.insert("b".into(), definition("3"));
        assert_eq!((run(&d), cas.computed()), ("7".into(), 2));
        d.remove("b");
        assert_eq!((run(&d), cas.computed()), ("2*b + 1".into(), 3));
    }

    /// Hukommelsen glemmer de eldste svarene, ikke alt, og har plass til alle radene.
    #[test]
    fn the_memory_forgets_the_oldest_answers() {
        let cas = SymbolicCas::default();
        let d = Definitions::new();
        let ask = |n: usize| cas.evaluate(CasMode::Exact, &parse(&format!("{n} + 1")).unwrap(), &d);
        (0..=CACHE).for_each(|n| _ = ask(n));
        let before = cas.computed();
        ask(CACHE).unwrap();
        ask(CACHE - 100).unwrap();
        assert_eq!(cas.computed(), before);
        ask(0).unwrap();
        assert_eq!(cas.computed(), before + 1);
        let rows = CACHE;
        cas.make_room(rows);
        (0..2 * CACHE).for_each(|n| _ = ask(n));
        let before = cas.computed();
        (0..2 * CACHE).for_each(|n| _ = ask(n));
        assert_eq!(cas.computed(), before);
    }

    #[test]
    fn answers_depend_on_definitions() {
        let cas = SymbolicCas::default();
        let expr = parse("a + 1").unwrap();
        let mut definitions = Definitions::new();
        let run = |d: &Definitions| to_text(&cas.evaluate(CasMode::Exact, &expr, d).unwrap());
        assert_eq!(run(&definitions), "a + 1");
        definitions.insert("a".into(), Definition::plain(None, parse("2").unwrap()));
        assert_eq!(run(&definitions), "3");
    }
}
