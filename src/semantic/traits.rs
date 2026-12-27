use crate::parser::{Ast, AstKind};
use crate::semantic::*;
use crate::types::{Span, SymbolId, TypeId};

impl SemanticAnalyzer {
    pub(super) fn resolve_trait_type(&self, name: &str) -> Result<TypeId, SemanticError> {
        let id = self.lookup(name).ok_or_else(|| SemanticError {
            message: format!("unknown trait `{name}`"),
            span: None,
        })?;

        let symbol = self.symbol(id);

        match &symbol.kind {
            SymbolKind::Trait => Ok(symbol.ty),

            _ => Err(SemanticError {
                message: format!("`{name}` is not a trait"),
                span: None,
            }),
        }
    }

    pub(super) fn check_trait_functions(
        &mut self,
        symbol: SymbolId,
        generics: &[crate::parser::GenericField],
        functions: &mut [Ast],
        trait_ty: TypeId,
        span: Span,
    ) -> Result<(), SemanticError> {
        let generic_fields = self.declare_generics(symbol, generics, span)?;

        if let TypeKind::Trait(data) = &mut self.types[trait_ty.0] {
            data.generic_fields = generic_fields;
        }

        for function in functions.iter_mut() {
            if !matches!(&function.kind, AstKind::Function { body: None, .. }) {
                return Err(SemanticError {
                    message: "trait functions cannot have a body".into(),
                    span: Some(function.span),
                });
            }

            self.declare_function(function)?;

            let id = function
                .resolved_symbol
                .expect("declared function has a symbol");
            let function_name = self.symbol(id).name.clone();

            self.associations
                .entry(trait_ty)
                .or_default()
                .insert(function_name, id);
        }

        Ok(())
    }

}
