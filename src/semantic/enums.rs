use crate::parser::AstKind;
use crate::semantic::*;
use crate::types::{Span, SymbolId, TypeId};
use std::collections::HashMap;

impl SemanticAnalyzer {
    pub(super) fn enum_variant(&self, ty: TypeId, name: &str) -> Option<(SymbolId, Option<TypeId>)> {
        let TypeKind::Enum(data) = self.type_kind(ty) else {
            return None;
        };

        data.variants
            .iter()
            .find(|variant| variant.name == name)
            .map(|variant| (data.symbol, variant.adt))
    }

    pub(super) fn enum_variant_type(&mut self, enum_ty: TypeId, payload: Option<TypeId>) -> TypeId {
        match payload {
            Some(payload) => self.add_type(TypeKind::Function(FunctionData {
                parameters: vec![payload],
                variadic: None,
                return_type: enum_ty,
                generic_fields: HashMap::new(),
                is_generic: false,
            })),

            None => enum_ty,
        }
    }

    pub(super) fn check_enum_items(
        &mut self,
        name: &str,
        symbol: SymbolId,
        items: &[crate::parser::EnumValue],
        generics: &[crate::parser::GenericField],
        span: Span,
    ) -> Result<(Vec<EnumVariant>, HashMap<GenericField, TempId>), SemanticError> {
        let generic_fields = self.declare_generics(symbol, generics, span)?;

        let mut variants: Vec<EnumVariant> = Vec::with_capacity(items.len());
        let mut next_id = 0usize;

        for item in items.iter() {
            if variants.iter().any(|existing| existing.name == item.name) {
                return Err(SemanticError {
                    message: format!("duplicate variant `{}` in enum `{name}`", item.name),
                    span: Some(span),
                });
            }

            let payload = match item.ty.as_ref() {
                Some(annotation) => {
                    let ty = self
                        .resolve_type_expr(annotation)
                        .map_err(|e| e.with_span(span))?;

                    if ty == self.builtin_type("void") {
                        return Err(SemanticError {
                            message: format!(
                                "variant `{}` payload cannot have type void",
                                item.name
                            ),
                            span: Some(span),
                        });
                    }

                    Some(ty)
                }

                None => None,
            };

            let id = match &item.value {
                Some(value) => match &value.kind {
                    AstKind::Int { literal } => {
                        literal.parse::<usize>().map_err(|_| SemanticError {
                            message: format!("enum value `{literal}` is out of range"),
                            span: Some(value.span),
                        })?
                    }

                    _ => {
                        return Err(SemanticError {
                            message: "enum values must be integer literals".into(),
                            span: Some(value.span),
                        });
                    }
                },
                None => next_id,
            };

            next_id = id.saturating_add(1);

            variants.push(EnumVariant {
                name: item.name.clone(),
                id,
                adt: payload,
            });
        }

        Ok((variants, generic_fields))
    }

}
