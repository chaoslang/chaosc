use crate::lexer::*;
use crate::parser::*;
use crate::types::Span;

impl<'a> Parser<'a> {
    pub(super) fn parse_import(&mut self) -> Result<Ast, ParserError> {
        /*
         *  NOTE;
         *  default: looking inside `lib/std/` in project root
         *  TODO: Use path relative to current file
         *
         *  import "memory" as mem;
         *  import "memory.ch" as mem;
         */
        use AstKind::*;
        let token = self.expect(TokenKind::Import)?;
        let start = token.span.start;

        let path = self.expect(TokenKind::String)?;

        self.expect(TokenKind::As)?;

        let name = self.expect(TokenKind::Ident)?;

        let mut path_value = path.text.clone();

        if !path_value.ends_with(".ch") {
            path_value.push_str(".ch");
        }

        let closing = self.expect(TokenKind::Semi)?;

        Ok(Ast::make(
            Module {
                path: path_value,
                alias: name.text,
            },
            Span {
                start: start,
                end: closing.span.end,
            },
        ))
    }
}
