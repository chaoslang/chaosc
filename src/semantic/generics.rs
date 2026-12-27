use crate::semantic::*;
use crate::types::{Span, SymbolId};
use std::collections::HashMap;

impl SemanticAnalyzer {
    pub(super) fn declare_generics(
        &mut self,
        owner: SymbolId,
        generics: &[crate::parser::GenericField],
        span: Span,
    ) -> Result<HashMap<GenericField, TempId>, SemanticError> {
        use SymbolKind::*;
        use TypeKind::*;

        let mut fields = HashMap::with_capacity(generics.len());

        for (index, generic) in generics.iter().enumerate() {
            let ty = self.add_type(Generic(GenericData {
                owner,
                index: index as u64,
            }));

            self.declare(Symbol {
                name: generic.name.clone(),
                kind: TypeParam,
                mutable: false,
                ty,
                span,
            })?;

            fields.insert(
                GenericField {
                    name: generic.name.clone(),
                },
                index as TempId,
            );
        }

        Ok(fields)
    }

}
