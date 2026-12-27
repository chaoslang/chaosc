use crate::grammar::parser::*;
use crate::lexer::*;
use crate::types::Span;

impl<'a> Parser<'a> {
    pub(super) fn parse_trait(&mut self) -> Result<Ast, ParserError> {
        /*
         *   trait Display {
         *     fn show(&self): Option<string>;
         *   }
         *
         */

        let keyword = self.expect(TokenKind::Trait)?;

        let name = self.expect(TokenKind::Ident)?.text;

        let generics = self.parse_generic()?;

        let mut functions = Vec::new();

        self.expect(TokenKind::LCurly)?;

        while !self.check(TokenKind::RCurly) && !self.is_end() {
            functions.push(self.parse_function_signature()?);
        }

        let closing = self.expect(TokenKind::RCurly)?;

        let span = Span {
            start: keyword.span.start,
            end: closing.span.end,
        };

        Ok(Ast::make(
            AstKind::TraitDecl {
                name,
                generics,
                functions,
            },
            span,
        ))
    }
}
