use crate::lexer::*;
use crate::parser::*;
use crate::types::Span;

impl<'a> Parser<'a> {
    pub(super) fn parse_enum_value(&mut self) -> Result<EnumValue, ParserError> {
        // Height(i32)
        let name = self.expect(TokenKind::Ident)?.text;

        let generics = self.parse_generic()?;

        let ty = if self.check(TokenKind::LParen) {
            Some(self.parse_type_expr()?)
        } else {
            None
        };

        let value = if self.r#match(TokenKind::Equal) {
            Some(self.parse_expression()?)
        } else {
            None
        };

        Ok(EnumValue {
            name,
            value,
            ty,
            generics,
        })
    }

    pub fn parse_enum(&mut self) -> Result<Ast, ParserError> {
        /*
         *  enum Direction {
         *     Right(Amount),
         *     Left(Amount),
         *     Dig,
         *  }
         *
         */
        let keyword = self.expect(TokenKind::Enum)?;
        let name = self.expect(TokenKind::Ident)?.text;

        let generics = self.parse_generic()?;

        self.expect(TokenKind::LCurly)?;

        let mut items = Vec::new();

        if !self.check(TokenKind::RCurly) {
            loop {
                items.push(self.parse_enum_value()?);

                if !self.r#match(TokenKind::Comma) {
                    break;
                }

                if self.check(TokenKind::RCurly) {
                    break;
                }
            }
        }

        let closing = self.expect(TokenKind::RCurly)?;

        let span = Span {
            start: keyword.span.start,
            end: closing.span.end,
        };

        Ok(Ast::make(
            AstKind::Enum {
                name,
                items,
                generics,
            },
            span,
        ))
    }
}
