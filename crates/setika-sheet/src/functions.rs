//! Regnearkfunksjonene og miljøet formler evalueres i.

use setika_expr::msg;
use std::cell::RefCell;
use std::collections::BTreeMap;

use setika_expr::commands::{self, Op, Owner};
use setika_expr::{
    BinaryOp, BindVar, Env, EvalError, Expr, RelOp, UnaryOp, eval_f64, is_remainder,
};

use crate::aggregate::{Aggregates, Collected, Gathered, Ordered, Spread, Totals};
use crate::error::CellError;
use crate::formula::range_of;
use crate::number::parse_percent;
use crate::refs::{CellRange, CellRef};
use crate::scan::RANGE;
use crate::sheet::{Sheet, Value};
use crate::statistics::{Comparison, approx};
use setika_num::exact::{self, Exact};

/// Likhet, skrevet om fra `=`.
pub(crate) const EQUALS: &str = "CellEquals";

use setika_expr::commands::SheetOp as Function;

/// Navnet parseren skal få, for et navn brukeren skrev (uavhengig av store og små bokstaver).
/// Navnene står i kommandoregisteret ([`setika_expr::commands`]).
pub(crate) fn canonical(written: &str) -> Option<&'static str> {
    match commands::find_any_case(Owner::Sheet, written)?.op {
        Op::Sheet(function) => Some(function.expression_name()),
        _ => None,
    }
}

/// Navnene en formel godtar (uavhengig av store og små bokstaver), for kommandohjelpen.
pub fn function_names() -> impl Iterator<Item = &'static str> {
    commands::names(Owner::Sheet)
}

pub(crate) fn is_function(name: &str) -> bool {
    function(name).is_some()
}

/// Regnearkfunksjonen med dette navnet i uttrykket. `If` regnes ut av den felles evaluatoren.
pub(crate) fn function(name: &str) -> Option<Function> {
    commands::of(Owner::Sheet).find_map(|row| match row.op {
        Op::Sheet(f) if f != Function::If && f.expression_name() == name => Some(f),
        _ => None,
    })
}

/// Må uttrykket regnes ut i arket? Det har en celle, eller en funksjon bare arket har.
fn uses_sheet(expr: &Expr) -> bool {
    match expr {
        Expr::Symbol(s) => CellRef::from_symbol(s).is_some(),
        Expr::Call { name, .. } if name == EQUALS || is_function(name) => true,
        _ => expr.children().into_iter().any(uses_sheet),
    }
}

fn truth(b: bool) -> f64 {
    if b { 1.0 } else { 0.0 }
}

/// En side av en sammenlikning.
enum Operand {
    Number(f64),
    Text(String),
}

fn equal(a: &Operand, b: &Operand) -> bool {
    match (a, b) {
        (Operand::Number(a), Operand::Number(b)) => approx(*a, *b),
        (Operand::Text(a), Operand::Text(b)) => a.to_lowercase() == b.to_lowercase(),
        _ => false,
    }
}

/// Miljøet en formel evalueres i. [`Env`] kan ikke bære cellefeil, så den første feilen
/// huskes her og må leses etter evalueringen.
pub(crate) struct Scope<'a> {
    pub sheet: &'a Sheet,
    pub external: &'a dyn Env,
    /// Det andre formler i samme omregning har lest av områder.
    shared: Option<&'a RefCell<Aggregates>>,
    error: RefCell<Option<CellError>>,
}

impl<'a> Scope<'a> {
    pub fn new(sheet: &'a Sheet, external: &'a dyn Env) -> Self {
        Scope { sheet, external, shared: None, error: RefCell::new(None) }
    }

    /// Del det som leses av områder, med formlene som bruker samme `shared`. Bare for formler
    /// der alle cellene i områdene er ferdig utregnet.
    pub fn sharing(self, shared: &'a RefCell<Aggregates>) -> Self {
        Scope { shared: Some(shared), ..self }
    }

