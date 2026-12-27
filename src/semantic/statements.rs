use crate::parser::Statement;
use crate::semantic::*;
use crate::types::TypeId;

impl SemanticAnalyzer {
    pub(super) fn check_block(
        &mut self,
        statement: &mut [Statement],
        single: bool,
    ) -> Result<TypeId, SemanticError> {
        if !single {
            self.push_scope();
        }

        let mut block_ty = self.builtin_type("void");

        for entry in statement {
            let entry_ty = self.check_ast(&mut entry.stmt)?;

            if entry.yielding {
                block_ty = entry_ty;
            } else {
                block_ty = self.builtin_type("void");
            }
        }

        if !single {
            self.pop_scope();
        }

        Ok(block_ty)
    }
}
