use std::fmt;
use std::path::Path;

use oxc_allocator::Allocator;
use oxc_codegen::Codegen;
use oxc_parser::Parser;
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;
use oxc_transformer::{TransformOptions, Transformer};

pub enum Failure {
    NotTypeScript(Vec<String>),
    WouldNotRun(Vec<String>),
    NotTransformed(Vec<String>),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (what, said) = match self {
            Self::NotTypeScript(said) => ("is no TypeScript", said),
            Self::WouldNotRun(said) => ("would be refused by an engine", said),
            Self::NotTransformed(said) => ("keeps types that cannot be taken out", said),
        };
        write!(formatter, "{what}: {}", said.join(", "))
    }
}

fn each_said<Said: ToString>(diagnostics: impl IntoIterator<Item = Said>) -> Vec<String> {
    diagnostics
        .into_iter()
        .map(|said| said.to_string())
        .collect()
}

pub fn without_types(text: &str) -> Result<String, Failure> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, text, SourceType::ts()).parse();
    let said = each_said(parsed.diagnostics);
    if !said.is_empty() {
        return Err(Failure::NotTypeScript(said));
    }
    let mut program = parsed.program;
    let checked = SemanticBuilder::new()
        .with_check_syntax_error(true)
        .build(&program);
    let said = each_said(checked.diagnostics);
    if !said.is_empty() {
        return Err(Failure::WouldNotRun(said));
    }
    let scoping = checked.semantic.into_scoping();
    let transformed = Transformer::new(
        &allocator,
        Path::new("script.ts"),
        &TransformOptions::default(),
    )
    .build_with_scoping(scoping, &mut program);
    let said = each_said(transformed.diagnostics);
    if !said.is_empty() {
        return Err(Failure::NotTransformed(said));
    }
    Ok(Codegen::new().build(&program).code)
}
