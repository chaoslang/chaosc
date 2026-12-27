use crate::grammar::parser::*;
use crate::lexer::*;
use crate::types::Span;

impl<'a> Parser<'a> {
    pub(super) fn parse_impl(&mut self) -> Result<Ast, ParserError> {
        /*
         *   trait Display {
         *     fn show(&self): Option<string>;
         *   }
         *
         *   impl Display for string {
         *     fn show(&self): Option<String> {
         *       Some(@strof(*self))
         *     }
         *   }
         *
         */

        use TokenKind::*;

        let keyword = self.expect(Impl)?;

        let generics = self.parse_generic()?;

        let first = self.parse_type_expr()?;

        let (trait_name, owner) = if self.r#match(For) {
            (Some(first), self.parse_type_expr()?)
        } else {
            (None, first)
        };

        let mut functions = Vec::new();

        self.expect(LCurly)?;

        while !self.check(RCurly) && !self.is_end() {
            functions.push(self.parse_function()?);
        }

        let closing = self.expect(RCurly)?;

        let span = Span {
            start: keyword.span.start,
            end: closing.span.end,
        };

        Ok(Ast::make(
            AstKind::ImplDecl {
                trait_name,
                owner,
                generics,
                functions,
            },
            span,
        ))
    }
}
