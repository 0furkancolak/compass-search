//! Compiles the user's pattern into a regex whose matches never leave a single line.
//!
//! Whole files are searched in one go, which is much faster than line by line. That is only
//! correct if a match cannot span lines, so the parsed pattern is rewritten to guarantee it.

use std::fmt;

use regex_automata::meta::{self, Regex};
use regex_syntax::ParserBuilder;
use regex_syntax::hir::{
    Capture, Class, ClassBytes, ClassBytesRange, ClassUnicode, ClassUnicodeRange, Hir, HirKind, Look,
    Repetition,
};

#[cfg(test)]
mod tests;

/// Upper bound for the compiled automaton, so that a pattern like `(\w{999}){999}` is refused.
const MAX_COMPILED_BYTES: usize = 10 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Syntax {
    Regex,
    Literal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseMode {
    Sensitive,
    Insensitive,
}

#[derive(Debug)]
pub enum PatternError {
    Invalid(Box<regex_syntax::Error>),
    TooLarge,
    Unsupported(Box<meta::BuildError>),
    LineBreak,
}

impl fmt::Display for PatternError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(error) => write!(formatter, "invalid pattern: {error}"),
            Self::TooLarge => write!(formatter, "invalid pattern: too large when compiled"),
            Self::Unsupported(error) => write!(formatter, "invalid pattern: {error}"),
            Self::LineBreak => {
                write!(
                    formatter,
                    "invalid pattern: a line break can never match, lines are searched one by one"
                )
            }
        }
    }
}

impl std::error::Error for PatternError {}

pub fn compile(pattern: &str, syntax: Syntax, case_mode: CaseMode) -> Result<Regex, PatternError> {
    let expression = match syntax {
        Syntax::Regex => pattern.to_owned(),
        Syntax::Literal => regex_syntax::escape(pattern),
    };
    let hir = ParserBuilder::new()
        .utf8(false)
        // Makes `^` and `$` line anchors while the parser still knows whether `(?R)` is set.
        .multi_line(true)
        .case_insensitive(case_mode == CaseMode::Insensitive)
        .build()
        .parse(&expression)
        .map_err(|error| PatternError::Invalid(Box::new(error)))?;

    let config = Regex::config().utf8_empty(false).nfa_size_limit(Some(MAX_COMPILED_BYTES));
    Regex::builder().configure(config).build_from_hir(&confine_to_line(hir)?).map_err(|error| {
        match error.size_limit() {
            Some(_) => PatternError::TooLarge,
            None => PatternError::Unsupported(Box::new(error)),
        }
    })
}

/// Rewrites the pattern so that it cannot consume a line break and so that
/// "start/end of text" anchors mean "start/end of line".
fn confine_to_line(hir: Hir) -> Result<Hir, PatternError> {
    Ok(match hir.into_kind() {
        HirKind::Empty => Hir::empty(),
        HirKind::Literal(literal) if literal.0.contains(&b'\n') => return Err(PatternError::LineBreak),
        HirKind::Literal(literal) => Hir::literal(literal.0),
        HirKind::Class(class) => Hir::class(without_line_break(class)),
        HirKind::Look(look) => Hir::look(line_anchor(look)),
        HirKind::Repetition(repetition) => {
            let sub = Box::new(confine_to_line(*repetition.sub)?);
            Hir::repetition(Repetition { sub, ..repetition })
        }
        HirKind::Capture(capture) => {
            let sub = Box::new(confine_to_line(*capture.sub)?);
            Hir::capture(Capture { sub, ..capture })
        }
        HirKind::Concat(parts) => Hir::concat(confine_all(parts)?),
        HirKind::Alternation(parts) => Hir::alternation(confine_all(parts)?),
    })
}

fn confine_all(parts: Vec<Hir>) -> Result<Vec<Hir>, PatternError> {
    parts.into_iter().map(confine_to_line).collect()
}

fn without_line_break(class: Class) -> Class {
    match class {
        Class::Unicode(mut class) => {
            class.difference(&ClassUnicode::new([ClassUnicodeRange::new('\n', '\n')]));
            Class::Unicode(class)
        }
        Class::Bytes(mut class) => {
            class.difference(&ClassBytes::new([ClassBytesRange::new(b'\n', b'\n')]));
            Class::Bytes(class)
        }
    }
}

fn line_anchor(look: Look) -> Look {
    match look {
        Look::Start => Look::StartLF,
        Look::End => Look::EndLF,
        other => other,
    }
}
