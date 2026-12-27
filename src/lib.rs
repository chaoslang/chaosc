pub mod parser {
    pub mod parser;
    pub use parser::*;
    pub mod assignment;
    pub mod controls;
    pub mod decls;
    pub mod enums;
    pub mod expressions;
    pub mod functions;
    pub mod generics;
    pub mod impls;
    pub mod imports;
    pub mod intrinsics;
    pub mod statements;
    pub mod structs;
    pub mod traits;
    pub mod variadics;
}

pub mod grammar {
    pub mod assignment;
    pub mod parser;
    pub use parser::*;
    pub mod controls;
    pub mod decls;
    pub mod enums;
    pub mod expressions;
    pub mod functions;
    pub mod generics;
    pub mod impls;
    pub mod imports;
    pub mod intrinsics;
    pub mod statements;
    pub mod structs;
    pub mod traits;
    pub mod variadics;
}

pub mod semantic {
    pub mod semantic;
    pub use semantic::*;
    pub mod assignment;
    pub mod controls;
    pub mod decls;
    pub mod enums;
    pub mod expressions;
    pub mod functions;
    pub mod generics;
    pub mod impls;
    pub mod imports;
    pub mod intrinsics;
    pub mod statements;
    pub mod structs;
    pub mod traits;
    pub mod types;
    pub mod variadics;
}

pub mod intrinsics;
pub mod lexer;
pub mod prelude;
pub mod reporting;
pub mod types;
