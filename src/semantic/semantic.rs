use crate::lexer::TokenKind;
use crate::parser::{Ast, AstKind};
use crate::types::{Span, SymbolId, TypeId};
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrimitiveType {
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
    Void,
    Type,
    String,
}

impl fmt::Debug for PrimitiveType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use PrimitiveType::*;
        let name = match self {
            I8  => "i8",
            I16 => "i16",
            I32 => "i32",
            I64 => "i64",
            U8  => "u8",
            U16 => "u16",
            U32 => "u32",
            U64 => "u64",
            F32 => "f32",
            F64 => "f64",
            Void => "void",
            Type => "type",
            Boolean => "bool",
            Self::String => "string",
        };

        f.write_str(name)
    }
}

#[derive(Debug, Clone)]
pub struct ArrayData {
    pub elem: TypeId,
    pub len: usize,
}

#[derive(Debug)]
pub struct FunctionData {
    pub parameters: Vec<TypeId>,
    pub variadic: Option<TypeId>,
    pub return_type: TypeId,
    pub generic_fields: HashMap<GenericField, TempId>,
    pub is_generic: bool,
}

#[derive(Debug, Clone)]
pub struct StructField {
    pub name: String,
    pub ty: TypeId, // (can be temporary placeholder)
}

#[derive(Debug, Hash, Eq, PartialEq, Clone)]
pub struct GenericField {
    pub name: String,
}

pub(crate) type TempId = u64;

#[derive(Debug, Clone)]
pub struct StructData {
    pub symbol: SymbolId,
    pub fields: Vec<StructField>,
    pub generic_fields: HashMap<GenericField, TempId>, // each stands for a temporary types
    pub is_generic: bool,
}

#[derive(Debug)]
pub struct EnumVariant {
    pub name: String,
    pub id: usize, // we could need custom enum types later
    pub adt: Option<TypeId>,
}

#[derive(Debug)]
pub struct EnumData {
    pub symbol: SymbolId,
    pub variants: Vec<EnumVariant>,
    pub generic_fields: HashMap<GenericField, TempId>,
    pub is_generic: bool,
}

#[derive(Debug)]
pub struct TraitData {
    pub symbol: SymbolId,
    pub generic_fields: HashMap<GenericField, TempId>,
    pub is_generic: bool,
}

#[derive(Debug)]
pub struct GenericData {
    pub owner: SymbolId,
    pub index: u64, // might need a type alias.
}

pub enum TypeKind {
    Primitive(PrimitiveType),
    Array(ArrayData),
    Function(FunctionData),
    Struct(StructData),
    Enum(EnumData),
    Trait(TraitData),
    Generic(GenericData),
    Pointer(TypeId),
    Type,
    Unknown,
}

