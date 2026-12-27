use crate::grammar::parser::*;
use crate::lexer::*;
use crate::types::Span;

impl<'a> Parser<'a> {
    pub(super) fn parse_decl(&mut self) -> Result<Ast, ParserError> {
        /*
         * NOTE
         * automatic type inference is possible!
         *  let x = 5;
         *  var x = 3;
         *
         * we also have manually typed declarations
         *  let x: i32 = 5;
         *  var x: i32 = 3;
         *
         * for now, variables do need an initial value, so there is no way to construct structs until then.
         */
        let (keyword, is_var) = if self.check(TokenKind::Var) {
            (self.advance(), true)
        } else if self.check(TokenKind::Let) {
            (self.advance(), false)
        } else {
            return Err(ParserError {
                message: "expected 'var' or 'let'".into(),
            });
        };

        let name = self.expect(TokenKind::Ident)?.text;

        let type_name = if self.r#match(TokenKind::Colon) {
            Some(self.parse_type_expr()?)
        } else {
            None
        };

        let init = if self.r#match(TokenKind::Equal) {
            Some(Box::new(self.parse_expression()?))
        } else {
            None
        };

        if type_name.is_none() && init.is_none() {
            return Err(ParserError {
                message: format!("variable `{name}` needs a type or an initializer"),
            });
        }

        self.expect(TokenKind::Semi)?;

        let span = Span {
            start: keyword.span.start,
            end: self.last_end,
        };

        let mut decl = Ast::make(
            AstKind::VarDecl {
                name,
                type_name,
                init,
                generic: None,
            },
            span,
        );

        if is_var {
            decl.mutate();
        }

        Ok(decl)
    }

    pub(super) fn parse_declaration(&mut self) -> Result<Ast, ParserError> {
        if self.check(TokenKind::Var) || self.check(TokenKind::Let) {
            self.parse_decl()
        } else if self.check(TokenKind::Fn) || self.check(TokenKind::Foreign) {
            self.parse_function()
        } else if self.check(TokenKind::Struct) {
            self.parse_struct()
        } else if self.check(TokenKind::Enum) {
            self.parse_enum()
        } else if self.check(TokenKind::Import) {
            self.parse_import()
        } else if self.check(TokenKind::Trait) {
            self.parse_trait()
        } else if self.check(TokenKind::Impl) {
            self.parse_impl()
        } else {
            self.parse_statement()
        }
    }
}
