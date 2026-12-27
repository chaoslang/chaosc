use crate::parser::TypeExpr;
use crate::semantic::*;
use crate::types::TypeId;
use std::collections::HashMap;

impl SemanticAnalyzer {
    pub fn resolve_type_name(&self, name: &str) -> Result<TypeId, SemanticError> {
        use SymbolKind::*;
        if let Some(&ty) = self.builtins.get(name) {
            return Ok(ty);
        }

        let id = self.lookup(name).ok_or_else(|| SemanticError {
            message: format!("unknown type `{name}`"),
            span: None,
        })?;

        let symbol = self.symbol(id);

        match &symbol.kind {
            Struct | Enum | Trait | TypeAlias | TypeParam => Ok(symbol.ty),

            _ => Err(SemanticError {
                message: format!("`{name}` does not name a type"),
                span: None,
            }),
        }
    }

    pub(crate) fn resolve_type_expr(&mut self, expr: &TypeExpr) -> Result<TypeId, SemanticError> {
        use TypeExpr::*;

        match expr {
            Trait { name } | Impl { name } => self.resolve_trait_type(name),

            SelfType => match self.current_self_type {
                Some(ty) => Ok(ty),
                None => Err(SemanticError {
                    message: "`Self` is only allowed inside a trait or an impl".into(),
                    span: None,
                }),
            },

            Named { name, .. } => self.resolve_type_name(name),

            Pointer(pointee) => {
                let pointee = self.resolve_type_expr(pointee)?;

                Ok(self.add_type(TypeKind::Pointer(pointee)))
            }

            Array { elem, len } => {
                let elem = self.resolve_type_expr(elem)?;

                if elem == self.builtin_type("void") {
                    return Err(SemanticError {
                        message: "array element type cannot be void".into(),
                        span: None,
                    });
                }

                Ok(self.add_type(TypeKind::Array(ArrayData { elem, len: *len })))
            }

            Function {
                parameters,
                return_type,
            } => {
                let mut parameter_types = Vec::with_capacity(parameters.len());

                for (index, parameter) in parameters.iter().enumerate() {
                    let ty = self.resolve_type_expr(parameter)?;

                    if ty == self.builtin_type("void") {
                        return Err(SemanticError {
                            message: format!(
                                "function parameter {} cannot have type void",
                                index + 1,
                            ),
                            span: None,
                        });
                    }

                    parameter_types.push(ty);
                }

                let return_type = self.resolve_type_expr(return_type)?;

                Ok(self.add_type(TypeKind::Function(FunctionData {
                    parameters: parameter_types,
                    variadic: None,
                    return_type,
                    generic_fields: HashMap::new(),
                    is_generic: false,
                })))
            }
        }
    }

}