    fn fail(&self, e: CellError) -> f64 {
        self.error.borrow_mut().get_or_insert(e);
        f64::NAN
    }

    fn failed(&self) -> Option<CellError> {
        self.error.borrow().clone()
    }

    fn cell_number(&self, c: CellRef) -> f64 {
        match self.sheet.value(c) {
            Value::Empty => 0.0,
            Value::Number(v) => *v,
            Value::Text(_) | Value::Interval(..) => {
                self.fail(CellError::Value(msg!("cell.containsText", cell = c.to_string())))
            }
            Value::Error(e) => self.fail(e.clone()),
        }
    }

    /// Verdien en formel viser.
    pub fn value(&self, expr: &Expr) -> Value {
        let result = self.top(expr);
        match self.failed() {
            Some(e) => Value::Error(e),
            None => result,
        }
    }

    /// Øverst i en formel kan resultatet også være tekst.
    fn top(&self, expr: &Expr) -> Value {
        match expr {
            Expr::Text(t) => return Value::Text(t.clone()),
            Expr::Symbol(s) => {
                if let Some(c) = CellRef::from_symbol(s) {
                    return match self.sheet.value(c) {
                        Value::Empty => Value::Number(0.0),
                        v => v.clone(),
                    };
                }
            }
            Expr::Call { name, args } if name == "If" && args.len() >= 2 => {
                return self.branch(args);
            }
            _ => {}
        }
        match eval_f64(expr, self) {
            Err(e) => Value::Error(eval_error(e)),
            Ok(v) if v.is_finite() => Value::Number(v + 0.0),
            Ok(_) => Value::Error(self.undefined(expr)),
        }
    }

    /// Hvorfor `expr` ikke ble et tall.
    fn undefined(&self, expr: &Expr) -> CellError {
        match self.failed() {
            Some(e) => e,
            None if self.divides_by_zero(expr) => CellError::DivZero,
            None => CellError::Num,
        }
    }

    /// `Hvis(b1; v1; b2; v2; …; ellers)` øverst i en formel, der grenene også kan være tekst.
    fn branch(&self, args: &[Expr]) -> Value {
        let (pairs, rest) = args.as_chunks::<2>();
        for [test, value] in pairs {
            match eval_f64(test, self) {
                Err(e) => return Value::Error(eval_error(e)),
                Ok(c) if c.is_nan() => return Value::Error(self.undefined(test)),
                Ok(c) if c != 0.0 => return self.top(value),
                Ok(_) => {}
            }
        }
        rest.first().map_or(Value::Empty, |e| self.top(e))
    }

    fn divides_by_zero(&self, expr: &Expr) -> bool {
        use setika_expr::BinaryOp;
        let zero = |e: &Expr| eval_f64(e, self).is_ok_and(|v| v == 0.0);
        let here = match expr {
            Expr::Binary { op: BinaryOp::Div, rhs, .. } => zero(rhs),
            Expr::Binary { op: BinaryOp::Pow, lhs, rhs } => {
                zero(lhs) && eval_f64(rhs, self).is_ok_and(|v| v < 0.0)
            }
            Expr::Call { name, args } if name == "mod" => args.get(1).is_some_and(zero),
            Expr::Call { name, .. } if name == RANGE => false,
            _ => false,
        };
        here || expr.children().into_iter().any(|c| self.divides_by_zero(c))
    }

    fn operand(&self, expr: &Expr) -> Result<Operand, EvalError> {
        Ok(match expr {
            Expr::Text(t) => Operand::Text(t.clone()),
            Expr::Symbol(s) => match CellRef::from_symbol(s).map(|c| self.sheet.value(c)) {
                Some(Value::Text(t)) => Operand::Text(t.clone()),
                _ => Operand::Number(eval_f64(expr, self)?),
            },
            _ => Operand::Number(eval_f64(expr, self)?),
        })
    }

