use crate::grammar::parser::*;
use crate::lexer::*;

impl<'a> Parser<'a> {
    pub(super) fn parse_expression_statement(&mut self) -> Result<Ast, ParserError> {
        /*
         * NOTE
         * Normal expressions are expressed in terms of a block that contains a single expression
         * It was an interesting choice to take but still not sure of it.
         *
         * applying a semi-colon after an expression statement, discards it
         *
         * fn x(): i32 {
         *   5; <- this should be a semantic error!
         * }
         * ^^^ in fact this is enough of a reason to add a `()` unit type
         */
        let expr = self.parse_expression()?;
        let span = expr.span;

        let has_semi: bool = self.check(TokenKind::Semi);
        if has_semi {
            self.advance();
        };

        let block = AstKind::Block {
            statement: vec![Statement {
                stmt: Box::new(expr),
                yielding: !has_semi,
            }],
            single: true,
        };

        Ok(Ast::make(block, span))
    }

    pub(super) fn parse_type_expr(&mut self) -> Result<TypeExpr, ParserError> {
        if self.r#match(TokenKind::Star) {
            let pointee = self.parse_type_expr()?;

            return Ok(TypeExpr::Pointer(Box::new(pointee)));
        }

        if self.r#match(TokenKind::LSquare) {
            let elem = self.parse_type_expr()?;

            self.expect(TokenKind::Semi)?;

            let length = self.expect(TokenKind::Int)?;
            let len = length.text.parse::<usize>().map_err(|_| ParserError {
                message: format!("invalid array length `{}`", length.text,),
            })?;

            self.expect(TokenKind::RSquare)?;

            return Ok(TypeExpr::Array {
                elem: Box::new(elem),
                len,
            });
        }

        if self.r#match(TokenKind::Fn) {
            self.expect(TokenKind::LParen)?;

            let mut parameters = Vec::new();

            if !self.check(TokenKind::RParen) {
                loop {
                    parameters.push(self.parse_type_expr()?);

                    if !self.r#match(TokenKind::Comma) {
                        break;
                    }

                    if self.check(TokenKind::RParen) {
                        break;
                    }
                }
            }

            self.expect(TokenKind::RParen)?;
            self.expect(TokenKind::Colon)?;

            let return_type = self.parse_type_expr()?;

            return Ok(TypeExpr::Function {
                parameters,
                return_type: Box::new(return_type),
            });
        }

        if self.r#match(TokenKind::LParen) {
            let ty = self.parse_type_expr()?;
            self.expect(TokenKind::RParen)?;

            return Ok(ty);
        }

        let name = self.expect(TokenKind::Ident)?.text;
        let _generic = self.parse_generic()?;

        if name == "Self" {
            return Ok(TypeExpr::SelfType);
        }

        Ok(TypeExpr::Named {
            name,
            generic: None,
        })
    }
}
