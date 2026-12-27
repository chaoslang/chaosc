use crate::parser::Ast;
use crate::semantic::*;
use crate::types::{Span, TypeId};

impl SemanticAnalyzer {
    pub(super) fn check_intrinsic(
        &mut self,
        name: &str,
        args: &mut [Ast],
        span: Span,
    ) -> Result<TypeId, SemanticError> {
        crate::intrinsics::check(self, name, args, span)
    }
}
