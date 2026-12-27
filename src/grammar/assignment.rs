use crate::grammar::parser::*;
use crate::lexer;

impl<'a> Parser<'a> {
    pub(super) fn parse_assignment(&mut self) -> Result<Ast, ParserError> {
        use AstKind::*;
        use lexer::TokenKind::*;

        let target = self.parse_logical_or()?;

        let span = target.span;

        if !(self.check(Equal)
            || self.check(PlusEq)
            || self.check(MinusEq)
            || self.check(StarEq)
            || self.check(SlashEq))
        {
            return Ok(target);
        }
        let op = self.advance().kind.clone();

        match &target.kind {
            AstKind::Ident { .. }
            | Member { .. }
            | Index { .. }
            | Block { .. }
            | Unary { op: Star, .. } => {}
            _ => {
                return Err(ParserError {
                    message: "Invalid assignment target".into(),
                });
            }
        }

        let value = self.parse_assignment()?;

        let kind = if op == Equal {
            Assign {
                target: Box::new(target),
                value: Box::new(value),
            }
        } else {
            CompoundAssign {
                op,
                target: Box::new(target),
                value: Box::new(value),
            }
        };

        Ok(Ast::make(kind, span))
    }
}
