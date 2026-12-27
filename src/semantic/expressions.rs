use crate::lexer::TokenKind;
use crate::parser::{Ast, AstKind};
use crate::semantic::*;
use crate::types::TypeId;

impl SemanticAnalyzer {
    pub(super) fn check_binary(
        &self,
        op: TokenKind,
        left: TypeId,
        right: TypeId,
    ) -> Result<TypeId, SemanticError> {
        use TokenKind::*;
        self.expect_type(left, right)?;

        let bool_type = self.builtin_type("bool");

        match op {
            Plus | Minus | Star | Slash if self.is_numeric(left) => Ok(left),

            Lt | LtEq | Gt | GtEq if self.is_numeric(left) => Ok(bool_type),

            EqEq | NEq if self.is_numeric(left) || left == bool_type => Ok(bool_type),

            And | Or if left == bool_type => Ok(bool_type),

            _ => Err(SemanticError {
                message: format!(
                    "operator {:?} cannot be applied to {} and {}",
                    op,
                    self.type_name(left),
                    self.type_name(right),
                ),
                span: None,
            }),
        }
    }

    pub(crate) fn check_literal(
        &mut self,
        ast: &mut Ast,
        expected: TypeId,
    ) -> Result<TypeId, SemanticError> {
        use AstKind::*;

        let actual = ast
            .resolved_type
            .expect("checked expression must have a type");

        let (literal, negative) = match &ast.kind {
            Int { literal } => (literal.clone(), false),
            Unary {
                op: TokenKind::Minus,
                expr,
            } => match &expr.kind {
                Int { literal } => (literal.clone(), true),
                _ => return Ok(actual),
            },
            _ => return Ok(actual),
        };

        let Some((min, max)) = self.int_range(expected) else {
            return Ok(actual);
        };

        let value = literal.parse::<i128>().unwrap_or(i128::MAX);
        let value = if negative { -value } else { value };

        if value < min || value > max {
            return Err(SemanticError {
                message: format!(
                    "literal `{value}` does not fit in {}",
                    self.type_name(expected)
                ),
                span: Some(ast.span),
            });
        }

        if let AstKind::Unary { expr, .. } = &mut ast.kind {
            expr.resolved_type = Some(expected);
        }
        ast.resolved_type = Some(expected);

        Ok(expected)
    }

    fn int_range(&self, ty: TypeId) -> Option<(i128, i128)> {
        use PrimitiveType::*;
        use TypeKind::*;

        let Primitive(primitive) = self.type_kind(ty) else {
            return None;
        };

        Some(match primitive {
            U8  => (0, u8::MAX as i128 ),
            U16 => (0, u16::MAX as i128),
            U32 => (0, u32::MAX as i128),
            U64 => (0, u64::MAX as i128),
            I8  => (i8::MIN as i128,  i8::MAX as i128 ),
            I16 => (i16::MIN as i128, i16::MAX as i128),
            I32 => (i32::MIN as i128, i32::MAX as i128),
            I64 => (i64::MIN as i128, i64::MAX as i128),
           _ => return None,
        })
    }

}
