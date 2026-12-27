use crate::parser::Ast;
use crate::semantic::*;
use crate::types::{Span, SymbolId, TypeId};

impl SemanticAnalyzer {
    pub(super) fn check_impl_functions(
        &mut self,
        owner_symbol: Option<SymbolId>,
        generics: &[crate::parser::GenericField],
        functions: &mut [Ast],
        owner_ty: TypeId,
        span: Span,
    ) -> Result<(), SemanticError> {
        if !generics.is_empty() {
            let Some(owner_symbol) = owner_symbol else {
                return Err(SemanticError {
                    message: "generic impls require a struct, enum or trait type".into(),
                    span: Some(span),
                });
            };

            self.declare_generics(owner_symbol, generics, span)?;
        }

        for function in functions.iter_mut() {
            self.declare_function(function)?;
            self.check_function_body(function)?;

            let id = function
                .resolved_symbol
                .expect("declared function has a symbol");
            let function_name = self.symbol(id).name.clone();

            self.associations
                .entry(owner_ty)
                .or_default()
                .insert(function_name, id);
        }

        Ok(())
    }

}
