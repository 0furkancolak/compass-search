//! Compiles the user's patterns into one regex.
//!
//! Whole files are searched in one go, which is much faster than line by line. That is only
//! correct if a match cannot span lines, so the parsed patterns are rewritten to guarantee it
//! unless the user asks for matches that do.

use std::fmt;

use regex_automata::meta::{self, Regex};
use regex_syntax::ParserBuilder;
use regex_syntax::hir::{
    Capture, Class, ClassBytes, ClassBytesRange, ClassUnicode, ClassUnicodeRange, Hir, HirKind, Look,
    Repetition,
};

mod case;
#[cfg(test)]
mod tests;

/// Upper bound for the compiled automaton, so that a pattern like `(\w{999}){999}` is refused.
const MAX_COMPILED_BYTES: usize = 10 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Syntax {
    #[default]
    Regex,
    Literal,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CaseMode {
    #[default]
    Sensitive,
    Insensitive,
    /// Sensitive if a pattern contains a capital letter.
    Smart,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Boundary {
    #[default]
    Anywhere,
    WholeWord,
}

/// Whether a match may span several lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reach {
    #[default]
    SingleLine,
    MultiLine,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    pub syntax: Syntax,
    pub case_mode: CaseMode,
    pub boundary: Boundary,
    pub reach: Reach,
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

/// Compiles a regex that matches wherever one of the patterns does.
pub fn compile(patterns: &[String], options: Options) -> Result<Regex, PatternError> {
    let options = Options { case_mode: effective_case_mode(patterns, options), ..options };
    let alternatives: Vec<_> =
        patterns.iter().map(|pattern| parse(pattern, options)).collect::<Result<_, _>>()?;
    let hir = with_boundary(Hir::alternation(alternatives), options.boundary);

    let config = Regex::config().utf8_empty(false).nfa_size_limit(Some(MAX_COMPILED_BYTES));
    Regex::builder().configure(config).build_from_hir(&hir).map_err(|error| match error.size_limit() {
        Some(_) => PatternError::TooLarge,
        None => PatternError::Unsupported(Box::new(error)),
    })
}

/// Settles smart case, for which all patterns count together.
fn effective_case_mode(patterns: &[String], options: Options) -> CaseMode {
    let has_capital = || patterns.iter().any(|pattern| case::has_capital(pattern, options.syntax));
    match options.case_mode {
        CaseMode::Smart if has_capital() => CaseMode::Sensitive,
        CaseMode::Smart => CaseMode::Insensitive,
        settled => settled,
    }
}

fn parse(pattern: &str, options: Options) -> Result<Hir, PatternError> {
    let expression = match options.syntax {
        Syntax::Regex => pattern.to_owned(),
        Syntax::Literal => regex_syntax::escape(pattern),
    };
    let hir = ParserBuilder::new()
        .utf8(false)
        // Makes `^` and `$` line anchors while the parser still knows whether `(?R)` is set.
        .multi_line(true)
        .case_insensitive(options.case_mode == CaseMode::Insensitive)
        .build()
        .parse(&expression)
        .map_err(|error| PatternError::Invalid(Box::new(error)))?;
    match options.reach {
        Reach::SingleLine => confine_to_line(hir),
        Reach::MultiLine => Ok(hir),
    }
}

/// Requires that no word character touches the match. Unlike `\b`, this also allows a match that
/// itself starts or ends with something other than a word character.
fn with_boundary(hir: Hir, boundary: Boundary) -> Hir {
    match boundary {
        Boundary::Anywhere => hir,
        Boundary::WholeWord => {
            Hir::concat(vec![Hir::look(Look::WordStartHalfUnicode), hir, Hir::look(Look::WordEndHalfUnicode)])
        }
    }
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
