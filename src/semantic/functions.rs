use crate::parser::{Ast, AstKind, FunctionParam, TypeExpr};
use crate::semantic::*;
use crate::types::{Span, SymbolId, TypeId};

impl SemanticAnalyzer {
    pub(super) fn declare_function(&mut self, ast: &mut Ast) -> Result<(), SemanticError> {
        use TypeKind::*;

        let AstKind::Function {
            name,
            params,
            return_type,
            generics,
            ..
        } = &ast.kind
        else {
            return Err(SemanticError {
                message: "expected a function declaration".into(),
                span: Some(ast.span),
            });
        };

        let span = ast.span;

        let placeholder = self.add_type(Unknown);
        let symbol = self.declare(Symbol {
            name: name.clone(),
            kind: SymbolKind::Function,
            mutable: false,
            ty: placeholder,
            span,
        })?;

        self.push_scope();
        let result = self.check_function_signature(symbol, generics, params, return_type, span);
        self.pop_scope();
        // TODO: push -> do thing -> pop. with single function

        let function_type = result?;

        self.symbol_mut(symbol).ty = function_type;

        ast.resolved_symbol = Some(symbol);
        ast.resolved_type = Some(function_type);

        Ok(())
    }

    fn check_function_signature(
        &mut self,
        symbol: SymbolId,
        generics: &[crate::parser::GenericField],
        params: &[FunctionParam],
        return_type: &Option<TypeExpr>,
        span: Span,
    ) -> Result<TypeId, SemanticError> {
        use FunctionParam::*;

        let generic_fields = self.declare_generics(symbol, generics, span)?;

        let mut parameter_types = Vec::with_capacity(params.len());
        let mut variadic = None;

        for param in params {
            match param {
                Variadic { name, ty } => {
                    if variadic.is_some() {
                        return Err(SemanticError {
                            message: "only one variadic parameter is allowed".into(),
                            span: Some(span),
                        });
                    }

                    let ty = self.resolve_type_expr(ty)?;

                    if ty == self.builtin_type("void") {
                        return Err(SemanticError {
                            message: format!("parameter `{name}` cannot have type void"),
                            span: Some(span),
                        });
                    }

                    variadic = Some(ty);
                }

                Receiver(receiver) => {
                    let self_ty = self.current_self_type.ok_or_else(|| SemanticError {
                        message: "`self` receiver is only allowed in trait or impl methods".into(),
                        span: Some(span),
                    })?;

                    let ty = match receiver.type_name.as_ref() {
                        Some(annotation) => self.resolve_type_expr(annotation)?,
                        None => self_ty,
                    };

                    let ty = if receiver.by_ref {
                        self.add_type(TypeKind::Pointer(ty))
                    } else {
                        ty
                    };

                    parameter_types.push(ty);
                }

                Named {
                    name, type_name, ..
                } => {
                    if variadic.is_some() {
                        return Err(SemanticError {
                            message: format!(
                                "parameter `{name}` cannot follow a variadic parameter"
                            ),
                            span: Some(span),
                        });
                    }

                    let ty = self.resolve_type_expr(type_name)?;

                    if ty == self.builtin_type("void") {
                        return Err(SemanticError {
                            message: format!("parameter `{name}` cannot have type void"),
                            span: Some(span),
                        });
                    }

                    parameter_types.push(ty);
                }
            }
        }

        let return_type = match return_type.as_ref() {
            Some(annotation) => self.resolve_type_expr(annotation)?,
            None => self.builtin_type("void"),
        };

        Ok(self.add_type(TypeKind::Function(FunctionData {
            parameters: parameter_types,
            variadic,
            return_type,
            is_generic: !generics.is_empty(),
            generic_fields,
        })))
    }