    fn equals(&self, args: &[Expr]) -> Result<f64, EvalError> {
        let [a, b] = args else {
            return Err(EvalError::Arity("=".into()));
        };
        let empty = |e: &Expr| matches!(e, Expr::Symbol(s) if CellRef::from_symbol(s).is_some_and(|c| *self.sheet.value(c) == Value::Empty));
        let blank = |o: &Operand| matches!(o, Operand::Text(t) if t.is_empty());
        let (empty_a, empty_b) = (empty(a), empty(b));
        let (a, b) = (self.operand(a)?, self.operand(b)?);
        // En tom celle er lik både 0 og den tomme teksten.
        if (empty_a && blank(&b)) || (blank(&a) && empty_b) {
            return Ok(1.0);
        }
        let unknown = |o: &Operand| matches!(o, Operand::Number(v) if v.is_nan());
        if unknown(&a) || unknown(&b) {
            return Ok(f64::NAN);
        }
        Ok(truth(equal(&a, &b)))
    }

    /// Les et område inn i `out`, delt med de andre formlene i omregningen når det går. Gir
    /// feilen i den første feilcellen.
    fn read<T: Gathered>(&self, range: CellRange, out: &mut Collected<T>) -> Option<CellError> {
        match self.shared {
            Some(shared) => shared.borrow_mut().collect(self.sheet, range, out),
            None => Aggregates::default().collect(self.sheet, range, out),
        }
    }

    /// Verdiene i argumentene. Tomme celler hoppes over. Med `strict` gir en feilcelle feil,
    /// ellers hoppes den også over.
    fn gather<T: Gathered>(
        &self,
        args: &[Expr],
        strict: bool,
        out: &mut Collected<T>,
    ) -> Result<(), EvalError> {
        for arg in args {
            if let Some(range) = range_argument(arg) {
                if let Some(e) = self.read(range, out).filter(|_| strict) {
                    self.fail(e);
                }
                continue;
            }
            match arg {
                Expr::List(items) => self.gather(items, strict, out)?,
                Expr::Text(_) => {}
                _ => {
                    let v = eval_f64(arg, self)?;
                    if v.is_finite() {
                        out.loose.take(&Value::Number(v));
                    } else if strict {
                        self.fail(self.undefined(arg));
                    }
                }
            }
        }
        Ok(())
    }

    fn apply(&self, f: Function, name: &str, args: &[Expr]) -> Result<f64, EvalError> {
        if f == Function::CountIf {
            return self.count_if(name, args);
        }
        if args.is_empty() {
            return Err(EvalError::Arity(name.into()));
        }
        match f {
            // Alle vilkårene regnes ut, som i Excel, så en feil i ett av dem alltid vises.
            Function::And | Function::Or => {
                let mut result = f == Function::And;
                for arg in args {
                    let n = eval_f64(arg, self)?;
                    if !n.is_finite() {
                        return Ok(f64::NAN);
                    }
                    if (n != 0.) != (f == Function::And) {
                        result = !(f == Function::And);
                    }
                }
                Ok(truth(result))
            }
            Function::Round => {
                let n = eval_f64(&args[0], self)?;
                let places = match args {
                    [_] => 0.,
                    [_, d] => eval_f64(d, self)?,
                    _ => return Err(EvalError::Arity(name.into())),
                };
                if places.fract() != 0. || places.abs() > 308. {
                    return Ok(f64::NAN);
                }
                if places >= 0. {
                    return Ok(setika_expr::format::round_decimals_text(n, places as usize)
                        .parse()
                        .unwrap_or(f64::NAN));
                }
                let factor = 10f64.powi(places as i32);
                Ok((n * factor).round() / factor)
            }
            Function::SumProduct => self.sum_product(name, args),
            Function::Median | Function::Quartile1 | Function::Quartile3 => self.ranked(f, args),
            Function::Mode => self.mode(args),
            Function::Stdev
            | Function::StdevSample
            | Function::Variance
            | Function::VarianceSample => self.spread(f, args),
            _ => self.totals(f, args),
        }
    }

    fn no_numbers(&self) -> f64 {
        self.fail(CellError::Value(msg!("cell.noNumbers")))
    }

