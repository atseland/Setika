//! Formler skrevet slik Excel leser dem, fra uttrykket arket regner med.
//!
//! Teksten eleven skrev, kan ikke brukes: `2A1` og `√(A1)` finnes ikke i Excel, `2^3^2` regnes fra
//! venstre der, og i `-A1^2` hører minustegnet til `A1`. Formelen skrives derfor fra treet, med
//! parenteser etter Excels regler. Det som ikke har en tro oversettelse, gir `None`.

use std::collections::{BTreeMap, VecDeque};

use setika_expr::commands::SheetOp;
use setika_expr::{BinaryOp, Constant, EmptyEnv, Expr, Number, RelOp, UnaryOp, eval_f64};

use crate::functions::{self, EQUALS, Scope};
use crate::refs::{CellRange, CellRef};
use crate::scan::{self, Piece, RANGE};
use crate::sheet::Sheet;
use crate::statistics::Comparison;

/// Det meste Excel godtar: tegn i en formel, tegn i en tekst i en formel og argumenter i et kall.
/// En fil med mer åpnes som ødelagt.
const MAX_FORMULA: usize = 8192;
const MAX_TEXT: usize = 255;
const MAX_ARGUMENTS: usize = 255;

/// Hvor sterkt det ytterste i en skrevet del binder i Excel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Binding {
    Comparison,
    Sum,
    /// Minustegn foran. Uten parentes bare først i et uttrykk (`-A1*2`).
    Negative,
    Product,
    Power,
    Atom,
}

type Written = (String, Binding);

impl Sheet {
    /// Formelen i cellen slik den skal stå i en Excel-fil, uten `=`. `None` når cellen ikke har en
    /// formel, eller når Excel ikke kan regne det samme.
    pub fn excel_formula(&self, c: CellRef) -> Option<String> {
        let formula = self.formula(c)?;
        let mut references = BTreeMap::<_, VecDeque<String>>::new();
        for piece in scan::closed(&formula.pieces) {
            let (cells, written) = match piece {
                Piece::Ref(r) => (CellRange::single(r.cell), r.to_string()),
                Piece::Range(a, b) => (CellRange::new(a.cell, b.cell), format!("{a}:{b}")),
                _ => continue,
            };
            references.entry(cells).or_default().push_back(written);
        }
        let mut writer = Writer { scope: Scope::new(self, &EmptyEnv), references };
        let (written, _) = writer.value(formula.expr.as_ref().ok()?)?;
        (written.chars().count() < MAX_FORMULA).then_some(written)
    }
}

struct Writer<'a> {
    scope: Scope<'a>,
    /// Referansene slik de står i formelen, med `$`, i rekkefølge for hver celle og hvert område.
    references: BTreeMap<CellRange, VecDeque<String>>,
}

/// Er uttrykket sant eller usant i Excel? I Setika er det tallet 1 eller 0.
fn is_truth(e: &Expr) -> bool {
    match e {
        Expr::Relation { .. }
        | Expr::Unary { op: UnaryOp::Not, .. }
        | Expr::Binary { op: BinaryOp::And | BinaryOp::Or, .. } => true,
        Expr::Call { name, .. } => {
            name == EQUALS || matches!(functions::function(name), Some(SheetOp::And | SheetOp::Or))
        }
        _ => false,
    }
}

/// Begynner uttrykket med en potens når det skrives (`A1^2*3`)? Et minustegn foran ville i Excel
/// hørt til grunntallet.
fn starts_with_power(e: &Expr) -> bool {
    match e {
        Expr::Binary { op: BinaryOp::Pow, .. } => true,
        Expr::Binary { op: BinaryOp::Mul | BinaryOp::Cross | BinaryOp::Div, lhs, .. } => {
            starts_with_power(lhs)
        }
        _ => false,
    }
}

fn call(name: &str, args: &[String]) -> Written {
    (format!("{name}({})", args.join(",")), Binding::Atom)
}

fn quoted(text: &str) -> Option<String> {
    let fits = text.chars().count() <= MAX_TEXT;
    fits.then(|| format!("\"{}\"", text.replace('"', "\"\"")))
}

const fn relation(op: RelOp) -> &'static str {
    match op {
        RelOp::Lt => "<",
        RelOp::Le => "<=",
        RelOp::Gt => ">",
        RelOp::Ge => ">=",
        RelOp::Ne => "<>",
    }
}

