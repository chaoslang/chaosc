use chaosc::lexer::*;
use chaosc::parser::*;
use chaosc::prelude::*;
use chaosc::reporting::*;
use chaosc::semantic::SemanticAnalyzer;
use clap::Parser as Carser;
use std::fs::read_to_string;
use std::process::exit;

#[derive(Debug, Carser)]
struct Args {
    file: String,
    #[arg(short, long)]
    dump_ast: bool,
    #[arg(short, long)]
    lex: bool,
    #[arg(short, long)]
    group: bool,
}

fn main() -> Result<(), ParserError> {
    const PROJECT_DIR: &str = env!("CARGO_MANIFEST_DIR");
    let lib_path = format!("{PROJECT_DIR}/lib/");

    let args = Args::parse();
    let code = read_to_string(&args.file).map_err(|e| ParserError {
        message: format!("{e}"),
    })?;

    let mut lexer = Lexer::new(&code);

    if args.lex {
        for token in lexer {
            println!("{token}")
        }
        exit(0);
    }

    if args.group {
        // lexer.wrap();
        for token in lexer.wrap() {
            println!("{token:#?}")
        }
        exit(0);
    }

    let mut parser = Parser::new(lexer);

    let mut ast = parser.parse_program()?;

    let mut analyzer = SemanticAnalyzer::new();

    for prelude in PRELUDES {
        if let Err(error) = analyzer.load_prelude(&format!("{lib_path}std/{prelude}.ch")) {
            report_semantic_error(
                error.path.to_string_lossy().as_ref(),
                &error.source,
                &error.error,
            );
            std::process::exit(1);
        }
    }

    if let Err(error) = analyzer.analyze(&mut ast) {
        report_semantic_error(&args.file, &code, &error);
        std::process::exit(1);
    }

    if args.dump_ast {
        println!("{:#?}", ast);
    }

    Ok(())
}