    fn too_few_numbers(&self) -> f64 {
        self.fail(CellError::DivZero)
    }

    /// Sum, antall, snitt, minste eller største verdi, eller variasjonsbredden.
    fn totals(&self, f: Function, args: &[Expr]) -> Result<f64, EvalError> {
        let mut found = Collected::<Totals>::default();
        // Antall hopper over feilceller; de andre arver feilen.
        self.gather(args, f != Function::Count, &mut found)?;
        if self.failed().is_some() {
            return Ok(f64::NAN);
        }
        let mut all = found.loose;
        found.stretches.iter().for_each(|s| all.merge(&s.data));
        let empty = all.count == 0;
        // Summen er nøyaktig, men tallene er avrundet: `Sum(0.7; -0.6; -0.1)` er 0.
        let largest = all.max.abs().max(all.min.abs());
        let cancelled = is_remainder(all.sum.value(), largest);
        Ok(match f {
            Function::Sum | Function::Mean if cancelled && !empty => 0.0,
            Function::Sum => all.sum.value(),
            Function::Count => all.count as f64,
            Function::Mean if empty => self.too_few_numbers(),
            Function::Mean => all.sum.divided(all.count),
            _ if empty => self.no_numbers(),
            Function::Min => all.min,
            Function::Max => all.max,
            Function::Range if (all.max - all.min).is_infinite() => self.fail(CellError::Num),
            Function::Range => all.max - all.min,
            _ => unreachable!("håndtert i apply"),
        })
    }

    /// `SummerProdukt(A1:A5; B1:B5)`: summen av produktene av tilsvarende celler. Områdene må ha
    /// samme form. En tom celle og en tekst teller som 0, som `Summer` hopper over dem, men
    /// posisjonene beholdes, så en tom celle ikke forskyver vektene. En feilcelle gir feil.
    fn sum_product(&self, name: &str, args: &[Expr]) -> Result<f64, EvalError> {
        if args.len() < 2 {
            return Err(EvalError::Arity(name.into()));
        }
        let mut ranges = Vec::with_capacity(args.len());
        for arg in args {
            let Some(range) = range_argument(arg) else {
                return Ok(self.fail(CellError::Value(msg!("cell.sumProductArea"))));
            };
            ranges.push(range);
        }
        let shape = |r: CellRange| (r.width(), r.height());
        if let Some(other) = ranges.iter().find(|r| shape(**r) != shape(ranges[0])) {
            return Ok(self.fail(CellError::Value(msg!(
                "cell.sumProductShape",
                first = ranges[0].to_string(),
                second = other.to_string()
            ))));
        }
        let width = u32::from(ranges[0].width());
        // Bare celler med et tall i alle områdene gir et ledd som ikke er 0.
        let mut products: Option<BTreeMap<u32, Vec<f64>>> = None;
        for range in ranges {
            let mut numbers = BTreeMap::new();
            self.sheet.for_each_cell(range, |c, v| match v {
                Value::Number(n) => {
                    let row = u32::from(c.row() - range.start().row());
                    let col = u32::from(c.col() - range.start().col());
                    numbers.insert(row * width + col, *n);
                }
                Value::Error(e) => _ = self.fail(e.clone()),
                _ => {}
            });
            products = Some(match products {
                None => numbers.into_iter().map(|(at, n)| (at, vec![n])).collect(),
                Some(mut so_far) => {
                    so_far.retain(|at, factors| {
                        numbers.get(at).is_some_and(|n| {
                            factors.push(*n);
                            true
                        })
                    });
                    so_far
                }
            });
        }
        if self.failed().is_some() {
            return Ok(f64::NAN);
        }
        // Produktene regnes nøyaktig, så `100000001·100000001 − 100000000·100000002` er 1 (E56 F1).
        let mut sum = Exact::default();
        for factors in products.into_iter().flat_map(BTreeMap::into_values) {
            if factors.iter().product::<f64>().is_infinite() {
                return Ok(self.fail(CellError::Num));
            }
            sum.add_product(&factors);
        }
        Ok(sum.value())
    }

