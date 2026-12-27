use crate::grammar::parser::*;
use crate::lexer::*;
use crate::types::Span;

impl<'a> Parser<'a> {
    pub(super) fn parse_intrinsic(&mut self) -> Result<Ast, ParserError> {
        /*
         *   Intrinsic                    args -> ret
         *
         *  @print("hello")           |  string -> void
         *  @strof(5)                 |  anyof(builtins) -> string
         *  @panic()                  |  void -> void
         *  @todo("implement pls!")   |  string -> void
         *  @alloc(i32, 10)           |  T, u64 -> *T
         */
        let at = self.expect(TokenKind::At)?;
        let name = self.expect(TokenKind::Ident)?.text;

        let (args, end) = self.parse_call_args()?;

        let span = Span {
            start: at.span.start,
            end,
        };

        Ok(Ast::make(AstKind::Intrinsic { name, args }, span))
    }
}
