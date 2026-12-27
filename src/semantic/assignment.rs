use crate::lexer::TokenKind;
use crate::parser::{Ast, AstKind};
use crate::semantic::*;
use crate::types::TypeId;

impl SemanticAnalyzer {
    pub(super) fn check_assignment_target(&mut self, target: &mut Ast) -> Result<TypeId, SemanticError> {
        let ty = self.check_ast(target)?;
        self.check_mutable(target)?;
        Ok(ty)
    }

    fn check_mutable(&self, target: &Ast) -> Result<(), SemanticError> {
        use AstKind::*;
        use SymbolKind::*;
        use TokenKind::Star;
        use TypeKind::*;

        match &target.kind {
            Ident { .. } | Member { .. } if target.resolved_symbol.is_some() => {
                let symbol = self.symbol(target.resolved_symbol.unwrap());

                if !matches!(&symbol.kind, Variable | Parameter) {
                    return Err(SemanticError {
                        message: format!("`{}` is not a variable", symbol.name),
                        span: Some(target.span),
                    });
                }

                if !symbol.mutable {
                    return Err(SemanticError {
                        message: format!("cannot assign to immutable value `{}`", symbol.name),
                        span: Some(target.span),
                    });
                }

                Ok(())
            }

            Unary { op: Star, .. } => Ok(()),

            Member { object, .. } | Index { array: object, .. } => {
                let object_ty = object.resolved_type.expect("object must have a type");

                if matches!(self.type_kind(object_ty), Pointer(_)) {
                    return Ok(());
                }

                self.check_mutable(object)
            }

            _ => Err(SemanticError {
                message: "cannot assign to this expression".into(),
                span: Some(target.span),
            }),
        }
    }

}