    /// Varians og standardavvik.
    fn spread(&self, f: Function, args: &[Expr]) -> Result<f64, EvalError> {
        let mut found = Collected::<Spread>::default();
        self.gather(args, true, &mut found)?;
        if self.failed().is_some() {
            return Ok(f64::NAN);
        }
        let mut all = found.loose;
        found.stretches.iter().for_each(|s| all.merge(&s.data));
        let sample = matches!(f, Function::StdevSample | Function::VarianceSample);
        let n = all.count;
        if n < 1 + u64::from(sample) {
            return Ok(self.too_few_numbers());
        }
        let divisor = n - u64::from(sample);
        Ok(match f {
            Function::Stdev | Function::StdevSample => {
                exact::deviation(&all.sum, &all.squares, n, divisor)
            }
            _ => exact::variance(&all.sum, &all.squares, n, divisor),
        })
    }

    /// Median og kvartiler.
    fn ranked(&self, f: Function, args: &[Expr]) -> Result<f64, EvalError> {
        let mut found = Collected::<Ordered>::default();
        self.gather(args, true, &mut found)?;
        if self.failed().is_some() {
            return Ok(f64::NAN);
        }
        let numbers = found.sorted();
        if numbers.count == 0 {
            return Ok(self.no_numbers());
        }
        Ok(match f {
            Function::Median => numbers.median(),
            Function::Quartile1 => numbers.quartiles().0,
            _ => numbers.quartiles().1,
        })
    }

    /// Typetallet, med samme regel som `Typetall` i CAS ([`setika_num::mode_groups`]): flere
    /// verdier som forekommer like ofte og oftest, er alle typetall, og forekommer alle verdiene
    /// like ofte, er det ikke noe typetall. Tallene leses i celle- og argumentrekkefølge, som
    /// leddene i en CAS-liste. En celle viser ett tall, så de to tilfellene blir feil som sier hva
    /// eleven kan gjøre (E62 (1), sporets valg; se `docs/inntasting.md`).
    fn mode(&self, args: &[Expr]) -> Result<f64, EvalError> {
        let mut values = Vec::new();
        self.in_order(args, &mut values)?;
        if self.failed().is_some() {
            return Ok(f64::NAN);
        }
        if values.is_empty() {
            return Ok(self.no_numbers());
        }
        let modes: Vec<f64> =
            setika_num::mode_groups(&values).into_iter().map(|i| values[i]).collect();
        Ok(match modes.as_slice() {
            [] => self.fail(CellError::Value(msg!("cell.noMode"))),
            [one] => *one,
            several => {
                let values: Vec<String> = several.iter().map(f64::to_string).collect();
                self.fail(CellError::Value(msg!("cell.severalModes", values = values.join(", "))))
            }
        })
    }

    /// Tallene i argumentene i rekkefølgen de står, som [`Self::gather`] leser dem: tekst og tomme
    /// celler hoppes over, og en feilcelle eller et tall som ikke er endelig, gir feil.
    fn in_order(&self, args: &[Expr], out: &mut Vec<f64>) -> Result<(), EvalError> {
        for arg in args {
            if let Some(range) = range_argument(arg) {
                self.sheet.for_each_value(range, |v| match v {
                    Value::Number(n) => out.push(*n),
                    Value::Error(e) => _ = self.fail(e.clone()),
                    _ => {}
                });
                continue;
            }
            match arg {
                Expr::List(items) => self.in_order(items, out)?,
                Expr::Text(_) => {}
                _ => {
                    let v = eval_f64(arg, self)?;
                    if v.is_finite() {
                        out.push(v);
                    } else {
                        self.fail(self.undefined(arg));
                    }
                }
            }
        }
        Ok(())
    }

