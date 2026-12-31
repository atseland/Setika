//! Kall av innebygde funksjoner, også uten parentes (`sin 2x`) og med potens på navnet
//! (`sin^2(x)`).

use super::pratt::{BP_UNARY, Parser};
use crate::lexer::{self, NameKind, Tok};
use crate::{BinaryOp, Expr, Number, ParseError, Span, builtins, msg};

impl Parser {
    /// Kan neste enhet være argumentet til `sin x`?
    fn starts_application(&self) -> bool {
        matches!(
            self.peek(),
            Tok::Num(_)
                | Tok::Scientific { .. }
                | Tok::Name { .. }
                | Tok::LogBase(_)
                | Tok::Const(_)
                | Tok::Sqrt
                | Tok::Cbrt
                | Tok::Pipe
        )
    }

    /// Argument uten parentes: `sin 2x` er `sin(2x)`, `sin x cos x` er `sin(x)·cos(x)`.
    fn application_argument(&mut self) -> Result<Expr, ParseError> {
        let mut arg = self.expr(BP_UNARY)?;
        let mut links = 0;
        loop {
            let more = match self.peek() {
                Tok::Const(_) => true,
                Tok::Name { kind: NameKind::Value, .. } => true,
                Tok::Name { kind: NameKind::Callable | NameKind::Unknown, .. } => {
                    *self.peek_second() != Tok::LParen
                }
                _ => false,
            };
            if !more {
                self.tallest += links;
                return Ok(arg);
            }
            let rhs = self.expr(BP_UNARY)?;
            links += 1;
            self.within_height(self.tallest + links)?;
            arg = Expr::binary(BinaryOp::Mul, arg, rhs);
        }
    }

    /// Eksponenten i `sin^2(x)`.
    fn function_exponent(&mut self) -> Result<Expr, ParseError> {
        match self.peek().clone() {
            Tok::Minus => {
                self.bump();
                self.depth += 1;
                if self.depth > self.limits.nesting {
                    return Err(self.error(msg!("parse.tooDeep")));
                }
                let inner = self.function_exponent();
                self.depth -= 1;
                let inner = inner?;
                self.tallest = self.within_height(self.tallest + 1)?;
                Ok(Expr::negate(inner))
            }
            Tok::Name { name, .. } => {
                self.bump();
                Ok(Expr::Symbol(name))
            }
            _ => self.primary(),
        }
    }

    pub(super) fn builtin(&mut self, name: String, base: Option<Expr>) -> Result<Expr, ParseError> {
        let elementary = builtins::is_elementary(&name);
        if *self.peek() == Tok::LParen {
            let args = self.builtin_arguments(&name)?;
            return self.finish_builtin(name, base, args);
        }
        let mut exponent = None;
        let name_span = self.last_span();
        if elementary {
            match self.peek() {
                Tok::Caret => {
                    self.bump();
                    exponent = Some(self.function_exponent()?);
                }
                Tok::Super { digits, negative } => {
                    let value = if digits == "n" {
                        Expr::symbol("n")
                    } else {
                        Expr::Number(lexer::integer(digits))
                    };
                    exponent = Some(if *negative { Expr::negate(value) } else { value });
                    self.bump();
                }
                _ => {}
            }
        }
        let args = if *self.peek() == Tok::LParen && exponent.is_some() {
            Some(self.builtin_arguments(&name)?)
        } else if elementary && self.starts_application() {
            Some(vec![self.application_argument()?])
        } else {
            None
        };
        let inverted = exponent == Some(Expr::negate(Expr::Number(Number::from(1))));
        let span = Span::new(name_span.start, self.last_span().end);
        let Some(args) = args else {
            // `sin = 3` prøver å gi navnet en verdi, og får svar på det.
            if exponent.is_none() && self.pos == 1 && matches!(self.peek(), Tok::Eq | Tok::Walrus) {
                return Ok(Expr::Symbol(name));
            }
            let written = written_name(&name, base);
            // `sin^(-1)` uten argument er arcsinus i lærebøkene og `1/sin(x)` som potens.
            let message = if inverted {
                let inverse = match builtins::inverse_trig(&name) {
                    Some(inverse) => format!("{inverse}(x)"),
                    None => super::inverse_of(&written, false),
                };
                super::lone_inverse(&written, inverse)
            } else {
                msg!("parse.missingArgument", name = written)
            };
            return Err(ParseError::new(message, span));
        };
        // `ln^(-1)(x)` er den inverse for noen og `1/ln(x)` for andre, som `f^(-1)(x)`.
        if inverted && builtins::inverse_trig(&name).is_none() {
            let arguments: Vec<String> = args.iter().map(crate::to_text).collect();
            let arguments = format!("({})", arguments.join(", "));
            let message = super::called_inverse(&written_name(&name, base), false, &arguments);
            return Err(ParseError::new(message, span));
        }
        match exponent {
            None => self.finish_builtin(name, base, args),
            Some(e) => {
                // `sin^2(x)` legger en potens over kallet.
                self.tallest += 1;
                match builtins::inverse_trig(&name) {
                    Some(inverse) if inverted => {
                        self.finish_builtin(inverse.to_owned(), base, args)
                    }
                    _ => {
                        let call = self.finish_builtin(name, base, args)?;
                        Ok(Expr::binary(BinaryOp::Pow, call, e))
                    }
                }
            }
        }
    }

    /// Argumentene til en innebygd funksjon. `sum` og `product` er også kommandoene, og tar valg
    /// etter semikolon.
    fn builtin_arguments(&mut self, name: &str) -> Result<Vec<Expr>, ParseError> {
        if !matches!(name, "sum" | "product") {
            return self.arguments();
        }
        let span = self.span();
        let groups = self.argument_groups()?;
        match self.command_call(name.to_owned(), groups, span)? {
            Expr::Call { args, .. } => Ok(args),
            other => Ok(vec![other]),
        }
    }

    fn finish_builtin(
        &mut self,
        name: String,
        base: Option<Expr>,
        mut args: Vec<Expr>,
    ) -> Result<Expr, ParseError> {
        if builtins::is_elementary(&name) {
            let allowed = if name == "log" && base.is_none() { 1..=2 } else { 1..=1 };
            if !allowed.contains(&args.len()) {
                return Err(self.error(msg!("arity", name = &name)));
            }
        }
        if let Some(base) = base {
            args.insert(0, base);
        }
        Ok(Expr::Call { name, args })
    }
}

/// Navnet slik det skrives, med grunntallet (`log_2`).
fn written_name(name: &str, base: Option<Expr>) -> String {
    match base {
        Some(base) => format!("{name}_{}", crate::to_text(&base)),
        None => name.to_owned(),
    }
}
