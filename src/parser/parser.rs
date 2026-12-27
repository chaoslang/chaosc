use crate::lexer::{self, Lexer, Token, TokenKind};
use crate::types::{Span, SymbolId, TypeId};

use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub enum Qualification {
    Required(TokenKind),
    Optional(TokenKind),
}

#[derive(Debug, Clone)]
pub enum TypeExpr {
    Named {
        name: String,
        generic: Option<Box<TypeExpr>>,
    },

    SelfType,

    Pointer(Box<TypeExpr>),

    Array {
        elem: Box<TypeExpr>,
        len: usize,
    },

    Function {
        parameters: Vec<TypeExpr>,
        return_type: Box<TypeExpr>,
    },

    Trait {
        name: String,
        // ^^^ this is important so we can use traits as types. like `fmt.print()` accepting `Debug`
    },

    Impl {
        name: String,
        // I don't think this will be useful but just in case
    },
}

#[derive(Debug, Clone)]
pub enum AstKind {
    Cast {
        expr: Box<Ast>,
        ty: TypeExpr,
    },
    Int {
        literal: String,
    },
    Float {
        literal: String,
    },
    String {
        literal: String,
    },
    Ident {
        name: String,
        is_type_id: bool,
    },

    Boolean {
        value: bool,
    },

    Binary {
        op: TokenKind,
        left: Box<Ast>,
        right: Box<Ast>,
    },
    Unary {
        op: TokenKind,
        expr: Box<Ast>,
    },

    Block {
        statement: Vec<Statement>,
        single: bool,
    },

    Member {
        field: String,
        object: Box<Ast>,
    },

    Index {
        array: Box<Ast>,
        index: Box<Ast>,
    },

    If {
        condition: Box<Ast>,
        then_br: Box<Ast>,
        else_br: Option<Box<Ast>>,
    },

    While {
        condition: Box<Ast>,
        body: Box<Ast>,
    },

    Return {
        value: Option<Box<Ast>>,
    },

    Call {
        callee: Box<Ast>,
        args: Vec<Ast>,
    },

    StructLiteral {
        name: String,
        fields: Vec<FieldInit>,
    },

    Assign {
        target: Box<Ast>,
        value: Box<Ast>,
    },

    CompoundAssign {
        op: TokenKind,
        target: Box<Ast>,
        value: Box<Ast>,
    },

    Association {
        ty: String,
        name: String,
    },

    VarDecl {
        name: String,
        type_name: Option<TypeExpr>,
        init: Option<Box<Ast>>,
        generic: Option<TypeExpr>,
    },

    Function {
        name: String,
        params: Vec<FunctionParam>,
        owner: Option<String>,
        return_type: Option<TypeExpr>,
        body: Option<Box<Ast>>,
        // ^^ should a function body be a block? maybe
        // but this is useful anyways for functions sig as expressions
        is_extern: bool,
        generics: Vec<GenericField>,
        // TODO: way to represent associated functions (Self).
        // and none associated but with impl. `::` syntax
    },

    TraitDecl {
        name: String,
        generics: Vec<GenericField>,
        functions: Vec<Ast>, // body-less functions. a body should error out.
    },

    ImplDecl {
        trait_name: Option<TypeExpr>, // we can have raw impls
        owner: TypeExpr,
        generics: Vec<GenericField>,
        functions: Vec<Ast>, // bodied functions
    },

    Struct {
        name: String,
        fields: Vec<StructField>,
        is_generic: bool,
        generics: Vec<GenericField>,
    },

    Enum {
        name: String,
        items: Vec<EnumValue>,
        generics: Vec<GenericField>,
    },

    Intrinsic {
        name: String,
        args: Vec<Ast>,
    },

    Module {
        path: String,
        alias: String,
    },

    Program {
        declarations: Vec<Ast>,
    },

    Match {
        expr: Box<Ast>,
        arms: Vec<MatchArm>,
    },

    Variadic {
        name: String,
        expr: Box<TypeExpr>,
    },
}

#[derive(Debug, Clone)]
pub struct Ast {
    pub resolved_type: Option<TypeId>,
    pub resolved_symbol: Option<SymbolId>,
    pub mutable: bool,
    pub kind: AstKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Statement {
    pub stmt: Box<Ast>,
    pub yielding: bool,
}

impl Ast {
    pub fn make(kind: AstKind, span: Span) -> Self {
        Self {
            kind: kind,
            resolved_type: None,
            resolved_symbol: None,
            mutable: false,
            span: span,
        }
    }