    /// Det `AntallHvis` teller i: tall og tekst i et område, ellers tallene i uttrykket.
    fn counted(&self, target: &Expr) -> Result<Collected<Ordered>, EvalError> {
        let mut found = Collected::<Ordered>::default();
        match range_argument(target) {
            // Feilceller telles ikke.
            Some(range) => _ = self.read(range, &mut found),
            None => self.counted_in_order(target, &mut found.loose.numbers)?,
        }
        Ok(found)
    }

    /// Tallene `AntallHvis` teller i, i rekkefølge.
    fn counted_in_order(&self, target: &Expr, out: &mut Vec<f64>) -> Result<(), EvalError> {
        if let Some(range) = range_argument(target) {
            self.sheet.for_each_value(range, |v| out.extend(v.number()));
            return Ok(());
        }
        match target {
            Expr::List(items) => {
                for item in items {
                    match range_argument(item) {
                        Some(range) => self.sheet.for_each_value(range, |v| match v {
                            Value::Number(v) => out.push(*v),
                            Value::Error(e) => _ = self.fail(e.clone()),
                            _ => {}
                        }),
                        None => self.counted_in_order(item, out)?,
                    }
                }
            }
            Expr::Text(_) => {}
            _ => {
                let v = eval_f64(target, self)?;
                if v.is_finite() {
                    out.push(v);
                } else {
                    self.fail(self.undefined(target));
                }
            }
        }
        Ok(())
    }

    fn count_if(&self, name: &str, args: &[Expr]) -> Result<f64, EvalError> {
        let [target, criterion] = args else {
            return Err(EvalError::Arity(name.into()));
        };
        if criterion.free_symbols().contains("x") {
            return self.count_where(target, criterion);
        }
        let found = self.counted(target)?;
        // Cellene i et område som ikke er like, er alle de andre: også tomme celler, tekst og
        // feilceller, som i Excel.
        let area = range_argument(target);
        let others = |equal: usize| match area {
            Some(range) => usize::from(range.width()) * usize::from(range.height()) - equal,
            None => found.number_count() + found.text_count() - equal,
        };
        let (comparison, wanted) = match self.operand(criterion)? {
            Operand::Text(t) => {
                let (comparison, rest) = split_criterion(&t);
                // `""` er tomme celler og celler med en tom tekst, `"="` bare de tomme, og `"<>"`
                // de som ikke er tomme.
                if rest.is_empty()
                    && matches!(comparison, Comparison::Equal | Comparison::Unequal)
                    && let Some(range) = area
                {
                    let mut filled = 0usize;
                    self.sheet.for_each_value(range, |v| filled += usize::from(*v != Value::Empty));
                    let blank = others(filled);
                    let empty_text = if t.is_empty() { found.count_text("") } else { 0 };
                    let count =
                        if comparison == Comparison::Equal { blank + empty_text } else { filled };
                    return Ok(count as f64);
                }
                // `">50%"` er 0.5, slik en celle med 50% er (E44 (1)).
                match parse_percent(rest) {
                    Some(v) => (comparison, Operand::Number(v)),
                    None if matches!(comparison, Comparison::Equal | Comparison::Unequal) => {
                        (comparison, Operand::Text(rest.to_owned()))
                    }
                    None => {
                        return Ok(self.fail(CellError::Value(msg!("cell.criterion", text = &t))));
                    }
                }
            }
            Operand::Number(v) if v.is_nan() => {
                return Ok(self.fail(self.undefined(criterion)));
            }
            number => (Comparison::Equal, number),
        };
        let count = match wanted {
            // Tekst er aldri lik et tall.
            Operand::Number(v) if comparison == Comparison::Unequal => {
                others(found.count_numbers(Comparison::Equal, v))
            }
            Operand::Number(v) => found.count_numbers(comparison, v),
            Operand::Text(t) => {
                let equal = found.count_text(&t.to_lowercase());
                match comparison {
                    Comparison::Unequal => others(equal),
                    _ => equal,
                }
            }
        };
        Ok(count as f64)
    }

