use crate::grammar::parser::*;
use crate::lexer::*;
use crate::types::Span;

impl<'a> Parser<'a> {
    pub(super) fn parse_variadic(&mut self) -> Result<Ast, ParserError> {
        /*
         *   ...numbers: i32
         */

        let start = self.expect(TokenKind::Ellipse)?.span.start;

        let name = self.expect(TokenKind::Ident)?.text;
        self.expect(TokenKind::Colon)?;
        let expr = self.parse_type_expr()?;
        let end = self.last_end;

        Ok(Ast::make(
            AstKind::Variadic {
                name,
                expr: Box::new(expr),
            },
            Span { start, end },
        ))
    }
}
