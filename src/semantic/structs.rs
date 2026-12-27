use crate::parser::{GenericField, StructField as pStructField};
use crate::semantic::*;
use crate::types::{Span, SymbolId, TypeId};

impl SemanticAnalyzer {
    pub(super) fn check_struct_fields(
        &mut self,
        name: &str,
        symbol: SymbolId,
        struct_ty: TypeId,
        fields: &[pStructField],
        generics: &[GenericField],
        span: Span,
    ) -> Result<(), SemanticError> {
        let mut checked: Vec<StructField> = Vec::with_capacity(fields.len());
        let unchecked = self.declare_generics(symbol, generics, span)?;

        for field in fields.iter() {
            if checked.iter().any(|existing| existing.name == field.name) {
                return Err(SemanticError {
                    message: format!("duplicate field `{}` in struct `{name}`", field.name),
                    span: Some(span),
                });
            }

            let real = self
                .resolve_type_expr(&field.type_name)
                .map_err(|e| e.with_span(span))?;

            if real == self.builtin_type("void") {
                return Err(SemanticError {
                    message: format!("field `{}` cannot have type void", field.name),
                    span: Some(span),
                });
            }

            if real == struct_ty {
                return Err(SemanticError {
                    message: format!("struct `{name}` cannot contain itself"),
                    span: Some(span),
                });
            }

            checked.push(StructField {
                name: field.name.clone(),
                ty: real,
            });
        }

        if let TypeKind::Struct(data) = &mut self.types[struct_ty.0] {
            data.fields = checked;
            data.generic_fields = unchecked;
        }

        Ok(())
    }

}
