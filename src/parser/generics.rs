use crate::lexer::*;
use crate::parser::*;
use crate::types::Span;

impl<'a> Parser<'a> {
    fn parse_generic_field(&mut self) -> Result<GenericField, ParserError> {
        let name = self.expect(TokenKind::Ident)?.text;

        // NOTE: unsupported yet vv
        // Vec<Addable + Printable>
        // self.expect(TokenKind::Colon)?; will be useful for bounded generics for traits etc.
        // let type_name = self.parse_type_expr()?;

        Ok(GenericField {
            name,
            generic: None,
        })
    }

    pub(super) fn parse_generic(&mut self) -> Result<Vec<GenericField>, ParserError> {
        let mut generics: Vec<GenericField> = Vec::new();

        if !self.r#match(TokenKind::Lt) {
            return Ok(vec![]);
        }

        while !self.check(TokenKind::Gt) {
            generics.push(self.parse_generic_field()?);

            if !self.r#match(TokenKind::Comma) {
                break;
            }
        }
        self.expect(TokenKind::Gt)?;
        Ok(generics)
    }

    pub(super) fn parse_field_init(&mut self) -> Result<FieldInit, ParserError> {
        let name = self.expect(TokenKind::Ident)?;

        self.expect(TokenKind::Colon)?;
        let value = self.parse_expression()?;

        let span = Span {
            start: name.span.start,
            end: value.span.end,
        };

        Ok(FieldInit {
            name: name.text,
            value,
            span,
        })
    }
}
