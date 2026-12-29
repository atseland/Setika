//! Operandene: prefiksoperatorer, tall og navn, og alt som står mellom parenteser.

use super::pratt::{BP_REL, BP_UNARY, Parser, describe};
use crate::commands::{self, Op};
use crate::lexer::{self, NameKind, Tok};
use crate::{BinaryOp, Expr, ParseError, UnaryOp, builtins, msg};

impl Parser {
    pub(super) fn prefix(&mut self) -> Result<Expr, ParseError> {
        match self.peek() {
            Tok::Minus => {
                self.bump();
                Ok(Expr::negate(self.expr(BP_UNARY)?))
            }
            Tok::Plus => {
                self.bump();
                self.expr(BP_UNARY)
            }
            Tok::Not | Tok::Bang => {
                self.bump();
                Ok(Expr::unary(UnaryOp::Not, self.expr(BP_REL)?))
            }
            Tok::Sqrt | Tok::Cbrt => {
                let name = if self.bump() == Tok::Sqrt { "sqrt" } else { "cbrt" };
                let arg = self.expr(BP_UNARY)?;
                Ok(Expr::call(name, vec![arg]))
            }
            _ => self.primary(),
        }
    }

    pub(super) fn primary(&mut self) -> Result<Expr, ParseError> {
        let span = self.span();
        match self.peek().clone() {
            Tok::Num(n) => {
                self.bump();
                Ok(Expr::Number(n))
            }
            // Samme tre som `2*10^(-3)`, men ett tall: `2e3^2` er `(2*10^3)^2`.
            Tok::Scientific { mantissa, exponent, negative } => {
                self.bump();
                let exponent = Expr::Number(exponent);
                let exponent = if negative { Expr::negate(exponent) } else { exponent };
                let power = Expr::binary(BinaryOp::Pow, Expr::int(10), exponent);
                Ok(Expr::binary(BinaryOp::Mul, Expr::Number(mantissa), power))
            }
            Tok::Const(c) => {
                self.bump();
                Ok(Expr::Constant(c))
            }
            Tok::Str(s) => {
                self.bump();
                Ok(Expr::Text(s))
            }
            Tok::Name { name, kind } => {
                self.bump();
                match kind {
                    NameKind::Builtin => self.builtin(name, None),
                    NameKind::Callable | NameKind::Unknown if *self.peek() == Tok::LParen => {
                        let groups = self.argument_groups()?;
                        self.command_call(name, groups, span)
                    }
                    _ => Ok(Expr::Symbol(name)),
                }
            }
            Tok::LogBase(sub) => {
                self.bump();
                let base = if sub.chars().all(|c| c.is_ascii_digit()) {
                    Expr::Number(lexer::integer(&sub))
                } else {
                    match builtins::constant(&sub) {
                        Some(c) => Expr::Constant(c),
                        None => Expr::Symbol(sub),
                    }
                };
                self.builtin("log".to_owned(), Some(base))
            }
            Tok::LParen => {
                self.bump();
                self.bracketed(Self::after_paren)
            }
            Tok::LBrack => {
                self.bump();
                if *self.peek() == Tok::LBrack {
                    self.bracketed(Self::matrix)
                } else {
                    self.bracketed(|p| {
                        let items = p.sequence(&Tok::RBrack)?;
                        if !(2..=3).contains(&items.len()) {
                            return Err(p.error(msg!("parse.vectorSize")));
                        }
                        Ok(Expr::vector(items))
                    })
                }
            }
            Tok::LAngle => Err(self.error(msg!("parse.inequality"))),
            Tok::LBrace => {
                self.bump();
                self.bracketed(|p| p.sequence(&Tok::RBrace).map(Expr::List))
            }
            Tok::Pipe => {
                self.bump();
                self.abs_depth += 1;
                let inner = self.expr(0)?;
                if !self.eat(&Tok::Pipe) {
                    return Err(ParseError::new(msg!("parse.unterminatedAbs"), span));
                }
                self.abs_depth -= 1;
                Ok(Expr::call("abs", vec![inner]))
            }
            Tok::Eof => Err(self.error(msg!("parse.incomplete"))),
            other => Err(self.error(msg!("parse.unexpected", token = describe(&other)))),
        }
    }

    fn bracketed(
        &mut self,
        f: impl FnOnce(&mut Self) -> Result<Expr, ParseError>,
    ) -> Result<Expr, ParseError> {
        let saved = std::mem::replace(&mut self.abs_depth, 0);
        let result = f(self);
        self.abs_depth = saved;
        result
    }