    pub fn mutate(&mut self) {
        self.mutable = true;
    }

    pub fn block_value(&self) -> Option<&Ast> {
        match &self.kind {
            AstKind::Block { statement, .. } => statement
                .last()
                .filter(|s| s.yielding)
                .map(|s| s.stmt.as_ref()),
            _ => None,
        }
    }

    pub fn is_statement(&self) -> bool {
        match &self.kind {
            AstKind::Block { single, .. } => *single,
            _ => false,
        }
    }
}

#[derive(Debug, Clone)]
pub enum FunctionParam {
    Receiver(Receiver),
    Named {
        name: String,
        type_name: TypeExpr,
        default_value: Option<Ast>,
        generic: Option<TypeExpr>,
    },
    Variadic {
        name: String,
        ty: TypeExpr,
    },
}

#[derive(Debug, Clone)]
pub struct Receiver {
    pub by_ref: bool,
    pub mutable: bool,
    pub type_name: Option<TypeExpr>,
}

#[derive(Debug, Clone)]
pub struct StructField {
    pub name: String,
    pub type_name: TypeExpr,
}

#[derive(Debug, Clone)]
pub struct MatchArm {
    pub arm: Ast,
    pub expr: Ast,
}

#[derive(Debug, Clone)]
pub struct GenericField {
    pub name: String,
    pub generic: Option<TypeExpr>,
    // should have an empty TypeExpr for now.
}

#[derive(Debug, Clone)]
pub struct FieldInit {
    pub name: String,
    pub value: Ast,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct EnumValue {
    pub name: String,
    pub value: Option<Ast>,
    pub ty: Option<TypeExpr>,
    pub generics: Vec<GenericField>,
}

#[derive(Debug)]
pub struct Parser<'a> {
    tokens: Lexer<'a>,
    lookahead: VecDeque<Token>,
    pub last_end: usize, // TODO: make getter
}

#[derive(Debug)]
pub struct ParserError {
    pub message: String,
}

impl<'a> Parser<'a> {
    pub fn new(lexer: lexer::Lexer<'a>) -> Self {
        Self {
            tokens: lexer,
            lookahead: VecDeque::new(),
            last_end: 0,
        }
    }

    fn peek_nth(&mut self, n: usize) -> Option<&Token> {
        while self.lookahead.len() <= n {
            let token = self.tokens.next()?;
            self.lookahead.push_back(token);
        }
        self.lookahead.get(n)
    }

    fn check_nth(&mut self, n: usize, kind: TokenKind) -> bool {
        self.peek_nth(n).is_some_and(|t| t.kind == kind)
    }

    pub fn peek(&mut self) -> Option<Token> {
        self.peek_nth(0).cloned()
    }

    pub fn check(&mut self, kind: TokenKind) -> bool {
        self.check_nth(0, kind)
    }

    pub fn is_end(&mut self) -> bool {
        match self.peek_nth(0) {
            None => true,
            Some(token) => token.kind == TokenKind::Eof,
        }
    }

    pub fn advance(&mut self) -> Token {
        let token = match self.lookahead.pop_front() {
            Some(token) => token,
            None => self.tokens.next().expect("iterator already ended!"),
        };
        self.last_end = token.span.end;
        token
    }

    pub fn r#match(&mut self, kind: TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    pub fn expect(&mut self, kind: TokenKind) -> Result<Token, ParserError> {
        if self.check(kind.clone()) {
            Ok(self.advance())
        } else {
            Err(ParserError {
                message: format!("Expected: `{:?}` found `{:?}`", kind, self.peek(),),
            })
        }
    }

    pub fn parse_expression(&mut self) -> Result<Ast, ParserError> {
        self.parse_assignment()
    }

