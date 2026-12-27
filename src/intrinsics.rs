use crate::parser::{Ast, AstKind, TypeExpr};
use crate::semantic::{PrimitiveType, SemanticAnalyzer, SemanticError, TypeKind};
use crate::types::{Span, TypeId};

#[derive(Debug, Clone, Copy)]
pub enum Arg {
    Any,
    AnyOf(&'static [PrimitiveType]),
    Exact(PrimitiveType),
    Type,
}

#[derive(Debug, Clone, Copy)]
pub enum Return {
    Builtin(&'static str),
    PtrTo(usize),
}

pub struct Intrinsic {
    pub name: &'static str,
    pub params: &'static [Arg],
    pub ret: Return,
}

const BUILTIN: &[PrimitiveType] = {
    use PrimitiveType::*;
    &[
        I8,
        I16,
        I32,
        I64,
        U8,
        U16,
        U32,
        U64,
        F32,
        F64,
        Boolean,
        String,
    ]
};

pub static INTRINSICS: &[Intrinsic] = &[
    Intrinsic {
        name: "print",
        params: &[Arg::Exact(PrimitiveType::String)],
        ret: Return::Builtin("void"),
    },
    Intrinsic {
        name: "strof",
        params: &[Arg::AnyOf(BUILTIN)],
        ret: Return::Builtin("string"),
    },
    Intrinsic {
        name: "panic",
        params: &[],
        ret: Return::Builtin("void"),
    },
    Intrinsic {
        name: "todo",
        params: &[Arg::Exact(PrimitiveType::String)],
        ret: Return::Builtin("void"),
    },
    Intrinsic {
        name: "alloc",
        params: &[Arg::Type, Arg::Exact(PrimitiveType::U64)],
        ret: Return::PtrTo(0),
    },
];

pub(crate) fn check(
    analyzer: &mut SemanticAnalyzer,
    name: &str,
    args: &mut [Ast],
    span: Span,
) -> Result<TypeId, SemanticError> {
    let intrinsic = INTRINSICS
        .iter()
        .find(|intrinsic| intrinsic.name == name)
        .ok_or_else(|| SemanticError {
            message: format!("unknown intrinsic `@{name}`"),
            span: Some(span),
        })?;

    if args.len() != intrinsic.params.len() {
        return Err(SemanticError {
            message: format!(
                "`@{name}` expects {} argument/s, found {}",
                intrinsic.params.len(),
                args.len(),
            ),
            span: Some(span),
        });
    }

    let mut resolved_types = Vec::with_capacity(args.len());

    for (index, arg) in args.iter_mut().enumerate() {
        match intrinsic.params[index] {
            Arg::Type => {
                let ty = resolve_type_arg(analyzer, arg, name, index)?;
                arg.resolved_type = Some(analyzer.builtin_type("type"));
                resolved_types.push(Some(ty));
            }

            Arg::Any => {
                resolved_types.push(Some(analyzer.check_ast(arg)?));
            }

            Arg::AnyOf(allowed) => {
                let ty = analyzer.check_ast(arg)?;

                let accepted = matches!(
                    analyzer.type_kind(ty),
                    TypeKind::Primitive(primitive) if allowed.contains(primitive)
                );

                if !accepted {
                    return Err(SemanticError {
                        message: format!(
                            "`@{name}` cannot accept a value of type {} for argument {}",
                            analyzer.type_name(ty),
                            index + 1,
                        ),
                        span: Some(arg.span),
                    });
                }

                resolved_types.push(Some(ty));
            }

            Arg::Exact(expected) => {
                let expected_ty = analyzer.builtin_type(primitive_name(expected));

                analyzer.check_ast(arg)?;
                let ty = analyzer.check_literal(arg, expected_ty)?;

                analyzer
                    .expect_type(expected_ty, ty)
                    .map_err(|error| error.with_span(arg.span))?;

                resolved_types.push(Some(ty));
            }
        }
    }

    let ty = match intrinsic.ret {
        Return::Builtin(name) => analyzer.builtin_type(name),

        Return::PtrTo(index) => {
            let pointee = resolved_types[index]
                .expect("an intrinsic's pointer return must come from a type argument");

            analyzer.add_type(TypeKind::Pointer(pointee))
        }
    };

    Ok(ty)
}

fn resolve_type_arg(
    analyzer: &mut SemanticAnalyzer,
    arg: &mut Ast,
    intrinsic: &str,
    index: usize,
) -> Result<TypeId, SemanticError> {
    let AstKind::Ident { name, .. } = &arg.kind else {
        return Err(SemanticError {
            message: format!(
                "argument {} of `@{intrinsic}` must be a type name",
                index + 1,
            ),
            span: Some(arg.span),
        });
    };

    analyzer
        .resolve_type_expr(&TypeExpr::Named {
            name: name.clone(),
            generic: None,
        })
        .map_err(|error| error.with_span(arg.span))
}

fn primitive_name(ty: PrimitiveType) -> &'static str {
    use PrimitiveType::*;

    match ty {
        I8 => "i8",
        I16 => "i16",
        I32 => "i32",
        I64 => "i64",
        U8 => "u8",
        U16 => "u16",
        U32 => "u32",
        U64 => "u64",
        F32 => "f32",
        F64 => "f64",
        Boolean => "bool",
        Void => "void",
        Type => "type",
        String => "string",
    }
}
