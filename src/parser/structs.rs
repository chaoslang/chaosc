use crate::lexer::*;
use crate::parser::*;
use crate::types::Span;

impl<'a> Parser<'a> {
    pub(super) fn parse_struct_literal(&mut self, name: Token) -> Result<Ast, ParserError> {
        /*
         * TODO: support Generic strlit
         * Point { x: 1, y: 2 }
         */
        self.expect(TokenKind::LCurly)?;

        let mut fields = Vec::new();

        if !self.check(TokenKind::RCurly) {
            loop {
                fields.push(self.parse_field_init()?);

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
            start: name.span.start,
            end: closing.span.end,
        };

        Ok(Ast::make(
            AstKind::StructLiteral {
                name: name.text,
                fields,
            },
            span,
        ))
    }

    fn parse_struct_field(&mut self) -> Result<StructField, ParserError> {
        // field: type
        let name = self.expect(TokenKind::Ident)?.text;

        self.expect(TokenKind::Colon)?;
        let type_name = self.parse_type_expr()?;

        Ok(StructField { name, type_name })
    }

    pub(super) fn parse_struct(&mut self) -> Result<Ast, ParserError> {
        /*
         *  struct List<T> {
         *    items: *T,
         *    count: u64,
         *  }
         */
        let keyword = self.expect(TokenKind::Struct)?;
        let name = self.expect(TokenKind::Ident)?.text;

        let generics = self.parse_generic()?;
        let is_generic = !generics.is_empty();

        self.expect(TokenKind::LCurly)?;

        let mut fields = Vec::new();

        if !self.check(TokenKind::RCurly) {
            loop {
                fields.push(self.parse_struct_field()?);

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
            AstKind::Struct {
                name,
                fields,
                is_generic,
                generics,
            },
            span,
        ))
    }
}
