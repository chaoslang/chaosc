use crate::lexer::Lexer;
use crate::parser::Parser;
use crate::prelude::PreludeError;
use crate::semantic::*;
use crate::types::Span;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

impl SemanticAnalyzer {
    pub fn load_module(&mut self, path: &str, span: Span) -> Result<usize, SemanticError> {
        self.load_module_at(path, Some(span))
    }

    fn canonicalize_import(path: &str) -> Result<PathBuf, (PathBuf, String)> {
        std::fs::canonicalize(path)
            .map_err(|e| (PathBuf::from(path), format!("cannot import `{path}`: {e}")))
    }

    fn read_import(path: &str, canonical: &Path) -> Result<String, (PathBuf, String)> {
        std::fs::read_to_string(canonical).map_err(|e| {
            (
                canonical.to_path_buf(),
                format!("cannot import `{path}`: {e}"),
            )
        })
    }

    pub fn load_prelude(&mut self, path: &str) -> Result<(), PreludeError> {
        let canonical =
            Self::canonicalize_import(path).map_err(|(path, message)| PreludeError {
                path,
                source: String::new(),
                error: SemanticError {
                    message,
                    span: None,
                },
            })?;

        let source =
            Self::read_import(path, &canonical).map_err(|(path, message)| PreludeError {
                path,
                source: String::new(),
                error: SemanticError {
                    message,
                    span: None,
                },
            })?;

        let index = self
            .load_module_source(canonical.clone(), &source, None)
            .map_err(|error| PreludeError {
                path: canonical.clone(),
                source: source.clone(),
                error,
            })?;

        let members = self.modules[index].clone();

        for (name, id) in members {
            if self.scopes[0].insert(name.clone(), id).is_some() {
                return Err(PreludeError {
                    path: canonical,
                    source,
                    error: SemanticError {
                        message: format!("prelude `{path}` redeclares `{name}`"),
                        span: None,
                    },
                });
            }
        }

        Ok(())
    }

    fn load_module_at(&mut self, path: &str, span: Option<Span>) -> Result<usize, SemanticError> {
        let err = |message: String| SemanticError { message, span };

        let canonical = Self::canonicalize_import(path).map_err(|(_, message)| err(message))?;

        if let Some(&index) = self.loaded.get(&canonical) {
            return Ok(index);
        }

        let source = Self::read_import(path, &canonical).map_err(|(_, message)| err(message))?;

        self.load_module_source(canonical, &source, span)
    }

    fn load_module_source(
        &mut self,
        canonical: PathBuf,
        source: &str,
        span: Option<Span>,
    ) -> Result<usize, SemanticError> {
        let err = |message: String| SemanticError { message, span };

        if let Some(&index) = self.loaded.get(&canonical) {
            return Ok(index);
        }

        if !self.loading.insert(canonical.clone()) {
            return Err(err(format!("circular import of `{}`", canonical.display())));
        }

        let mut program = match Parser::new(Lexer::new(source)).parse_program() {
            Ok(program) => program,
            Err(e) => {
                self.loading.remove(&canonical);
                return Err(err(format!("in `{}`: {}", canonical.display(), e.message)));
            }
        };

        let global = self.scopes.first().cloned().unwrap_or_default();
        let saved_scopes = std::mem::replace(&mut self.scopes, vec![global, HashMap::new()]);
        let saved_ret = self.current_ret_type.take();

        let result = self.check_ast(&mut program);

        let module_scope = std::mem::replace(&mut self.scopes, saved_scopes)
            .pop()
            .expect("module scope");

        self.current_ret_type = saved_ret;
        self.loading.remove(&canonical);

        result?;

        let index = self.modules.len();
        self.modules.push(module_scope);
        self.loaded.insert(canonical, index);
        self.imported.push(program);

        Ok(index)
    }

}
