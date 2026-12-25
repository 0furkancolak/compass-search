//! Decides whether smart case takes the case of letters into account.

use regex_syntax::ast::{self, Ast, ClassSetItem, Visitor};

use super::Syntax;

/// Whether a capital letter is among the text to look for. Capitals that belong to the syntax,
/// as in `\S` or `(?P<Name>)`, do not count. A broken pattern is left to the real parser to report.
pub fn has_capital(pattern: &str, syntax: Syntax) -> bool {
    match syntax {
        Syntax::Literal => pattern.chars().any(char::is_uppercase),
        Syntax::Regex => ast::parse::Parser::new()
            .parse(pattern)
            .is_ok_and(|ast| ast::visit(&ast, CapitalFinder { found: false }).unwrap_or(false)),
    }
}

struct CapitalFinder {
    found: bool,
}

impl CapitalFinder {
    fn check(&mut self, literal: &ast::Literal) {
        self.found |= literal.c.is_uppercase();
    }
}

impl Visitor for CapitalFinder {
    type Output = bool;
    type Err = ();

    fn finish(self) -> Result<bool, ()> {
        Ok(self.found)
    }

    fn visit_pre(&mut self, ast: &Ast) -> Result<(), ()> {
        if let Ast::Literal(literal) = ast {
            self.check(literal);
        }
        Ok(())
    }

    fn visit_class_set_item_pre(&mut self, item: &ClassSetItem) -> Result<(), ()> {
        match item {
            ClassSetItem::Literal(literal) => self.check(literal),
            ClassSetItem::Range(range) => {
                self.check(&range.start);
                self.check(&range.end);
            }
            _ => {}
        }
        Ok(())
    }
}