    /// Kommaseparerte uttrykk til og med `close`. Kan være tom.
    fn sequence(&mut self, close: &Tok) -> Result<Vec<Expr>, ParseError> {
        let mut items = Vec::new();
        if self.eat(close) {
            return Ok(items);
        }
        loop {
            items.push(self.expr(0)?);
            if !self.eat(&Tok::Comma) {
                self.expect(close)?;
                return Ok(items);
            }
        }
    }

    pub(super) fn arguments(&mut self) -> Result<Vec<Expr>, ParseError> {
        self.expect(&Tok::LParen)?;
        let saved = std::mem::replace(&mut self.abs_depth, 0);
        let args = self.call_arguments(false).map(|mut groups| groups.swap_remove(0));
        self.abs_depth = saved;
        args
    }

    /// Argumentene til et kall av en kommando eller en brukerfunksjon, delt ved semikolon.
    pub(super) fn argument_groups(&mut self) -> Result<Vec<Vec<Expr>>, ParseError> {
        self.expect(&Tok::LParen)?;
        let saved = std::mem::replace(&mut self.abs_depth, 0);
        let groups = self.call_arguments(true);
        self.abs_depth = saved;
        groups
    }

    /// Setter kallet sammen etter reglene for semikolon: `Liste` og `Matrise` blir liste og matrise,
    /// og i en kommando står valgene etter semikolon (se [`commands::Layout`]).
    #[expect(clippy::expect_used, reason = "armen 2 => har nøyaktig to grupper")]
    pub(super) fn command_call(
        &mut self,
        name: String,
        mut groups: Vec<Vec<Expr>>,
        span: crate::Span,
    ) -> Result<Expr, ParseError> {
        let fail = |message| Err(ParseError::new(message, span));
        let literal = |op| {
            commands::find_any_case(commands::Owner::List, &name).map(|c| c.op)
                == Some(Op::List(op))
        };
        if literal(commands::ListOp::MatrixOf) {
            if groups.iter().any(|g| g.len() != groups[0].len() || g.is_empty()) {
                return fail(msg!("parse.matrixRows"));
            }
            return Ok(Expr::Matrix(groups));
        }
        if literal(commands::ListOp::Make) {
            return match groups.len() {
                1 => Ok(Expr::List(groups.swap_remove(0))),
                _ => fail(msg!("parse.listSemicolon", name = &name)),
            };
        }
        if groups.len() == 1
            && groups[0].len() == 2
            && commands::find_any_case(commands::Owner::Measure, &name).map(|c| c.op)
                == Some(Op::Measure(commands::MeasureOp::Cross))
        {
            let mut args = groups.swap_remove(0);
            let right = args.remove(1);
            return Ok(Expr::binary(BinaryOp::Cross, args.remove(0), right));
        }
        let layout = commands::layout_of(&name);
        match groups.len() {
            1 => {
                let args = groups.swap_remove(0);
                // `Deriver(f; x)`: valgene står etter semikolon.
                if let Some(main) = commands::strict_main(&name)
                    && args.len() > main
                    && commands::accepts_count(&name, args.len())
                    // `Histogram(1, 2)`: løse tall er ingen liste, og `Histogram(1; 2)` hjelper ikke.
                    && !(matches!(args.first(), Some(Expr::Number(_)))
                        && [commands::Owner::List, commands::Owner::Path]
                            .iter()
                            .any(|o| commands::find_any_case(*o, &name).is_some()))
                {
                    let example = crate::typed_text(&Expr::Call { name: name.clone(), args });
                    return fail(msg!("parse.optionsSemicolon", name = &name, example = example));
                }
                // `Polylinje(A, B, (4, 1))` er det samme som `Polylinje({A, B, (4, 1)})`.
                let polyline = commands::find_any_case(commands::Owner::Path, &name).map(|c| c.op)
                    == Some(Op::Path(commands::PathOp::Polyline));
                if polyline && (args.len() > 1 || matches!(args.first(), Some(Expr::Tuple(_)))) {
                    return Ok(Expr::Call { name, args: vec![Expr::List(args)] });
                }
                Ok(Expr::Call { name, args })
            }
            2 => {
                let options = groups.pop().expect("to grupper");
                let mut args = groups.pop().expect("to grupper");
                if matches!(options.as_slice(), [Expr::List(_)])
                    && commands::named(&name).any(|c| c.op == Op::Cas(commands::CasOp::Solve))
                {
                    let mut given = args.clone();
                    given.push(Expr::options(options));
                    return fail(match commands::solve_form(&name, &given) {
                        Some(example) => msg!("parse.solveSystem", example = example),
                        None => msg!("parse.solveSystemPlain"),
                    });
                }
                if options.is_empty() {
                    return fail(msg!("parse.optionsEmpty", name = &name));
                }
                match layout {
                    commands::Layout::Flat => {
                        fail(match commands::flat_form(&name, &[&args, &options]) {
                            Some(example) => {
                                msg!("parse.noOptionsExample", name = &name, example = example)
                            }
                            None => msg!("parse.noOptions", name = &name),
                        })
                    }
                    commands::Layout::After(n) if args.len() != usize::from(n) => {
                        let count = i64::from(n);
                        fail(
                            match commands::split_form(&name, usize::from(n), &[&args, &options]) {
                                Some(example) => {
                                    msg!(
                                        "parse.optionsMainExample",
                                        name = &name,
                                        count = count,
                                        example = example
                                    )
                                }
                                None => msg!("parse.optionsMain", name = &name, count = count),
                            },
                        )
                    }
                    commands::Layout::After(_) => {
                        args.extend(options);
                        Ok(Expr::Call { name, args })
                    }
                    // En sum eller et produkt har ett ledd foran semikolonet: `Sum(k^2; k, 1, 3)`.
                    // `Sum(1, 2; k, 1, 3)` ville summert valgene som et tall (E152).
                    commands::Layout::Grouped if args.len() != 1 && sum_or_product(&name) => {
                        fail(msg!("parse.optionsMain", name = &name, count = 1_i64))
                    }
                    // `Sum(k; k, 1)` og `Sum(1; 2)`: uten løpevariabel og begge grensene ble valgene
                    // summert som et ledd, og svaret sto med `;` (E151, D-4).
                    commands::Layout::Grouped
                        if sum_or_product(&name) && !series_options(&options) =>
                    {
                        fail(msg!("list.seriesOptions", name = &name))
                    }
                    commands::Layout::Grouped => {
                        args.push(Expr::options(options));
                        Ok(Expr::Call { name, args })
                    }
                }
            }
            // `Ekstremalpunkt(h(x); -1; 5)`: et forslag med komma ville gitt meldingen om
            // intervallet, så den kommer med en gang. Med ett semikolon gir kommandoen den selv.
            _ if commands::is_interval_form(&name, &groups.concat()) => {
                fail(msg!("cas.intervalRemoved"))
            }
            _ => {
                let mut parts = groups.into_iter();
                let mut args = parts.next().unwrap_or_default();
                let options = parts.next().unwrap_or_default();
                let extra = parts.flatten().collect::<Vec<_>>();
                // Eksempelet vises bare når det beholder alle leddene eleven skrev, og er en form
                // kommandoen tar (`Deriver(x^3, 2; x; 4)` har ingen slik form).
                let example = if commands::named(&name)
                    .any(|c| c.op == Op::Cas(commands::CasOp::Solve))
                {
                    // `Løs(x^2 = 4; x; 0; 3)`: to tall etter en ukjent er et søkeområde, og
                    // `Løs(x^2 = 4; x; x > 0)`: en betingelse hører til likningene.
                    let (conditions, numbers): (Vec<Expr>, Vec<Expr>) =
                        extra.into_iter().partition(commands::is_condition);
                    numbers
                        .iter()
                        .all(|v| matches!(v, Expr::Number(_)))
                        .then(|| {
                            args.extend(conditions);
                            args.push(Expr::options(options.into_iter().chain(numbers).collect()));
                            commands::solve_form(&name, &args)
                        })
                        .flatten()
                } else {
                    let all: Vec<Expr> =
                        args.iter().chain(&options).chain(&extra).cloned().collect();
                    // `Sum(k; k, 1, 10; 2)` har ett valg for mye uansett hvordan det deles.
                    let count = options.len() + extra.len();
                    let fits =
                        commands::fits(&name, &all) && (!sum_or_product(&name) || count == 3);
                    fits.then(|| {
                        if layout == commands::Layout::Grouped {
                            let rest = options.into_iter().chain(extra).collect();
                            args.push(Expr::options(rest));
                            crate::typed_text(&Expr::call(&name, args))
                        } else {
                            crate::typed_text(&Expr::call(&name, all))
                        }
                    })
                };
                fail(match example {
                    Some(example) => {
                        msg!("parse.semicolonTwice", name = &name, example = example)
                    }
                    None => msg!("parse.semicolonOnce", name = &name),
                })
            }
        }
    }

