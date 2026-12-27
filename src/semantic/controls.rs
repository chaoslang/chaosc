use crate::lexer::TokenKind;
use crate::parser::{Ast, AstKind};
use crate::semantic::*;
use crate::types::TypeId;

impl SemanticAnalyzer {
    fn bind_pattern(
        &mut self,
        pattern: &mut Ast,
        scrutinee_ty: TypeId,
    ) -> Result<(), SemanticError> {
        use AstKind::*;
        use SymbolKind::*;

        let span = pattern.span;

        match &mut pattern.kind {
            Ident { name, .. } => {
                if let Some((_symbol, payload)) = self.enum_variant(scrutinee_ty, name) {
                    if payload.is_some() {
                        return Err(SemanticError {
                            message: format!("variant `{name}` expects a payload"),
                            span: Some(span),
                        });
                    }
                } else if name != "_" {
                    let id = self.declare(Symbol {
                        name: name.clone(),
                        kind: Variable,
                        mutable: false,
                        ty: scrutinee_ty,
                        span,
                    })?;
                    pattern.resolved_symbol = Some(id);
                }

                pattern.resolved_type = Some(scrutinee_ty);
                Ok(())
            }

            Call { callee, args } => {
                let AstKind::Ident { name, .. } = &callee.kind else {
                    return Err(SemanticError {
                        message: "match pattern must name an enum variant".into(),
                        span: Some(span),
                    });
                };
                let name = name.clone();

                let Some((symbol, payload)) = self.enum_variant(scrutinee_ty, &name) else {
                    return Err(SemanticError {
                        message: format!("unknown enum variant `{name}`"),
                        span: Some(span),
                    });
                };

                let Some(payload) = payload else {
                    return Err(SemanticError {
                        message: format!("variant `{name}` has no payload"),
                        span: Some(span),
                    });
                };

                if args.len() != 1 {
                    return Err(SemanticError {
                        message: format!("variant `{name}` expects 1 binding"),
                        span: Some(span),
                    });
                }

                let argument = &mut args[0];

                let AstKind::Ident { name: binding, .. } = &mut argument.kind else {
                    return Err(SemanticError {
                        message: "variant payload pattern must be an identifier".into(),
                        span: Some(argument.span),
                    });
                };

                if binding != "_" {
                    let id = self.declare(Symbol {
                        name: binding.clone(),
                        kind: Variable,
                        mutable: false,
                        ty: payload,
                        span: argument.span,
                    })?;
                    argument.resolved_symbol = Some(id);
                }

                argument.resolved_type = Some(payload);
                callee.resolved_symbol = Some(symbol);
                callee.resolved_type = Some(scrutinee_ty);
                pattern.resolved_type = Some(scrutinee_ty);

                Ok(())
            }

            Int { .. }
            | Float { .. }
            | String { .. }
            | Boolean { .. }
            | Unary {
                op: TokenKind::Minus,
                ..
            } => {
                self.check_ast(pattern)?;
                let actual = self.check_literal(pattern, scrutinee_ty)?;
                self.expect_type(scrutinee_ty, actual)
                    .map_err(|e| e.with_span(span))
            }

            _ => Err(SemanticError {
                message: "unsupported match pattern".into(),
                span: Some(span),
            }),
        }
    }

    pub(super) fn check_match(
        &mut self,
        checked: &mut Ast,
        arms: &mut [crate::parser::MatchArm],
    ) -> Result<TypeId, SemanticError> {
        let mut checked_ty = self.check_ast(checked)?;

        while let TypeKind::Pointer(pointee) = self.type_kind(checked_ty) {
            checked_ty = *pointee;
        }

        if arms.is_empty() {
            return Ok(self.builtin_type("void"));
        }

        let mut result_ty = None;

        for arm in arms.iter_mut() {
            self.push_scope();

            self.bind_pattern(&mut arm.arm, checked_ty)?;
            let arm_ty = self.check_ast(&mut arm.expr)?;

            match result_ty {
                Some(expected) => self
                    .expect_type(expected, arm_ty)
                    .map_err(|e| e.with_span(arm.expr.span))?,

                None => result_ty = Some(arm_ty),
            }

            self.pop_scope();
        }

        Ok(result_ty.unwrap_or_else(|| self.builtin_type("void")))
    }

}
