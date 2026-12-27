use crate::semantic::*;
use crate::types::{Span, TypeId};

impl SemanticAnalyzer {
    pub(super) fn check_variadic(&mut self, span: Span) -> Result<TypeId, SemanticError> {
        Err(SemanticError {
            message: "not implemented yet".into(),
            span: Some(span),
        })
    }
}