    /// `AntallHvis` med et vilkår i `x`. En sammenlikning av `x` med noe annet regnes ut én gang
    /// og slås opp; andre vilkår prøves for hvert tall.
    fn count_where(&self, target: &Expr, criterion: &Expr) -> Result<f64, EvalError> {
        if let Some((comparison, other)) = comparison_with_x(criterion) {
            let found = self.counted(target)?;
            if found.number_count() == 0 {
                return Ok(0.0);
            }
            let bound = BindVar { name: "x", value: 0.0, parent: self };
            let wanted = eval_f64(other, &bound)?;
            if wanted.is_nan() {
                return Ok(self.fail(self.undefined(other)));
            }
            return Ok(found.count_numbers(comparison, wanted) as f64);
        }
        let mut numbers = Vec::new();
        self.counted_in_order(target, &mut numbers)?;
        let mut count = 0usize;
        for v in numbers {
            let bound = BindVar { name: "x", value: v, parent: self };
            let holds = criterion_truth(criterion, &bound)?;
            count += usize::from(!holds.is_nan() && holds != 0.0);
        }
        Ok(count as f64)
    }
}

/// Sannhetsverdien (1, 0 eller NaN for ukjent) til et vilkår i `x`. En sammenlikning av `x` med
/// noe annet bruker [`Comparison::holds`], som `x<=0.3` alene, så et sammensatt vilkår som
/// `(x>0.3)&&(x<=0.6)` ikke teller en verdi to ganger eller ingen ganger. Resten regnes ut som
/// vanlige formler.
fn criterion_truth(criterion: &Expr, env: &BindVar<'_>) -> Result<f64, EvalError> {
    let not = |v: f64| if v.is_nan() { v } else { f64::from(v == 0.0) };
    // Usant så snart én side er usann, selv om den andre er ukjent.
    let and = |a: f64, b: f64| {
        if a == 0.0 || b == 0.0 {
            0.0
        } else if a.is_nan() || b.is_nan() {
            f64::NAN
        } else {
            1.0
        }
    };
    match criterion {
        Expr::Binary { op: BinaryOp::And, lhs, rhs } => {
            Ok(and(criterion_truth(lhs, env)?, criterion_truth(rhs, env)?))
        }
        Expr::Binary { op: BinaryOp::Or, lhs, rhs } => {
            Ok(not(and(not(criterion_truth(lhs, env)?), not(criterion_truth(rhs, env)?))))
        }
        Expr::Unary { op: UnaryOp::Not, expr } if comparison_with_x(criterion).is_none() => {
            Ok(not(criterion_truth(expr, env)?))
        }
        _ => {
            let Some((comparison, other)) = comparison_with_x(criterion) else {
                return eval_f64(criterion, env);
            };
            let wanted = eval_f64(other, env)?;
            Ok(if wanted.is_nan() || env.value.is_nan() {
                f64::NAN
            } else {
                f64::from(comparison.holds(env.value, wanted))
            })
        }
    }
}

/// `x ∘ a` eller `a ∘ x`, der `a` ikke avhenger av `x`.
pub(crate) fn comparison_with_x(criterion: &Expr) -> Option<(Comparison, &Expr)> {
    let (comparison, lhs, rhs) = match criterion {
        Expr::Relation { op, lhs, rhs } => {
            let comparison = match op {
                RelOp::Lt => Comparison::Less,
                RelOp::Le => Comparison::LessOrEqual,
                RelOp::Gt => Comparison::Greater,
                RelOp::Ge => Comparison::GreaterOrEqual,
                RelOp::Ne => return None,
            };
            (comparison, &**lhs, &**rhs)
        }
        Expr::Call { name, args } if name == EQUALS => {
            let [a, b] = &args[..] else { return None };
            (Comparison::Equal, a, b)
        }
        // `x != a` er skrevet om til «ikke lik».
        Expr::Unary { op: UnaryOp::Not, expr } => {
            let (comparison, other) = comparison_with_x(expr)?;
            return (comparison == Comparison::Equal && matches!(&**expr, Expr::Call { .. }))
                .then_some((Comparison::Unequal, other));
        }
        _ => return None,
    };
    let is_x = |e: &Expr| matches!(e, Expr::Symbol(s) if s == "x");
    if is_x(lhs) && !rhs.mentions("x") {
        Some((comparison, rhs))
    } else if is_x(rhs) && !lhs.mentions("x") {
        Some((comparison.mirrored(), lhs))
    } else {
        None
    }
}