    fn parse_primary(&mut self) -> Result<Ast, ParserError> {
        /*
         *  1
         *  1.003
         *  "Hello, World"
         *  (3.5)
         */
        use AstKind::*;

        if self.is_end() {
            return Err(ParserError {
                message: "expected an expression, found end of input".into(),
            });
        }

        if self.check(TokenKind::LCurly) {
            return self.parse_block();
        }

        if self.check(TokenKind::If) {
            return self.parse_if();
        }

        if self.check(TokenKind::Match) {
            return self.parse_match();
        }

        if self.check(TokenKind::At) {
            return self.parse_intrinsic();
        }

        let token = self.advance();
        let span = token.span;

        let kind = match token.kind {
            TokenKind::Int => Int {
                literal: token.text,
            },
            TokenKind::Float => Float {
                literal: token.text,
            },
            TokenKind::String => String {
                literal: token.text,
            },

            TokenKind::True => Boolean { value: true },
            TokenKind::False => Boolean { value: false },

            TokenKind::Ident
                if self.check_nth(0, TokenKind::LCurly)
                    && self.check_nth(1, TokenKind::Ident)
                    && self.check_nth(2, TokenKind::Colon) =>
            {
                return self.parse_struct_literal(token);
            }

            TokenKind::Ident => Ident {
                name: token.text,
                is_type_id: false,
            },
            TokenKind::Selff => Ident {
                name: token.text,
                is_type_id: false,
            },
            TokenKind::LParen => {
                let expr = self.parse_expression()?;
                self.expect(TokenKind::RParen)?;
                return Ok(expr);
            }

            _ => {
                return Err(ParserError {
                    message: format!("Expected an expression, found {:?}", token.kind,),
                });
            }
        };
        Ok(Ast::make(kind, span))
    }

    pub(super) fn parse_call_args(&mut self) -> Result<(Vec<Ast>, usize), ParserError> {
        self.expect(TokenKind::LParen)?;

        let mut args = Vec::new();
        if !self.check(TokenKind::RParen) {
            loop {
                args.push(self.parse_expression()?);
                if !self.r#match(TokenKind::Comma) {
                    break;
                }
            }
        }