    pub(super) fn check_function_body(&mut self, ast: &mut Ast) -> Result<TypeId, SemanticError> {
        use FunctionParam::*;
        use TypeKind::*;

        let span = ast.span;

        let symbol_id = ast.resolved_symbol.ok_or_else(|| SemanticError {
            message: "function must be declared before checking its body".into(),
            span: Some(span),
        })?;

        let function_ty = self.symbol(symbol_id).ty;

        let (parameter_types, variadic, return_ty) = match self.type_kind(function_ty) {
            Function(data) => (data.parameters.clone(), data.variadic, data.return_type),

            _ => {
                return Err(SemanticError {
                    message: "function symbol has a non-function type".into(),
                    span: Some(span),
                });
            }
        };

        let AstKind::Function {
            params,
            body,
            is_extern,
            ..
        } = &mut ast.kind
        else {
            return Err(SemanticError {
                message: "expected a function declaration".into(),
                span: Some(span),
            });
        };

        let expected_params = parameter_types.len() + usize::from(variadic.is_some());

        if params.len() != expected_params {
            return Err(SemanticError {
                message: "function signature does not match its parameters".into(),
                span: Some(span),
            });
        }

        if params.iter().any(|param| {
            matches!(
                param,
                Named {
                    default_value: Some(_),
                    ..
                }
            )
        }) {
            return Err(SemanticError {
                message: "default parameters are not implemented yet".into(),
                span: Some(span),
            });
        }

        if *is_extern {
            if body.is_some() {
                return Err(SemanticError {
                    message: "extern function cannot have a body".into(),
                    span: Some(span),
                });
            }

            ast.resolved_type = Some(function_ty);
            return Ok(function_ty);
        }

        let body = body.as_mut().ok_or_else(|| SemanticError {
            message: "non-extern function must have a body".into(),
            span: Some(span),
        })?;

        let previous_return_type = self.current_ret_type.replace(return_ty);

        self.push_scope();
        let result = self.check_function_body_scoped(
            params,
            body,
            &parameter_types,
            variadic,
            return_ty,
            span,
        );
        self.pop_scope();

        self.current_ret_type = previous_return_type;

        result?;

        ast.resolved_type = Some(function_ty);
        Ok(function_ty)
    }

    fn check_function_body_scoped(
        &mut self,
        params: &[FunctionParam],
        body: &mut Ast,
        parameter_types: &[TypeId],
        variadic: Option<TypeId>,
        return_ty: TypeId,
        span: Span,
    ) -> Result<(), SemanticError> {
        use FunctionParam::*;

        let mut fixed = parameter_types.iter();

        for param in params.iter() {
            match param {
                Named { name, .. } => {
                    let ty = *fixed.next().expect("fixed parameter type");

                    self.declare(Symbol {
                        name: name.clone(),
                        kind: SymbolKind::Parameter,
                        mutable: false,
                        ty,
                        span,
                    })?;
                }

                Receiver(receiver) => {
                    let ty = *fixed.next().expect("receiver type");

                    self.declare(Symbol {
                        name: "self".into(),
                        kind: SymbolKind::Parameter,
                        mutable: receiver.mutable,
                        ty,
                        span,
                    })?;
                }

                Variadic { name, .. } => {
                    let elem = variadic.expect("variadic parameter type");
                    let ty = self.add_type(TypeKind::Array(ArrayData { elem, len: 0 }));

                    self.declare(Symbol {
                        name: name.clone(),
                        kind: SymbolKind::Parameter,
                        mutable: false,
                        ty,
                        span,
                    })?;
                }
            }
        }

        let mut body_ty = self.check_ast(body)?;

        if let AstKind::Block { statement, .. } = &mut body.kind {
            if let Some(last) = statement.last_mut().filter(|entry| entry.yielding) {
                body_ty = self.check_literal(&mut last.stmt, return_ty)?;
                body.resolved_type = Some(body_ty);
            }
        }

        if !Self::does_return(body) {
            self.expect_type(return_ty, body_ty)
                .map_err(|e| e.with_span(body.span))?;
        }

        Ok(())
    }

    fn does_return(ast: &Ast) -> bool {
        use AstKind::*;

        match &ast.kind {
            Return { .. } => true,

            Block { statement, .. } => statement.iter().any(|entry| Self::does_return(&entry.stmt)),

            If {
                then_br,
                else_br: Some(else_br),
                ..
            } => Self::does_return(then_br) && Self::does_return(else_br),

            _ => false,
        }
    }

}
