use std::path::PathBuf;

use crate::semantic::SemanticError;

pub const PRELUDES: [&str; 2] = ["option", "vec"];

pub struct PreludeError {
    pub path: PathBuf,
    pub source: String,
    pub error: SemanticError,
}
