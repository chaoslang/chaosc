use crate::lexer::*;
use crate::parser::*;
use crate::types::Span;

impl<'a> Parser<'a> {
    fn parse_arm(&mut self) -> Result<MatchArm, ParserError> {
        // thingy => { ... },

        let arm = self.parse_expression()?;

        self.expect(TokenKind::FatArrow)?;

        let expr = if self.check(TokenKind::LCurly) {
            self.parse_block()?
        } else {
            self.parse_expression()?
        };

        self.r#match(TokenKind::Comma);

        Ok(MatchArm { arm, expr })
    }

    pub(super) fn parse_match(&mut self) -> Result<Ast, ParserError> {
        /*
         *  let cond = true;
         *
         *  match cond {
         *    True  => {},
         *    False => {},
         *  }
         *
         */

        let keyword = self.expect(TokenKind::Match)?;

        let expr = self.parse_expression()?;

        self.expect(TokenKind::LCurly)?;

        let mut arms = Vec::new();

        while !self.check(TokenKind::RCurly) && !self.is_end() {
            arms.push(self.parse_arm()?);
        }

        let closing = self.expect(TokenKind::RCurly)?;

        let span = Span {
            start: keyword.span.start,
            end: closing.span.end,
        };

        Ok(Ast::make(
            AstKind::Match {
                expr: Box::new(expr),
                arms,
            },
            span,
        ))
    }

    pub(super) fn parse_while(&mut self) -> Result<Ast, ParserError> {
        /*
         *  while cond {
         *    ...
         *  }
         */

        let keyword = self.expect(TokenKind::While)?;

        let condition = self.parse_expression()?;
        let body = self.parse_block()?;

        let span = Span {
            start: keyword.span.start,
            end: body.span.end,
        };

        Ok(Ast::make(
            AstKind::While {
                condition: Box::new(condition),
                body: Box::new(body),
            },
            span,
        ))
    }

    pub(super) fn parse_if(&mut self) -> Result<Ast, ParserError> {
        use TokenKind::*;

        /*
         *  if cond {
         *    ...
         *  } else {
         *    ...
         *  }
         */

        let keyword = self.expect(If)?;

        let expr = self.parse_expression()?;
        let then = self.parse_block()?;

        let else_br = if self.r#match(Else) {
            let branch = if self.check(If) {
                self.parse_if()?
            } else {
                self.parse_block()?
            };

            Some(Box::new(branch))
        } else {
            None
        };

        let span = Span {
            start: keyword.span.start,
            end: else_br
                .as_ref()
                .map_or(then.span.end, |branch| branch.span.end),
        };

        let if_cond = Ast::make(
            AstKind::If {
                condition: Box::new(expr),
                then_br: Box::new(then),
                else_br: else_br,
            },
            span,
        );

        Ok(if_cond)
    }

    pub(super) fn parse_block(&mut self) -> Result<Ast, ParserError> {
        use TokenKind::*;

        let start = self.expect(TokenKind::LCurly)?;

        let mut statements = Vec::new();

        while !self.check(RCurly) && !self.is_end() {
            let is_stmt = self.check(Var)
                || self.check(Let)
                || self.check(While)
                || self.check(Return)
                || self.check(Fn)
                || self.check(Foreign)
                || self.check(Struct)
                || self.check(Enum)
                || self.check(Trait)
                || self.check(Impl)
                || self.check(Import);

            let stmt = if is_stmt {
                Statement {
                    stmt: Box::new(self.parse_declaration()?),
                    yielding: false,
                }
            } else {
                let expr = self.parse_expression()?;
                let yielding = !self.r#match(Semi);

                if yielding && !self.check(RCurly) {
                    return Err(ParserError {
                        message: format!("expected `;` or `}}` after expression"),
                    });
                }

                Statement {
                    stmt: Box::new(expr),
                    yielding,
                }
            };

            statements.push(stmt);
        }

        let closing = self.expect(RCurly)?;

        let span = Span {
            start: start.span.start,
            end: closing.span.end,
        };

        Ok(Ast::make(
            AstKind::Block {
                statement: statements,
                single: false,
            },
            span,
        ))
    }

    pub(super) fn parse_return(&mut self) -> Result<Ast, ParserError> {
        let expr = self.expect(TokenKind::Return)?;
        let span = expr.span;

        let value = if self.check(TokenKind::Semi) {
            None
        } else {
            Some(Box::new(self.parse_expression()?))
        };

        self.expect(TokenKind::Semi)?;

        Ok(Ast::make(AstKind::Return { value }, span))
    }
}
