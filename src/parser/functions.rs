use crate::lexer::*;
use crate::parser::*;
use crate::types::Span;

impl<'a> Parser<'a> {
    fn parse_function_param(&mut self) -> Result<FunctionParam, ParserError> {
        // ...thing: T
        // TODO: Actually this can be shared between struct field ngl
        if self.check(TokenKind::Ellipse) {
            let AstKind::Variadic { name, expr } = self.parse_variadic()?.kind else {
                unreachable!()
            };

            return Ok(FunctionParam::Variadic { name, ty: *expr });
        }

        let name = self.expect(TokenKind::Ident)?.text;
        self.expect(TokenKind::Colon)?;
        let type_name = self.parse_type_expr()?;

        let default_value = if self.r#match(TokenKind::Equal) {
            Some(self.parse_expression()?)
        } else {
            None
        };

        Ok(FunctionParam::Named {
            name,
            type_name,
            default_value,
            generic: None,
        })
    }

    fn parse_function_params(&mut self) -> Result<Vec<FunctionParam>, ParserError> {
        // ...items: T, count: i32
        self.expect(TokenKind::LParen)?;
        let mut params = Vec::new();

        if let Some(receiver) = self.try_parse_receiver()? {
            params.push(FunctionParam::Receiver(receiver));

            if !self.check(TokenKind::RParen) {
                self.expect(TokenKind::Comma)?;
            }
        }

        if !self.check(TokenKind::RParen) {
            loop {
                params.push(self.parse_function_param()?);

                if !self.r#match(TokenKind::Comma) {
                    break;
                }

                if self.check(TokenKind::RParen) {
                    break;
                }
            }
        }
        self.expect(TokenKind::RParen)?;

        Ok(params)
    }

    fn try_parse_receiver(&mut self) -> Result<Option<Receiver>, ParserError> {
        /*
         *  NOTE:
         *  &type
         *  &mut type
         *  &self
         *  &mut self
         *
         */
        let by_ref = self.r#match(TokenKind::Amp);

        let mutable = self.r#match(TokenKind::Mut);

        if !self.check(TokenKind::Selff) {
            if by_ref {
                return Err(ParserError {
                    message: "`&` in a parameter list must begin a `&self` receiver".into(),
                });
            }

            return Ok(None);
        }

        self.advance();

        let type_name = if self.r#match(TokenKind::Colon) {
            Some(self.parse_type_expr()?)
        } else {
            None
        };

        Ok(Some(Receiver {
            by_ref,
            mutable,
            type_name,
        }))
    }

    pub(super) fn parse_function(&mut self) -> Result<Ast, ParserError> {
        self.parse_function_inner(false)
    }

    pub fn parse_function_signature(&mut self) -> Result<Ast, ParserError> {
        self.parse_function_inner(true)
    }

    fn parse_function_inner(&mut self, signature_only: bool) -> Result<Ast, ParserError> {
        /*
         *  fn add<T: Addable> (a: T, b: T) : T { a.add(b) }
         *  foreign fn cfunc(): i32;
         *
         *
         *
         */
        let foreign = if self.check(TokenKind::Foreign) {
            Some(self.advance())
        } else {
            None
        };

        let is_foreign = foreign.is_some();
        let keyword = self.expect(TokenKind::Fn)?;

        let start = foreign
            .as_ref()
            .map_or(keyword.span.start, |token| token.span.start);

        let name = self.expect(TokenKind::Ident)?.text;

        let generics = self.parse_generic()?;

        let params = self.parse_function_params()?;

        let return_type = if self.r#match(TokenKind::Colon) {
            Some(self.parse_type_expr()?)
        } else {
            None
        };

        let (body, end) = if is_foreign || signature_only {
            let semi = self.expect(TokenKind::Semi)?;
            (None, semi.span.end)
        } else {
            let block = self.parse_block()?;
            let end = block.span.end;

            (Some(Box::new(block)), end)
        };

        let span = Span { start, end };

        Ok(Ast::make(
            AstKind::Function {
                name,
                params,
                owner: None,
                return_type,
                body,
                is_extern: is_foreign,
                generics,
            },
            span,
        ))
    }
}