    /// Som [`Self::sequence`] for `)`, men et naket `+` eller `-` som siste argument
    /// (`Grense(f; x, a, +)`) leses som teksten `"+"` eller `"-"`. Med `groups` kan argumentene
    /// deles med semikolon; ellers er semikolon en feil.
    fn call_arguments(&mut self, groups: bool) -> Result<Vec<Vec<Expr>>, ParseError> {
        let mut all = Vec::new();
        let mut items = Vec::new();
        if self.eat(&Tok::RParen) {
            return Ok(vec![items]);
        }
        loop {
            let sign = match (self.peek(), self.peek_second()) {
                (Tok::Plus, Tok::RParen) if !items.is_empty() => Some("+"),
                (Tok::Minus, Tok::RParen) if !items.is_empty() => Some("-"),
                _ => None,
            };
            if let Some(sign) = sign {
                self.bump();
                items.push(Expr::Text(sign.to_owned()));
            } else {
                items.push(self.expr(0)?);
            }
            if self.eat(&Tok::Comma) {
                continue;
            }
            if groups && *self.peek() == Tok::Semi {
                self.bump();
                all.push(std::mem::take(&mut items));
                // `Deriver(x^2;)`: ingen valg etter semikolonet; kommandoen sier det selv
                // (`parse.optionsEmpty`, E38 (7)).
                if self.eat(&Tok::RParen) {
                    all.push(Vec::new());
                    return Ok(all);
                }
                continue;
            }
            self.expect(&Tok::RParen)?;
            all.push(items);
            return Ok(all);
        }
    }

