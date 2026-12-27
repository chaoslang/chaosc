use crate::semantic::SemanticError;
use ariadne::{Color, Config, Label, Report, ReportKind, Source};

pub fn report_semantic_error(file: &str, code: &str, error: &SemanticError) {
    let Some(span) = error.span else {
        eprintln!("error: {}", error.message);
        return;
    };
    Report::build(ReportKind::Error, (file, span.start..span.end))
        .with_message(&error.message)
        .with_config(Config::default())
        .with_label(
            Label::new((file, span.start..span.end))
                .with_message(&error.message)
                .with_color(Color::BrightRed),
        )
        .finish()
        .eprint((file, Source::from(code)))
        .unwrap();
}