impl fmt::Debug for TypeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use TypeKind::*;
        match self {
            Type => f.write_str("Type"),
            Unknown          => f.write_str("Unknown"),
            Primitive(value) => fmt::Debug::fmt(value, f),
            Array(value)    => f.debug_tuple("Array").field(value).finish(),
            Function(value) => f.debug_tuple("Function").field(value).finish(),
            Struct(value)   => f.debug_tuple("Struct").field(value).finish(),
            Enum(value)     => f.debug_tuple("Enum").field(value).finish(),
            Trait(value)    => f.debug_tuple("Trait").field(value).finish(),
            Pointer(value)  => f.debug_tuple("Pointer").field(value).finish(),
            Generic(value)  => f.debug_tuple("Generic").field(value).finish(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum TypeKey {
    Primitive(PrimitiveType),
    Array {
        elem: TypeId,
        len: usize,
    },
    Function {
        parameters: Vec<TypeId>,
        variadic: Option<TypeId>,
        return_type: TypeId,
    },
    Struct(SymbolId),
    Enum(SymbolId),
    Trait(SymbolId),
    Pointer(TypeId),
    Generic {
        owner: SymbolId,
        index: u64,
    },
    Type,
    Unknown,
}

#[derive(Debug)]
pub enum SymbolKind {
    Variable,
    Parameter,
    Function,
    Struct,
    Enum,
    Trait,
    TypeAlias,
    TypeParam,
    Module(usize),
}

#[derive(Debug)]
pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    pub mutable: bool,
    pub ty: TypeId,
    pub span: Span,
}

#[derive(Debug)]
pub struct SemanticError {
    pub message: String,
    pub span: Option<Span>,
}

impl SemanticError {
    pub fn with_span(mut self, span: Span) -> Self {
        if self.span.is_none() {
            self.span = Some(span);
        }

        self
    }
}

pub struct SemanticAnalyzer {
    pub(super) scopes: Vec<HashMap<String, SymbolId>>,
    pub(super) symbols: Vec<Symbol>,
    pub(super) types: Vec<TypeKind>,
    pub builtins: HashMap<String, TypeId>,
    type_ids: HashMap<TypeKey, TypeId>,
    pub(super) current_ret_type: Option<TypeId>,
    pub(super) current_self_type: Option<TypeId>,
    pub(super) associations: HashMap<TypeId, HashMap<String, SymbolId>>,
    pub(super) modules: Vec<HashMap<String, SymbolId>>,
    pub(super) loaded: HashMap<PathBuf, usize>,
    pub(super) loading: HashSet<PathBuf>,
    pub imported: Vec<Ast>,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        let mut analyzer = Self {
            scopes: vec![HashMap::new()],
            symbols: Vec::new(),
            types: Vec::new(),
            builtins: HashMap::new(),
            type_ids: HashMap::new(),
            current_ret_type: None,
            current_self_type: None,
            associations: HashMap::new(),
            modules: Vec::new(),
            loaded: HashMap::new(),
            loading: HashSet::new(),
            imported: Vec::new(),
        };

        use PrimitiveType::*;
        use TypeKind::*;

        let prim_types = [
            ( "i8"    , Primitive(I8)),
            ( "i16"   , Primitive(I16)),
            ( "i32"   , Primitive(I32)),
            ( "i64"   , Primitive(I64)),
            ( "u8"    , Primitive(U8)),
            ( "u16"   , Primitive(U16)),
            ( "u32"   , Primitive(U32)),
            ( "u64"   , Primitive(U64)),
            ( "f32"   , Primitive(F32)),
            ( "f64"   , Primitive(F64)),
            ( "bool"  , Primitive(Boolean)),
            ( "string", Primitive(String)),
            ( "void"  , Primitive(Void)),
            ( "type"  , Primitive(PrimitiveType::Type)),
        ];

        for (name, kind) in prim_types {
            let id = analyzer.add_type(kind);
            analyzer.builtins.insert(name.into(), id);
        }

        analyzer
    }

    pub(super) fn is_numeric(&self, ty: TypeId) -> bool {
        use PrimitiveType::*;
        use TypeKind::*;

        matches!(
            &self.types[ty.0],
            Primitive(I8 | I16 | I32 | I64 | U8 | U16 | U32 | U64 | F32 | F64)
        )
    }

    pub(super) fn is_integer(&self, ty: TypeId) -> bool {
        use PrimitiveType::*;
        use TypeKind::*;

        matches!(
            &self.types[ty.0],
            Primitive(I8 | I16 | I32 | I64 | U8 | U16 | U32 | U64)
        )
    }

    pub fn add_type(&mut self, kind: TypeKind) -> TypeId {
        use TypeKey::*;
        let key = match &kind {
            TypeKind::Primitive(primitive) => Primitive(*primitive),
            TypeKind::Array(data) => Array {
                elem: data.elem,
                len: data.len,
            },
            TypeKind::Function(data) => Function {
                parameters: data.parameters.clone(),
                variadic: data.variadic,
                return_type: data.return_type,
            },
            TypeKind::Generic(data) => Generic {
                owner: data.owner,
                index: data.index,
            },
            TypeKind::Struct(data) => Struct(data.symbol),
            TypeKind::Enum(data) => Enum(data.symbol),
            TypeKind::Trait(data) => Trait(data.symbol),
            TypeKind::Pointer(pointee) => Pointer(*pointee),
            TypeKind::Type => Type,
            TypeKind::Unknown => Unknown,
        };

        if let Some(&id) = self.type_ids.get(&key) {
            return id;
        }

        let id = TypeId(self.types.len());

        self.types.push(kind);
        self.type_ids.insert(key, id);

        id
    }

    pub fn type_kind(&self, id: TypeId) -> &TypeKind {
        &self.types[id.0]
    }

    pub fn type_name(&self, ty: TypeId) -> String {
        use TypeKind::*;
        match self.type_kind(ty) {
            Primitive(primitive) => format!("{primitive:?}"),

            Array(data) => {
                format!("[{}; {}]", self.type_name(data.elem), data.len)
            }

            Function(data) => {
                let mut parameters = data
                    .parameters
                    .iter()
                    .map(|&parameter| self.type_name(parameter))
                    .collect::<Vec<String>>();

                if let Some(variadic) = data.variadic {
                    parameters.push(format!("...{}", self.type_name(variadic)));
                }

                format!(
                    "fn({}): {}",
                    parameters.join(", "),
                    self.type_name(data.return_type)
                )
            }

            Struct(data) => self.symbol(data.symbol).name.clone(),

            Enum(data) => self.symbol(data.symbol).name.clone(),

            Trait(data) => self.symbol(data.symbol).name.clone(),

            Generic(generic) => {
                let name = match self.type_kind(self.symbol(generic.owner).ty) {
                    Struct(data) => data
                        .generic_fields
                        .iter()
                        .find(|(_, index)| **index == generic.index)
                        .map(|(field, _)| field.name.clone()),

                    Enum(data) => data
                        .generic_fields
                        .iter()
                        .find(|(_, index)| **index == generic.index)
                        .map(|(field, _)| field.name.clone()),

                    Trait(data) => data
                        .generic_fields
                        .iter()
                        .find(|(_, index)| **index == generic.index)
                        .map(|(field, _)| field.name.clone()),

                    _ => None,
                };

                name.unwrap_or_else(|| format!("T{}", generic.index))
            }

            Pointer(pointee) => format!("*{}", self.type_name(*pointee)),

            Type => "type".into(),

            Unknown => "<unknown>".into(),
        }
    }

    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn pop_scope(&mut self) -> Option<HashMap<String, SymbolId>> {
        if self.scopes.len() <= 1 {
            return None;
        }
        self.scopes.pop()
    }

    pub fn declare(&mut self, symbol: Symbol) -> Result<SymbolId, SemanticError> {
        let scope = self.scopes.last_mut().expect("no scope");

        if scope.contains_key(&symbol.name) {
            return Err(SemanticError {
                message: format!("`{}` is already declared in this scope", symbol.name),
                span: Some(symbol.span),
            });
        }

        let id = SymbolId(self.symbols.len());
        scope.insert(symbol.name.clone(), id);
        self.symbols.push(symbol);
        Ok(id)
    }

    pub fn lookup(&self, name: &str) -> Option<SymbolId> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).copied())
        // ^^ feel like this is a stupid way to do it but cant think of anything better
    }

    pub fn symbol(&self, id: SymbolId) -> &Symbol {
        &self.symbols[id.0]
    }

    pub fn symbol_mut(&mut self, id: SymbolId) -> &mut Symbol {
        &mut self.symbols[id.0]
    }

    pub(super) fn types_compatible(&self, expected: TypeId, actual: TypeId) -> bool {
        use TypeKind::*;

        if expected == actual {
            return true;
        }

        match (self.type_kind(expected), self.type_kind(actual)) {
            (Generic(_), _) | (_, Generic(_)) => true,

            (Primitive(_), Primitive(_)) => {
                self.is_numeric(expected) && self.is_numeric(actual)
            }

            (Pointer(expected), Pointer(actual)) => self.types_compatible(*expected, *actual),

            (Array(expected), Array(actual)) => {
                if expected.len != actual.len {
                    return false;
                }

                self.types_compatible(expected.elem, actual.elem)
            }

            (Function(expected), Function(actual)) => {
                if expected.parameters.len() != actual.parameters.len() {
                    return false;
                }

                for (expected, actual) in expected.parameters.iter().zip(actual.parameters.iter()) {
                    if !self.types_compatible(*expected, *actual) {
                        return false;
                    }
                }

                match (expected.variadic, actual.variadic) {
                    (Some(expected), Some(actual)) => {
                        if !self.types_compatible(expected, actual) {
                            return false;
                        }
                    }

                    (None, None) => {}

                    _ => return false,
                }

                self.types_compatible(expected.return_type, actual.return_type)
            }

            _ => false,
        }
    }

    pub fn expect_type(&self, expected: TypeId, actual: TypeId) -> Result<(), SemanticError> {
        if self.types_compatible(expected, actual) {
            Ok(())
        } else {
            Err(SemanticError {
                message: format!(
                    "type mismatch: expected {}, found {}",
                    self.type_name(expected),
                    self.type_name(actual),
                ),
                span: None,
            })
        }
    }

    pub(crate) fn builtin_type(&self, ty: &str) -> TypeId {
        *self.builtins.get(ty).expect("Type does not exist")
    }

    pub fn analyze(&mut self, ast: &mut Ast) -> Result<(), SemanticError> {
        self.check_ast(ast)?;
        Ok(())
    }

    pub(crate) fn check_ast(&mut self, ast: &mut Ast) -> Result<TypeId, SemanticError> {
        use AstKind::*;

        if matches!(&ast.kind, Function { .. }) {
            if ast.resolved_symbol.is_none() {
                self.declare_function(ast)?;
            }

            return self.check_function_body(ast);
        }

        let declaration_mutable = ast.mutable;
        let span = ast.span;

        let ty = match &mut ast.kind {
            Match { expr, arms } => self.check_match(expr, arms)?,
            Variadic { .. } => self.check_variadic(span)?,
            TraitDecl {
                name,
                generics,
                functions,
            } => {
                let placeholder = self.add_type(TypeKind::Unknown);
                let symbol = self.declare(Symbol {
                    name: name.clone(),
                    kind: SymbolKind::Trait,
                    mutable: false,
                    ty: placeholder,
                    span,
                })?;

                let trait_ty = self.add_type(TypeKind::Trait(TraitData {
                    symbol,
                    generic_fields: HashMap::new(),
                    is_generic: !generics.is_empty(),
                }));

                self.symbol_mut(symbol).ty = trait_ty;

                let previous_self = self.current_self_type.replace(trait_ty);

                self.push_scope();
                let result =
                    self.check_trait_functions(symbol, generics, functions, trait_ty, span);
                self.pop_scope();

                self.current_self_type = previous_self;

                result?;

                ast.resolved_symbol = Some(symbol);
                trait_ty
            }
            ImplDecl {
                trait_name,
                owner,
                generics,
                functions,
            } => {
                let owner_ty = self
                    .resolve_type_expr(owner)
                    .map_err(|e| e.with_span(span))?;

                if let Some(annotation) = trait_name.as_ref() {
                    let trait_ty = self
                        .resolve_type_expr(annotation)
                        .map_err(|e| e.with_span(span))?;

                    if !matches!(self.type_kind(trait_ty), TypeKind::Trait(_)) {
                        return Err(SemanticError {
                            message: format!("`{}` is not a trait", self.type_name(trait_ty)),
                            span: Some(span),
                        });
                    }
                }

                let owner_symbol = match self.type_kind(owner_ty) {
                    TypeKind::Struct(data) => Some(data.symbol),
                    TypeKind::Enum(data) => Some(data.symbol),
                    TypeKind::Trait(data) => Some(data.symbol),
                    _ => None,
                };

                let previous_self = self.current_self_type.replace(owner_ty);

                self.push_scope();
                let result =
                    self.check_impl_functions(owner_symbol, generics, functions, owner_ty, span);
                self.pop_scope();

                self.current_self_type = previous_self;

                result?;

                owner_ty
            }
            Int { .. } => self.builtin_type("i32"),
            Float { .. } => self.builtin_type("f64"),
            String { .. } => self.builtin_type("string"),
            Boolean { .. } => self.builtin_type("bool"),
            Cast { expr, ty } => {
                let from = self.check_ast(expr)?;
                let to = self.resolve_type_expr(ty)?;

                if !(self.is_numeric(from) && self.is_numeric(to)) {
                    return Err(SemanticError {
                        message: format!("cannot cast from {from:?} to {to:?}!").into(),
                        span: Some(span),
                    });
                }

                to
            }
            AstKind::Association { ty, name } => {
                if let Some(id) = self.lookup(ty) {
                    if let SymbolKind::Module(module) = &self.symbol(id).kind {
                        let member =
                            *self.modules[*module].get(name.as_str()).ok_or_else(|| {
                                SemanticError {
                                    message: format!("module `{ty}` has no member `{name}`"),
                                    span: Some(span),
                                }
                            })?;

                        let member_ty = self.symbol(member).ty;
                        ast.resolved_symbol = Some(member);
                        ast.resolved_type = Some(member_ty);
                        return Ok(member_ty);
                    }
                }

                let base_ty = self.resolve_type_name(ty).map_err(|e| e.with_span(span))?;

                let variant = match self.type_kind(base_ty) {
                    TypeKind::Enum(data) => Some((
                        data.symbol,
                        data.variants
                            .iter()
                            .find(|variant| variant.name == *name)
                            .map(|variant| variant.adt),
                    )),
                    _ => None,
                };

                if let Some((enum_symbol, variant)) = variant {
                    let Some(payload) = variant else {
                        return Err(SemanticError {
                            message: format!("enum `{ty}` has no variant `{name}`"),
                            span: Some(span),
                        });
                    };

                    ast.resolved_symbol = Some(enum_symbol);
                    self.enum_variant_type(base_ty, payload)
                } else {
                    let member = self
                        .associations
                        .get(&base_ty)
                        .and_then(|items| items.get(name.as_str()))
                        .copied()
                        .ok_or_else(|| SemanticError {
                            message: format!("`{ty}` has no associated item `{name}`"),
                            span: Some(span),
                        })?;

                    let member_ty = self.symbol(member).ty;
                    ast.resolved_symbol = Some(member);
                    member_ty
                }
            }
            AstKind::Module { path, alias } => {
                let module = self.load_module(path, span)?;
                let void = self.builtin_type("void");

                let id = self.declare(Symbol {
                    name: alias.clone(),
                    kind: SymbolKind::Module(module),
                    mutable: false,
                    ty: void,
                    span,
                })?;
                ast.resolved_symbol = Some(id);

                void
            }

            AstKind::Ident { name, is_type_id } => {
                *is_type_id = false;

                match self.lookup(name) {
                    Some(id) => {
                        let symbol = self.symbol(id);

                        let ty = match &symbol.kind {
                            SymbolKind::Module(_) => {
                                return Err(SemanticError {
                                    message: format!("`{name}` is a module, not a value"),
                                    span: Some(span),
                                });
                            }
                            SymbolKind::Struct | SymbolKind::Enum | SymbolKind::TypeAlias => {
                                self.builtin_type("type")
                            }
                            _ => symbol.ty,
                        };

                        ast.resolved_symbol = Some(id);

                        ty
                    }

                    None if self.builtins.contains_key(name.as_str()) => self.builtin_type("type"),

                    None => {
                        return Err(SemanticError {
                            message: format!("unknown identifier `{name}`"),
                            span: Some(span),
                        });
                    }
                }
            }

            AstKind::Binary { op, left, right } => {
                let left_ty = self.check_ast(left)?;
                self.check_ast(right)?;
                let right_ty = self.check_literal(right, left_ty)?;
                let left_ty = self.check_literal(left, right_ty)?;

                self.check_binary(op.clone(), left_ty, right_ty)
                    .map_err(|e| e.with_span(span))?
            }

            AstKind::Unary { op, expr } => {
                let operand_ty = self.check_ast(expr)?;
                let bool_ty = self.builtin_type("bool");

                match op {
                    TokenKind::Minus if self.is_numeric(operand_ty) => operand_ty,
                    TokenKind::Amp => self.add_type(TypeKind::Pointer(operand_ty)),
                    TokenKind::Star => match self.type_kind(operand_ty) {
                        TypeKind::Pointer(pointee) => *pointee,
                        _ => {
                            return Err(SemanticError {
                                message: format!(
                                    "cannot dereference {}",
                                    self.type_name(operand_ty)
                                ),
                                span: Some(span),
                            });
                        }
                    },
                    TokenKind::Bang if operand_ty == bool_ty => bool_ty,

                    _ => {
                        return Err(SemanticError {
                            message: format!(
                                "operator {:?} cannot be applied to {}",
                                op,
                                self.type_name(operand_ty),
                            ),
                            span: Some(span),
                        });
                    }
                }
            }

            AstKind::Assign { target, value } => {
                let target_ty = self
                    .check_assignment_target(target)
                    .map_err(|e| e.with_span(span))?;
                self.check_ast(value)?;
                let value_ty = self.check_literal(value, target_ty)?;

                self.expect_type(target_ty, value_ty)
                    .map_err(|e| e.with_span(span))?;

                target_ty
            }

            AstKind::CompoundAssign { op, target, value } => {
                use TokenKind::*;

                let target_ty = self
                    .check_assignment_target(target)
                    .map_err(|e| e.with_span(span))?;
                self.check_ast(value)?;
                let value_ty = self.check_literal(value, target_ty)?;

                let bin_op = match op {
                    PlusEq => Plus,
                    MinusEq => Minus,
                    StarEq => Star,
                    SlashEq => Slash,
                    _ => {
                        return Err(SemanticError {
                            message: format!("unknown compound operator {:?}", op),
                            span: Some(span),
                        });
                    }
                };

                let result_ty = self
                    .check_binary(bin_op, target_ty, value_ty)
                    .map_err(|e| e.with_span(span))?;

                self.expect_type(target_ty, result_ty)
                    .map_err(|e| e.with_span(span))?;

                target_ty
            }

            AstKind::VarDecl {
                name,
                type_name,
                init,
                ..
            } => {
                let annotated_ty = match type_name.as_ref() {
                    Some(annotation) => Some(
                        self.resolve_type_expr(annotation)
                            .map_err(|e| e.with_span(span))?,
                    ),
                    None => None,
                };

                let initializer_ty = match init.as_mut() {
                    Some(value) => {
                        let ty = self.check_ast(value)?;
                        match annotated_ty {
                            Some(expected) => Some(self.check_literal(value, expected)?),
                            None => Some(ty),
                        }
                    }
                    None => None,
                };

                let variable_ty = match (annotated_ty, initializer_ty) {
                    (Some(expected), Some(actual)) => {
                        self.expect_type(expected, actual)
                            .map_err(|e| e.with_span(span))?;
                        expected
                    }

                    (Some(ty), None) | (None, Some(ty)) => ty,

                    (None, None) => {
                        return Err(SemanticError {
                            message: format!("variable `{name}` needs a type or initializer"),
                            span: Some(span),
                        });
                    }
                };

                if variable_ty == self.builtin_type("void") {
                    return Err(SemanticError {
                        message: format!("variable `{name}` cannot have type void"),
                        span: Some(span),
                    });
                }

                let (kind, ty) = if variable_ty == self.builtin_type("type") {
                    let target = init
                        .as_deref()
                        .and_then(|value| self.type_value(value))
                        .ok_or_else(|| SemanticError {
                            message: format!("type alias `{name}` must be initialized with a type"),
                            span: Some(span),
                        })?;

                    if declaration_mutable {
                        return Err(SemanticError {
                            message: format!("type alias `{name}` cannot be mutable"),
                            span: Some(span),
                        });
                    }

                    (SymbolKind::TypeAlias, target)
                } else {
                    (SymbolKind::Variable, variable_ty)
                };

                let id = self.declare(Symbol {
                    name: name.clone(),
                    kind,
                    mutable: declaration_mutable,
                    ty,
                    span,
                })?;

                ast.resolved_symbol = Some(id);

                self.builtin_type("void")
            }

            AstKind::Block { statement, single } => self.check_block(statement, *single)?,

            AstKind::Program { declarations } => {
                use AstKind::*;

                for declaration in declarations.iter_mut() {
                    if matches!(&declaration.kind, Module { .. } | TraitDecl { .. })
                        || self.is_type_alias_decl(declaration)
                    {
                        self.check_ast(declaration)?;
                    } else if matches!(&declaration.kind, Function { .. }) {
                        self.declare_function(declaration)?;
                    }
                }

                for declaration in declarations.iter_mut() {
                    if matches!(&declaration.kind, Module { .. } | TraitDecl { .. })
                        || matches!(&declaration.kind, VarDecl { .. })
                            && declaration.resolved_symbol.is_some()
                    {
                        continue;
                    }
                    self.check_ast(declaration)?;
                }

                self.builtin_type("void")
            }

            Call { callee, args } => {
                let callee_ty = self.check_ast(callee)?;

                let (parameter_types, variadic, return_ty) = match self.type_kind(callee_ty) {
                    TypeKind::Function(data) => {
                        (data.parameters.clone(), data.variadic, data.return_type)
                    }

                    _ => {
                        return Err(SemanticError {
                            message: format!(
                                "cannot call a value of type {}",
                                self.type_name(callee_ty),
                            ),
                            span: Some(span),
                        });
                    }
                };

                if let Some(variadic) = variadic {
                    if args.len() < parameter_types.len() {
                        return Err(SemanticError {
                            message: format!(
                                "expected at least {} arguments, found {}",
                                parameter_types.len(),
                                args.len(),
                            ),
                            span: Some(span),
                        });
                    }

                    for (argument, expected) in args.iter_mut().zip(parameter_types.iter().copied())
                    {
                        self.check_ast(argument)?;
                        let actual = self.check_literal(argument, expected)?;
                        self.expect_type(expected, actual)
                            .map_err(|e| e.with_span(argument.span))?;
                    }

                    for argument in args.iter_mut().skip(parameter_types.len()) {
                        self.check_ast(argument)?;
                        let actual = self.check_literal(argument, variadic)?;
                        self.expect_type(variadic, actual)
                            .map_err(|e| e.with_span(argument.span))?;
                    }
                } else {
                    if args.len() != parameter_types.len() {
                        return Err(SemanticError {
                            message: format!(
                                "expected {} arguments, found {}",
                                parameter_types.len(),
                                args.len(),
                            ),
                            span: Some(span),
                        });
                    }

                    for (argument, expected) in args.iter_mut().zip(parameter_types) {
                        self.check_ast(argument)?;
                        let actual = self.check_literal(argument, expected)?;
                        self.expect_type(expected, actual)
                            .map_err(|e| e.with_span(argument.span))?;
                    }
                }

                return_ty
            }

            AstKind::StructLiteral { name, fields } => {
                let id = self.lookup(name).ok_or_else(|| SemanticError {
                    message: format!("unknown struct `{name}`"),
                    span: Some(span),
                })?;

                let symbol = self.symbol(id);

                if !matches!(&symbol.kind, SymbolKind::Struct) {
                    return Err(SemanticError {
                        message: format!("`{name}` is not a struct"),
                        span: Some(span),
                    });
                }

                let struct_ty = symbol.ty;

                let TypeKind::Struct(data) = self.type_kind(struct_ty) else {
                    return Err(SemanticError {
                        message: "struct symbol has a non-struct type".into(),
                        span: Some(span),
                    });
                };

                let declared: Vec<(std::string::String, TypeId)> = data
                    .fields
                    .iter()
                    .map(|field| (field.name.clone(), field.ty))
                    .collect();

                for (index, field) in fields.iter().enumerate() {
                    if fields[..index].iter().any(|prev| prev.name == field.name) {
                        return Err(SemanticError {
                            message: format!("field `{}` is initialized twice", field.name),
                            span: Some(field.span),
                        });
                    }
                }

                for field in fields.iter_mut() {
                    let expected = declared
                        .iter()
                        .find(|(declared_name, _)| *declared_name == field.name)
                        .map(|(_, ty)| *ty)
                        .ok_or_else(|| SemanticError {
                            message: format!("struct `{name}` has no field `{}`", field.name),
                            span: Some(field.span),
                        })?;

                    self.check_ast(&mut field.value)?;
                    let actual = self.check_literal(&mut field.value, expected)?;
                    self.expect_type(expected, actual)
                        .map_err(|e| e.with_span(field.value.span))?;
                }

                let missing: Vec<std::string::String> = declared
                    .iter()
                    .filter(|(declared_name, _)| {
                        !fields.iter().any(|field| field.name == *declared_name)
                    })
                    .map(|(declared_name, _)| format!("`{declared_name}`"))
                    .collect();

                if !missing.is_empty() {
                    return Err(SemanticError {
                        message: format!(
                            "missing {} {} in `{name}`",
                            if missing.len() == 1 {
                                "field"
                            } else {
                                "fields"
                            },
                            missing.join(", "),
                        ),
                        span: Some(span),
                    });
                }

                ast.resolved_symbol = Some(id);

                struct_ty
            }

            AstKind::Return { value } => {
                let expected = self.current_ret_type.ok_or_else(|| SemanticError {
                    message: "return is only allowed inside a function".into(),
                    span: Some(span),
                })?;

                let void_ty = self.builtin_type("void");

                match value.as_mut() {
                    Some(value) => {
                        if expected == void_ty {
                            return Err(SemanticError {
                                message: "void function cannot return a value".into(),
                                span: Some(span),
                            });
                        }

                        self.check_ast(value)?;
                        let actual = self.check_literal(value, expected)?;
                        self.expect_type(expected, actual)
                            .map_err(|e| e.with_span(span))?;
                    }

                    None => {
                        self.expect_type(expected, void_ty)
                            .map_err(|e| e.with_span(span))?;
                    }
                }

                void_ty
            }

            AstKind::If {
                condition,
                then_br,
                else_br,
            } => {
                let cond_ty = self.check_ast(condition)?;
                self.expect_type(self.builtin_type("bool"), cond_ty)
                    .map_err(|e| e.with_span(condition.span))?;

                let then_ty = self.check_ast(then_br)?;

                match else_br {
                    Some(else_br) => {
                        let else_ty = self.check_ast(else_br)?;
                        self.expect_type(then_ty, else_ty)
                            .map_err(|e| e.with_span(span))?;
                        then_ty
                    }
                    None => self.builtin_type("void"),
                }
            }

            AstKind::While { condition, body } => {
                let cond_ty = self.check_ast(condition)?;
                self.expect_type(self.builtin_type("bool"), cond_ty)
                    .map_err(|e| e.with_span(condition.span))?;
                self.check_ast(body)?;
                self.builtin_type("void")
            }

            AstKind::Function { .. } => unreachable!("functions are handled before this match"),

            AstKind::Struct {
                name,
                fields,
                is_generic,
                generics,
            } => {
                let placeholder = self.add_type(TypeKind::Unknown);
                let symbol = self.declare(Symbol {
                    name: name.clone(),
                    kind: SymbolKind::Struct,
                    mutable: false,
                    ty: placeholder,
                    span,
                })?;

                let struct_ty = self.add_type(TypeKind::Struct(StructData {
                    symbol,
                    fields: Vec::new(),
                    is_generic: *is_generic,
                    generic_fields: HashMap::new(),
                }));

                self.symbol_mut(symbol).ty = struct_ty;

                self.push_scope();
                let result =
                    self.check_struct_fields(name, symbol, struct_ty, fields, generics, span);
                self.pop_scope();

                result?;

                ast.resolved_symbol = Some(symbol);

                self.builtin_type("void")
            }

            AstKind::Enum {
                name,
                items,
                generics,
            } => {
                let placeholder = self.add_type(TypeKind::Unknown);
                let symbol = self.declare(Symbol {
                    name: name.clone(),
                    kind: SymbolKind::Enum,
                    mutable: false,
                    ty: placeholder,
                    span,
                })?;

                self.push_scope();
                let result = self.check_enum_items(name, symbol, items, generics, span);
                self.pop_scope();

                let (variants, generic_fields) = result?;

                let enum_ty = self.add_type(TypeKind::Enum(EnumData {
                    symbol,
                    variants,
                    generic_fields,
                    is_generic: !generics.is_empty(),
                }));
                self.symbol_mut(symbol).ty = enum_ty;

                ast.resolved_symbol = Some(symbol);

                self.builtin_type("void")
            }

            AstKind::Member { field, object } => {
                let module = match &object.kind {
                    AstKind::Ident { name, .. } => {
                        self.lookup(name).and_then(|id| match self.symbol(id).kind {
                            SymbolKind::Module(module) => Some((name.clone(), module)),
                            _ => None,
                        })
                    }
                    _ => None,
                };

                if let Some((name, module)) = module {
                    let member =
                        *self.modules[module]
                            .get(field.as_str())
                            .ok_or_else(|| SemanticError {
                                message: format!("module `{name}` has no member `{field}`"),
                                span: Some(span),
                            })?;

                    let ty = self.symbol(member).ty;
                    ast.resolved_symbol = Some(member);
                    ast.resolved_type = Some(ty);
                    return Ok(ty);
                }

                let enum_symbol = match &object.kind {
                    AstKind::Ident { name, .. } => self
                        .lookup(name)
                        .filter(|&id| matches!(self.symbol(id).kind, SymbolKind::Enum)),
                    _ => None,
                };

                match enum_symbol {
                    Some(id) => {
                        let enum_ty = self.symbol(id).ty;

                        let TypeKind::Enum(data) = self.type_kind(enum_ty) else {
                            return Err(SemanticError {
                                message: "enum symbol has a non-enum type".into(),
                                span: Some(span),
                            });
                        };

                        let payload = data
                            .variants
                            .iter()
                            .find(|variant| variant.name == *field)
                            .map(|variant| variant.adt)
                            .ok_or_else(|| SemanticError {
                                message: format!("enum has no variant `{field}`"),
                                span: Some(span),
                            })?;

                        if let AstKind::Ident { is_type_id, .. } = &mut object.kind {
                            *is_type_id = true;
                        }
                        object.resolved_symbol = Some(id);
                        object.resolved_type = Some(enum_ty);

                        self.enum_variant_type(enum_ty, payload)
                    }

                    None => {
                        let mut object_ty = self.check_ast(object)?;
                        while let TypeKind::Pointer(pointee) = self.type_kind(object_ty) {
                            object_ty = *pointee;
                        }

                        let field_ty = match self.type_kind(object_ty) {
                            TypeKind::Struct(data) => data
                                .fields
                                .iter()
                                .find(|candidate| candidate.name == *field)
                                .map(|candidate| candidate.ty),
                            _ => None,
                        };

                        match field_ty {
                            Some(ty) => ty,

                            None => {
                                let method = self
                                    .associations
                                    .get(&object_ty)
                                    .and_then(|items| items.get(field.as_str()))
                                    .copied()
                                    .ok_or_else(|| SemanticError {
                                        message: match self.type_kind(object_ty) {
                                            TypeKind::Struct(_) => {
                                                format!("no field `{field}` on this struct")
                                            }
                                            TypeKind::Enum(_) | TypeKind::Trait(_) => format!(
                                                "`{}` has no method `{field}`",
                                                self.type_name(object_ty)
                                            ),
                                            _ => format!(
                                                "cannot access field `{field}` on a value of type {}",
                                                self.type_name(object_ty)
                                            ),
                                        },
                                        span: Some(span),
                                    })?;

                                let method_ty = self.symbol(method).ty;
                                let (parameters, variadic, return_type) = match self
                                    .type_kind(method_ty)
                                {
                                    TypeKind::Function(data) => {
                                        (data.parameters.clone(), data.variadic, data.return_type)
                                    }
                                    _ => unreachable!(
                                        "associated function must have a function type"
                                    ),
                                };

                                let parameters = parameters.into_iter().skip(1).collect();
                                let bound = self.add_type(TypeKind::Function(FunctionData {
                                    parameters,
                                    variadic,
                                    return_type,
                                    generic_fields: HashMap::new(),
                                    is_generic: false,
                                }));

                                ast.resolved_symbol = Some(method);
                                bound
                            }
                        }
                    }
                }
            }

            AstKind::Index { array, index } => {
                let mut array_ty = self.check_ast(array)?;
                let mut pointer = false;
                while let TypeKind::Pointer(pointee) = self.type_kind(array_ty) {
                    array_ty = *pointee;
                    pointer = true;
                }
                let index_ty = self.check_ast(index)?;

                let elem = match self.type_kind(array_ty) {
                    TypeKind::Array(data) => data.elem,
                    _ if pointer => array_ty,
                    _ => {
                        return Err(SemanticError {
                            message: format!(
                                "cannot index a value of type {}",
                                self.type_name(array_ty),
                            ),
                            span: Some(span),
                        });
                    }
                };

                if !self.is_integer(index_ty) {
                    return Err(SemanticError {
                        message: format!(
                            "array index must be an integer, found {}",
                            self.type_name(index_ty),
                        ),
                        span: Some(index.span),
                    });
                }

                elem
            }

            AstKind::Intrinsic { name, args } => {
                let ty = self.check_intrinsic(name, args, span)?;
                ast.resolved_type = Some(ty);
                return Ok(ty);
            }
        };

        ast.resolved_type = Some(ty);
        Ok(ty)
    }
}