impl Writer<'_> {
    /// `e` med parentes når det binder svakere enn `least`.
    fn within(&mut self, e: &Expr, least: Binding) -> Option<String> {
        let (written, binding) = self.expr(e)?;
        Some(if binding < least { format!("({written})") } else { written })
    }

    /// `e` der Excel ville vist eller lest SANN og USANN som noe annet enn 1 og 0: i cellen, som
    /// argument og i en sammenlikning.
    fn value(&mut self, e: &Expr) -> Option<Written> {
        let written = self.expr(e)?;
        Some(match is_truth(e) {
            true => call("IF", &[written.0, "1".into(), "0".into()]),
            false => written,
        })
    }

    fn values(&mut self, args: &[Expr]) -> Option<Vec<String>> {
        args.iter().map(|e| Some(self.value(e)?.0)).collect()
    }

    fn conditions(&mut self, args: &[&Expr]) -> Option<Vec<String>> {
        args.iter().map(|e| Some(self.expr(e)?.0)).collect()
    }

    fn side(&mut self, e: &Expr) -> Option<String> {
        let (written, binding) = self.value(e)?;
        Some(if binding < Binding::Sum { format!("({written})") } else { written })
    }

    fn compared(&mut self, lhs: &Expr, op: &str, rhs: &Expr) -> Option<Written> {
        Some((format!("{}{op}{}", self.side(lhs)?, self.side(rhs)?), Binding::Comparison))
    }

    /// Referansen med låsene eleven skrev. Den siste blir stående, for en dobbel ulikhet
    /// (`1<A1<4`) leser cellen to ganger.
    fn reference(&mut self, cells: CellRange) -> Option<String> {
        let written = self.references.get_mut(&cells)?;
        if written.len() > 1 { written.pop_front() } else { written.front().cloned() }
    }

    fn expr(&mut self, e: &Expr) -> Option<Written> {
        use Binding::{Atom, Negative, Power, Product, Sum};
        Some(match e {
            Expr::Number(Number::Integer(digits)) => (digits.clone(), Atom),
            Expr::Number(n) => (n.to_f64().to_string(), Atom),
            Expr::Constant(Constant::Pi) => ("PI()".into(), Atom),
            Expr::Constant(Constant::E) => ("EXP(1)".into(), Atom),
            Expr::Text(text) => (quoted(text)?, Atom),
            Expr::Symbol(name) => {
                (self.reference(CellRange::single(CellRef::from_symbol(name)?))?, Atom)
            }
            Expr::Unary { op: UnaryOp::Neg, expr } => {
                let least = if starts_with_power(expr) { Atom } else { Product };
                (format!("-{}", self.within(expr, least)?), Negative)
            }
            Expr::Unary { op: UnaryOp::Percent, expr } => {
                (format!("{}%", self.within(expr, Atom)?), Atom)
            }
            Expr::Unary { op: UnaryOp::Not, expr } => match &**expr {
                Expr::Call { name, args } if name == EQUALS && args.len() == 2 => {
                    self.compared(&args[0], "<>", &args[1])?
                }
                other => call("NOT", &self.conditions(&[other])?),
            },
            Expr::Relation { op, lhs, rhs } => self.compared(lhs, relation(*op), rhs)?,
            Expr::Binary { op, lhs, rhs } => match op {
                BinaryOp::Add => {
                    (format!("{}+{}", self.within(lhs, Sum)?, self.within(rhs, Product)?), Sum)
                }
                BinaryOp::Sub => {
                    (format!("{}-{}", self.within(lhs, Sum)?, self.within(rhs, Product)?), Sum)
                }
                BinaryOp::Mul => {
                    let (a, b) = (self.within(lhs, Negative)?, self.within(rhs, Power)?);
                    (format!("{a}*{b}"), Product)
                }
                BinaryOp::Div => {
                    let (a, b) = (self.within(lhs, Negative)?, self.within(rhs, Power)?);
                    (format!("{a}/{b}"), Product)
                }
                BinaryOp::Pow if **lhs == Expr::Constant(Constant::E) => {
                    let exponent = self.value(rhs)?.0;
                    call("EXP", &[exponent])
                }
                BinaryOp::Pow if self.excel_refuses_power(lhs, rhs) => return None,
                BinaryOp::Pow => {
                    (format!("{}^{}", self.within(lhs, Atom)?, self.within(rhs, Atom)?), Power)
                }
                BinaryOp::And | BinaryOp::Or if self.fails(lhs) || self.fails(rhs) => return None,
                BinaryOp::And => call("AND", &self.conditions(&[lhs, rhs])?),
                BinaryOp::Or => call("OR", &self.conditions(&[lhs, rhs])?),
                BinaryOp::Cross => return None,
            },
            Expr::Call { name, args } => self.call(name, args)?,
            _ => return None,
        })
    }

    /// Har uttrykket ikke noe svar nå? `A1=0 eller 1/A1>5` er sann i arket når A1 er 0, for den ene
    /// siden avgjør, mens `OR` regner ut begge og gir en feil.
    fn fails(&self, e: &Expr) -> bool {
        eval_f64(e, &self.scope).is_ok_and(f64::is_nan)
    }

    /// Excel har ikke odde røtter av negative tall som potens (`(-8)^(1/3)`), og ikke `0^0`.
    fn excel_refuses_power(&self, base: &Expr, exponent: &Expr) -> bool {
        let read = |e| eval_f64(e, &self.scope).unwrap_or(f64::NAN);
        let (base, exponent) = (read(base), read(exponent));
        (base < 0.0 && exponent.fract() != 0.0) || (base == 0.0 && exponent == 0.0)
    }

    fn call(&mut self, name: &str, args: &[Expr]) -> Option<Written> {
        if name == RANGE {
            let written = self.reference(crate::formula::range_of(args)?)?;
            return Some((written, Binding::Atom));
        }
        if name == EQUALS {
            let [a, b] = args else { return None };
            return self.compared(a, "=", b);
        }
        if name == "If" {
            return self.branches(args);
        }
        let Some(function) = functions::function(name) else {
            let excel = match (name, args) {
                ("abs", [_]) => "ABS",
                ("sqrt", [_]) => "SQRT",
                ("exp", [_]) => "EXP",
                ("ln", [_]) => "LN",
                ("lg" | "log" | "log10", [_]) => "LOG10",
                ("log", [base, x]) => {
                    let (base, x) = (self.value(base)?.0, self.value(x)?.0);
                    return Some(call("LOG", &[x, base]));
                }
                _ => return None,
            };
            return Some(call(excel, &self.values(args)?));
        };
        let excel = match function {
            SheetOp::And | SheetOp::Or => {
                let args: Vec<&Expr> = args.iter().collect();
                let excel = if function == SheetOp::And { "AND" } else { "OR" };
                return Some(call(excel, &self.conditions(&args)?));
            }
            SheetOp::CountIf => return self.count_if(args),
            SheetOp::Round => {
                let mut args = self.values(args)?;
                if args.len() == 1 {
                    args.push("0".into());
                }
                return Some(call("ROUND", &args));
            }
            SheetOp::Sum => "SUM",
            SheetOp::SumProduct => "SUMPRODUCT",
            SheetOp::Mean => "AVERAGE",
            SheetOp::Median => "MEDIAN",
            SheetOp::Min => "MIN",
            SheetOp::Max => "MAX",
            SheetOp::Count => "COUNT",
            SheetOp::Stdev => "STDEVP",
            SheetOp::StdevSample => "STDEV",
            SheetOp::Variance => "VARP",
            SheetOp::VarianceSample => "VAR",
            // Excels kvartiler og typetall følger andre regler, og variasjonsbredden finnes ikke.
            SheetOp::Quartile1 | SheetOp::Quartile3 | SheetOp::Range | SheetOp::Mode => {
                return None;
            }
            SheetOp::If => return self.branches(args),
        };
        let mut written = Vec::new();
        for arg in args {
            match arg {
                Expr::List(items) => written.extend(self.values(items)?),
                // Setika hopper over teksten, og Excel gir en feil.
                Expr::Text(_) => return None,
                _ => written.push(self.value(arg)?.0),
            }
        }
        (written.len() <= MAX_ARGUMENTS).then(|| call(excel, &written))
    }

    /// `Hvis` med flere vilkår: hvert ekstra par blir en `IF` i ellers-grenen.
    fn branches(&mut self, args: &[Expr]) -> Option<Written> {
        let (first, rest) = args.split_at_checked(2)?;
        let mut written = vec![self.expr(&first[0])?.0, self.value(&first[1])?.0];
        match rest {
            [] => {}
            [otherwise] => written.push(self.value(otherwise)?.0),
            _ => written.push(self.branches(rest)?.0),
        }
        Some(call("IF", &written))
    }

    /// `AntallHvis` med et vilkår som tekst, tall eller celle blir `COUNTIF`, og sammenlikninger
    /// av `x` blir `COUNTIFS` når det er flere. `x≠3` gjelder bare tall, mens Excels `<>` også
    /// teller tekst og tomme celler, så den kan ikke skrives.
    fn count_if(&mut self, args: &[Expr]) -> Option<Written> {
        let [target, criterion] = args else { return None };
        functions::range_argument(target)?;
        let range = self.expr(target)?.0;
        if criterion.mentions("x") {
            let mut conditions = Vec::new();
            // Et annet vilkår som krever et tall, tar bort teksten og de tomme cellene.
            if self.conditions_on_x(criterion, &mut conditions)? {
                return None;
            }
            let name = if conditions.len() == 1 { "COUNTIF" } else { "COUNTIFS" };
            let args: Vec<String> =
                conditions.into_iter().flat_map(|condition| [range.clone(), condition]).collect();
            return Some(call(name, &args));
        }
        let criterion = match criterion {
            Expr::Text(text) => {
                let (comparison, rest) = functions::split_criterion(text);
                match crate::number::parse_percent(rest) {
                    Some(v) => criterion_text(comparison, Err(v)),
                    None if rest.is_empty() => quoted(text.trim_start())?,
                    // `*`, `?` og `~` er jokertegn i Excel.
                    None => {
                        let literal: String = rest
                            .chars()
                            .flat_map(|c| {
                                matches!(c, '*' | '?' | '~').then_some('~').into_iter().chain([c])
                            })
                            .collect();
                        match comparison {
                            Comparison::Equal => quoted(&format!("={literal}"))?,
                            Comparison::Unequal => quoted(&format!("<>{literal}"))?,
                            _ => return None,
                        }
                    }
                }
            }
            _ => self.value(criterion)?.0,
        };
        Some(call("COUNTIF", &[range, criterion]))
    }

    /// Vilkårene i `criterion`, og om alle er `≠`.
    fn conditions_on_x(&mut self, criterion: &Expr, out: &mut Vec<String>) -> Option<bool> {
        if let Expr::Binary { op: BinaryOp::And, lhs, rhs } = criterion {
            let (a, b) = (self.conditions_on_x(lhs, out)?, self.conditions_on_x(rhs, out)?);
            return Some(a && b);
        }
        let (comparison, other) = functions::comparison_with_x(criterion)?;
        let number = match other {
            Expr::Number(n) => Err(n.to_f64()),
            _ => Ok(self.side(other)?),
        };
        out.push(criterion_text(comparison, number));
        Some(comparison == Comparison::Unequal)
    }
}

