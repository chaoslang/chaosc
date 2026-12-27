use crate::grammar::parser::*;
use crate::lexer::*;

impl<'a> Parser<'a> {
    pub fn parse_statement(&mut self) -> Result<Ast, ParserError> {
        use TokenKind::*;

        if let Some(t) = self.peek() {
            match t.kind.clone() {
                If => self.parse_if(),
                While => self.parse_while(),
                Return => self.parse_return(),
                LCurly => self.parse_block(),
                _ => self.parse_expression_statement(),
            }
        } else {
            Err(ParserError {
                message: format!("None"),
            })
        }
    }
}