        let closing = self.expect(TokenKind::RParen)?;
        Ok((args, closing.span.end))
    }

    fn parse_postfix(&mut self) -> Result<Ast, ParserError> {
        /*
         * Post-fix operations
         * x[0]
         * f(x, y, z)
         * vec.x
         * Vec::new()
         */
        let mut expr = self.parse_primary()?;

        let span = expr.span;

        loop {
            if self.check(TokenKind::LParen) {
                let (args, end) = self.parse_call_args()?;

                let span = Span {
                    start: expr.span.start,
                    end,
                };

                expr = Ast::make(
                    AstKind::Call {
                        callee: Box::new(expr),
                        args,
                    },
                    span,
                );
            } else if self.r#match(TokenKind::LSquare) {
                let index = self.parse_expression()?;
                let closing = self.expect(TokenKind::RSquare)?;

                let span = Span {
                    start: expr.span.start,
                    end: closing.span.end,
                };
                expr = Ast::make(
                    AstKind::Index {
                        array: Box::new(expr),
                        index: Box::new(index),
                    },
                    span,
                )
            } else if self.r#match(TokenKind::Dot) {
                let field = self.expect(TokenKind::Ident)?;

                expr = Ast::make(
                    AstKind::Member {
                        field: field.text,
                        object: Box::new(expr),
                    },
                    span,
                )
            } else if self.r#match(TokenKind::ColonColon) {
                if self.r#match(TokenKind::Lt) {
                    let mut depth = 1usize;

                    while depth > 0 {
                        if self.is_end() {
                            return Err(ParserError {
                                message: "unterminated generic arguments".into(),
                            });
                        }

                        match self.advance().kind {
                            TokenKind::Lt => depth += 1,
                            TokenKind::Gt => depth -= 1,
                            _ => {}
                        }
                    }

                    continue;
                }

                let item = self.expect(TokenKind::Ident)?;

                let AstKind::Ident { name: ty, .. } = &expr.kind else {
                    return Err(ParserError {
                        message: "`::` must follow a type name".into(),
                    });
                };
                let ty = ty.clone();

                let span = Span {
                    start: expr.span.start,
                    end: item.span.end,
                };

                expr = Ast::make(
                    AstKind::Association {
                        ty,
                        name: item.text,
                    },
                    span,
                );
            } else {
                break;
            }
        }
        Ok(expr)
    }

    fn parse_unary(&mut self) -> Result<Ast, ParserError> {
        /*
         * -5
         * !(!3)
         */

        use TokenKind::*;

        while self.check(Minus) || self.check(Bang) || self.check(Amp) || self.check(Star) {
            let op = self.advance().kind.clone();
            let expr = self.parse_unary()?;

            let span = expr.span;

            return Ok(Ast::make(
                AstKind::Unary {
                    op,
                    expr: Box::new(expr),
                },
                span,
            ));
        }

        self.parse_postfix()
    }

    fn parse_cast(&mut self) -> Result<Ast, ParserError> {
        /*
         *  NOTE; rust style casting
         *  5 as u32
         */
        let mut expr = self.parse_unary()?;

        while self.r#match(TokenKind::As) {
            let ty = self.parse_type_expr()?;

            let span = Span {
                start: expr.span.start,
                end: self.last_end,
            };

            expr = Ast::make(
                AstKind::Cast {
                    expr: Box::new(expr),
                    ty,
                },
                span,
            );
        }

        Ok(expr)
    }

    fn parse_multiplicative(&mut self) -> Result<Ast, ParserError> {
        let mut expr = self.parse_cast()?;

        let span = expr.span;

        while self.check(TokenKind::Star) || self.check(TokenKind::Slash) {
            let op = self.advance().kind.clone();
            let right = self.parse_cast()?;

            expr = Ast::make(
                AstKind::Binary {
                    op,
                    left: Box::new(expr),
                    right: Box::new(right),
                },
                span,
            );
        }

        Ok(expr)
    }

    fn parse_additive(&mut self) -> Result<Ast, ParserError> {
        let mut expr = self.parse_multiplicative()?;
        let span = expr.span;
        while self.check(TokenKind::Plus) || self.check(TokenKind::Minus) {
            let op = self.advance().kind.clone();
            let right = self.parse_multiplicative()?;

            expr = Ast::make(
                AstKind::Binary {
                    op,
                    left: Box::new(expr),
                    right: Box::new(right),
                },
                span,
            );
        }

        Ok(expr)
    }

    fn parse_comparison(&mut self) -> Result<Ast, ParserError> {
        use TokenKind::*;

        let mut expr = self.parse_additive()?;
        let span = expr.span;

        while self.check(Lt) || self.check(Gt) || self.check(GtEq) || self.check(LtEq) {
            let op = self.advance().kind.clone();
            let right = self.parse_additive()?;

            expr = Ast::make(
                AstKind::Binary {
                    op,
                    left: Box::new(expr),
                    right: Box::new(right),
                },
                span,
            );
        }

        Ok(expr)
    }

    fn parse_equality(&mut self) -> Result<Ast, ParserError> {
        use TokenKind::*;

        let mut expr = self.parse_comparison()?;
        let span = expr.span;

        while self.check(EqEq) || self.check(NEq) {
            let op = self.advance().kind.clone();
            let right = self.parse_comparison()?;

            expr = Ast::make(
                AstKind::Binary {
                    op,
                    left: Box::new(expr),
                    right: Box::new(right),
                },
                span,
            );
        }

        Ok(expr)
    }

    fn parse_logical_and(&mut self) -> Result<Ast, ParserError> {
        /*
         *  NOTE
         *  (5 > 3) && (8 > 2)
         *  (5 > 3) and (8 > 2)
         */

        let mut expr = self.parse_equality()?;
        let span = expr.span;

        while self.check(TokenKind::And) || self.check(TokenKind::AndText) {
            let op = self.advance().kind.clone();
            let right = self.parse_equality()?;

            expr = Ast::make(
                AstKind::Binary {
                    op,
                    left: Box::new(expr),
                    right: Box::new(right),
                },
                span,
            );
        }

        Ok(expr)
    }

    pub fn parse_logical_or(&mut self) -> Result<Ast, ParserError> {
        /*
         *  NOTE
         *  (5 > 3) || (8 > 2)
         *  (5 > 3) or (8 > 2)
         */

        let mut expr = self.parse_logical_and()?;
        let span = expr.span;

        while self.check(TokenKind::Or) || self.check(TokenKind::OrText) {
            let op = self.advance().kind.clone();
            let right = self.parse_logical_and()?;

            expr = Ast::make(
                AstKind::Binary {
                    op,
                    left: Box::new(expr),
                    right: Box::new(right),
                },
                span,
            );
        }

        Ok(expr)
    }

    pub fn parse_program(&mut self) -> Result<Ast, ParserError> {
        let mut declarations = Vec::new();

        while !self.is_end() {
            declarations.push(self.parse_declaration()?);
        }

        Ok(Ast::make(
            AstKind::Program { declarations },
            Span { start: 0, end: 0 },
        ))
    }

    pub fn parse_check2(&mut self, tokens: &[Qualification]) -> Result<(), ParserError> {
        use Qualification::*;

        for token in tokens.iter() {
            match token {
                Required(tok) => {
                    self.expect(tok.clone())?;
                }
                Optional(tok) => {
                    self.r#match(tok.clone());
                }
            }
        }
        Ok(())
    }
}