/// Vilkåret Excel får: `">2"`, `">"&2.5` eller `">"&B1`. Et desimaltall settes sammen med
/// tegnet av Excel selv, for i teksten måtte det stått med desimaltegnet til leseren.
fn criterion_text(comparison: Comparison, wanted: Result<String, f64>) -> String {
    let sign = match comparison {
        Comparison::Equal => "=",
        Comparison::Less => "<",
        Comparison::LessOrEqual => "<=",
        Comparison::Greater => ">",
        Comparison::GreaterOrEqual => ">=",
        Comparison::Unequal => "<>",
    };
    match wanted {
        Err(v) if v.fract() == 0.0 => format!("\"{sign}{v}\""),
        Err(v) => format!("\"{sign}\"&{v}"),
        Ok(written) => format!("\"{sign}\"&{written}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn excel(input: &str) -> Option<String> {
        let mut sheet = Sheet::new();
        let at = |s: &str| s.parse::<CellRef>().unwrap();
        sheet.set_many([(at("A1"), "5"), (at("A2"), "3"), (at("A3"), "-8")], &EmptyEnv);
        sheet.set(at("D1"), input, &EmptyEnv);
        assert!(sheet.value(at("D1")).number().is_some(), "{input}: {:?}", sheet.value(at("D1")));
        sheet.excel_formula(at("D1"))
    }

    /// `OR` regner ut begge sidene, mens arket bruker den som avgjør. Når den andre ikke har noe
    /// svar nå, er formlene ulike, og verdien skrives i stedet.
    #[test]
    fn a_condition_with_a_side_without_an_answer_is_not_written() {
        assert_eq!(excel("=Hvis(B9=0 eller 1/B9>5; 1; 0)"), None);
        assert_eq!(excel("=Hvis(B9<>0 og 1/B9>5; 1; 0)"), None);
        let written = excel("=Hvis(A1=0 eller 1/A1>5; 1; 0)");
        assert_eq!(written.as_deref(), Some("IF(OR(A1=0,1/A1>5),1,0)"));
    }

    /// Skrivemåtene Excel ikke har, og leddene der Excel har en annen rekkefølge.
    #[test]
    fn a_formula_is_written_the_way_excel_reads_it() {
        for (input, expected) in [
            ("=2A1", "2*A1"),
            ("=2(A1+1)", "2*(A1+1)"),
            ("=A1²", "A1^2"),
            ("=√(A1)", "SQRT(A1)"),
            ("=2pi", "2*PI()"),
            ("=e^(A1/A2)", "EXP(A1/A2)"),
            ("=2^3^2", "2^(3^2)"),
            ("=(2^3)^2", "(2^3)^2"),
            ("=-A1^2", "-(A1^2)"),
            ("=-A1^2*A2", "-(A1^2)*A2"),
            ("=-(A1^2*A2)", "-(A1^2*A2)"),
            ("=-A1*2", "-A1*2"),
            ("=1-(-A1)", "1-(-A1)"),
            ("=A2*-A1^2", "A2*(-(A1^2))"),
            ("=(-A1)^2", "(-A1)^2"),
            ("=2^-1", "2^(-1)"),
            ("=A1-(A2-1)", "A1-(A2-1)"),
            ("=A1/(A2*2)", "A1/(A2*2)"),
            ("=A1/A2/2", "A1/A2/2"),
            ("=50%*A1", "50%*A1"),
            ("=|A1-9|", "ABS(A1-9)"),
            ("=log(2; A1)", "LOG(A1,2)"),
            ("=Avrund(A1/3)", "ROUND(A1/3,0)"),
        ] {
            assert_eq!(excel(input).as_deref(), Some(expected), "{input}");
        }
    }

    /// Sant og usant er 1 og 0 i Setika. Der Excel ville vist SANN eller latt være å telle det med,
    /// står det som et tall.
    #[test]
    fn conditions_are_conditions_and_their_values_are_numbers() {
        for (input, expected) in [
            ("=Hvis(A1≥3;1;0)", "IF(A1>=3,1,0)"),
            ("=Hvis(A1≠5;1;0)", "IF(A1<>5,1,0)"),
            ("=Hvis(1<A1<4;1;0)", "IF(AND(1<A1,A1<4),1,0)"),
            ("=Hvis(A1=5 og A2>1;1;0)", "IF(AND(A1=5,A2>1),1,0)"),
            ("=Hvis(A1>9;1;A1>7;2;A1>4;3;4)", "IF(A1>9,1,IF(A1>7,2,IF(A1>4,3,4)))"),
            (r#"=Hvis(A1="a;b";1;0)"#, r#"IF(A1="a;b",1,0)"#),
            ("=Hvis(A1>9;1)", "IF(A1>9,1,0)"),
            ("=A1>2 eller A2>9", "IF(OR(A1>2,A2>9),1,0)"),
            ("=A1>2", "IF(A1>2,1,0)"),
            ("=(A1>2)+(A2>2)", "(A1>2)+(A2>2)"),
            ("=(A1>2)=1", "IF(IF(A1>2,1,0)=1,1,0)"),
            ("=Hvis(A1>2;A2>1;0)", "IF(A1>2,IF(A2>1,1,0),0)"),
        ] {
            assert_eq!(excel(input).as_deref(), Some(expected), "{input}");
        }
    }

    #[test]
    fn references_keep_their_locks_and_open_columns_are_closed() {
        for (input, expected) in [
            ("=$A$1+A$2+$A3", "$A$1+A$2+$A3"),
            ("=A1+$A$1*A1", "A1+$A$1*A1"),
            ("=Sum($A$1:A2)+Sum(A1:A$2)", "SUM($A$1:A2)+SUM(A1:A$2)"),
            ("=Hvis(1<$A1<4;1;0)", "IF(AND(1<$A1,$A1<4),1,0)"),
            ("=Sum(A2:A)", "SUM(A2:A$9999)"),
        ] {
            assert_eq!(excel(input).as_deref(), Some(expected), "{input}");
        }
    }

    #[test]
    fn a_criterion_is_a_text_excel_can_read_in_every_language() {
        for (input, expected) in [
            ("=AntallHvis(A1:A3;x>2)", r#"COUNTIF(A1:A3,">2")"#),
            ("=AntallHvis(A1:A3;x>2.5)", r#"COUNTIF(A1:A3,">"&2.5)"#),
            ("=AntallHvis(A1:A3;A2<=x)", r#"COUNTIF(A1:A3,">="&A2)"#),
            ("=AntallHvis(A1:A3;1<x<4)", r#"COUNTIFS(A1:A3,">1",A1:A3,"<4")"#),
            (r#"=AntallHvis(A1:A3;"≥ 2.5")"#, r#"COUNTIF(A1:A3,">="&2.5)"#),
            (r#"=AntallHvis(A1:A3;"j*")"#, r#"COUNTIF(A1:A3,"=j~*")"#),
            ("=AntallHvis(A1:A3;3)", "COUNTIF(A1:A3,3)"),
            (r#"=AntallHvis(A1:A3;"<>3")"#, r#"COUNTIF(A1:A3,"<>3")"#),
            (r#"=AntallHvis(A1:A3;"≠ ja")"#, r#"COUNTIF(A1:A3,"<>ja")"#),
            (r#"=AntallHvis(A1:A3;"")"#, r#"COUNTIF(A1:A3,"")"#),
            ("=AntallHvis(A1:A3;x>1 og x≠3)", r#"COUNTIFS(A1:A3,">1",A1:A3,"<>3")"#),
        ] {
            assert_eq!(excel(input).as_deref(), Some(expected), "{input}");
        }
    }

    /// #107, #131: `STDAV` og `VARIANS` deler på n − 1 som Excels `STDEV` og `VAR`. Populasjonen er
    /// `STDEVP` og `VARP`.
    #[test]
    fn functions_get_the_name_excel_has() {
        for (input, expected) in [
            ("=SummerProdukt(A1:A3; A1:A3)", "SUMPRODUCT(A1:A3,A1:A3)"),
            ("=Snitt(A1:A3)", "AVERAGE(A1:A3)"),
            ("=STDAV(A1:A3)", "STDEV(A1:A3)"),
            ("=var(A1:A3)", "VAR(A1:A3)"),
            ("=VARIANS(A1:A3)", "VAR(A1:A3)"),
            ("=Standardavvik(A1:A3)", "STDEVP(A1:A3)"),
            ("=Variance(A1:A3)", "VARP(A1:A3)"),
            ("=Sum({1; 2; A1})", "SUM(1,2,A1)"),
        ] {
            assert_eq!(excel(input).as_deref(), Some(expected), "{input}");
        }
    }

    /// Det Excel ikke har, eller regner annerledes, skrives ikke.
    #[test]
    fn what_excel_reads_differently_is_not_written() {
        for input in [
            "=Q1(A1:A3)",
            "=Variasjonsbredde(A1:A3)",
            "=nrot(A1;3)",
            "=sin(A1)",
            "=A3^(1/3)",
            "=(A1-5)^(A2-3)",
            "=AntallHvis(A1:A3;x≠3)",
            "=AntallHvis(A1:A3;x≠3 og x≠5)",
            "=AntallHvis(A1:A3;x<3 eller x>4)",
            "=AntallHvis({1;2;3};x>1)",
        ] {
            assert_eq!(excel(input), None, "{input}");
        }
        let many = |n: usize, arg: &str| excel(&format!("=Sum({})", vec![arg; n].join(";")));
        assert!(many(255, "A1").is_some());
        assert_eq!(many(256, "A1"), None);
        assert_eq!(many(255, "A1+A1+A1+A1+A1+A1+A1+A1+A1+A1+A1"), None);
    }
}