/// Området et argument viser til: `A1:B5` eller én celle.
pub(crate) fn range_argument(arg: &Expr) -> Option<CellRange> {
    match arg {
        Expr::Call { name, args } if name == RANGE => range_of(args),
        Expr::Symbol(s) => CellRef::from_symbol(s).map(CellRange::single),
        _ => None,
    }
}

/// Del `">=4"` i sammenlikning og verdi. Mellomrommet ved siden av tegnet hører ikke med
/// (`"≠ ja"`), men ellers er det en del av teksten, som i Excel: `" "` er ikke den tomme teksten.
pub(crate) fn split_criterion(s: &str) -> (Comparison, &str) {
    use Comparison::*;
    const OPERATORS: &[(&str, Comparison)] = &[
        (">=", GreaterOrEqual),
        ("<=", LessOrEqual),
        ("<>", Unequal),
        ("!=", Unequal),
        ("≥", GreaterOrEqual),
        ("≤", LessOrEqual),
        ("≠", Unequal),
        (">", Greater),
        ("<", Less),
        ("=", Equal),
    ];
    OPERATORS
        .iter()
        .find_map(|(written, c)| s.trim_start().strip_prefix(written).map(|rest| (*c, rest)))
        .map(|(c, rest)| (c, if rest.trim().is_empty() { rest } else { rest.trim() }))
        .unwrap_or((Equal, s))
}

pub(crate) fn eval_error(e: EvalError) -> CellError {
    match e {
        EvalError::UnknownFunction(name) => {
            CellError::Name(msg!("cell.unknownFunction", name = name))
        }
        EvalError::UnknownSymbol(_) => CellError::Name(e.message()),
        EvalError::Arity(_) | EvalError::NotNumeric | EvalError::Cross => {
            CellError::Value(e.message())
        }
    }
}

impl Env for Scope<'_> {
    fn var(&self, name: &str) -> Option<f64> {
        match CellRef::from_symbol(name) {
            Some(c) => Some(self.cell_number(c)),
            None => self.external.var(name),
        }
    }

    fn call(&self, name: &str, args: &[f64]) -> Option<f64> {
        // Hit kommer likheter inne i et vilkår i `x`, se `BindVar::call_expr`.
        match (name, args) {
            (EQUALS, [a, b]) if a.is_nan() || b.is_nan() => Some(f64::NAN),
            (EQUALS, [a, b]) => Some(truth(approx(*a, *b))),
            _ => self.external.call(name, args),
        }
    }

    fn call_expr(&self, name: &str, args: &[Expr]) -> Option<Result<f64, EvalError>> {
        if name == RANGE {
            return range_of(args).map(|r| {
                Ok(if r.start() == r.end() {
                    self.cell_number(r.start())
                } else {
                    // Området følger med, så forklaringen om et ukjent kall kan se om det var
                    // dette området som ble regnet (E56 F3).
                    self.fail(CellError::Value(msg!(
                        "cell.rangeOutsideFunction",
                        range = r.to_string()
                    )))
                })
            });
        }
        if name == EQUALS {
            return Some(self.equals(args));
        }
        // Objektfunksjoner i appen har forrang når argumentene ikke er arkets egne.
        if !args.iter().any(uses_sheet)
            && let Some(r) = self.external.call_expr(name, args)
        {
            return Some(r);
        }
        function(name).map(|f| self.apply(f, name, args))
    }

    fn degrees(&self) -> bool {
        self.external.degrees()
    }

    fn strict(&self) -> bool {
        true
    }
}