    #[expect(clippy::expect_used, reason = "lengden på items er sjekket før hver pop")]
    fn after_paren(&mut self) -> Result<Expr, ParseError> {
        let before = std::mem::take(&mut self.tallest);
        let mut items = vec![self.expr(0)?];
        while self.eat(&Tok::Comma) {
            items.push(self.expr(0)?);
        }
        if items.len() == 2 && matches!(self.peek(), Tok::RBrack | Tok::RAngle) {
            return Err(self.error(msg!("parse.inequality")));
        }
        self.expect(&Tok::RParen)?;
        if items.len() > 1 {
            self.tallest = self.tallest.max(before);
            return Ok(Expr::Tuple(items));
        }
        // Gruppering lager ikke noe nivå i treet; `expr_inner` legger på ett.
        self.tallest = before.max(self.tallest.saturating_sub(1));
        Ok(items.pop().expect("ett element"))
    }

    fn matrix(&mut self) -> Result<Expr, ParseError> {
        let mut rows: Vec<Vec<Expr>> = Vec::new();
        loop {
            let span = self.span();
            self.expect(&Tok::LBrack)?;
            let row = self.sequence(&Tok::RBrack)?;
            if row.is_empty() || rows.first().is_some_and(|first| first.len() != row.len()) {
                return Err(ParseError::new(msg!("parse.matrixRows"), span));
            }
            rows.push(row);
            if !self.eat(&Tok::Comma) {
                self.expect(&Tok::RBrack)?;
                return Ok(Expr::Matrix(rows));
            }
        }
    }
}

/// Valgene i en sum eller et produkt: løpevariabelen og to grenser (`k, 1, 10`). Et tall eller en liste
/// er ingen løpevariabel; `i` kan være den imaginære enheten, og kommandoen avgjør resten.
fn series_options(options: &[Expr]) -> bool {
    matches!(options, [first, _, _]
        if !matches!(first, Expr::Number(_) | Expr::List(_) | Expr::Tuple(_)))
}

/// Er en kommando med navnet en sum eller et produkt (`Sum`, `Produkt`)? Regnearkets `sum` deler
/// navnet, men tar aldri semikolon.
fn sum_or_product(name: &str) -> bool {
    use commands::{CasOp, ListOp, SeriesOp};
    commands::named(name).any(|c| {
        matches!(
            c.op,
            Op::Cas(CasOp::Sum | CasOp::Product)
                | Op::List(ListOp::Sum | ListOp::Product)
                | Op::Series(SeriesOp::Sum | SeriesOp::Product)
        )
    })
}
