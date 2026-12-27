use crate::parser::{Ast, AstKind, TypeExpr};
use crate::semantic::*;
use crate::types::TypeId;

impl SemanticAnalyzer {
    pub(super) fn is_type_alias_decl(&self, ast: &Ast) -> bool {
        use AstKind::*;
        use SymbolKind::*;
        use TypeExpr::*;

        let VarDecl {
            type_name,
            init: Some(init),
            ..
        } = &ast.kind
        else {
            return false;
        };

        match type_name {
            None => {}
            Some(Named { name, .. }) if name == "type" => {}
            Some(_) => return false,
        }

        let Ident { name, .. } = &init.kind else {
            return false;
        };

        match self.lookup(name) {
            Some(id) => matches!(self.symbol(id).kind, Struct | Enum | Trait | TypeAlias),
            None => self.builtins.contains_key(name.as_str()),
        }
    }

    pub(super) fn type_value(&self, ast: &Ast) -> Option<TypeId> {
        use AstKind::*;
        use SymbolKind::*;

        let Ident { name, .. } = &ast.kind else {
            return None;
        };

        match ast.resolved_symbol {
            Some(id) => {
                let symbol = self.symbol(id);

                match &symbol.kind {
                    Struct | Enum | Trait | TypeAlias => Some(symbol.ty),
                    _ => None,
                }
            }

            None => self.builtins.get(name).copied(),
        }
    }

}
